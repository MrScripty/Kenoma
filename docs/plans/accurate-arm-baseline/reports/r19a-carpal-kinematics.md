# R19a: measured carpal kinematics from open 4-D CT data

Collected on 2026-11-18 for research round R19 (base `feature/accurate-arm-baseline` at f7f60017). It answers the owner's instruction of 2026-11-18: all eight carpal bones belong in the model and the simulation, reached through a staged two-row carpus driven by measured kinematics, and real measurements, such as 4-D CT, must drive it. It extends `r18d-wrist-druj.md` (R18d, sections 4, 6 and 8) and does not repeat it: values R18d holds are cited by registry id. No code, spec, register, book, plan, issue, ledger or registry file was changed. No cargo was run. Nothing was committed.

Every "computed here" number comes from a script in `tools/research/r19a/` (standard library, `python3 -I`, run from the repository root; `tools/research/r19a/README.md` has the commands, inputs and checksums):

- `r19a_fetch.py`: downloads the open data (38 MB, CC BY 4.0) into the git-ignored `local/research-data/andreassen2026/` and extracts only the transforms and meshes, sha256-checked.
- `r19a_carpal_kinematics.py`: sections 2–4. Expected `322 of 322 values match the report`.
- `r19a_atlas_carpus.py`: section 5. Expected `452 of 452 values match the report` (about 4 minutes).
- `r19a_arithmetic.py`: literature composites of sections 3–4 and arithmetic on printed values. Expected `42 of 42 values match the report`.

**Labels**, as in R10a and R18d: `full` (methods and the passages used were read); `abstract` (numbers are leads, not inputs); "as quoted"; "computed here" (this report's scripts); **Derived** (from sourced values plus a stated assumption); **(judgement)** (a reading of the evidence no single source states).

## Summary

1. **Open data: one usable set downloaded, one usable set behind a login.**
   - `andreassen2026data` (Mayo Clinic; Zenodo 18353473) is **CC BY 4.0**, confirmed from the licence text in its README and from the record. It holds three healthy right wrists: the static-CT meshes of all eight carpal bones, the radius, ulna, metacarpals and phalanges, and 4-D CT kinematics of five carpal bones (scaphoid, lunate, capitate, trapezium, trapezoid) at 15 time points per motion. 4-D CT is a CT scanner run continuously so that it takes a 3-D image every 66 ms while the wrist moves. The models and code records are CC BY-NC and were not fetched.
   - The Brown carpal database (`akhbari2019`; 120 wrists, all carpal bones, 1,215 positions) is under the plain MIT licence (text read on SimTK; confirmed by the lead). Its 606 MB download needs a SimTK account, so it is **Access needed**. It is the source that would give the population spread this report cannot.
2. **How the two rows share the motion** (computed here, pooled over two participants, one per motion direction):
   - A "coupling coefficient" is how many degrees a carpal bone turns per degree the hand turns.
   - Proximal row, taken as the mean of scaphoid and lunate: **0.61 of wrist flexion–extension** and **0.32 of radial–ulnar deviation**, so the midcarpal joint takes 39 % and 68 %. Lunate alone: 0.45 and 0.27 (midcarpal 55 % and 73 %).
   - These sit inside R18d's ranges (midcarpal 30–63 % of flexion–extension, 60–86 % of deviation). They are within 0.02–0.06 of the in vivo means of `wolfe2000` and `rainbow2012`.
   - The proximal row **extends 0.70° per degree of ulnar deviation** and flexes in radial deviation. This is the strongest coupling in the data, and its sign agrees with `kaufmann2005` and `brinkhorst2020`.
3. **The distal row moves as one**: trapezium and trapezoid stay within 2.8° and 3.6° RMS of the capitate (RMS, root mean square, is a typical size of the scatter). This is inside the 1.2–4.3° test–retest error of 4-D CT (`brinkhorst2020`) and matches `akhbari2019`'s "within about 3°". **The proximal row does not**: the scaphoid turns 5.7° RMS against the lunate, up to 16°.
4. **The wrist centre is nearly fixed.** The hand's instantaneous axes in flexion–extension cross the sagittal plane within 1.5–2.1 mm (median) of one point, 4–5 mm distal to the capitate's proximal pole. That is the capitate head. The scaphoid and lunate axes pass 1.6–3.6 mm from that pole (`rainbow2012` says "near the proximal capitate").
5. **Data problems found and handled.** Participant 3's trapezium and trapezoid files carry each other's names. 15 of the 450 tracked bone-frames are tracking failures, for example two bones given identical matrices, and were excluded. Each motion direction has one participant only, and the flexion–extension trial's path is oblique: flexion with radial deviation, 25–30° from pure flexion.
6. **Proposed staged model.**
   - Radius → proximal-row body → hand (distal row plus metacarpals). The row's angles are fixed linear functions of the hand's two angles: row FE = 0.6·FE − 0.7·RUD, row RUD = 0.3·RUD. There are no new degrees of freedom.
   - The validation targets are per bone (section 4.2). The full eight-bone model then needs ligament stiffnesses, which are unmeasured for most carpal ligaments (R18d section 6), and carpal cartilage thickness, which has never been measured. It also needs the Brown database for triquetrum, hamate and pisiform motion, which the open 4-D CT set does not track.
7. **The atlas carpus** (BodyParts3D FJ3383, FJ3374 and the other six).
   - Its bones have normal shapes: 0.5–1.3 mm RMS from the CT bones after scaling. The carpus is 5 % smaller in length than the participants' mean.
   - It is assembled wrongly for simulation. It sits 6–9 mm ulnar of where the participants' carpi sit on the radius, the radiolunate joint is open by 4.8 mm (0.8–1.6 mm in the CT), the intercarpal joints have no cartilage space, and the atlas scaphoid is about 20–30° more extended than the measured coupling allows.
   - The angles transfer directly. The carpus must be re-seated before it can serve as the neutral pose (section 5.5).

Open questions for the owner: whether to obtain a SimTK account for the Brown database (606 MB, MIT); whether to commit the CC BY transforms and smoothed meshes (about 10 MB) so that labs can use them; and whether a single linear coupling is acceptable for the first two-row model, or flexion and extension should get separate coefficients (the sources disagree on the asymmetry, section 3.3).

## 1. Open carpal kinematics data and their licences

| Data set | What it holds | Licence (text read) | Used here |
|---|---|---|---|
| `andreassen2026data`: Andreassen TE, Trentadue TP, Thoreson AR, An KN, Kakar S, Zhao KD (2026), *Rapid Personalized Computational Modeling of the Wrist – Data*, Zenodo 18353473 (concept 10.5281/zenodo.18166548) | 3 healthy right wrists (P1 F 39 y, P2 M 38 y, P3 F 29 y; `andreassen2026` Table 1). Static-CT bone meshes (raw ASCII and smoothed binary STL) of radius, ulna, all 8 carpals, 5 metacarpals, 14 phalanges. 4-D CT transforms (15 frames, 66 ms apart) for an unresisted and a resisted cycle: P1 radial–ulnar deviation, P2 grip, P3 flexion–extension. Tracked bones: capitate, scaphoid, lunate, trapezium, trapezoid (and Mc1/Mc2 in some trials); **not** triquetrum, hamate or pisiform. 37.8 MB | **CC BY 4.0**: README "Licensing": "This work is provided under a Creative Commons Attribution 4.0 International"; Zenodo metadata `cc-by-4.0` | yes: 41 transform CSVs and 87 smoothed meshes extracted (sha256 in `r19a_inputs.py`) |
| Same authors, *– Models* (Zenodo 18354296) and *– Software* (Zenodo 18166629, 926 MB) | Abaqus/HyperMesh models of P2; MATLAB morphing code | **CC BY-NC 4.0** (metadata) | no (not fetched) |
| Brown carpal database (`akhbari2019`, `moore2007`; SimTK project carpal-database, DOI 10.18735/50S1-5A30) | 90 healthy adults (43 M, 47 F), 120 wrists, all carpal bones plus radius and ulna, 1,215 positions; quadratic-surface predictive model; MATLAB GUI. "Manuscript Version" zip 606 MB; scaphoid models 26 MB | **MIT**: "Copyright (c) 2019, Brown University. Permission is hereby granted, free of charge…" read on simtk.org/frs/?group_id=1665, confirmed by the lead | no: every download redirects to the SimTK login (**Access needed**) |
| `marques2021` FEBio model (Marqués R et al., Zenodo 5607291) | FE model of radius, scaphoid, lunate, capitate **with cartilage and ligaments**, 488 MB | **CC BY 4.0** (metadata) | no; flagged as the open source of carpal cartilage and ligament geometry for the full model (section 4.3) |
| `brinkhorst2020` (Skeletal Radiol 50:351) | 20 adults (11 M, 9 F; 27 ± 4 y), 40 wrists, 4-D CT of FE and RUD | article CC BY 4.0; **no data shared** (no data statement; supplementary videos only) | numbers only (test–retest error, directions) |
| `hamze2020forearm` (Zenodo 3728255, CC BY 4.0) | forearm geometry, no carpals | CC BY 4.0 | not relevant here |

A Zenodo search ("carpal kinematics", "4DCT wrist", "scaphoid lunate kinematics", "carpal bones CT", "wrist kinematics biplane") found no other open carpal kinematics set. **Registry note for the lead:** `reference/sources/wrist-forearm-joints.toml` records `andreassen2026data` with `licence_class = "non-commercial"` and read "abstract". The data record is CC BY 4.0 (open), and it is now read in full, data included. Only the sister models and code records are NC.

## 2. The data and how they were analysed

### 2.1 Frames and angles

- **The radius coordinate system (RCS).** Each transform maps a bone's static-CT mesh into "a modified ISB standard" radius frame (`andreassen2026`, citing Coburn 2007); the radius matrix is the identity. Read from the meshes (computed here):
  - the ulna's centroid is at x = +22 to +26 mm, so **+x is ulnar**;
  - the pisiform's is at y = +12 to +14 mm, so **+y is volar**;
  - the capitate's is at z = +19 to +20 mm, so **+z is distal**.

  The bone meshes are in their static-CT positions. A transform is therefore the bone's motion from the static scan. The static scan is "neutral" only as the participant held it.
- **Wrist angle** = the capitate's attitude from the static pose. Its rotation vector (angle × unit axis) is split on the RCS axes: FE = −x component (flexion positive), RUD = +y component (ulnar deviation positive), twist = z. Under 50° this differs from an Euler decomposition by a few per cent.
- **Coupling fits.** Each bone's FE and RUD are regressed on the wrist's FE and RUD, with one intercept per trial so that each trial keeps its own offset. The fit is pooled over P1's and P3's two trials each, 60 frames.

### 2.2 Wrist range covered (computed here)

| Trial | Wrist FE range (flexion +) | Wrist RUD range (ulnar +) |
|---|---|---|
| P1 unresisted / resisted (RUD) | −16.6 to −8.4 / −19.3 to −9.2° | −7.8 to 35.5 / −10.6 to 37.3° |
| P2 unresisted / resisted (grip) | −20.0 to −18.7 / −21.7 to −21.5° | −13.2 to −12.5 / −20.3 to −20.2° |
| P3 unresisted / resisted (FE) | −50.0 to 20.0 / −44.7 to 4.1° | −26.1 to 6.4 / −14.7 to 12.4° |

- P3 flexes only 20° past its static pose (4° when resisted); the extension side is better covered.
- **P3's path is a single oblique arc**: wrist FE and RUD correlate at −1.00 in both trials (computed here). It flexes with radial deviation and extends with ulnar deviation. The capitate's helical axis lies 25° (unresisted) and 30° (resisted) from the pure flexion axis.
- This is the opposite obliquity to the dart-thrower's path (radial extension to ulnar flexion; `crisco2005`, `crisco2011`). It is also opposite to `brinkhorst2020`'s group description ("all three bones deviate ulnarly during flexion and radially during extension").
- One participant's habit cannot be generalised **(judgement)**. Because of it, P3 alone cannot separate the effect of FE from that of RUD, and the pooled fit with P1 is needed (section 3.1).

### 2.3 Data quality (computed here)

- **Swapped names.** Participant 3's mesh named "Trapezium" lies dorsal and 12 mm from the capitate, 1.23 cm³. The one named "Trapezoid" lies volar-radial and 21 mm away, 1.74 cm³. In P1 and P2 the trapezium is the larger, volar-radial bone. The transforms keep each mesh assembled through every frame, so only the names are swapped; the scripts read them under the corrected names.
- **Tracking failures excluded (15 bone-frames):**
  - P1 resisted, frames 12–15: the trapezium and trapezoid carry identical matrices, and their poses jump to near the static pose.
  - Further distal-row frames lie more than 10° from the trial's median pose relative to the capitate: P1 unresisted trapezoid 4 and 10, trapezium 6 and 7 (the trapezium's centroid jumps 7.7 mm); P1 resisted frame 2; P3 resisted trapezoid frame 3.
  - The 10° screen uses the prior that the distal row is rigid to about 3° (`akhbari2019`). It is a judgement, stated so that it can be changed.
- **Suspected but kept:** the lunate in P1 unresisted frame 11 and P1 resisted frame 13 departs 9–13° from the scaphoid's trend for one frame. These frames inflate the lunate's residuals (3.2° RMS, against 2.3° for the scaphoid).

## 3. Results

### 3.1 Coupling of each tracked bone to the hand (computed here)

The pooled fit is bone angle = c_trial + a·(wrist FE) + b·(wrist RUD), with 60 frames for the proximal bones and 52–53 for the distal (standard errors 0.01–0.04):

| Bone | FE per wrist FE | FE per wrist RUD | RUD per wrist FE | RUD per wrist RUD | Residual RMS FE / RUD |
|---|---|---|---|---|---|
| Lunate | 0.45 | −0.68 | 0.00 | 0.27 | 3.2 / 2.1° |
| Scaphoid | 0.77 | −0.71 | −0.06 | 0.37 | 2.3 / 1.4° |
| Proximal row (mean of the two) | 0.61 | −0.70 | −0.03 | 0.32 | 2.6 / 1.3° |
| Trapezoid | 0.99 | 0.08 | −0.14 | 1.04 | 1.3 / 2.2° |
| Trapezium | 0.98 | 0.04 | 0.00 | 1.08 | 1.2 / 2.5° |

- **The distal row follows the capitate** (coefficients 0.98–1.08 on the matching angle, cross terms ≤ 0.14).
- **The proximal row's FE is driven by both wrist angles.** It flexes with the wrist (0.45–0.77) and extends in ulnar deviation (−0.68 to −0.71), which `brinkhorst2020` describes qualitatively ("the lunate and scaphoid extend with ulnar deviation and flex with radial deviation"). It deviates only about a third as much as the hand.
- **The fitted intercepts are consistent.** At the static pose, the lunate sits 4.4–5.9° more extended than the linear coupling predicts in all four trials of both participants (scaphoid 1.9–4.6°). Either the static scans share a posture, or the coupling is not linear through zero.
- **Per participant**, the coefficients are less stable, because each path is close to one-dimensional. P1's wrist FE and RUD correlate at 0.97 and 0.89; P3's at −1.00. The P1-only standard errors on FE-per-FE reach 0.4–0.65. **Use the pooled fit (judgement).**

### 3.2 How the motion divides between radiocarpal and midcarpal joints

Midcarpal share = 1 − (proximal-row rotation per unit wrist rotation about the same axis):

| Proximal row taken as | FE: R19a pooled | FE: published | RUD: R19a pooled | RUD: published |
|---|---|---|---|---|
| Lunate | 55 % | 32–58 % in vivo (`wolfe2000` flexion 54, extension 32; `rainbow2012` 54–58); 30–63 % across R18d's four studies | 73 % | 60 % radial, 86 % ulnar (`kaufmann2005`, cadaver) |
| Scaphoid | 23 % | 1–30 % in vivo (`wolfe2000`, `rainbow2012`) | 63 % | — |
| Mean of the two | 39 % | in vivo row fraction 0.58–0.84, mean 0.65, so midcarpal 35 % (computed here from `wolfe2000`, `rainbow2012`) | 68 % | 73 % (mean of `kaufmann2005`'s two directions) |

- The R19a row fractions differ from the in vivo literature means by −0.06 (lunate), −0.02 (scaphoid) and −0.04 (row) in FE, and by +0.05 against `kaufmann2005` in RUD (computed here, `r19a_arithmetic.py`).
- The literature fractions are ratios of rotations at the end of range, which mix in any coupled deviation. The R19a fit separates FE from RUD, but only by pooling two participants.

### 3.3 Flexion side against extension side

After removing the pooled RUD effect, P3's proximal row turns 0.65 per degree of wrist extension and 0.38 (SE 0.05) per degree of flexion; lunate 0.50 and 0.19, scaphoid 0.81 and 0.58.

- R19a: the radiocarpal joint takes more of extension than of flexion.
- `wolfe2000` (active): the same direction (lunate 0.46 flexion, 0.68 extension).
- `rainbow2012` (extreme, loaded): no asymmetry (row 0.58 both ways).
- `stoesser2016` (cadaver): the opposite (row 0.83 flexion, 0.60 extension).
- The R19a flexion side spans only 20°. **The evidence does not settle the asymmetry (judgement).** Start the model with one coefficient and keep the asymmetry as a test.

**Helical-angle ratios between the extreme poses** (the `rainbow2012` measure; computed here): P3 scaphoid 97 % / 107 % and lunate 67 % / 75 % of the capitate (unresisted / resisted); P1 scaphoid 67 % / 62 % and lunate 72 % / 65 %. P3's scaphoid ratio exceeds `rainbow2012`'s 70–74 % because its path adds radial deviation to flexion, and the scaphoid flexes in radial deviation (section 3.1).

### 3.4 Do the bones within a row move as one? (computed here, all six trials)

| Pair | RMS change of relative orientation | 90th percentile | Largest in a motion trial |
|---|---|---|---|
| Trapezium against capitate | 2.8° | 4.7° | 7.8° |
| Trapezoid against capitate | 3.6° | 6.3° | 9.9° |
| Scaphoid against lunate | 5.7° | 9.5° | 16.3° |

- **The distal row is rigid within the measurement's own repeatability.** 4-D CT test–retest RMSD is 1.17–4.29° (`brinkhorst2020`, full, 40 wrists), and `akhbari2019` gives "within about 3°" from 120 wrists.
- **The proximal row is not rigid.** The scaphoid moves against the lunate by several degrees, the scapholunate motion that `stoesser2016` measured as 25 % and 46 % of the wrist arc in the cadaver. A single proximal-row body therefore stands for two bones that diverge by about 6° RMS (judgement: acceptable for the staged model; the full model resolves it).

### 3.5 Helical axes and the wrist centre (computed here)

**Between the extreme poses of each trial** (angle; axis distance from the capitate's proximal pole):

| Trial | Capitate | Scaphoid | Lunate | Capitate relative to lunate (midcarpal) |
|---|---|---|---|---|
| P3 unresisted (FE) | 77.0°; 4.1 mm | 75.1°; 3.3 mm | 51.6°; 3.2 mm | 29.3°; 8.2 mm; axis 47° from the FE axis |
| P3 resisted | 56.0°; 4.2 mm | 59.9°; 3.2 mm | 41.8°; 3.6 mm | 20.8°; 5.4 mm; 68° |
| P1 unresisted (RUD) | 44.2°; 7.2 mm | 29.8°; 2.3 mm | 31.7°; 1.9 mm | 45.2°; 5.6 mm; 44° |
| P1 resisted | 49.0°; 7.2 mm | 30.5°; 2.6 mm | 31.8°; 1.6 mm | 50.1°; 5.5 mm; 46° |

- **Radiocarpal axes.** The scaphoid's and lunate's axes pass 1.6–3.6 mm from the capitate's proximal pole, as `rainbow2012` found in 12 adults. In deviation the proximal bones turn about axes 56–64° from the deviation axis: mostly flexion–extension, as section 3.1 says.
- **Midcarpal axes.** The capitate's motion relative to the lunate is oblique, 44–68° from the FE axis. In P1 it is ulnar flexion and radial extension, the dart-thrower's plane. This is the known midcarpal obliquity that `crisco2011`'s tilted stiffness ellipse reflects (26.6°).
- **Screw translation** along the axes is 1.5–4.1 mm.
- **How fixed is the hand's flexion axis?** Incremental axes, taken between successive frames at least 8° apart, cross the plane through the capitate centroid at:
  - unresisted: mean (y, z) = (1.3, 11.7) mm, median scatter 2.1 mm, worst 5.7 mm (7 axes);
  - resisted: (0.8, 11.0) mm, median scatter 1.5 mm, worst 4.6 mm (8 axes).

  The capitate's proximal pole is at z = 7.0 mm, so the mean axis passes 4.0–4.7 mm distal to it, through the capitate head. **A fixed wrist centre in the capitate head is good to about 2 mm typical and 5–6 mm worst**, the first measured answer to R18d's lab L4 question (single participant).

**Centroid travel** over each motion trial (largest distance between two frames): capitate 11.0 / 8.5 mm (P3), 3.9 / 4.6 mm (P1); scaphoid 7.2 / 6.7 and 3.5 / 3.6 mm; lunate 5.1 / 5.1 and 2.8 / 2.9 mm.

### 3.6 Radiocarpal proximity patches (computed here)

The data have no cartilage, so "contact" is approximated as radius surface within 2.5 mm of the carpal bone, the definition `rainbow2012` used.

| Trial | Radioscaphoid patch, mm² (end 1 → end 2) | Radiolunate patch, mm² | Patch-centre travel S / L | Smallest bone gap S / L |
|---|---|---|---|---|
| P3 unresisted (extension → flexion) | 123 → 164 | 171 → 124 | 2.5 / 2.7 mm | 0.55 / 0.78 mm |
| P3 resisted | 108 → 165 | 172 → 122 | 3.5 / 2.9 mm | 0.59 / 0.67 mm |
| P1 unresisted (radial → ulnar) | 168 → 132 | 74 → 145 | 1.7 / 1.9 mm | 0.66 / 1.05 mm |
| P1 resisted | 173 → 135 | 48 → 142 | 1.9 / 2.9 mm | 0.77 / 1.03 mm |

- **Lunate.** Its patch grows two- to threefold from radial to ulnar deviation, as the lunate moves fully onto the radius. It shrinks by 27–29 % from extension to flexion, the direction `rainbow2012` reports (−40 % by extreme flexion).
- **Scaphoid.** Its patch grows toward P3's flexion end, unlike `rainbow2012`'s −66 %. P3's flexion is only 20° and carries radial deviation, which loads the scaphoid fossa.
- **Patch centres** move 1.7–3.5 mm. In P3 they shift ulnarly by 1.5–3.0 mm toward flexion; in P1 radially by 1.6–2.0 mm toward ulnar deviation.
- **Bone-to-bone gaps** of 0.55–1.05 mm bound the summed cartilage thickness in these joints under the motion's load. The radius' cartilage alone is 0.70–0.75 mm (`miyamura2020`, abstract), which leaves only 0–0.3 mm for the carpal side at the closest points **(judgement: smoothed meshes, a lower bound)**.

### 3.7 A held-out check: the grip trials (computed here)

P2 gripped with the wrist still at FE −20.0° and RUD −12.6° (unresisted), and at −21.7° and −20.3° (resisted). The pooled coupling of section 3.1 was fitted on P1 and P3 only. Adding the mean fitted offset, it predicts P2's proximal bones as follows (measured → predicted):

| P2 trial | Lunate FE | Lunate RUD | Scaphoid FE | Scaphoid RUD |
|---|---|---|---|---|
| Unresisted grip | −4.2 → −5.5° | −1.7 → −1.9° | −11.4 → −10.1° | −3.9 → −4.1° |
| Resisted grip | −3.3 → −1.1° | −3.1 → −4.0° | −12.9 → −6.0° | −7.9 → −6.8° |

- **Unresisted grip:** the prediction holds within 1.3° on a third participant.
- **Resisted grip:** the scaphoid sits 6.9° more extended than predicted ("FE −12.9 against −6.0"; FE is flexion-positive). The mean-offset prediction misses by 0.9–6.9°, the order of the model's residual RMS plus a load effect.
- No study read gives grip-induced carpal rotation in a form that could be compared. `rainbow2012` reports grip as its neutral pose only. The 7° is a single-participant observation.

## 4. Proposed model data

### 4.1 Staged two-row model: coupling functions

Bodies: radius → **proximal row** (scaphoid, lunate and triquetrum meshes; pisiform with the triquetrum) → **hand** (trapezium, trapezoid, capitate, hamate and the metacarpals, rigid). The hand keeps the model's two wrist angles θ_FE and θ_RUD. The row's angles are prescribed:

- φ_FE = α·θ_FE + β·θ_RUD
- φ_RUD = γ·θ_FE + δ·θ_RUD
- twist = 0

The midcarpal joint takes the remainder, so the hand's pose relative to the radius is unchanged by the split, and a tendon fixed to radius and hand keeps its path (R18d's Lean statement 2 for coaxial joints). Proposed coefficients:

| Coefficient | Proposed | Range | Evidence |
|---|---|---|---|
| α (row FE per wrist FE) | **0.6** | 0.45 (lunate alone) to 0.84 (in vivo row, extension) | R19a pooled 0.61 (SE 0.02); in vivo literature row 0.58–0.84, mean 0.65 (computed here); Gonzalez 1997 model 0.5 (R18d) |
| β (row FE per wrist RUD; negative = extends in ulnar deviation) | **−0.7** | −0.65 to −0.71 (R19a bones and participants) | R19a pooled −0.70 (SE 0.03), from one RUD participant; sign confirmed by `brinkhorst2020` and `kaufmann2005`; **no second quantitative source** |
| γ (row RUD per wrist FE) | **0** | −0.06 to 0 | R19a pooled −0.03 |
| δ (row RUD per wrist RUD) | **0.3** | 0.14 (ulnar, cadaver) to 0.40 (radial, cadaver); R19a 0.27–0.37 | R19a pooled 0.32; `kaufmann2005` (abstract) mean 0.27 |
| Row offset at wrist zero | 0 | the lunate sits 4–6° more extended than predicted at the static pose (section 3.1) | define zero at the model's neutral pose |

**Joint centres.**
- Radiocarpal: place the proximal row's rotation centre on the line through the capitate's proximal pole, 2 mm distal to it. The measured radiocarpal axes pass 1.6–3.6 mm from the pole.
- Midcarpal: place it at the capitate-head centre, 4–5 mm distal to the pole. The hand's mean flexion axis crosses at 4.0–4.7 mm, and the midcarpal axes pass 5.4–8.2 mm from the pole.
- Both are within the 2 mm median scatter of the measured axes **(judgement)**.

**Expected error of the staged model**, against measured bones: 2.3–3.2° RMS in FE and 1.4–2.1° in RUD for the individual bones (pooled residuals), plus about 6° RMS from treating scaphoid and lunate as one body, plus the 1.2–4.3° error of 4-D CT itself. `akhbari2019`'s regression on 120 wrists reaches 2.7–6.0° (R18d), the same order.

### 4.2 Full eight-bone model: validation targets

For a model with free carpal bones held by ligaments and cartilage contact, each target is driven by the measured hand pose and compared bone by bone:

| Id | Target | Value | Source |
|---|---|---|---|
| T-C1 | Scaphoid FE and RUD per wrist FE and RUD | 0.77, −0.71; −0.06, 0.37 (RMS 2.3 / 1.4°) | R19a section 3.1 (2 participants) |
| T-C2 | Lunate, the same | 0.45, −0.68; 0.00, 0.27 (RMS 3.2 / 2.1°) | R19a |
| T-C3 | Trapezium and trapezoid relative to capitate | within 2.8–3.6° RMS | R19a; `akhbari2019` (~3°) |
| T-C4 | Scapholunate relative rotation | 5.7° RMS, up to 16° | R19a; `stoesser2016` (25 % and 46 % of the arc) |
| T-C5 | Radiocarpal helical axes | within 1.6–3.6 mm of the capitate's proximal pole | R19a; `rainbow2012` |
| T-C6 | Midcarpal axis obliquity | 44–68° from the FE axis | R19a |
| T-C7 | Radiolunate patch, radial → ulnar deviation | ×2.0 to ×3.0 (48–74 → 142–145 mm²) | R19a |
| T-C8 | Patch-centre travel | 1.7–3.5 mm | R19a; `rainbow2012` 5.5 mm (flexion, radioscaphoid) |
| T-C9 | Scaphoid in loaded grip | about 7° more extended than unloaded coupling predicts (FE −12.9° measured against −6.0° predicted) | R19a section 3.7 (1 participant) |
| T-C10 | Population spread of every carpal bone, including triquetrum, hamate and pisiform | RMSE 2.7–6.0° (FE), 2.2–5.0° (RUD) for the database regression | `akhbari2019`; raw data **Access needed** |
| T-C11 | Extreme-pose ratios | scaphoid 70–74 %, lunate 42–46 % of the capitate | `rainbow2012` |

**What the full model still needs:**

| Need | Status | Source |
|---|---|---|
| Carpal ligament stiffness and slack length | model inputs only (10–150 N/mm); SLIL and LTIL failure loads by abstract; no primary extrinsic tensile test read | R18d section 6; `andreassen2026` Table 2; `marques2021` |
| Ligament footprints on the carpal bones | none measured in an open text | R18d section 6.2; **Access needed** (Berger 2001; Berger & Landsmeer 1990) |
| Ligament and cartilage geometry | open FEBio meshes (radius, scaphoid, lunate, capitate, cartilage, ligaments), CC BY 4.0, 488 MB | `marques2021` (Zenodo 5607291), not yet downloaded |
| Carpal cartilage thickness | not measured; the Mayo model morphs a template to about 0.35 mm elements | R18d section 4.4; bone gaps here, 0.55–1.05 mm, as an upper bound for the summed layers |
| Cartilage contact law | calibrated pressure–overclosure (`andreassen2026`) or Mooney–Rivlin C10 4.1 / C01 0.41 MPa borrowed from other joints | R18d section 4.4 |
| Triquetrum, hamate and pisiform kinematics | not in the open 4-D CT set | Brown database (**Access needed**) |
| Muscle forces through the carpus | FCU through the pisiform; the other wrist motors insert on the metacarpals | R18d section 4.1 |

### 4.3 Proposed CSV rows

For `reference/joints/wrist_carpus.csv` (the header R18d proposed, as `ligaments.csv`):

```
joint,structure,quantity,value,unit,spread_sd_or_range,original_value_and_unit,n,specimen_protocol,source_id,locator,read_level,note
wrist,proximal row (mean of scaphoid and lunate),FE per wrist FE; FE per wrist RUD; RUD per wrist FE; RUD per wrist RUD,0.61; -0.70; -0.03; 0.32,deg/deg,SE 0.024; 0.028; 0.012; 0.014,,2 participants (60 frames),"P1 F 39 y (RUD), P3 F 29 y (FE); right dominant; 4DCT 15 frames at 66 ms, unresisted and resisted; pooled linear fit with per-trial intercepts",andreassen2026data,"R19a r19a_carpal_kinematics.py section D",COMPUTED,computed here from CC BY transforms
wrist,lunate,FE per wrist FE; FE per wrist RUD; RUD per wrist FE; RUD per wrist RUD,0.45; -0.68; 0.00; 0.27,deg/deg,SE 0.031; 0.035; 0.020; 0.023,,2 participants (60 frames),as above,andreassen2026data,R19a section D,COMPUTED,residual RMS 3.2 / 2.1 deg
wrist,scaphoid,FE per wrist FE; FE per wrist RUD; RUD per wrist FE; RUD per wrist RUD,0.77; -0.71; -0.06; 0.37,deg/deg,SE 0.021; 0.025; 0.013; 0.015,,2 participants (60 frames),as above,andreassen2026data,R19a section D,COMPUTED,residual RMS 2.3 / 1.4 deg
wrist,midcarpal joint,share of FE; share of RUD (row = mean of scaphoid and lunate),39; 68,%,lunate as row 55; 73. scaphoid as row 23; 63,,2 participants,as above,andreassen2026data,R19a section E,COMPUTED,
wrist,trapezium; trapezoid against capitate,RMS relative rotation,2.8; 3.6,deg,90th percentile 4.7; 6.3,,3 participants (6 trials),as above plus P2 M 38 y grip,andreassen2026data,R19a section F,COMPUTED,within 4DCT repeatability
wrist,scaphoid against lunate,RMS relative rotation; largest,5.7; 16.3,deg,90th percentile 9.5,,3 participants,as above,andreassen2026data,R19a section F,COMPUTED,
wrist,capitate (hand) FE axis,distance distal to capitate proximal pole; median scatter,4.0-4.7; 1.5-2.1,mm,worst 4.6-5.7,,1 participant (2 trials),P3 F 29 y FE,andreassen2026data,R19a section H,COMPUTED,fixed-centre accuracy
wrist,scaphoid; lunate helical axes,distance from capitate proximal pole,1.6-3.6,mm,,,2 participants,as above,andreassen2026data,R19a section G,COMPUTED,
wrist,radiolunate proximity patch (2.5 mm),area radial dev; ulnar dev,48-74; 142-145,mm^2,,,1 participant (2 trials),P1 F 39 y RUD,andreassen2026data,R19a section J,COMPUTED,bone to bone (no cartilage)
wrist,radiocarpal bone gap,smallest gap scaphoid; lunate,0.55-0.77; 0.67-1.05,mm,,,2 participants,as above,andreassen2026data,R19a section J,COMPUTED,smoothed meshes
wrist,4DCT carpal rotation,test-retest RMSD,1.17-4.29,deg,,,40 wrists,"20 adults (11 M, 9 F; 27 +/- 4 y); 4DCT FE and RUD",brinkhorst2020,Table 2,FULL,
```

For the model file (a proposal for `models/arm/arm.json` or a sibling `wrist_rows.json`; the lead and the model owner decide the form):

```
{"proximal_row_coupling": {"fe_per_fe": 0.6, "fe_per_rud": -0.7, "rud_per_fe": 0.0, "rud_per_rud": 0.3,
  "range": {"fe_per_fe": [0.45, 0.84], "fe_per_rud": [-0.71, -0.65], "rud_per_rud": [0.14, 0.40]},
  "sources": ["andreassen2026data (R19a)", "wolfe2000", "rainbow2012", "kaufmann2005"]}}
```

## 5. The atlas carpal bones against the 4-D CT bones

All numbers in this section are computed here (`r19a_atlas_carpus.py`, expected `452 of 452 values match the report`, about 4 minutes; the coupling check is in `r19a_arithmetic.py`).

- **The atlas bones.** The arm volume and `arm.json`'s hand body use the eight BodyParts3D 4.0 right carpal bones: FJ3383 scaphoid, FJ3374 lunate, FJ3390 triquetral, FJ3382 pisiform, FJ3388 trapezium, FJ3389 trapezoid, FJ3361 capitate and FJ3367 hamate. They are coarse surfaces of 110–335 vertices.
- **The dataset bones.** The three participants' smoothed static-CT meshes, 1,000–3,000 vertices per carpal.

### 5.1 Size and shape

| Bone | Atlas volume (cm³) | P1 / P2 / P3 (cm³) | Linear scale atlas / mean | Shape RMS, P1 / P2 / P3 (mm) | 95th percentile (mm) |
|---|---|---|---|---|---|
| Scaphoid | 1.65 | 1.73 / 2.04 / 2.01 | 0.95 | 0.73 / 0.62 / 0.69 | 1.1–1.5 |
| Lunate | 1.24 | 1.10 / 1.33 / 1.46 | 0.99 | 0.82 / 1.14 / 0.64 | 1.2–2.8 |
| Triquetrum | 0.97 | 0.92 / 1.16 / 1.41 | 0.94 | 0.71 / 0.72 / 0.71 | 1.6–1.7 |
| Pisiform | 0.46 | 0.51 / 0.68 / 0.59 | 0.92 | 0.54 / 0.50 / 0.74 | 1.0–1.7 |
| Trapezium | 1.52 | 1.45 / 1.94 / 1.74 | 0.96 | 0.82 / 0.87 / 0.90 | 1.6–1.9 |
| Trapezoid | 0.79 | 0.94 / 1.20 / 1.23 | 0.89 | 0.68 / 0.61 / 0.64 | 1.1–1.4 |
| Capitate | 2.38 | 2.38 / 2.94 / 2.77 | 0.96 | 0.73 / 0.66 / 0.74 | 1.3–1.6 |
| Hamate | 1.86 | 1.86 / 1.89 / 2.46 | 0.97 | 0.99 / 1.30 / 1.02 | 2.1–3.4 |
| Whole carpus | 10.87 | 10.90 / 13.17 / 13.70 | 0.95 | — | — |

- "Linear scale" is the cube root of the volume ratio.
- "Shape RMS" is measured after scaling each dataset bone to the atlas bone's volume and registering it rigidly: the distance from the atlas vertices to the registered surface. The registration is a trimmed iterative-closest-point fit from seven starting rotations, keeping the best.
- **Size.** The atlas carpus is the size of P1, the smallest participant (F, 39 y), and 5 % smaller in length than the mean of the three. Per bone the scale runs from 0.89 (trapezoid, the smallest relative to the dataset) to 0.99 (lunate).
- **Shape.** After scaling, every atlas carpal matches every participant's bone to 0.5–1.3 mm RMS, about one or two atlas triangle edges. The atlas bones are anatomically normal shapes. Their coarseness (110–335 vertices) is the largest shape error **(judgement)**.
- **Consequence for transfer.** Angles transfer unchanged; lengths (axis positions, translations) transfer with a scale of about 0.95. The ligament-attachment detail that the full model needs is finer than the atlas meshes resolve, so the full model should use the CT meshes (CC BY) or remesh the atlas bones **(judgement)**.

### 5.2 Carrying the dataset frame into the atlas

Each participant's distal radius (the distal 30 mm the CT covers) was registered to the atlas radius by a similarity fit (rotation, translation, uniform scale): scale 1.04, 0.96 and 0.97 (atlas / participant), with residuals of 0.97, 0.88 and 0.91 mm RMS. This carries each participant's radius coordinate system into the atlas. The registration rotated 20–21° from the initial guess of anatomical axes; the atlas forearm is not aligned with the atlas z axis.

### 5.3 The atlas carpus' posture and position, in the participants' frames

The attitude of each atlas bone relative to the participant's static bone is given as FE, RUD and twist in degrees, for P1 / P2 / P3. The centroid offset is given in mm, scaled to the participant.

| Bone | Attitude FE | Attitude RUD | Offset x (ulnar) | Offset y (volar) | Offset z (distal) |
|---|---|---|---|---|---|
| Capitate | −4 / −5 / 5 | 13 / 7 / −10 | 4.4 / 5.2 / 2.9 | −4.2 / −2.1 / −1.9 | −1.9 / −0.7 / −0.3 |
| Lunate | −19 / −10 / −5 | 4 / 5 / −1 | 8.4 / 9.8 / 8.9 | −3.3 / −0.9 / −3.1 | 1.3 / 1.5 / 1.8 |
| Scaphoid | −31 / −32 / −21 | −25 / −12 / −32 | 6.1 / 6.5 / 6.6 | −5.4 / −3.7 / −4.8 | −3.3 / −1.8 / −3.8 |
| Triquetrum | 6 / 1 / 10 | −3 / −8 / −13 | 7.8 / 9.0 / 5.9 | −2.5 / 2.2 / −0.6 | 0.7 / 2.6 / 5.2 |
| Hamate | 8 / 3 / 23 | 14 / 8 / 2 | 6.0 / 6.9 / 3.6 | −7.6 / −2.5 / −3.6 | −5.1 / −1.8 / 1.2 |

- **The atlas wrist is near the participants' static poses.** The atlas capitate is within 5° in FE and 7–13° in RUD of each participant's static capitate. The three static poses themselves differ by about that much.
- **The atlas carpus sits ulnar and dorsal on its radius.** Every atlas carpal lies 2–10 mm ulnar of where the participants' bones sit relative to their radii, and most lie dorsal by up to 7.6 mm. The lunate is shifted 8.4–9.8 mm ulnarly. The joint gaps (5.4) show the same thing: the atlas lunate sits off the radius and close to the ulna.
- **The atlas scaphoid is out of the measured relationship.** Predicted from the atlas capitate's attitude by the pooled coupling of section 3.1 (zero offset), the atlas lunate is within −3 to −14° of the prediction. The atlas scaphoid is 19–32° more extended than predicted, and radially deviated by 12–32°. Either the atlas scaphoid is posed unlike these three wrists, or the atlas carpus as a whole was assembled in a posture no living wrist takes. The data cannot tell which **(judgement)**.

### 5.4 Joint gaps (closest surface distance, mm)

| Joint | Atlas | P1 / P2 / P3 static CT |
|---|---|---|
| Radius–scaphoid | 0.52 | 0.91 / 0.84 / 0.62 |
| Radius–lunate | **4.81** | 1.55 / 0.78 / 1.12 |
| Ulna–lunate | **1.47** | 4.71 / 2.04 / 3.76 |
| Scaphoid–lunate | 0.01 | 1.13 / 0.61 / 2.11 |
| Lunate–triquetrum | 0.01 | 0.78 / 0.60 / 0.52 |
| Scaphoid–capitate | 0.01 | 0.55 / 0.46 / 0.36 |
| Lunate–capitate | 0.16 | 0.77 / 0.55 / 0.62 |
| Capitate–hamate | 0.16 | 0.29 / 0.08 / 0.18 |
| Capitate–trapezoid | 0.02 | 0.25 / 0.45 / 0.07 |
| Trapezoid–trapezium | 0.04 | 0.20 / 0.21 / 0.17 |
| Scaphoid–trapezium | 0.12 | 0.75 / 0.41 / 0.63 |
| Scaphoid–trapezoid | 1.68 | 0.47 / 0.22 / 0.53 |
| Triquetrum–hamate | 0.02 | 0.47 / 0.41 / 0.40 |
| Triquetrum–pisiform | 0.02 | 0.81 / 0.61 / 0.86 |
| Lunate–hamate | 0.67 | 3.86 / 2.42 / 0.70 |

The atlas gaps are closest distances from vertices to triangles. The dataset gaps are vertex to vertex on dense meshes, an overestimate of under about 0.2 mm.

- **No cartilage space.** The atlas intercarpal joints have essentially no room for cartilage (0.01–0.16 mm at nine joints). The CT joints have 0.2–2.1 mm.
- **The radiolunate joint is open by 4.8 mm, against 0.8–1.6 mm in vivo**, while the ulnolunate gap is closed to 1.5 mm. This is the ulnar shift of 5.3 seen from the other side.
- `models/atlas/bodyparts3d/joint_gaps.json` already records the 4.8 mm and 0.5 mm radiocarpal values, so these agree with the builder.

### 5.5 How to transfer the measured kinematics to the atlas bones

1. **Angles transfer directly**, expressed in a radius frame built on the atlas radius by the registration of 5.2. The coupling coefficients are dimensionless.
2. **Re-seat the atlas carpus before using it as the neutral pose.**
   - Move the carpus 6–9 mm radially and about 3 mm volarly as one body (5.3), so that the radiolunate gap falls to the measured 0.8–1.6 mm.
   - Open the intercarpal joints to the measured 0.2–1 mm.
   - Re-pose the atlas scaphoid by about 20° of flexion toward the coupling's prediction, a **Derived** neutral built from the CT relationship. Check the result against the gap table: no interpenetration, and gaps within the CT range.
   - This is the step that most needs the Brown database, whose 120 neutral poses give the population range of each bone's position.
3. **Lengths scale by 0.95.** The joint centres of 4.1 (2 mm and 4–5 mm distal to the capitate's proximal pole) become about 1.9 mm and 3.8–4.8 mm on the atlas capitate. The capitate's proximal pole is a well-defined landmark on the atlas mesh.
4. **Bones without measured motion** (triquetrum, hamate, pisiform): until the Brown data are available, ride the hamate with the capitate (distal row, rigid). Ride the triquetrum with the proximal row, and the pisiform with the triquetrum. This is a **(judgement)** the full model must test.

## 6. Proposed build steps

1. **Commit the open data subset** (owner's decision): the 41 transform CSVs (about 75 KB) and the 8 carpal plus radius and ulna smoothed meshes per participant (about 6 MB). Both are CC BY 4.0 and need an attribution file. Labs and tests could then run without a download.
2. **Two-row wrist in the line model**: add the proximal-row body with the coupling of section 4.1 and the two joint centres. Check that every wrist moment arm is unchanged where the rows are coaxial, and report the change where they are not (expected small; R18d section 8.2).
3. **Map the coupling to the atlas** with the transfer of section 5. Check that in the neutral pose the atlas row sits within the measured scatter, and that no carpal mesh interpenetrates its neighbours over the range (gaps of section 5 against the 0.55–1.05 mm measured).
4. **Full carpus**, after Brown access and the `marques2021` meshes: eight bodies, cartilage contact, ligaments as tension-only lines from R18d section 6. Validate T-C1 to T-C11, first driven by the measured hand pose and only later by muscles.

## 7. Proposed book sections, labs and Lean statements

**Book sections**

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| Bones moved by their neighbours | An intercalated segment such as the proximal carpal row has no tendon; its motion is set by joint surfaces and ligaments, and can be written as a coupling to the hand's angles. Two joints in series share one motion | joint axes, rigid bodies; R18d's "Two joints that look like one" |
| Finding the axis of a motion | Chasles' theorem: any rigid displacement is a rotation about an axis plus a slide along it (a helical axis). It is computed from two poses, and its location becomes uncertain when the angle is small | rotations, rigid transforms |
| When is a group of bones one body? | Rigidity is judged against measurement error: the distal row moves as one within 4-D CT's repeatability; the proximal row does not | measurement error |

**Labs**

| Lab | What the reader does | What it shows | Compute size (WASM) |
|---|---|---|---|
| L1 Helical axes from 4-D CT | Picks two frames of the CC BY transforms; the lab draws the capitate's, scaphoid's and lunate's helical axes on the bone meshes | axes pass near the capitate head; small steps give noisy axes | 15 frames × 5 bones of 4×4 matrices; 8 meshes of about 4,000 triangles |
| L2 Two-row coupling | Slides α and β; watches the proximal row and the midcarpal angle against the measured bones | which coefficients fit; the cost of one row body for two bones | 3 rigid bodies plus measured overlays |
| L3 Where is the wrist centre? | R18d's L4, now with numbers: the incremental-axis scatter | fixed-centre error of about 2 mm | as L1 |

**Lean statements**

- **Provable.** The helical-axis formula used here is correct. For a rotation R by θ ∈ (0, π) about the unit vector n, and a translation d, the point p = ½(d⊥ + cot(θ/2)·n × d⊥) satisfies (I − R)p = d⊥, where d⊥ = d − (d·n)n. Checked by hand for this report: with p ⊥ n, (I − R)p = (1 − cos θ)p − sin θ·(n × p). The n × d⊥ terms cancel by (1 − cos θ)·cot(θ/2) = sin θ, and the d⊥ terms sum to d⊥ by (1 − cos θ) + sin θ·cot(θ/2) = 2. The proof needs only Rodrigues' formula and these two half-angle identities. `r19a_lib.helical` implements it.
- **Provable.** With linear coupling φ = Aθ for the row and θ − φ for the midcarpal joint about the same axes, the composed rotation equals the hand rotation exactly when the two joints are coaxial and the rotations commute (one axis). For non-coaxial axes it does not, and the residual has to be measured; that part is a test, not a proof.
- **Must be tested.** Every coupling coefficient, the joint-centre placement and the transfer to the atlas.

## Sources

Proposed new registry ids, plus registered ids whose read depth or licence this round changed. Registered sources used unchanged (`wolfe2000`, `rainbow2012`, `kaufmann2005`, `stoesser2016`, `crisco2005`, `crisco2011`, `moore2007`, `marques2021`, `miyamura2020`, `gonzalez1997`) are cited by id.

| Proposed id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| `andreassen2026data` (registered; update) | Andreassen TE, Trentadue TP, Thoreson AR, An KN, Kakar S, Zhao KD (2026). Rapid Personalized Computational Modeling of the Wrist – Data. Zenodo | 10.5281/zenodo.18166548 (record 18353473) | **CC BY 4.0** (README "Licensing" and metadata); registry's "non-commercial" class should be "open" | full (README, data analysed) |
| `andreassen2026` (registered) | Andreassen TE et al. (2026). Rapid personalized computational modeling of the wrist. Med Eng Phys 147 | 10.1088/1873-4030/ae8542; PMC13465003 | CC BY 4.0 | full (Table 1, section 2.1, Table 2 re-read for participant metadata) |
| `akhbari2019` (registered) | Akhbari B et al. (2019). J Orthop Res 37:2661–2670; data: Brown carpal database, SimTK, DOI 10.18735/50S1-5A30 | 10.1002/jor.24435 | data: MIT (text read on simtk.org/frs/?group_id=1665) | full (paper; data not obtained: login) |
| `brinkhorst2020` | Brinkhorst M, Foumani M, van Rosmalen J, Selles R, Hovius S, Strackee S, Streekstra G (2021). Quantifying in vivo scaphoid, lunate, and capitate kinematics using four-dimensional computed tomography. Skeletal Radiol 50(2):351–359 | 10.1007/s00256-020-03543-4; PMC7736028 | CC BY 4.0 | full (Tables 1–2; curves only in figures) |
| `marques2021data` | Marqués R, Melchor J, Sánchez-Montesinos I, Roda O, Rus G, Hernández-Cortés P (2021). Proximal carpal row FEM model in FEBio. Zenodo | record 5607291 | CC BY 4.0 | record read (not downloaded) |
| `coburn2007` | Coburn JC, Upal MA, Crisco JJ (2007). Coordinate systems for the carpal bones of the wrist. J Biomech 40(1):203–209 | 10.1016/j.jbiomech.2005.11.015 | closed | as quoted (by `andreassen2026` for the RCS) |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Brown carpal database (`akhbari2019`), "Carpal Database Manuscript Version.zip", 606 MB, MIT licence | simtk.org/projects/carpal-database (DOI 10.18735/50S1-5A30) | 120 wrists, all eight carpal bones (including triquetrum, hamate, pisiform), 1,215 positions, with sex and age per subject: the population spread and the three bones the open 4-D CT set lacks | the owner: a free SimTK account; then download into `local/research-data/brown-carpal/` |
| Carpal cartilage thickness (no measurement found) | — | cartilage layers for scaphoid, lunate, capitate surfaces | library search (R18d) |
| Berger RA (2001) review; Berger & Landsmeer (1990) | — | carpal ligament footprints | library (R18d) |
