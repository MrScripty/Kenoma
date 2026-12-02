# Tissue round 23: the forearm free in the tissue skeleton, the atlas muscle surfaces remeshed, the coronoid tip carried, the held long head traced, the curl re-recorded

Lane T, 2026-12-01. Base `feature/accurate-arm-baseline` at `2686fd67` (tissue round 24 merged), merged before the
recorded curl with `9f99cd84` (defaults round D1: `[shaft_rims]` and the shoulder capsule's humeral ends on by
default). The lead's decisions:

1. free the forearm's rotation in the tissue skeleton (a second coordinate of `TissueElbow`, balanced by the muscles
   as the controller already balances it), then re-run LS1's four tests and the default curl;
2. remesh the coarse atlas muscle surfaces the tissue builder and the volume path use, by a measured or defensible
   rule that keeps the shape within a stated tolerance;
3. investigate the volume path's constructed coronoid tip (6 mm jump in tissue round 22) and the held long head's
   0.848 against the 0.85 bar (T22's new shapes, or E4's line);
4. re-record the default curl with every check met, reported against tissue round 24's recording.

**Labels.** *Measured* is a number this round's runs printed (logs in the worktree's `target/t23/`, not committed).
*Derived* says how it was got. **(judgement)** marks a choice no measurement decides. *Model-own*: a pinned value the
model produced, with no measurement behind it. Registry ids are in `reference/sources/`.

**Terms.** *BL, BS, BA, BR, PT*: the long and short heads of biceps, brachialis, brachioradialis, pronator teres.
*ECRL, ECRB*: extensor carpi radialis longus and brevis. *Free forearm*: the forearm's rotation (pronation and
supination, the coordinate `forearm_pronation`, pronation positive) is a coordinate of the skeleton the tissue moves,
held by nothing but the muscles. *Feature loop*: an edge chain a remeshing keeps exactly (the book's chapter "Even
triangles").

**Power and load.** 45 W throughout, on a shared machine (another repository's builds and three other lanes' runs,
GPU4 and SOLVE1 among them; load 13–20 on 24 threads). cargo `-j 2`, `nice -n 10`, one build, test or long run at a
time, measure profile only. Costs are compared by counts; wall times are for the record. The GPU was not used: GPU3
measured the CUDA back end at 1.6–1.85 times the CPU on this curl, not worth a second build at this load
**(judgement)**.

## Summary

| Step | Outcome |
|---|---|
| 1. The forearm free | **Done, the default** (`Forearm::Free`): the tissue skeleton turns the forearm; the controller reads its state, keeps an estimate of the model's error about it and corrects for it; recordings carry both coordinates and their readers hold the rest. New test passes. LS1's four tests re-run: **all four still fail, every value the same** (they run the line controller, where the forearm was already balanced). |
| 2. Remeshing | **Done in the builder** by a measured rule: target edge at most half the cube (4 mm; 3 mm for PT and ECRL, where 4 mm moved 8.8 % of PT's area over 1 mm and lost 8–9 % of the volume; 1.5 mm for ECRB), **tolerance: 95 % of either surface's area within 1 mm, volume within 5 %**, bone-contact outlines kept, volume given back. T22's two coarse-triangle faults are gone: brachialis in PT reads **0.38 mm by both measures** (1.14 against 0.31 before), the triceps pair 0.01 mm. The volume path's surfaces are re-surfaced voxels, not atlas triangles; not remeshed. |
| 3a. Coronoid tip | **A fault, fixed:** a furthest-forward vertex on a nearly flat front moves with the bone's resampling. Now found on the atlas's ulna and carried onto the volume's: 27.8 mm (33.2), brachialis's footprint on the volume path **456 mm²** (325; 484 before T22). |
| 3b. The held long head's 0.848 | **T22's new shapes, not E4's line** (E4's line undone: 0.848; T22's relaxation undone: 0.857, a fault pass on the stalled relaxation's shape). On the remeshed shapes: 0.886 at 11.9° (passes), **1.043 at 60° (fails above the bar)**, a new 30.4 mm tendon of origin. Not loosened. |
| 4. The curl | **Re-recorded, MET with every check** on the merged base (ST8's forearm ratio, D1, OM9, C2): 0.02° off, stray 1.66° (lead-in 1.62°), contact **0.40 / 0.70 / 0.65 mm**, work −0.0001 J, **ledger closes** (residual −0.389 J, the unbalanced forces' work); the forearm within +3.16°, ending +0.14°. **24,403 iterations** (ST8 18,904, T24 18,166). **BA/BL 1.49, BR/BL 1.07** (ST8 and T24: 1.31, 0.76): the bodies pronate 0.44 N·m less than their lines, which the held skeleton carried; the controller makes it up with brachioradialis and pronator teres. Relaxed triceps: lateral 21.2, long 13.6, medial 15.9 N (lines 9.5, 5.7, 6.1). T24's −0.317 J residual: **not traced further** than T24 took it. It is, to the printed digits, the work of the force the searches leave unbalanced (this run: −0.389 against +0.389 J); which bodies or steps carry it was not separated (the ledger is kept per step, not per body). |
| 5. Workspace | Base 1,582 / 60 / 151; after the round 1,591 / 65 / 158; after the last merge **1,610 / 83 / 158** (own-mesh stage 10's new `ackland_parts` tests). This round's verdict changes: one new pass (the free-forearm test) and the remeshing laboratory's model-own re-pin; every other change is a merged lane's, named (section 6). No measured test regressed. |
| Checks | `arm_builder --check` and `--volume --check` pass; `sources.py check` 2,658 ok; clippy (`biomech_arm`, `arm_builder`, `biomech_labs`, `kenoma_desktop`, all targets, `-D warnings`) clean; rustfmt clean on this round's files; book built; labcheck 113 laboratories, 0 failed. Proofs not touched. |
| Disruptions | Run D was ended from outside by another lane at 0.705 s (by binary name); its results are not used. Run E (the recording) is C to every printed digit. |

## 1. The forearm free in the tissue skeleton (decision 1)

### 1.1 What is built

- **`Forearm::Free`, the default** (`biomech_arm::tissue_elbow`). `Held` and `Balanced` keep their meanings (the
  controller holds, or balances, the rotation; the skeleton holds it in both). `Free` balances it in the controller
  as `Balanced` does and frees it in the skeleton the tissue moves too: `skeleton_held(Forearm::Free)` is
  `HELD_JOINTS` less `forearm_pronation`, so `TissueElbow`'s skeleton has two coordinates, the elbow first.
  `TISSUE_PATH=forearm=held|balanced|free` in the curl tests.
- **The skeleton's state.** `TissueElbow` keeps the elbow's `q`, `qd` (every reader's) and the rotation's
  `forearm: Option<[angle, speed]>`; `skeleton_pose`, `skeleton_speeds`, `coordinate_names` and `elbow_coordinate`
  give the whole state in the skeleton's order. A placed (hand-turned) step keeps the rotation where it is and stops
  it. The rotation is damped as the elbow is, 0.2 N·m·s/rad: the controller's model already has that damping on
  every coordinate, so the skeleton and the controller's picture agree **(judgement: no measured viscous damping of
  the rotation is used)**.
- **The controller.** It is given the rotation's actual angle and speed (`LineMuscles::controller_state_turned`) and
  holds it still at its reference, as before. Its estimate of the model's error has a second component,
  `ModelErrorEstimate::forearm`: the tissue's moment about the rotation less the bodies' line muscles' in the same
  state at the same activations, followed with the same 60 ms lag; the correction changes the target's
  accelerations so that the wanted joint forces change by the two estimates at the elbow and at the rotation and by
  nothing elsewhere (`corrected_target_turned`, `δq̈ = −M⁻¹(e_elbow c_elbow + e_forearm c_forearm)`).
- **The line muscles beside the bodies** pull on the turning skeleton too (`LineMuscles::with_skeleton`,
  `HeldJoints`): their moment about the rotation now moves it instead of loading a support.
- **Samples and recordings.** `ElbowSample::forearm` (angle, speed, reference, the tissue's moment about it, the
  bodies' lines', the line muscles', the estimate) and `pose` / `pose_target` / `joint_forces` in the skeleton's
  order. The recording's header names both coordinates; its readers hold the joints it did not record
  (`held_except`): the bone-strain budget and `bone_strain.rs`, the passive-range flags, the curl export, the nerves'
  recorded motion (every recorded coordinate set by name); the desktop replay and `NerveSet::recording_poses`
  already read by name. The tissue tests that built an elbow-only pose (`veins`, `tissue_stress`, `tissue_soft`,
  `volume_moment`) take `skeleton_pose`.
- **Test** `the_free_forearm_turns_in_the_skeleton_and_its_correction_acts_there_alone` (`tissue_lift.rs`): the
  default is `Free`; the skeleton has the elbow and the rotation, elbow first; the line muscles turn it; turned off
  its reference the controller asks for a moment against the turn; and the forearm correction changes the wanted
  joint forces at the rotation alone (to 10⁻⁶ N·m). Passes. It also prints how weakly the controller holds the
  rotation: turned 0.05 rad and turning at 0.1 rad/s, it asks for **−0.126 N·m** (*measured*), about 2.5 N·m per
  radian, because its critically damped feedback (errors decaying at 20 s⁻¹) is an acceleration, and the rotation's
  inertia (hand and weight about the forearm's axis) is small.

### 1.2 LS1's four tests re-run

`flexor_sharing.rs` (*measured*, after the merge with D1): **all four still fail**, by construction, as tissue round
22 found: they run the line model's own controller in `naito1998`'s and `grinspan2023`'s tasks with the forearm
already balanced there; neither the curl's controller nor the tissue skeleton enters them. Every printed value is
the base's: T1 supine at 7.2 N·m BA/BL **1.30** outside 0.30–1.20 (BR/BL 0.56 inside), T1 prone BR/BL **1.00 and
1.00**, not above 1, T2's z-scores as before, T3 linear.

## 2. The atlas muscle surfaces remeshed (decision 2)

### 2.1 Where the coarse surfaces enter

- **The tissue builder** (`tissue.json`, `tissue-forearm.json`): every elbow body was the atlas's own triangles, one
  edge in ten longer than 10–21 mm, the longest 33–106 mm (*measured* on the base's `tissue.json`; brachialis's
  longest 105.3 mm). These are the triangles tissue round 22 traced both faults to.
- **The volume path** (`tissue-volume.json`, `surfaces=volume`): its bodies are not atlas triangles. `arm_volume`
  voxelises the atlas surfaces on a 2 mm grid and re-surfaces the labels (brachialis 23,164 triangles); a closed
  surface's inside test does not depend on its triangles' size, so there is nothing coarse to remesh there. What the
  volume path did take from a coarse, ill-posed feature is the coronoid tip, section 3.

### 2.2 The rule (`crates/arm_builder/src/tissue/remeshing.rs`)

- **Method:** the repository's isotropic remesher (`biomech::geometry::remesh`, the book's chapter "Even
  triangles"): split, collapse, flip, tangential smoothing and projection back onto the atlas surface, five
  iterations; tips kept. Every vertex ends on the atlas surface.
- **Target edge: at most half the body's cube edge**, 4 mm for the elbow bodies (8 mm cubes), 1.5 mm for ECRB (its
  own 3 mm cubes). A triangle then spans at most two cubes along an edge, so the drawn triangle and the material its
  corners' cubes carry stay together; and a round neighbour of radius R sinks between two tested corners L apart
  about L²/8R unseen: 0.15 mm at 4 mm for the chapter's belly (R 13.6 mm), under the relaxation's 0.40 mm.
- **Finer where the shape asks**, from 4, 3, 2.5 and 2 mm, the first that keeps the **stated tolerance: no more than
  5 % of either surface's area more than 1 mm from the other, and the volume within 5 %** (each way, from the
  triangles' centres weighted by their area). The thresholds are judged: 1 mm is an eighth of the elbow bodies'
  cubes, and a surface that keeps 95 % of its area within it and its volume within 5 % has lost only parts narrower
  than its triangles (tendon ends, a thin head's edge). A surface that meets none fails the build.
- **The bone-contact patches' outlines are kept** as feature loops: each muscle's vertices within the contact reach
  (2 mm) of each bone, read on the atlas surface by the attachment rule. Without them the first build flattened the
  tendons' ends where they lie on bone and the attachments found afterwards shrank (the long head of triceps's bound
  insertion 140 → 33 mm², biceps's 1.4 → 0.5 cm², *measured* in that build); with them, 68 mm² and 0.6 cm²
  (section 2.4).
- **The volume is given back**: the size step scales each body across its own axis to the volume its atlas surface
  enclosed, times its measured size factor where it has one (the triceps heads, unscaled before, now by
  1.013–1.022). ECRB's line volume (its peak force) stays its atlas surface's 18.96 cm³.
- **ECRB** is remeshed after its two cuts, its caps' edges kept as loops, and its caps are the remeshed triangles of
  their regions: the cut's plane search cannot clear vertices 1.5 mm apart, so it cuts the atlas surface first.

**How the rule was measured** (*measured*, the builder with a temporary probe on this round's atlas surfaces,
area-weighted share of the atlas's area more than 1 mm from the remeshed surface, without the contact loops):

| Target edge | biceps long | brachialis | PT | ECRL | triceps long | triceps lateral | triceps medial | volume change, worst |
|---|---|---|---|---|---|---|---|---|
| 4 mm | 2.7 % | 1.5 % | **8.8 %** | 4.3 % | 0.6 % | 2.4 % | 3.9 % | PT −9.1 %, ECRL −8.2 % |
| 3 mm | 0.6 % | 0.4 % | 3.1 % | 1.4 % | 0.3 % | 0.9 % | 1.8 % | PT −5.7 %, ECRL −5.0 % |

Point-weighted, the 99th-percentile distance of the atlas's vertices from the remeshed surface was 2–5 mm at 4 mm and
1.3–2.4 mm at 2.5 mm: the departures sit in the parts narrower than two triangles, where the atlas's vertices are
densest, so the area measure is the one stated. A split-only refinement (no change of shape at all) was tried in a
prototype and dropped: bisecting the atlas's slivers to 4 mm makes 105,000 vertices (now 15,230) and leaves 55–81 %
of the triangles thin.

### 2.3 What it did (the builder's report, `tissue-report.md`, *measured*)

| Body | Target edge (refused) | Triangles | Edge median, longest (mm) | Thin (< 20°) | Atlas area beyond 1 mm | Greatest distance (mm) | Volume before the size step |
|---|---|---|---|---|---|---|---|
| biceps long | 4 | 1,416 → 2,634 | 5.9, 48.9 → 4.1, 6.6 | 78 → 1 % | 1.3 % | 2.54 | −2.4 % |
| biceps short | 4 | 1,842 → 2,404 | 4.2, 57.6 → 4.0, 6.6 | 79 → 4 % | 2.2 % | 3.54 | −2.5 % |
| brachialis | 4 | 1,738 → 3,060 | 4.9, 105.8 → 4.0, 6.4 | 74 → 3 % | 0.4 % | 2.37 | −1.6 % |
| brachioradialis | 4 | 4,874 → 2,714 | 3.8, 34.1 → 4.0, 6.6 | 81 → 2 % | 1.8 % | 2.42 | −2.9 % |
| pronator teres | 3 (4: 4.1 %, −8.2 %) | 1,846 → 1,712 | 2.8, 34.3 → 3.0, 5.6 | 73 → 7 % | 0.9 % | 2.66 | −4.8 % |
| ECRL | 3 (4: 3.5 %, −7.8 %) | 2,458 → 2,500 | 3.6, 32.8 → 3.0, 5.0 | 81 → 3 % | 0.9 % | 2.11 | −4.7 % |
| triceps long | 4 | 1,586 → 3,120 | 5.8, 66.2 → 4.1, 7.7 | 76 → 1 % | 0.6 % | 3.08 | −1.3 % |
| triceps lateral | 4 | 2,602 → 3,046 | 4.3, 59.1 → 4.0, 7.4 | 69 → 2 % | 1.5 % | 3.10 | −1.3 % |
| triceps medial | 4 | 830 → 2,378 | 5.0, 92.6 → 4.0, 7.1 | 66 → 1 % | 1.9 % | 3.47 | −2.1 % |
| ECRB (after its cuts) | 1.5 | 1,418 → 6,924 | 4.1, 38.2 → 1.5, 2.5 | 88 → 2 % | 0.0 % | 0.42 | −0.8 % (not given back: its body 18.20 cm³, was 18.35) |

The relaxation then met its tolerance in nine stages (contacts 0.285 mm in bone, 0.380 mm between bodies; T22 needed
twelve). The default tissue has 15,230 surface vertices (10,289 before), 8,331 nodes and 4,641 cubes (8,472 and
4,699). `arm_builder --check` and `--volume --check` pass: the remeshing is deterministic.

### 2.4 Its effects, as built (*measured*)

- **T22's two faults are gone.** `measure_overlap_in_the_atlas_pose` (8 mm cubes, the exact measure, outside the
  attachment zones): brachialis in pronator teres **0.38 mm** by the exact measure and **0.38 mm** by the contacts
  (T22: 1.14 against 0.31 mm); the long head of triceps in the lateral head 0.01 mm (T22's fault 2.89 mm, its fix
  0.04 mm); every other pair 0.24 mm or less. After the six settling balances every pair 0.09 mm or less. The two
  measures now agree because the drawn triangles no longer part from the cubes that carry them.
- Into bone as built, as the contacts measure it: **0.74 mm** (T24's model 0.23 mm), 0.27 mm after settling; the
  first balance of every run removes it.
- **The attachments, found again on the remeshed surfaces by the same rules**, changed where the atlas's long
  triangles had inflated a vertex's share of area or sampled a patch sparsely: brachialis's insertion 418 → 370 mm²,
  the long head of triceps's 140 → 68 mm², the lateral head's 217 → 180, the medial head's 751 → 589;
  brachioradialis's origin 410 → 387 mm²; the long head of triceps's origin 5.6 → 3.9 cm² and the medial head's
  28.6 → 22.3 cm². The bound cube corners (the report's 5 mm cubes) are the same or more (brachialis's origin
  228 → 409, the medial head's 180 → 342): the patch is now sampled everywhere it lies.
- **The bodies' tendons** (the builder's section rule, now reading a finer surface): the long head of triceps has a
  30.4 mm tendon of origin (none before), its belly 216 → 184 mm and κ 1.61 → 1.38; the other bodies' bellies and
  tendons are within 8 % (the medial head's belly 116 → 107 mm).

## 3. The volume path's coronoid tip (decision 3, first part)

- **Cause: a fault.** The tip is constructed as the furthest-forward vertex of the ulna within 40 mm of the
  olecranon tip. On the volume path that vertex was taken from the volume's own 2 mm re-surfaced ulna, whose
  coronoid front is nearly flat (T22: 18.5 against 19.7 mm forward for points 5.9 mm apart down the bone), so a
  rebuild that changed which voxels the ulna kept (T22: the grown anterior capsule) moved the "tip" 5.9 mm down the
  bone. The bone did not change; the landmark did. A landmark that moves with the resampling of one bone is not a
  landmark of the bone **(judgement)**.
- **Fix:** the tip is always found on the atlas's ulna and carried onto the ulna the bodies are built on (its
  nearest point there). On the atlas path nothing changes (28.0 mm down the ulna's axis, *measured*, the report). On
  the volume path the tip is at **27.8 mm** (33.2 mm after T22's rebuild, 27.3 mm before it), and brachialis's
  insertion footprint there is **456 mm²**, 11.1–35.3 mm from the tip (T22's rebuild: 325 mm², 11.1–29.9 mm; before
  it 484 mm²); its origin is trimmed to 37.8 cm² (39.8) by the fibre-length rule, which reads the insertion.
  `tissue-volume.json` rebuilt by the builder; `--volume --check` passes. Both reports now say where the tip is
  found.

## 4. The held long head's 0.848 (decision 3, second part)

`tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` (the long head of triceps
alone on 5 mm cubes, half active; body ÷ line must lie between 0.85 and 1; a model check, not a measurement).
Separated with the base's binary and `KENOMA_VARIANT` scratch variants (deleted after), one change each (*measured*,
half active):

| Model | 11.9°: body, line, ratio | 60°: body, line, ratio | Verdict |
|---|---|---|---|
| Base (T22's shapes, E4's line) | 191.4, 225.8 N, **0.848** | 243.6, 269.2 N, 0.905 | fails (11.9°) |
| E4's line undone (the long head's pre-E4 humerus-fixed wraps, `1cf45718^`) | 191.4, 225.7 N, 0.848 | 243.6, 269.7 N, 0.903 | fails |
| T22's relaxation undone (`tissue.json` before `12c1c6b1`) | 193.5, 225.8 N, **0.857** | 261.2, 269.2 N, 0.970 | passes |
| T22's relaxation, before stage 4b (`tissue.json` of `12c1c6b1`) | 191.4, 225.8 N, 0.848 | 243.6, 269.2 N, 0.905 | fails |

- **The cause is T22's new shapes**, not E4's line: undoing E4's line moves the line's pull by 0.1 N at 11.9° and the
  ratio not at all; undoing T22's twelve-stage relaxation alone restores 0.857. Stage 4b's rebuild changed nothing
  here (the last row equals the base).
- **The old pass was a fault pass.** The 0.857 rested on the long head's shape as the stalled nine-stage relaxation
  left it, 2.89 mm inside the lateral head (tissue round 22, section 1.2). By the owner's rule it does not count;
  0.848 was the honest reading of that model.
- **On this round's remeshed shapes** (*measured*): 11.9° half active 200.1 / 225.8 N = **0.886** (passes); 60° half
  active 280.7 / 269.2 N = **1.043**, above the bar's upper end, so the test still fails, now on the other side. The
  body pulls more than its line at 60° because its new shape has a 30.4 mm tendon of origin and a shorter belly
  (κ 1.38, was 1.61; section 2.4): its fibres sit nearer their optimum there than the line's (l 0.911). Relaxed, it
  pulls 1.20 of its line at 60° (13.5 against 11.3 N). Not loosened; reported. Whether the long head has a tendon of
  origin of that length is a measurement this round does not have (data request).

## 5. The default curl re-recorded (decision 4)

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,ledger` (the energy
ledger kept; tissue round 24 showed it leaves the path bit for bit), `TISSUE_VERBOSE=1`, `RAYON_NUM_THREADS=8`, on the
CPU. The default items printed include ST8's `matrix-anisotropic:forearm`. Runs:

- **A** (pre-D1 base, stopped at 0.55 s when D1 merged) and **B** (D1 merged, stopped at 0.65 s when ST8 merged):
  exploratory; B's steps equal A's to the printed digits as far as both went.
- **C** on `342cfeb4` (ST8, D1 and C1 merged): ran to the end, **met every check**, and then stopped in the bone
  budget before writing the recording: `Bone(MembersMoved { by: 0.023 })`. The budget's forearm segment is the ulna
  and the radius as one beam held together, and the run had turned the forearm. Fixed (`Recording::keeping`: the
  budget reads the elbow alone, the rotation at its reference; `bone_strain.rs` likewise) and checked by a 40 ms
  smoke run that went through the budget and wrote its recording to scratch.
- **D** on `68f41359`, C's model merged with own-mesh stages 8–9, GPU4 and C2 (`arm_builder --check` and
  `--volume --check` pass there: no tissue file changed): every step equal to C's to the printed digits up to
  0.705 s, when the process was ended from outside (no panic, no out-of-memory record; another process on the shared
  machine, by its binary's name, **judgement**).
- **E (recorded)**, the same binary copied under a name of its own (`t23_elbow_record`), 13,526 s: every step equal
  to C's to the printed digits and its energy ledger **byte for byte C's**, every summary value the same; it passed
  the bone budget and wrote `models/arm/recordings/elbow-curl.kenrun` (35 frames, 15,230 vertices, 3,212,339 bytes;
  the coordinates `elbow_flexion` and `forearm_pronation`). The curl is deterministic on one model (T22), so E
  confirms C and C's numbers below are the recording's. The bone budget (central set): humerus 681 µε, forearm
  −944 µε (47 % of the ceiling), hand error 6.38 mm at its peak and 3.80 mm at the end.

*Measured* (C; D below), against tissue round 24's recording and ST8's re-recording, the committed one when this round
began:

| | T24 (recorded) | ST8 (recorded; forearm ratio 0.61) | **T23 (C)** |
|---|---|---|---|
| forearm's rotation in the skeleton | held | held | **free** |
| surfaces | atlas triangles | atlas triangles | **remeshed** |
| claim | MET, 0.09° off, peak 110.1° | MET, 0.10° off, peak 110.1° | **MET, 0.02° off, peak 110.0°** |
| stray: lead-in; from the move's start | 1.38°; 1.20° | 1.38°; 1.19° | **1.62°; 1.66°** |
| forearm's rotation: largest off its reference, lead-in; from the move's start; at the end | – | – | **+3.16° (0.12 s); +2.21° (1.15 s); +0.14°** |
| into bone; between kept pairs; surfaces' overlap (limit 1 mm) | 0.40; 0.68; 0.70 mm | 0.40; 0.69; 0.70 mm | **0.40; 0.70; 0.65 mm** (brachialis in the humerus at 0.30 s; ECRL in ECRB at 1.70 s) |
| work: tissue on the skeleton; line muscles; damping; skeleton gained (unaccounted) | 10.449; 0.648; 0.699; 10.398 J (+0.0001) | 10.439; 0.659; 0.699; 10.400 J (+0.0001) | **10.403; 0.720; 0.730; 10.393 J (−0.0001)** |
| energy ledger: muscles in; bones (bound; contact); elastic; numerical loss; **residual** | +13.453; −10.994 (+0.199); +1.495; +0.882; **−0.317 J** | not run | **+13.577; −10.527 (−0.265); +1.887; +0.460; −0.389 J** |
| iterations; searches | 18,166; 1,027 | 18,904; 1,111 | **24,403; 1,034** |
| assemblies; factorisations; line-search trials | 19,193; 40,081; 64,570 | 20,015; –; 69,019 | 25,437; 56,266; 92,500 |
| steps' wall time (45 W, contended) | 11,149 s | 14,636 s | 13,765 s (40.5 s a step); whole run 14,462 s |
| model-error estimate at 1.70 s: elbow; forearm | −14.7 N·m; – | −15.5 N·m; – | **−19.5 N·m; −0.44 N·m** |
| end activation: BL, BS, BA, BR, PT, ECRL, ECRB | 0.363, 0.224, 0.475, 0.277, 0.080, 0.135, 0.034 | 0.376, 0.232, 0.492, 0.287, 0.083, 0.137, 0.034 | **0.385, 0.239, 0.572, 0.410, 0.124, 0.175, 0.046** |
| end ratios BA/BL; BR/BL (*derived*) | 1.31; 0.76 | 1.31; 0.76 | **1.49; 1.07** |
| end pull: brachialis; BL; BR; PT; ECRL; ECRB | 159.1; 66.9 N; –; –; –; 6.0 | 171.9; 52.9; 44.1; 18.7; 25.5 N; – | **174.6; 73.9; 65.6; 26.9; 28.3; 8.9 N** |
| relaxed triceps at the end: lateral; long; medial (lines 9.5; 5.7; 6.1 N) | 46.3; 9.8; 7.3 N | 42.3; 9.2; 7.4 N | **21.2; 13.6; 15.9 N** |

- **Every check is met.** The elbow ends 0.02° from 110°; its stray stays under 2° (1.62° in the lead-in, 1.66° from
  the move's start, larger than T24's and ST8's); every contact stays under 1 mm; the work balances to −0.0001 J of
  10.4 J; the energy ledger closes (its residual, −0.389 J, is the work of the force each search leaves unbalanced,
  +0.389 J, to the printed digits).
- **The forearm turns, and is brought back.** Nothing but the muscles holds it now. In the lead-in, while the
  activations rise from rest, the grasp's and the flexors' pronating moments turn it to +3.16° at 0.12 s; it swings
  back through −1.9° and settles into an oscillation of about ±2° over 0.4 s that the move keeps up (+2.21° at 1.15 s)
  and the hold damps (+0.14° at the end, turning at −0.02 rad/s). The controller holds the rotation weakly (section
  1.1: about 2.5 N·m/rad), and its activations follow by 15–60 ms. No measurement of a curling subject's forearm
  turn is used to judge the excursion (data request), so it is reported, not tested.
- **The shares moved: BA/BL 1.31 → 1.49, BR/BL 0.76 → 1.07** (C against ST8). **Cause (measured): the bodies'
  moment about the forearm's rotation falls short of their line muscles'** by up to 0.44 N·m from the move's start
  (the tissue −0.08 against the lines' +0.36 N·m at the end: the bodies pronate less, or supinate more, than their
  lines). The held skeleton carried that difference before; free, the forearm must be balanced by the muscles, and the
  controller's estimate about the rotation (−0.44 N·m at the end) asks the line model for more pronation, which it
  takes from the pronating flexors, brachioradialis (0.287 → 0.410) and pronator teres (0.083 → 0.124), with
  brachialis (0.492 → 0.572) to balance the elbow. This is the question tissue round 22 left open ("whether the
  bodies' own forearm moments match their lines' is unmeasured"): they do not. Which bodies fall short, and whether
  the bodies or the lines are right about the rotation, is not separated here (the curl prints the total; the
  per-body moment about the rotation is a next step). The ratios are the controller's, not a measured test; LS1's
  like-for-like tests run the line model (section 1.2) and do not see this.
- **The elbow's model-error estimate grew** (−15.5 → −19.5 N·m at the end): with the pronators working harder the
  bodies deliver less of the elbow moment than their lines at the same activations (brachioradialis's body 65.6 N
  against its line's 75.4 N; brachialis 174.6 against 415.9 N, as before the bodies' largest shortfall).
- **The relaxed triceps** pull less: the lateral head 21.2 N at the end (its line 9.5 N; T24 46.3, ST8 42.3 N), the
  long head 13.6 N, the medial 15.9 N. Over the curls of nearly one model the lateral head's end pull has ranged
  20.6–46.9 N (T22); this one is near the low end. The remeshed shapes and the free forearm both changed; not
  separated.
- **Cost by counts: +29 % iterations against ST8** (24,403 against 18,904), +27 % assemblies, +34 % line-search trials,
  with 1 % fewer searches. Two changes are in it: 15,230 surface vertices against 10,289 (more contact points, ECRB's
  six-fold) and a second free coordinate whose oscillation the tissue follows. Not separated (judgement: both).
- **Bodies beyond the passive curve's measured range at the end** (*measured*, T22's flags): pronator teres 31.8 % of
  its volume (ST8's model: 20.7 % in T24), brachioradialis 7.9 %, ECRL 5.2 %, triceps medial 4.2 %, ECRB 2.9 %,
  brachialis 1.7 %; pronator teres's passive fibre force 44.4 N, 43.2 N of it on the extrapolated curve.
- **The line muscles beside the bodies**: elbow moment −0.14 to +0.68 N·m from the move's start; about the rotation
  −0.14 to +0.51 N·m (supinator to −0.38 N·m), now part of its balance; the held wrist carries at most 0.75 N·m of
  flexion and 0.39 N·m of deviation.

## 6. The workspace, by name

`cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast -- --test-threads=4`, `-j 2`,
each run parsed by name (`target/t23/*-results.tsv`).

| Run | Passed | Failed | Ignored |
|---|---|---|---|
| Base `2686fd67` (before any change) | 1,582 | 60 | 151 |
| After the round (`ecc1581f`, with the recording and the laboratory's re-pin; D1, ST8, C1, own-mesh 8–9, GPU4, C2 merged) | 1,591 | 65 | 158 |
| **Final, after merging `134ba18b`** (own-mesh stage 10, ST9, book W9; `789091fc`) | **1,610** | **83** | **158** |

**Every verdict change, named.**
- *This round:* new and passing `tissue_lift::the_free_forearm_turns_in_the_skeleton_and_its_correction_acts_there_alone`;
  `biomech_labs` `interfaces_remesh::the_laboratory_reproduces_the_chapter` failed on its model-own readouts when the
  laboratory moved to the atlas's own long head, and passes after the re-pin (section 7); no other test changed its
  verdict with the free forearm, the remeshed bodies, the carried coronoid tip or the new recording.
- *From the merges, not this round* (each named in its lane's report): pass → **fail**
  `atlas_shoulder::girdle_moment_arms_compared_with_ackland_2008`, `shoulder_moment_arms_compared_with_ackland_2008`,
  `shoulder_fibre_lengths_with_the_moving_girdle` (own-mesh stage 9's sites); new and failing
  `atlas_arm::the_olecranons_reach_against_the_nine_multis_donors` (stage 9), five `shoulder_capsule` tests (C1, C2);
  fail → **pass** `atlas_forearm::the_biceps_path_length_is_continuous_past_the_radius_shafts_end` (D1),
  `shoulder_sites::shoulder_insertion_distances_against_moatshe_2018` and
  `shoulder_shaft_insertions_against_the_delft_deposit_r54a` (stage 9), `headless::every_lab_renders_as_a_whole_window`
  (stage 9's fix); new and passing: five `capsule_membrane` unit tests, one `kenoma_desktop` workbench test, one
  `shoulder_capsule`; new and ignored: six `shoulder_capsule` and one `tissue_soft` measurement.
- *Within the failing tests, printed values:* every failure message is the base's (compared line by line) except the
  merged lanes' new tests, and `tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`,
  whose body ÷ line moved from 0.848 (11.9°) to **1.043 (60°)** on the remeshed shapes (section 4). LS1's four print
  the same values.
- **No measured test regressed with this round's changes**, so nothing was staged back: `Forearm::Free` and the
  remeshed surfaces are the default.

**After the last merge** (`134ba18b`): the only verdict changes are own-mesh stage 10's new `ackland_parts` tests
(18 failing, 17 passing, by its report) and ST9's two new passes
(`tissue_soft::tests::the_forearms_rings_start_from_the_upper_arms_anterior`,
`tissue_membrane_body::a_layer_bodys_slides_are_removed_and_paired_again`); every other failure prints as before.
Stage 10 and ST9 change neither a default tissue file (`arm_builder --check` and `--volume --check` pass) nor the
default curl's path (ST9's changes act only with the staged skin; stage 10's are trunk origins of the shoulder's
muscles, which the curl's line model does not hold), so the recording stands **(judgement, from the diffs)**.

**The 65 failures before that merge, by name:** the base's 60 (tissue round 24's list) less `atlas_forearm::the_biceps_path_length_is_continuous_past_the_radius_shafts_end`,
`headless::every_lab_renders_as_a_whole_window`, `shoulder_sites::shoulder_insertion_distances_against_moatshe_2018`
and `shoulder_sites::shoulder_shaft_insertions_against_the_delft_deposit_r54a`, plus `atlas_arm::the_olecranons_reach_against_the_nine_multis_donors`,
`atlas_shoulder::girdle_moment_arms_compared_with_ackland_2008`, `atlas_shoulder::shoulder_fibre_lengths_with_the_moving_girdle`,
`atlas_shoulder::shoulder_moment_arms_compared_with_ackland_2008`, `shoulder_capsule::the_capsule_fibre_membrane_is_silent_at_rest_and_in_mid_range`,
`shoulder_capsule::the_capsule_fibre_membrane_rotation_range_against_southgate_2009`,
`shoulder_capsule::the_capsule_lines_rotation_range_against_southgate_2009`,
`shoulder_capsule::the_capsule_membrane_is_silent_at_rest_and_in_mid_range` and
`shoulder_capsule::the_capsule_membrane_rotation_range_against_southgate_2009`.

## 7. Chapters and records

- **Chapters:** `arm/whole-arm-3d.md` (remeshed bodies, 15,230 corners, "Re-recorded (2 December 2026)", the curl's
  paragraphs, the forearm free and the new shares with their cause, the summary), `tissue/muscle-3d.md`,
  `interfaces/remeshing.md` (the laboratory from the atlas's own long head: 1,416 → 2,588 triangles, 3.47 mm, −2.8 %,
  the steps re-measured; what this model leaves out: the bodies now remeshed), `tissue/attachment.md`,
  `muscle/load-sharing.md` (*What is next* 1 done; the new recording's shares and their cause; what it leaves out),
  `solving/line-and-tissue.md`, `solving/inertia.md`, `accuracy/disagreements.md`, the glossary's *held joint* and
  *balanced joint*.
- **Laboratory:** `remesh` reads `models/arm/tissue-atlas-biceps-long.json` (written by the builder); its test
  re-pinned with the earlier values in a comment (model-own).
- **Ledger, book pass, roadmap, data requests (1.T23):** written.

## 8. For the lead and the owner

1. **The bodies and their lines disagree about the forearm's rotation** (section 5): free, the forearm shows the
   bodies pronating 0.44 N·m less than their lines, and the controller buys it back with brachioradialis and
   pronator teres, moving BA/BL to 1.49 and BR/BL to 1.07 (LS1's measured direction is the other way). The next step
   is to print each body's moment about the rotation against its line's and against `ettema1998`'s forearm levers
   (±30°), to find which body (or line) is wrong. Schedule it as the next tissue slice?
2. **The forearm's oscillation.** The controller holds the rotation at about 2.5 N·m/rad (its feedback is an
   acceleration and the rotation's inertia is small), so the forearm swings about ±2° through the move. No
   measurement of a curling subject's forearm turn is used (data request); if one shows people hold it stiller, the
   controller would need a feedback in moment terms for small inertias, which is a change of the task controller.
3. **The held long head now fails high** (1.043 at 60°) because the remeshed surface gives it a 30.4 mm tendon of
   origin; the bar is a model check. A measured tendon-of-origin length would decide it (data request).
4. **Cost.** The curl's iterations rose 29 % (15,230 surface corners, half again as many; a second moving joint). If
   that matters, the contact points could be thinned to the triangles' corners on the coarse cubes; not done.

## 9. Data requests

Listed in `data-requests.md` 1.T23, not sent: the forearm's rotation through a hand-held curl, by sex; the long head
of triceps's tendon-of-origin length, by sex; the coronoid tip by CT morphometry, by sex; the passive viscous damping
of forearm rotation, by sex.

## Sources

Registry ids used: `naito1998`, `grinspan2023`, `ettema1998`, `persad2021`, `cage1995`, `kamineni2015-brachialis`,
`cucchi2022`, `botsch2004` (named by the remesher), `holzbaur2007vol` (the size factors). New sources: none.
