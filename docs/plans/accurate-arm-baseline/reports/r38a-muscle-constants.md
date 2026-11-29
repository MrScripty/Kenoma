# R38a: the muscle model's constructed constants — excitation-to-force timing, force–velocity, tendon strain, relaxed shear moduli

Research lane R38a, 2026-11-28, on branch `worktree-agent-af14cf95f54aee453`, from `feature/accurate-arm-baseline` at `d20fc846`.

- One research helper read the tendon and elastography literature (questions 3 and 4). Its readings are marked "(helper)". The lane re-read loren1995's strain row and the registered grinspan2023 values.
- Downloads went to `local/research-data/r38a/` and `local/research-data/r38a-helper/`. Nothing is committed from either.
- The arithmetic is in `tools/research/r38a/r38a_constants.py`, run with `python3 -I`, about 15 s. Its output is in `out_r38a_constants.txt`.
- No cargo, build, test or simulation was run (low-resource mode). No model value or default was changed. The full book build and labcheck were not run.

**The brief.** The task covered four gap entries (`models/arm/register/gaps.toml`):
- rank 15: the tissue model's muscle and tendon shear moduli;
- rank 16: the activation time constant and the blend's sharpness;
- rank 18: maximum shortening velocity and the curve constants;
- rank 21: tendon strain at peak force.

Passive force–length is R29a's and is not redone here.

**Labels.**
- *Measured*: a printed value, with its registry id. New ids are in `reference/sources/r38a.toml`.
- *Derived*: our arithmetic, with how it was done.
- *Judged*: a reading of the evidence that no number states.
- *Model*: a value from the spec or code.

**Words.**
- **Vmax**: maximum shortening velocity, the speed of an unloaded fully active fibre, in optimal fibre lengths per second (L0/s).
- **a/F0**: the curvature of Hill's hyperbola. The smaller it is, the faster force falls with speed.
- **Q10**: the factor by which a rate rises for 10 °C of warming.
- **EMD**: electromechanical delay, the time from a muscle's electrical signal to the start of its force.
- **Twitch contraction time**: the time from the onset of an evoked twitch's force to its peak.
- **SWE**: shear-wave elastography. Ultrasound times a shear wave across the muscle, and the shear modulus follows as μ = ρc².
  - Some scanners display a Young's modulus E = 3ρc² instead; dividing by 3 gives μ.
- **Toe region**: the low-force start of a tendon's curve, where it stretches easily.

## Summary

| Constant (gap rank) | Model | Best evidence found | Model in SD | Proposed | Label |
|---|---|---|---|---|---|
| Vmax (18) | 10 L0/s, assumed | No measured human whole-muscle Vmax per L0 at 37 °C. Fibres at 15 °C carried to 37 °C under three published Q10s, over arm fibre-type areas: **2.2–8.8 L0/s**, middle route 5.1–7.5. In vivo elbow flexion at 180°/s (`freylaw2012`) is matched at 5.4–7.3. | above every derived value; +0.6 to +1.2 SD on the elbow at 180°/s | **6 L0/s** | derived |
| a/F0 (18) | 0.22 (`jones2006`) | No elbow-flexor curvature read (`wilkie1949` and `dekoning1985` are blocked or paywalled). A composite of two fibre types makes the whole-muscle curve more curved (0.13–0.21), but that rests on an assumed fibre curvature. | — | keep 0.22 | measured |
| Eccentric plateau (18) | rises to 1.79 at v = +1 | Stimulated human knee extensors plateau at **1.4** of isometric beyond 1.57 rad/s (`dudley1990`, n 8). Isolated and stimulated muscle range 1.2–2.4 (`hahn2018`). | at 1.57 rad/s the biceps gets 1.14 with Vmax 10, 1.22 with 6 | keep the form; it moves nearer 1.4 once Vmax is 6 | judged |
| Activation time (16) | 15 ms, assumed | Not measurable directly. Twitch contraction time: biceps 41–43 ms (`kohn2018`, 11 men), wrist flexors 52–68 ms (`behrens2019`, 18 men), triceps 76–84 ms (`zoughaib2026`). Evoked EMD 9–12 ms; fascicle motion starts 3.9–5.6 ms after the stimulus (`behrens2019`, `hug2011`, `lacourpaille2013`). | no distribution | fit to `kohn2018`'s time to peak, as the deactivation was fitted | derived (a fit, to be run) |
| Forearm tendon strain (21) | 3 / 5 / 4 % | **`loren1995` read in full**: all five wrist movers' strain, stress and moduli at P0. Carried to the model's 58.7 N/cm²: ECRB 2.9, ECRL 2.6, ECU 3.1, FCR 3.3, FCU 5.0 %. | ECRB +2.5, ECU +1.3, ECRL +1.2, FCR +0.7, FCU +0.1 SD | per-tendon values | derived |
| Brachialis, rotator cuff, deltoid tendon (21) | 4.9 %, assumed | No in vivo strain at maximal contraction found. Supraspinatus speckle strain 3–17 % at an undefined effort (`kim2011sst`). | — | keep, still assumed | — |
| Biceps tendon (21) | 11 % | `ohta2004`: 10.9 ± 2.6 mm at 80 % MVC in 8 men; agrees with `calkins2026`'s 9–11 mm at 100 % in women. No resting length is given. | — | keep | measured |
| Muscle shear modulus (15) | 5.23 kPa (`eby2015`, biceps) | Relaxed arm muscles near slack: 8 groups, 179 subjects, n-weighted **6.08 kPa**. Brachialis 7.69 (n 18); brachioradialis 5.53; ECRB about 6.5; forearm flexor–pronators about 7.7. | −0.8 SD against brachialis (`grinspan2023`); −0.2 against brachioradialis | per muscle where measured; 5.23 kept for biceps | measured or derived |
| Tendon shear modulus (15) | 50 kPa, chosen | No tendon value found. Ligament analogues: porcine MCL in simple shear **0.66 ± 0.37 MPa** (`henninger2015`); human MCL up to 1.72 MPa (`weiss2002`). The model's own ligament law C1 1.44 MPa means μ = 2.88 MPa. | 13–58 times below the analogues | a sensitivity run first, then an analogue | analogue |

**Also found:**
- The spec's tendon note and the tendon register entries still reckon the in vitro strains at 50.8 N/cm². The model's specific tension is now 58.7 N/cm² (`spec.toml [specific_tension]`), so the load ratio is 2.61, not 2.26 (section 3.2).
- `wang2021deltoid`'s registered values (3.48 / 3.66 m/s at 0°) are its Table 2 reliability values. The helper reads Table 4, by sex and side at 0°, as 2.59–2.90 m/s. This needs one look at the paper.

## 1. Excitation-to-force timing (gap rank 16)

### 1.1 What the model does

- `crates/biomech/src/muscle/activation.rs` follows De Groote 2016's first-order law with activation-dependent scaling. The spec gives τ_act 15 ms, τ_deact 68 ms and a blend sharpness of 10 (`spec.toml [activation]`).
- The scaling makes the effective constants depend on the activation a (*derived*, script part 3):

  | a | rise time constant | fall time constant |
  |---|---|---|
  | 0 | 7.5 ms | 136 ms |
  | 0.5 | 18.8 ms | 54.4 ms |
  | 1 | 30 ms | 34 ms |

- A full step of excitation takes activation to 0.5 in 9.5 ms and to 0.9 in 48.8 ms. A full release takes it to 0.5 in 30.3 ms and to 0.1 in 160 ms.
- The Hill fibre has no cross-bridge dynamics of its own, and the model has no explicit delay. Everything between excitation and force is therefore activation dynamics plus tendon stretch.
- **Like for like.** It follows that the like-for-like measurement is the whole-muscle evoked twitch, not an "activation" read off EMG. That is how the deactivation was fitted: to `arney2025`'s potentiated doublet half-relaxation, with `kohn2018`'s potentiation (test `muscle_dynamics.rs`).

### 1.2 Measurements

| Source | Muscle | Subjects | Method | Rise | Relaxation | EMD |
|---|---|---|---|---|---|---|
| `kohn2018` (full, registered) | elbow flexors, stimulation over the biceps belly | 11 men, 23 ± 3 y | elbow 110° (180° = straight), supinated; single twitches rested and potentiated | time to peak 41.3 ± 6.6 ms rested, 42.8 ± 7.7 potentiated. Peak rate of rise 1.3 ± 0.6 and 2.0 ± 0.9 N/ms over peaks of 22.1 and 34.9 N: **59 and 57 s⁻¹** (*derived*) | HRT 42.2 ± 23.0 and 37.3 ± 21.6 ms | — |
| `behrens2019` (full, new) | wrist flexors (median nerve) | 18 men, 26.8 ± 3.8 y | wrist −30°, 0°, +30° | contraction time single 68.2 / 67.3 / 63.4 ms; potentiated 56.6 / 53.6 / 51.8 ms; 100 Hz doublet 77.1 / 73.0 / 71.9 ms (SD 4–9) | HRT single 63.2 / 57.6 / 52.0 ms | 9.0–11.6 ms (single), 8.2–10.7 ms (potentiated) |
| `zoughaib2026` (registered) | triceps | 18 (15 M), 27 ± 8 y | percutaneous, elbow 90° | 84 ± 7 ms rested, 76 ± 9 potentiated | 63 ± 13 / 58 ± 8 ms | — |
| `arney2025` (registered) | elbow flexors | 14 young men | potentiated 100 Hz doublet | peak rate 348.6 ± 107.2 (unit printed as N·m/ms; N·m/s implied) over 15.1 N·m: 23 s⁻¹ if N·m/s (*derived*) | HRT 66.1 ± 10.6 ms | — |
| `lacourpaille2013` (registered) | biceps | 10 men | evoked; supersonic imaging | fascicle motion 3.9 ± 0.2 ms after the stimulus | — | 11.1 ± 1.7 ms at 90° |
| `hug2011` (abstract, new) | biceps | 9 | evoked; ultrafast ultrasound | fascicle onset 5.57 ± 1.37 ms, junction 5.47 ± 1.38 ms | — | about 10 ms |
| `sanchez2015` (registered) | posterior deltoid, one motor unit | 1 | intramuscular | 71 ± 4 ms | 117 ± 8 ms | — |

**EMG-to-force identification.**
- No study fitted activation or deactivation time constants to human arm-muscle EMG and force and printed them.
- `desplenter2018` (6 adults) quotes "5–40 ms and 20–70 ms" for elbow muscles. That is second-hand, and its own fits are not tabulated.
- `potvin2004` (25 subjects, biceps) is a lead only: one optimal EMG smoothing of about 1.6 Hz, seen in a search snippet, not read.
- EMG-driven model calibrations fit these constants with a free delay and filter coefficients, so their values are not measurements of the active state. *(judgement)*

### 1.3 Reading

- **(judgement)** The activation rise constant is not separately measurable in humans. EMD (9–12 ms) and the start of fascicle motion (4–6 ms) bound the delay before force, not τ_act.
- The like-for-like target is the twitch's rise, which the model reproduces from its excitation pulse, τ_act, τ_deact and the tendon.
- `kohn2018` gives time to peak, rise rate, relaxation and potentiation for the same 11 men, in the same stimulation over the biceps belly that the model's twitch test reproduces (biceps and brachialis, `todd2003`).
- The single twitch relaxes faster (HRT 37–42 ms) than `arney2025`'s doublet (66 ms). A doublet's second pulse prolongs the calcium transient, so the two are not interchangeable. The deactivation fit stays on the doublet.

**Proposal (derived, to be run).**
- Add the twitch's time to peak to the test's outputs.
- Fit τ_act jointly with the pulse so that the model's potentiated twitch peaks at `kohn2018`'s 0.163 of MVC at 42.8 ms (SD 7.7), with τ_deact held at its fitted 68 ms.
- If no τ_act reaches 42.8 ms with the square pulse, report that: the model's twitch shape would then be the limit, not the constant.

The smoothing (10) is a numerical choice and stays a numerical setting.

**Dependence:** low (gap text: the whole-arm strays did not change with a hundred-fold faster activation).

## 2. Force–velocity (gap rank 18)

### 2.1 Maximum shortening velocity

**No measured Vmax per optimal fibre length of a human arm muscle at body temperature exists in what could be read.** The pieces are these.

| Source | What | Values | Like for like? |
|---|---|---|---|
| `degens2025` (registered) | skinned vastus lateralis fibres, men 18–25 y, 15 °C | type I 0.373, type II 0.939 L/s | fibre scale, cold |
| `lionikas2006` (abstract, new) | in vitro motility speed of human myosin by type, 15–35 °C | Q10 type I 2.09, IIa 1.85, IIax 1.60 | a temperature coefficient of motility, not of fibre Vmax |
| `deruiter2000` (abstract, new) | in vivo adductor pollicis, stimulated, 22.2–37.1 °C | Vmax Q10 like the speed parameters': about 2.0 above 25.6 °C, about 3.5 below | whole muscle, in vivo, the right temperatures |
| `bottinelli1996` (abstract, registered) | skinned human fibres | Vmax Q10 5.88 over 12–22 °C | cold range only |
| `james2025` (registered) | arm and shoulder fibre types, meta-analysis | type I area 39.0 % (men), 43.6 % (women) | yes, for the weighting |
| `srinivasan2007` (**now read in full**) | 14 shoulder muscles, 4 male cadavers | SO area 29–57 % by muscle; Vmax 1.2–1.8 L0/s | its velocities are Larsson and Moss's at **12 °C**, never carried to 37 °C, so its Vmax is not like for like |
| `kubo2023` (full, new); `hauraix2015` (registered) | medial gastrocnemius fascicles, maximal voluntary, near-unloaded | 251 ± 40.5 mm/s (14 men); 294 mm/s mean, 340 instantaneous | in vivo, 37 °C, but a leg muscle; fascicle length not printed, so not per L0 |
| `chow1999` (abstract, new) | wrist flexors, 4 subjects | the shortening velocity falls with activation | the model keeps one Vmax at every activation |

**Derivation** (*derived*; script part 1).
- Carry each fibre type from 15 to 37 °C. Then combine type I and II over the arm's area fractions in two ways:
  - **(a)** the area-weighted mean, `srinivasan2007`'s rule;
  - **(b)** one Hill curve fitted to the sum of the two types' curves, each given a/F0 0.22. That is an **assumption**: fibre curvature at 37 °C is not measured.

| Temperature route | Type I / II at 37 °C (L/s) | Whole muscle (a) | Whole muscle (b) |
|---|---|---|---|
| `lionikas2006` (I 2.09, IIa 1.85) | 1.89 / 3.63 | 2.6–3.1 | 2.9–3.3 |
| `lionikas2006` (I 2.09, IIax 1.60) | 1.89 / 2.64 | 2.2–2.4 | 2.2–2.4 |
| `deruiter2000` (3.5 up to 25.6 °C, then 2.0) | 3.10 / 7.81 | **5.1–6.3** | **6.5–7.5** |
| `bottinelli1996` 5.88 up to 22 °C, then 2.0 (upper) | 3.65 / 9.18 | 6.0–7.4 | 7.6–8.8 |

- The ranges run over five fibre-type sets: `james2025` men and women; `srinivasan2007`'s biceps long head, triceps and posterior deltoid.
- **(judgement)** The motility Q10s are the weakest route for fibre Vmax: motility speed is not shortening speed, and they would make human muscle slower in vivo than any whole-muscle measurement.
- The `deruiter2000` route is the only one that uses a whole human muscle at 22–37 °C. Its value below 25.6 °C is applied from 15 °C, an extrapolation.

**Cross-check against the arm in vivo** (*derived*; script part 2; not a fit, because `freylaw2012` is a strength test).
- Men's elbow flexion at 90° (`freylaw2012`, 30 men) is 29.2 ± 8.8 N·m at 180°/s against 60.3 ± 12.6 N·m isometric: ratio 0.484.
- The model's four flexors were given `holzbaur2005`'s F0 and L0, either `murray2002`'s peak moment arms or `holzbaur2005`'s average moment arms, a/F0 0.22, and a rigid tendon (fair during the constant-velocity window). Their fibre speeds are 0.7–1.4 L0/s.

  | Vmax (L0/s) | Torque at 180°/s, peak moment arms | Average moment arms |
  |---|---|---|
  | 4 | −1.2 SD | −0.6 SD |
  | 6 | −0.4 SD | +0.2 SD |
  | 10 (model) | +0.6 SD | +1.2 SD |
  | ratio matched at | 7.3 | 5.4 |

- Caveats:
  - Voluntary activation may fall at speed, which biases the matched Vmax low.
  - The comparison ignores the forearm's inertia within the isokinetic window.
- It agrees with the `deruiter2000` route, not with the motility route.

**Proposal: Vmax = 6 L0/s** (*derived*). This is the `deruiter2000` route's area-weighted value for `james2025`'s men, 5.97, rounded. It is in the middle of the elbow cross-check (5.4–7.3).
- It applies to every arm muscle. `srinivasan2007`'s type fractions move it by only ±0.6.
- The default should stay the Hill-curve form's Vmax, with the 2.2–8.8 range recorded.
- **Question for the owner:** this rests on choosing the in vivo temperature coefficient over the motility one. That is a real trade-off. The motility route would give about 3 L0/s and make the elbow at 180°/s 1.2–1.8 SD too weak.

### 2.2 What is like for like with a whole-muscle Hill model

- **Fibres.** A single skinned fibre's Vmax in fibre lengths per second matches the model's L0/s only if the fibre was at its optimal sarcomere length, and only at 37 °C.
- **Mixed fibre types.** A muscle of mixed types is not one hyperbola. Run in parallel, its unloaded speed is the fast fibres' Vmax. A single Hill fit is therefore a choice: (a) or (b) above.
- **Fascicles.** Ultrasound fascicle velocity (`kubo2023`, `hauraix2015`) is like for like once it is divided by the fascicle's optimal length, and if activation is maximal at high speed. It removes tendon recoil.
- **Joints.** Joint torque–velocity (`freylaw2012`, `dekoning1985`, `wilkie1949`) mixes several muscles' moment arms and fibre lengths, voluntary activation, and in Wilkie's case inertia. It is a model-level comparison, not a parameter.
- **Stimulation.** Stimulated in vivo curves (`jones2006`, `dudley1990`, `deruiter2000`) remove the voluntary-activation confound, but stimulation recruits differently from voluntary drive.

### 2.3 Curvature

- The model's curve is fitted to `jones2006`'s a/F0 0.22 (adductor pollicis, 37 °C). No elbow-flexor value could be read:
  - `wilkie1949` (PMC1392741) is behind a browser proof-of-work check;
  - `dekoning1985` (H for 281 arm flexors) is paywalled; its abstract says H was the same in untrained men, untrained women and athletes.
- The composite fit in 2.1 (b) gives 0.13–0.21. That would make a mixed muscle more curved than its fibres, but it rests on assigning 0.22 to each fibre type, which nothing measures.
- **Keep 0.22.**

### 2.4 Lengthening

- **Measured:**
  - Stimulated knee extensors (`dudley1990`, 8 adults) rose to 1.4 times isometric by 1.57 rad/s, then plateaued.
  - Superimposed stimulation raised voluntary eccentric torque by 21–24 % (`westing1990`, 9 men).
  - Isolated and stimulated preparations give 1.2–2.4 (`hahn2018`, a review).
  - Elbow flexors' voluntary eccentric force exceeded the isometric at 1, 2 and 4 rad/s (`linnamo2006`, 10 men, abstract; values not read).
  - Human skinned fibres reach a similar steady lengthening force in slow and fast fibres (`linari2004`, abstract).
- **Model:** the published curve rises to 1.79 at v = +1 with no plateau.
- In the biceps long head at the in vivo stretch speeds (*derived*, script part 4):
  - Vmax 10 gives 1.09–1.30 at 1–4 rad/s;
  - Vmax 6 gives 1.15–1.42.
- **(judgement)** The model is under the stimulated plateau at practical speeds. Lowering Vmax to 6 brings it to about 1.2–1.4 at 1.6–4 rad/s.
- No human elbow stimulated eccentric plateau was found, so no refit of the lengthening side is proposed.

### 2.5 Left out

- Vmax that changes with activation (`chow1999`).
- The sharp change of slope at zero speed (already in the book chapter).

**Dependence:** not known for this model (gap text). By the cross-check, Vmax moves elbow torque at 180°/s by 0.6–1.2 SD between 6 and 10. Every moving test's concentric force depends on it.

## 3. Tendon strain at peak force (gap rank 21)

### 3.1 loren1995 in full

- The helper found the laboratory's own PDF through the Internet Archive and read it in full. The lane re-read Table 1's strain row.
- **Specimens:**
  - 5 cadaveric arms; age and sex not reported.
  - External tendon only: a 40 mm segment from 10 mm above the insertion, without the aponeurosis.
  - 37 °C saline; loaded linearly to P0 over 30 s; 4th of 5 cycles analysed.
  - P0 = PCSA × 22.5 N/cm². FCU has n = 4.

| Table 1 (mean ± SE) | ECRB | ECRL | ECU | FCR | FCU |
|---|---|---|---|---|---|
| Strain at P0 (%) | 1.99 ± 0.20 | 1.78 ± 0.14 | 2.35 ± 0.30 | 2.48 ± 0.45 | 3.68 ± 0.31 |
| Stress at P0 (MPa) | 4.06 | 2.30 | 3.36 | 3.06 | 3.54 |
| Modulus at P0 (MPa) | 726 | 438 | 722 | 595 | 448 |
| Linear tangent modulus (MPa) | 905 | 604 | 1021 | 858 | 541 |
| External tendon length (mm) | 102.7 | 182.1 | 61.4 | 103.8 | 47.0 |
| Aponeurosis length (mm) | 101.3 | 81.9 | 153.7 | 126.5 | 160.6 |

### 3.2 Carried to the model's peak force

- The model's F0 is PCSA × 58.7 N/cm², 2.61 times `loren1995`'s load. The spec note's 2.26 is stale: it dates from 50.8 N/cm².
- Above P0(22.5) the tendon is near its linear region: transition strains run 3–6 % in supraspinatus slices (`lake2009`).
- So the added stress was divided by the modulus at P0 for a central value, by the linear tangent modulus for a lower bound, and carried in proportion for an upper bound (*derived*; script part 5).

| Tendon | Lower | **Central** | Upper | SD of strain at P0 | Model | Model − central |
|---|---|---|---|---|---|---|
| ECRB | 2.71 | **2.89** | 5.19 | 0.45 | 4.0 (forearm) | +2.5 SD |
| ECRL | 2.39 | **2.62** | 4.64 | 0.31 | 3.0 | +1.2 SD |
| ECU | 2.88 | **3.10** | 6.13 | 0.67 | 4.0 (forearm) | +1.3 SD |
| FCR | 3.05 | **3.31** | 6.47 | 1.01 | 4.0 (forearm) | +0.7 SD |
| FCU | 4.73 | **4.95** | 9.60 | 0.62 | 5.0 | +0.1 SD |

The SDs are SE × √n (*derived*).

**Caveats.**
- **External tendon only.** The model's tendon is everything in series with the fibres, aponeurosis included. The living elbow tendons (`murata2008` 8.2 %, `calkins2026` 11–14 %) are junction displacements and stretch two to three times more.
- If the forearm aponeuroses stretch like that, these central values understate the strain. No in vivo forearm measurement decides it *(judgement)*.
- **Scaling.** The scaling assumes each muscle's model F0 over `loren1995`'s PCSA is 58.7 N/cm². Muscle by muscle, the model's F0 comes from atlas volumes. The like-for-like load ratio is each muscle's model F0 over `loren1995`'s predicted P0; a modelling round can compute it.

**Proposal (derived):**
- per-tendon entries for ECRB 2.9, ECRL 2.6, ECU 3.1, FCR 3.3 and FCU 5.0 %;
- "forearm" (4 %) kept for the tendons with no measurement;
- the 2.26 in the spec note and register corrected to 2.61.

### 3.3 The other tendons

- **Biceps.** `ohta2004` (full, Japanese; helper) measured 10.9 ± 2.6 mm of distal junction displacement at 80 % MVC in 8 men of 22.6 y. That is consistent with `calkins2026`'s women and supports 11 %. No resting length is given, so no strain.
- **Brachialis, deltoid, rotator cuff.** No in vivo strain at maximal contraction was found.
  - The one in vivo supraspinatus series (`kim2011sst`, 15 shoulders) is speckle-tracking strain at an unstated effort: 3.4 % deep to 17.0 % superficial isometric.
  - In vitro supraspinatus studies (`itoi1995`, `lake2009`, `lake2010`, `huang2005sst`) are failure, regional or transverse tests.
  - **Keep 4.9 % (assumed).**
- **Long head of biceps (in vitro).** Modulus 421 ± 212 MPa (`mcgough1996`, registered, abstract).

**Dependence (gap text):** these strains set how far the held arm's tendons stretch and the twitch fit of the deactivation time (biceps). The forearm changes above are within 1 percentage point. They move the wrist's fibre lengths, not the biceps fit.

## 4. Relaxed shear moduli (gap rank 15)

### 4.1 Muscle

**Model:** 5.23 kPa for every muscle's ground substance (`eby2015`, biceps long head, elbow 90°, ages 20–29, n 45).

| Source | Muscle, posture | n | μ (kPa) | Label | Model in SD |
|---|---|---|---|---|---|
| `eby2015` | biceps LH, 90° | 45 | 5.23 ± 1.86 | measured | 0 |
| `grinspan2023` (registered by R35a) | biceps, 0 % MVC, 90°/90° supinated | 13 men | 5.78 ± 3.83 | measured | −0.1 |
| `grinspan2023` | brachioradialis | 13 | 5.53 ± 1.64 | measured | −0.2 |
| `grinspan2023` | brachialis | 13 | 8.40 ± 3.89 | measured | −0.8 |
| `gennisson2010` | brachialis, along fibres | 5 | 5.86 ± 0.20 | measured | −3.2 (narrow spread, n 5) |
| `alfuraih2019` | biceps, young | 26 | 3.80 | derived (ρc²) | — |
| `seo2018` (helper) | ECRB, elbow 90°, wrist neutral | 20 men | 6.52 ± 2.56 | derived (E/3) | −0.5 |
| `hoshika2024` | flexor-pronators, elbow 90° | 44 | about 7.7 | derived (E/3, if E) | about −2 |
| `wang2021deltoid` (helper's Table 4) | middle deltoid, arm hanging | 70 | about 6.7–8.4 | derived (ρc²) | loaded, not slack |
| `perezporta2025` (helper) | supraspinatus, arm at side | 46 | about 12 | derived | loaded |

- n-weighted over the first eight rows: **6.08 kPa** over 179 subjects (*derived*). Brachialis alone pooled: **7.69 kPa** (n 18).
- **Caveats** *(judgement)*:
  1. SWE measures a 100–1000 Hz wave, so its μ includes viscosity and overstates the quasi-static value.
  2. Along-fibre propagation gives the longitudinal shear modulus. The model's cross-fibre ratio (P17) already uses `gennisson2010`'s along and across values.
  3. A little activity raises μ several-fold (`nordez2010`: 21.7 kPa at 3 % EMG), so only EMG-checked rest is clean.
  4. `eby2013` found ex vivo μ ≈ E/5.1, not E/3: E/3 conversions are approximate.
  5. At 90° the biceps is at its slack angle (95°, `lacourpaille2013`), so the 90° values are near slack.
- **Proposal:** per-muscle values where measured, labelled measured or derived:
  - brachialis 7.69 kPa (pooled);
  - brachioradialis 5.53 kPa;
  - ECRB 6.5 kPa (derived);
  - forearm flexor-pronators 7.7 kPa (derived, display unconfirmed);
  - biceps kept at 5.23 kPa;
  - the rest at the pooled 6.08 kPa.

  The differences are within about 1 SD except for brachialis. A sensitivity run should come before the change.
- `eby2013` describes `gennisson2010`'s 5.40–29.54 kPa stretch series as biceps. The registry holds `gennisson2010`'s brachialis (Table 1) and biceps (Table 2) values separately. Worth one look at which series that is.

### 4.2 Tendon

- **Model:** 50 kPa, `blemker2005`'s chosen value for aponeurosis.
- **No tendon matrix shear modulus was found.**
- **Analogues:**
  - porcine MCL in simple shear along the fibres, 0.66 ± 0.37 MPa (`henninger2015`, 8 pairs, room temperature);
  - human MCL rising to 1.72 ± 0.49 MPa (`weiss2002`, abstract);
  - the model's own ligament law, `ellis2006`'s C1 = 1.44 MPa, which is μ = 2.88 MPa for its isotropic term.
- The tendon's ground substance is 13–58 times softer than all three.
- SWE of tendons is guided-wave and saturates (`kim2025elasto`, `brum2014`), so it does not give a matrix modulus.
- **(judgement)** The like-for-like quantity is the fitted matrix coefficient of a transversely isotropic law, as `weiss2002`'s full text fits for the MCL. Until it is read, the analogue with a named source is `henninger2015`'s 0.66 MPa (label: analogue).
- **The dependence is not known.** A tissue sensitivity run (50 kPa against 0.66 MPa) should come before any change. A stiffer matrix also stiffens the solver.

## 5. The model's values against the evidence, ranked by dependence

| Rank | Constant | Dependence (gap text and this report) | Model | Proposed | Model in SD |
|---|---|---|---|---|---|
| 1 | Vmax | not known; the cross-check shows 0.6–1.2 SD on elbow torque at 180°/s, and it moves every concentric and eccentric force at speed | 10 | 6 (derived) | +0.6 to +1.2 (elbow at 180°/s) |
| 2 | Forearm tendon strains | held-arm tendon stretch, wrist fibre lengths | 3–5 % | 2.6–5.0 % per tendon (derived) | +0.1 to +2.5 |
| 3 | Tendon shear modulus | not known, possibly large in the tissue model | 50 kPa | sensitivity run, then 0.66 MPa (analogue) | 13 times below the analogue |
| 4 | Muscle shear modulus | not known | 5.23 kPa | per muscle (measured or derived) | −0.8 (brachialis) |
| 5 | Eccentric plateau | lengthening tests only | 1.79 at v = +1 | keep; follows Vmax | — |
| 6 | a/F0 | applied in M-A | 0.22 | keep | — |
| 7 | Activation time | low | 15 ms | fit to `kohn2018`'s time to peak | — |
| 8 | Brachialis and cuff tendon | held-arm stretch | 4.9 % | keep (assumed) | — |

## 6. Ranked plan

1. **Vmax to 6 L0/s** (derived; section 2.1).
   - First answer the owner question on the temperature route.
   - Then set `MuscleParameters.max_contraction_velocity` per arm through the spec, with its register entry, leaving the OpenSim comparisons on 10.
   - Expected changes:
     - elbow and wrist torque at speed (`freylaw2012` rows, `peleg2025` wrist isokinetic);
     - the curls and lifts;
     - whole-arm reaching;
     - eccentric force at speed (up).
   - Isometric tests are unchanged.
2. **Correct the tendon load ratio and add per-tendon forearm strains** (derived; section 3.2).
   - Change 2.26 / 50.8 to 2.61 / 58.7 in `spec.toml [tendons]` and the register.
   - Add ECRB 2.9, ECU 3.1, FCR 3.3; set ECRL 2.6; keep FCU 5.0.
   - Optionally compute each muscle's own model-F0 ratio first.
   - Expected changes: wrist fibre lengths over motion, wrist strength at the ends of the range.
3. **Tissue sensitivity run on the tendon matrix** (50 kPa against 0.66 MPa) and on per-muscle muscle moduli (section 4). Change them only if the results depend on them.
4. **Fit τ_act to `kohn2018`'s twitch time to peak** (derived; section 1.3).
   - This adds an output to `muscle_dynamics.rs`.
   - Record the fitted value or the shape limit.
5. **Read when a browser is available:**
   - `wilkie1949` (PMC1392741) and `linari2004` (PMC1664769), both behind PMC's check;
   - `leeherzog2002` (PMC2290659);
   - the HAL copies of Lacourpaille 2012, Bouillard 2012 and Hug 2015 (resting moduli of triceps, brachioradialis and others).
6. **Book** (later lane): `force-velocity.md`'s "uncertain by a factor of two" can then cite R38a's 2.2–8.8 range. `tendon.md` can cite `loren1995`'s five tendons. Both only after the model changes are merged and their numbers are pinned.

### Proposed lab (not built)

A "Vmax and temperature" panel on the fibre-load lab. It would show the three Q10 routes carrying 15 °C fibre speeds to 37 °C, and the elbow at 180°/s against `freylaw2012`.

## Sources

- **New, in `reference/sources/r38a.toml`, 28 entries:**
  - timing: `hug2011`, `behrens2019`, `potvin2004`, `desplenter2018`;
  - force–velocity: `lionikas2006`, `deruiter2000`, `chow1999`, `kubo2023`, `dudley1990`, `westing1990`, `hahn2018`, `linnamo2006`, `linari2004`, `leeherzog2002`;
  - tendon: `ohta2004`, `itoi1995`, `lake2009`, `lake2010`, `huang2005sst`, `kim2011sst`;
  - shear: `seo2018`, `perezporta2025`, `rosskopf2016`, `galvao2022`, `eby2013`, `koo2013`, `nordez2010`, `henninger2015`.
- **Upgraded to full:** `loren1995` (measurements.toml) and `srinivasan2007` (muscle-models.toml).
- **Used as registered:** `kohn2018`, `arney2025`, `zoughaib2026`, `lacourpaille2013`, `sanchez2015`, `degens2025`, `james2025`, `bottinelli1996`, `jones2006`, `hauraix2015`, `freylaw2012`, `holzbaur2005`, `murray2002`, `murata2008`, `calkins2026`, `mcgough1996`, `eby2015`, `grinspan2023`, `gennisson2010`, `alfuraih2019`, `hoshika2024`, `wang2021deltoid`, `weiss2002`, `ellis2006`, `blemker2005`, `wilkie1949`, `dekoning1985`.

## Searched and not found

- EMG-fitted activation or deactivation constants of human arm muscles, printed.
- A human whole-muscle Vmax per L0 at 37 °C for any arm muscle.
- Elbow-flexor fascicle velocity at maximal speed.
- A human elbow eccentric plateau under stimulation.
- In vivo strain at maximal contraction of any forearm, brachialis, deltoid or rotator-cuff tendon.
- A tendon matrix shear modulus.
- `loren1995`'s donor age and sex (not reported).

## Data requests

Listed in `data-requests.md`, sections 1.R38a, 2, 4 and 5. None was sent.

## Checks

- `python3 tools/book/sources.py check`: run and passing (see the ledger).
- `mdbook build book`: run.
- Not run: the full book build (`./book/build.sh`), labcheck, any cargo build or test.
