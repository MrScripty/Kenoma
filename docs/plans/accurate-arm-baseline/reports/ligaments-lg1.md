# LG1: the elbow's ligaments on measured values (R36a and R40a applied)

Elbow ligament round LG1, 2026-11-29. Branch `worktree-agent-af1e83c570120dec7`, from `main` fast-forwarded to `feature/accurate-arm-baseline` at `c2760d82`. It applies the research of R36a (`r36a-elbow-ligaments.md`) and R40a (`r40a-cartilage-veins.md`, part A). No helper subagent was used. CPU limit 45 W throughout; no wall time is compared with any run before the change, and the baseline below was re-run on this machine on the base's own binaries, so before and after are like for like.

**Labels.** *Measured*: a source's number, or printed by this round's runs. *Pooled*: several measured series combined by the rule below. *Derived*: computed from measured numbers by a stated rule. *Judged*: no source gives it.

**Pooling and sex.** Every pooled value is in `tools/research/lg1/lg1_pooling.py` (45 of 45 printed values match; `python3 -I tools/research/lg1/lg1_pooling.py`). The owner's rule is that the sexes weigh equally, not by n. No source splits its footprints, distances or strains by sex, so each source's mean is given to each of its subjects; where sexes are known, men and women then carry half each of that part of the pool, and a source that does not report sex keeps its share by n. Where no woman (or no man) of known sex is in the pool the sexes cannot be balanced, and the plain subject-weighted pool (R36a's) is used and said so. The pooled SD keeps the spread between groups.

## 1. What changed

| Parameter | Before | Now | Sources (n, sex, method) |
|---|---|---|---|
| AB footprints, body (`ligament-spec.toml`) | 32.3 / 187.6 mm² (camp2018) | **25.0 / 95.1 mm²** (SD 8.7 / 48.0), sexes weighted equally | camp2018: 10 fresh-frozen, 58.5 y, sex not reported, FARO digitiser; ikezu2020: 44 type-I bundles of 56 embalmed sides, 82 y, **24 M / 20 F** (derived: its Table 2 puts every type-II form in men, 12 sides), MicroScribe; frangiamore2018: 10 fresh-frozen **male**, 54 y, Romer digitiser. Weights 10 / 46.06 / 7.94 of 64. The subject-weighted pool is 24.8 / 94.6 (R36a) |
| AB origin disc, line model (`elbow-spec.toml`) | 32.3 mm² | **25.0 mm²** | as above |
| AB origin distance from the medial epicondyle | 11.7 ± 1.4 mm (camp2018) | **12.3 ± 1.9 mm** | camp2018 (10, sex not reported) and frangiamore2018 (10 M): no woman of known sex, subject-weighted. The builder picks the same surface point (11.2 mm from the atlas landmark) |
| AB stiffness, body target and line model | 72.3 N/mm (miguel2017; terzini2017's 2 × 36.15; Regan 1991 second-hand) | **42.7 N/mm** (2 × 21.35), derived | reynolds2024: 11 fresh-frozen arms of **male** donors (6 pairs, one limb excluded), 46 ± 11 y, distraction to 100 N, optical markers; 98.9 ± 57.6 MPa per specimen × the body's 9.12 mm² ÷ 21.1 mm |
| Calibration window of the bodies | 7–10 % of the free span | **4–7 %** | top below the pooled failure strain (next row) |
| AB failure strain (`failure_strain.medial`) | 0.087 (paletta2006 via looney2026) | **0.082** (0.0818 ± 0.0316, 21) | paletta2006 (10, markers at the greatest valgus moment, sex not reported) and jordan2021thesis (11, tensile failure stretch, abstract; sex and age not in the abstract): subject-weighted. andrews2001 (strain gauge) not pooled |
| Seated PB fan failure strain (derived, R14l's 1.08 ×) | 0.094 | **0.089** | 1.08 × 0.082 |
| PB footprints, body | 18.7 / 10.8 mm² (ikezu2020) | **20.0 / 13.4 mm²** (SD 6.3 / 5.5) | ikezu2020's 28 type-I bundles (sex not separable: type III, 15 sides, is not given by sex), camp2018 (10, not reported), frangiamore2018 (10 M): subject-weighted |
| LUCL ulnar insertion width, body | 14.77 mm (noriego2023) | **12.6 mm** (SD 6.5) | noriego2023 (54 fresh-frozen, 74.6 y, sex not recorded, calliper) and tokunaga2017 (33 formalin-fixed of 35 limbs, **18 M / 17 F**, 60–97 y, wire and CT): only one source has sex and it is balanced; subject-weighted |
| Cartilage register (`cartilage.toml`, `elbow.toml` contact.material, `elbow-spec.toml` note) | loy2018's shoulder 0.32 MPa recorded as the drained value | **schenck1994's elbow 0.8 MPa, ν 0.07** recorded (second-hand via sverrisdottir2019), the short-time regime stated | R40a. **No default changed**: 6 MPa, ν 0.4 stay (kahmann2023) |

Also: `j_real_elbow.csv` gains the Jordan failure-stretch row and `real_elbow.rs` pools the two rows itself; subject records added for `tokunaga2017` and `jordan2021thesis`, and `reynolds2024`'s raised to full (6 male donors, 46 ± 11 y) and `schenck1994`'s to the second-hand method; the three joint labs mark 8.2 % (their constant was a copy of 8.7 %); gap rows 1, 4, 8, 9, 11 and 19 and finding `anterior-bundle-footprints` (superseded) carry notes. `arm.json`, `tissue.json` and the tissue's files are unchanged (`arm_builder` rewrote only the elbow, seated elbow and ligament files), so **the tissue curl is not reached** and was not run.

**Task 3, the window.** Two options were weighed. A like-for-like calibration to reynolds2024 (the body's secant to 100 N) was not chosen as the calibration: on the body's section it puts 100 N at 11.7 % strain, beyond the pooled failure strain, so it would not respect failure either. The window was moved instead, to 4–7 % (R36a section 8, rank 4): it ends 0.37 SD below the pooled mean failure strain and keeps the old width. It starts inside the knee-analogue toe (λ* 1.062), so the matched slope is part toe, part linear (judged). Every factor moves (`ligament-build-report.md`): annular 0.368 → 0.446, AB 2.242 → 1.529, PB 0.747 → 1.604, RCL 1.039 → 2.727, LUCL 0.877 → 1.162. Beyond 7 % the bodies are now stiffer than their springs. The Reynolds-like quantity became a check instead (section 2.3).

## 2. Results (before → after, same machine and setting)

### 2.1 Line model (`real_elbow.rs`, `ligament_solids.rs` lines)

| Test | Measured | Before | After |
|---|---|---|---|
| liu2022mcl, valgus under 2 N·m, 30 / 60 / 90 / 120° | 4.76 ± 1.86 / 3.70 ± 0.95 / 2.52 ± 0.80 / 1.17 ± 0.70° | 2.67 / 2.45 / 2.27 / 1.75° | **3.52 / 3.09 / 2.69 / 1.99°** (−0.67 / −0.64 / +0.21 / +1.17 SD; all within 2 SD, as asserted) |
| Mean over the four (callaway1997, abstract) | 3.6° | 2.29° | 2.82° |
| Varus under 2 N·m | – | −3.79 / −3.61 / −3.25 / −2.95° | −3.82 / −3.68 / −3.33 / −3.07° |
| Largest medial strain, 10–130°, 0 and ±2 N·m | below failure (8.2 ± 3.2 %) | 8.45 %, 97 % of 8.7 % (pass) | **12.3 %, 150 % of 8.2 %: FAIL** (anterior band under valgus near straight) |
| Same to the end of flexion (ignored, "fails") | below failure | fails beyond 137° | fails (122 % of 8.2 %) |
| Joint slope beyond 2 N·m at 90° (lab) | roth2021 2.29 ± 0.57; 2.16 ± 0.88 N·m/° | 2.21 (pass) | **1.59: FAIL** against the first group (−1.23 SD), within the second (−0.65 SD) |
| First 2 N·m at 90° (lab) | huffman2023 0.83 ± 0.38; 0.81 ± 0.30 | 0.88 | 0.74 (pass) |
| Posterior bundle holding 2 kg at 139–140° (lab) | below failure | 8.59 % < 8.7 % (pass) | **8.35 / 8.60 % > 8.2 %: FAIL** |
| Curl (pins of the model's own values) | – | 2,238 steps, 170 N holding, 8.7×, 2.4 / 16.2 mJ | 2,198, 169 N, 8.6×, 2.1 / 15.9 mJ (re-pinned) |

**Sensitivity, not tuning** (`real_elbow.rs`, new ignored `sensitivity_of_the_valgus_laxity_to_the_anterior_bundle_stiffness`; line model, 2 N·m):

| AB stiffness | 30° | 60° | 90° | 120° |
|---|---|---|---|---|
| 17.9 N/mm (mean − 1 SD) | 5.65° | 4.70° | 4.04° | 2.44° |
| **42.7 N/mm (mean)** | **3.52°** | **3.09°** | **2.69°** | **1.99°** |
| 67.6 N/mm (mean + 1 SD) | 2.74° | 2.50° | 2.31° | 1.81° |
| 72.3 N/mm (before) | 2.66° | 2.43° | 2.27° | 1.79° |
| liu2022mcl | 4.76 ± 1.86° | 3.70 ± 0.95° | 2.52 ± 0.80° | 1.17 ± 0.70° |

The measured mean brings 30° and 60° nearer Liu's means and 120° further; at −1 SD 90° and 120° leave Liu's 2 SD.

### 2.2 Bodies and the seated elbow

Bodies: `ligament_solids.rs` (ignored, run on the base's binaries and on this round's, one at a time, 4 threads). Seated: `real_elbow_round5.rs` `solitro_rig_as_a_closed_chain` and `real_elbow_round3.rs` `valgus_rigs_at_90_against_roth_and_solitro` (both ignored, failing before and after, by their own design rows). **Bold**: within one SD of a measured series.

| Test | Measured | Before | After |
|---|---|---|---|
| liu2022mcl, bodies, 2 N·m at 30 / 60 / 90 / 120° | 4.76 ± 1.86 / 3.70 ± 0.95 / 2.52 ± 0.80 / 1.17 ± 0.70° | **5.83 / 3.98 / 1.94 / 0.60°** | **5.47 / 3.88 / 2.01 / 0.60°** |
| roth2021 held valgus at 90°, torque at 5°, intact: lines / bodies | 6.23 ± 1.30; 7.11 ± 3.15 N·m | 8.77 / **6.45** | **5.70 / 6.52** (the lines now inside) |
| roth2021 slope through rest, intact: lines / bodies | 2.29 ± 0.57; 2.16 ± 0.88 N·m/° | 1.50 / 1.21 | 0.99 / 1.21 (both fail, the lines further) |
| roth2021 after AB release, torque at 5°: bodies | 1.90 ± 0.54; 3.31 ± 1.82 N·m | **1.64** | **2.12** |
| solitro2021 stiffness 0.5–5 N·m, intact: lines / bodies | 1.52 ± 0.51 N·m/° | 2.10 / **1.17** | **1.45 / 1.20** (the lines now inside) |
| solitro2021 AB cut: bodies | 1.26 ± 0.32 | 0.17 | 0.32 (fails) |
| huffman2023 AB strain at 5 N·m: lines / bodies | 8.1 ± 5.7; 6.4 ± 3.9 % | **8.2 / 8.1** | **12.3 / 10.5** (inside the first group's SD; 1.5 and 1.05 SD above the second) |
| Seated, Solitro rig, height held, intact slope (light / heavy) | 1.52 ± 0.51 N·m/° | 1.79 / 1.86 | **1.48 / 1.52** |
| Seated, Solitro rig, AB cut (light / heavy) | 0.94–1.58 | 0.69 / 0.94 | 0.69 / 0.94 (unchanged: no anterior bundle) |
| Seated, Roth rig, slides free, intact secant to 5° | 1.25–1.42 N·m/° | 1.37 (pass) | **1.13: FAIL** |
| Seated, Roth rig, all held, intact secant | 1.25–1.42 | 2.41 | 2.04 (fails, nearer) |
| Seated, Solitro (round 3 rig, flexion held), intact / AB cut | 1.52 ± 0.51 / 0.94–1.58 | 1.81 / 1.00 | **1.50** / 1.00 |

The bodies hardly move at the four Liu angles (−0.36 to +0.07°): their anterior bundle is matched to 42.7 N/mm over 4–7 %, where before it was matched to 72.3 N/mm over 7–10 %, and the two choices give similar tangents in the strains the valgus tests reach. The line model, whose spring is linear past 6 % with no window, moves by the full ratio. Two ignored body runs that this round's footprints and factors also reach were not re-run for want of time: the lateral varus tests (`intact_varus_under_small_loads_against_wilps_and_arrigoni`, `varus_opening_…_kwak`, `gravity_varus_…`) and `radial_head_translation_on_the_ulna_against_biewener`, all of which failed or were far off before (M-B); the RCL's factor rose 2.6× and the LUCL's 1.3× with the window, so their numbers will move (to be run in the next ligament round).

### 2.3 The body against reynolds2024 like for like (new test)

`ligament_solids.rs` `the_anterior_bundle_body_under_100_n_against_reynolds` pulls the AB body from its stress-free state along its footprint line to 100 N and reads stress (100 N over the middle section) over the free span's strain, Reynolds' quantity. **93.8 MPa against 98.9 ± 57.6 MPa: passes (−0.09 SD).** It is not independent: the target was derived from the same study on this section, so it shows that the 4–7 % calibration carries the derived target to Reynolds' own quantity. 100 N falls at **11.7 %** strain (2.11 mm of an 18.1 mm span), beyond the pooled failure strain; the secant to 100 N is 47.4 N/mm.

## 3. What the numbers say (judgement)

- **The measured mean makes the strain checks fail, and they were fault passes.** At the second-hand 72.3 N/mm the line model's anterior band reached 97 % of the old 8.7 % mark under 2 N·m; at the measured 42.7 N/mm it reaches 150 % of the pooled 8.2 %. Huffman's cadavers reach 8.1 ± 5.7 % only at 5 N·m. Both cannot be right with a 9.12 mm² bundle: reynolds2024's modulus puts 100 N at 11 % strain on that section, and the pooled failure load over the pooled failure strain implies a secant of 263 N/mm to failure. The likeliest fault is the derived stiffness's section (reynolds2024 measured its sections and did not print them; 100 N at 5 % would need 20 mm²; `potau2026`'s calliper thickness of the excised fresh bundle, 3.3 mm, on the same 4.8 mm width gives 15.8 mm² and 100 N at 6.4 %; derived). That is a data request, not a reason to tune: **Reynolds' sections** would settle it.
- **Four measured checks that passed now fail, and they were fault passes** in the brief's sense (they passed on a second-hand, above-mean stiffness): the line elbow's medial strain (150 % of failure), the lab's Roth slope beyond 2 N·m (1.59 N·m/°, −1.23 SD), the lab's posterior bundle holding 2 kg at 139–140° (8.35–8.60 % against the pooled 8.2 %; this one moves with the pooled failure strain, not the stiffness), and the seated Roth rig's intact secant with the slides free (1.37 → 1.13 against 1.25–1.42). They are reported as failures; nothing was loosened.
- **Several measured comparisons moved toward measurement**: the line model's Liu laxity at 30° and 60° (away at 120°), its Roth torque at 5° (8.77 → 5.70 N·m, now inside one SD), its Solitro stiffness (2.10 → 1.45, inside), and the seated Solitro intact slopes (1.79–1.86 → 1.48–1.52, onto the mean 1.52 ± 0.51). The bodies barely move (section 2.2).
- **The window** no longer matches bodies at strains the ligament does not survive, but it now lies partly in a knee toe; the elbow's own toe is still the missing piece (gap 8).

## 4. The other R36a gaps

| Gap | Done here | Left, and why |
|---|---|---|
| 1 (stiffness, failure) | AB stiffness measured mean; failure strain pooled; Jordan's and Regan's failure loads recorded as candidates (the model uses no failure load) | Lateral ligaments: no measurement (R36a); reynolds2024's sections (request) |
| 3 (in situ strain) | – | No open data: `kwak2023`, `hatta2020`, `wigton2020` closed (data requests) |
| 4 (lateral footprints) | LUCL insertion width pooled; on-axis origin now cites `tokunaga2017` (gap note) | The crest window (abstract); the builder's lateral-epicondyle-to-capitellum vector to reconcile `bernholt2020` with `tokunaga2017` (a print, not a value) |
| 8 (toe, matrix) | Window below failure | λ* and the toe wait for the Jordan thesis (browser-blocked; owner) |
| 11 (PB footprint) | PB footprints pooled | The builder check of the placed PB ulnar centre against frangiamore2018's distances (R36a's −0.65 and −0.76 SD already pass by hand); the PB origin's proximal–distal direction against frangiamore2018 (3.9 mm, frame unknown) |
| 13 (annular, radio-ulnar cartilage) | – | Leads only (R36a) |
| 14 (capsule) | – | One closed human lead (`kaltsas1983`); unchanged |
| 19 (AB origin and footprints) | Origin distance and footprints pooled; finding superseded | The origin's lateral offset (−2.06 SD) needs the digitiser frame first (R36a) |

## 5. Checks

- **Workspace tests** (`cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast`, after merging `feature/accurate-arm-baseline` at `ba6d366f`, H2n and NV4 included): **1,508 passed, 36 failed, 129 ignored.** 33 are the base's, as H2n lists them by name (`atlas_arm` ×3, `atlas_forearm` ×7, `atlas_shoulder`, `carpus_round4`, `carpus_round5`, `carpus_round6` ×2, `flexor_sharing` ×4, `grasp` ×2, `hand_h2`, `hand_h2_grip` ×5, `joint_round20` ×2, `nerves` ×2, `biomech_labs::arm_catchup`, `kenoma_desktop::headless`, environmental). **Three are this round's, all comparisons with measurement, none loosened:** `real_elbow::ligament_strains_follow_the_published_pattern_and_stay_below_failure` (150 % of the pooled failure strain), `biomech_labs::joints::valgus_stiffness_of_the_joint_lies_within_the_measured_spread` (Roth, 1.59 N·m/°), `biomech_labs::joints::the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured` (the posterior bundle at 139–140°, 8.35–8.60 % against 8.2 %). The fourth new failure, the seated Roth rig's slides-free secant, is in an ignored test (`real_elbow_round3::valgus_rigs_at_90_against_roth_and_solitro`) that failed before on other rows. The ignored count is one more than the base's: the new sensitivity test.
- **Ignored elbow runs**, base and after, one at a time: `ligament_solids` Liu and valgus at 90°; `real_elbow_round5` Solitro; `real_elbow_round3` rigs; `real_elbow`'s end-of-flexion test (fails before and after) and the new sensitivity (passes).
- `cargo clippy --profile measure --features biomech/parallel -p biomech_arm -p biomech_labs -p arm_builder --all-targets -- -D warnings`: clean. `rustfmt` on the changed Rust files: clean.
- `arm_builder --check` (measure binary): passes, before and after the merge. `--volume --check` not run: nothing it reads changed.
- `python3 tools/book/sources.py check`: 2,507 sources ok (after the merge). `python3 -I tools/research/lg1/lg1_pooling.py`: 45 of 45.
- `./book/build.sh` (the WebAssembly built in the main checkout's `target/` to keep this worktree to one profile): built. `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- **Last merge** (`1bf7a6d8`: H2o's hand intrinsics, `arm.json` and `spec.toml` only): `arm_builder --check` passes; `sources.py check` 2,510 ok; `real_elbow`, `ligament_solids` and `biomech_labs::joints` re-run: the same three failures and every pin (the curl's included) holds. The workspace was not run again on it.
- Proofs: not touched.
- **Disk:** the measure profile only in this worktree; the shared disk stayed between 48 and 74 GB free.

## 6. For the lead

1. **The derived stiffness and the failure checks disagree** (section 3). Should the next ligament round ask for reynolds2024's sections (the authors), and in the meantime keep 42.7 N/mm with the four failures recorded, as the brief's rule requires? Nothing was tuned.
2. **The window** sits half in the knee toe. Is a body test of peak fibre strain in the laxity runs against the pooled 8.18 % (R36a rank 4, a report) wanted before the Jordan thesis is read?

## Files

- Model: `models/arm/ligament-spec.toml`, `elbow-spec.toml`, regenerated `ligaments.json`, `elbow.json`, `elbow-seated.json` and their reports.
- Register: `models/arm/register/ligament.toml`, `elbow.toml`, `cartilage.toml`, `gaps.toml`.
- Data: `reference/measurements/j_real_elbow.csv`; subject records in `reference/measurements/subjects/` (`elbow-ligament-geometry.toml`, `elbow-material-and-validation.toml`, `joints-reference.toml`).
- Tests: `crates/biomech_arm/tests/real_elbow.rs`, `ligament_solids.rs`; `crates/biomech_labs/tests/joints.rs`; labs `crates/biomech_labs/src/labs/joints/{joint_balance,ligament_bundles,real_elbow}.rs`.
- Book: `book/src/joints/ligaments-3d.md`, `real-elbow.md`, `balance.md`, `contact.md`.
- Script: `tools/research/lg1/lg1_pooling.py`.
- No new registry source: every id cited was registered by R36a, R40a or earlier.
