# Elbow round E1: the biceps's late peak, the triceps's extension strength, the relaxed rest and ECRL

Written on 2026-11-30 by elbow round E1, on branch `worktree-agent-a89f743c5c3fc7a8d`. The branch was fast-forwarded to `feature/accurate-arm-baseline` at `23127e27` (stage 4b merged). CPU limit 45 W; other lanes (GPU1, T22, ST4) were running, so wall times are not quoted. One research helper read the literature on the distal biceps tendon.

**Labels.**
- **Measured** marks a value as a source prints it.
- **Derived** marks a value computed from sourced values by a stated rule.
- **Constructed** marks a rule chosen here.
- **Judged** marks a reading of the evidence.
- **Computed here** marks values from this lane's probes, run on committed model files:
  - `crates/biomech_arm/examples/elbow_parts.rs` (each muscle's share of strength and of the relaxed moment);
  - `crates/biomech_arm/examples/shaft_path.rs` (where a path lies on its radius-borne cylinder, and each straight piece's lever);
  - `elbow_levers.rs` (stage 4b's probe);
  - `tools/research/e1/flexion_plane.py` and `bearings.py`, run with `.tools/seg-env/bin/python -I <script> <worktree root> [arm.json]`.
  - Their outputs are in `tools/research/e1/out_*.txt`. "Base" is the model at `0d56f2bf`, before stage 4b.

## Summary

1. **The biceps's late peak (105°, against Murray's 80–93°) is not set by how the path winds round the radius, and the winding was not changed.**
   - With the forearm midway, the model's path meets the radius at its side, 87° round from the insertion, and winds the rest of the way.
     - A path pulled from the front leaves a round bone at its side whatever its sense or side of passing, so no winding can bring the pull in front of the bone.
     - Measured: the tendon "wrapped smoothly around the radial tuberosity with forearm pronation" (`schmidt2019`, full, 8 men).
   - Three geometric readings decompose the 105° (computed here, section 1):
     - A straight line from the bicipital groove to the radius's middle at the insertion's level peaks at **95°**. The finite distance to the groove alone puts the peak about 10° past 90°.
     - The geodesic helix on the shaft adds the rest. It meets the bone up to 7 mm nearer the elbow at mid-flexion. The lever curve is flat near its top (1.5 mm over 90–120°), so millimetres move the peak by about 10°.
     - **Brachialis is late too:** 109° on the default and 114° on the mean bones, against Murray's mean of 88°. It has no forearm surface at all.
   - Biceps and brachialis, the two muscles that pull on the upper forearm, peak late. The three that run from the lower humerus to far down the forearm peak on time.
   - **(judged)** The shared cause lies in where the upper forearm sits relative to the flexion axis (or in the angle's zero), not in the wrap. Testing that needs measured insertion coordinates relative to the axis (`an1981`, closed; data request).
2. **The winding was checked against a new measured test, and the default passes it.**
   - `the_biceps_supinates_as_schmidt_2019_measured` (new, `atlas_forearm.rs`) compares the supination moment arm at elbow 90° with `schmidt2019`'s eight native arms.
   - Default: long head 9.4 / 8.7 / 5.6 mm at 60° pronation / neutral / 60° supination, against 8.21 ± 1.70 / 9.55 ± 1.77 / 5.50 ± 1.42. All are within 0.8 SD.
   - On the mean bones the test **fails**: 12.9 / 12.0 / 9.1 mm, up to +2.8 SD. That shaft cylinder is 10.1 mm across.
   - **(judged)** The default's pass may rest on the atlas radius. Its tuberosity is turned 80° from every measured one, so the measured insertion lands on bare shaft, 6.5 mm from the cylinder's axis. `schmidt2015` (abstract) puts the anatomic footprint 11.0 ± 2.1 mm from the radius's axis.
   - The forearm-rotation lever the brief named, −12.8 mm on the variant at 30° pronation, is the same excess. On the default it reads −9.5 mm against Ettema's −6.6 to −8.7 (window ±3 mm): it passes.
3. **Holzbaur's elbow extension (0.81) is traced. The check's window is the model's own, and no anatomy change is supported yet.**
   - The mean extension ratio went from 0.74 to 0.81.
   - At the second man's size, extension went from 44.6 to 48.9 N·m:
     - triceps long +2.3 N·m (lever 22.2 → 25.0 mm at 90°, fibres 0.923 → 0.950 of optimal);
     - triceps lateral +1.4 N·m (21.6 → 23.2 mm);
     - ECRB, ECU and ED +0.6 N·m (they now extend at 90° from Bernholt's origins);
     - medial head and anconeus unchanged.
   - Cause: the measured insertions no longer cap the long and lateral heads' elbow cylinders. Those now take the atlas layer's size, 24.5 and 22.8 mm (21.8 and 21.3 before).
   - The test's 0.6–0.8 is a regression window around the model's shortfall (its own comment), so it is listed for the quotes lane.
   - The levers lie inside Murray's peak range (23 ± 3 mm, full). But measured triceps levers fall with flexion, where the model's cylinder holds them constant:
     - Murray's peak is at 44° (31–62°);
     - `sugisaki2010` (abstract) measured 23.9 at 30° and 17.4 at 110°.
   - **(judged)** At 90° the long head's 25.0 mm is likely too large. Changing the surface needs Sugisaki's five angles (data request).
4. **The relaxed rest (51.2°) is traced to the same triceps lever, plus ECRB.**
   - With the muscles alone, in the test's posture, the zero of the relaxed moment moved from 58.1° to 53.5°.
   - About three quarters is triceps long: at 60°, −0.107 → −0.168 N·m, from its larger lever and the faster fibre stretch it causes.
   - About a quarter is ECRB, which now extends beyond about 45° from its measured origin.
   - Brachioradialis is unchanged.
   - Nothing was tuned. Both 3 and 4 wait on the triceps's lever against flexion angle.
5. **ECRL: 25.6 mm at 103° against 26–45 mm.**
   - With the atlas origin it peaked at 31.0 mm at 110°.
   - The model's point is the midpoint of Bernholt's two footprint ends (constructed). The footprint runs 45 mm above to 4 mm below the epicondyle.
   - By Murray's law, a point 0.5 mm further from the axis would pass. The footprint's centroid is unmeasured, so the point was not moved (data request).
6. **No model file changed.** `arm.json`, `tissue.json` and `tissue-forearm.json` are as stage 4b left them, so tissue round 22 is not affected.

## 1. The biceps: what sets its peak

**The path in neutral** (`shaft_path`, default, `out_shaft_path_neutral.txt`):
- From 30° on, the line comes from the bicipital groove, from the front of the forearm (bearing −170° to −176° from the insertion, with the front at −175°).
- It meets the 6.3 mm shaft cylinder at −82° to −94° from the insertion, so 85–90° round from the front: the bone's side.
- It winds to the insertion, which lies 175° from the front, nearly straight behind the bone's middle.
- The contact begins 14 mm (30°), 6 mm (60°), 1 mm (90°) and −4 mm (120°) along the shaft from the insertion.
- The straight piece from the groove to that contact carries the whole lever: 35.6 mm at 60° and 46.7 mm at 90°, equal to the model's.

**Decomposition** (`flexion_plane.py`, `out_flexion_plane_default.txt`; neutral forearm; straight lines from the groove; peaks in degrees and mm):

| Line to | Default | Mean bones |
|---|---|---|
| the insertion (no shaft) | 102.5° (49.3) | 106.6° (47.3) |
| the radius's middle at the insertion's level | **95.0°** (49.2) | **95.3°** (46.7) |
| the side contact at −87°, at the insertion's level | about 92° (47.9) | about 90° (46.7) |
| the model's path (helix on the shaft) | **105°** (48.3) | **109°** (47.2) |
| brachialis, its straight line (no forearm surface) | 109.6° | 114.2° |

- **Geometry (derived).**
  - A straight line's moment arm peaks where the line is square to the line from the axis to its distal point.
  - With both points on their bones' lines through the axis, that happens at 90° + asin(|OI| / |OG|): 90° + 11° for the biceps (49 against 252 mm).
  - The radius's middle lies 2.6° in front of the forearm's line (2.0° on the mean bones). The groove lies 3.6° behind the upper arm's.
  - The insertion itself lies 4.9° behind in neutral (9.2° on the mean bones), and 2.4–3.5° in front with the palm up. That gives Murray's palm-up-to-palm-down shift, which the model reproduces: 95° palm up, 116° at 60° pronation, against 15–20° measured (`murray1995`, 2 arms).
- **The flat top.** The model's lever is 46.7 mm at 90°, 48.1 at 100°, 48.2 at 110° and 46.7 at 120°. At Murray's mean angle (88°) it is 0.97 of its peak. The peak angle is ill-conditioned: about 1 mm of helix height near 100° moves it by about 10°.
- **(judged)** Brachialis peaks 21° (default) and 26° (mean bones) after Murray's mean and has no forearm wrap. Biceps and brachialis both pull on the upper forearm. Brachioradialis (108° against 108°), ECRL (103° against 106°) and pronator teres (101° against 100°) run from near the lower humerus to far down the forearm, and their timing is right. So the shared lateness points to the upper forearm's position relative to the flexion axis (or to the angle's zero), not to the radius wrap.
  - The one measured source for insertion coordinates relative to the elbow's centre is `an1981` (closed, not read).
  - Murray's specimens had muscles replaced by wires; whether the lacertus fibrosus stayed is not recorded. `miller2025` (abstract) found that an intact lacertus lowers the biceps's flexion lever above 80° by up to half. The model has no lacertus.

**The insertion's bearing against the model's own front** (`bearings.py`, `out_bearings_default.txt`; atlas pose, forearm −78.2°):
- About the radius's own axis, the insertion lies 80.0° from the front of the forearm.
- R44a's conversion ("54° medial of anterior in full supination" = −144° from the styloid) assumes the styloid points straight lateral in full supination.
  - In this model the front is 59.7° from the styloid at −78.2° (71.5° at −90°), not 78°.
  - So the measured footprint relative to the front would be 66°, 14° nearer the front than placed.
- **(judged)** The two measured families (bearing from the styloid; bearing from anterior in supination) agree only if the styloid is lateral in supination. The atlas forearm's styloid line and its radius's own frame differ by about 18°.
- No change was made: the leaving point stays at the bone's side, so this does not move the flexion peak. It is listed for the variant's supination-lever failure and for the next biceps round.

**Measured evidence on the wrap** (research helper; registry ids as below):

| Id | Read | Subjects | What it says |
|---|---|---|---|
| `schmidt2019` | full (CC BY-NC-ND; facts only) | 8 men, 61 ± 15 y, cadaver, preparation not stated | The tendon wraps the tuberosity with pronation and is fully wrapped at 60°. Supination moment arm at elbow 90°: 8.21 ± 1.70 (60° pronation), 9.55 ± 1.77 (neutral), 5.50 ± 1.42 (60° supination) mm (Table I; mean and SD computed here; the Results text swaps the 60° labels) |
| `schmidt2015` | abstract | 10 matched pairs | Anatomic footprint centroid 11.0 ± 2.1 mm from the radius's axis; "the radial protuberance acts as a mechanical cam" |
| `miller2025` | abstract | 10 fresh-frozen | The lacertus fibrosus raises the flexion lever below 40° and lowers it above 80° (by more than 50 %), and lowers the supination lever |
| `matsuki2020` | abstract | 5 men (10 forearms), in vivo, fluoroscopy and CT | Tuberosity–ulna distance smallest (4.6 ± 1.3 mm) at 90° from full supination; tendon clearance under 1 mm |
| leads, not registered | abstracts | 6–84 cadaver arms each; 30 MRI controls | `prudhomme2015` (10.1016/j.jse.2014.09.039: anatomic repair ulnar and posterior to the apex), `schmidt2010` (10.1016/j.jse.2010.05.027), `jarrett2012` (10.1016/j.jse.2011.04.030: the short head distal and anterior, larger supination lever in neutral and pronation), `tomizuka2021` (10.2106/JBJS.20.00445), `rausch2020` (10.1002/ca.23483: radioulnar distance 8.8 ± 4.0 mm neutral, 7.8 ± 3.9 pronated, 166 imprints), `bhatia2017` (10.1016/j.jhsa.2016.11.004), `boyle2022tear` (10.1016/j.jse.2022.01.149) |

No study measured the tendon's wrap angle about the radius. The helper's estimate that the cam needs a 10–11 mm wrapping radius is not borne out: the default's 6.3 mm cylinder already gives Schmidt's levers, because the cylinder's axis lies off the forearm's rotation axis.

## 2. Holzbaur's elbow extension

Each man at his own size, elbow 90°, forearm −75°, `Protocol::Elbow` (`elbow_parts strength`; computed here):

| Man | Base extension (ratio) | Now (ratio) |
|---|---|---|
| M1 | 38.1 N·m (0.61) | 41.7 (0.67) |
| M2 | 44.6 (0.77) | 48.9 (0.85) |
| M3 | 49.5 (0.95) | 54.2 (1.04) |
| M4 | 39.2 (0.57) | 42.9 (0.62) |
| M5 | 49.1 (0.80) | 53.8 (0.88) |
| **Mean ratio** | **0.74** | **0.81** |

Flexion is unchanged in effect: 0.927 → 0.933.

**Per muscle at M2's size** (`out_strength_M2_*.txt`):

| Muscle | Lever at 90° (mm) | l/l0 | Extension (N·m) |
|---|---|---|---|
| triceps long | 22.18 → 25.01 | 0.923 → 0.950 | 14.97 → 17.27 |
| triceps lateral | 21.63 → 23.21 | 1.032 → 1.055 | 22.42 → 23.86 |
| triceps medial | 18.83 | 1.069 | 10.04 |
| anconeus | −10.54 → −10.57 | | 1.59 → 1.61 |
| ECRB, ECU, ED (antagonist-driven at 0.30) | now extend | | 0 → 0.59 |

- **Why the levers rose (derived from the build reports).**
  - A cylinder is no larger than its distance from the path's points.
  - With the atlas insertions (13.8 and 15.5 mm from the olecranon's tip) the long and lateral heads' cylinders were capped at 21.8 and 21.3 mm.
  - With the measured 19.9 mm they take the atlas muscle's own layer over the humerus, 24.5 and 22.8 mm.
- **Against measurement.**
  - Murray 2002 (full, 10 arms, triceps as one muscle): peak 23 ± 3 mm (18–28) at 44° (31–62°). The model's cylinders lie within 0.5 SD of that peak.
  - Measured levers fall with flexion: Murray 1995's two arms had their largest in the first 40°, and `sugisaki2010` (abstract, 18 living subjects, MRI) had 23.9 ± 1.4 mm at 30° and 17.4 ± 1.3 at 110°.
  - Interpolated linearly (derived; abstract values are leads), about 19 mm at 90°. The long head's 25.0 would be +4.6 SD on it.
- **(judged)** The 0.81 rests on a cylinder that keeps the triceps's peak lever at 90°. The fix is a surface whose lever falls with flexion, set from Sugisaki's five angles (full text needed) or another measured lever–angle series. Re-sizing the cylinder to one angle's value would be tuning.
- The window 0.6–0.8 is the model's own (its comment says so). It is not loosened here. The quotes lane should re-pin it with this trace, or replace it with a like-for-like test once the triceps's lever shape is measured.

## 3. The relaxed rest

Muscles alone, relaxed, rigid tendons, in the test's posture (shoulder flexed 90°, forearm 45° pronated; `elbow_parts relaxed`, `out_relaxed_*.txt`). The real-elbow test adds the joint's own tissues; it reads 57.3° (base, passive round M1) and 51.2° now.

| N·m (positive flexes) | 50° base | 50° now | 60° base | 60° now |
|---|---|---|---|---|
| brachioradialis | 0.132 | 0.132 | 0.058 | 0.058 |
| triceps long | −0.063 | −0.093 | −0.107 | −0.168 |
| ECRB | 0.016 | −0.001 | 0.016 | −0.003 |
| others | 0.017 | 0.018 | 0.009 | 0.009 |
| **total** | 0.102 | 0.056 | −0.024 | −0.104 |
| **zero** | **58.1°** | | **53.5°** | |

- Triceps long carries 65–76 % of the change and ECRB 24–37 %.
- The long head's fibres at 60° are 1.275 of optimal, against 1.259: its larger lever stretches them faster.
- ECRB's measured origin makes it an extensor beyond about 45°, as Gray describes.
- **(judged)** The rest was fragile before. Passive round M1 found one standard error on the triceps's operating length moved it by 4°. It now follows the same triceps lever as section 2. The variant's 52.5° has the same cause.

## 4. ECRL

- Peak 25.57 mm at 103° (base 30.96 at 110°).
- Murray's relation gives Ds ≈ 25.0 mm for the model. 26 mm needs Ds ≈ 25.5.
- `bernholt2020` (full, 10 men) prints only the footprint's ends: 45.2 mm proximal, 12.9 posterior and 19.9 medial of EL, to 4.2 distal, 15.6 anterior and 2.3 medial.
- The midpoint is constructed. The area-weighted centroid would sit higher if the footprint is wider on the ridge, but it is unmeasured.
- Not moved. Data request: Bernholt's footprint outlines, or `kacena-merrell2026`'s full text.

## 5. What changed

- **New test:** `atlas_forearm::the_biceps_supinates_as_schmidt_2019_measured` (measured, mean ± 2 SD, both heads). It passes on the default and fails on the mean bones (z up to +2.83).
- **New probes:** `elbow_parts.rs` and `shaft_path.rs` (examples), plus `tools/research/e1/`.
- **Registered:** `schmidt2015` (abstract) in `reference/sources/elbow-e1.toml`. `schmidt2019` was already registered (`tendon-sheaths.toml`, R18g); its entry now has the full author list and E1's reading. `miller2025` (`elbow-attachments.toml`) and `matsuki2020` (`soft-tissue-design.toml`) were already registered. Citations were checked against Crossref.
- **Data:**
  - `reference/measurements/a_schmidt2019_table1_biceps_supination_moment_arms.csv` (derived means and SDs; no table copied, non-commercial licence);
  - its subject record `reference/measurements/subjects/elbow-e1.toml` (8 men: the female half is missing).
- **Chapters (text, no pinned quote changed):**
  - `muscle/whole-arm-1d.md`: the biceps's late peak, Schmidt's check, Holzbaur's 0.81 trace and ECRL;
  - `joints/passive-elbow.md`: what moved the rest.
- **Not changed:** every model file, every quote and window. `tissue.json` is not touched.

## 6. Quotes and windows for the quotes lane (beyond stage 4b's 19)

- `atlas_arm::elbow_strength_compared_with_each_man_of_holzbaur_2007`: the extension window 0.6–0.8 is the model's own. The mean is now 0.81 (M1–M5 0.67, 0.85, 1.04, 0.62, 0.88).
- `muscle/whole-arm-1d.md`, "Turning the forearm":
  - the quoted "11.0 mm" largest supination lever at elbow 85°; the model now prints 9.4 mm at 40° of pronation, and `atlas_forearm`'s Murray 1995 check still passes;
  - "Five more men" quotes 0.93 and 0.74; the model now gives 0.93 and 0.81.
- `book/src/muscle/whole-arm-1d.md` "Biceps peaked in time…" says "with the forearm palm up the model peaks at 95°". That is still the model's value at −75° and needs no change.

## 7. Next

1. **The upper forearm against the flexion axis** (biceps and brachialis both late):
   - compare the model's coronoid, tuberosity and radial-neck positions relative to the axis with measured coordinates (`an1981`, closed; data request);
   - check the flexion angle's zero against Murray's "full extension".
2. **The triceps's lever against flexion:**
   - obtain `sugisaki2010`'s five angles;
   - replace the constant-radius cylinders with a surface whose lever falls as measured;
   - then re-run Holzbaur's extension, the relaxed rest and stiffness, and Pinter's extension shape (the same flat-lever cause, passive round M2).
3. **The variant's supination levers** (+2.8 SD): its 10.1 mm shaft cylinder, against `schmidt2015`'s 11 mm footprint and `schmidt2019`'s levers. Settle the styloid-versus-front convention (section 1) for both families of bearing.
4. **ECRL's footprint centroid** (data request).
5. **The lacertus fibrosus** (`miller2025`, full text): a structure the model lacks that changes the biceps's flexion lever above 80°.

## 8. Checks run

- **Workspace tests** (measure profile, 45 W, other lanes running): **1,515 passed, 65 failed, 139 ignored.**
  - The 65 are exactly stage 4b's post-merge set: its own 24, H2t's 3 and the base's 38.
  - None is new; the new Schmidt test passes on the default.
  - Against stage 4b's pre-merge list, the 3 H2t grip checks are added and the 4 that H2s fixed are gone, as its report says.
- **On the variant** (`KENOMA_VARIANT=mean-bones`, the new test only): fails, z up to +2.83 (section 1).
- `cargo clippy --profile measure --workspace --all-targets`: clean.
- `arm_builder --check`: passes (no model file changed).
- `python3 tools/book/sources.py check`: 2,586 sources ok, 0 unclassified non-commercial rows.
- `./book/build.sh`: built (its one HTML warning, `<run>` in the sources page, comes from an older registry entry). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs were not touched, and the long tissue curl was not run.
