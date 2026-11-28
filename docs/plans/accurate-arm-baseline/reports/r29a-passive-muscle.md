# R29a: the relaxed muscles' measured passive properties, the like-for-like stiffness target, tendon slack lengths and the anterior capsule's thickness

Written 2026-11-28 by research lane R29a on `worktree-agent-a336797d255d8d3b6`, from `feature/accurate-arm-baseline` at `969ffc55` (joint round 19 merged).

**The brief.** Joint round 19 found that the line model's relaxed muscles make the elbow 2.66 N·m/rad stiff about its rest, against 0.96 ± 0.40 (`wiegner1986`) and 1.20 ± 0.17 (`howell1993`). The task was to research the measured passive properties, so that the next implementation round can make `RelaxedMuscles::Passive` the default without calibrating to the test. There were four questions:
1. the measured passive force–length of elbow and forearm muscles;
2. measured passive elbow moment–angle curves through mid-range;
3. which tendon slack lengths are measured, and which muscles matter most;
4. the anterior capsule's thickness.

**How it was done.**
- One research helper read the joint-level literature (question 2). Its readings are marked "(helper)"; its downloads are in `local/research-data/r29a-helper/`. The lane's own downloads are in `local/research-data/r29a/`.
- One small scratch test was built and run once (measure profile, 2 min 28 s at the 45 W limit). It printed each muscle's passive tension, path length and hinge moment from −15° to 140° in three shoulder postures. Its source is kept as `tools/research/r29a/probe_passive_hinge.rs.txt`, not as a test, and its output as `probe_passive_hinge.csv` (the 18 muscles that cross the elbow). No model code or default was changed.
- `tools/research/r29a/r29a_passive.py` (run with `python3 -I`; 6 of 6 checks) reads that output. It reproduces the model's tensions from the curve in `crates/biomech/src/muscle/curves.rs` (to 7e-9), ranks each muscle's share of the stiffness, and recomputes rest, stiffness and the moments beyond straight under passive curves fitted to measurements. Its output is `out_r29a_passive.txt`.
- **A hinge reading.** The script holds the loose coordinates at zero and keeps each muscle's moment arm. For the present curve it gives 72.3° and 2.97 N·m/rad, against the full balance's 72.8° and 2.66. Its stiffnesses are scaled by that ratio (0.894) where they are compared with measurements (**derived**).

**Labels.** "Computed here" marks numbers from the script. **(judgement)** marks a reading of the evidence.

## Summary

| Question | Answer |
|---|---|
| 1. Measured passive force–length | **No arm muscle has a whole-muscle passive curve measured in humans.** The only human whole-muscle curve on the line model's own axes is `persad2021`'s gracilis: in vivo, stress over PCSA, against sarcomere length; 11 patients. Read against sarcomere length / 2.7 µm, it fits f = exp(−9.86 + 19.77 (l − 1)): F0 is reached at l = 1.50, so the strain at F0 is 0.50 with a shape factor of 9.86. Read against muscle-length strain, its rate is 6.49 per unit strain, which is the model's 4/0.6 = 6.67. Fibre and fascicle curves (`debruin2014`, FCU) are not like for like with a whole-muscle element (`bindermarkey2021`: human muscle:fascicle stiffness ratio 7.2). |
| 2. Stiffness target | **Pooled like-for-like target: 1.06 ± 0.34 N·m/rad** (`wiegner1986` + `howell1993`, 32 adults). `wu2018catch` (0.97 ± 0.46, 9 men) agrees but is printed only. The rest angle stays `wiegner1986`'s 73 ± 10°; `wu2018catch` gives 75.0 ± 6.5°. |
| 3. Tendon slack lengths | About the rest angle, the **triceps carries 62 % of the stiffness** (long head 41 %, lateral 15 %, medial 6 %) on an **assumed** operating length (`murray2000`'s 2.1 µm). Brachioradialis carries 27 % (measured during surgery; abstract and second-hand). Brachialis 11 % and biceps 6 % are calibrated to strength. |
| 4. Capsule thickness | Both measurements are of the anterior capsule in fixed cadaver tissue. **Proposed: 1.12 ± 0.47 mm, pooled over 27 elbows** (`fukai2022` 1.3 ± 0.4, micro-CT, 20; `cohen2007` 0.6 ± 0.2, light microscopy, 7). That is 0.86 of today's 1.3 mm. No new elbow capsule tensile data were found. |
| Prediction | **No measured passive curve brings the muscles to the target** (computed here; full-balance estimate): the present curve 2.66 (+4.7 SD); `persad2021`'s fit 0.29 (−2.2 SD); FCU fascicles 4.35 (+9.6). Only an unmeasured strain at F0 of about 1.0 would pass (1.38, +0.9 SD). Choosing it would calibrate to the test. |

## 1. Measured passive force–length

### 1.1 The model's curve (`crates/biomech/src/muscle/curves.rs`)

```
f(l) = (exp(k (l − 1) / e0) − exp(k (0.2 − 1) / e0)) / (exp(k) − exp(k (0.2 − 1) / e0)),  k = 4 (PASSIVE_SHAPE), e0 = 0.6
```

- This is De Groote et al. 2016's passive curve.
- l is fibre length over optimal fibre length. Optimal fibre length is the cadaver fibre length rescaled to 2.7 µm sarcomeres.
- f is passive force over F0, and F0 is PCSA × 58.7 N/cm².
- The curve is zero at l = 0.2, not at l = 1: it gives 1.8 % of F0 at l = 1.0, 0.47 % at 0.8, and 1.0 at 1.6. Its rate is k/e0 = 6.67 per unit of l.
- The tendon slack lengths decide where each muscle sits on the curve (section 3).

**What "like for like" means here.** A measurement can set this curve only if it gives:
- force over PCSA, compared with the model's 58.7 N/cm², because the model's passive force is PCSA × 587 kPa × f;
- against length normalised the way the model normalises it: sarcomere length over 2.7 µm, or muscle length change over optimal fibre length;
- on a whole muscle, because the line element is the whole muscle.

### 1.2 The sources

| Source (read) | Muscle, scale | Subjects | Method | Length reference | Values | Like for like? |
|---|---|---|---|---|---|---|
| `persad2021` (full, registered) | gracilis, whole muscle, in vivo | 11 (10 M, 1 F), 33 ± 12 y, 177 cm, 89 kg; patients with brachial plexus injury (the transferred gracilis is healthy) | buckle transducer on the distal tendon, 4 joint configurations; sarcomere length from a proximal biopsy; PCSA 6.8 cm² from the volume and an optimal fibre length of 23.1 cm | sarcomere length; muscle-length strain over optimal fibre length | JC1: 3.24 µm, 1.60 ± 0.42 kPa, 15 % strain. JC4: 3.63 µm, 27.8 ± 5.5 kPa, 59 % strain | **Yes** (the axes): the only one. But it is one lower-limb muscle, and the sarcomere length is read at one site |
| `lieber2025` (full, registered) | gracilis, same programme | as `persad2021`'s cohort | perspective | MTU slack measured on the table | MTU slack length 81 % of the model's; slack is shorter than the in vivo length | qualitative: passive force starts within the in vivo range |
| `debruin2014` (full, registered) | FCU fibres and fascicles | 10 controls (3 M, 7 F, 21–62 y), surgical biopsies | relaxing solution, 20 °C, 4 min stress relaxation | sarcomere length | slack 2.44 ± 0.06 µm (fibres) and 2.49 ± 0.05 (fascicles). Fascicles about 37, 81 and 147 kPa at 3.0, 3.5 and 4.0 µm (Fig. 2A, approximate) | no: fibre and fascicle scale, 20 °C |
| `bindermarkey2021` (full, new) | review: 80 papers, 28 human data sets | – | – | recommends PCSA and sarcomere length | human ratios of the exponential's stiffness: muscle:fascicle 7.17, muscle:fiber 2.10 (Table 5) | explains why fibre data are not like for like |
| `lieber2003` (abstract, registered) | bundles of upper-limb muscles (adductor pollicis, pronator teres, per `bindermarkey2021`) | 21 normal and 9 spastic patients | bundle tangent modulus | sarcomere length | moduli only | no (bundle scale) |
| `lacourpaille2013` (full, registered) | biceps, both heads, in vivo | 10 men analysed | shear-wave elastography at 2°/s; shoulder abducted 90° | elbow angle | slack angle 95.5 ± 6.3° (long head) and 95.3 ± 8.2° (short head) | the onset only, no force |
| `eby2015` (full, registered) | biceps long head, in vivo | 45 adults of 20–29 y (of 133) | shear-wave elastography; relaxation judged by eye | elbow angle | 5.23 ± 1.86 kPa at 90°, 16.13 ± 4.51 at full extension (shear modulus, not stress) | no (no force) |
| `ates2023` (full, registered) | biceps | 14 young, 14 old | elastography, EMG checked | elbow angle | figures only | no |
| `hoang2007`, `herbert2011gm` (abstracts, new) | gastrocnemius, in vivo | 6 | ankle stiffness and ultrasound | MTU and fascicle slack | the MTU is slack over its shortest 2.3 ± 1.2 cm; fascicles are "recruited" over a range of lengths | no: lower limb, no PCSA stress; a lead on the curve's shape |
| `smeulders2004`, `kreulen2003`, `smeulders2005` (abstracts) | FCU, intraoperative | patients with cerebral palsy (5–14) | force in N against wrist angle | wrist angle | passive force 0.7–18 % of maximal active force at full wrist extension | no (spastic muscle; no stress or length reference) |
| `winters2011`, `ward2020` (abstracts, registered) | rabbit TA, EDL, EDII | 6 rabbits | whole muscle and fibre scales | sarcomere length | passive curves are not scaled sarcomeres; whole muscle is 10–100 times stiffer than fibres | no (animal), but they show the scale effect |
| `winters1988` (abstract, registered) | estimated from joint moments | – | model estimate | – | – | no (not a measurement) |

**No passive strain at F0, shape factor or slack length relative to optimal fibre length has been measured for any elbow or forearm muscle** in the open literature found (searched: Europe PMC, PubMed and the web, for intraoperative, elastography-with-force and cadaver data). The registry's `muscle-constants-assumed` stays a conflict.

### 1.3 `persad2021` in the line model's terms (computed here)

Read two ways:
- **Against sarcomere length / 2.7 µm.** This is how the model's operating lengths are set (brachioradialis, ECRB, the cuff). The two printed points give f = exp(−9.860 + 19.77 (l − 1)) as force / (PCSA × 58.7 N/cm²).
  - F0 is reached at l = 1.499, so the strain at F0 is 0.50. In the model's own form that is k = 9.86, e0 = 0.499.
  - f(1.0) = 5e-5, against the model's 1.8e-2; f(1.2) = 0.0027, against 0.069.
  - It is far softer than the model at moderate lengths and steeper beyond them.
  - It is measured only up to l = 1.34 (3.63 µm). Above that it is an extrapolation, and the model's long muscles reach 1.37–1.40 (brachioradialis at full extension, the triceps' long head in full flexion).
- **Against muscle-length strain** (length change over optimal fibre length, as a rigid-tendon line model reckons it). From 15 % to 59 % the stress rises 17.4 times: a rate of **6.49** per unit strain, against the model's 6.67.
  - So in the line model's own length measure the present shape (strain 0.6 with k = 4) agrees with the one human whole muscle. This is **derived**: two points, one muscle.
  - This reading cannot fix the level, because `persad2021`'s zero configuration is not tied to a sarcomere or slack length.

**The two readings disagree.** The sarcomeres stretch 12 % while the muscle lengthens 44 % of its fibre length; the rest goes to aponeurosis, tendon and fibre slack (`herbert2011gm`: fascicles take under about 30 % of the MTU's lengthening). The line model has one element for all of it. **(judgement)** The sarcomere-length reading is the like-for-like one for this model, because its tendon slack lengths come from sarcomere lengths. The muscle-strain reading supports the present shape.

**A conflict at the biceps (derived).**
- The biceps is 3.53 µm long at 25° in living arms (`adkins2021pnas`, 7 arms; 1.31). Its elastography slack angle is 95° (`lacourpaille2013`).
- With the model's excursion of 0.30 of optimal fibre length between 25° and 95° (computed here), passive force would then begin near 2.7 µm (l ≈ 1.0).
- That matches the fibres' slack (2.44–2.49 µm, `debruin2014`), not `persad2021`'s whole gracilis, which carries 0.035 kPa at l = 1.0.
- Either elastography detects stresses far below a kilopascal, or arm muscles are not the gracilis. No study pairs biceps elastography with a passive torque (data request).

## 2. Measured passive elbow moment–angle curves

### 2.1 The sources (helper, except the first two)

| Source (read) | n, subjects | Posture | Forearm | Speed | EMG | Stiffness, N·m/rad | Rest | Like for like? |
|---|---|---|---|---|---|---|---|---|
| `wiegner1986` (full) | 19 (11 M, 8 F, 20–78 y, median 32) | seated, upper arm on a table at shoulder height | semi-pronated, strapped | torque motor | triceps watched | **0.96 ± 0.40** (0.40–1.79), linear within ±30° of rest | 107 ± 10° included (73° of flexion) | **yes** |
| `howell1993` (full) | 13 (6 M, 7 F, 22–32 y) | arm and forearm in the horizontal plane | not given in the note | slow | watched | **1.20 ± 0.17**, over the first 50° of extension beyond neutral | 95–105° included | **yes** (the window is one-sided, 50°) |
| `wu2018catch` (full, new) | 9 M, 51.4 ± 24.9 y (controls) | seated, shoulder abducted 75°, horizontal plane (photograph) | not stated | 30°/s by hand with feedback | biceps and triceps; trials with activity dropped | 0.017 ± 0.008 N·m/deg at 70° of flexion: **0.97 ± 0.46** | 75.0 ± 6.5° of flexion | near: tangent at one angle 5° from rest, shoulder abducted, ± labelled SE in the caption |
| `vandervelden2022` (full, new) | 20 controls (57 ± 9 or 65 ± 14 y; the paper conflicts) | shoulder abducted 80°, horizontally adducted 30°, arm weight carried, horizontal plane | wrist cast at 10° extension | robot, 6°/s | none | median ≈ 0.63 (10th–90th percentile 0.13–1.12), one fit over the whole range (Fig. 4) | – | no: whole range, no EMG, figure values |
| `endo2013park` (full, new) | 20 healthy elderly (15 M, 71 y) | not stated | not stated | by hand, about 50°/s | by eye | body-weight-normalised scatter only; the curve breaks at about 60° | – | no |
| `mackay1986` (abstract; numbers through `filius2025`) | – | torque motor | – | steps and pulses | – | 4–5 within ±0.1 rad, about 1–1.25 for larger steps | – | no (small-amplitude perturbation stiffness) |
| `kodek2003` (full, registered) | 6 men, 25–39 y | sagittal plane, robot | – | ≤ 0.3 rad/s | EMG-silent | figures only | – | no numbers |
| `given1995` (abstract) | relaxed controls and stroke patients | – | – | slow ramps | EMG | linear, independent of speed (abstract) | – | not readable (the PMC scan is behind a browser check; Europe PMC and BMJ return 403) |
| `hayes1977` (not read) | 3 men | – | – | – | – | – | – | closed |

Also excluded by the helper: perturbation stiffness (Alibiglou 2008, Lacquaniti 1982, Bennett 1992, a TU Delft thesis), fast or vertical-plane stretches (Lee 2002 and 2004, Seo 2011), outcomes at the hand (Centen 2017, Kanade-Mehta 2023), no healthy group (McCrea 2003, Kumar 2006), and other joints or models (Esteki & Mansour 1996, de Vlugt 2010, Lemay & Crago 1996). These are leads, not registered.

### 2.2 The proposed target (computed here)

**Pooled `wiegner1986` + `howell1993`: 1.06 ± 0.34 N·m/rad, n 32.** This is a subject-weighted mean, with the pooled SD including the spread between the studies.
- Both are EMG-checked, relaxed, quasi-static, horizontal-plane, upper arm at shoulder height, and both give a slope through mid-range.
- Their windows differ (±30° about rest against 0–50° of extension). **(judgement)** Within the same posture the difference is smaller than the two SDs. The test could print the model's slope over both windows.
- With `wu2018catch` added as a sensitivity: 1.04 ± 0.37, n 41. Its mean confirms the target. It is not pooled because its slope is a tangent at one angle and its spread may be an SE (the SD would then be about 1.4).
- This is not a loosening. The ±2 SD window becomes 0.37–1.75, against 0.16–1.76 for `wiegner1986` alone.
- The model's posture (shoulder flexed 90°, forearm pronated 45°, judged in round 19) matches `wiegner1986`'s. `howell1993` does not state the shoulder's plane. In the model, abducting the upper arm raises the stiffness by 44 % (computed here: 2.97 → 4.27 on the hinge).

## 3. Tendon slack lengths and who carries the stiffness

### 3.1 How each elbow-crossing muscle's slack length is set (`models/arm/spec.toml`, `[operating.*]`)

| Rule | Muscles | Kind | Basis |
|---|---|---|---|
| `elbow_flexors`: 1.23 at 10° of flexion | biceps (both heads), brachialis, pronator teres (humeral), ECRL | **calibrated** to `freylaw2012`'s strength | in vivo biceps 3.53 µm at 25° (`adkins2021pnas`) is longer: 1.31 |
| `brachioradialis`: 1.40 at full extension | brachioradialis | **measured**, but from an abstract and second-hand | `lieber2005br` (8, abstract) and Murray 2006 via `adkins2021fphys` (12) |
| `triceps`: 0.75 at 10° | the three triceps heads | **assumed** | `murray2000` *assumed* 2.1 µm, not measured; no triceps sarcomere length in vivo or during surgery was found (searched again) |
| `anconeus`: 1.0 at 90° | anconeus | measured fascicle length chosen as the optimum, so the ratio is 1 by construction | `stevens2014` |
| ECRB: 1.26, wrist neutral | ECRB | **measured** | `lieber1997acta` (13), `cromie2013` (7) |
| `middle`: range centred on 1.0 | FCR, FCU, ECU, PL, the finger muscles, pronator teres (ulnar), supinator, PQ | **assumed** (lower-limb evidence, `ward2009`) | FCU's intraoperative lengths (`lieber1997fcu`) are not used (R26b) |

### 3.2 Who carries the stiffness about rest (computed here; hinge reading, upper arm forward, present curve)

| Muscle | l/L0 at rest | Tension, N | Lever, mm | Stiffness, N·m/rad | Share | Slack length set by |
|---|---|---|---|---|---|---|
| triceps, long head | 1.24 | 51.9 | −21.8 | +1.22 | **41 %** | assumed |
| brachioradialis | 1.13 | 8.4 | +61.8 | +0.80 | **27 %** | measured (abstract and second-hand) |
| triceps, lateral head | 0.97 | 12.6 | −21.2 | +0.43 | 15 % | assumed |
| brachialis | 1.00 | 15.7 | +21.7 | +0.33 | 11 % | calibrated |
| FCU | 1.26 | 21.0 | +2.9 | −0.17 | −6 % | assumed (`middle`) |
| triceps, medial head | 0.96 | 6.0 | −18.5 | +0.16 | 6 % | assumed |
| biceps, long head | 0.92 | 3.8 | +35.4 | +0.15 | 5 % | calibrated |
| ECU | 1.24 | 10.4 | −0.7 | −0.13 | −4 % | assumed |
| ECRL | 1.04 | 5.2 | +24.4 | +0.11 | 4 % | calibrated |

- The long head is long at rest because the shoulder is flexed 90°: it lies at 1.03 at 0° of elbow flexion and 1.37 at 120°.
- A negative share comes from a muscle whose elbow lever changes sign within the window.
- Under `persad2021`'s fit only the muscles above about 1.15 at rest count: the long head (50 %) and brachioradialis (49 %).

**Ranking for measurement.**
1. The triceps' operating length: long head first.
2. Brachioradialis's, to full text.
3. The elbow flexors', to replace the strength calibration with a measured length.

## 4. The anterior capsule's thickness

| | `fukai2022` | `cohen2007` |
|---|---|---|
| Read | full (the owner's PDF, re-read here) | full (PMC2080784, NIH manuscript) |
| Region | R1, a 1 × 1 cm box over the humeroradial joint's anterior part ("corresponded to the capitellum and trochlea"), on the lateral capsule | "anterior elbow capsules"; the controls' site is not stated, and the Discussion calls them "the normal anterior capsule" |
| Method | capsule detached whole, flattened; micro-CT at 200 µm; thresholded projection; validated on wooden blocks (r² 0.9996) | formalin, paraffin, 5 µm sections, H&E; thickness "using a micrometer setting" under light microscopy |
| n, subjects | 20 elbows (24 of 21 embalmed donors; 12 F of 22, 78.0 y, 54–99, Japanese) | 7 cadaver elbows, 63 y, sex not stated (37 contracture capsules separately) |
| Fixation | 8 % formalin, stored in 30 % ethanol | 10 % formalin, then paraffin embedding (dehydration) |
| Thickness | 1.3 ± 0.4 mm (posterior R3 2.5 ± 0.9; the capsulo-aponeurotic membrane 4.8 ± 1.2) | 0.6 ± 0.2 mm (the ± is not labelled), range from 0.5 |

**The model's anterior capsule** (`elbow-spec.toml`, `[seated.capsule]`) is three lines across the whole anterior capsule, from 35 % to 95 % of the transepicondylar line. That covers the coronoid and radial fossae, medial to lateral. Each line's stiffness is E t w / L, with t = 1.3 mm from `fukai2022`.

**Applying the rule.**
- Both measure the anterior capsule's thickness in fixed cadaver tissue, so both match the region: `cohen2007` the anterior capsule generally, `fukai2022` its lateral third.
- **Neither method is known to be the better**:
  - paraffin processing shrinks tissue, which would bias `cohen2007` low;
  - 200 µm voxels (6.5 voxels across 1.3 mm) and a flattened, detached capsule may bias `fukai2022` either way;
  - no shrinkage factor for capsule is measured.
- One in vivo cross-check exists: ultrasound gives the adult *posterior* capsule about 2 mm (`hogan1994`, abstract), near `fukai2022`'s posterior 2.5 ± 0.9. That hints that the micro-CT did not shrink the tissue much **(judgement)**. It is posterior, so it is not pooled.
- So both are like-for-like measurements of the anterior capsule. **The default should be their pooled mean: 1.12 ± 0.47 mm (27 elbows; computed here)**, 0.86 of today's 1.3 mm, labelled "pooled measured".
- The anterior lines' stiffness falls by the same factor. They are slack in mid-range, so the stiffness about rest is unchanged. Beyond straight the capsule carries less, which moves `chen1986`'s comparison down slightly.

**Tensile data.**
- No readable elbow capsule tensile test was found: `castile2022` (Lake laboratory) is closed, `reichel2013` is gross anatomy only, and `lombard2021` gives no numbers.
- Stanescu's thesis was not retried.
- The capsule stays on the glenohumeral analogue (`moore2010`).

## 5. Ranked plan for the implementation round

1. **The stiffness test's target (like for like; measured).**
   - Replace `wiegner1986` alone by the pooled **1.06 ± 0.34 N·m/rad** (`wiegner1986` + `howell1993`, n 32), keeping the ±2 SD rule. The window narrows; it is not loosened.
   - Print `wu2018catch` (0.97) and `vandervelden2022` (median 0.63) as references, and the model's slope over `howell1993`'s 0–50° window beside the ±30° one.
   - The rest-angle test stays `wiegner1986`'s.
2. **The anterior capsule's thickness (measured, pooled).** 1.3 → **1.12 mm** (`fukai2022` + `cohen2007`, 27 elbows). Re-run `real_elbow_round18` and round 19's `chen1986` test.
3. **The passive curve (derived from `persad2021`; the owner's question 1 below).** The one like-for-like human measurement gives, against sarcomere length, k = 9.86 and strain at F0 0.50 (derived; one lower-limb muscle, n 11; extrapolated above l = 1.34). Predicted with today's slack lengths (computed here; hinge scaled to the full balance):

   | Curve | Rest | Stiffness | vs pooled 1.06 ± 0.34 | Beyond straight, 5 / 10 / 15° (muscles + round 18's joint) |
   |---|---|---|---|---|
   | present (strain 0.6) | 72.3° | 2.66 | +4.7 SD | 2.04 / 2.36 / 3.29 N·m (hinge) |
   | `persad2021` fit | 60.6° (−1.2 SD) | **0.29** | **−2.2 SD** | 0.47 / 0.61 / 1.36 (−1.6 / −1.3 / −1.1 SD of `chen1986`) |
   | FCU fascicles (`debruin2014`) | 75.8° | 4.35 | +9.6 SD | – |
   | strain 0.8 (not measured) | 78.3° | 1.79 | +2.1 SD | – |
   | strain 1.0 (not measured) | 83.8° | 1.38 | +0.9 SD | – |

   - The `persad2021` curve passes `wiegner1986` alone (−1.7 SD), the rest angle and `chen1986`. It fails the pooled target, narrowly.
   - It also changes every other passive force in the arm: the wrist's passive moments (`delp1996`), the curls' passive work, the hand. Muscles beyond l ≈ 1.45 would pull harder than today, for example FCU at full wrist extension (1.54 intraoperatively).
   - The round would have to re-run `atlas_forearm`, `atlas_shoulder`, `atlas_lift`, `real_elbow`, the hand and the grasp.
   - The code change: `PASSIVE_SHAPE` becomes a parameter beside `passive_strain_at_one_norm_force`.
4. **Keep, not set:** the tendon slack lengths. The triceps' 2.1 µm is assumed, and the triceps carries 62 % of the stiffness. It cannot be replaced from open data (data request). A per-muscle onset check is possible now: print the model biceps' passive onset beside `lacourpaille2013`'s 95° (no force threshold is measured, so it is a printout, not a test).
5. **Not to do:** choose the strain at F0 (0.8–1.0) or the triceps' slack length to meet the stiffness. That would be calibrating to the test.

**Measured, derived, judged.**
- Measured: the target, the capsule's thickness, and `persad2021`'s two points.
- Derived: the fit, the rates, the hinge predictions and the biceps onset length.
- Judged: that sarcomere length is the like-for-like axis, and that the gracilis stands for arm muscles.

## 6. For the owner (questions)

1. **Which passive curve?**
   - `persad2021`'s sarcomere-length reading is the only human whole-muscle measurement on the model's axes. It makes the muscles about a third as stiff as living elbows: 0.29 against 1.06 ± 0.34, −2.2 SD.
   - The remainder could be tissue the line model lacks in mid-range: skin, fascia, the capsule's mid-range resistance. No human elbow measurement apportions it; a cat-wrist study, Johns & Wright 1962, is a lead not read.
   - The present 0.6 rule's shape agrees with `persad2021`'s muscle-length rate (6.49 against 6.67), but it is 2.5 times too stiff.
   - Should the round adopt the measured curve, and make `Passive` the default with the stiffness test failing low as a recorded, like-for-like disagreement of a part-built limb? Or should it keep `Slack` until the triceps' operating length or the other passive tissues are measured?
2. **The capsule:** adopt the pooled 1.12 mm (both anterior and both fixed tissue), or keep micro-CT's 1.3 mm because its region is the one the model's thickness was taken from?

## 7. Data requests (listed in `data-requests.md`, not sent)

- In vivo or intraoperative sarcomere lengths of the triceps' long and lateral heads at stated elbow and shoulder angles (microendoscopy, as `adkins2021pnas` did for the biceps). This is the largest single lever on the passive stiffness.
- `lieber2005br`'s full text and Murray 2006's brachioradialis sarcomere lengths, with the forearm and shoulder posture.
- Shear-wave elastography of the biceps, brachialis, brachioradialis and triceps paired with a measured passive elbow torque, against elbow angle in young adults of both sexes. This would apportion the joint's stiffness to muscles and give each muscle's onset.
- `given1995`'s scanned full text (controls' torque-angle numbers), and `hayes1977`.
- `persad2021`'s JC2 and JC3 values and the exponential fit constants (they are in table and figure images).
- An in vivo anterior elbow capsule thickness (ultrasound or MRI) and a shrinkage factor for capsule under paraffin processing. Reichel & Morales 2013's capsule bands, full text.

## 8. Sources

| Id | Used for | Read |
|---|---|---|
| `wu2018catch` (new) | near-like stiffness 0.97 ± 0.46, rest 75 ± 6.5° | full (helper) |
| `vandervelden2022` (new) | whole-range elasticity, median 0.63 | full (helper) |
| `endo2013park` (new) | elderly controls, not like for like | full (helper) |
| `mackay1986` (new) | perturbation stiffness | abstract (helper), numbers through `filius2025` |
| `filius2025` (new) | review quoting `mackay1986` | full (helper) |
| `bindermarkey2021` (new) | scale ratios, recommended normalisation | full |
| `hoang2007`, `herbert2011gm`, `smeulders2004` (new) | leads | abstract |
| `lombard2021` (new) | no normal capsule thickness in imaging | full (WebFetch) |
| `persad2021`, `lieber2025`, `debruin2014`, `lieber2003`, `lacourpaille2013`, `eby2015`, `ates2023`, `winters2011`, `ward2020`, `winters1988`, `kreulen2003`, `smeulders2005`, `adkins2021pnas` | section 1 | as registered |
| `wiegner1986`, `howell1993`, `kodek2003`, `given1995`, `hayes1977`, `chen1986` | section 2 | as registered |
| `fukai2022` (re-read from the owner's PDF), `cohen2007` (re-read via WebFetch), `hogan1994`, `castile2022`, `reichel2013`, `moore2010`, `stanescu2004` | section 4 | as registered |
| Leads, not registered | Johns & Wright 1962 (cat wrist: tissue shares of joint stiffness); the helper's excluded studies (section 2.1) | – |

## 9. Checks

- `python3 -I tools/research/r29a/r29a_passive.py`: 6 of 6.
- `python3 tools/book/sources.py check`: 2,248 sources ok (2,254 after the merge, section 10).
- One cargo build: the scratch probe, measure profile, `-j 4`, `nice -n 10`, `CARGO_INCREMENTAL=0`, at the 45 W limit. The target directory reached 629 MB. The probe file was deleted after its one run.
- No workspace tests were run (a research lane). No model, spec, book, lab or proof file was touched.

## 10. After merging the latest `feature/accurate-arm-baseline`

Merged `b9cf45c2` (carpus round 4, hand H2g). The conflicts in `data-requests.md` and `execution-ledger.md` were resolved by keeping both sides.

- `sources.py check`: 2,254 sources ok. `r29a_passive.py`: 6 of 6.
- **What the merge moved under the probe.** Carpus round 4 holds ECU in its ulnar groove at the wrist, which re-derives ECU's tendon slack length. Hand H2g changed only intrinsic hand muscles, which do not cross the elbow.
  - ECU's share of the stiffness about rest was −4 % (−0.13 of 2.97 N·m/rad on the hinge), so the probe's numbers may move by a few hundredths.
  - The probe was not re-run, to keep to one build. The implementation round's full-balance run supersedes these estimates in any case.
