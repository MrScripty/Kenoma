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

<<SUMMARY>>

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
  joint forces at the rotation alone (to 10⁻⁶ N·m). <<FREETEST>>

### 1.2 LS1's four tests re-run

`flexor_sharing.rs` (*measured*, after the merge with D1): **all four still fail**, by construction, as tissue round
22 found: they run the line model's own controller in `naito1998`'s and `grinspan2023`'s tasks with the forearm
already balanced there; neither the curl's controller nor the tissue skeleton enters them. <<LS1>>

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
