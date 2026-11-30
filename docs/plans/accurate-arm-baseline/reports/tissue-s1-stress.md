# Lane S1: one volume law per aggregate, and the stress at cut surfaces

Lane S1 (tissue solver, stress), 2026-11-29. Base `feature/accurate-arm-baseline` at `c2759589` (no content change
since). The lead's task: carry out R34a's plan (`reports/r34a-traction-recovery.md`, section 6): fix the printed
pressure sign, add the known-normal-traction readout, build one volume law per aggregate in the 3-D tissue solve behind
a toggle, validate it on R34a's tube and on the elbow, and make it the default if the default curl still meets its
checks and no measured test regresses.

**Labels.** *Measured* is a number this lane's runs printed (logs in the worktree's `target/s1/`, not committed).
*Derived* says how it was got. **(judgement)** marks a reading no measurement decides. Registry ids are in
`reference/sources/`.

**Power and load.** Every run was at the 45 W limit, beside the NV4, H2m and other lanes' runs (load 5–16 on 24
threads), at most one long run of this lane at a time. Costs are compared by counts; the few wall times are for the
record only.

**Words.**
- *Aggregate*: a whole cube (its *root*) and the cut cubes joined to it within two face steps
  (`biomech::tissue::extension::Aggregation`, after `badia2018-aggregated-unfitted`).
- *Volume law*: a cube's volume energy `V (κ/2)(ln θ)²`, `θ` its mean volume ratio; its derivative is the cube's
  pressure.
- *Tie reaction*: the force a tie exerts to hold its tied node on its root's map: the residual the balance leaves there.
- *Free wall*: a channel's wall with nothing pressing on it, so its normal traction is nil.
- *Hoop stress*: the stress along a channel's wall, around the channel.

## Summary

| Task | Outcome |
|---|---|
| 1. Printed pressure sign | **Already fixed** on the base (`6c645149`, 2026-11-28): the wall-pressed exact pressure is `−p a²/(b² − a²)`. Re-measured: the outside's pressure part with the wall pressed is now 0.044–0.054 tied on 2 to 0.75 mm, not R34a's 0.18–0.19. The test's doc comment now prints the split for both cases (R34a step 0). |
| 2. Known-normal-traction readout | **Built:** `biomech::tissue::stress::{with_known_normal_traction, on_surface, SurfaceStress}` (R34a step 4). On the tube's free wall its hoop stress converges with any solve (tied 1.12 → 0.20, one law per aggregate 1.14 → 0.19 of the load from 2 to 0.5 mm), but on these lattices it is **worse than the recovered hoop stress** (0.12–0.15 at 0.75 mm): it carries the deviator's error about twice. An interim check, not a better reading here. |
| 3. One volume law per aggregate | **Built:** `Solid::with_aggregates` (exact energy, forces and stiffness; the coupling pattern grown by each aggregate; kept bricks carry the aggregates' curvature; `stress::sample` gives each member the aggregate's pressure); `BodySettings::aggregate_volume`; `TISSUE_VOLUME=aggregate|cube`. Seven new tests (derivatives, positive stiffness bit for bit, uniform deformation, single-cube groups bit for bit, pressure, a failing body among several). |
| 4. Validation: R34a's tube | **Converges, as R34a's demonstration did:** free-wall traction error tied with one law per aggregate 0.600, 0.416, 0.230, 0.171, 0.112 of the load on 2, 1.5, 1, 0.75 and 0.5 mm (per cube: 0.586, 0.425, 0.395, 0.357, 0.387; untied 0.582, 0.355, 0.208, 0.146, 0.095); pressure part 0.010 on 0.5 mm (per cube 0.313); tie reactions 0.033 against 0.330, a tenth. Every R34a acceptance bar passes. |
| 4. Validation: the elbow's vein walls | The free walls' traction rms on the arm at rest: **42–68 mmHg** with one law per aggregate on 8, 6, 4 mm (per cube on this base: 61–112 mmHg). Still not a reading: the channels are 2–4 mm across (R34a's judgement holds). |
| 4. Validation: body pulls | The tied spindle on 7.5 mm cubes pulls **0.850** of its line muscle (per cube 0.932; free 0.794), 0.933 on 5 mm (0.943), 0.957 / 0.948 on 3.75 / 3 mm. **The per-cube agreement on coarse cubes was partly the fault's:** `a_spindle_bound_at_its_ends_with_its_outer_nodes_tied_pulls_alike_on_coarse_and_fine_cubes` now fails (0.850 against 0.933), reported, not loosened. |
| 5. Default curl | **MET with its checks** with one law per aggregate: 0.18° off at the end (peak 110.2°), stray 1.60° / 1.76°, into bone 0.50 mm, kept pairs 0.95 mm, surfaces 0.50 mm (limit 1 mm); 18,302 iterations (+9 % on round 21's C, inside P20's spread). **Made the default** and **re-recorded** (`models/arm/recordings/elbow-curl.kenrun`). Measured tests on it pass: the deep veins (2.82 mm, +29.4 %), Ettema's ECRB, Murray's triceps (23.5 mm at 30°). |
| 4. Validation: bodies on 8 mm | Fully active, alone: 1–6 % less pull against their lines (biceps long 0.968 / 0.711, brachialis 1.096 / 0.548, triceps long 0.783 / 0.835 at 11.9° / 90°). |
| Checks | Workspace 1,509 passed, **35 failed** (the base's 32 and three model checks of this lane, honest: two belly spindles, the held long head's settling), 127 ignored; clippy, rustfmt, builder checks, sources, book, labcheck: section 7. |

## 1. The printed pressure sign (task 1)

R34a section 1 found that `crates/biomech/tests/tissue_channel_walls.rs` set the exact pressure with the channel's
wall pressed to `+p a²/(b² − a²)`. The base already carries the fix (`6c645149`, 2026-11-28): `−p a²/(b² − a²)`, with
a comment. Re-run here (the default recovery, the wall pressed, *measured*): the outside's pressure part is 0.044–0.054
of the load tied and 0.002–0.007 untied on 2 to 0.75 mm, no longer the 0.18–0.19 (= 2A/p, *derived* in R34a) the slip
gave. The totals and the assertions were unaffected, as R34a said. R34a's step 0 also asked for the split in the test's
doc comment: it is there now, for both load cases (2 and 0.75 mm, tied per cube and untied).

## 2. The known-normal-traction readout (task 2)

**Built** in `biomech::tissue::stress`:
- `with_known_normal_traction(recovered, normal, pressing) -> Option<SurfaceStress>`: with `s` the recovered stress's
  deviator, it sets the pressure to `p = s_nn + pressing` so that the surface's normal traction is the known one
  (`pressing` positive pushing in: zero on a free surface, the vein's pressure on its wall, a contact's pressure). The
  in-surface stress is then the deviator's. This is the boundary part of the constrained recoveries
  (`wiberg1994-spre`, `rodenas2007-sprc`, `nadal2013-cgfem`) in its simplest form.
- `on_surface(solid, nodal, points, normals, pressing)`: the same at embedded surface points, the nodal stress
  interpolated over each point's cube.
- Unit test: the normal traction is the known one, the deviator and the shear traction are kept, the stress along the
  surface is `s_tt − s_nn − pressing`, a zero normal is refused.

**Measured on the tube** (the free wall, the outside pressed; the hoop stress's rms error over the load against Lamé's
`σ_θθ(a) = −2p b²/(b² − a²)`):

| Cubes (mm) | Recovered: per cube | Recovered: per aggregate | Recovered: untied | Imposed: per cube | Imposed: per aggregate | Imposed: untied |
|---|---|---|---|---|---|---|
| 2 | 0.535 | 0.542 | 0.538 | 1.120 | 1.141 | 1.119 |
| 1.5 | 0.279 | 0.300 | 0.263 | 0.699 | 0.713 | 0.615 |
| 1 | 0.131 | 0.191 | 0.172 | 0.448 | 0.418 | 0.377 |
| 0.75 | 0.147 | 0.126 | 0.113 | 0.280 | 0.294 | 0.258 |
| 0.5 | 0.270 | 0.079 | 0.077 | 0.201 | 0.189 | 0.170 |

- **The imposed reading converges with any solve**, ties or not, per cube or per aggregate (R34a step 4's test;
  asserted for the tied variants from 2 mm).
- **It is the less accurate reading on these lattices** (*measured*): the stress along the wall it gives is
  `s_tt − s_nn`, two parts of the deviator whose errors add (the deviator's normal part alone is 0.10–0.16 of the load
  on 0.75–0.5 mm). R34a's 2-D demonstration went to h = a/20, where its deviator error was 0.045 and the imposed hoop
  0.084; the 3-D test stops at h = a/7 (0.5 mm), where the imposed hoop is 0.17–0.20.
- With one law per cube the recovered hoop stress does not converge (0.13 on 1 mm, 0.27 on 0.5 mm); with one law per
  aggregate it does (0.079 on 0.5 mm).
- **(judgement)** The readout is the interim check the lead asked for, and the better reading only where the volume
  law is per cube and the lattice fine; with one law per aggregate on these lattices the recovered stress is better.
  Neither is a reading at the arm's vein walls (section 4.2).

## 3. One volume law per aggregate (task 3)

### 3.1 What is built

`biomech::tissue::solid::Solid::with_aggregates(roots)` (R34a step 3; the P0 case of `badia2018-mixed-aggregated`'s
aggregate-wise pressure):
- **Groups.** `roots` is `Aggregation::roots` (R34a's step 1: the aggregation already kept them; the arm dropped
  them). Each root and the cubes joined to it **with its bulk modulus** share one law; a cube of another bulk modulus,
  an unreached cube and a root alone keep their own (R34a's judgement). A group of one cube is that cube's own law, bit
  for bit (tested).
- **Energy.** `θ_A = Σ v_c / Σ V_c` over the members' tissue volumes (Gauss volumes × point shares × the cube's weight
  `max(fill, 0.02)`), energy `V_A U(θ_A)`. A member's own evaluation leaves out its volume law
  (`Brick::evaluate_volume_apart`, which also returns `∇²θ_c`).
- **Forces and stiffness** are the exact derivatives: each member's forces and stiffness take its share of the
  aggregate's pressure, `U′(θ_A) V_c ∇θ_c` and `U′(θ_A) V_c ∇²θ_c`; the curvature `(U″(θ_A)/V_A) g gᵀ`, `g = Σ ∂v_c`,
  couples the members and is added over the aggregate's nodes.
- **The positive stiffness** clips each member's stiffness once its share of the pressure is in, and the aggregate's
  one eigenvalue `U″ |g|²/V_A` as a brick's are (`EigenFilter`). `KeptBricks` (was a list of matrices) carries the
  aggregates' curvatures, so the positive stiffness formed from an exact evaluation is the evaluated one bit for bit
  (tested).
- **The pattern** grows by each aggregate's nodes (`Solid::volume_group_nodes`, `System::groups`).
- **Stress.** `stress::sample` gives every member the aggregate's pressure.
- **Elsewhere.** The multigrid's mixed split (`multigrid::mixed`, tests only) keeps a pressure per brick and refuses an
  aggregated solid (`MixedError::Aggregated`). The indefinite-stiffness diagnosis (`indefinite.rs`, `brick_parts`)
  still splits each brick with its own volume law: a diagnostic only, used by no solve. The energy ledger
  (`Solid::assemble`), contact, interfaces, Prony and viscosity terms needed no change: they call the solid's
  assembly or read only its shear and fibre parts.
- **The builder.** `arm_builder`'s overlap relaxation (`tissue_overlap.rs`) builds bodies with `with_spacing`, so the
  flip changed `tissue.json` (`--check` failed). It is pinned to one law per cube, as the committed shapes were
  relaxed: a geometric tool every body and run starts from (**judgement**; re-relaxing with one law per aggregate would
  rebuild every committed body, and the recorded curl ran on the committed shapes). `tissue.json` is unchanged.
- **Arm.** `BodySettings::aggregate_volume` (now on in `with_spacing`); `TISSUE_VOLUME=aggregate|cube` in
  `tissue_lift`, `tissue_muscles`, `solver_cost`, the veins' wall test and `tissue_belly`'s tied spindles.

**Tests** (`crates/biomech/tests/tissue_aggregate_volume.rs`, new, all pass; plus one in `element.rs`):
- the bar's aggregates are well formed (372 cubes, 132 roots, 84 aggregates of several cubes holding 324 cubes);
- a uniform deformation stores the same energy and forces per aggregate as per cube (to 1e-10);
- the energy's directional derivative is the forces' (1e-6), and the forces' is the reduced stiffness's (1e-5);
- the positive stiffness from the kept bricks is the evaluated one, bit for bit;
- single-cube groups give the plain body bit for bit, and a bad root is refused;
- members carry the aggregate's pressure, others their own;
- a system whose later body fails reports that body's error. The first curl attempt found this bug: when a later body
  fails, the threaded evaluation hands an aggregated body no responses, and the aggregated sum must then defer, as the
  plain sum does;
- the brick without its law, plus `V U(θ)` from its `θ`, `∇θ` and `∇²θ`, is the brick with it; and `∇²θ` is the
  derivative of `∇θ`.

### 3.2 The tube (R34a's 3-D test; `measure_the_traction_on_a_channels_wall_as_the_cubes_shrink`)

The free channel wall (the outside pressed), the default recovery, rms errors over the load; the tie reactions on the
channel's side as a traction over the load; Newton iterations (*measured*; 0.5 mm with `TUBE_CUBES=0.0005`):

| Cubes (mm), h/a | Per cube: traction, pressure, deviator | **Per aggregate: traction, pressure, deviator** | Untied: traction, pressure, deviator | Tie reactions: per cube, per aggregate | Iterations: per cube, per aggregate |
|---|---|---|---|---|---|
| 3, 0.86 | 1.568, 0.520, 1.057 | 0.869, 0.022, 0.847 | 1.567, 0.518, 1.058 | 0, 0 | 4, 4 |
| 2, 0.57 | 0.586, 0.044, 0.546 | **0.600, 0.030, 0.571** | 0.582, 0.038, 0.545 | 0.191, 0.108 | 4, 4 |
| 1.5, 0.43 | 0.425, 0.073, 0.357 | **0.416, 0.042, 0.377** | 0.355, 0.043, 0.312 | 0.386, 0.248 | 4, 4 |
| 1, 0.29 | 0.395, 0.207, 0.224 | **0.230, 0.017, 0.215** | 0.208, 0.015, 0.194 | 0.483, 0.069 | 4, 4 |
| 0.75, 0.21 | 0.357, 0.234, 0.137 | **0.171, 0.014, 0.159** | 0.146, 0.015, 0.132 | 0.401, 0.081 | 4, 4 |
| 0.5, 0.14 | 0.387, 0.313, 0.103 | **0.112, 0.010, 0.104** | 0.095, 0.008, 0.088 | 0.330, 0.033 | 4, 4 |

- **R34a's acceptance, every bar (asserted; the untied bars, none loosened):** the error falls with every refinement
  from 2 mm and is under 0.2 on 0.75 mm (0.171); the pressure part falls from 1.5 mm on (0.042, 0.017, 0.014); the tie
  reactions are below the per-cube ones on every lattice from 1.5 mm (a tenth on 0.5 mm); the untied results are
  unchanged (the untied rows equal the base's to the printed digits); the ledger's tests pass (section 7).
- **As in the 2-D demonstration** (R34a section 3: one law per aggregate 0.334, 0.150, 0.072, 0.050, 0.035 on h/a 0.4
  to 0.05, a little above the free nodes on coarse lattices, converging about as h, the tie reactions about a tenth of
  the plain ties'). The 3-D tube shows the same: within 0.02–0.06 of the untied error, falling about as h (0.230 →
  0.112 as h halves from 1 mm), the pressure part 0.01, the reactions a tenth. The 3-D lattices stop at h/a 0.14 (the
  demonstration went to 0.05).
- The pressed surface (the outside here) is read within 0.01–0.06 of the load on 3 to 0.75 mm in every variant, and
  0.07–0.13 on 0.5 mm in all three (per cube the most): a rise with refinement at the pressed surface in every variant,
  not studied here.
- With the wall pressed instead, the same picture: per aggregate 0.604, 0.425, 0.250, 0.173, 0.130 on 2 to 0.5 mm,
  against per cube 0.588, 0.429, 0.408, 0.355, 0.402 and untied 0.583, 0.367, 0.224, 0.151, 0.107.

## 4. On the elbow (task 4)

### 4.1 The bodies' pull (`tests/tissue_belly.rs`; the ties' purpose)

`measure_the_spindle_with_its_outer_nodes_tied` and the spindle tests with `TISSUE_VOLUME=cube|aggregate` (*measured*;
body ÷ line, the spindle bound at the corners of its end cubes, each cube's energy over its tissue, fully active at
0.85 of optimal length):

| Cubes | Free | Tied, per cube | **Tied, per aggregate** |
|---|---|---|---|
| 7.5 mm | 0.794 | 0.932 | **0.850** |
| 5 mm | 0.909 | 0.943 | **0.933** |
| 3.75 mm | 0.930 | 0.968 | **0.957** |
| 3 mm | 0.931 | 0.956 | **0.948** |

- **The ties' gain on coarse cubes was in good part the fault's.** With a law per cube, the tied aggregate's extra
  volume conditions stiffened the cut layer as locking does, and on 7.5 mm cubes that made up most of the strands' loss
  (tied 0.932, free 0.794). With one law per aggregate the tied spindle pulls 0.850: the ties still add 0.056; the
  over-constraint no longer adds its 0.082. On finer cubes the two agree within 0.01.
- With each cube's energy over the whole cube instead of its tissue, the same shows more strongly: tied 0.839 per cube,
  0.684 per aggregate, free 0.666 on 7.5 mm.
- **Honest failure (the owner's rule on fault passes):**
  `a_spindle_bound_at_its_ends_with_its_outer_nodes_tied_pulls_alike_on_coarse_and_fine_cubes` asks the tied spindle to
  pull within 0.02 on 7.5 and 5 mm and above 0.93 on both: per aggregate 0.850 and 0.933, so it **fails**. Its bars
  compare the body with its own one-dimensional muscle (a model check, not a measurement); they are not loosened, and
  its comment records why it now fails. `tissue_belly`'s `tied()` follows the arm's default (`TISSUE_VOLUME=cube` for
  the old law). The other belly tests pass both ways; the belly law's worst tied spindle error is 0.044 active and
  0.008 passive per aggregate, against 0.015 and 0.010 per cube.

### 4.2 The veins' channel walls on the arm (`tests/veins.rs`, `measure_the_wall_traction_as_the_walls_cubes_shrink`)

The five walled bodies on cubes of their own, the others on 8 mm, static at rest, the walls free (one way), so the
traction must be nil. Faces' area-weighted rms and its two parts, mmHg (*measured*, this base,
`TISSUE_PATH=surfaces=volume`):

| Walled cubes | Nodes | Per cube: traction, pressure, deviator | **Per aggregate** | Stations' mean (per cube; per aggregate) | Iterations / factorisations (per cube; per aggregate) |
|---|---|---|---|---|---|
| 8 mm | 3,674 | 61.1, 127.7, 96.7 | **42.3, 116.4, 96.9** | −308 to +76; −305 to +36 | 143 / 311; 161 / 352 |
| 6 mm | 6,489 | 111.5, 174.6, 128.0 | **45.4, 137.9, 130.6** | −334 to +226; −292 to +60 | 565 / 1,133; 475 / 977 |
| 4 mm | 15,565 | 76.0, 144.7, 101.7 | **67.7, 149.0, 108.4** | −672 to +164; −662 to +115 | 265 / 558; 259 / 542 |

- The traction falls by 11–59 %, the pressure part by up to 21 % (it rises 3 % on 4 mm); the deviator part is
  unchanged. **Neither converges**: a channel 2–4 mm across is not resolved by 4–8 mm cubes, as R34a judged, and this
  measures it. The vein's pressure stays the channel term's (NV §2.2). The per-cube numbers are far below
  neurovascular round 2's 196–323 mmHg on an earlier base; this table's per-cube column is the like-for-like one.
- The stress at cut surfaces elsewhere in the arm is not compared with anything; the tube is the evidence that one law
  per aggregate converges where the per-cube law did not.

### 4.3 The arm's bodies against their lines

`tissue_muscles.rs` `measure_single_muscles_beside_their_line_muscles` (acceptance claim A7's measurement) with
`TISSUE_SPACINGS=0.008 TISSUE_ANGLES=11.9,90 TISSUE_ACTIVATIONS=1.0`, the case of the module's step 8 (each body alone,
fully active, 8 mm cubes), both ways (*measured*):

| Body, elbow | Pull ÷ line: per cube | **per aggregate** | Moment ÷ line: per cube | **per aggregate** | Cubes' volume ratios: per cube | per aggregate | Iterations a step: per cube, per aggregate |
|---|---|---|---|---|---|---|---|
| biceps long, 11.9° | 0.987 | **0.968** | 0.962 | **0.935** | 0.944–1.092 | 0.173–2.371 | 9.0, 9.4 |
| biceps long, 90° | 0.729 | **0.711** | 0.561 | **0.546** | 0.976–1.127 | 0.547–1.567 | |
| brachialis, 11.9° | 1.168 | **1.096** | 0.888 | **0.832** | 0.814–1.149 | 0.109–2.561 | 21.3, 14.6 |
| brachialis, 90° | 0.557 | **0.548** | 0.546 | **0.525** | 0.827–1.124 | 0.224–2.112 | |
| triceps long, 11.9° | 0.815 | **0.783** | 0.918 | **0.886** | 0.983–1.028 | 0.650–1.565 | 4.4, 5.0 |
| triceps long, 90° | 0.871 | **0.835** | 0.505 | **0.491** | 0.890–1.062 | 0.699–1.721 | |

- **The bodies pull 1–6 % less** against their lines with one law per aggregate (0.711–1.096 against 0.729–1.168 on
  this base; the module's quoted 0.78–1.09 is an older base's). The step's claim (the ties raise the pull from the free
  nodes' 0.61–0.70) is not re-measured free here.
- **A cut cube's own volume ratio is no longer held near 1**: 0.11–2.56 per aggregate against 0.81–1.15 per cube. Only
  the aggregate's mean is held. **(judgement)** This is the method (a cut cube's tied corners follow its root's map
  continued outward, up to two cubes, with shape functions up to 4 in size), and such cubes hold little tissue (their energy is
  weighted by it); but a passive body's fibre stretch in them feeds the steep extrapolated part of the passive curve,
  which may be why the relaxed lateral triceps pulls more in the curl (section 5).

## 5. The default curl (task 5)

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near`, `TISSUE_VERBOSE=1`,
`TISSUE_VOLUME=aggregate`, 8 threads, 45 W, load 5–16. Against tissue round 21's recorded run C (the same model but
for the volume law; `5f69f643`):

| | Round 21 C (per cube; recorded until now) | **S1 (per aggregate; recorded)** |
|---|---|---|
| claim | MET, 0.05° off | **MET**, 0.18° off at the end, peak 110.2° |
| stray: lead-in; from the move's start | 1.52°; 1.55° | 1.60°; 1.76° |
| into bone; between kept pairs; surfaces' overlap (limit 1 mm each) | 0.40; 1.00; 1.00 mm | **0.50; 0.95; 0.50 mm** (triceps long in lateral at 0.55 s; triceps lateral in the humerus at 1.02 s) |
| iterations; searches | 16,817; 1,223 | 18,302; 1,254 |
| assemblies; factorisations; line-search trials | 18,040; 38,712; 39,646 | 19,556; 42,081; 43,470 |
| iterations per stretch: to 0.66 s; 0.9–1.1 s; last 0.3 s; the steps in all | 3,921; 1,356; 1,831; 10,112 | 3,947; 1,924; 1,081; 10,256 |
| model-error estimate at 1.70 s | −20.3 N·m | −18.7 N·m |
| end activation: BL, BS, BA, BR, ECRL | 0.377, 0.231, 0.608, 0.424, 0.192 | 0.353, 0.216, 0.569, 0.399, 0.182 |
| end pull: brachialis; relaxed lateral triceps (its line) | 207.1; 53.2 N (8.8 N) | 171.5; **85.7 N** (8.8 N) |
| relaxed long; medial triceps at the end (lines) | 11.1 (5.7); 9.8 (4.4) N | 8.9 (5.7); 11.0 (4.4) N |
| work: tissue on the skeleton; line muscles beside; skeleton gained (unaccounted) | 10.256; 0.855; 10.413 J (+0.0001) | 10.238; 0.897; 10.428 J (+0.0001) |
| steps' wall time (45 W; other loads, not comparable) | 5,293 s | 6,722 s |

- **The claim holds with every check**, the contact further inside its limit than C's (kept pairs 0.95 against 1.00,
  surfaces 0.50 against 1.00 mm). **The default is now one law per aggregate**, and
  `models/arm/recordings/elbow-curl.kenrun` is this run (35 frames). It ran the committed default's code, the
  setting's value aside; the base did not change during the lane.
- **Cost** (counts): +9 % iterations, +8 % assemblies, +9 % factorisations, +10 % line-search trials, inside P20's
  run-to-run spread of about a fifth. At the curl's first balance (`solver_cost`, `TISSUE_PATH=near,diagnose`,
  `SOLVER_STOP=first`) the factor `L` has 1–18 % more entries with minimum degree (2.93–3.96 M against 2.90–3.46 M) and
  the matrix 2–5 % more; that balance took 625 iterations and 1,290 factorisations against 359 and 760 (6 searches
  against 4): the aggregated first balance is the harder one.
- **What moved** (*measured*; **(judgement)** on the cause): the relaxed lateral triceps' body pulls 85.7 N at the end
  against round 21's 53.2 N and its line's 8.8 N. With one law per aggregate a cut cube may change its own volume within
  its aggregate's, so the stretched passive body can spread its fibre stretch further onto the steep part of
  `persad2021`'s curve. This is round 21's open mismatch (×6 then, ×10 now), not a measured check. The flexors' end
  activations are 6 % lower.

## 6. Measured tests on the new default

| Test | Before (round 21 / the base) | S1 default | Verdict |
|---|---|---|---|
| The default curl (motion, stray, contact ≤ 1 mm) | MET | MET (section 5) | holds |
| `veins::measure_the_deep_veins_on_their_channel_walls` (`shima1992` 2.7 ± 0.75 mm; `cappelletti2022` 27.2–41.8 %) | 2.82 mm; +29.4 % | 2.82 mm; +29.4 % | passes |
| `tissue_muscles::the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do` (`ettema1998`) | +4.2 / +4.9 / +4.7 mm | +4.2 / +5.1 / +4.7 mm (70.2, 68.0, 65.1 N) | passes |
| `tissue_muscles::the_three_heads_of_triceps_turn_the_elbow_as_murrays_ten_arms_do` (`murray2002`) | peak 23.5 mm at 30° (22.6, 20.8, 18.6, 16.5, 12.3 mm at 44–120°) | peak **23.5 mm at 30°** (22.8, 20.8, 18.7, 16.0, 10.8 mm at 44–120°; 1,036 s) | passes |

- **No measured test regresses.** The workspace's measured failures are the base's (section 7).
- **Not re-run:** T-B1 (`measure_the_triceps_tendon_on_the_olecranon_in_the_recorded_curl`, failing on the base, waits
  for ST2/ST3); ECRB's staged curl (round 21's next step waits on the triceps' as-built overlap); the nerves' and
  `mihata2025`'s ignored measurements on the new recording (the non-ignored nerves tests read it: section 7).

## 7. Checks

On the branch at `3f5a05fa` (the default flipped and the curl re-recorded), 45 W, before the final merge:
- **Workspace tests** (`cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast`):
  **1,509 passed, 35 failed, 127 ignored.** 32 are the base's (H2l's list: `atlas_arm` ×3, `atlas_forearm` ×7,
  `atlas_shoulder` ×1, `carpus_round4` ×1, `carpus_round5` ×1, `carpus_round6` ×2, `flexor_sharing` ×4, `grasp` ×1,
  `hand_h2` ×1, `hand_h2_grip` ×5, `joint_round20` ×2, `nerves` ×2 (Mihata, 6.38 % against the base's 6.39 % on the
  new recording, and 0.10 %), `biomech_labs` `arm_catchup` ×1, `kenoma_desktop` `headless` ×1, environmental). **Three
  are this lane's, all model checks, none against a measurement:**
  1. `tissue_belly` `a_spindle_bound_at_its_ends_with_its_outer_nodes_tied_pulls_alike_on_coarse_and_fine_cubes`:
     0.850 and 0.933 against "within 0.02, above 0.93" (section 4.1). **Honest failure** (a fault pass before).
  2. `tissue_belly` `a_spindle_with_belly_fibres_pulls_nearly_as_its_one_dimensional_muscle_…`: tied, 4.4 % short
     fully active (bar 2 %; it was 1.5 % per cube) and 0.8 % relaxed (bar 1.5 %). **Honest failure**, same cause.
  3. `tissue_muscles` `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`: the relaxed long head
     on 5 mm at 11.9° still creeps by 0.38 % a step after the loop's 20 steps of 50 ms (bar 0.1 %); per cube it settled
     in 3 steps. Its other bars pass: half active it pulls 0.857 and 0.986 of its line (bars 0.85–1; per cube 0.892,
     0.968), its volume changes 0.12–0.16 %, it stays 0.17 mm from bone. **(judgement)** The relaxed body settles more
     slowly now that its cut cubes' volumes are free within their aggregates (the same softening); whether it settles
     with more steps is not measured. Reported, not changed.
  Every test that reads the recording passes but the base's two `nerves` failures (`bone_strain`, `kenoma_desktop`'s
  replay, the nerves' recording test).
- **Ignored measurements run** (sections 3–6): the tube (passes, every new bar), the belly spindle both ways, the curl
  (MET), the veins' walls both ways, the deep veins on their walls (passes), Ettema's ECRB (passes), Murray's triceps
  (passes), the single bodies both ways.
- `cargo clippy --profile measure --features biomech/parallel -p biomech -p biomech_arm -p arm_builder --tests` and
  `cargo clippy -p biomech --tests` (without `parallel`): clean. `rustfmt --check` on every changed file: clean.
- `arm_builder --check` and `--volume --check` (measure-profile binary): pass, once the relaxation was pinned to one law per cube (section 3.1; before the pin `--check` failed: `tissue.json` differed).
- `python3 tools/book/sources.py check`: 2,492 sources ok. No new source: every id used is registered (`r34a.toml`,
  `badia2018-aggregated-unfitted`).
- `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed. Proofs not touched.
- **After the final merge** (`feature/accurate-arm-baseline` at `9e3521ff`: hand rounds H2m–H2o, neurovascular
  round 4, ligament round LG1; conflicts only in the ledger, the book-pass list and the roadmap's step 10, both sides
  kept): workspace **1,514 passed, 39 failed, 129 ignored**: LG1's 36 (its 33 and its own 3: `real_elbow`
  ×1, `joints` ×2; with H2m's `grasp` grip and NV4's two Mihata wrist tests among the 33) and this lane's same 3.
  Clippy clean; `arm_builder --check` and `--volume --check` pass; sources 2,510 ok; book built; labcheck 113 / 0.
- **After a second merge** (the base at `1fda5f60`: hand round H2p, own-mesh stage 3; conflicts only in the ledger
  and the book-pass list): workspace **1,516 passed, 39 failed, 129 ignored** (the base's 36, its hand failures
  renamed by H2p, and this lane's same 3); both builder checks pass.
- **The recording predates the merge.** The base's `arm.json` moved with H2m–H2o (the hand's line muscles beside the
  bodies); `elbow-curl.kenrun` is the pre-merge run that confirmed the default. Every test reading it passes but the
  base's own failures. Re-recording on the merged base is a further 1.5–2 h run: the lead's call, as in round 21.
- **Disk:** the measure profile only (about 1–2 GB under this worktree's `target/`); the shared disk went from 74 to
  47 GB free with the other lanes' work.

## 8. For the owner

1. **The bodies' pull on coarse cubes.** One volume law per aggregate removes the spurious pressure at cut surfaces,
   but it also removes a stiffening that had been hiding part of the cut layer's loss of pull: the tied spindle on
   7.5 mm cubes pulls 0.850 of its line muscle (0.932 with a law per cube), and the arm's bodies on 8 mm pull 1–6 %
   less (section 4.3). Three model checks now fail honestly (section 7). Is the remaining shortfall on coarse cubes to
   be won back by finer cubes for the bodies (5 mm: 0.933), or should a later round revisit how the cut layer is
   held (weak aggregation or a ghost penalty, R34a ranks 4 and 5), knowing that both cost solver time?

## 9. How to resume

- The bodies against their lines on 8 and 5 mm cubes, half and fully active, per aggregate
  (`measure_single_muscles_beside_their_line_muscles`), and the held test's settling (does the relaxed long head settle
  with more steps?).
- The relaxed lateral triceps' 85.7 N in the curl against its line's 8.8 N (round 21's item 2, now larger).
- The readout (`stress::on_surface`) in the veins' wall reader beside the recovered traction, if NV wants the stress
  along a wall.
- `outer_faces.rs`, `layer_contact.rs`, `attached.rs` and `coupled.rs` were checked by reading: they evaluate solids
  through `Solid`'s assembly and needed no change. The pressed surface's rise at 0.5 mm in the tube (every variant) is
  not studied.

## Sources

Registry ids used: `badia2018-aggregated-unfitted`, `badia2018-mixed-aggregated`, `wiberg1994-spre`,
`rodenas2007-sprc`, `nadal2013-cgfem`, `eby2015`, `persad2021`, `murray2002`, `ettema1998`, `shima1992`,
`cappelletti2022`. New sources: none.
