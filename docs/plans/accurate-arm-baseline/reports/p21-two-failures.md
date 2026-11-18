# P21: the two failing tests nobody had explained

Lane D, diagnosis only (2026-11-18). Branch `worktree-agent-abc6774fc2dc111b3`, from `feature/accurate-arm-baseline` at `f7f60017`, merged again at `1e289962`. No default changed, no tolerance loosened.

| Test | Check that fails | Since | Verdict | Fix |
|---|---|---|---|---|
| `atlas_lift::the_atlas_arm_curls_a_two_kilogram_weight` | Stretching tendons: largest stray 0.22° against < 0.1° | M-A (2026-11-16), 0.20°; 0.22° since P17 | **The solver (controller) is wrong.** It finds each tendon's present rate of stretch at the wrong path length. The model and the target are right. | Built, behind a toggle: `Tracking::stretch_from_present_pose`. The curl strays **0.040°** with it. |
| `tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` | Half active in the atlas pose, the long head's body over its line muscle is 0.819 against > 0.85 (at 60°, 0.902 passes) | I46 commit `97c02b04` (2026-11-16): 0.863 → 0.805 | **Build and discretisation, not anatomy and not the target.** The surface relaxed out of overlap binds the insertion with 12 fewer nodes. The belly then shortens about 3 mm further in the atlas pose, on the steep ascending limb. | Not built. Proposed: bind by footprint area (P18's item 7) and re-measure. Until then the test is correctly failing. |

## 1. The 2 kg curl (line model)

### What fails and its history

With rigid tendons the run passes (stray 0.017°). With stretching tendons the run fails one check: the elbow strays from the minimum-jerk target by up to **0.22°**, and the test asks for less than 0.1°. The run ends on the target and at rest, the muscles are never short and the energy account closes.

- Before M-A the stray was 0.056° (the test's comment).
- M-A (`573a62f3`, measured tendon strains: biceps 11 %, triceps 8.2 %; the force–velocity curve refitted, `a/F₀` 0.22) made it 0.20°.
- The I47 fix round (`f349547a`) made the controller reckon each tendon "at its present rate of stretch" (0.21°). It recorded the cause as tendon force lagging activation, to be left to "a controller round".
- P17 (`fad6e0bd`) recorded 0.22°.

### The recorded cause is not the cause

The recorded explanation is a lag. A lag can be cancelled by planning further ahead, and its error should fall when the target is asked for earlier. Measured on the present base (dev profile, `RATE` 20 s⁻¹, stretching tendons):

| Change | Largest stray |
|---|---|
| none (horizon 20 ms) | 0.22° |
| target asked 5, 10, 20 ms further ahead | 0.28°, 0.34°, 0.48° |
| target asked 5, 10 ms less far ahead | 0.16°, 0.11° |
| horizon 10 ms / 40 ms | 0.10° / 0.50° |
| correction 30 s⁻¹ / 40 s⁻¹ | 0.14° / 0.87° |
| tendon force extrapolated over the horizon in the prediction | 0.27° |

Asking further ahead makes the stray worse, so it is not a lag. The stray grows with the horizon itself, about in proportion.

The error over time places it. The arm falls behind from 0.4 to 0.8 s and is furthest behind, 0.22°, at 0.6 s, the fastest part of the lift. It is not furthest behind at the start, as the comment says. In the same window the muscles' actual elbow moment is up to **0.36 N·m (4.5 %) below** the moment the controller reckoned for that instant one horizon earlier.

| t (s) | 0.30 | 0.40 | 0.50 | 0.60 | 0.70 | 0.80 |
|---|---|---|---|---|---|---|
| delivered − reckoned (N·m), default | −0.09 | −0.25 | −0.36 | −0.34 | −0.24 | −0.17 |
| the same with the toggle | +0.04 | +0.02 | +0.01 | 0.00 | +0.02 | +0.02 |

### Mechanism

`Model::track_ahead` plans for the end of the activation horizon. The joints are predicted to have moved with the target, and each muscle's force is reckoned there with its tendon held at the length its present force stretches it to (`crates/biomech/src/task.rs`). To reckon the fibre speed, the controller subtracts the tendon's present rate of stretch from the path's speed. It finds that rate with `MuscleParameters::tendon_force_rate`, which solves for the fibre speed that makes the fibre force equal the tendon force.

`reckoned_velocity` passes that solve the present speed, activation and tendon force, but the path length of the **predicted** pose. The fibre length used is therefore wrong by the path's travel over the horizon: about v·T, roughly 1.5 mm for biceps at peak speed with T = 20 ms. The inverse force–velocity curve converts that length error into a wrong rate of stretch. M-A's curve is twice as steep at rest as the published one, so the error is larger with it. The wrong rate gives a wrong fibre speed, the force at speed is reckoned too high, and the arm falls behind.

The error is proportional to speed times T, which is why it grows with the horizon and peaks at peak speed. It is exactly zero in a held pose, which is why the I47 round's hold tests did not show it.

### Verdict and fix

- **Model:** right. The tendon strains and the force–velocity curvature are measured values (M-A; `murata2008`, `jones2006`).
- **Target:** right. 0.1° is a test of the controller's precision, not a physiological claim. No study gives a different target, and the corrected controller meets it.
- **Solver (controller):** wrong. It mixes a predicted path length into a reckoning of the present state.

**Built, off by default (owner's toggle rule):** `Tracking::stretch_from_present_pose` and `Tracking::with_stretch_from_present_pose()`. With it on, `track_ahead` and `track_coordinates_ahead` (in both the `Model` and `PathMemo` forms) find each muscle's present path length and lengthening speed in the present pose and pass them to `reckoned_velocity`. With it off, the arguments are the old ones, so results are unchanged bit for bit. Rigid tendons, and tracking without `tendons_as_stretched`, ignore it.

| Curl, stretching tendons | Stray | End | Fibre work | Steps |
|---|---|---|---|---|
| default | 0.22° | (the test stops at the stray check) | 8.92 J (chapter) | — |
| toggle on, horizon 20 ms | **0.040°** | −0.0000° | 8.926 J | 789 |
| toggle on, horizon 10 ms / 40 ms | 0.017° / 0.13° | | | |

These were measured in the dev profile; the energy account closes as before. The cost is one extra kinematics evaluation per `track_ahead` call; the run took 10–11 s against about 9 s.

The new test `the_atlas_arm_curls_two_kilograms_with_the_stretch_found_in_the_present_pose` holds the toggle-on run to the same assertions, unchanged. The existing test still fails by default, with a comment that records this finding.

**Owner decision:** make the toggle the default. It is a correction of a reckoning, not a new technique. Then re-measure every run that plans ahead with stretching tendons: `atlas_shoulder.rs`'s whole arm with stretching tendons, `real_elbow.rs`, `tissue_elbow`, and the `weight_curl`, `reach_task` and `real_elbow` labs. Their chapter numbers will move (see the book list below). Those runs were not re-measured here.

## 2. The long head held at both ends (tissue body)

### What fails

The test holds the long head of triceps on 8 mm cubes in the atlas pose (11.9°) and at 60°, relaxed and half active. Every check passes except the half-active atlas-pose ratio of body pull to line pull: **0.819 against > 0.85**. Volume (+0.09 %), bone contact (0.00 mm), drift and the 60° ratio (0.902) all pass.

### Since when (bisection over merges, dev profile)

Each step exported the commit with `git archive`, extracted it with fresh mtimes (`tar -m`; without that, cargo reused stale builds and every step reported the same numbers) and ran the single test, about 1 min.

| Commit | Ratio, atlas pose, half active | Ratio at 60° |
|---|---|---|
| `eccc844b` tissue round 8 | 0.877 | 0.930 |
| `6ad060d2` P1 | 0.877 (stale build, not re-run) | |
| `573a62f3` M-A (line muscle's tendon 8.2 %) | 0.863 | 0.928 |
| `0ca04e20` P2 | 0.863 | 0.928 |
| **`97c02b04` I46: shapes made free of overlap in the builder** | **0.805** | 0.887 |
| `be3738e5`, `b97d7e87`, `6d7d411c` | 0.805 | 0.887 |
| HEAD `f7f60017` | 0.819 | 0.902 |

The test's comment ("0.88 … and 0.93 at 60°") was written before M-A and I46 and was never updated. Every report since P1 lists the test among "the known seven", without a cause.

### Mechanism

The code of `97c02b04` was run with the `models/arm/tissue.json` of its parent, `0ca04e20`. It gives **0.863**, the parent's value to three figures. The whole drop is therefore in the new `tissue.json`, not in the runtime change (one balance at the start instead of a five-stage settle).

In that file the builder's overlap relaxation moved 664 of the long head's 795 vertices, by 3.6 mm on average and 8.1 mm at most (`models/arm/tissue-report.md` at `97c02b04`). The atlas surface had lain up to 3.4 mm inside bone. The insertion footprint keeps its 69 vertices, but they now fall in other cubes: **38 bound insertion nodes against 50** (origin 78 against 74).

`measure_where_each_body_loses_force_and_moment` (`TISSUE_MUSCLES=triceps_long`, `TISSUE_ANGLES=11.9,60`) was run on the same code with each JSON:

| Shape | Relaxed: belly in the atlas pose | ratio | Fully active, 12°: belly | ratio | stations' normalised fibre length | 60°, fully active ratio |
|---|---|---|---|---|---|---|
| before I46 | 213.1 mm (reference 214.2) | 0.900 | 202.3 mm | 0.827 | 0.27–0.77 | 0.903 |
| after I46 | 210.3 mm (reference 214.5) | 0.870 | 198.6 mm | 0.770 | 0.28–0.79 | 0.855 |
| HEAD | 211.1 mm (reference 213.3) | 0.879 | 200.7 mm | 0.786 | 0.25–1.01 | 0.870 |

The reference belly is the same length in both shapes. Fibre-path lengths (202–216 mm), volume, cross-sections and fibre angle (3.4–3.5°) agree to within 1 %. The relaxed shape, however, sits about 3 mm (1.4 %) shorter in the atlas pose, and shortens further under activation.

The line muscle works at 0.73 of optimal fibre length there, on the steep ascending limb. Tissue round 12's table (`tissue-round12-triceps.md`) gives the long head 0.722 of optimal at 0°. A shorter belly therefore loses force out of proportion to its shortening, and loses less at 60° (0.86–0.89 of optimal, nearer the plateau). That matches the pattern: the atlas pose fails and 60° passes.

The likeliest reason the new shape sits shorter is the loss of 12 insertion nodes, which lets the distal end yield more. That link is inferred, not isolated: the shape and the binding were not separated. P18 found the same sensitivity, bound nodes depending on vertex density rather than footprint area (`p18-volume-moment.md`, section 3.2 and item 7).

### Verdict

- **Anatomy and constants:** not at fault. The long head's line parameters did not change at I46, and making the surface free of overlap is right (the atlas drew it 3.4 mm into bone).
- **Discretisation and build:** at fault. How many nodes bind a footprint depends on which 8 mm cubes its vertices fall in, so a millimetre-scale shape correction changed the binding by a quarter.
- **Target:** the 0.85–1.0 band is claim A7's "fixed-end force within 5 % of the 1D model" (`plan.md`), a verification target of the program against itself. No study gives a body-to-line ratio. One study, `lim2001` (R14a2's new source; deep fibres of the long head 82 mm against 108 mm superficial), shows real fibre lengths vary within the muscle. That is a reason a future body with measured fibre lengths might legitimately differ from a uniform line muscle. It is not a measured target, so by the lane's rule the target stands.

### Proposed fix (not built)

1. Bind attachments by footprint area per cube, not by "any vertex in the cube" (P18's item 7). Re-measure this test, the curl and A7.
2. As a cheaper check first, count the bound insertion nodes on 6 mm cubes, or with a binding that includes every cube within the footprint's contact reach. If the ratio returns above 0.85 with the binding alone, the diagnosis is confirmed.
3. Update the test's comment to say why it fails (0.88 → 0.863 at M-A, → 0.805 at I46, 0.819 today). This was not done here, because the comment is a recorded measurement and the owner may want the fix first.

## 3. Checks

- **Workspace** (`cargo test --release --workspace --no-fail-fast`, after merging `feature/accurate-arm-baseline` at `1e289962`): **1,157 passed, 4 failed, 97 ignored.** The four failures are the known ones: wrist strength, supraspinatus fibre range, the atlas 2 kg curl (0.22°) and `a_muscle_held_at_both_ends…`. The new toggle-on curl test passes.
- **Clippy** (`-p biomech -p biomech_arm --all-targets`): clean. **rustfmt** on the changed files.
- **`./book/build.sh`** (WASM and mdBook): built. **labcheck:** 100 laboratories, 0 failed.
- **Bit for bit with the toggle off:** by construction. With it off, `reckoned_velocity` receives the same length, speed and activation as before, and `present_paths` returns `None` without evaluating anything. The workspace numbers are unchanged, including the default curl's 0.22°.

## 4. For the owner

1. Make `stretch_from_present_pose` the default (a bug fix in the controller's reckoning), then re-measure the stretching-tendon runs and their chapter numbers.
2. Choose whether to bind attachments by area (P18 item 7) to fix the long head's ratio, or accept the 0.819 as a recorded disagreement under A7.

## 5. Book sentences that would change (if the toggle becomes the default)

- `muscle/whole-arm-1d.md` and `solving/coupling.md`: any sentence quoting the 2 kg curl's stretching-tendon stray (0.20–0.22°) or explaining it as tendon-force lag.
- The I47 explanation in `issues.md` I47 ("the 2 kg curl's 0.20° stray from tendon-force lag (needs a controller that plans tendon force)"). The cause is the reckoning in `task.rs`, and no controller round is needed.

No sources added.
