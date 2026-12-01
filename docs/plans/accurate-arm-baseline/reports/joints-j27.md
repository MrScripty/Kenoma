# Joint round J27: the humerus's axis as Bottlang read it, the carrying angle's source, and the membrane's toe

Written on 2026-12-01 by joint round J27, on branch `worktree-agent-abda9ac0260abb7cd`. The branch was fast-forwarded to `feature/accurate-arm-baseline` at `05e4fc99` (J26 and H2u merged). `cabcaa39` (ST6, soft tissue only) was merged after the workspace run; the ledger and book-pass conflicts were append-only and both sides were kept, and clippy (`biomech_arm`, `arm_builder`, all targets) is clean on the merge. ST6 touches no file this round changed, so no shared quote was re-measured.

**Build and timing.** Own `target/`, `measure` profile only; `nice -n 10`, `-j 2`, `CARGO_INCREMENTAL=0`; one build, test or run at a time (the shared-machine rules of 2026-12-01). Power was 45 W, under contention, so no wall times are compared. No helper was used.

**Labels.**
- **Measured**: a published measurement, or a reading made here on the MULTIS CT bones (`tools/research/j27/`), with its registry id.
- **Derived**: arithmetic here.
- **Judged**: a reading that no number states.
- Unlabelled numbers are the model's own output, from the tests named. **"J26"** is the model before this round (J25's seat, the membrane's 1 mm toe); **"J27"** is this round's default.

**Words.**
- **Diaphysis**: the shaft of a long bone. **Its line**: a line through the centres of the shaft's cross-sections.
- **b1**: the angle between the flexion axis's medial end and the humerus's distal direction, in the plane the two lines span (`real_elbow_seating.rs` `axis_to_humerus`; `bottlang2000`'s 86.1°).
- **b2'**: the same for the ulna's diaphysis. `bottlang2000` drew its ulnar angle on the other side of the axis (Fig. 4), so its 85.4° is b2' = 180 − 85.4 = 94.6° (derived).
- **Carrying angle between the diaphyses**: b2' − b1, positive valgus. Bottlang's Fig. 4 states "The carrying angle is β1 + β2", the included angle, so his mean is 180 − 86.1 − 85.4 = 8.5° (derived).
- **Toe**: the soft start of a ligament's force–stretch curve before it turns linear.
- **Fault pass**: a measured check that passes only because of a modelling fault (owner, 2026-11-29). It does not count.

## Summary

1. **Why the atlas axis read 90.4° (task 1): the shaft's line, not the elbow's end.**
   - **How Bottlang measured it** (`bottlang2000`, read in full again, p. 197–199): seven arms "amputated at the mid-humeral shaft"; "the longitudinal axis of the humerus and ulna" by "fitting a line to the geometric center of the diaphyseal shaft" on AP radiographs. Sex and age are not reported. J26's rule (the head's centre to the epicondyles' midpoint) and the test's (the shoulder centre to the elbow centre) both run through the shoulder, which Bottlang's specimens did not have.
   - **Read as Bottlang read it** (the shaft's sections 30–50 % of its length above its distal end; `tools/research/j27/axis_shaft.py`), the nine MULTIS donors (4 F / 5 M, 39–65 y; `multis-simtk`; sexes equal) read **85.19 ± 2.94°** (F 85.87, M 84.51), beside Bottlang's 86.1 ± 2.5°. The atlas reads **87.05°** (+0.6 SD; the builder's own construction 86.72°). That is inside Bottlang's band.
   - **The 90.4° and 92.0° come from the atlas humerus's proximal end.** Its head lies **16.1 mm medial** of its diaphysis's line (donors −3.4 ± 5.8 mm; −2.2 SD), so a line from the head runs 8.2° off the diaphysis (donors 6.1 ± 1.5°). The test's construction reads 87.85 ± 3.09° on the donors themselves, so it is not Bottlang's measurement even on real bones.
   - **The axis fit is not the cause.** The trochlea's own axis and the model's construction differ by 4.3° on the atlas and 4.4° on the donors (J26). The flexion axis against the epicondylar line is −2.46° on the atlas and −1.06 ± 3.40° on the donors.
   - **Correction, by measurement: the reading, not the bone.** No bone was re-oriented. The builder writes both diaphyses into `elbow-seated.json` (`seating.humeral_diaphysis`, `ulnar_diaphysis`; for tests and the report, not used by the model). A new like-for-like test, `flexion_axis_against_the_humeral_diaphysis_bottlang_j27`, **passes at 86.72°** (band 81.1–91.1). It is not a fault pass: the donors validate the rule against Bottlang. The old `flexion_axis_against_the_humeral_shaft_bottlang` is unchanged and still fails (92.0° seated, 91.5° atlas), as the lead asked; its comment now says why.
2. **The carrying angle is mostly the atlas ulna's shape (task 1).**
   - **Between the diaphyses** the donors read **10.28 ± 5.42°** (F 12.15, M 8.40), and Bottlang 8.5°. The seated atlas reads **−2.72°** (builder; −3.96° by the script).
   - **The humerus gives about 2° of that shortfall; the ulna about 12°.** The ulna's diaphysis lies **b2' = 84.0°** from the flexion axis (the script: 83.09°), against **95.47 ± 4.39°** on the donors (F 98.02, M 92.91) and 94.6 ± 3.8° from Bottlang. Against the trochlea's own axis it is 79.6° against 91.8 ± 4.3°, so the axis fit is not the cause.
   - **Not the seat (judged, from a rough sensitivity).** Turning the seated ulna into valgus raises its notch's scatter about the trochlea from 0.64 mm to 0.80 mm at +8° and 1.13 mm at +12°, where b2' would reach the donors' mean (`ulna_valgus_seat.py`). The atlas notch's own noise is about 0.5 mm (R14m). Some 4° of valgus costs nothing (0.59 mm); the rest would need a different bone.
   - **The mean-bones variant**, built from the donors' bones, reads b1 84.8°, b2' 95.5° and a carrying angle of +10.7° (its build report).
   - **New test**, `ulnar_diaphysis_against_the_flexion_axis_bottlang_j27`: 84.0° against 94.6 ± 3.8° (band 87.0–102.2): **FAIL**, counted, not ignored (the lead's rule for Bottlang's humeral test).
   - **The carrying angle test** (`carrying_angle_against_van_roy`, ignored, failing): its band now weights the sexes equally, **14.15 ± 3.87° (6.4–21.9°)** from `vanroy2005`'s 11.6 ± 3.2° (10 men) and 16.7 ± 2.6° (10 women). The lower edge, where the model fails, rises from 5.2°. It reads −1.9° seated and −2.6° atlas, as J26.
   - **Owner question** (section 6): a measured ulna.
3. **The membrane's 6.9 % was the straight elbow's, not Pfaeffle's posture (task 2).**
   - **`pfaeffle2005`'s protocol** (abstract, read again): 12 cadaver forearms, the central third dissected to bone, membrane and bone; 136 N to the hand; "neutral forearm rotation and neutral elbow varus-valgus". The elbow's flexion is not given. The distal radius carried 94 ± 3 % and the proximal radius 75 ± 2 %, so 19 % crossed between them (derived). `markolf2000` (abstract): the shares were "unaffected by elbow flexion angle". The load-cell rigs of `markolf1998` and `shepard2001` ran at 90°.
   - **In that rig across flexion** (new ignored diagnostic `real_elbow_round9::membrane_transfer_against_pfaeffle_traced_j27`), the J26 model's membrane carried **6.7 % straight, 11.8 % at 30°, 13.6 % at 60° and 15.7 % at 90°**. The distal radius carried 92.4–96.3 % (94 ± 3, all in band).
   - **It depends on flexion because the radial head's rest gap does.** Unloaded, the head stands 0.09 mm off the capitellum straight, 0.51 mm at 30°, 0.68 mm at 60° and 0.74 mm at 90°: the ulna settles on its ligaments (its proximal slide grows from 0.09 to 0.78 mm). Under load the radius rides up 0.48 mm straight and 0.93 mm at 90° before its head bears, and the membrane stretches with it. Markolf found no flexion effect, so this dependence is a disagreement, recorded, not fixed (no measurement of the rest gap across flexion was found; data request).
   - **The membrane's toe, corrected by measurement.** `carrillo2020` (full, read again) found the central band's curve linear "between 1% and 3% of the strain", and J11 already gave the oblique cords their toe to 1 % from the same paper. The central band's toe ran to 1 mm (R18d's conversion, "about 1.5–2 % of a 60 mm fibre"), which on the model's rods (36.9 and 50.5 mm) is 2.7 % and 2.0 %. **It now runs to 1 % strain of each rod** (`MEMBRANE_TOE_STRAIN`, 0.37 and 0.50 mm).
   - **Its effect, J26 → J27** (default forearm; full table in section 2):
     - `pfaeffle2005`'s rig at 90°: membrane 15.7 → **20.5 %** (19), distal radius 92.4 → 93.3 % (94 ± 3), proximal radius (the distal radius less the membrane) 76.7 → 72.8 % (75 ± 2);
     - straight: 6.7 → 10.8 %;
     - `shepard2001jor`'s gap test: closes at 84 → **92 N** (89 measured);
     - Markolf's varus rig: membrane 47.4 → **51.9 %** (51–54 measured); valgus (free): 7.8 → 10.5 % (4.0–4.4 % `shepard2001`, 9 % `markolf1998`), worse;
     - Smithson 78.8 → **76.6 %** (44.8–70.8, still FAIL); ulnar areas 7 → **8 of 12**; T2h fails at 0° only (was 0° and 30°);
     - Markolf's axial shares: held 71.4 → 67.7 %, free 82.0 → 80.6 %, both still FAIL; Kahmann 66.9 → 65.3 %, still invalid;
     - Roth, Solitro, `eckstein1993`, `kim2011`, `baeyens2006`, the olecranon's stop: unchanged or within 0.1; Geyer's change 4.78 → 4.68 mm, FAIL.
   - **No asserted verdict changes** (the suites' verdict lists are identical). The membrane's own measured shares move nearer in three of four rigs and further in valgus. It is a pure measured correction of the seated elbow's forearm; it does not reach the atlas elbow, the curl or the tissue model. **Adopted as the default** after this confirming run.
   - **Not supported by measurement, so not changed**: the band's stiffness (`carrillo2020`'s mean, 43.53 N/mm, and Shepard's test now reads 92 against 89 N), its line (`skahen1997`'s 21°), the DRUJ, and the radial head's seat.
4. **The stiffening law on J27's default** (`ELBOW_VARIANT=stiffening:9`): T4h 77.5 %, T6h **6 of 12** (8 on the default law), `eckstein1993`'s 1,280 N fraction **42.0–47.3 %** (FAIL; 56.1–61.3 % on the default law). It stays off.
5. **The variant (task 3).** `KENOMA_VARIANTS=mean-bones arm_builder --variants` builds and `collect_fits.py --check` passes. Its seat and fits do not change; its build report gains the diaphyses (84.8°, 95.5°, +10.7°).
6. **The tissue model (task 4).** `arm.json`, `elbow.json` and `tissue.json` are **unchanged** (byte for byte). `elbow-seated.json` gains two fields that the model does not read. The membrane's toe acts only in the seated elbow's forearm (`ElbowOptions::default_forearm` gives the atlas elbow no forearm paths), which no tissue code uses. Tissue round 22 is not affected.
7. **The curl (task 5).** See section 4: the 2 kg real-elbow curl (the atlas elbow) reads **26.0 %** against the 25 % limit, FAIL, as J26; neither change reaches it. CPU, in the workspace run; the GPU back end was not needed.
8. **A correction to J26's quote.** J26 printed the like-for-like axes check's signed distance as +0.33 mm; the test prints **−0.33 mm (−0.2 SD)**, on J26's model and on J27's. The verdict (pass) stands.

## 1. The humerus's axis and the carrying angle (task 1)

### 1.1 Method

Script: `tools/research/j27/axis_shaft.py` (about a minute):

```
.tools/seg-env/bin/python -I tools/research/j27/axis_shaft.py <root> [--write]
```

Inputs: J26's per-donor flexion axes (`out_capitellum_flexion.json`, the model's construction), the own-mesh stage 1 bone surfaces and landmarks, and for the atlas BodyParts3D's humerus with `elbow-seated.json` and `arm.json`. No scan is read. Outputs: `out_axis_shaft.txt`, `out_axis_shaft.json`.

| Line | Rule |
|---|---|
| **diaphysis** (Bottlang's) | 2 mm sections square to the bone's principal axis, 30–50 % of its length above its distal end; the centroid of the surface in each; their principal line, fitted twice (judged window: in every bone the sections' side-to-side width comes within about 10 % of the mid-shaft's by 28–32 % of the length, so 30 % lies above the supracondylar flare; 50 % is Bottlang's cut). Sensitivity 25–50 % and 20–45 %. |
| isb (J26's) | the head's centre (GH) to the epicondyles' midpoint (`wu-isb-upper-limb-2005`) |
| centres (the test's) | GH to the midpoint of the capitellum's ball centre and the trochlear groove's centre |
| tew | R22a's distal shaft (50–110 mm above the distal end) |
| ulna | 25–75 % of its length (judged: between the coronoid's flare and the head's) |

The builder (`arm_builder` `elbow/diaphysis.rs`) uses the same windows. Its section centre is the centre of the outline where the section's middle plane cuts the surface, because the atlas's long shaft triangles leave too few in a 2 mm slab. On the atlas it reads 86.72° for the humerus (script 87.05°) and 84.00° for the ulna (script 83.09°).

### 1.2 Per donor and the atlas

| Donor | Sex | Age | isb | centres | **diaphysis** | 25–50 % | 20–45 % | tew | b2' (ulna) | b2' on troch | **carrying b2' − b1** | GH lateral of the diaphysis (mm) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 004 | F | 56 | 87.13 | 89.00 | 84.47 | 85.31 | 87.02 | 88.04 | 98.88 | 97.17 | +14.41 | −10.12 |
| 005 | M | 65 | 89.43 | 91.43 | 87.53 | 87.84 | 88.73 | 89.39 | 93.61 | 89.07 | +6.08 | −7.55 |
| 006 | M | 55 | 83.67 | 85.68 | 81.89 | 82.60 | 83.78 | 85.16 | 94.58 | 89.87 | +12.69 | −7.16 |
| 007 | F | 55 | 88.28 | 89.89 | 88.10 | 88.40 | 89.00 | 89.52 | 97.32 | 94.61 | +9.22 | −3.04 |
| 008 | F | 62 | 89.23 | 90.60 | 89.16 | 89.55 | 90.25 | 90.72 | 97.55 | 92.33 | +8.40 | −1.92 |
| 009 | M | 44 | 83.78 | 85.84 | 84.26 | 85.30 | 87.00 | 88.96 | 86.58 | 84.21 | +2.31 | +3.46 |
| 010 | F | 44 | 80.92 | 82.98 | 81.74 | 82.20 | 83.22 | 84.86 | 98.32 | 92.44 | +16.58 | +6.13 |
| 011 | M | 46 | 83.86 | 85.82 | 83.24 | 83.64 | 84.57 | 85.42 | 99.82 | 96.65 | +16.57 | −4.63 |
| 012 | M | 39 | 86.96 | 89.18 | 85.61 | 86.26 | 87.78 | 90.09 | 89.96 | 87.18 | +4.35 | −6.54 |
| **Atlas** | – | – | **90.44** | **92.42** | **87.05** | 88.28 | 91.21 | 95.02 | **83.09** | **79.64** | **−3.96** | **−16.09** |

### 1.3 Pooled (sexes equal) against the atlas

| Reading | Donors: mean ± SD [F; M] | Atlas | In donor SD |
|---|---|---|---|
| b1 against the diaphysis (`bottlang2000` 86.1 ± 2.5) | **85.19 ± 2.94** [85.87; 84.51] | 87.05 (builder 86.72) | +0.6 |
| b1 against the isb line (J26) | 85.97 ± 3.24 | 90.44 | +1.4 |
| b1 against the centres line (the test's) | 87.85 ± 3.09 | 92.42 (the test: 92.0) | +1.5 |
| b1, 25–50 % / 20–45 % windows | 85.75 ± 2.83 / 86.87 ± 2.68 | 88.28 / 91.21 | +0.9 / +1.6 |
| b1 against R22a's distal shaft | 88.04 ± 2.45 | 95.02 | +2.9 |
| The axis against the epicondylar line (+ varus) | −1.06 ± 3.40 | −2.46 | −0.4 |
| The epicondylar line against the diaphysis (medial) | 86.26 ± 2.13 | 89.51 | +1.5 |
| GH lateral of the diaphysis's line (mm) | −3.36 ± 5.83 | −16.09 | −2.2 |
| The diaphysis against the centres line (°) | 6.08 ± 1.53 | 8.22 | +1.4 |
| **b2' (`bottlang2000` 94.6 ± 3.8)** | **95.47 ± 4.39** [98.02; 92.91] | **83.09** (builder 84.00) | **−2.8** |
| b2' against the trochlea's own axis | 91.77 ± 4.34 | 79.64 | −2.8 |
| **Carrying angle b2' − b1 (`bottlang2000` 8.5)** | **10.28 ± 5.42** [12.15; 8.40] | **−3.96** (builder −2.72) | **−2.6** |

**Reading (judged).**
- **The humerus's distal end is within the donors' spread by Bottlang's own reading.** Its 0.6 SD excess (1.9°) is the humerus's share of the carrying angle's shortfall.
- **The atlas's shaft is the outlier.** Its head sits far medial of its diaphysis, and its shaft's centres step about 3 mm between 24 and 28 % of its length (the profile in `axis_shaft.py`'s sections), so windows reaching into the flare read it 1–4° higher. The 30–50 % window lies above that step in every bone.
- **The ulna's shaft is the large term.** About 12° of the 14° shortfall.

### 1.4 The seat or the bone? (`ulna_valgus_seat.py`, rough)

| Turn into valgus | b2' | Notch's scatter about its mean distance from the humerus |
|---|---|---|
| −4° | 79.1° | 0.91 mm |
| **0° (the seat)** | **83.1°** | **0.64 mm** |
| +4° | 87.1° | 0.59 mm |
| +8° | 91.1° | 0.80 mm |
| +12° | 95.1° | 1.13 mm |

The atlas notch's own noise is about 0.5 mm (R14m). A seat turned 4° into valgus fits the notch as well, so up to about 4° could be the seat's; the rest is the atlas ulna's shape (judged). Not built: J25's seat is set by a measured relation (the capitellum against the forearm axis), and a second goal on the ulna's angle would be a new seat for the lead to decide.

### 1.5 The tests

| Test | J26 | J27 |
|---|---|---|
| `flexion_axis_against_the_humeral_diaphysis_bottlang_j27` (**new**, 81.1–91.1°) | – | **86.72°, pass** |
| `ulnar_diaphysis_against_the_flexion_axis_bottlang_j27` (**new**, 87.0–102.2°, counted) | – | **84.00°, FAIL**; carrying angle between the diaphyses −2.72° |
| `flexion_axis_against_the_humeral_shaft_bottlang` (unchanged band, comment added) | 92.0° / 91.5° FAIL | 92.0° / 91.5° FAIL |
| `carrying_angle_against_van_roy` (ignored; band now sexes equal, 6.4–21.9°) | −1.9° FAIL (5.2–18.0) | −1.9° FAIL |
| `forearm_axis_against_the_flexion_axis_multis_j26` | 97.25°, −0.33 mm, pass | the same |
| `capitellum_centre_against_the_forearm_axis_r52a` | +0.33 / +0.68 mm (calibration) | the same |

J26's capitellum-against-axis readings stand: the seat and the axis did not change.

## 2. The membrane's transfer (task 2)

### 2.1 Pfaeffle's rig, like for like

`membrane_transfer_against_pfaeffle_traced_j27`: the default forearm, neutral rotation, 136 N to the hand, varus-valgus held at the unloaded rest (Pfaeffle's "neutral") and, beside it, free.

| Flexion | Rest gap, radiocapitellar | J26 held: membrane / distal radius / proximal radius | J27 held | J27 free (valgus) | Radius's ride, J26 → J27 (held) |
|---|---|---|---|---|---|
| 0° | 0.09 mm | 6.7 / 96.3 / 89.6 % | **10.8** / 96.9 / 86.1 % | 9.3 % | 0.48 → 0.44 mm |
| 30° | 0.51 | 11.8 / 93.9 / 82.1 | **16.0** / 94.9 / 78.9 | 9.7 | 0.75 → 0.66 |
| 60° | 0.68 | 13.6 / 93.2 / 79.6 | **17.9** / 94.2 / 76.3 | 10.2 | 0.84 → 0.74 |
| 90° | 0.74 | 15.7 / 92.4 / 76.7 | **20.5** / 93.3 / 72.8 | 10.5 | 0.93 → 0.86 |
| `pfaeffle2005` | – | 19 / 94 ± 3 / 75 ± 2 | | | |

The proximal radius is the distal radius less the membrane (derived; Pfaeffle's load cells sit on either side of the membrane). The rest pose (unloaded): valgus +0.74°, −0.53°, −0.33°, +0.57°; the ulna's proximal slide +0.09, +0.22, +0.51, +0.78 mm at 0, 30, 60, 90°.

**Reading (judged).**
- **J26's 6.9 % compared Smithson's straight posture with Pfaeffle's 19 %.** At 90°, the posture of the load-cell rigs, the J26 model carried 15.7 %, and its distal and proximal radius were both within or near Pfaeffle's bands.
- **The model's flexion dependence is the disagreement** (`markolf2000`: "unaffected by elbow flexion angle"). It comes from the rest gap, which the ulna's rest on its ligaments sets. No measurement of that gap across flexion was found (data request).
- **The toe correction raises every flexion's membrane share by 4–5 points** and lowers Smithson's share by 2.2 points.

### 2.2 The membrane's law against measurement

| Source (abstract unless stated) | Rig | Measured | J26 | **J27** |
|---|---|---|---|---|
| `shepard2001jor` | 90°, varus 2 mm gap, wrist-loaded | the gap closes at 89 N | 84 N | **92 N** |
| `shepard2001jor` | the same, membrane cut | 25 N | 26 N | 26 N |
| `markolf2000`, `shepard2001jbjs` | varus (gap) | membrane 54 % / 51.2 % | 47.4 % | **51.9 %** |
| `pfaeffle2005` | neutral | 19 % | 15.7 % (90°) | **20.5 %** (90°) |
| `shepard2001jbjs`/`jor`, `markolf1998` | valgus (contact) | 4.0 / 4.4 / 9 % | 7.8 % | 10.5 % |

### 2.3 Re-runs, J26 → J27 (default forearm, −ln law)

The suites `real_elbow_round3`, 4, 5, 8, 9, 14, 17, 18, 19 and `atlas_forearm` with `--include-ignored`, `FOREARM_VARIANT=9` (the default forearm only), before and after the toe (logs not committed). **The lists of passing and failing tests are identical.**

| Reading (band) | J26 | **J27** |
|---|---|---|
| T4h `smithson2021`, mean share by film (44.8–70.8 %) | 78.8 % FAIL | **76.6 % FAIL** |
| T6h, ulnar areas in 44–110 mm² | 7 of 12 | **8 of 12** |
| T2h (pronated area > supinated) | FAIL at 0°, 30° | FAIL at 0° |
| T4k `kahmann2023`, 60°, 1,000 N (39.0–75.4) | 66.9 %, invalid | 65.3 %, invalid |
| Markolf varus / held / free (axial) | 23.2 (invalid) / 71.4 / 82.0 | 21.3 (invalid) / 67.7 / 80.6 |
| Roth slides free, intact / released secant | 1.34 / 0.72, invalid | 1.34 / 0.72, invalid |
| Solitro (capsule and LCL on), intact / AOL-cut slope | 1.53 / 0.79, invalid | 1.53 / 0.79, invalid |
| T5m `kim2011`, 0 / 10 N (0.61–1.73) | 0.42 / 0.61 FAIL | 0.41 / 0.60 FAIL |
| T5 `baeyens2006` head travel (1.5–2.5) | 0.42 FAIL | 0.41 FAIL |
| T5 `geyer2025`, supination / pronation; change | +2.77 / −2.01; 4.78 FAIL | +2.77 / −1.91; 4.68 FAIL |
| T3o `eckstein1993`, 1,280 N over the outline (55–80 %) | 56.1–61.3 % pass | 56.1–61.3 % pass |
| Radial head under 40 N (`biewener2019` 1.5 / 0.7 mm) | 1.49 / 0.69 pass | 1.47 / 0.68 pass |
| The olecranon's stop first carries (beyond −0.8°) | −1.4° pass | −1.4° pass |

### 2.4 The stiffening law

`ELBOW_VARIANT=stiffening:9` on J27's default: T4h 77.5 %, T6h 6 of 12, T2h FAIL; T3o 1,280 N 42.0–47.3 % (FAIL). As in J25 and J26, it regresses `eckstein1993` and the ulnar areas, and stays off.

## 3. The variant (task 3)

`KENOMA_VARIANTS=mean-bones arm_builder --variants`: builds. `collect_fits.py --check`: passes (exit 0); its seat is unchanged, so its DRUJ, olecranon and membrane fits stand and nothing was re-run. Its build report's new line reads b1 84.8°, b2' 95.5°, carrying angle +10.7°: inside every band of section 1. The membrane's toe is not in the fitted files (it is a law constant), so the variant takes it as the default does.

## 4. The curl (task 5)

`real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` (2 kg, the atlas elbow) in the workspace run: deepest overlap **26.0 %** of the cartilage against the law's 25 % bound (peak pressure 3.86 MPa), **FAIL**, as J26. Neither change reaches the atlas elbow. CPU, under contention; the GPU back end was not needed.

## 5. Checks

- **Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, `-j 2`, 4 test threads, 45 W, under contention): **1,560 passed, 54 failed, 149 ignored**, against J26's 1,557 / 51 / 146.
  - **By addition**: H2u (merged with J26) added 2 failures and 2 ignored tests (its report), so the base is 1,557 / 53 / 148. J27 adds 2 passes (the humeral diaphysis test; the builder's `diaphysis` unit test), 1 failure (the ulnar diaphysis test, intended) and 1 ignored test (the Pfaeffle trace): 1,559 / 54 / 149. **One pass more than the addition predicts** is not traced by name: J26 gave no list of names to compare against.
  - **The 54 failures**: the new `ulnar_diaphysis_against_the_flexion_axis_bottlang_j27`; and the kinds J26 listed, failing for the same reasons: T4k (validity), the curl (26.0 %), LG1's `ligament_strains_…`, `valgus_stiffness_…` and `the_real_elbow_agrees_…`, `the_relaxed_elbow_rests_…`, `flexion_axis_against_the_humeral_shaft_bottlang` (92.0°), and the strength, wrist, hand (H2u's included), tissue and GUI tests of other lanes.
- **clippy** (`biomech_arm`, `biomech_labs`, `arm_builder`, all targets, `-D warnings`): clean. rustfmt: the new file and the touched files' new code are formatted; older diffs in `seating.rs` and `real_elbow_round9.rs` are the base's.
- **The builder.** `arm_builder --check` and `arm_builder --volume --check`: both pass. `arm.json`, `elbow.json`, `tissue.json` and every other output are unchanged; `elbow-seated.json` gains the two diaphyses and `elbow-seated-report.md` one line.
- **The variant.** `KENOMA_VARIANTS=mean-bones arm_builder --variants` builds; `collect_fits.py --check` passes.
- `python3 tools/book/sources.py check`: 2,642 sources ok (no new sources; `bottlang2000`'s note extended).
- `./book/build.sh`: built, with its usual warnings (the `<run>` tag in the sources page, the search index's size). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs were not touched. `proved_properties::the_forearms_rods_pull_never_push_at_their_measured_stiffness` (the rod law `Kenoma.Ligament.linear_stiffness_rod` proves) now builds the band's rod with the strain toe, and passes.

## 6. Questions

- **For the owner (a genuine trade-off).** The carrying angle fails mostly because the atlas ulna's shaft lies about 12° into varus of nine donors' against the elbow's axis (−2.8 SD); the seat can account for about 4° of it. The mean-bones variant's ulna reads the donors' angle and a 10.7° carrying angle. Should the default arm take a measured ulna now (the variant's, or the atlas ulna's shaft re-shaped to the donors' mean angle, staged behind a toggle), or keep the atlas ulna, with the new test failing, until the atlas bones are replaced as a set?
- **For the lead.** The model's hand-loaded shares depend on flexion through the radial head's rest gap (0.09 mm straight, 0.74 mm at 90°), where `markolf2000` found none. Should a later round trace the ulna's rest on its ligaments across flexion?

## 7. Data requests (`data-requests.md` 1.J27, listed, never sent)

- `pfaeffle2005` full text: the elbow's flexion, the load cells' places, how much of the membrane was kept, and the specimens' sex and age.
- `markolf2000` full text: the shares at each flexion angle, by specimen and sex.
- A cadaver or living measurement of the unloaded radiocapitellar gap across flexion, ligaments intact, by sex.
- `bottlang2000`'s per-specimen angles (β1, β2) with each specimen's sex and age (authors).
- A CT study of the ulna's shaft against its trochlear notch (its proximal varus angle) in both sexes, larger than nine donors, to set a measured ulna (search, then read).
- `carrillo2020`'s specimens' gauge lengths (not reported), to state the toe in millimetres (authors).

## Sources

No new registry entries. `bottlang2000`'s registry note gains the axes' definition read this round.

| Id | Read | Used for |
|---|---|---|
| `bottlang2000` | full (re-read: the methods, p. 197; results, p. 199; Fig. 4) | the diaphyses' construction, b1 and b2, the carrying angle (derived) |
| `vanroy2005` | abstract (re-read: 10 men, 10 women, 25 y; goniometer and electromagnetic tracking) | the carrying angle, sexes equal |
| `pfaeffle2005` | abstract (re-read) | the membrane's 19 % and its protocol |
| `carrillo2020` | full (re-read: the linear region, Table 4) | the membrane's toe |
| `multis-simtk`, `schimmoeller2020` | data, via own-mesh stage 1 | the donors' readings |
| `markolf1998`, `markolf2000`, `shepard2001jbjs`, `shepard2001jor`, `skahen1997`, `smithson2021`, `kahmann2023`, `roth2021`, `solitro2021`, `eckstein1993`, `geyer2025`, `baeyens2006`, `kim2011`, `biewener2019`, `cdc-normal-rom`, `wu-isb-upper-limb-2005` | as registered | the re-runs and the frames |
