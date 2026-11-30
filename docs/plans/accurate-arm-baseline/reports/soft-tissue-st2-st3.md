# Soft-tissue rounds ST2 and ST3: the fat pads, the skin and the subcutaneous fat (staged)

Soft-tissue lane, rounds ST2/ST3, 2026-11-30. Base `feature/accurate-arm-baseline` at `239910ca` (S1, H2p and own-mesh stage 3 merged), merged again at `7b39dec5` (H2q, R44a, R45a); tissue round 22 still running at hand-back. Brief: build R25a's ST2 (the fat pads and the split cubital fossa fat as refined solids, analogue μ 6.68 kPa; bursae frictionless with a 0.03 sensitivity) and ST3 (skin as a pre-stretched fibre membrane on a prism fat layer; the fat's stiffness fitted on all MULTIS indentation subjects by the mean rule with the sexes weighted equally; skin k₁ 30 kPa, k₂ 7.4, μ 40 kPa; fibre direction pooled from the studies at the model's reference posture; the olecranon's skin stress-free at full extension; the fat profile not both geometry and test) as standalone components with their own tests, then integrate them behind a staged toggle, and run the staged curl once after tissue round 22.

**Labels.** *Measured*: a number this round's runs printed (logs in the worktree's `target/st3/`, not committed). *Derived*: computed from measured values (`tools/research/st3/`). **(judgement)** marks a reading no measurement decides. Registry ids are in `reference/sources/`. 45 W throughout; machine load 12–17 from other lanes; costs by counts.

## Summary

| Item | Outcome |
|---|---|
| Skin law (`biomech::tissue::skin`) | GOH membrane with one dispersed family, R39a's constants (μ 40 kPa, k₁ 30 kPa, k₂ 7.4, κ 0.14), **relaxed by tension-field theory** (taut, wrinkled, slack; exact second derivative of the relaxed energy), biaxial pre-stretch 1.05 / 1.08. Unit tests reproduce R39a's six strip tangents per constant set (B4) to the third decimal, the 76 MPa fibre tangent at 1.3, and the wrinkled energy as the least over the free width |
| Fat law (`biomech::tissue::prism`) | six-node wedges, neo-Hookean with mean dilatation (the bricks' split); exact volume, patch test, uniaxial compression within 0.2 % of `μ(λ − λ⁻²)`, homogeneous shear exact |
| Layer bodies (`CoupledTissue::add_layer_body`, `tissue::layer`) | skin and fat wedges on a body of nodes; kept out of bone by the bodies' frictionless contact; held to bodies by `add_slide`; the energy ledger books them. With no layer body every solve is as before |
| Fibre direction | **39.4°** from the limb's axis (derived): men 57.1° (`lakhani2021` 12, `elouneg2025` 7), women 21.7° (`elouneg2025` 23), sexes equal. `kirby2022`, `khatyr2004`, `gahagnon2012` printed as checks at their own posture |
| Pre-stretch tension | the judged 1.05 / 1.08 holds **22.3 / 22.2 N/m** with R39a's constants, above the leads' 5–20 N/m (`flynn2011`, `diridollou2000`): reported, not tuned |
| Fat stiffness default | **6.33 kPa** (derived): R25b's section refitted on all 95 subjects (48 F, 47 M) with each sex's trials weighted equally and the skin's modulus across the limb at R39a's 0.16 MPa (with R25b's 0.13: 6.68). Subgroups recorded: women 5.87, men 8.76, young lean men 9.65 kPa. T-F3 passes in that section (8 of 8 half-checks) |
| The fit in the solver's own section | **did not converge**: the section built of the solver's parts is 0.44–0.60 times as compliant as R25b's at the same moduli (the pre-stretched skin membrane; without skin ×1.5–5.6, unstretched ×1.11–1.23); the defect-corrected fit went 6.68 → 3.27 → 19.4 kPa. T-F3 in the solver's section at the default **fails** at the forearm sites (fat + muscle 191 against 315 ± 113 and 161 against 263 ± 102 mm/MPa) |
| T-F7 (`yamada2024`) | **fails**: at 2 mm deep 0.997 of the skin's slide (measured 0.8–1.1), at 4.5 mm **0.985 (0.1–0.3)**. The one-layer fat slides on the fascia and moves with the skin; the living fat slips inside itself |
| Elbow fat profile | R25b M1 (CT, nine donors, sexes equal) scaled by the model's 5.46 mm: 0.17 mm over the olecranon, 2.6 mm over the epicondyles, 2.3 mm in the fossa. T-F2 is a build identity |
| Skin sleeve as built | 34 rings × 32 nodes, 2,112 skin triangles (698 cm²), 2,081 fat wedges (270 cm³, 0.17–8.65 mm); 800 inner nodes sliding on 9 bodies by S T1, 8 bonded at the crease, 136 bound, 1,016 kept out of bone; 80 triangles unstretched over the olecranon; 31 wedges left out (inside out as built) |
| ST2: pads and fossa fat as built | pads **1.99 cm³** (−1.9 SD of R25b's 3.23 ± 0.65; the volume's label 3.52); fossa fat **7.97 cm³** (R25b 2.9–4.1). **T-F6 fails both.** Prism layers offset along the voxel faces' normals do not hold these shapes |
| Bursae | frictionless (as ST1); the subcutaneous olecranon bursa is the layer's contact with the ulna; friction bound μ 0.03 printed per pose by the sweep. `tissue-interfaces.toml` rows extended |
| Integrated measurements (T-A5, T-S11, T-B1, T-A6, passive moment) | **not run**: written (`biomech_arm/tests/tissue_soft.rs`), but the session's permission check refused the long tissue runs with the skin before tissue round 22 merged |
| Staged curl | **not run**: tissue round 22 had not merged at hand-back |
| Default | **unchanged** (`DEFAULT_SOFT`: none): measured checks fail (T-F3 in the solver's section, T-F7, T-F6) and the curl has not run |

## 1. What was built

### 1.1 Code (write set)

| File | Change |
|---|---|
| `crates/biomech/src/tissue/skin.rs` (+ `skin/tests.rs`) | new: `SkinLaw` (taut and relaxed), `SkinTriangle` (reference shape from the built one and the pre-stretch along and across the fibres; reference thickness = built × λ_f λ_x), `SkinSheet` (energy, tensions, `EnergyTerm`) |
| `crates/biomech/src/tissue/prism.rs` (+ `prism/tests.rs`) | new: `Wedge`, `PrismLayer`, `layer_between`, `ARM_FAT_SHEAR_MODULUS` (6.33 kPa), `ARM_FAT_SHEAR_MODULUS_R25B` (6.68 kPa) |
| `crates/biomech/src/tissue/layer.rs` | new: `LayerPart` (skin or wedges) and its term |
| `crates/biomech/src/tissue/coupled/layers.rs` | new: `add_layer_body`, `layer_parts` |
| `crates/biomech/src/tissue/coupled.rs` | 16 lines: the `layers` field, the group's layer terms in the system and in `node_forces` |
| `crates/biomech/src/tissue/coupled/ledger.rs` | 11 lines: the layers' energy booked as passive elastic |
| `crates/biomech/tests/soft_tissue_strip/`, `soft_tissue_indentation.rs`, `soft_tissue_slip.rs` | new: the plane-strain section of the solver's parts, T-F3 and T-F7 |
| `crates/biomech_arm/src/tissue_soft.rs` | new: `SoftParts` (`skin`, `pads`, `pads:P`), the skin sleeve, the MULTIS thickness rule (as `arm_volume`'s), R25b's elbow profile |
| `crates/biomech_arm/src/tissue_fat_pads.rs` | new: the pads and the fossa fat from `arm-surfaces.json` |
| `crates/biomech_arm/src/tissue_arm.rs` | `BodySettings::soft` (staged, none), `TissueArm::soft`, the call after the fascia |
| `crates/biomech_arm/src/tissue_fascia.rs` | `bone`, `hull`, `ray_exit`, `principal` made `pub(crate)` |
| `crates/biomech_arm/tests/common/mod.rs`, `tissue_lift.rs` | `TISSUE_SOFT=skin|pads|all|none` (one line in the curl's build) |
| `crates/biomech_arm/tests/tissue_soft.rs` | new: the measurements of section 5 |
| `models/arm/tissue-interfaces.toml` | the subcutaneous olecranon bursa's row; the bursae's friction sensitivity per R39a |
| `tools/research/st3/` | `st3_checks.py` (derived numbers), `elbow_profile.py`, `fit_fat.py`, `compare_runs.py`, `linear_check.py` |

`crates/arm_volume`, `tissue.json`, `tissue-volume.json` and the volume rules are untouched (tissue round 22's).

### 1.2 The skin's relaxed law

The relaxed energy is `W_rel(C) = min over P ⪰ 0 of W(C + P)` (`steigmann1990`). The code finds the state from the stress `G = ∂W/∂C` at `C`: taut when `G ⪰ 0`; slack when `C ⪯ I` (W ≥ 0 with its minimum at I); otherwise wrinkled, `P = d dᵀ` with `d` from a bisection along the compressive stress's direction and a damped Newton on both components. In the wrinkled state the gradient is the stress at the minimiser (envelope theorem) and the second derivative `H − H J (Jᵀ H J + 2G)⁻¹ Jᵀ H`, `J = ∂(d dᵀ)/∂d`, checked against finite differences away from the fibres' kink at E = 0 (where the second derivative jumps, as in any Macaulay law).

### 1.3 The sleeve and the pads in the arm

The sleeve follows the fascia sleeve's construction (convex hulls of the bodies' and bones' vertices per level, 32 rays from anterior toward lateral), from 0.30 of the humerus to 0.30 of the ulna below the elbow, square to the humerus above the elbow's centre and to the ulna below. Each node's fat is the volume's MULTIS rule (men 18–35 y, BMI 18.5–25; interpolated as `arm_volume::label::LayerThickness`) away from the elbow, R25b's profile within 39 mm of the epicondylar level, blended over the last 9 mm. Skin thickness: the volume's MULTIS men. The inner face slides by S T1 on the body within half a cube; the front of the ring nearest the elbow's centre is bonded (the cubital crease, judged); inner nodes within 3 mm of the humerus on the epicondyles' sides within 10 mm of the elbow are bound; the end rings are bound to the humerus and the ulna (judged); every free inner node is kept out of the bones.

The pads: a layer on the humerus's face toward `elbow_fat_pads` (`arm-surfaces.json`), three wedges through, each node's depth the ray to the pads' other faces, at most 9.6 mm (the rule's reach); inner face bound to the humerus; outer face S T1 on the body it meets. The fossa fat: the `elbow_fat` label split by the epicondylar plane (in front), a layer on brachialis's face, capped by the sleeve's inner face (the deep fascia) and the label's other faces, at most 12 mm. Where offsets cross, the depth shrinks by a quarter up to eight times; what still crosses is left out.

## 2. The skin's constants and the derived numbers (`tools/research/st3/st3_checks.py`, 0 mismatches)

| Quantity | Value | Basis |
|---|---|---|
| Fibre direction, men | 57.1° | (12 × 69.7 + 7 × 35.6)/19: `lakhani2021`, `elouneg2025` (R39a A1–A3) |
| Fibre direction, women | 21.7° | `elouneg2025` (23) |
| **Fibre direction, default** | **39.4°** | sexes weighted equally (the owner's rule; the lead's decision on R39a) |
| Resting tension at λ₀ 1.05 / 1.08 | 22.3 / 22.2 N/m | strip of 1.41 mm built, R39a constants |
| Pads, nine donors | 3.23 cm³ (women 3.28, men 3.19; sexes equal 3.24) | R25b M3 |
| Fossa fat, nine donors | 2.85 (4 mm envelope) / 3.96 cm³ (12 mm), sexes equal | R25b M3 |
| Elbow profile ratios | olecranon 0.0317, medial epicondyle 0.478, cubital fossa 0.423; level means 0.29–0.72 | R25b M1, `elbow_profile.py` |

## 3. The fat's stiffness (T-F3)

### 3.1 The default: R25b's section, sexes weighted equally

`fit_fat.py linear:E` refits R25b's plane-strain section (its grid of 379 trials; `local/research-data/r25b-derived/grid_sliding.npz`) with each trial weighted `N / (2 N_sex)`:

| Fit | Subjects | μ_fat (kPa) | μ_muscle UA_A / UA_P / LA_A / LA_P (kPa) |
|---|---|---|---|
| **Default: sexes equal, skin E 0.16 MPa** | 95 (48 F, 47 M) | **6.33** (SE ×/1.052) | 2.92 / 2.95 / 3.66 / 5.53 |
| trials weighted alike, skin 0.16 | 95 | 6.32 | |
| sexes equal, skin 0.13 (R25b's) | 95 | 6.68 | 2.94 / 2.96 / 3.68 / 5.58 |
| half: odd subjects (25 F, 22 M) / even (23 F, 25 M) | 47 / 48 | 6.76 / 6.05 | |
| women / men | 48 / 47 | 5.87 / 8.76 | |
| 18–35 / 36–55 / 56+ y | 46 / 29 / 20 | 5.67 / 6.40 / 7.92 | |
| BMI < 25 / 25–30 / 30+ | 38 / 28 / 29 | 6.51 / 5.31 / 6.90 | |
| active / moderately active / sedentary | 32 / 50 / 13 | 6.05 / 6.85 / 4.88 | |
| young lean men | 11 | 9.65 (×/1.51) | |

The skin's modulus across the limb is R39a's: its set gives 0.155–0.172 MPa at small strain (B4), against R25b's assumed 0.13. T-F3's halves (fit on one, check the other, sexes equal): all 8 site checks within the measured spread (fat within −39 to +67 %, fat + muscle within −18 to +3 %).

### 3.2 In the solver's own section

The section of `soft_tissue_strip` is the solver's: skin membrane (pre-stretched, fibres at 39.4°), fat wedges (2 per mm) sliding by S T1 on muscle wedges (1 per mm) on a bonded bone, cells of 0.5 mm under the probe, one cell deep in y and held there (plane strain, as R25b), a flat frictionless probe pushed in up to 8 steps to each trial's peak pressure.

| Run (first 24 trials unless stated) | fat compliance | muscle | Reading |
|---|---|---|---|
| all 379 at R25b's moduli, over R25b's linear grid | ×0.44–0.60 (site medians) | ×0.69–0.75 | the solver's section is stiffer |
| no skin, over with skin | UA_A ×1.77, UA_P ×1.47, LA_A ×1.63, LA_P ×5.65 | ×1.45–3.20 | the skin membrane carries much of the probe's load |
| skin built unstretched, over pre-stretched | ×1.11–1.23 | ×1.13–1.20 | the pre-stretch's share |
| 0.25 mm cells, 4 and 2 per mm, over default | ×0.99–1.02 (LA_P ×1.13) | ×0.99–1.00 | converged but for the thinnest fat |

The defect-corrected fit (each trial's solver-over-grid factor held while the grid is refitted) went from 6.68 to **3.27 kPa** (all 379 trials) and then, at 3.27, to **19.4 kPa** (250 trials reached before the run was stopped): it diverges. In this section the fat's thinning is set mostly by the skin, so μ_fat is poorly identified from it (judgement). The defaults stay R25b's section's (3.1).

**T-F3 in the solver's section** (`the_default_fat_matches_each_sites_measured_compliance`, each site's median trial at the default moduli, against each site's mean ± SD, sexes equal):

| Site | fat (mm/MPa) | fat + muscle | Verdict |
|---|---|---|---|
| UA_A | 33.4 against 62.4 ± 100.7 | 388.6 against 591.0 ± 207.5 | within |
| UA_P | 99.6 against 272.7 ± 362.0 | 547.7 against 922.3 ± 390.9 | within |
| LA_A | 49.8 against 85.7 ± 65.6 | **191.0 against 314.5 ± 112.5** | **outside** |
| LA_P | 16.2 against 36.4 ± 39.2 | **160.9 against 263.3 ± 101.6** | **outside** |

**Fails** (honest, not loosened). Whether the plane-strain section over-constrains the skin (in a living arm it can draw in from round the probe's 45 mm length) is the open question; a three-dimensional probe model would settle it.

## 4. Fat slip under a shear of the skin (T-F7, `yamada2024`)

`soft_tissue_slip.rs`: MULTIS's volar forearm medians (skin 1.26, fat 5.31, muscle 11.32 mm), a sheet 30 mm wide (judged) pressed 10 mm and slid 7.5 mm, the fat's inner face on S T1:

| Case | at 2 mm | at 4.5 mm | Pressed / slid (mm) |
|---|---|---|---|
| **S T1 (the design)** | **0.997** (0.8–1.1) | **0.985** (0.1–0.3) | 10.00 / 7.50 |
| free deep face | 1.000 | 1.001 | 10.00 / 7.50 |
| sheet 20 mm | 0.996 | 0.983 | 10.00 / 7.50 |
| sheet 50 mm | 0.992 | 0.975 | 4.50 / 7.50 |
| bonded deep face | 0.818 | 0.259 | 9.27 / 0.07 (no further balance) |

**Fails.** τ_max 300 Pa saturates within a millimetre of slip, so the fat slides on the fascia as a block. In living forearms the deep fat moved a fifth of the skin's slide: the slip lies inside the fat, between its superficial and deep layers (the membranous layer, judgement), not at its deep face where R25a puts it. A two-layer fat (the superficial layer moving with the skin, the deep one with the fascia, S T1 between) is the like-for-like design; it needs the two layers' thicknesses on the arm (data request).

## 5. In the arm (staged)

### 5.1 As built

Skin sleeve and pads as in the summary. With `TISSUE_SOFT=skin` the sleeve adds 2,176 nodes (6,528 coordinates) to the elbow's group, against about 9,300 before.

### 5.2 Measurements written, not run

`crates/biomech_arm/tests/tissue_soft.rs`:

- `measure_the_skin_and_fat_on_a_passive_sweep` (`TISSUE_SWEEP`, default 0° and 90°, `TISSUE_SOFT`, and a baseline without): per pose the tissue moment, depth in bone, the triceps over the olecranon tip (T-B1), the skin's girth at mid upper arm (the plane through the acromion–olecranon midpoint square to the humerus) and through the elbow's centre (T-A5), the skin's states and tensions, the fat's volume, and the bursae's friction bound (μ 0.03, 0.06, 0.1 times the normal force on the ulna times the olecranon's lever); between the first and last pose the lateral elbow's Green strains (T-S11: within 40 mm of the elbow's centre, ±72° of lateral), the olecranon's and the fossa's; the passive moment and stiffness with and without.
- `measure_the_flexors_outline_at_thirty_percent` (T-A6, `akagi2011`): depth, width and the skin's front at 0–5 cm distal of 60 % of the acromion–epicondyle length, at rest and with the four flexors at 0.30, elbow 80° (forearm as built, supinated: not neutral as Akagi).
- `measure_the_soft_tissue_as_built`: the facts of 5.1 (run).

The sweep was refused twice by the session's permission check (auto mode, "destructive or unwanted"), presumably because the brief holds the long tissue runs with skin and fat until tissue round 22 merges. The measurements need a lane with that permission.

### 5.3 The staged curl

Not run: tissue round 22 had not merged at hand-back. To run it: `TISSUE_SOFT=skin` (or `all`) on `tissue_lift.rs`'s `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, after merging round 22.

## 6. Bursae

Frictionless, as ST1 left them; the subcutaneous olecranon bursa is the skin and fat's contact with the ulna (the layer body's inner nodes kept out of the bone, unilateral, sliding). `tissue-interfaces.toml`: the subtendinous bursa's note now gives R39a's sensitivity (μ 0.03, 0.015–0.06, analogue: `gangi2024`, `moriya2010`, `amadio2013`; 0.1 the degraded-wall bound), and a row for the subcutaneous bursa. The sensitivity is checked as T-B3's bound, μ × normal force × lever, printed per pose by the sweep (not run, 5.2).

## 7. What this means for the defaults

Nothing becomes the default: `DEFAULT_SOFT` stays none. By the rule (every measured check met, none regressed), the skin and fat cannot be adopted while T-F3 (solver section), T-F7 and T-F6 fail and the curl has not been run.

## 8. Checks

- **Workspace tests** (measure profile, `--no-fail-fast`, after merging the base at `7b39dec5`): **1,534 passed, 40 failed, 134 ignored.** This round's: `soft_tissue_indentation` `the_default_fat_matches_each_sites_measured_compliance` (T-F3 in the solver's section, section 3.2, honest) and `soft_tissue_slip` (T-F7, section 4, honest; since made an ignored measurement, `measure_the_fat_slip_against_yamada2024`, because it takes 27 minutes). The other 38 are the base's (none reach the soft-tissue code, which is off by default): `tissue_belly` ×2 and `tissue_muscles` ×1 (S1's honest model checks), `atlas_arm` ×3 (Pinter, Frey-Law), `atlas_forearm` ×7, `atlas_shoulder` ×1, `carpus_round4/5/6` ×4, `flexor_sharing` ×4 (LS1), `grasp` ×1 (mogk2003), `hand_h2` ×1, `hand_h2_grip` ×5, `joint_round20` ×2, `nerves` ×2 (Mihata), `real_elbow` ×1 (LG1), `arm_catchup` ×1, `joints` ×2, `kenoma_desktop` `headless` ×1 (render environment).
- New unit tests pass: `tissue::skin` 8, `tissue::prism` 5, `tissue_soft` 3.
- `cargo clippy -p biomech -p biomech_arm -p arm_builder --all-targets --features biomech/parallel`: clean. rustfmt on the changed crates.
- `arm_builder --check`: passes (the interfaces table's count, 102, in `tissue-forearm-report.md`). `crates/arm_volume` untouched, so `--volume --check` not run.
- `python3 tools/book/sources.py check`: 2,541 sources ok. `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed. `tools/research/st3/st3_checks.py`: 0 mismatches. Proofs not touched.
- **Timings** (45 W, load 12–17): the 379-trial indentation run 12.5 min at R25b's moduli (8 threads); at 3.27 kPa it ran past an hour (stiff Newton cases), then under a 240 s budget per trial. Costs of the arm runs: none (not run).

## 9. For the lead

1. **The skin membrane dominates the probe.** In the solver's own section the pre-stretched skin carries much of MULTIS's probe load (the fat's thinning ×1.5–5.6 without it), and μ_fat cannot be refitted there. Is a three-dimensional probe model (the 45 mm length, skin free to draw in) the next step, or a measured skin pre-tension first (the judged 1.05 / 1.08 already gives 22 N/m against the leads' 5–20)?
2. **T-F7 says the fat slips inside itself.** A two-layer fat (superficial with the skin, deep with the fascia) would follow the measurement; it needs the layers' thicknesses on the arm (data request 1.ST3).
3. **The pads and the fossa fat need their own shapes.** Layers offset from one face lose a third of the pads and triple the fossa fat. The volume's closed label surfaces on their own 2 mm cubes (F0's per-body cube edge) would hold them; that needs `tissue-volume.json` to carry those surfaces (a builder change, after round 22).
4. **The integrated measurements need a run permission** (5.2).

## Sources

No new sources. Cited, already registered: `neumann2018`, `neumann2023`, `schimmoeller2020`, `multis-simtk`, `lakhani2021`, `elouneg2025`, `kirby2022`, `khatyr2004`, `gahagnon2012`, `niannaidh2012b`, `niannaidh2012`, `diridollou2000`, `flynn2011`, `liang2010`, `gasser2006`, `steigmann1990`, `yamada2024`, `obropta2015thesis`, `openarm_simtk`, `akagi2011`, `yamamoto2026`, `kato2025`, `komatsu2026`, `katayama2021`, `chatzistergos2018`, `gangi2024`, `moriya2010`, `amadio2013`, `canoso1983`, `konschake2017`, `mercer2007`, `choi2023`, `kulesh2015`.
