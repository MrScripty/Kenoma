# Soft-tissue round ST5: the probe with the solver's own muscle, a transverse SWE check, the limb's sections (staged)

Soft-tissue lane, round ST5, 2026-11-30. Base `feature/accurate-arm-baseline` at `a69802f5` (R49a merged), merged
again before hand-back (section 9). Brief: R49a section 4's steps 1–4; step 5 (the staged curl) only after tissue
round 22 has merged. **Step 5 is pending: tissue round 22 had not merged at hand-back.** Everything stays staged;
no default changed.

**Labels.**
- *Measured*: a number a source gives, or one this round's runs printed (logs in `tools/research/st5/out/`).
- *Derived*: computed from measured values.
- *Judged*: a reading no measurement decides.

Timings are at 45 W with the other lanes running (GPU1, tissue round 22, Q2 at the start); costs are given by
counts where they matter.

## Summary

| Step | What was done | Outcome |
|---|---|---|
| 1. Correction | `gennisson2010` is one volunteer (n = 1), not five: the registry, `tissue-spec.toml`, the parameter register, `tissue_viscoelastic.rs` and `tissue/fibres.md` | done; no value changes |
| 2. The probe's muscle | the solver's own law in the probe block: bricks, the transversely isotropic matrix about fibres along the limb, μ_L 5.23 kPa (measured), each muscle's `r` (brachialis 0.27 measured, n = 1; biceps 0.69 derived; others 0.27 derived), R14c's Prony series at each trial's own ramp, the passive fibre curve at each muscle's length in the trials' posture, bulk 1e8 Pa. `FITTED_MUSCLE_SHEAR` removed | **T-F3 in plane strain: 7 of 8 half-checks pass**; the posterior forearm's fat + muscle fails, too compliant (398 against 263 ± 102 mm/MPa). The anterior forearm's pass rests on a floor the volume does not support (section 4) and is not counted |
| 3. New check | T-M-transverse: the model's cross-fibre shear at SWE's band against transverse SWE | **passes**: biceps 3.66 kPa in 2.35–6.52, brachialis 1.43 in 1.10–3.36 |
| 4. The limb's sections | the probe block laid round a section of the limb from the volume (bones' hull and the membrane held, deep fascia with its resting tension, septa, table) | **UA_P passes** (860 against 922 ± 391); **LA_P fails** (404 against 263 ± 102); **LA_A and UA_A give no result** (no balance at the first push) |
| 5. Staged curl | not run | **pending tissue round 22** |
| Default | unchanged (`DEFAULT_SOFT`: none) | measured checks fail |

## 1. Correction (step 1)

R49a section 1.1 read `gennisson2010` again: Table 1 (brachialis, 1.58 ± 0.15 kPa across and 5.86 ± 0.20 kPa along
the fibres) is volunteer no. 1 of Figures 7–8, and Table 2's wave speeds (the biceps's 0.69) are the same volunteer.
Five subjects appear only in Figure 5's group velocities. The ± is that one volunteer's repeat spread. Corrected in:
- `reference/sources/book-pass-p17.toml` (the registry entry);
- `models/arm/tissue-spec.toml` (the default ratio and brachialis's, both biceps heads' notes);
- `models/arm/register/tissue.toml` (three entries; "proposed id" dropped, the id is registered);
- `crates/biomech_arm/src/tissue_viscoelastic.rs` (module notes and `TRANSVERSE_RATIO`);
- `book/src/tissue/fibres.md` ("one volunteer's relaxed muscle").

Sex: not reported by the study.

## 2. The probe block with the solver's own muscle (step 2)

### 2.1 What was built

| Item | As built | Label |
|---|---|---|
| Elements | eight-node bricks with mean dilatation (the arm's own, `biomech::tissue::element`) on the block's grid, cells whole (not crossed) | — |
| Matrix | `MatrixShape` transversely isotropic about fibres along the limb (y); carried by `prony::Viscoelastic`, the bricks' own shape-changing energy taken off as `CoupledTissue::set_viscoelastic` does | solver's law |
| μ_L | 5.23 kPa (`tissue-spec.toml`, `eby2015`) | measured |
| r | brachialis 0.2696 (`gennisson2010`, n = 1); biceps 0.6914 (same volunteer's speeds); triceps and the forearm's muscles 0.2696 | measured / derived / derived |
| Rate | R14c's seven-branch series (`tissue_viscoelastic::matrix_series`, Green branches, the `matrix=prony` default) | solver's law |
| Bulk | 1.0e8 Pa (`tissue-spec.toml`) | chosen (the tissue's) |
| Fibres | the arm's passive curve (`persad2021`, shape 9.86, strain 0.50) through `BellyFibre`, peak stress the specific tension 58.7 N/cm², fibres the belly's length, at each muscle's relaxed normalised length in the trials' posture from the line model (shoulder abducted 45°, elbow straight, forearm fully supinated: `multis-wiki-invivo`): biceps 1.345, brachialis 1.261, triceps 0.804, the forearm's flexors 1.111, its extensors 1.035 | derived (posture judged) |
| Muscles under each probe | front of the upper arm: biceps over brachialis, half the depth each; back: the triceps; the forearm's front: its flexors; back: its extensors (each layer the mean of its muscles' r and length) | judged |
| Time | to the preload: pressed at the ramp's own rate (`ramp_s × preload / peak`, 0.09–0.17 s at the medians; four steps), then held there for the time the probe was already on the arm at MULTIS's first analysed frame (1.74 / 1.87 / 1.81 / 1.89 s at the site medians; three steps); from the preload to the peak, the trial's own `ramp_s` (1.02–1.12 s), the time proportional to the force above the preload | hold measured (a lower bound); approach and force-proportional time judged |

The hold comes from MULTIS's own thickness XMLs: the first analysed frame lies 1.7–1.9 s into each recording (site
medians; 10th–90th centile 1.37–2.23 s), with the probe already on the arm at about the preload
(`tools/research/st5/probe_hold.py`; per-trial table `out/st5_probe_hold.csv`, 366 of the 379 trials). How the probe
came to the preload before the recording started is not in the analysed files (a data request).

The block, the probe test and the slip test moved from `crates/biomech/tests/` to `crates/biomech_arm/tests/`: the
probe now reads the arm's constants, its Prony series and its line model. ST4's isotropic wedges stay reachable only
with explicit moduli (`ST5_MUSCLE=wedges ST4_MU_MUSCLE=…`); `FITTED_MUSCLE_SHEAR` and its comment are gone.

### 2.2 T-F3 in plane strain (the standing test; `out/brackets_plane.txt`)

| Site | Fat (mm/MPa) | Fat + muscle | Measured fat / fat + muscle (mean ± SD, sexes equal) | Verdict |
|---|---|---|---|---|
| UA_A | 38.5 | **561.9** | 62.4 ± 100.7 / 591.0 ± 207.5 | both within |
| UA_P | 113.0 | **1,079.2** | 272.7 ± 362.0 / 922.3 ± 390.9 | both within |
| LA_A | 55.3 | **314.8** | 85.7 ± 65.6 / 314.5 ± 112.5 | both within, **not counted** (section 4.3) |
| LA_P | 22.5 | **398.1** | 36.4 ± 39.2 / 263.3 ± 101.6 | fat within; **fat + muscle fails, +1.33 SD** |

Costs: 15–35 s a site, 1,372–4,278 nodes, 5–10 readout points.

**ST4's result reproduced.** ST4's wedges at R25b's fit (`ST5_MUSCLE=wedges`, 2.92 / 2.95 / 3.66 / 5.53 kPa) give
369.5 / 531.0 / 184.6 / 153.7 mm/MPa, against ST4's plane-strain 366 / 528 / 184 / 154.

### 2.3 Brackets (plane strain, fat + muscle, mm/MPa)

| Case | UA_A | UA_P | LA_A | LA_P |
|---|---|---|---|---|
| **design** (Prony at the trial's rate, held preload) | **561.9** | **1,079.2** | **314.8** | **398.1** |
| preload held long (branches relaxed) | 531.1 | 1,008.8 | 282.5 | 376.0 |
| R49a's stand-in, elastic r μ_L × 0.249 | 679.8 | 1,286.6 | 412.6 | no result |
| stand-in × 0.135 / × 0.44 | 794.2 / 563.3 | 1,582.7 / 1,045.0 | 486.6 / 351.0 | no result |
| every layer r 0.2696 | 603.4 | 1,079.2 | 314.8 | 398.1 |
| every layer r 0.6914 | 512.3 | 830.4 | 271.9 | 298.0 |
| biceps 0.3 / 0.7 of the depth | 588.6 / 547.8 | — | — | — |
| no fibre law | 574.2 | 1,079.2 | 314.9 | 334.9 |
| mesh halved (0.25 mm across, 0.5 mm top cell, 4 wedges a mm) | 573.4 | 1,078.4 | 315.3 | 358.0 |
| measured | 591.0 ± 207.5 | 922.3 ± 390.9 | 314.5 ± 112.5 | 263.3 ± 101.6 |

- **The stand-in is not the rate.** R49a's elastic 0.249 is 1.2–1.3 times more compliant than the run at the trial's
  rate; 0.44, the top of its bracket, matches. The ramp's early steps see the fast branches, and the regression
  through zero weights the whole ramp, not its end.
- **The preload's history moves the result by 5–10 %.** Held long, the muscle is softer at the preload.
- **The posterior forearm scatters with the mesh and the readout.** On four meshes it reads 348, 358, 380 and 398
  (`out/mesh_la_p.txt`): outside the measured spread on three, inside on one (348 < 365). The site's one fat layer
  slides on a very soft muscle, and the probe reaches 40 % of the bulk's thickness; the readout has 5–10 points. It is
  reported as a failure, borderline.
- The fibres matter at the front of the upper arm (−2 %) through the isochoric split of their pre-tension (biceps at
  1.345 of its optimal length); elsewhere not in plane strain.

### 2.4 Why R49a expected the other three sites to come out too compliant

R49a mapped the model's constants onto ST4's fit, which needed the muscle at 1.39 / 2.52 / 2.17 kPa (isotropic
wedges) at UA_P, LA_A and LA_P. Run directly, those moduli do not reproduce the site medians
(`out/mesh_la_p.txt`): 2.52 kPa at LA_A gives 216 mm/MPa (−0.88 SD), and an isotropic 0.62 kPa gives 354 (+0.35 SD);
at UA_P 1.39 kPa gives 756, 0.62 kPa 1,051. ST4's fit was a surrogate extrapolated beyond its grid (its section 2.4).
The site medians barely fix the muscle's modulus at the forearm, where the muscle is thin. The bulk modulus is not the
difference either: bricks at 1e8 Pa and wedges at 500 μ give 371 and 370 at UA_A for the same isotropic 2.92 kPa.

## 3. T-M-transverse: the model's cross-fibre shear against transverse SWE (step 3)

`crates/biomech_arm/tests/muscle_transverse_swe.rs`, standing. The law's transverse modulus is measured from the law
itself (a small simple shear of `matrix_response` in the plane normal to the fibres; it returns r to 1e-4), times
R14c's G′(f)/G_ref (1.012 at 300 Hz; 0.870–1.106 over R14c's 150–500 Hz band). The measured speeds are turned into
moduli with the model's density, 1,060 kg/m³ (the scanners use 1,000: ×1.06, derived).

| Muscle | Model at 300 Hz (band) | Measured, MULTIS posture | Sources (n, sex) | Verdict |
|---|---|---|---|---|
| biceps (both heads) | **3.66 kPa** (3.14–4.00) | 2.35–6.52 kPa (1.49–2.48 m/s) | `vuorenmaa2022` GE and Canon, two operators (24: 18 F, 6 M, pooled); `gennisson2010` 165° (1, not reported) | **inside** |
| brachialis | **1.43 kPa** (1.23–1.56) | 1.10–3.36 kPa (1.02–1.78 m/s) | `gennisson2010` Table 2, 90–165° (1, not reported) | **inside** |
| analogue: vastus lateralis | 1.43 kPa (r 0.2696) | 2.05 kPa (1.93 ± 0.41 × 1.06), r 0.345 ± 0.111 | `knight2021` (1 F) | printed only |

Caveats:
- For brachialis the check is not independent: its r is `gennisson2010`'s Table 1 (90°, the same volunteer).
- The two scanners differ by 2.3 times across the fibres, so the range is wide.
- No source reports the sexes apart; no average is taken (it could not weight them equally).

## 4. The limb's sections (step 4)

### 4.1 What was built

R49a judged the stiffness at the back of the upper arm and on the forearm to come from geometry: the bones, the
interosseous membrane and the deep fascia. The probe block can now be laid round a section of the limb (plane
strain, `LimbSection` in `soft_tissue_block`):

| Item | As built | Label |
|---|---|---|
| Geometry | `tools/research/st5/probe_sections.py` on `arm_volume --labels` (1 mm voxels): the section square to the segment's axis at its central level (upper arm: head centre to the epicondyles' midpoint, level halfway between the humerus's top and the lateral epicondyle; forearm: elbow centre to the styloids' midpoint, level halfway between the radial head and the radial styloid), 720 rays from the core's centroid with the radii of the core's edge, the fascia, the fat's face and the skin (`models/arm/volume/probe-sections.json`) | derived; levels judged (the atlas has no acromion) |
| Core | the convex hull of the humerus, or of the radius, the ulna and the interosseous membrane; held | judged (the membrane rigid: an upper bound on its support) |
| Depths | each ray's muscle and fat scaled so that the probe's ray has the trial's measured depths, except the forearm's front (section 4.3) | judged |
| Smoothing | radii averaged over ±2 mm of arc (the voxels leave 1 mm steps the flat probe meets edge first) | judged |
| Deep fascia | the arm's membrane law (`tissue_fascia`: front 0.60 mm, back 0.80 mm on the upper arm, 0.71 mm on the forearm; C₁ 0.30 MPa, fibres 80 MPa at ±38°), built stretched round the section to hold 8 mmHg by Laplace's law (as the sleeve) | the arm's |
| Septa | a membrane from the core to the fascia on the two rays where the core reaches furthest across the limb (the arm's septa run from the humerus's most medial and lateral points); law `SEPTUM` (1.0 mm, families 0.8 along and 0.2 across) | the arm's law; forearm placement judged |
| Table | the skin held 10 mm either side of the far point (the arm lies supine or prone) | judged |
| Probe | the flat face meets the curved skin by an active set (nodes it reaches are held at its level; nodes that would pull on it are let go) | — |
| Settling | before the probe touches it, the section balances under the skin's and the fascia's built tensions with the muscle relaxed | — |

Without the septa the incompressible muscle flows round the bone from one side to the other (UA_P 1,139 mm/MPa; the
front of the upper arm 879 with its fat reading broken by the layers sliding round).

### 4.2 Results (`out/sections_plane.txt`)

| Site | Section: fat / fat + muscle (mm/MPa) | Flat block | Measured | Verdict |
|---|---|---|---|---|
| UA_P | 46.6 / **860.5** | 113.0 / 1,079.2 | 272.7 ± 362.0 / 922.3 ± 390.9 | **both within** |
| LA_A | no result | 55.3 / 314.8 | 85.7 ± 65.6 / 314.5 ± 112.5 | **no result**: no balance at the first push after settling (also with `ST4_FALLBACK`) |
| LA_P | 0.5 / **404.0** | 22.5 / 398.1 | 36.4 ± 39.2 / 263.3 ± 101.6 | fat within; **fat + muscle fails, +1.38 SD** |
| UA_A | no result (the probe's contact did not settle) | 38.5 / 561.9 | 62.4 ± 100.7 / 591.0 ± 207.5 | not asked; no result |

Costs: 1,400–4,340 nodes, 5–7 minutes a site (the settling balance alone 156–220 Newton iterations).

**The geometry does not rescue the posterior forearm.** With the bones, the membrane (rigid), the fascia under its
resting tension, the septa and the table, the back of the forearm is as compliant as on the flat block. The site's
muscle (the extensors, r 0.2696, derived) is softer under the probe than the trials show. Its cross-fibre modulus is
unmeasured (R49a's data request stands).

### 4.3 The anterior forearm's floor

The trials' muscle at the front of the forearm is 11.3 mm (median; 7.8–16.7, 10th–90th centile). In the volume the
fascia lies 30.6 mm from the bones' hull and the membrane there: the flexor digitorum profundus, superficialis and
flexor carpi radialis on the probe's ray. At the other three sites the trials' muscle is within 0.74–1.10 of the
volume's depth to bone. So at LA_A the trials' deep boundary is judged an echo inside the muscle, not the bone. The
flat block holds a rigid floor at 11.3 mm there: **its pass rests on a floor the volume does not have, and is not
counted** (the owner's rule on fault passes). The section keeps the volume's depth and reads the muscle's thinning to
11.3 mm below the fascia; it did not reach a balance.

## 5. T-F3 as it stands

- UA_A: passes (flat block); the section gave no result.
- UA_P: passes (flat block and section).
- LA_A: the flat block's pass is not counted (section 4.3); the section gave no result. **Unresolved.**
- LA_P: **fails**, too compliant (flat block 348–398 over four meshes, section 404).

So T-F3 fails, and the default stays unchanged.

### 5.1 In three dimensions (`out/site_medians_3d.txt`)

**Not obtained.** The full block with the solver's muscle ran for 9 h 30 min (45 W, under contention from other
lanes) and was stopped with one site still on its ramp (the large upper-arm block on one core, about 12 GB). The site
summaries print only at the end, so none was kept; each site now logs a line as it finishes. The cost per site is far
above ST4's 13–124 min with wedges: the held preload adds about 20 balances, each with secant tries, and the brick
muscle's Prony term is evaluated in every one. ST4 found the full block within −10 to +8 % of its plane-strain section;
whether that holds with the fibres' pre-tension along the limb is not measured here.

## 6. Step 5: the staged curl

Not run. Tissue round 22 had not merged into `feature/accurate-arm-baseline` at hand-back (last checked at
`fc703ff8`). The two-kilogram curl and the sweep with `TISSUE_SOFT=all`, T-A5, T-S11, T-B1, T-A6 and the passive
stiffness against M1's gap wait for it.

## 7. For the lead

1. **The like-for-like muscle fits three sites without tuning.** With the solver's own law at the trials' rate, the
   front and back of the upper arm and the front of the forearm lie within their measured spreads. The miss ST4 found
   was the probe model's muscle, as R49a said; R49a's expectation that three sites would come out too compliant came
   from ST4's extrapolated fit and does not hold when the moduli are run directly.
2. **The posterior forearm fails, borderline and too compliant**, on the flat block and on the limb's section. Its
   cross-fibre ratio is derived from brachialis. Should a muscle lane look for the forearm extensors' transverse
   stiffness (R49a's SWE request), or is this the place for a per-site ratio from the trials (a fit the owner's rule
   would label fitted)?
3. **The anterior forearm is unresolved.** The trials' 11.3 mm "muscle" is not the depth to bone; the section with the
   volume's depth does not reach a balance. A solver lane could make the section robust (the first push after
   settling stalls).
4. **R49a's elastic stand-in (0.249) is 1.2–1.3× too compliant** against the run at the trial's rate. Quote 0.44, the
   top of its bracket, if a stand-in is needed.
5. **The preload's history** (how the probe came to the preload, and for how long it rested) moves T-F3 by 5–10 %;
   MULTIS's raw streams would settle it (data request).

## 8. Checks

- **Workspace tests** (measure profile, `--no-fail-fast`, after merging the base at `e319e91a`): **1,548 passed, 48
  failed, 142 ignored.** This round's: `soft_tissue_probe` `the_probe_section_matches_each_sites_measured_compliance`
  (T-F3; failed before this round at all four sites, now at LA_P, with LA_A reported as not counted; honest) and
  ST4's `tissue_fat_pads` test (honest, unchanged). The other 46 are in code the staged soft tissue does not reach
  (the base's list: `atlas_arm`, `atlas_forearm`, `atlas_shoulder`, `carpus_round4/5/6`, `flexor_sharing`, `grasp`,
  `hand_h2`, `hand_h2_grip`, `joint_round20`, `nerves`, `real_elbow`, `real_elbow_round19`, `real_elbow_seating`,
  `tissue_belly` (2), `biomech_labs` (3 targets), `kenoma_desktop` `headless`). New and passing:
  `muscle_transverse_swe`.
- Clippy (`biomech_arm`, all targets, measure profile): clean after three type aliases. rustfmt on the changed files.
- `arm_builder --check` and `--volume --check`: pass, after regenerating `tissue.json` and `tissue-volume.json` (the
  builder copies `tissue-spec.toml`'s notes; notes only), and again after the final merge.
- `sources.py check`: 2,607 ok. `./book/build.sh`: built. `labcheck`: 113 laboratories, 0 failed. Proofs not touched.
- The final merge (`fc703ff8`) touched no soft-tissue code; the workspace was not re-run after it (the coordinator's
  request to keep the machine's load low).

## 9. Sources

No new registry entries. Cited, already registered: `gennisson2010`, `vuorenmaa2022`, `knight2021`, `ngo2022`,
`eby2015`, `persad2021`, `neumann2018`, `multis-simtk`, `multis-wiki-invivo`, `pirri2021`, `tubbs2009`, `szotek2024`,
`bonaldi2023`, `macchi2014`, `schimmoeller2020`.

Data requests (listed, not sent): `data-requests.md` 1.ST5 (MULTIS's raw streams before the first analysed frame; the
interosseous membrane's deflection under a probe or compartment pressure; resting compartment pressure in the trials'
posture).
