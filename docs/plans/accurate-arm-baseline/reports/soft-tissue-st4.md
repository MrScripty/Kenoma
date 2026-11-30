# Soft-tissue round ST4: the probe in three dimensions, the turned pre-stretch, two fat layers, the pads from their labels (staged)

Soft-tissue lane, round ST4, 2026-11-30. Base `feature/accurate-arm-baseline` at `c23f5129` (R47a merged), merged again before hand-back (see section 8). Brief: R47a section 5's steps, all staged (`TISSUE_SOFT`; the default stays off). Step 3 (the MULTIS video pilot) was R48a's and R48b's; their shares replaced R47a's mid-round, on the coordinator's two messages. **Step 6 (the staged curl and the integrated measurements) is pending: tissue round 22 had not merged at hand-back, and the brief forbids the long curl without it.**

**Labels.**
- *Measured*: a number this round's runs printed (logs in `tools/research/st4/out/`).
- *Derived*: computed from measured values.
- *Judged*: a reading no measurement decides.

Registry ids are in `reference/sources/`. All timings are at 45 W, with the machine's load at 13–23 from the other lanes; costs are given by counts where they matter.

## Summary

| Step | What was built | Outcome |
|---|---|---|
| 0. 3-D probe model | `crates/biomech/tests/soft_tissue_block/` (a block of skin membrane, fat wedges in one or two layers, muscle wedges on a bonded bone; full or plane-strain section with the same mesh rules) and `soft_tissue_probe.rs` (MULTIS's trials, preloads, readout). Per-trial preloads and side loads derived from the MULTIS XMLs (`tools/research/st4/probe_preload.py`) | **T-F3 fails** at every site on fat + muscle, at the default moduli, in 3-D and in plane strain alike. The block reads within −10 to +8 % of its plane-strain section, so plane strain was not why the solver is stiffer than the trials. The solver-law fit is not adopted (section 2.4) |
| 1. Pre-stretch split | `SKIN_PRESTRETCH` turned to 1.08 along the fibres / 1.05 across (judged pending Ridge & Wright's full text); `SKIN_PRESTRETCH_LOW` (1.021) and `_HIGH` (1.10 / 1.05) | 28.8 / 18.8 N/m (low 7.7, high 35 / 21). T-F3 under each in section 2.5 |
| 2. Two-layer fat | probe block and arm sleeve split at the membranous layer: SAT bonded to the skin, S T1 between the layers (`CoupledTissue::add_layer_slide`, new), DAT bonded to the fascia; share 0.5 (R48b) | **T-F7 passes at shares 0.13–0.5 and fails at 0.7** (section 3) |
| 4. Pads | `tissue_fat_pads.rs` rebuilt: the label's own voxels (`models/arm/volume/elbow-fat-voxels.json`) gathered on 2 mm cubes, two wedges each | built 3.42 cm³; **T-F6 fails like for like**: only 1.72 cm³ lies in M3's levels (−2.3 SD), because half the label sits more than 10 mm below the epicondyles |
| 5. Fossa fat | the `elbow_fat` label in front of the epicondylar plane, on its own cubes, measured by R25b M3's own rule on the model's voxels | 5.2 cm³ (4 mm envelope) against 2.9 ± 1.3, and 11.9 (12 mm) against 4.1 ± 1.5: **fails** |
| 6. Staged curl and integrated tests | not run | **pending tissue round 22** |
| Default | unchanged (`DEFAULT_SOFT`: none) | measured checks fail |

## 1. What was built

### 1.1 Write set

| File | Change |
|---|---|
| `crates/biomech/src/tissue/skin.rs` (+ tests) | `SKIN_PRESTRETCH` = (1.08, 1.05); `SKIN_PRESTRETCH_LOW`, `SKIN_PRESTRETCH_HIGH`, `prestretch_bracket`; test `the_prestretch_brackets_hold_r47a_tensions` |
| `crates/biomech/src/tissue/coupled/layers.rs` | `add_layer_slide`: an interface between two faces of one layer body, renewed with the other slides |
| `crates/biomech/tests/soft_tissue_block/mod.rs` | new: the block, its probe (flat held, or rounded by penalty contact), `indent` (preload, steps to the peak, R25b's readout) |
| `crates/biomech/tests/soft_tissue_probe.rs` | new: T-F3 in 3-D (ignored, 13–124 min a site) and in plane strain (standing, 10 s); `measure_the_site_medians`, `measure_every_trial` (`ST4_*` cases) |
| `crates/biomech/tests/soft_tissue_slip.rs` | T-F7 on the block, across the shares and brackets, threaded |
| `crates/biomech/tests/soft_tissue_indentation.rs`, `soft_tissue_strip/` | **removed**: ST3's plane-strain strip test (one fat layer, no preload, the old split), replaced by `the_probe_section_matches_each_sites_measured_compliance` with the same criterion |
| `crates/biomech_arm/src/tissue_soft.rs` | the sleeve in two layers (`SUPERFICIAL_SHARE` 0.5, `MEMBRANOUS_LAYER`, `DEEP_FAT_ON_FASCIA` bonded) |
| `crates/biomech_arm/src/tissue_fat_pads.rs` | rewritten: cube bodies from the label voxels; test `the_built_pads_hold_the_nine_donors_volume_in_m3s_levels` |
| `crates/biomech_arm/tests/tissue_soft.rs` | prints the two layers and the pads' levels |
| `models/arm/volume/elbow-fat-voxels.json` | new derived file (our volume's own labels, 1 mm voxels of `elbow_fat_pads` and `elbow_fat`, the epicondyles) |
| `tools/research/st4/` | `probe_preload.py`, `elbow_fat_voxels.py`, `m3_on_model.py`, `fit_probe.py`, `run_cases.sh`, `run_grid.sh`, `run_sample.sh`; outputs in `out/` |

No change to `crates/arm_volume`, the volume's rules, `direct.rs`, `newton.rs` or `system.rs` (GPU1's).

### 1.2 The probe block (R47a 4.4, stage A)

| Item | As built | Label |
|---|---|---|
| Body | layered block on a rigid bonded bone; across ±(4a + 2 × bulk), along ±(b + 4 × bulk) | R47a spec |
| Mesh | spacing 0.5 mm within 2 mm of the probe's edges and ends, 3 mm inside the face along the limb, growing ×1.3 outward; fat 1 wedge per mm, muscle 1 mm at the fat growing ×1.3 to the bone; cells cut in two (3-D) or four (plane strain) | convergence: section 2.2 |
| Section | **full** (the skin's fibres at 39.4° break every mirror symmetry, so no quarter model is exact) or plane strain | — |
| Skin | R39a's law, fibres 39.4°, pre-stretch by bracket; edges held, or drawn in against a dead load equal to the pre-tension | judged |
| Fat | two layers (share 0.5; deep μ = superficial μ, 0.5× as a sensitivity), or one at the posterior forearm (R48b) | R48b, judged |
| Probe | rigid, flat, frictionless, 45 × 8 or 45 × 15 mm, long axis along the limb; held flat (a rounded 1 mm edge by penalty contact is a sensitivity only, section 2.6) | `schimmoeller2020` |
| Load | to each trial's preload (MULTIS's first analysed frame, normal part 0.59–0.82 N at the site medians), then to the trial's peak force above it in 8 steps | measured, `out/st4_probe_preload.csv` |
| Readout | each layer's thinning on the centre line from the preload, regressed through zero on (force − preload)/face area | R25b, like for like |

## 2. T-F3: the probe (step 0)

### 2.1 Site medians, 3-D against plane strain (default moduli, `out/site_medians_default.txt`)

| Site | 3-D fat / fat + muscle (mm/MPa) | Plane strain | Measured mean ± SD (sexes equal) | 3-D nodes, wall time |
|---|---|---|---|---|
| UA_A | 28.9 / **347.7** | 31.2 / 366.0 | 62.4 ± 100.7 / 591.0 ± 207.5 | 58,512, 57 min |
| UA_P | 82.9 / **504.5** | 92.1 / 527.0 | 272.7 ± 362.0 / 922.3 ± 390.9 | 102,879, 124 min |
| LA_A | 47.0 / **182.2** | 46.4 / 183.3 | 85.7 ± 65.6 / 314.5 ± 112.5 | 44,590, 23 min |
| LA_P | 18.0 / **153.9** | 16.6 / 152.9 | 36.4 ± 39.2 / 263.3 ± 101.6 | 35,035, 13 min |

- The fat alone lies within each site's spread; fat + muscle lies outside it at all four sites. **T-F3 fails**, and the failure is mostly the muscle's: it thins 0.55–0.6 of what fat + muscle needs.
- 3-D over plane strain: fat 0.93 / 0.90 / 1.01 / 1.08, muscle 0.95 / 0.97 / 0.99 / 1.00 (`out/factors_3d.csv`). R47a's hypothesis that plane strain over-constrains the skin, and that a 3-D probe would close the gap, is **not borne out**: the probe's ends add as much support as the skin's draw-in removes.

### 2.2 Mesh (plane strain, `out/mesh_plane.txt`)

Fat 1, 2 or 4 wedges per mm, 0.5 or 0.25 mm spacing, cells in two or four: the site medians agree within 2–8 % on the fat and 1–4 % on fat + muscle. The 3-D block uses the coarser rule; its convergence at 0.25 mm in 3-D was not run (cost).

### 2.3 Solver cost

The full block's direct solve is single-threaded at 45k–103k nodes: about 8 s a Newton iteration at LA_A. The nested-dissection order, analysis reuse and the multigrid solver were tried; multigrid was no faster. A per-trial fit in 3-D (379 trials, several moduli each) would take days, so the fit runs in plane strain with the measured 3-D factors.

### 2.4 The fit in the solver's own law (`tools/research/st4/fit_probe.py`, `out/fit_probe.txt`)

- **What failed first.** A grid of every trial on 9–12 pairs of moduli. At the soft corners 25–40 % of the solves fail: the flat probe's edge turns wedges inside out, or Newton's method stalls. Each point costs about 50 minutes.
- **The surrogate used instead.**
  - Every trial is solved at one base pair (μ_fat 4.5 kPa, muscle ×1): 328 of 379 solved; 51 failed (UA_A 13, UA_P 2, LA_A 14, LA_P 22; 22 F, 29 M).
  - Three representative trials per site (the 25th, 50th and 75th centile of fat) are solved on a 4 × 4 grid.
  - Each trial's compliance at other moduli is its base value times its site's ratio, smoothed by a quadratic in the log moduli and multiplied by the 3-D factors.
  - The three trials' spread of log ratio reaches 1.45–1.78 for the fat and 0.08–5.5 for the muscle at the grid's corners. The surrogate is crude where the moduli are extreme.
- **Objective:** R25b's: each trial's fat and muscle compliance over its site's SD, with the sexes weighted equally within each site.

| Fit | μ_fat (kPa) | μ_muscle UA_A / UA_P / LA_A / LA_P (kPa) | Check |
|---|---|---|---|
| all 95 subjects (169 F, 159 M trials) | **3.80** | 0.77 / 1.39 / 2.52 / 2.17 (×0.26–0.69, **outside the grid**) | all four sites within (fat and fat + muscle) |
| odd subjects → even | 3.42 | 0.69 / 1.39 / 2.43 / 2.17 | all four within |
| even subjects → odd | 3.77 | 2.42 / 2.87 / 2.27 / 6.02 | **UA_A and LA_P outside** |
| profile | objective within +21 of its least from 2.8 to 6.2 kPa | — | **μ_fat poorly identified** |

**Subgroups** (recorded, not defaults; same caveats):
- women 3.26 kPa, men 4.81;
- 18–35 y 3.41, 36–55 y 4.31, 56+ 3.36;
- BMI < 25 3.30, 25–30 4.02, 30+ 3.46;
- sedentary 2.52, moderately active 3.33, active 4.64;
- young lean men 4.62 (11 subjects).

**Decision (by the brief's rule):** `ARM_FAT_SHEAR_MODULUS` stays 6.33 kPa. The fit's check half fails one way round, its muscle moduli are extrapolated, the surrogate is crude, and the trials barely fix μ_fat in the solver's law: 6.33 kPa lies at the edge of the flat region. **The finding is that T-F3's miss is the relaxed muscle's.** In the solver's law, the muscle under the probe would need 0.26–0.69 of its moduli. This is not a fat question; it is recorded for the muscle lanes (R25b's linear fit put the relaxed muscle across its fibres at 2.9–5.6 kPa).

### 2.5 Brackets at the site medians (plane strain, default moduli, `out/brackets_plane.txt`)

| Case | fat + muscle UA_A / UA_P / LA_A / LA_P (mm/MPa) | Change |
|---|---|---|
| design (mid pre-stretch, held edges, share 0.5) | 366.2 / 527.7 / 183.8 / 153.6 | — |
| pre-stretch low (1.021; 7.7 N/m) | 392.1 / 570.2 / 200.5 / 165.2 | +7 to +9 % |
| pre-stretch high (1.10 / 1.05; 35 / 21 N/m) | 360.4 / 516.6 / 181.0 / 150.1 | −1.5 to −2.3 % |
| unstretched skin | 405.0 / 595.5 / 209.5 / 172.2 | +11 to +14 % |
| skin edges drawn in (dead load) | 366.0 / 527.6 / 183.6 / 153.4 | 0 % |
| one fat layer (ST3) | 363.3 / 519.2 / 178.9 / 153.6 | −1 to −3 % |
| share 0.3 / 0.7 | within ±1 % | — |
| deep fat 0.5× | 377.6 / 563.0 / 199.2 / 153.6 | +3 to +8 % |
| side load (measured share, probe stuck) | **no result**: every site turned a wedge inside out | — |

T-F3 fails under every bracket. The 22 N/m of ST3 (1.05 / 1.08) is now 28.8 / 18.8 N/m at the mid bracket.

### 2.6 What the probe model does not yet do

- **The 1 mm rounded edge** (R47a's judged radius). A penalty contact was written (`ProbeContact`, `ST4_EDGE`). It stalls Newton's method in about half the trials (contact chattering at the edge); 22 of 40 trials failed against 4 of 40 with the flat face. It is a sensitivity only.
- **The measured side load** (0.26–0.27 of the normal force on the forearm). With the probe stuck and moved across, every site median turns a wedge inside out. Not measured.
- **Stage B** (a cylinder of each subject's girth on a table) was not built.

## 3. T-F7: two fat layers (step 2; `out/t_f7_slip.txt`)

The volar forearm section (LA_A medians), a 30 mm sheet pressed 10 mm and slid 7.5 mm. Readouts at the vein's top as measured (1.95 mm, the four lean men's mean in `yamada2024`; where it falls on the membranous layer, its superficial side) and at 4.5 mm.

| Case | Vein's top | 4.5 mm | Gated |
|---|---|---|---|
| share 0.13 (at a vein, judged) | 0.998 | 0.118 | yes |
| share 0.3 | 0.998 | 0.131 | yes |
| **share 0.5 (the design)** | **0.998** | **0.133** | yes |
| share 0.7 | 0.998 | **0.989** | yes: **fails** |
| share 0.5, deep fat 0.5× | 0.998 | 0.250 (the press reached 3.4 of 10 mm) | yes |
| one layer sliding on the fascia (ST3) | 0.997 | 0.985 | no |
| deep fat also sliding by S T1 | 0.996 | 0.789 | no |
| membranous layer free | 0.993 | −0.001 | no |
| sheet 20 / 50 mm | 0.998 / 0.998 | 0.153 / 0.117 | no |
| measured | 0.8–1.1 | 0.1–0.3 | — |

- **T-F7 fails across R48b's range** because of 0.7: the sheet then lies 4.98 mm deep, below the 4.5 mm point, which moves with the skin.
- The design share passes. The result is judged, as the share is.
- A first run on R48a's interim bracket (0.13–0.6) passed throughout. In that run the 0.45 case reached only 5 of the 10 mm press.
- The deep-fat-0.5× case also reached only 3.4 mm, so its pass is not like for like.
- **Like-for-like caveat.** Yamada measured over a vein, where the sheet splits round it. R48b's 0.5 is read away from veins. The test compares a vein-site measurement with an off-vein layer depth (judged).

**Per sex (R48b, recorded):**
- SAT share: men 0.44, women 0.53.
- SAT thickness: men 2.3 mm, women 4.1 mm (all sites).
- DAT thickness: men 2.7 mm, women 3.3 mm.

## 4. The arm sleeve in two layers (step 2, staged; `out/as_built.txt`)

- **Layers.** 34 rings × 32 nodes; 4,162 wedges (two layers; 62 left out as built inside out); 270 cm³ of fat.
- **Interfaces.**
  - 1,024 superficial nodes are paired with the deep fat at the membranous layer.
  - The deep fat is bonded to the 9 bodies it lies on (800 nodes) and at the crease.
  - 264 nodes are bound to bone and 1,016 are kept out of the bones.
- **Not built.** R48b reads the posterior forearm as mostly one layer. The sleeve reaches only the forearm's top 0.30, near the elbow, where R48a saw the line, so it keeps two layers there (judged).
- **Not run in motion** (step 6).

## 5. The pads and the fossa fat (steps 4–5)

The closed surfaces in `arm-surfaces.json` exist only where a label meets a builder body, so they are not closed for these two labels. The labels' own voxels are, and they are what this round built from:
- `arm_volume --labels` exports the voxels to `target/`;
- `elbow_fat_voxels.py` writes the committed `elbow-fat-voxels.json`: 3,463 voxels of pads and 19,885 of fossa fat.

The file must be regenerated when the volume changes (tissue round 22 rebuilds it).

| Body | Built | R25b M3's rule on the model's voxels (`out/m3_on_model.txt`) | Donors (sexes equal) | Verdict |
|---|---|---|---|---|
| Pads | 427 cubes, 3.42 cm³ (label 3.46); 218 nodes bound to the humerus | in M3's levels (10 mm below to 45 mm above the epicondyles) 1.72 cm³; below them 1.70 cm³. M3's whole rule reads 3.84 cm³, of which 0.85 is built pad and 2.99 is built fossa fat (M3's connected region runs into it) | 3.23 ± 0.65 (3.24) | **fails** like for like (1.72, −2.3 SD); the built volume's match is a fault pass |
| Fossa fat | 1,710 cubes, 13.68 cm³ (in front of the epicondylar plane; the label's whole 19.89) | 5.20 cm³ (4 mm envelope), 11.92 cm³ (12 mm) | 2.85 / 3.96 (2.9 ± 1.3 / 4.1 ± 1.5) | **fails** (+1.8 SD, +5.2 SD) |

**Causes (judged; the volume's rules, not this round's write set):**
- The pad rule's levels (0.92–1.12 of the humerus) reach 31 mm below the epicondyles, where the donors had none. The donors' pads lay from 10 mm below to 45 mm above.
- The fossa's fill fills the whole front of the elbow under the fascia, about three times the donors' fat.
- **Proposed for the volume's owner:** the pads' levels as M3 found them (about 0.83–1.04), and the fossa fill checked by `m3_on_model.py`.

## 6. Bursae

Unchanged from ST3: frictionless, with a printed bound of μ 0.03.

## 7. What this means for the defaults

Nothing becomes the default: T-F3, T-F6 (pads and fossa) and T-F7 (at a share of 0.7) fail, and the curl has not run. `ARM_FAT_SHEAR_MODULUS` stays 6.33 kPa. The pre-stretch's turn and the two layers are staged changes only.

## 8. Checks

- **Workspace tests** (measure profile, `--no-fail-fast`, after merging the base at `2bb72fa9`): **1,520 passed, 66 failed, 141 ignored.** Two are this round's honest failures (below). The other 64 are in crates and tests the staged soft tissue does not reach (it is off by default): `biomech_labs` arm, arm_catchup, arm_part and joints (the labs' worked examples and chapter steps), `atlas_arm`, `atlas_forearm`, `atlas_shoulder`, `carpus_round4/5/6`, `flexor_sharing`, `grasp`, `hand_h2`, `hand_h2_grip`, `joint_round20`, `nerves`, `real_elbow`, `real_elbow_round19`, `real_elbow_seating`, `tissue_belly` (S1's two spindle checks) and `kenoma_desktop` `headless`. ST3's failing strip test is removed and replaced by this round's section test (net no change).
- Clippy (`biomech`, `biomech_arm`, all targets, measure profile): clean. rustfmt on the changed files.
- `arm_builder --check`: passes. `arm_builder --volume --check`: **fails**, `models/arm/tissue-volume.json` differs from a fresh build. This round changed neither the builder, the volume crate nor that file; the base's arm changes (stage 4b, E1) have not been rebuilt into it (tissue round 22 is rebuilding the volume). `sources.py check`: 2,586 ok. `./book/build.sh`: built. `labcheck`: 113 laboratories, 0 failed. Proofs not touched.

Recorded here:
- unit tests `tissue::skin` (9) and `tissue_fat_pads` (3) pass, except the new honest failure `the_built_pads_hold_the_nine_donors_volume_in_m3s_levels`;
- `soft_tissue_probe` `the_probe_section_matches_each_sites_measured_compliance` fails (honest; replaces ST3's strip test);
- `soft_tissue_slip` (ignored measurement) fails at share 0.7.

**Step 6 pending.** Tissue round 22 had not merged into `feature/accurate-arm-baseline` at hand-back (last checked at `2bb72fa9`). The integrated measurements (`tissue_soft.rs`: T-A5, T-S11, T-B1, T-A6, passive moment) and the two-kilogram curl with `TISSUE_SOFT=all` were not run.

## 9. For the lead

1. **T-F3's miss is the relaxed muscle's, not the fat's or the skin's.** In 3-D the probe thins fat + muscle 0.55–0.6 of the trials' mean. The fat alone is within its spread, and the fit would need the muscle at 0.26–0.69 of its moduli. Should a muscle lane check the relaxed muscle's transverse stiffness under a probe? `gennisson2010` gives 1.58 kPa across the fibres in vivo.
2. **T-F6 points at the volume's rules.** The pads are placed too far distally and the fossa fill is about 3× too large. Both are rules in `volume-rules.toml`; the change belongs to the volume's owner, after round 22.
3. **T-F7 and R48b's range.** The design share passes and 0.7 fails, because Yamada's site is a vein. Is a T-F7 like for like away from veins possible? No measured off-vein slip exists.
4. **The rounded probe edge and the side load** both stall or invert the solver. Is either worth a solver lane, or should they stay as sensitivities?

## Sources

No new registry entries. Cited, already registered: `neumann2018`, `neumann2023`, `schimmoeller2020`, `multis-simtk`, `yamada2024`, `abuhijleh2006`, `pirri2022`, `fede2025`, `ridge1966`, `lakhani2021`, `flynn2011`, `flynn2011b`, `diridollou2000`, `yang2024`, `yamamoto2026`, `mercer2007`, `gennisson2010`, `steigmann1990`, `gasser2006`.
