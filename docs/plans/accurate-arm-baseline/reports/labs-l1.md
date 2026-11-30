# Lane L1: the laboratories brought to the like-for-like strength tests

Written on 2026-11-29 by the laboratory lane L1, on branch `worktree-agent-a613922988164f25f`, from `feature/accurate-arm-baseline` at `86778790` (lane LS1 merged). No helper was used.

**Labels.** *Model*: a laboratory's or a test's output on the committed model (joint round 15's carpal seat, the pisiform riding on the proximal row), measure profile. *Measured*: a committed table's value. *Derived*: arithmetic on those. *Judged*: a reading no source states.

**Power.** 45 W throughout. No solver cost or wall time is compared.

## Summary

| Task | Result |
|---|---|
| 1. Elbow-strength lab, like for like | Done. The lab plots `biomech_arm::strength::strength_less_relaxed` with `Protocol::Elbow`, the function and protocol of `atlas_arm::elbow_strength_compared_with_frey_law_2012`, and shows the relaxed moment as its own readout. Its curve is now the measured test's curve: 90° 68.81 N·m (+0.68 SD), 15° 27.86 N·m (−2.11 SD, the test's failure), relaxed moment +1.10 N·m at 15°, −0.01 N·m at 90° (after carpus round 7). `elbow_strength_steps_read_as_the_chapter_says` re-pinned with a comment; `muscle/whole-arm-1d.md` steps rewritten. |
| 2. Delp-protocol wrist lab | Built: `wrist-strength`, in `arm/carpus.md` ("Try it: Delp's tests"). Thumb up for bending and straightening, palm down for tilting; the model beside Fig. 2's mean curve and 95 % interval and Table 1's means and ranges. Its moments equal `atlas_forearm`'s three Delp tests (checked to 1e-9). On the merged model (carpus round 7's measured pisiform) the chapter says where the model fails: +1.63 SD at 40°, the wrong shape (strongest bent back), weaker than every man toward the thumb at the straight wrist, and Table 1's 2 of 6, the full-tilt values now honest failures; the ulnar peak's pass (−0.71 SD) is of the wrong shape. |
| 3. Tests and labcheck | Five new tests and one re-pinned (section 3); all of `biomech_labs`' `arm` suite passes. Labcheck: 0 failed (section 4). |
| 4. Book-pass numbers | `book-pass-numbers.md`, section "L1". |

## 1. The elbow-strength laboratory

**What changed, and one decision.** `strength_less_relaxed` takes a protocol. The measured test uses `Protocol::Elbow`: prime movers at 0.96, triceps co-contracting at 0.10 in bending, the flexors at 0.05 in straightening, the wrist and finger muscles that cross the elbow at 0.3 (R19c; `arney2025`, `kohn2018`, `bazzucchi2006`). The lab had used its own simpler rule (every agonist at 0.96, the rest at 0.01). I took the test's protocol, so that the lab shows the very curve the test compares; subtracting the relaxed moment from the old rule would have left the lab 1.5 SD away from the test at 90°. W7 proposed the subtraction only (moves of about 0.01 N·m at 90°); taking the protocol too moved the quotes much further (87.52 → 68.78 N·m at 90°). The chapter's sentence that "the laboratories of this part use a simpler rule" now names this lab as the exception.

**The bars.** Each bar is what one muscle adds above its own relaxed pull at the protocol's activation; "held back by the other side" (the old "lost to resting muscles") is the co-contracting muscles' moment above their relaxed pull. Summed, they are `strength_less_relaxed` exactly, because the relaxed moment is the sum of the muscles' relaxed moments. `elbow_strength_bars_add_up_to_the_strength` checks it to the labels' rounding.

**Readouts.** New: "Relaxed muscles' moment, toward bending (subtracted)". Renamed: "Bending/Straightening: held back by the other side".

**Numbers** (model; at 1.801 m, 81.5 kg unless stated):

| Quantity | Before (Q1) | Now |
|---|---|---|
| Bending at 90° | 87.52 N·m, +2.16 SD | 68.78 N·m, +0.67 SD |
| Straightening at 90° | 48.72 N·m, −0.17 SD | 45.45 N·m, −0.45 SD |
| Relaxed moment, 90° / 15° | not shown | −0.01 / +1.11 N·m |
| Bending at 15° | not quoted | 27.86 N·m, −2.11 SD; triceps holds back 4.45 N·m |
| Own size (1.72 m, 65 kg), 90° | 68.18 N·m (0.779) | 53.84 N·m (0.783) |
| 1.6 m, 81.5 kg, 90° | 82.17 N·m | 65.33 N·m |
| Shares at 15°: brachialis, biceps long, short | 36, 24, 18 % | 40, 27, 20 % |
| Shares at 110°: brachialis, brachioradialis, biceps long | 33, 23, 7 % | 42, 29, 9 % (biceps short among the smaller muscles) |

These agree with M2 section 1.2 (68.8 / +0.67, 45.4 / −0.45, 27.9 / −2.11, +1.11, −0.01). **After merging carpus round 7** (the measured pisiform re-sets FCU's tendon, and FCU crosses the elbow), the lab reads 68.81 N·m (+0.68 SD), 53.86 N·m (0.783), 65.34 N·m and a relaxed moment of +1.10 N·m at 15°; the rest is unchanged. These are the quotes now pinned and printed. The Frey-Law test prints the same moves, so its table in `muscle/whole-arm-1d.md` (90° +0.68 SD; extension 15° −0.03, 40° as built −0.58) and the 1.10 N·m in that chapter, `accuracy/disagreements.md` and `joints/passive-elbow.md` were updated.

**Chapter** (`muscle/whole-arm-1d.md`): the introduction to "Try it" explains the relaxed moment and the readout; step 1 reads the 90° comparison; a new step 2 visits 15°, where the test fails, and says the 1.11 N·m subtracted is not the cause (the shortfall, 28.5 N·m derived, is more than 25 times larger); steps 3–5 re-quoted; the old caveat about the lab counting the relaxed pull is removed.

## 2. The wrist-strength laboratory (`wrist-strength`)

**Controls.** "Delp's test and the forearm's posture" (bend and straighten thumb up; tilt sideways palm down), "Thumb up: wrist bent toward the palm" (−79° to 87°, default 40°) and "Palm down: wrist tilted toward the little finger" (−24° to 40°). Both tests' readouts are always shown, the chosen test's first, so every control changes what is shown; the choice sets the drawn posture, the view (from the thumb's side, or from above), the muscles' colours and which angle plays.

**Model.** Exactly the tests' postures and rules: elbow 90°, thumb up = forearm 0°, palm down = the pronation limit 76.9° (judged, 13° short), the other wrist angle 0°; `strength` with `Protocol::Delp1996FlexionExtension` or `Protocol::Delp1996Deviation`; the atlas arm with rigid tendons. Table 1's positions at Delp's mean limits clamped to the model's range (−24°, 0°, 35°). The shoulder hangs; no wrist muscle crosses it. Curves at 1° steps.

**Measured.** `measured.rs` copies Fig. 2 (13 means, the 95 % interval at 40°), the Abstract's peaks and Table 1 from `c_delp1996_fig2_flexion_moment_by_wrist_angle.csv` and `c_delp1996_wrist_isometric_moments.csv`; a test compares every plotted and read-out value with those files. Table 1 is plotted at Delp's mean angles (−29°, 0°, 35°), beyond the model's −24° on the thumb side.

**What it shows** (model). The lab was built and first pinned on the pisiform riding on the row; carpus round 7 merged meanwhile, so the chapter and the pins carry the merged model's values (right-hand model column):

| Readout | Pisiform on the row | Measured pisiform (pinned) | Delp |
|---|---|---|---|
| Bending at 40°, thumb up | 16.03 N·m, +1.35 SD | 17.06 N·m, +1.63 SD | 11.1 (SD 3.66, derived) — fails |
| Bending at −40° | 18.99 N·m | 18.74 N·m | 6.5 |
| Greatest bending | 19.83 N·m at −41° | 19.54 N·m at −41° | each man's greatest 5.2–18.7, at 0° to 70° |
| Greatest straightening | 6.75 N·m at −27° | 6.78 N·m at −29° | 3.4–9.4 (printed, not tested) |
| Palm down, neutral: ulnar / radial | 5.48 / 5.88 N·m | 6.66 / 5.88 | 9.1 (5.9–11.9) / 11.0 (7.9–15.3) |
| 24° radial: ulnar / radial | 2.32 / 10.57 | 3.98 / 10.54 | 6.1 (2.0–11.9) / 7.6 (4.4–10.4) |
| 35° ulnar: ulnar / radial | 4.27 / 4.61 (inside from the fault) | 7.94 / −1.85 (both outside) | 2.8 (2.3–7.3) / 6.9 (1.4–12.4) |
| Greatest ulnar of three | 5.48, −1.83 SD (fails) | 7.94, −0.71 SD (passes, wrong shape, judged) | 9.5 (2.2) |
| Greatest radial of three | 10.57, −0.21 SD | 10.54, −0.23 SD | 11 (2) — passes |
| Table 1 inside | 3 of 6 (1 without the fault passes, derived) | 2 of 6 | — fails |

The left column equals carpus round 5's printed values, the right carpus round 7's table in the same chapter.

**Drawing.** BodyParts3D bones (via `Figure`), the muscles crossing the wrist as tubes coloured by the way they turn it, callouts naming the muscle with the longest lever each way and the hand's posture. `Figure` gained `view_from`, a view from a given direction. Attribution: "BodyParts3D, © The Database Center for Life Science, CC BY 4.0" in the lab's summary, `bodyparts3d-licence` and `bodyparts3d-2009` in its sources, and the full attribution line with a link under the chapter's lab. The elbow-strength lab, which also draws atlas bones, gained the same summary line and licence source.

**Not built:** W7's pisiform-switch lab (the brief: carpus round 7 adopts the measured pisiform, now merged).

## 3. Tests (`crates/biomech_labs/tests/arm.rs`)

- `elbow_strength_steps_read_as_the_chapter_says`: re-pinned, with a comment giving the old values and why (regression pins on the model's own values, not a measured window); now also pins the relaxed moment at 90° and 15°, the 15° failure and triceps' 4.45 N·m.
- `elbow_strength_shows_the_relaxed_moment_it_subtracts` (new): the readout equals `relaxed_moment`, and the strengths equal `strength` as built ∓ it, at 15°, 40°, 90°, 110°.
- `elbow_strength_plots_the_models_strength_at_both_sizes`: its reference now `strength_less_relaxed(…, Protocol::Elbow)`.
- `wrist_strength_plots_delps_tables` (new): every measured point against the committed CSVs.
- `wrist_strength_shows_the_moments_of_the_models_delp_tests` (new): the lab's moments against `strength` in the tests' postures; the derived SD, z scores, Table 1 readouts, the count inside and the peak z scores against the CSVs.
- `wrist_strength_runs_with_every_control_at_its_ends` (new): both tests, every slider at both ends and its default, playing: no notice, finite readouts and plots, bones drawn, a view.
- `wrist_strength_steps_read_as_the_chapter_says` (new): every number the carpus chapter quotes from the lab.

## 4. Checks

Run on the final state before the merge of section 5, measure profile, 45 W.

- **Workspace** (`cargo test --profile measure --workspace --no-fail-fast`): 1,496 passed, **32 failed**, 126 ignored. None is this lane's: the only crate changed is `biomech_labs`, whose single failure is the base's. Each failure and its cause (from the reports that introduced them):
  - `atlas_arm` ×3: Frey-Law at 15° (−2.11 SD) and the two `pinter2010` shape tests (passive M1/M2);
  - `atlas_forearm` ×7: Delp's three like-for-like tests (CR5); `wrist_strength_compared_with_measurements` (passive moment, M1); every isometric study (extension −1.62); Holzbaur's flexion ratio 0.83; FCR / PL fibre ranges 0.381 / 0.372 (all as CR5 section 6.1 lists them);
  - `atlas_shoulder` ×1: supraspinatus fibre range;
  - `carpus_round4` ×1: ECU's rotation trend; `carpus_round6` ×3: Moojen, the pisohamate span, FCU's crossing (CR6);
  - `flexor_sharing` ×4: LS1's four tests;
  - `grasp` ×1 (3.94 N per newton); `hand_h2` ×1 (index tip forces); `hand_h2_grip` ×5 (thumb and pinch tests);
  - `joint_round20` ×2: carpal spaces 3 of 17, DRUJ 0.02 mm;
  - `nerves` ×2: the ulnar strain at Mihata's postures;
  - `biomech_labs::arm_catchup` ×1: grip with the wrist bent 40° (the measured miss Q1 exposed);
  - `kenoma_desktop::headless::every_lab_renders_as_a_whole_window` ×1: a re-run with the lab's name added to the assertion (not committed) shows it fails at `vein-tube-law` (`shot.time > 0`), after the two labs of this lane had rendered and passed. Not this lane's.
- **Clippy** (`--workspace --all-targets -D warnings`): see section 5.
- **`arm_builder --check`:** see section 5. No model file changed.
- **`sources.py check`:** 2,483 sources ok (in `./book/build.sh`).
- **`./book/build.sh`:** built (WebAssembly, glue, mdBook; only mdbook-katex's version note).
- **Labcheck:** see section 5.
- **Proofs:** not touched.
- **Disk:** one profile (measure); 48–60 GB free throughout.

## 5. Final checks and merge

Merged `feature/accurate-arm-baseline` at `57e7afb4` (carpus round 7, with LS1) as `8d1f63fd`. Conflicts: `tests/arm.rs` and `muscle/whole-arm-1d.md` (carpus round 7 had re-pinned the old-rule elbow quotes; L1's like-for-like steps kept, CR7's history kept in the test comment) and `book-pass-numbers.md` (both sections kept). The merged model moved both labs' quotes; they were re-measured from the labs and re-pinned (sections 1 and 2), and the moved Frey-Law cells were updated from the test's output.

On the merged state, 45 W:
- `biomech_labs`, every test: all pass but the base's `arm_catchup::grip_strength_against_measurement_and_the_flexed_wrist`. The other crates were not re-run after the merge (this lane changes none of them; carpus round 7 ran its own full count).
- Clippy (`--workspace --all-targets -D warnings`): clean, before and after the merge.
- `arm_builder --check`: passes, before and after the merge.
- `./book/build.sh`: built; `sources.py check` 2,486 sources ok.
- Labcheck (whole book): **113 laboratories, 0 failed** (one more than before: `wrist-strength`). Its screenshot of `wrist-strength` was looked at: bones, coloured wrist muscles, both plots and all readouts draw; the callout labels lie over the forearm in the narrow 3D view, as in `two-row-wrist`.
- Disk: 36–60 GB free; one profile (measure).

## 6. Sources

No new registry entries. Used as registered: `delp1996`, `freylaw2012`, `arney2025`, `kohn2018`, `bazzucchi2006`, `cadigan2017`, `seo2008`, `rezende2023`, `cdc-normal-rom`, `bodyparts3d-2009`, `bodyparts3d-licence`.

## 7. For the lead

- The elbow-strength lab now uses the test's protocol as well as the subtraction (section 1). If you want the simpler 0.96/rest rule kept in that lab, say so; I judged agreement with the measured test the better reading of "like for like".
- `cargo fmt --all -- --check` reports diffs in `arm_builder/src/elbow/seating.rs` and `biomech/src/tissue/coupled.rs`, files this lane did not touch (from the merged base).
- No questions.
