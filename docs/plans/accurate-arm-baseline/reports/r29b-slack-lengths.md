# R29b: the elbow muscles' tendon slack lengths from measurements, and the relaxed elbow they give

Written 2026-11-28 by research lane R29b on `worktree-agent-a29db4cf56d5e3146`, from `feature/accurate-arm-baseline` at `f5534605` (R29a merged).

**The brief.** R29a found that the relaxed elbow under `persad2021`'s passive curve (strain at F0 0.50) is predicted at 0.29 N·m/rad, against the pooled 1.06 ± 0.34 (`wiegner1986` + `howell1993`, n 32). The triceps carries 62 % of that stiffness on a tendon slack length R29a called assumed. The questions were:
1. What are the measured free tendon, aponeurosis, fibre and muscle–tendon lengths of the triceps heads, biceps heads, brachialis and brachioradialis?
2. What tendon slack length does each give, by the line model's own definition?
3. What do those give for the relaxed elbow's stiffness, rest angle and `chen1986`'s moments beyond straight, under `persad2021`'s curve?
4. If they pass, how sure is each value? If not, what is missing?

**How it was done.**
- One research helper searched the in vivo and intraoperative literature. Its readings are marked "(helper)", and its downloads are in `local/research-data/r29b-helper/`. The lane's own downloads are in `local/research-data/r29b/`.
- The lane read `murray2000` in full again (the authors' copy), including Fig. 2B. It also read Klein Breteler's report (`kleinbreteler1996`, through the CC0 deposit `veeger2024-4tu`): Methods 2.1 to 2.1.4 and Table C2's biceps and triceps rows (printed p. 82).
- Nothing was built or run except Python. The owner's instruction on 2026-11-28 was: no cargo and no Rust binaries.
- `tools/research/r29b/r29b_slack.py` (run with `python3 -I`; 4 of 4 checks) reuses R29a's probe output (`tools/research/r29a/probe_passive_hinge.csv`) and its functions. Its output is `out_r29b_slack.txt`.
- Like R29a's, the predictions are a **hinge reading**: the loose coordinates are held at zero and each muscle keeps its moment arm. Stiffnesses are scaled by R29a's full-balance factor, 0.894 (**derived**). Section 4.3 gives the exact run that would confirm them.
- No model code, default, spec, book, lab or proof file was touched.

**Labels.** "Computed here" marks numbers from the script. **(judgement)** marks a reading of the evidence. **Derived** marks a value computed from measurements by a stated formula.

## Summary

| Question | Answer |
|---|---|
| The line model's definition | Tendon slack length is **the path length in a stated pose, less the fibres' length along the path at a stated fraction of optimal length**: tss = l_path(pose) − √((n L0)² − (L0 sin α)²) (`crates/arm_builder/src/muscles.rs`). That is the classic Hill-model definition, l_T = l_MT − l_F cos α: all series length (free tendon plus aponeurosis) at no load. `murray2000` and `kleinbreteler1996` measured exactly that quantity. |
| Can measured tendon lengths be used directly? | **No.** The model's paths run between the centres of the attachment areas, so they are much shorter than real origin-to-insertion lengths. Brachialis's path is 123 mm at 10°, but its measured tendon alone is 116 mm (`murray2000`). The lateral triceps's measured tendon (187 mm) is longer than its whole path (158 mm). Only **n, the fibre length over optimal at a known pose** (sarcomere length / 2.7 µm), carries over like for like. |
| **The triceps' 2.1 µm is measured, not assumed** | It is `murray2000`'s **measured** mean sarcomere length of the long and lateral heads in 5 frozen-thawed specimens fixed in extension (2.13 µm, Fig. 2B). Murray assumed only that "extended" means 10°. An independent cadaver agrees: embalmed, long head 2.10–2.17 µm (`kleinbreteler1996`, Table C2). The spec and R29a call it "assumed"; that is a correction to the record. |
| Derived values | **Triceps: 0.789 at 10°** (pooled 2.131 µm over 6 cadavers / 2.7; derived). Present: 2.1/2.8 = 0.75. The tendons shorten by about 5.4 (long), 3.6 (lateral) and 3.4 mm (medial). **Biceps: 1.307 at 25°, shoulder abducted 85°** (in vivo 3.53 µm, `adkins2021pnas` + `sanchez2015`, n 8; measured). Brachioradialis: 1.40 stands, now confirmed first-hand (`murray2005isb`, 3.78 ± 0.27 µm, 11 limbs). **Brachialis: no measurement**; it keeps the calibrated 1.23. |
| Prediction (`persad2021` curve; hinge × 0.894) | **Triceps 0.789:** rest 54.1° (−1.89 SD), stiffness **0.40 N·m/rad (−1.95 SD of the pooled target)**, `chen1986` −1.6 / −1.3 / −1.1 SD. **With the biceps measured too:** 55.1° (−1.79), **0.44 (−1.83)**. Every check is inside 2 SD, but **only narrowly, and not robustly.** The triceps' angle (judged 10°) and one standard error of its cadaver mean each move the stiffness across the −2 SD line. |
| Verdict | **Pass on the estimate, by 0.05–0.17 SD, which is less than the method's error.** The full balance must decide (section 4.3). The large lever is the cadaver-to-living bias of sarcomere length. Living flexors sit 9–30 % longer than cadaver flexors (section 3.3). If the triceps does too, its stiffness reaches 0.62–1.39 N·m/rad, but the rest angle falls to 42° or below (−3.1 SD). So no single triceps length meets both the stiffness and the rest angle once the flexors' passive tension is this small. The missing measurement is a **living triceps sarcomere or normalised fascicle length**, and **brachialis's operating length**. |

## 1. How the line model sets a tendon slack length

### 1.1 The rule

`crates/arm_builder/src/muscles.rs`, `operating_length` and `build`. Each muscle's `operating` entry in `models/arm/spec.toml` gives either:
- n, a normalised fibre length, at a pose (`pose_deg`; coordinates not named stay at the reference pose); or
- `middle_of_range`, n at the middle of the path's range of length.

Then:

```
tss = l_path(pose) − √((n·L0)² − (L0·sin α)²)
```

- L0 is the optimal fibre length and α the pennation at optimal length (constant thickness).
- The tendon is rigid at tss when `Tendon::Rigid`. When stretchy, it is at slack below zero tension.
- So tss is the total series length — free tendon plus aponeurosis — measured along the line at zero force. This is Zajac's l_T = l_MT − l_F cos α (`zajac1989`).
- **Passive force starts** where the fibres reach l = 0.2 under the present curve (`curves.rs`). Under `persad2021`'s exponential it never reaches exactly zero (5e-5 of F0 at l = 1.0; R29a). In this model, then, the slack length fixes where on the passive curve each muscle sits. It is not the angle at which force "begins".

### 1.2 Which inputs are like for like

| Input | Same definition as the model? | Transferable to the model's path? |
|---|---|---|
| Sarcomere length at a known pose, / 2.7 µm | yes: it is n directly (the fibre lengths are normalised to 2.7 µm; register finding `sarcomere-normalisation-mismatch`) | **yes**: n is a ratio, independent of the path's absolute length |
| Cadaver l_T = l_MT − l_F cos α (`murray2000`, eq. 4; `kleinbreteler1996`: muscle length less bundle length) | **yes** | **no**: the model's l_path is not l_MT (below) |
| Free tendon (`beeler2021`, `wahlers2026`), aponeurosis (`wahlers2026`), or tendon plus distal aponeurosis (`murata2008`) | no: parts of l_T | no |
| In vivo fascicle length at a known pose (ultrasound) | n needs an optimal fascicle length of the same fascicles; a cadaver L0 is a different measurement (**judgement**) | only with that judgement |

**Why l_T does not transfer (computed here; shoulder at 0, 10° flexion).**

| Muscle | Model path, mm | Model tss, mm | `murray2000` l_T, mm (n) | `kleinbreteler1996` l_t, mm | Fibres l/L0 if the model took `murray2000`'s l_T |
|---|---|---|---|---|---|
| triceps, long head | 248 | 154 | 217 ± 29 (9) | 213 (parts 201–220) | 0.31 |
| triceps, lateral head | 158 | 95 | 187 ± 18 (8) | – | none: the path is shorter than the tendon |
| triceps, medial head | 84 | 24 | – | – | – |
| biceps, long head | 361 | 215 | 229 ± 16 (6) | 133–165 (biceps parts) | 1.13 |
| biceps, short head | 333 | 169 | 183 ± 25 (8) | – | 1.13 |
| brachialis | 123 | 20 | 116 ± 13 (9) | – | 0.18 |
| brachioradialis | 315 | 79 | 169 ± 17 (10) | – | 0.84 |

- The model's lines run from the centre of each attachment area. A muscle with a long fleshy origin (brachialis, the lateral and medial triceps, brachioradialis) gets a path far shorter than its real origin-to-insertion length. Its tss absorbs the difference.
- The biceps, whose ends are tendons, nearly match (229 against 215 mm). Its absolute transfer would put the fibres at 1.13 at 10°, against 1.12 today.
- **So the like-for-like quantity is n at a known pose.** Absolute tendon lengths are kept as cross-checks only. The model's tss values are not anatomical tendon lengths, and should not be compared with them in the book without saying so.

## 2. Measured values

### 2.1 Operating lengths (sarcomere length at a known pose)

| Muscle | Source (read) | n, sex, age | Method | Pose | Value | Like for like? |
|---|---|---|---|---|---|---|
| triceps, long + lateral heads | `murray2000` Fig. 2B (full; authors' copy) | 5 specimens "extended" of 10 unembalmed arms, 9 cadavers (Table 1 labels: 5 M, 5 F; ages not given) | frozen, thawed 36–48 h, laser diffraction of fixed fascicles, 12 readings per fascicle | elbow "extended": frozen in extension, with limited flexion after thawing; angle not stated (Murray took 10°); shoulder not stated | **2.13 µm** (error bar to about 2.46; SD about 0.33, read off the figure) | yes, at a judged angle |
| same | `murray2000` Fig. 2B | 3 "flexed" specimens | as above | about 90° | **2.40 µm** (error bar about +0.2) | yes, at an approximate angle |
| triceps, long head | `kleinbreteler1996` Table C2 (full where used; CC0 deposit) | 1 embalmed man, 57 y (Methods; 56 in R21a's reading), muscular, about 168 cm | laser diffraction, 4 muscle parts × 3 bundles | standard posture on a frame, humerus 6.4° from anatomical (R21a); **elbow angle not stated** (judged extended) | parts 2.17, 2.17, 2.10, 2.10 µm: **2.135** | yes, at a judged angle |
| biceps (parts) | `kleinbreteler1996` Table C2 | as above | as above | as above | 3.20, 3.13, 3.50, 3.53 µm: **3.34** | yes, at a judged angle |
| elbow flexors (BIC, BRA, BRD, ECRL pooled) | `murray2000` Fig. 2B | 5 extended / 3 flexed | as above | extended / about 90° | **2.91** / 2.58 µm | a group, not per muscle |
| biceps, long head | `adkins2021pnas` (full); `adkins2021fphys` (full, helper) | 7 non-paretic arms of stroke survivors (5 M, 2 F, 59 ± 10 y); controls in fphys | second-harmonic microendoscopy, passive, EMG-checked | **elbow 25°, shoulder abducted 85°**, horizontal flexion 10°, forearm mid-rotation | **3.59 µm** (fphys: 3.04–3.97 across people) | **yes** (in vivo) |
| biceps | `sanchez2015` (as registered) | 1 healthy subject | microendoscopy | about 15° | 3.10 µm | yes |
| brachioradialis | `murray2005isb` (full abstract, helper; new) | 11 limbs of tetraplegic patients | intraoperative laser diffraction | elbow about 0–20° (10° in its figure), forearm and wrist neutral | **3.78 ± 0.27 µm** (3.39–4.15) | yes (already in the spec, second-hand) |
| brachioradialis | `lieber2005br` (abstract) | 8 | intraoperative | elbow fully extended, forearm neutral | 3.90 ± 0.27 µm | yes |
| triceps, in vivo or intraoperative | none (helper: Europe PMC, Fridén and Lieber's transfer papers, the microendoscopy literature) | – | – | – | – | **missing** |
| brachialis, any sarcomere length at a known pose | none besides `murray2000`'s group mean | – | – | – | – | **missing** |

### 2.2 Tendon, aponeurosis and fascicle lengths (cross-checks)

| Muscle | Source (read) | n, sex, age | Method, pose | Value |
|---|---|---|---|---|
| triceps, lateral head | `murata2008` (full, helper) | 9 men, 28 ± 4 y | ultrasound, supine, elbow 90°, shoulder flexed 90°, at rest | distal **tendon plus aponeurosis** (olecranon to the distal fascicle–aponeurosis junction) **108 ± 14 mm** (78–125); upper arm 317 ± 15 mm |
| triceps (long + lateral common tendon) | `wahlers2026` (full, helper) | 54 formalin-fixed arms (54 % male; ages not given) | dissection, elbow 90° | free tendon **40 ± 15 mm**; distal aponeurosis medial 150 ± 17, lateral 115 ± 18 mm |
| distal biceps | `beeler2021` (full, helper) | 85 elbows (31 F, 54 M), 45.5 ± 12.4 y | MRI, pose not stated | free tendon **69 mm** (SD 8.7; women 64 ± 8.1, men 71 ± 7.9) |
| triceps, lateral head (distal) | `nelson2016` (full text; Fig. 3 values not read) | 11 (6 F, 5 M), 23–71 y | extended-field-of-view ultrasound, relaxed (EMG), shoulder abducted 85°, elbow 25°, 55°, 80° | fascicles shorten **15.3 mm (SE 1.9)** from 80° to 25°; per-pose means only in Fig. 3 |
| biceps, long head | `nelson2016` | as above | as above | fascicles lengthen 25.0 mm (SE 2.3) from 80° to 25° |
| brachialis | `thom2017` (full, helper; new) | 15 (7 M, 8 F), 32 ± 9 y | ultrasound, elbow turned passively at 5°/s | fascicles take **0.65 (IQR 0.49–0.90) of the muscle–tendon lengthening**; no slack over the range |
| triceps, each head | `li2016tong` (full, helper) | 5 controls | ultrasound at MVC, 90° taken as optimal | not like for like (the optimum is assumed); its slack lengths come from a model |

**What the cross-checks show (computed here).**
- Over 25–80° (shoulder abducted 90°) the model's lateral triceps path changes by 20.4 mm. `nelson2016`'s fascicles change by 15.3 mm, **a share of about 0.75**.
- The biceps path changes by 24.7 mm, against 25.0 mm of fascicle change (about 1.0).
- Brachialis: 0.65 (`thom2017`).
- **(judgement)** The rigid-tendon line model gives all of a pennate muscle's passive lengthening to its fibres, while living triceps and brachialis fascicles take about two-thirds to three-quarters of it. This is a second structural reason, besides the curve, why the line model's mid-range passive stiffness and measured joints differ. It is not fixed by any slack length.
- `murata2008`'s 108 mm in vivo distal tendon-plus-aponeurosis of the lateral head is near the model's 95 mm tss. But the model's tss also stands in for the proximal aponeurosis and the centroid offset, so the closeness means nothing by itself.

## 3. Derived operating lengths and slack lengths

All values are computed in `r29b_slack.py`. The changes in tss are differences on the probe's path lengths, so the probe's small pose offset cancels (check 1: the probe's triceps sit at 0.72–0.73 rather than 0.75 at 10°).

### 3.1 Triceps (derived; cadaver)

- **Formula:** n = Ls / 2.7 µm, the model's rule for every measured operating length (spec.toml).
- **Pooled sarcomere length:** (5 × 2.13 + 1 × 2.135) / 6 = 2.131 µm. So n = **0.789 at 10°** of flexion, shoulder at 0 (as now).
- **Like for like?** The definition is. Three things are **judged**:
  1. "Extended" means 10°. That is Murray's choice; Klein Breteler's elbow angle is unstated.
  2. The medial head shares the long and lateral heads' value, as today.
  3. Cadaver sarcomere lengths stand for living ones (section 3.3).
- **Change:** tss long 153.8 → 148.4 mm, lateral 95.4 → 91.8, medial 23.7 → 20.3 (computed here; the builder recomputes them exactly).
- **What "present" was:** 2.1/2.8 = 0.750, Murray's figure rounded and divided by Murray's 2.8 µm rather than the model's 2.7.
- **A conflicting reading:** `murray2000`'s flexed specimens give 2.40 µm at about 90°: n = 0.889 at 90°. The model's moment arms (lateral head 1.04 at 90° under 0.75 at 10°) put the triceps much longer than that.
  - Between the extended and flexed groups the cadaver sarcomeres change by 0.27 µm. The model's excursion would change them by about 0.86 µm.
  - Murray's flexors show the same compression (2.91 → 2.58 µm over a range in which the biceps alone shortens about 50 %).
  - **(judgement)** Post-mortem sarcomere lengths of frozen-thawed muscle follow posture only weakly. This is one reason why the extended reading is preferred (it is the one Murray used, and an embalmed body agrees), and also why its certainty is low.

### 3.2 Biceps (measured, in vivo)

- **Pooled sarcomere length:** (3.59 × 7 + 3.10 × 1) / 8 = 3.53 µm. So n = **1.307 at 25°**, with the shoulder abducted 85° (probe posture "side", 90°).
- **Like for like:** yes (in vivo, passive, known pose).
- **Caveats:**
  1. Seven of the eight arms are the non-paretic arms of stroke survivors of 59 y.
  2. The forearm was in mid-rotation; the probe's is 45° pronated (not corrected).
  3. Brachialis has no measurement and shares today's rule, so the biceps would need its own `[operating.biceps]` entry.
- **Change:** tss long 215.3 → 199.4 mm, short 169.3 → 171.3 mm (computed here).
- **Owner rule:** this replaces a calibration with a measurement. R29a noted it lies above the strength calibration's band, so `freylaw2012`'s strength comparison must be re-run. If that comparison then fails, it is a recorded disagreement, not a reason to keep the calibration.

### 3.3 The cadaver-to-living question (judged; sensitivity only)

Where a muscle has both, living sarcomeres near extension are longer than cadaver ones (computed here):
- Biceps in vivo, carried from 25° to 10° along the model's excursion: 3.63 µm. Against `kleinbreteler1996`'s embalmed biceps (3.34), the ratio is **1.09**. Against `murray2000`'s thawed flexor group (2.91), it is **1.25**.
- Brachioradialis intraoperatively, 3.78 µm, against `murray2000`'s flexor group: **1.30**.
- **(judgement)** Applying the same ratio to the triceps would give n = 0.858 (×1.09) or 0.984 (×1.25).
  - Nothing measures whether extensors are shortened post mortem as flexors seem to be.
  - Murray's flexor value is a group mean, not the biceps alone.
  - So these are sensitivities, not proposals.

### 3.4 Brachioradialis and brachialis

- **Brachioradialis:** unchanged at 1.40 (measured; the spec pools 3.90 × 8 and 3.7 × 12). `murray2005isb`'s first-hand 3.78 ± 0.27 µm (11 limbs) replaces the second-hand 3.7 (SD 0.3, 12). Re-pooled as (3.90 × 8 + 3.78 × 11) / 19 = 3.83 µm, n = 1.418 (derived). The difference, 0.02, is within the measurements' SE.
  - Proposed for the implementation round: take the first-hand value, n 1.42 at full extension, forearm neutral.
- **Brachialis:** `murray2000`'s flexor group (2.91 µm extended) is the only number, and it is pooled over four muscles in thawed tissue. **No like-for-like value exists.** It stays calibrated (`elbow_flexors`, 1.23 at 10°; data request).

## 4. Predictions

### 4.1 Under `persad2021`'s curve (strain at F0 0.50), upper arm forward

This is `wiegner1986`'s posture: shoulder flexed 90°, forearm pronated 45°. Hinge reading × 0.894 (computed here). Targets:
- rest 73 ± 10° (`wiegner1986`);
- stiffness 1.06 ± 0.34 N·m/rad (pooled, n 32);
- `chen1986`: 3.66 ± 2.03, 7.08 ± 4.86 and 12.16 ± 9.65 N·m at 5, 10 and 15° beyond straight, muscles plus joint round 18's joint.

| Slack lengths | Kind | Rest, ° (z) | Stiffness, N·m/rad (z) | Beyond straight, N·m (z) | Verdict |
|---|---|---|---|---|---|
| A. present (triceps 0.75 at 10°) | as built | 60.6 (−1.24) | 0.293 (−2.27) | 0.47 / 0.61 / 1.36 (−1.6 / −1.3 / −1.1) | **FAIL** (stiffness) |
| **B. triceps 0.789 at 10°** | derived (cadaver) | 54.1 (−1.89) | **0.400 (−1.95)** | 0.46 / 0.61 / 1.36 (−1.6 / −1.3 / −1.1) | pass, by 0.05 SD |
| **E. B + biceps 1.307 at 25°** | derived + measured | 55.1 (−1.79) | **0.439 (−1.83)** | 0.56 / 0.73 / 1.51 (−1.5 / −1.3 / −1.1) | pass, by 0.17 SD |
| C. triceps 0.889 at 90° (flexed cadavers) | derived | 75.5 (+0.25) | 0.125 (−2.77) | 0.47 / 0.61 / 1.36 | FAIL |
| D1. B × 1.09 (embalmed-to-living, judged): 0.858 | judged | 42.0 (−3.10) | 0.623 (−1.29) | 0.46 / 0.61 / 1.36 | FAIL (rest) |
| D2. B × 1.25 (thawed-to-living, judged): 0.984 | judged | 8.5 (−6.45) | 1.392 (+0.99) | 0.36 / 0.54 / 1.31 | FAIL (rest) |
| F. D1 + biceps 1.307 | judged + measured | 43.0 (−3.00) | 0.717 (−1.04) | 0.55 / 0.73 / 1.51 | FAIL (rest) |

**Sensitivity of B (computed here).**

| Change | Rest (z) | Stiffness (z) | Verdict |
|---|---|---|---|
| "extended" = 0° | 49.3 (−2.37) | 0.487 (−1.69) | FAIL (rest) |
| "extended" = 20° | 58.9 (−1.41) | 0.319 (−2.19) | FAIL (stiffness) |
| n − 1 SE (0.739) | 62.4 (−1.06) | 0.263 (−2.36) | FAIL (stiffness) |
| n + 1 SE (0.839) | 45.5 (−2.75) | 0.586 (−1.40) | FAIL (rest) |
| B, upper arm abducted 90° (not the target's posture) | 59.3 | 0.576 | – |

The SE is 0.33 µm / √6, from the figure (judged).

**For reference, the present curve (strain 0.6):** A 2.66 (+4.76 SD), B 2.65 (+4.72). Both fail as R29a found. The slack length does not rescue the present curve.

### 4.2 Reading (judgement)

- **Honest verdict: B and E pass all three checks on this estimate, but narrowly, and not robustly.** Every reasonable uncertainty moves one check outside 2 SD:
  - the triceps' angle (±10°);
  - one standard error of the cadaver mean;
  - the hinge-to-full-balance factor, derived for the present curve, not for `persad2021`'s.
- **The rest angle and the stiffness pull against each other.** A longer triceps adds stiffness, but pulls the rest towards extension. Under `persad2021`'s steep curve the flexors carry almost nothing at rest: brachialis sits at 1.00 and the biceps at 0.92 (R29a). So only the triceps and brachioradialis set the balance.
  - Reaching 1.06 N·m/rad with a measured rest of 73° would need more passive tension on both sides, so a longer triceps alone cannot.
  - That points at the flexors' operating lengths (brachialis unmeasured) and at the tissues the line model lacks (R29a section 6), not at the triceps alone.
- **The fascicle shares** (section 2.2: 0.65–0.75) mean the line model's rigid tendon overstates how fast passive fibre force rises with joint angle. Where that bias outweighs the curve's softness is unknown. **(judgement)** It argues against reading a narrow pass or fail as decisive.

### 4.3 The run that would confirm it (for the implementation round; not run here)

1. Set `[operating.triceps] norm_fibre_length = 0.789` (`pose_deg = { elbow_flexion = 10.0 }`, kind "measured", sources `murray2000`, `kleinbreteler1996`).
2. Add `[operating.biceps]`: `pose_deg = { elbow_flexion = 25.0, shoulder_abduction = 85.0 }` with the forearm in mid-rotation, `norm_fibre_length = 1.307`, kind "measured", sources `adkins2021pnas`, `sanchez2015`. Point both biceps heads at it.
3. Rebuild with `arm_builder --check`.
4. With the round's adoption of `persad2021`'s curve (`PASSIVE_SHAPE` a parameter, k 9.86, strain 0.499), run `real_elbow_round19` with `RELAXED_MUSCLES=passive` against the pooled target. This is the full balance, every loose coordinate free.
5. Also run `freylaw2012`'s strength comparison (`atlas_arm.rs`, `muscle_dynamics.rs`), `atlas_shoulder`, `atlas_forearm`, `atlas_lift`, `real_elbow`, the hand and the grasp.

Report the full-balance stiffness, rest and `chen1986` against the same targets, pass or fail as found. **Do not move any of the three values to meet the stiffness.**

## 5. How sure each value is (ranked, most sure first)

| Rank | Muscle | Value | Kind | Why |
|---|---|---|---|---|
| 1 | brachioradialis | 1.42 at full extension (was 1.40) | measured, intraoperative, first-hand (abstract) | 19 limbs from two studies, pose stated; patients with tetraplegia (the muscle is innervated). Carries 27 % of the stiffness about rest under the present curve, about half under `persad2021`'s |
| 2 | biceps, both heads | 1.307 at 25°, shoulder abducted 85° | measured, in vivo | Like for like and in vivo, but 7 of 8 are stroke survivors' non-paretic arms of 59 y; the short head takes the long head's value |
| 3 | triceps, all heads | 0.789 at 10° | derived from cadaver measurements | 6 cadavers, two methods agreeing (2.13 and 2.135 µm). But the posture angle is judged, the tissue is post mortem (frozen-thawed or embalmed), it is a long + lateral group mean, and the medial head takes it by judgement. Cadaver flexors read 9–30 % shorter than living ones. Carries most of the stiffness |
| 4 | brachialis | 1.23 at 10° | **calibrated** (unchanged) | No measurement at all; data request |

## 6. Missing measurements (added to `data-requests.md`, not sent)

1. **Sarcomere length of the living triceps' long and lateral heads** at stated elbow and shoulder angles (R29a's request, now the deciding one). The cadaver value exists; the living one decides between B (0.40 N·m/rad) and the 0.62–1.39 range.
2. **`nelson2016` Fig. 3's per-pose means**: passive, in vivo lateral-head and biceps fascicle lengths at 25, 55 and 80°, 11 adults.
   - With the same region's sarcomere-normalised optimal fascicle length, they would give the lateral head's n in vivo.
   - PMC served the figure behind a browser check. Route: a normal browser, or the authors.
3. **`murray2000`'s per-specimen, per-muscle sarcomere lengths** and the elbow angle of the "extended" specimens. Route: the authors (W.M. Murray).
4. **Brachialis sarcomere length** in vivo or intraoperatively at a known elbow angle. None is published. The flexors' calibration rests on it.
5. **The elbow angle of Klein Breteler's cadaver l1091r in its standard posture.** It may be computable from the deposit's landmark file (`l1091_2024.dsp`). That is an in-house task for a later lane, not a request.
6. `akima2020`'s full text: triceps fascicle lengths at rest at 60, 90 and 120° (paywalled; helper).

## 7. Corrections to the record

- **`spec.toml [operating.triceps]` and R29a section 3.1** call the triceps' 2.1 µm "assumed". `murray2000` *measured* it (2.13 µm, extended specimens, Fig. 2B); Murray assumed only the angle (10°) and its use for both heads.
  - Proposed note text: "Measured in cadavers: 2.13 µm in the long and lateral heads of 5 frozen-thawed arms fixed in extension (murray2000 Fig. 2B) and 2.135 µm in the long head of one embalmed man (kleinbreteler1996 Table C2), pooled 2.131 / 2.7 = 0.789; the elbow angle of 'extended' is taken as 10° (murray2000's choice)."
  - The kind becomes "measured" (cadaver).
- **The register finding `muscle-constants-assumed`** should cite this report: the triceps' slack length is not an assumption, but its transfer from cadaver to living is unmeasured.
- **The book:** wherever a model tendon slack length is set beside an anatomical tendon length, it should say that the model's tss includes the centroid offset of the path (section 1.2).

## 8. Sources

| Id | Used for | Read |
|---|---|---|
| `murray2000` | l_T definition (eq. 4), tendon lengths (Table 2), sarcomere lengths by posture (Fig. 2B), the 2.1 µm's origin | full (authors' copy, re-read) |
| `kleinbreteler1996` via `veeger2024-4tu` | triceps long head and biceps sarcomere and tendon lengths (Table C2, p. 82); l_t = muscle length − bundle length; posture (Methods 2.1) | full where used (scanned pages read as images) |
| `adkins2021pnas`, `adkins2021fphys`, `sanchez2015` | biceps in vivo sarcomere lengths | as registered (fphys full, helper) |
| `murray2005isb` (new) | brachioradialis in situ 3.78 ± 0.27 µm, 11 limbs | full abstract (helper; numbers re-read by the lane) |
| `lieber2005br`, `murray2006` | brachioradialis | abstract |
| `thom2017` (new) | brachialis fascicle share 0.65, no slack | full (helper; key sentences re-read by the lane) |
| `nelson2016` | in vivo fascicle excursions (text); Fig. 3 not read | full text |
| `murata2008`, `wahlers2026`, `beeler2021`, `li2016tong`, `lacourpaille2013`, `stevens2014` | tendon and aponeurosis cross-checks; slack angle | full (helper) |
| `persad2021`, `wiegner1986`, `howell1993`, `chen1986`, `zajac1989` | curve, targets, definition | as registered |
| Leads, not registered | Boyle et al. 2022 (J Shoulder Elbow Surg 31:1316, abstract): distal biceps free tendon 65.2 mm on 3-T MRI, 106 elbows; Nelson et al. 2018 (Neurorehabil Neural Repair, stroke) triceps fascicles, second-hand; Langenderfer 2004 (`langenderfer2004`, abstract only: sarcomere lengths of shoulder and elbow muscles in cadavers, values in closed tables); An 1981 (`an1981`, not read) | – |

## 9. Checks

- `python3 -I tools/research/r29b/r29b_slack.py`: 4 of 4. Its checks:
  1. the rule reproduces the triceps' tss to within the probe's pose offset (2.9 mm);
  2. the pooled triceps n is 0.789;
  3. the cadaver-to-living ratios are printed;
  4. the present slack lengths reproduce R29a's 0.29 N·m/rad.
- `python3 tools/book/sources.py check`: 2,256 sources ok.
- Nothing was built and no binary was run. The owner's 2026-11-28 instruction was Python only, so there were no timings and no power setting to record.
- No workspace tests were run (a research lane). No model, spec, Rust, book, lab or proof file was touched.

## 10. After merging the latest `feature/accurate-arm-baseline`

Merged `4493ce72` (R31a, P20). The conflicts in `data-requests.md` and `execution-ledger.md` were resolved by keeping both sides. The merge did not touch `models/arm/spec.toml`, `crates/arm_builder/src/muscles.rs` or R29a's probe output, so the predictions stand. `sources.py check`: 2,279 sources ok. `r29b_slack.py`: 4 of 4, output unchanged.
