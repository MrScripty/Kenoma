# R35a: how the elbow flexors share a held load — measurements, models, and the curl's indeterminate split

Research lane R35a, 2026-11-28, on branch `worktree-agent-aaf16941f7372ca37` (from `feature/accurate-arm-baseline` at `85b3c537`). One research helper read the model literature (question 2). Its read depths are recorded per source. No cargo, build, test or simulation was run (low-resource mode). The full book build and labcheck were not run.

**Why this was asked.**
- P20 (`p20-solver-band.md`) found that the 2 kg tissue curl ends with the long head of biceps pulling anywhere from 22 to 40 N, depending on a 10⁻⁵–10⁻⁶ change of one solver constant. Brachialis takes up the rest, at the same joint moment.
- Tissue round 20 (`tissue-round20-ecrb.md`, on branch `worktree-agent-aa5504e69adbc1923`, not merged) adds two observations:
  - at about 0.75 s the long head presses 1.00 mm into brachialis;
  - from then on every activation rises to about 1.3 times, while brachialis's pull falls from 171 to 142 N.

**Labels.**
- *Measured*: a number printed by a source, with its registry id. Sources are in `reference/sources/r35a.toml` unless an id says otherwise.
- *Read off*: read from a figure by this lane, about ±2 % of maximum.
- *Derived*: our arithmetic, with how it was done.
- **(judgement)**: a reading that no single number states.
- *Model*: a number from a Kenoma report, named.

**Words.**
- **%MVC**: an EMG amplitude, or a torque, as a percentage of the same quantity in a maximal voluntary contraction.
- **Fine-wire EMG**: electrical activity recorded by thin wires inserted into the muscle. It is the only reliable way to record brachialis, which lies under biceps.
- **Shear-wave elastography (SWE)**: ultrasound that measures how fast a shear wave crosses a muscle. The muscle's **shear modulus** (stiffness, in kPa) rises with the muscle's force, so it serves as a force proxy (`bouillard2011`).
- **Static optimisation (SO)**: choosing, at each instant, the activations that minimise a cost while giving the wanted joint moment.
- **BL, BS, BA, BR**: biceps long head, biceps short head, brachialis, brachioradialis.

## Summary

1. **How the curl shares the load now** (section 0). The tissue curl's activations come from the line model's static optimisation (least sum of squared activations), not from the bodies. That problem is strictly convex, so the **activation split is unique**.
   - At the end of the hold the activations are BL 0.312, BS 0.268, BA 0.670, BR 0.460 (*model*, tissue round 20).
   - Ratios: BA/BL **2.15**, BR/BL **1.47**.
   - What P20 saw vary is the **force** the bodies deliver for nearly the same activations, through their contact.
2. **The measurement (question 1).** Only one study gives per-muscle %MVC, with fine-wire brachialis, while holding graded loads with the elbow at 90° in supination and pronation: `naito1998`. It had 9 subjects (6 men, 3 women, aged 22–34).
   - At 90°, supine, 7.2 N·m, its regressions give BL 41 %, BS 24 %, BA 35 %, BR 11 %Max (*measured*).
   - Ratios: BA/BL **0.85** and BR/BL **0.27** (*derived*).
   - Elastography in supination at 90° (`grinspan2023`: 13 men; `bouillard2012`, abstract) shows a different picture. Brachialis stiffens first and plateaus by about 14 % MVC; brachioradialis follows; biceps stiffens only above about 11 % MVC.
   - **The two methods disagree about brachioradialis and about the order of recruitment.** EMG measures activation and SWE a force proxy, so they are kept as separate tests and not pooled.
3. **Models (question 2).** No published sharing rule has been shown to reproduce measured elbow-flexor shares.
   - Five SO costs all failed against elbow EMG (`buchanan1996`).
   - The Delft model's energy cost explains R² 0.0009 (BL) to 0.30 (BR) of flexor EMG (`vanwijk2011`).
   - OpenSim computed muscle control over-estimates biceps by up to 0.23 at 4 kg (`gastaldi2021`).
   - No continuum model switches biceps–brachialis contact on and off and reports the effect on force shares.
4. **Physical or numerical (question 3).**
   - The in-vivo split differs **between people** (`praagman2010`, `staudenmann2009`; `naito1998`'s regressions have r 0.44–0.81 across subjects).
   - Within a person it **repeats from trial to trial** (SWE shape r 0.85–0.94, `bouillard2012`; ICC 0.89–0.97, `grinspan2023`).
   - A 22–40 N swing of one muscle under a 10⁻⁶ change of a solver constant is therefore **numerical** in kind **(judgement)**. It shows that the model leaves the split to a contact balance with a nearly neutral direction.
   - Separately, the controller's split is **measurably wrong**: BA/BL 2.15 against a window of 0.30–1.20, and BR/BL 1.47 against 0.04–0.58 (*derived*, section 3).
   - No unweighted power-law cost Σaᵖ can bring BR/BL below 1 with these capacities (*derived*).
5. **The interface (question 4).** Still no measurement of sliding or shear between biceps and brachialis (R14i's search stands). Passive coupling exists (`yoshitake2018`, abstract).
   - Measured transverse loading costs an active muscle 3–15 % of its force: human calf −4.8 ± 7.0 % under a 108 N sling (`siebert2018`); rat up to −12.8 to −14.1 % (`siebert2014`, `siebert2016`, abstracts).
   - Kenoma's biceps lost 72 % of its pull (108.5 → 30.8 N) when pressed onto brachialis with 90.5 N (*model*, `tissue-round18-volume.md` 2.3).
   - Its brachialis lost 17 % (171 → 142 N) in tissue round 20.
   - **(judgement)** The frictionless contact plus the bodies' bindings turn a press into lost pull far beyond what transverse loading does in muscle.
6. **Ranked plan** (section 5).
   1. Build the like-for-like share tests on the line model. They are cheap and need no tissue, and they are expected to fail.
   2. Measure the contact's force-loss mechanism against `siebert2018`.
   3. Give the biceps–brachialis pair a measured tangential law as a staged variant, and measure the run-to-run spread.
   4. Only then evaluate other sharing criteria against the tests, without fitting them.

## 0. How the curl sets activations now (read from the code; nothing run)

- `crates/biomech_arm/src/tissue_elbow.rs`, `TissueElbow::follow`:
  - At every step the tissue arm's elbow angle, speed and activations go to the **line model's** task controller (`biomech::model::Model::track_ahead`, or the `LineMuscles` controller when line muscles stand beside the bodies).
  - The controller plans for the end of the 0.02 s activation horizon. It asks for the wanted moment **less a model-error estimate**: the difference between the tissue's delivered elbow moment and the line muscles' moment in the same state, filtered with a 0.06 s lag (`MODEL_ERROR_TIME`).
  - It returns excitations. The bodies' activations follow them (`follow_excitation`, RK4).
- The sharing itself is `biomech::control::share_load` (`crates/biomech/src/control.rs`).
  - It minimises Σaᵢ² subject to the joint moments and 0 ≤ a ≤ 1, with each line muscle's capacity (peak force × moment arm × force–length–velocity) taken over the range above the activation floor (`task.rs`, `track_ahead`).
  - The book chapter `book/src/muscle/load-sharing.md` derives the result: every agonist gets aᵢ = λkᵢ, so activations are proportional to capacity.
- **Consequences** (*derived* from the code):
  - The **activation ratios between flexors are those of the line model's capacities**. The bodies do not change them.
  - The model-error estimate scales all activations together. Tissue round 20's "every activation ×1.33" (BL 0.312/0.235, BS 0.268/0.202, BA 0.670/0.501, BR 0.460/0.346, ECRL 0.220/0.151) is that common factor; the ratios are unchanged.
  - The **force** each body delivers for its activation is decided by the tissue: fibre lengths, bindings, contact, fascia. That is where P20's spread lives. The activations differed by at most 0.054 between runs (P20 table), while BL's pull spread 18 N.
- **The curl's flexor capacities, read back from its activations** (*derived*: under Σa², kᵢ ∝ aᵢ; floor ignored).
  - BL 18 %, BS 16 %, BA 39 %, BR 27 % of the four muscles' capacity. Biceps together: 34 %.
  - `kawakami1994` (abstract; 4 men, MRI) gives torque contributions BA 47 %, biceps 34 %, BR 19 %. Its posture is not in the abstract.
  - So the curl's biceps share of capacity is as measured. BA is somewhat lower and BR somewhat higher **(judgement: posture unknown, not like for like)**.
  - Under Σa² each muscle's share of the **moment** goes as k²: BL 12 %, BS 9 %, BA 54 %, BR 26 % (*derived*).

**Posture of the curl.**
- Shoulder at the atlas pose; forearm supinated (the atlas's reference pose, `joint-round3-radial-head.md`). Elbow 20° → 110°, holding 2 kg in the grasp.
- At the end the controller's wanted elbow moment is 6.80 N·m and the model-error estimate −13.54 N·m. The tissue gives 5.79 N·m where its line muscles would give 19.19 N·m (*model*, `tissue-round18.md` 3.1).
- For the default man (stature 1.72 m, 65 kg), the hold is roughly 10 % of a man's maximal flexion moment **(judgement: no MVC of the model at 110° in supination is quoted here)**.

## 1. Question 1: measured sharing among biceps, brachialis and brachioradialis

### 1.1 What exists

| Source | Read | Subjects | Method | Posture (elbow; shoulder; forearm) | Load | What it gives |
|---|---|---|---|---|---|---|
| `naito1998` | full | 9 (6 M, 3 F), 22–34 y | **fine-wire EMG** of BL, BS, BA, BR, triceps; %Max | 30, 60, 90°; upper arm on a table, shoulder flexed ~90°; **prone and supine** | external extension torque 0–7.2 N·m in 1.2 N·m steps, via cord at the distal forearm (the forearm is vertical at 90°, so its weight adds no moment) | per-muscle mean ± SD (Fig. 4) and regressions on torque (Fig. 5) |
| `grinspan2023` | full | 13 M, 27.9 ± 6.9 y | **SWE** of BB, BR, BA (one muscle per ramp) | 90°; shoulder flexed 90°; **supinated** | isometric ramps 0–30 % MVC over 15 s | modulus (kPa) at 0–30 % MVC in 5 % steps, two trials (Table 1) |
| `bouillard2012` | abstract | 10 | SWE of BL, BS, BA, BR, triceps | not in the abstract | ramps 0–40 % MVC over 30 s | shapes only: BA fast then plateau; biceps slow then fast; repeatability r 0.85–0.94 |
| `barron2022` | full | 10 (5 M, 5 F), 22.5 y | fine-wire EMG + SWE of BA (supinated) and BR (neutral) | 90° | 15–100 % MVC EMG targets | SWE² linear in EMG for brachialis: supports reading BA's modulus as activity |
| `buchanan1989` | abstract | 14 | EMG of five elbow muscles | three forearm positions | isometric flexion ± supination torques | supination torque raises biceps, lowers BA and BR; BA and BR co-vary |
| `vanzuylen1988jn` | abstract | not in the abstract | motor units | several elbow angles | combined torques | inhomogeneous activation; relative contributions (full text only) |
| `praagman2010` | abstract | 6 EMG (+4 NIRS) | EMG of BL, BS, BA, BR, triceps, anconeus | 50–110°; forearm neutral (per `vanwijk2011`) | three force levels, all FE × PS combinations | angle changes sharing; "considerable inter-individual differences" |
| `staudenmann2009` | full | 10 M, 28.2 y | intramuscular BA and BL, surface BL, BS, BR | 90°; upper arm vertical; neutral | 20 % MVC to failure | no per-muscle %MVC; pairwise correlations 0.26–0.85 across subjects |
| `staudenmann2015` | abstract | 8 | surface EMG incl. brachialis | not in the abstract | flexion, flexion + supination | all synergists r 0.96 with flexion force in pure flexion |
| `rudroff2008` (registered, measurements.toml) | abstract | 10 | intramuscular + surface BB, BA, BR | not in the abstract | 20 % MVC to failure | rates of EMG rise only |
| `jamison1993` | abstract | 20 | surface EMG (no BA) | not in the abstract | maximal flexion with S/P torques | biceps up with supination, BR the reverse |
| `kleiber2015` | full | 16 (12 M, 4 F), 24.8 y | surface BB, BR (%MVC) | 0–120°; standing; three positions | none (unloaded, 20°/s) | figures only |
| `chen2025bmc` | full | 36 M, 20.8 y | surface BB, BR (µV), MyotonPRO | 30–120°; three positions | **1 kg dumbbell held** | raw µV medians (90° supine BB 95.2, BR 45.5 µV) |
| `chen2026fphys` | full | 40 (20 M, 20 F), 20.2 y | surface BB, BR (µV) | 60–105°; three positions | maximal | raw µV, torque |
| `date2021` | full | 6 M, 36.5 y | fine-wire + surface BA, BL, BS | unloaded flexion; three positions | none | normalised to task peak, not MVC |
| `funk1987` | abstract | 5 | EMG of eight muscles | not in the abstract | resisted flexion etc. | full text only |
| `basmajian1957` | record (as quoted by `naito1998`) | — | needle EMG | three positions | 1.2 kg | BA active in all positions; BR slight in supination; biceps inactive prone |
| `hodges2003` (registered) | abstract | not in the abstract | fine-wire BA, ultrasound | — | 0–100 % MVC | BA thickness reliably detects 5 % MVC; architecture changes plateau above ~30 % MVC |

**Direct tendon force:** none found for the human elbow flexors. **Intramuscular pressure** of the elbow flexors during a hold: none found (one Europe PMC search). `sejersted1984` (registered) is vastus lateralis.

### 1.2 Pooled, like for like: activation shares while holding a load at 90°

Only `naito1998` qualifies: per-muscle MVC-normalised EMG, fine-wire brachialis, graded held loads, stated forearm rotation. There is nothing to pool it with; a second study with the same quantities was not found. Its numbers are the window source. Its regression lines (Fig. 5 caption, printed) at 90°:

| Forearm | Torque (N·m) | BL | BS | BA | BR | BA/BL | BS/BL | BR/BL | BR/BA |
|---|---|---|---|---|---|---|---|---|---|
| supine | 2.4 | 16.0 | 10.2 | 13.9 | 3.1 | 0.87 | 0.64 | 0.20 | 0.23 |
| supine | 4.8 | 28.6 | 17.0 | 24.5 | 7.2 | 0.85 | 0.59 | 0.25 | 0.29 |
| supine | 7.2 | 41.3 | 23.8 | 35.0 | 11.3 | **0.85** | 0.58 | **0.27** | 0.32 |
| prone | 7.2 | 4.9 | 3.4 | 42.6 | 17.9 | 8.8 | 0.69 | 3.7 | 0.42 |

Values are %Max (*measured* regressions, evaluated by us; ratios *derived*).

**Spread** (Fig. 4, 90°, supine, mean ± SD *read off*):
- At 7.2 N·m: BL 48 ± 22, BS 27 ± 14, BA 36 ± 14, BR 15 ± 11.
- At 4.8 N·m: BL 24 ± 13, BS 15 ± 11, BA 26 ± 10, BR 10 ± 10.

**Ratio windows** (*derived*): ratio of the bar means, ± its coefficient of variation propagated from the two SDs as if independent. This is wide; per-subject ratios are not printed.

| Ratio | at 7.2 N·m | at 4.8 N·m |
|---|---|---|
| BA/BL | 0.75 (0.30–1.20) | 1.08 (0.36–1.80) |
| BS/BL | 0.56 (0.17–0.95) | 0.62 (0.06–1.19) |
| BR/BL | 0.31 (0.04–0.58) | 0.42 (0.00–0.89) |
| BR/BA | 0.42 (0.07–0.76) | 0.38 (0.00–0.80) |

**What it says, in words.**
- In supination, brachialis and the long head of biceps are activated about equally. The short head is at about 0.6 of the long head, and brachioradialis is nearly quiet.
- In pronation, biceps is almost silent and brachialis and brachioradialis carry the hold.
- The regression intercepts are small, so each muscle's activation grows about in proportion to the torque within a forearm position.
- What changes with rotation is the split, not its proportionality. That matches `buchanan1989` and `basmajian1957` as quoted.

**Not like for like with the curl, and why.**
- `naito1998`'s shoulder is flexed ~90°; the curl's is at the atlas pose. Biceps's long head crosses the shoulder.
- Its elbow is at 90°; the curl holds at 110°.
- Its load is a cord at the wrist, not a weight in a grasp, and its subjects include 3 women.
- Its torques stop at 7.2 N·m. The curl's hold asks for 6.80 N·m of the bodies (*model*).

The comparison in section 3 is therefore a statement of direction until the line model is run in `naito1998`'s posture (plan item 1).

### 1.3 Elastography: a force proxy, kept separate

Normalised profile (*derived* from `grinspan2023` Table 1). Each muscle's modulus at x % MVC above its value at rest, divided by its rise to 30 % MVC; mean of the two trials; ± the trial-1 SD over the same rise.

| % MVC | 5 | 10 | 15 | 20 | 25 | 30 |
|---|---|---|---|---|---|---|
| biceps | 0.01 ± 0.07 | **0.05 ± 0.08** | **0.15 ± 0.16** | 0.38 ± 0.21 | 0.72 ± 0.21 | 1 |
| brachioradialis | 0.06 ± 0.08 | 0.43 ± 0.26 | 0.82 ± 0.28 | 0.96 ± 0.23 | 1.01 ± 0.15 | 1 |
| brachialis | 0.50 ± 0.40 | **0.86 ± 0.36** | 1.02 ± 0.35 | 1.06 ± 0.34 | 1.02 ± 0.38 | 1 |

- `bouillard2012`'s abstract reports the same shapes in 10 subjects (posture unknown), so it is printed, not pooled.
- **Reading (judgement).** If modulus tracks force (`bouillard2011`, hand muscles; `barron2022`, brachialis against fine-wire EMG), then at low torque in supination brachialis and brachioradialis carry most of the load and biceps very little.
- **The conflict with EMG.** `naito1998` has brachioradialis nearly silent in supination (11 %Max at 7.2 N·m) and biceps as active as brachialis.
  - Candidate reasons, none tested:
    - the modulus of a pennate deep muscle includes fibre rotation, and brachialis's architecture saturates above ~30 % MVC (`hodges2003`, abstract);
    - posture;
    - EMG measures drive and SWE force.
  - The two are kept as **two separate test families**, never averaged.

### 1.4 Printed, not pooled

| Source | Reason |
|---|---|
| `chen2025bmc`, `chen2026fphys` | raw µV; amplitudes cannot be compared between muscles |
| `kleiber2015`, `date2021` | no load, or not normalised to MVC; no brachialis in Kleiber |
| `staudenmann2009`, `rudroff2008`, `staudenmann2015` | no per-muscle %MVC printed (abstract, or pooled values) |
| `buchanan1989`, `vanzuylen1988jn`, `funk1987`, `praagman2010`, `jamison1993` | abstract only (journals refused automated fetches); `jamison1993` is maximal and has no brachialis |
| `bouillard2012` | abstract; posture unknown |

## 2. Question 2: how published models resolve flexor sharing

The helper's table, with read depths. The lane re-read `vanwijk2011` and `gastaldi2021` and checked the abstracts of `buchanan1996`, `praagman2006`, `praagman2010`, `praagman2003` and `kawakami1994`.

| Approach | Source (read) | Against what | Agreement |
|---|---|---|---|
| SO: Σforce², Σstress², Σstress³, Σ(F/F₀)², fatigue | `buchanan1996` (abstract) | EMG against load direction, 11 elbow muscles | none adequate at the elbow; cost choice made little difference; not explained by parameter errors |
| SO: minimum stress vs an energy-related cost (Delft model) | `praagman2006` (abstract) | NIRS oxygen use, 4 subjects | stress matched triceps, under-predicted flexors; energy cost "far better" |
| Energy-related cost (Delft) | `vanwijk2011` (full, MSc) | MVC-normalised EMG, elbow 70–130°, forearm neutral, 5–15 N·m | R² **BL 0.0009, BS 0.045, BR 0.30, BA 0.27**; flexor mean 0.15, 0.19 at the best weights |
| Σ(stress)ⁿ, Σ(F/F₀)ⁿ with and without bounds | `challis1997` (abstract, helper) | realism only | unrealistic forces without constraints; bounds reached at submaximal effort |
| min/max | `rasmussen2001` (abstract, helper) | numerical | the limit of power criteria |
| Computed muscle control (OpenSim) | `gastaldi2021` (full) | surface EMG, 1 man, 50/76/108°, 0/2/4 kg | model − EMG: BL −0.07 to +0.22, BS 0.01 to 0.23, BR 0.04 to 0.12; good at 0 kg, worse with load; brachialis not recorded |
| EMG-driven (moment-tuned) | `buchanan2004` (full, helper); Manal 2002, Hou 2016, Saul 2015 (`saul2015`) (helper) | joint moment or angle | shares not validated; brachialis often driven by the biceps signal (Hou 2016, `saul2015` Table 4) |
| Continuum, two muscles with contact | `rohrle2017` (abstract), `sprenger2015thesis` (full) | — | biceps and triceps against the humerus, not muscle against muscle; contact lowers peak biceps moment ~8 % (24.28 → 22.22 kN·mm, thesis 9.1.3, helper) |
| Continuum, five muscles with muscle–muscle contact | `avci-rohrle-2024` (full, helper) | — | no contact-off run, no force shares |
| Biceps alone; graphics models | `blemker-delp-2005`, Teran 2005, Lee 2009 (helper) | — | no shares |

- **Parameter sets alone move the SO split** (*derived* by the helper, checked by the lane for `holzbaur2005`):
  - Σa² shares with `holzbaur2005`'s forces and mean moment arms: BL 39, BS 19, BA 25, BR 17 %.
  - With MoBL-ARMS's (`saul2015` Table 3): about 30 / 11 / 38 / 21 %.
- **Contact between biceps and brachialis bodies:** no model reports how it changes force shares, and no study measures it. `yoshitake2018` is the only human evidence of mechanical coupling across that plane (passive, abstract).

**Reading (judgement).**
- The field has no sharing criterion validated against elbow-flexor EMG or force proxies.
- The best-documented attempts explain at most about a third of the flexors' EMG variance.
- Kenoma's Σa² is the field's default, with the same unvalidated status. The book chapter already says so ("a reasoned choice, not a measured fact").

## 3. Question 3: physical or numerical, and the tests

### 3.1 Which part is indeterminate

- **Activation split: determinate, but off the measurement.** Σa² with fixed capacities has one minimum.
- **Force split in the bodies: not determined by the model as built.** P20's runs differ by 10⁻⁵–10⁻⁶ in one solver constant; the spread is saturated (as large at 10⁻⁶ as at 10⁻⁵). The long head ends at 22–40 N and brachialis at 166–186 N, while the end moments agree within ±0.07 N·m.
  - The biceps lies on brachialis with frictionless contact (all 36 pairs of the nine bodies, `tissue-round18.md` 3.1), under a fascia sleeve that touches frictionlessly.
  - Sliding of the biceps over brachialis along the fibres is then resisted by nothing but the bodies' own bindings and shape **(judgement)**.
  - A nearly neutral direction makes the balance ill-conditioned: small differences early in the path pick different end points.
- **In vivo.**
  - The split differs between people: `praagman2010` (abstract); `staudenmann2009` (brachialis pairs correlate 0.26–0.85 across subjects); `naito1998` (regression r 0.44–0.81 over 9 subjects); Naito et al. 1994, Tohoku J Exp Med 173:259 (abstract read, not registered: each person "has an individual use of the biceps").
  - Within a person it repeats across identical trials: SWE shape r 0.85–0.94 (`bouillard2012`, abstract); ICC 0.89–0.97 (`grinspan2023`).
  - No trial-to-trial SD of a force share was found.
  - **So the measured indeterminacy is between subjects. The model's is within one subject, under a numerical perturbation: numerical in kind (judgement).**
  - The between-subject spread does *not* license a run-to-run spread, because each run is the same subject.

### 3.2 Proposed like-for-like acceptance tests (none built; owner rule: never loosened)

**T1 — activation ratios in `naito1998`'s posture** (line model, the controller's sharing).
- Setup: shoulder flexed 90°, upper arm horizontal, elbow held at 90°, forearm supinated, then pronated. An external extension moment at the distal forearm of 2.4, 4.8 and 7.2 N·m, gravity's moment on the vertical forearm being nil. Static hold, activations from `share_load`.
- Pass (supine): BA/BL in 0.30–1.20 at 7.2 N·m and 0.36–1.80 at 4.8; BS/BL 0.17–0.95 and 0.06–1.19; BR/BL 0.04–0.58 and 0.00–0.89; BR/BA 0.07–0.76 and 0.00–0.80 (section 1.2).
- Pass (prone, sign test): BA/BL > 1 and BR/BL > 1 at 4.8 and 7.2 N·m. The prone means are 10.6 and 8.8 for BA/BL. Prone SDs were not read; read them before building.
- **Expected:** BA/BL and BR/BL fail in supination. At 110° the curl gives 2.15 and 1.47 **(judgement: angle and shoulder differ; the gap is about twice the window's upper bound)**.
- **Derived constraint:**
  - Under any unweighted cost Σaᵖ (p > 1), aᵢ/aⱼ = (kᵢ/kⱼ)^(1/(p−1)), which is ≥ 1 whenever kᵢ ≥ kⱼ.
  - With the curl's capacities (BR/BL k-ratio 1.47), p = 2, 3, 4 and 10 give BR/BL 1.47, 1.21, 1.14 and 1.04. **No power of the activation can bring BR/BL into 0.04–0.58.**
  - min/max (p → ∞) gives 1 for every ratio, which passes BA/BL only.

**T2 — absolute normalised activation per muscle, same posture.**
- Pass: each muscle's activation within `naito1998`'s mean ± SD at 4.8 and 7.2 N·m. For example, supine 7.2 N·m: BL 26–70, BS 13–41, BA 22–50, BR 4–26 %Max (read off).
- This also tests the model's strength. The curl's ×1.33 model-error factor would show here, not in T1.
- Caveat: EMG %Max is not activation one-to-one. Holding them equal is a **(judgement)** used by `gastaldi2021`.

**T3 — elastography profile, `grinspan2023`'s posture.**
- Setup: shoulder and elbow at 90°, forearm supinated; isometric moment at 5–30 % of the model's own maximal flexion moment in that posture.
- Model quantity: each muscle's force at x %, minus at rest, over its rise to 30 %.
- Pass: within the table of section 1.3 (±1 SD), at 10 and 15 % MVC for every muscle.
- **Derived expectation for Σa² with fixed capacities:** every muscle's force rises in proportion to the moment, so the profile is 0.33 at 10 % and 0.5 at 15 % for all.
  - Biceps fails at 10 % (0.33 against 0.05 ± 0.08, 3.5 SD) and at 15 % (0.5 against 0.15 ± 0.16).
  - Brachialis is 1.5 SD low at 10 %.
- T1 and T3 cannot both be passed by the measured means unless the model reproduces the EMG–SWE difference (section 1.3). That is a research question, not a reason to drop either test.

**T4 — determinacy of the tissue force split** (a numerical criterion, not a measurement).
- Over P20's band runs (`tools/research/p20/curl_band.py`), the spread of each elbow body's end pull should be below a stated fraction of its pull, for example 2 %.
- No measured within-subject trial-to-trial force SD exists, so the margin is a **(judgement)** to be set with the owner. Today BL spreads 18 N of 22–40 N (~60 %).

**T5 — transverse press against force loss** (analogue, labelled as such).
- Press an active elbow body with a sling-like external load of 59 and 108 N over ~15 cm of its length, at fixed activation, and compare its pull loss with `siebert2018`: −3.2 ± 4.8 % (n.s.) and −4.8 ± 7.0 %. That study had 15 young men, tibial-nerve stimulation and a calf sling.
- Not the same muscle or load path. It bounds a mechanism, it is not a target for the arm **(judgement)**.

### 3.3 What a controller or sharing rule would need, from measured criteria and without calibration

- **To pass T1 in supination,** the rule must activate the long head of biceps at least as much as brachialis, and brachioradialis at a quarter of either. Brachioradialis has the larger capacity relative to biceps in the curl (*derived*), so this rules out every unweighted activation or stress power law.
- **Rules that come from measurement rather than fitting:**
  1. `praagman2006`'s energy-related cost (validated against oxygen use, abstract).
  2. A min/max or high-power cost (fails BR/BL, *derived*).
  3. Supination demand. The curl holds the forearm's rotation fixed, but a real supinated hold of a weight in the hand needs a supination moment when the load's line passes off the forearm axis. That recruits biceps over brachioradialis (`buchanan1989`, `jamison1993`, abstracts).
     - **This is the most promising measured mechanism (judgement):** the controller currently balances only the elbow's flexion. Whether the held forearm joint's moment enters `share_load` is to be checked; `HELD_JOINTS` includes `forearm_pronation`.
     - If the grasped load creates a pronating moment that the forearm must resist, biceps (a supinator) and pronator teres would share it.
     - If brachioradialis turns a supinated forearm toward mid-position, as anatomy texts commonly state (not checked against a measurement here), it would then be **penalised** in supination, which is what `naito1998` measured **(judgement)**.
  4. EMG-informed sharing, with brachialis's activation set to a measured fraction of the biceps's. This is calibration against the same data, so not allowed as the default; it is usable only as a labelled variant.
- **To pass T4,** the biceps–brachialis interface must not leave a neutral sliding direction.
  - R14i's measured loose-tissue law (`sliding_loose`: k_t ≈ 2 × 10⁶ Pa/m, τ_max ≈ 300 Pa) gives a restoring shear for the first ~0.15 mm and a bounded drag beyond. Whether that drag removes the ill-conditioning is not known; it saturates **(judgement)**.
  - A tied normal (`sliding`) would also stop the press. Brachialis can then no longer be pushed into by more than the penalty allows.

## 4. Question 4: the biceps–brachialis interface and the 1.00 mm press

- **Law used now.**
  - The nine elbow bodies' 36 pairs are "kept apart by contact" (frictionless penalty contact; `models/arm/tissue-interfaces.toml` header; `tissue-round18.md` 3.1).
  - The curl's check fails a paired muscle surface deeper than 1.00 mm. Tissue round 20's long head reaches that limit at 0.75 s.
  - R22b's laws (`bonded`, `sliding`, `sliding_loose`, `touching`) are written only for the forearm's future bodies.
- **Measured data on this interface (beyond R14i, `r14i-intermuscular-sliding.md`):**
  - No measurement of biceps–brachialis slip, shear stiffness or strength exists. A search this round (Europe PMC, one query family) found only Pirri et al. 2026's ultrasound (J Ultrasound Med 45:2119) of the brachial fascia, which says nothing of the plane between the two muscles (not registered; full text read for that point only).
  - `yoshitake2018` (abstract): passive coupling exists. Pronating the forearm stiffens biceps and slackens resting brachialis, most distally at 160°.
  - Muscles pressed transversely lose some force:
    - human calf −4.8 ± 7.0 % under 108 N (`siebert2018`, full);
    - rat gastrocnemius −4.8 to −12.8 % at 13–53 kPa (`siebert2014`, abstract);
    - −7.5 to −14.1 % rising with the total load, not with local pressure (`siebert2016`, abstract).
- **What the model does with the press** (*model*):
  - Round-17 volume: biceps long on brachialis with 90.5 N, the biceps's pull 108.5 → 30.8 N (−72 %) and its lever 32.9 → 20.4 mm (`tissue-round18-volume.md` 2.3).
  - Tissue round 20: brachialis 171 → 142 N (−17 %) as the press reaches 1.00 mm, with more activation.
  - Leaving the pair out gives the biceps its moment back, but brachialis bulges onto pronator teres (77.1 N).
- **Reading (judgement).**
  - In vivo, a muscle pressed by its neighbour loses at most about 15 % of its force (analogue data). It does not lose most of its pull, and it does not let a neighbour sink into it: the plane between them is loose tissue that slides.
  - The model's losses arise from the contact pushing the bodies' bindings and levers (the biceps's lever shrinks by 38 %), not from fibre mechanics. The fixed-shape contact pair is the likely seat of both the indeterminacy (section 3.1) and the "more activation, less pull" loop.
  - The measured data favour an interface that **transmits normal pressure and slides with small, bounded shear** (`sliding_loose` with a tied or touching normal), over frictionless contact that can store a press as lost pull. That is R14i's recommendation, now with a concrete symptom.
- **What remains unmeasured:** everything specific to this plane (data requests).

## 5. Ranked plan

1. **Build T1, T2 and T3 on the line model** (no tissue; the strength-test machinery of `biomech_arm::strength` sets postures).
   - Measured posture and loads from `naito1998` and `grinspan2023`; pass windows as in section 3.2; comments citing this report.
   - Expected to fail T1 (BA/BL, BR/BL) and T3 (biceps). Record the failures; do not loosen.
   - Cheap: a static share per posture.
2. **Check whether the held forearm's pronation moment enters the controller's sharing** (`HELD_JOINTS`, `LineMuscles::controller_state`).
   - If not, measure the grasped 2 kg's moment about the forearm axis in the curl. If it is nonzero, balancing it is a measured mechanism (`buchanan1989`) that may move BR/BL in the right direction without calibration.
   - Report T1 before and after.
3. **Measure the contact's force-loss mechanism (T5 analogue).**
   - One body under a sling load at fixed activation, compared with `siebert2018`.
   - Then the biceps–brachialis pair's press in the curl, split into lever change, binding load and fibre stress.
4. **Stage `sliding_loose` (R14i values) on the biceps–brachialis pairs** as a variant (`models/arm/variants.toml`).
   - Run the P20 band (T4) on it and on the default: at least three perturbed runs each.
   - Adopt only if T4's spread falls and the curl's claim and contact checks still pass. It is not a calibration: the law's values are R14i's measured-analogue values.
5. **Evaluate other sharing criteria against T1–T3 as they stand.**
   - Candidates: `praagman2006`'s energy cost, Σa³, Σstress², min/max.
   - Switch only if one lands inside every window it was not fitted to. Otherwise keep Σa² and state the failing tests in the book (`load-sharing.md` already calls Σa² a reasoned choice).
6. **Book:** once item 1's numbers exist, add a short "Check against measurement: individual muscles" passage to `load-sharing.md` with `naito1998`'s supine and prone pattern and the test's result. Not written here; the numbers do not yet exist.

## 6. Data requests (listed in `data-requests.md`; nothing sent)

- **Library or blocked open copies:**
  - `buchanan1989` and `vanzuylen1988jn` (J Neurophysiol; free on the journal's site, refused to tools): per-muscle EMG with fine-wire brachialis under flexion and supination torques.
  - `bouillard2012` (HAL hal-03409845, bot check): posture and per-muscle modulus.
  - `funk1987`, `basmajian1957`, `praagman2010`, and Hunter et al. 2003 (J Appl Physiol 94:2439, a fatiguing hold; not registered).
  - `rudroff2008` (per-muscle intramuscular %MVC at 20 % MVC).
- **Researchers:**
  - The Delft group (Veeger, Chadwick): Praagman 2008's raw EMG set, which has brachialis at 70–130°, forearm neutral and 5–15 N·m. It would add a second like-for-like study at the curl's 110°.
- **New measurement** (none exists):
  - Fine-wire brachialis with surface biceps and brachioradialis, and SWE of all three, in the same people. Holding 1, 2 and 3 kg in the hand at 90° and 110°, forearm supinated, neutral and pronated, shoulder at 0° (the curl's posture). Both sexes, 15–20 adults, with the forearm's rotation moment recorded.
  - This would settle the EMG–SWE conflict and give a like-for-like window at the curl's own posture.

## 7. What was done, and checks

- Read: `writing-common.md`, P20, tissue round 20 (branch), tissue round 18 and its volume report, R14i, the load-sharing chapter, `tissue_elbow.rs`, `control.rs` and `task.rs` (reading only), `tissue-interfaces.toml`, `arm.json`.
- Downloads: `local/research-data/r35a/` (`naito1998`, `vanwijk2011` and `gastaldi2021` PDFs and extracted text; not committed). The helper left its downloads in `/tmp/r35a_*`, outside `local/`, and used two sub-helpers of its own, against the one-helper rule. Its read depths are recorded per source.
- Registered 25 sources in `reference/sources/r35a.toml` (`yoshitake2018` was registered meanwhile by lane ST1, `soft-tissue-st1.toml`; mine was dropped at the merge).
- `python3 tools/book/sources.py check`: run after the final merge, 2,332 sources ok. `mdbook build book`: run before hand-back (text renders; lab widgets absent, as expected).
- **Not run:** cargo, the workspace tests, the full book build (`./book/build.sh`) and labcheck (low-resource mode; the lead runs them later).
