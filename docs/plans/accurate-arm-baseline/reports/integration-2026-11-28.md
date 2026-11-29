# Integration lane I1: the merged model's authoritative state (2026-11-28)

Lane: integration I1. Branch `worktree-agent-ab5e7814946e968b4`, fast-forwarded from `main` to `feature/accurate-arm-baseline` at `26fc146d` (after neurovascular round 2, P20, ST1, own-mesh stage 2, carpus round 4, H2g, R26b, joint round 19, the B1–B3 and W1–W5 book lanes and R40a). Before handing back it merged the branch again at `64dbd230` (publish preparation, R36a, R37a, R38a, R39a, R41a). Machine: CPU power limit 45 W; load 20 to 21 from the other lanes throughout. Wall times are given for the record only. No helper was used.

## 1. Summary

- **The count.** On `26fc146d`, the workspace tests (measure profile, `biomech/parallel`, `--no-fail-fast`, everything not ignored, the desktop crate's headless tests included) gave **1,466 passed, 24 failed, 122 ignored**.
- **What failed.**
  - **11 are comparisons with measurement**, left failing (a).
  - **2 compare the model with another form of itself**, left failing.
  - **11 were chapter-number tests or pinned quotes of the model**: 10 moved by two merged rounds, and one broken by a book lane's rewording. All 11 were re-measured, re-pinned with comments naming the change, and their chapters were brought up to date (b, c). They pass.
- **What fails now: 13 tests**, 11 against measurement and 2 against the model itself. The book pass's 12, less the index abduction that H2g made pass, plus carpus round 4's ECU test and neurovascular round 2's Mihata assertion, give the same 13.
- **No real bug from a merge was found (d).** The generated files match the builder (`arm_builder --check` and `--volume --check` pass), so nothing was regenerated. Own-mesh stage 2's byte-for-byte rerun passes: `bone_shape -- . --check`, "all 7 files identical".
- **Known small items: done.**
  - The printed pressure sign in `tissue_channel_walls.rs` is fixed, and the measurement re-run.
  - The header of `arm_vessels.rs` is corrected. The brief names it under `biomech_arm`; it lives in `crates/biomech_labs/tests/`.
  - `book/src/accuracy/disagreements.md` carries the count.

## 2. Checks on the merged base (`26fc146d`)

| Check | Result |
|---|---|
| `cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast` | 1,466 passed, 24 failed, 122 ignored (155 test binaries; about 38 min with the build) |
| `cargo run --profile measure -p arm_builder -- --check` | passes |
| `cargo run --profile measure -p arm_builder -- --volume --check` | passes |
| `cargo run --profile measure -p bone_shape --bin bone_shape -- . --check` | **all 7 files identical** (7 min 41 s; humerus 266 s, ulna 101 s, radius 85 s at 45 W). Stage 2's reproducibility is confirmed. |
| `cargo clippy --profile measure --features biomech/parallel --workspace --all-targets -- -D warnings` | clean (after this lane's edits) |
| `python3 tools/book/sources.py check` | 2,342 sources ok |
| `./book/build.sh` | built (after the re-pins) |
| `node tools/labcheck/labcheck.mjs` | 112 laboratories, 0 failed |
| `proofs/check.sh` | see section 6 |

Note on running: `cargo measure` fails in a worktree under the main checkout. Cargo merges the alias from both `.cargo/config.toml` files, so `--profile` is given twice. The explicit command above is equivalent.

## 3. The failures, by category

### (a) Comparisons with measurement: 11, left failing

Each reads as its round reported it. Where a value moved, the new one is given.

| Region | Test | Model | Measured |
|---|---|---|---|
| Wrist | `atlas_forearm` `wrist_strength_compared_with_measurements` | ulnar deviation 7.0 N·m, −1.13 SD | 9.5 (2.2), `delp1996` |
| Wrist | `atlas_forearm` `wrist_strength_compared_with_every_isometric_study_of_men` | extension −1.79 SD, flexion +1.13 SD | the registry's studies |
| Wrist | `atlas_forearm` `wrist_strength_compared_with_each_man_of_holzbaur_2007` | flexion 0.83 of the men | `holzbaur2007mom` |
| Wrist | `atlas_forearm` `fibre_lengths_stay_within_reach_over_the_ranges_of_motion` | FCR 0.381, PL 0.372 | ≥ 0.40, `burkholder2001` |
| Wrist | `carpus_round4` `ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996` | 20.3 / 19.6 / 17.1 mm (−0.2 / −2.1 / −2.8 SD) | 21 / 28 / 28.2, `loren1996` |
| Shoulder | `atlas_shoulder` `shoulder_fibre_lengths_over_the_ranges_of_motion` | supraspinatus 0.38 | ≥ 0.40 |
| Elbow (option) | `real_elbow_round19` `the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest` | **2.69 N·m/rad about 72.9°** (2.66 at 72.8° in joint round 19), +4.3 SD | 0.96 ± 0.40, `wiegner1986` |
| Hand (default) | `grasp` `a_held_weight_needs_a_squeeze_the_finger_flexors_make` | 3.94 N per N | 1.5–3.9, R18e (`kursa2005`) |
| Hand (staged) | `hand_h2` `the_index_fingertips_largest_forces_lie_within_the_measured_spread` | palmar 38.8 N (+2.7), medial 2.2 (−2.7), dorsal 4.1 (−2.3) | `valerocuevas1998` |
| Hand (staged) | `hand_h2_grip` `pinch_between_the_thumb_and_the_index_against_the_norms` | tip 0.27, palmar 0.47, key 0.00 kg | `massywestropp2023` |
| Nerves | `nerves` `ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion` | +6.30 % (bed opened) | 9.3 ± 2.6 %, `mihata2025` |

### Comparisons with the model itself: 2, left failing

- `tissue_muscles` `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`: the triceps body pulls 1.008 times its line at 60° (0.872 at 11.9°), above the test's 1.0.
- `grasp` `the_arm_curls_two_kilograms_held_by_friction`: with the weight welded, the flexors carry 34.5 to 38.7 N, above the grip law's least.

### (b) and (c) Chapter-number tests and pinned quotes: 11, re-pinned

Every number below is the merged model's own output, re-measured in this lane. Ten were moved by changes that merged after the book pass's re-pins at `32d4e8f1`.

- **Carpus round 4** (`e4ee4249`) held extensor carpi ulnaris in its groove on the ulnar head. ECU crosses the elbow (its lever at 90° went from 3.9 to 4.2 mm) and the wrist. So every elbow torque that sums the forearm's muscles moved by a few hundredths of a N·m, and so did the wrist's extension.
  - Hand round H2g's `arm.json` changes touch only the thumb's paths (thenar heads, FPL across the CMC). No failing number involves the thumb.
- **Soft-tissue round ST1** set `LOOSE_TISSUE_SHEAR_STIFFNESS` from R13c's 1e6 to R14i's 2e6 Pa/m. The sliding-strips lab reads that constant. ST1's own report flagged the failure as a book-pass item.

| Test | Category | Old → new | Chapter |
|---|---|---|---|
| `biomech_arm` `real_elbow` `the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` | (b) the chapter's quotes, pinned in the test | 8.593/8.684 → 8.595/8.686 J; 884/2074 → 883/2097 steps; 1.17 → 1.16 mm; 471/417/65 → 472/418/66 N; 24.0 → 24.1; 7.975 → 7.977 J; 27.2 → 27.1 mJ | `joints/real-elbow.md` |
| `biomech_labs` `joints` `the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured` | (c) | holding 261.2/321.3/316.0 → 261.3/322.7/317.1 N | `joints/real-elbow.md` (323, 317 N) |
| `biomech_labs` `arm` `weight_curl_gives_the_numbers_its_chapter_quotes` | (c) | stretch −2.64 → −2.63 J (twice); brachialis at 110° 0.20 → 0.19 | `muscle/whole-arm-1d.md` |
| `biomech_labs` `arm_catchup` `beside_the_bodies_reproduces_the_worked_example` | (c) | lines 12.5 → 12.6 N·m (12.553) | `solving/line-and-tissue.md` |
| `biomech_labs` `arm_part` `joint_levers_reproduces_the_worked_example` | (c) | 83.34 → 83.40 N·m | `arm/anatomy.md` |
| `arm_part` `joint_levers_steps_read_as_the_chapter_says` | (c) | ECU −12.47 → −12.36, −4.555 → −5.783, −6.849 → −6.483 mm | `arm/anatomy.md`, `muscle/whole-arm-1d.md` |
| `arm_part` `fit_to_person_reproduces_the_worked_example` | (c) | 68.19 → 68.24, 76.32 → 76.38, 0.976 → 0.977, 35.56 → 35.55; by hand 76.47 → 76.53, 39.88 → 39.87 | `arm/scaling.md` |
| `arm_part` `fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold` | (c) | wrist-back column 0.62/0.79/0.58/0.91/0.80/0.74 → 0.63/0.80/0.59/0.92/0.82/0.75 | `arm/scaling.md` |
| `arm_part` `fit_to_person_steps_read_as_the_chapter_says` | (c) | 76.32 → 76.38, 77.50 → 77.56, 1.302 → 1.303, 1.104 → 1.105, 0.976 → 0.977 | `arm/scaling.md` |
| `biomech_labs` `interfaces` `the_strips_reproduce_the_worked_example` | (c) | 0.3001 → 0.2282 mm | `interfaces/interface-laws.md` (k_t's derivation, the worked slip 0.07 → 0.03 mm, steps 3 and 4) |
| `biomech_labs` `joints_ct_fit` `the_chapter_quotes_the_fit_and_the_built_model` | (c), wording | the number (4.65°) unchanged. The book lane's `58f4c1f8` reworded the sentence, and the test now quotes it. | `joints/fitting-to-ct.md` (unchanged) |

How the values were collected: the `arm_part`, `arm_catchup` and `joints` tests stop at their first mismatch. They were run once with their assertions turned into prints, a temporary edit that was reverted and is not committed, so every stale value was read in one run. The strips lab's readouts were printed by a scratch test, also deleted. Every re-pinned test was then run, and all pass (section 5). The full list, old → new, is in `book-pass-numbers.md`, "From integration lane I1", with what was left unmeasured.

### (d) Real bugs from a merge: none found

The generated files are current. The R26b pronator teres (6.0 cm) is in `arm.json`. Its 60° holding force now reads 322.65 N, close to the pre-R26b 322.7 N; that is a coincidence of carpus round 4's shift, not a lost merge. No test failed for a reason other than those above.

## 4. The known small items

- **`crates/biomech/tests/tissue_channel_walls.rs`.** With the channel's wall pressed, the exact pressure is now `−p a²/(b² − a²)`. Before, it was `+p a²/(b² − a²)` (R34a section 1). The comment explains the sign and dates the fix. The assertions are unchanged; they use the free wall's totals.
  - The measurement was re-run (`measure_the_traction_on_a_channels_wall_as_the_cubes_shrink`, 21 s). With the wall pressed, the outside's pressure-part error (default patch recovery) is now 0.044–0.074 tied and 0.002–0.086 untied, falling with the cubes when untied. Before, it sat at the 0.181–0.185 that R34a derived as the sign slip, 2A/p = 0.186.
  - The totals, and the outside-pressed rows the chapter quotes (tied 0.357, free 0.146 on 0.75 mm), are unchanged. The test still passes.
- **`crates/biomech_labs/tests/arm_vessels.rs`.** The header now says that the section "The veins in the tissue" quotes tissue-run numbers, which this test does not check. It names the measurements that print them: the ignored tests in `biomech_arm/tests/veins.rs` and `biomech/tests/tissue_channel_walls.rs`.
- **The generated files** match `arm_builder --check` and `--volume --check`. Nothing was regenerated.
- **The curl** (`elbow-curl.kenrun`) was not re-recorded, as the brief asks.

## 5. After merging `64dbd230`

The merge changed no crate source:
- the publish preparation moved Andreassen's wrist meshes and transformation matrices, and BodyParts3D's documents, out of git;
- the research rounds R36a–R41a added reports, registry entries and scripts;
- `book.toml` and `build.sh` changed.

No code reads the removed files. `digit_joints_h2.json` and the manifests stay, and the bone-strain hashes are of the atlas files, which are unchanged. This lane added no scan, mesh or third-party data file.

## 6. Checks after the merge (`3875d428`)

- **The re-pinned tests pass:**
  - `biomech_labs`: `arm`, `arm_catchup`, `arm_part`, `interfaces`, `joints`, `joints_ct_fit` and `arm_vessels`;
  - `biomech_arm`: `real_elbow`;
  - `biomech`: `tissue_channel_walls`.
- **The tests that read Andreassen's derived files** were run too. `carpus_round2` passes. `hand_h2` fails only T-F2, the measured comparison in section 3.
- **The whole workspace was not re-run**, since the merge changed no crate source and no file a test reads.
- `arm_builder --check` and `--volume --check` pass.
- `sources.py check`: 2,425 sources ok.
- `./book/build.sh` builds.
- `labcheck`: 112 laboratories, 0 failed.
- `proofs/check.sh`: **OK**, 134 theorems checked (a clean build; no `sorry`, `admit` or added axiom; 134 Rust tests registered). It took 7 min 40 s, mostly fetching mathlib's prebuilt objects into this worktree.

## 7. Sources

No new sources. The interface-laws chapter now cites `osamura2007`, which is already registered, beside `iatridis2003` and `bernabei2016`, for k_t's derivation. The MR-elastography slip bound is R14i's own derivation; `hojo2024` and `hojo2026` are not in the registry, so the chapter describes the bound without a link.

## 8. Files changed

- Tests:
  - `crates/biomech/tests/tissue_channel_walls.rs`
  - `crates/biomech_arm/tests/real_elbow.rs`
  - `crates/biomech_labs/tests/{arm,arm_catchup,arm_part,arm_vessels,interfaces,joints,joints_ct_fit}.rs`
- Chapters: `book/src/arm/{anatomy,scaling}.md`, `book/src/muscle/whole-arm-1d.md`, `book/src/solving/line-and-tissue.md`, `book/src/joints/real-elbow.md`, `book/src/interfaces/interface-laws.md`, `book/src/accuracy/disagreements.md`
- Plans: `book-pass-numbers.md` ("From integration lane I1"), `execution-ledger.md`, `complete-arm-roadmap.md`

## 9. Open items

- **Not re-measured** (`book-pass-numbers.md` lists them):
  - in `real-elbow.md`, the welded-hand peak (443 N) and the lab's 247–364 N range;
  - in `scaling.md`, the 0.87 and 0.72 with co-contraction.
- **The 122 ignored tests were not run.** Their failures on the disagreements page are as their rounds report them.
- **`cargo fmt --check` reports diffs** in files this lane did not edit, such as `arm_builder/src/elbow/seating.rs`. They were left alone.
