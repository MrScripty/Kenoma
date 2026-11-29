# Quote lane Q1: the laboratories' chapter quotes re-pinned after passive round M1

Written on 2026-11-29 by the quote lane Q1, on branch `worktree-agent-a377b1ed81afb7154`, from `feature/accurate-arm-baseline` at `aabbb6aa` (passive round M1, neurovascular round 3, tissue round 20, book lane W6 and R43a merged). No helper. Every build and run used the main checkout's shared `target/` (release only), `nice -n 10`, `-j 4`, `CARGO_INCREMENTAL=0`.

**Power.** 45 W throughout. No wall times are compared.

**Labels.** Every number here is the model's own output, read from a laboratory's readouts or a test's print, unless it is marked **measured** (a published measurement) or **derived** (this lane's arithmetic on those numbers). All new numbers and the test that pins each are in `book-pass-numbers.md`, section "Q1".

## Summary

1. **All of `biomech_labs` passes except one test, and that one is a measured miss.** The first run (on `aabbb6aa`) had 12 failing tests in five files. All 12 pinned the model's own output. Each was re-measured and re-pinned with a comment naming M1, and its chapter was rewritten to match.
2. **A measured miss had been hidden.** `arm_catchup`'s `grip_strength_against_measurement_and_the_flexed_wrist` checked the chapter's 412 N before it checked the grip with the wrist bent, and the stale quote stopped it there. With the quotes moved to a test of their own (`grip_strength_as_the_grasp_chapter_quotes_it`), the measured check fails:
   - the model squeezes 406 N at its strongest (wrist bent back 80°) and 332 N with the wrist bent 40° toward the palm, 18 % less (derived);
   - men lost 27 % (**measured**, O'Driscoll et al. 1992 via `mcfarland2023`), and the test's window is 20 to 30 %;
   - before M1 the model lost 20 % (412 and 328 N), on the window's edge.
   - The window was not loosened. The miss is now in `accuracy/disagreements.md` (a new entry and the counts) and `arm/limits.md` (group 6). Its cause is not traced.
3. **Prose that changed meaning was rewritten.** The main cases:
   - **The weight curl's energy account.** The stretched fibres now give back 0.36 J, not 2.63 J. The fibres do more work than the height gained (10.88 against 10.54 J), and holding the weight at 20° takes brachialis 0.19, not 0.04.
   - **The scaling chapter.** The model now errs the same way for all five men in three of six columns, not four (it straightens M3's elbow 2 % harder than he did). It bends M1's elbow 2.5 % harder than M1, where it was "almost exactly as hard". One man's dot, not two, lies above the model's point.
   - **The whole arm.** At 30° of elbow bend the biceps' force falls to two thirds, not "about the same", so both fibre length and leverage now count.
   - **The real elbow.** The holding force now peaks at 40°, not near the straight elbow, and is seven to fourteen times the weight, not twelve to twenty.
4. **W6's dated notes are gone.** The six "awaiting re-measurement" or "not re-read" notes on stale quotes were removed (whole-arm worked example, elbow-strength steps, weight curl, joint levers, scaling, the real elbow's holding forces). So was the "not re-read" on the wrist extensors' activations. Each value is now current and pinned.
5. **Quotes newly pinned.** Several quotes the chapters printed had no test, and some were stale. They now have tests:
   - `arm.rs`: two new tests, `whole_arm_worked_example_and_steps_read_as_the_chapter_says` and `elbow_strength_steps_read_as_the_chapter_says`;
   - the remeshing steps 2, 4 and 5;
   - beside-the-bodies at 20° and its three moment arms (the chapter printed 17.8 mm, the model gives 17.7);
   - the scaling chapter's pulling-down band;
   - the brachialis activation at 20° in the weight curl;
   - the radial wrist extensors' activations in `atlas_shoulder`.

## 1. The failures, one by one

The first run is `cargo test --release -p biomech_labs --no-fail-fast`, on `aabbb6aa`. Every one of these tests pins the model's own output.

| Test | What it pinned | Before → now | Chapter |
|---|---|---|---|
| `arm::weight_curl_gives_the_numbers_its_chapter_quotes` | the weight-curl lab's 23 readings; the assertion that biceps long never reaches the ceiling at 8.5 kg (it now does, for 0.16 s) | fibre work 8.61 → 10.88 J, stretch −2.63 → −0.36 J, … (all in `book-pass-numbers.md`) | `muscle/whole-arm-1d.md` |
| `arm_catchup::grip_strength_against_measurement_and_the_flexed_wrist` | the quotes 412 and 328 N | 406 and 332 N | `arm/grasp.md` |
| `arm_catchup::beside_the_bodies_reproduces_the_worked_example` | bodies and lines at 110° and 20° | 51.7 → 54.8, 12.6 → 12.4, 2.4 → 2.3 N·m | `solving/line-and-tissue.md` |
| `arm_part::joint_levers_reproduces_the_worked_example` | four rows and both sides | biceps long 323.8 → 352.7 N, 14.76 → 16.07 N·m; sides 83.40 / −40.00 → 83.37 / −38.30 | `arm/anatomy.md` |
| `arm_part::joint_levers_compares_elbow_peaks_with_murray_2002`, `joint_levers_lays_its_chart_out_for_a_phone` | the bar label | "45.6 mm, 14.76 N·m" → "45.6 mm, 16.07 N·m" | `arm/anatomy.md` |
| `arm_part::the_tendons_and_forces_the_anatomy_chapter_singles_out` | the medial triceps tendon | 0.0237 → 0.0203 m (the chapter already said 20.3 mm) | `arm/anatomy.md` |
| `arm_part::fit_to_person_reproduces_the_worked_example` | M1's worked example | 68.24 → 71.61 N·m own size; 0.977 → 1.025 | `arm/scaling.md` |
| `arm_part::fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold` | the chapter's two tables, read from the chapter | every row re-read | `arm/scaling.md` |
| `arm_part::fit_to_person_steps_read_as_the_chapter_says` | bands, counts, M4 / F5, the second rule | 0.54–0.87 → 0.55–0.90; bending above 1 for 3 → 4 men, straightening 0 → 1 | `arm/scaling.md` |
| `interfaces_remesh::the_laboratory_reproduces_the_chapter` | the remeshed biceps | 2,320 → 2,360 triangles; longest edge 9.04 → 6.38 mm; … | `interfaces/remeshing.md` |
| `joints::the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured` | holding 2 kg at 110°, 60°, 25°, the range, the posterior bundle at 140° | 261.3 / 322.7 / 317.1 → 169.8 / 259.7 / 234.4 N; 246.7–363.9 → 144.6–272.9 N; 8.49 → 8.59 % | `joints/real-elbow.md` |

- **The measured checks in these tests are unchanged, and all of them still pass.** They are:
  - the real elbow's valgus opening within 2 SD;
  - the grip's strongest squeeze within one SD of 402 N;
  - murray2002's nine peaks inside their ranges;
  - the weight curl's 8.5 kg move, completed in 1 s.
- **A judged ratio, re-pinned with its comment.** The real elbow's "more than twelve and less than twenty times the weight" compares the model with itself, not with a measurement. It was re-pinned as "seven to fourteen".
- **The remeshed surface** moved with M1's re-derived line-muscle lengths and tissue round 20's rebuilt `tissue.json`. M1 read 2,346 triangles; T20 and this lane read 2,360. The atlas surface itself barely moved: 48.23 → 48.22 mm and 53.0 → 53.1 % under 10°.

## 2. Chapter-number tests in other crates

`grep -l 'assert_quotes\|quoted(' crates/*/tests` finds only `biomech_arm/tests/atlas_shoulder.rs` outside `biomech_labs`.
- I ran it in full: 28 passed and 1 failed. The failure is `shoulder_fibre_lengths_over_the_ranges_of_motion` (supraspinatus 0.38 of optimal). That is a known failure against measurement, unchanged.
- Its chapter quotes (the held kilogram) were re-pinned by M1 and pass.
- I added one assertion there: the radial wrist extensors' largest activations, 0.19 and 0.12. The chapter had printed 0.13 to 0.15 with a "not re-read" note. The test passes on its own.

## 3. Checks

- **`cargo test --release -p biomech_labs --no-fail-fast`:** 29 test binaries pass. `arm_catchup` fails one test, the measured grip miss above.
- **`cargo test --release -p biomech_arm --test atlas_shoulder`:** run before the added assertion, 28 passed and 1 failed (the known supraspinatus test). The test I changed was then run on its own and passes.
- **`cargo clippy --release -p biomech_labs -p biomech_arm --all-targets -- -D warnings`:** clean. `cargo fmt` was applied to both crates.
- **`python3 tools/book/sources.py check`:** 2,465 sources ok.
- **The book.** `./book/build.sh` hard-codes `target/wasm32-unknown-unknown/…` for `wasm-bindgen` and `target/book` for mdBook. With the shared `CARGO_TARGET_DIR` and no `target/` of this lane's own, its WebAssembly build succeeded but its `wasm-bindgen` step could not find the file. The script's remaining steps were then run by hand, in order:
  - `wasm-bindgen` on the shared target's `biomech_wasm.wasm`;
  - `wasm_notices.py` (46 crates);
  - the vendor copy;
  - `sources.py render` and `check`;
  - `mdbook build book -d /tmp/q1-book-site` (built; only mdbook-katex's version note).
- **`node tools/labcheck/labcheck.mjs --site /tmp/q1-book-site --out /tmp/q1-labcheck`:** 112 laboratories checked, 0 failed.
- **Not run:** the full workspace tests (the brief allowed skipping them).
- **Not run:** `arm_builder --check` and `proofs/check.sh`. No model file, builder input or proof was touched.

## 4. Files changed

- **Tests:**
  - `crates/biomech_labs/tests/arm.rs`: the weight-curl re-pins; the ceiling assertion is now a pinned quote; two new tests;
  - `crates/biomech_labs/tests/arm_catchup.rs`: the grip test split in two; beside-the-bodies;
  - `crates/biomech_labs/tests/arm_part.rs`, `crates/biomech_labs/tests/interfaces_remesh.rs`, `crates/biomech_labs/tests/joints.rs`;
  - `crates/biomech_arm/tests/atlas_shoulder.rs`.
- **Chapters:** `book/src/muscle/whole-arm-1d.md`, `book/src/arm/anatomy.md`, `book/src/arm/scaling.md`, `book/src/arm/grasp.md`, `book/src/arm/limits.md`, `book/src/solving/line-and-tissue.md`, `book/src/joints/real-elbow.md`, `book/src/interfaces/remeshing.md`, `book/src/accuracy/disagreements.md`.
- **Plans:** `book-pass-numbers.md` ("Q1"), `execution-ledger.md`, `complete-arm-roadmap.md` (a Q1 line and its lesson).

No new sources.

## 5. labcheck

112 laboratories checked, 0 failed (headless Chrome, on the book built above).

## 6. For the lead

- **The count in `accuracy/disagreements.md`** is still T20's run on `4f2c6b0f`. It now says the bent-wrist grip is a twentieth failure against measurement, found since then. A full count on the merged model would replace it.
- **The bent-wrist grip has no cause traced.** On the softer passive curve the strongest squeeze fell by 6 N and the bent wrist's rose by 4 N. Which muscles' passive pull moved them was not looked at. It is a question for a hand or passive lane, not for this one.
- **`book/build.sh` cannot run with a shared `CARGO_TARGET_DIR`** while a worktree has no `target/` of its own. It could read `${CARGO_TARGET_DIR:-target}` for the WebAssembly path. It was not changed here, since the brief did not ask for it.
