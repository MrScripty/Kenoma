# Bone round 1 (lane B1): beam strain in the long bones, and the hand-position error budget

Built on 2026-11-18 from R18f's recommendation (`r18f-bone-tissue.md` sections 4.6 and 8, approved by the owner on 2026-11-18). The bones stay rigid in the dynamics. After a run, a post-processor works out the strain in the humerus, ulna and radius at each step, and how far the hand would move if the bones bent and twisted. Nothing in the dynamics changed, so every run is unchanged bit for bit; no toggle was needed.

**Labels**, as in R18f: "computed here" is arithmetic in the new code or its tests. **(judgement)** marks a choice no source makes.

## Summary

1. **Built.**
   - `biomech::bone` holds the general mechanics (WebAssembly-safe, no I/O):
     - [`section`](../../../../crates/biomech/src/bone/section.rs): the bone's sections, cut from its closed atlas surface;
     - [`beam`](../../../../crates/biomech/src/bone/beam.rs): strain and deflection;
     - [`loads`](../../../../crates/biomech/src/bone/loads.rs): the force and moment on each section, in any state of a skeleton;
     - [`material`](../../../../crates/biomech/src/bone/material.rs): cortical bone.
   - `biomech_arm::bone_strain` applies it to the arm.
   - Tests are in `crates/biomech_arm/tests/bone_strain.rs` and in the modules.
2. **Agreement with R18f.**
   - Every section property agrees with `r18f_bones.py`: the volumes, lengths, midshaft areas, perimeters, second moments, cortical shares and Bredt constants of the humerus, ulna and radius.
   - R18f's 2 kg hold, computed R18f's way on these sections, gives **625.5 and 920.4 microstrain** (R18f 625 and 920). It gives 0.695° and 1.222° of rotation and 7.84 mm at the hand (R18f 0.69°, 1.22°, 7.8 mm).
   - Through the whole post-processor the same hold gives 662 and 789 microstrain and 8.38 mm. That is within 15 % of R18f. The differences come from the real posture and the direction of bending.
3. **The committed 2 kg tissue curl** (`models/arm/recordings/elbow-curl.kenrun`), central values:
   - peak shaft strain −529 microstrain in the humerus and −1054 in the forearm (ulna, at 0.60 s);
   - that is 26 % and 53 % of the 2000-microstrain in vivo ceiling, and 5–11 % of yield;
   - the hand moves at most **3.7 mm** from where rigid bones put it.
4. **The line model's own curl:** −451 and −772 microstrain, and 4.4 mm at the hand.
5. **Range of the result.** With thin walls and E 14 GPa ("soft") it rises to 1731 microstrain and 5.9 mm. With thick walls and E 22 GPa ("stiff") it falls to 792 microstrain and 2.5 mm.
6. **Every value is below the measured ceiling,** as it should be for a 2 kg curl.
7. **Twist.** In this posture the forearm's displacement comes mostly from twist about its axis. That twist is an upper bound (section 4.3).

## 1. What was built

### 1.1 Sections (`biomech::bone::section`)

R18f's method, so that the numbers can be checked against its script (`tools/research/r18f/bone_geometry.py`, `r18f_bones.py`).

- **Surfaces.** The surfaces are the atlas files themselves: BodyParts3D release 4.0, `FJ3368` (humerus), `FJ3391` (ulna) and `FJ3349` (radius), CC BY 4.0, `bodyparts3d-2009`.
  - The test checks each file's sha256 against `models/atlas/bodyparts3d/manifest.json`.
  - `bone_strain::atlas_bone` converts atlas millimetres to world metres as `arm_builder` does, welds vertices within 1e-4 mm, and drops collapsed triangles.
  - `section::solid` refuses a surface that is not closed and consistently oriented.
- **Long axis.** The long axis is the axis of least inertia of the solid. For the forearm it is the axis of the ulna and radius filled together. It is turned to point from the proximal joint to the distal joint.
- **Stations.** There are 61 stations, from 2 % to 98 % of the segment's length. Each is a plane square to the axis (`geometry::section::plane_section`).
  - A section's area and perimeter are summed over every curve of the cut. Its centre and second moments are those of the largest curve (R18f).
- **Hollow section.** A cortex of thickness `t` lies inside the outline: `A_c = P t − π t²`, and `I_tube = I (1 − s⁴)` with `s = √(1 − A_c / A)`.
  - The wall is 4.4 mm in the humerus (`tingart2003`, 4.4 ± 1.0 mm) and 2.5 mm in the ulna and radius (R18f judgement, 1.5–3.5). It covers 20–80 % of the length (`drew2019`'s range), tapers over the next 10 %, and ends in a 1 mm shell (judgement, 0.5–2).
- **Torsion.** Two torsion constants are available: Bredt's thin closed tube `4 A_m² t / P_m` (softer) and the hollow polar moment (stiffer).

### 1.2 Section loads (`biomech::bone::loads`)

- **Free body.** At each station the arm is cut in two. The part beyond the plane (the rest of the segment's bones and every body further out) is a free body.
  - The force and moment the proximal part exerts across the cut balance three things on that part: the muscles' pulls, the weight, and d'Alembert's inertial force `−m a`.
  - That is the same as the distal joint's reaction plus the loads on the cut-off piece of bone. The joint reaction itself is also reported: it is the cut before the segment, muscles excluded.
- **Muscle forces.** Muscles pull where their paths touch a bone: at fixed points and at the two tangent points of every wrap (`path_point_forces`).
  - The test `the_point_forces_of_every_path_sum_to_its_link_forces` checks, for all 45 muscles in two poses, that these forces sum link by link to the path's own forces to 1e-12.
- **Mass.**
  - Each segment link's mass is spread along a line parallel to the bone axis through the link's centre of mass. Its density varies linearly, so that the mass and centre of mass are exact.
  - Bodies beyond the segment keep their full inertia. Each is replaced by six equal point masses on its principal axes (an *equimomental* set: same mass, centre of mass and inertia).
- **Accelerations.** Accelerations are the skeleton's own: `a = J q̈ + q̇ᵀ(∂²p/∂q²)q̇`, by central differences of the kinematics along `q̈` and `q̇`.
- **Check against inverse dynamics.** In 35 states of the line curl, the moment across the elbow about its axis matches the joint's damping torque to within 0.0038 N·m, against muscle torques of up to 8.0 N·m. The residual is the forearm's inertia across the bone, which the line distribution leaves out.

### 1.3 Strain and the error budget (`biomech::bone::beam`)

- **Strain.** Euler–Bernoulli: `ε(y) = N / (E A_c) + g · y`, with `E S g = axis × M`.
  - In the forearm both bones share one curvature and bend each about its own centre (R18f's parallel beams). Axial force is shared by cortical area and torque by torsion constant.
  - Shear strain is the torsional part plus the thin-tube shear-force part, `2 V / (G A_c)`.
  - A principal strain is also reported, `|ε|/2 + √((ε/2)² + (γ/2)²)`, without Poisson's contraction.
- **Error budget.** The curvature vector `κ = g × axis` plus the twist rate `T / (G J)` give the rotation of each section relative to the next. The moment-area integral
  `δP = ∫ [(κ + φ' axis) × (P − c) + ε₀ axis + γ̄] ds`
  gives the displacement of the hand's grip (landmark `grip`). The humerus and forearm parts are added.
- **Material.** `CorticalBone::central()` is E 17.9 GPa along the shaft, 10.1 GPa across it, and G 3.3 GPa. It yields at 0.67 % in tension, 0.98 % in compression and 0.87 % in shear (`morgan-bone-2018` Table 1, full). The transverse modulus is carried for the elastic bone; beam theory does not use it.
- **Ceiling.** `IN_VIVO_CEILING` is 2000 microstrain (`burr1996`, `foldhazy2005`, abstracts).
- **Assumption sets.** `BoneAssumptions` holds three sets:

| Set | Humerus wall | Forearm wall | End shell | E along | G | Torsion |
|---|---|---|---|---|---|---|
| central | 4.4 mm | 2.5 mm | 1.0 mm | 17.9 GPa | 3.3 GPa | Bredt |
| soft | 3.4 | 1.5 | 0.5 | 14 | 3.3 | Bredt |
| stiff | 5.4 | 3.5 | 2.0 | 22 | 6.07 | polar |

### 1.4 Hooks in shared files

- `crates/biomech/src/path.rs`: `MusclePath::world_obstacle` is now `pub(crate)`. That is a visibility change only.
- `crates/biomech/src/lib.rs` and `crates/biomech_arm/src/lib.rs` each gained one `pub mod` line.
- No model file, `arm.json`, tissue path, joint or carpus file was touched.

## 2. Agreement with R18f's script

From `the_atlas_sections_match_r18f` and `the_two_kilogram_hold_matches_r18f_on_these_sections`:

| Quantity | Humerus (here / R18f) | Ulna | Radius |
|---|---|---|---|
| Volume (cm³) | 155.62 / 155.6 | 38.255 / 38.25 | 39.392 / 39.39 |
| Length (mm) | 309.43 / 309.4 | 255.11 / 255.1 | 237.60 / 237.6 |
| Midshaft area (mm²) | 326.95 / 327.0 | 112.06 / 112.1 | 112.87 / 112.9 |
| Midshaft perimeter (mm) | 65.77 / 65.8 | 40.30 / 40.3 | 41.34 / 41.3 |
| Solid I_min / I_max (mm⁴) | 7291 / 10228, the same | 681 / 1564, the same | 701 / 1600, the same |
| Cortical share | 0.699 / 0.70 | 0.724 / 0.72 | 0.74 / 0.74 |
| Bredt J (10⁴ mm⁴) | 1.328 / 1.33 | 0.138 / 0.138 | 0.132 / 0.132 |

| R18f's 2 kg hold (section 4.3), computed R18f's way | Here | R18f |
|---|---|---|
| Lever, elbow to the hand's centre of mass (current `arm.json`) | 0.3141 m | 0.314 m |
| Humerus rotation | 0.695° | 0.69° |
| Humerus peak shaft strain | 625.5 microstrain | 625 |
| Forearm rotation, elbow to wrist | 1.222° | 1.22° |
| Wrist deflection | 2.581 mm | 2.58 |
| Forearm peak shaft strain | 920.4 microstrain | 920 |
| Hand displaced | 7.84 mm | 7.8 |
| Humerus twist per N·m over the diaphysis, Bredt / polar | 0.243° / 0.202° | 0.24° / 0.20° |

R18f's script itself no longer runs. `arm.json` has changed since R18f (separate ulna and radius masses, among others), and the script stops at its sha256 check. Its geometric values do not depend on `arm.json`, and the test reproduces them from the atlas files directly.

## 3. The same hold through the whole post-processor

`the_whole_post_processor_holds_two_kilograms_near_r18f`:

- **Set-up.** Every body is made nearly massless, so only the 2 kg weight loads the arm. The elbow is at 90° and no muscle pulls.
- **What differs from R18f's hand calculation.** The atlas humerus hangs a little forward of vertical. Bending goes in whatever direction the load bends the bone, not only anteroposterior. The forearm is cut square to the axis of the two bones together, not each bone along its own axis.

| | Post-processor | R18f |
|---|---|---|
| Humerus peak shaft strain | +662 / −479 microstrain (at 0.74 of its length) | 625 |
| Forearm peak shaft strain | +715 / −789 microstrain (ulna, 0.55) | 920 |
| Humerus rotation (bending and twist) | 0.824° (twist −0.384°) | 0.69° (bending only) |
| Forearm rotation | 1.370° (twist −0.517°) | 1.22° |
| Hand displaced | 8.38 mm (humerus 4.35, forearm 4.34) | 7.8 |
| Elbow reaction | 19.6 N (the weight; checked to 1e-3 N) | — |

- **Twist.** R18f had no twist. Here the grip lies off both bones' axes, so the weight also twists them.
- **The forearm's lower peak** comes from cutting both bones in one plane. This puts more of the radius's broad distal shaft into the section at the same station.
- **Linearity.** Twice the load gives exactly twice the displacement (checked to 1e-6).

## 4. The 2 kg curls

Each recorded state was analysed:

- **The tissue curl.**
  - The elbow angle comes from each frame (35 frames, every 0.05 s). Speed and acceleration come from central differences.
  - Each body's recorded pull is applied along the line muscle of the same name, in the nine-muscle line model the run was made with (`line_definition`, every joint but the elbow held, 2 kg at `grip`).
- **The line curl.** `tissue_elbow::line_curl` (the plan of `atlas_lift.rs`, 20° to 110° in 1 s, RK4 at 1 ms), sampled every 5 ms (341 states). Speeds are as integrated; accelerations come from central differences of the speeds.

### 4.1 Peaks (shaft, 25–75 % of each bone's length)

| Run, set | Humerus peak | Forearm peak | Largest shear (humerus / forearm) | Hand error, peak | Rotation, humerus / forearm | Twist, humerus / forearm |
|---|---|---|---|---|---|---|
| Tissue curl, central | −529 µε at 0.60 s | −1054 µε at 0.60 s (ulna) | 470 / 594 µε | 3.74 mm at 1.00 s | 0.53° / 1.44° | −0.53° / −1.35° |
| Tissue curl, soft | −753 | −1731 | 525 / 764 | 5.90 | 0.71° / 2.08° | −0.58° / −1.84° |
| Tissue curl, stiff | −409 | −792 | 300 / 419 | 2.50 | 0.26° / 0.82° | −0.19° / −0.44° |
| Line curl, central | −451 at 1.25 s | −772 at 0.61 s (ulna) | 439 / 461 | 4.40 at 0.72 s | 0.65° / 1.21° | −0.53° / −0.99° |
| Line curl, soft | −639 | −1269 | 480 / 598 | 5.68 | 0.85° / 1.81° | −0.59° / −1.34° |
| Line curl, stiff | +349 | −580 | 283 / 318 | 2.78 | 0.38° / 0.70° | −0.19° / −0.33° |

**Against the ceiling.** Against the 2000-microstrain in vivo ceiling (central), the tissue curl reaches 26 % (humerus) and 53 % (forearm), and the line curl 23 % and 39 %. The soft forearm in the tissue curl reaches 87 %. Against yield (0.67 % tension, 0.98 % compression) every peak is under 11 % (central) and 18 % (soft).

**The tissue curl's forearm peak.** It comes at 0.60 s (elbow 47°), where the recorded pulls are largest and fluctuate. Over 0.30–0.60 s the elbow reaction swings between 224 and 523 N while the line curl's moves smoothly between 296 and 325 N. The tissue run's pulls carry its known oscillation (the curl's records in `tissue-round13-anchorage.md`), and the strain follows them.

### 4.2 The error budget beside the run

Hand error (grip displacement) at four instants, central set:

| Time | Tissue curl: elbow, hand (humerus part, forearm part) | Line curl: elbow, hand (humerus part, forearm part) |
|---|---|---|
| 0.00 s | 20.0°, 3.67 mm (2.76, 1.29) | 20.0°, 1.89 mm (2.23, 0.58) |
| 0.60 s | 47.2°, 2.37 mm (2.90, 1.05) | 48.6°, 4.21 mm (3.29, 1.79) |
| 1.00 s | 105.2°, 3.74 mm (2.78, 1.70) | 104.8°, 3.89 mm (3.09, 0.89) |
| 1.50 s, held | 109.8°, 2.41 mm (2.09, 1.61) | 110.0°, 4.00 mm (3.01, 1.20) |

The two parts are vectors and partly cancel, so the total can be less than either. The per-frame table (time, elbow angle, each segment's peak tension and compression with its place, rotation, twist, joint reaction, hand error and its parts) prints with `cargo test -p biomech_arm --test bone_strain -- --nocapture`.

**Reading.**

- For a 2 kg curl the rigid-bone assumption puts the hand **2–6 mm** from where elastic bones would. That spans all three sets; it is 2.4–4.4 mm with central values.
- That is comparable to skin-marker motion-capture error and below R18f's static 7.8 mm, because the flexors relieve the humerus.
- The joint angles themselves are untouched; this is an extra "joint" of about 0.4–1.4° per segment.

### 4.3 What these numbers do and do not include

- **Fleshy origins.** Muscles pull at points, so a fleshy origin along the shaft is one point. Brachialis on the humerus and the forearm flexors are the cases. This overstates the bending near the point (R18f section 4.3).
- **Missing muscles.** Only the nine elbow muscles carry force: the run's model has no wrist or finger flexors. Their relief of the forearm is missing (R18f's first reason why its maximal case overstates).
- **Forearm twist is an upper bound.**
  - The two bones are treated as tubes twisting side by side, each about its own centre.
  - Two bones joined at both ends and by the interosseous membrane also resist torsion as a frame: opposite shear forces in the two bones, 2–3 cm apart. That is left out.
  - The torque about the forearm's axis in reality sets the radius turning about the ulna (pronation and supination, held here). It is carried by the pronators and supinators and the radioulnar joints, not by twisting the shafts.
  - The twist part of the hand error is therefore an upper bound. It is about 1.35° about the forearm axis at a grip offset of a few centimetres, a little under 1 mm.
- **Coarse frames.** The tissue recording has 20 frames a second, so its accelerations are coarse. The inertial share of the loads is small in a 1 s curl; it is not separately measured here.
- **Load sharing.** In the model the radius hangs on the ulna and every load passes through the elbow's humero-ulnar joint. Cutting both bones by one plane makes the internal split between the bones irrelevant to the section load, but the per-bone shares (by stiffness) are an assumption (R18f's parallel beams).
- **Material.** The cortical constants are femoral (best-informed composite, R18f section 1.1). No arm-bone tests were found.

## 5. Cost

All seven tests together run in 0.45 s in the development profile: geometry for three assumption sets, 35 + 341 states each, and the R18f checks. A state costs well under a millisecond. The post-processor adds nothing measurable to a run.

## 6. Tests

| Test | What it checks | Result |
|---|---|---|
| `bone::beam::a_cantilever_tube_bends_as_the_textbook_says` | tip deflection `P L³/(3EI)` plus shear `P L/(kGA)`, tip rotation `P L²/(2EI)`, root strain `P L r/(EI)`, compression on the pushed side | pass (to 0.2 %) |
| `bone::beam::a_tube_in_torsion_twists_as_the_textbook_says` | twist `T L/(GJ)` and shear strain, polar and Bredt | pass (0.2 %) |
| `bone::beam::an_axial_pull_stretches_evenly` | `N/(EA)`, stretch | pass |
| `bone::section::a_cylinder_cut_square_gives_a_circular_tube` | area, `I(1 − s⁴)` exact for a circle, polar and Bredt constants | pass |
| `bone::section::a_polygon_square_has_the_textbook_second_moments`, `the_wall_tapers_from_shaft_to_end` | `b h³/12`; the wall rule | pass |
| `bone::loads::an_equimomental_set_has_the_bodys_mass_centre_and_inertia` | six points reproduce a rotated box's inertia to 1e-12 | pass |
| `bone_strain::the_atlas_sections_match_r18f` | section 2's first table | pass |
| `bone_strain::the_two_kilogram_hold_matches_r18f_on_these_sections` | section 2's second table: 625 and 920 microstrain | pass |
| `bone_strain::the_whole_post_processor_holds_two_kilograms_near_r18f` | section 3, within 15 % | pass |
| `bone_strain::the_point_forces_of_every_path_sum_to_its_link_forces` | 45 muscles, two poses, 1e-12 | pass |
| `bone_strain::the_section_loads_balance_the_skeletons_inverse_dynamics` | the moment across the elbow about its axis equals the damping torque to 0.1 % of the muscle torque (0.0038 N·m found) | pass |
| `bone_strain::the_recorded_tissue_curl`, `the_line_model_curl` | section 4; every peak finite and under the tensile yield strain | pass |

## 7. Plan, not built: an optional elastic bone for impacts

R18f section 4.6 shows where elastic bone changes results:

- impacts (a fall on the outstretched hand: 18,000–46,000 microstrain/s, `foldhazy2005`);
- throwing (humeral torsion: tens of degrees at 92 N·m, `sabick2004`);
- radius–ulna load sharing once the interosseous membrane is a body;
- a "flexing arm" laboratory.

The lowest bending modes are 14 Hz (humerus) and 16 Hz (forearm), above voluntary movement.

1. **Form: a few modes on a floating frame (recommended first).**
   - Each long bone keeps its rigid body as the "floating frame". It gains `n` elastic coordinates: the amplitudes of its lowest free–free (or clamped–free) bending modes about both principal axes and its first torsion mode. Two or three per direction, six to nine per bone.
   - The modes come from the section profile built here. They are the eigenmodes of a Timoshenko beam with the stations' `E I(x)`, `G J(x)`, `k G A_c(x)` and a mass per length.
   - The mass per length is the cortex at 1.90 g/cm³ (R18f section 1.1) plus marrow, or simply the link's mass spread as `loads` spreads it now.
   - Joint frames and muscle attachments ride on the deformed bone through the mode shapes at their stations.
   - The cost is a few extra coordinates per bone, so it is cheap.
2. **Alternative: a Timoshenko rod per bone** in the framework's rod elements (a beam that also shears), 10–20 elements per bone. It is more general (large rotations, contact along the shaft) but stiff: 14 Hz modes and up. It needs the implicit integrators (TR-BDF2) at sub-millisecond steps in impacts.
3. **Toggle.** `BONE_ELASTIC=off|modal[:n]|rod[:elements]`, off by default. The off path would be bit-exact with today's.
4. **Validation, in order.**
   1. Static deflection under the curl's loads equals this post-processor's error budget, to the modal truncation.
   2. Modal frequencies equal R18f's 14 and 16 Hz, recomputed on the profile.
   3. The energy account closes.
   4. A voluntary curl hardly excites the modes: joint angles change by less than 0.1°. Elbow contact variables change by less than a few per cent (`donahue2002` analogue, R18f validation target 5).
   5. Impacts: a fall on the hand gives strain rates of the order `foldhazy2005` measured. The ultradistal radius under a 300 N palm load gives 734 ± 278 microstrain (`bhatia2014`, lead).
5. **Before building**, the radius and ulna must carry their own loads: the interosseous membrane and the distal radioulnar joint (R18d), with pronation free. Today every forearm load reaches the humerus through the ulna.

## 8. What needs the owner's decision

1. **Report as central or as a range?** Whether to report the soft–central–stiff range beside every run (as here) or only the central value. The forearm wall (2.5 mm, judgement) moves the forearm peak by a factor of 2.2 across its range. `wehrman2026` (Access needed in R18f) would replace that judgement.
2. **Default report.** Whether the error budget should be written beside each tissue run by default, for example into the stress file or a new companion file. Today it is computed by the test on the committed recording only.
3. **Forearm torsion.** Whether to model the forearm's torsion as a frame (the two bones joined at both ends) before the elastic bone. That would lower the forearm twist, which here is an upper bound.

## New sources

Standard results used in the code and not in the registry. They were not read this round; they are textbook statements, to be checked before a chapter cites them.

| Proposed id | Citation | What it gives | Read |
|---|---|---|---|
| `cowper1966` | Cowper GR (1966). The shear coefficient in Timoshenko's beam theory. J Appl Mech 33(2):335–340. doi:10.1115/1.3625046 | shear coefficient of a thin-walled circular tube, 0.5 | not read (standard value) |
| `bredt1896` | Bredt R (1896). Kritische Bemerkungen zur Drehungselastizität. Z Ver Dtsch Ing 40:785–790, 813–817 | torsion constant of a thin closed tube, `4 A_m² t / ∮ds` | not read (textbook) |
| `routh1905` | Routh EJ (1905). *The Elementary Part of a Treatise on the Dynamics of a System of Rigid Bodies*, 7th ed. Macmillan | equimomental systems of particles | not read (textbook) |

Registered sources used: `morgan-bone-2018`, `reilly1975`, `tingart2003`, `drew2019`, `burr1996`, `foldhazy2005`, `bhatia2014`, `sabick2004`, `donahue2002`, `bodyparts3d-2009`, `deleva1996`, `holzbaur2007mom` (via R18f).

## Addendum (lane B2, 2026-11-18): each body's real inertia in the section loads

**Why.** Wrist round 2 (`line-model-round2-wrist.md` section 2) split the forearm's soft tissue by the bone each muscle turns with. After it, `the_section_loads_balance_the_skeletons_inverse_dynamics` left 0.0100 N·m of 8.0 N·m unaccounted, against its 0.1 % limit (0.0080 N·m).

**What was wrong.** The line of section 1.2 already passed through each link's centre of mass, and its linear density gave the mass and centre of mass exactly. What it got wrong was the second moment of mass:
- a line has none across the bone;
- along the bone it spreads the mass evenly over the bone's length, which is further than the body spreads it.

Computed here, in kg·m², the line's second moment along the axis against the body's own:

| Link | Mass (kg) | Line | Body |
|---|---|---|---|
| humerus | 1.762 | 0.01401 | 0.00855 |
| ulna | 0.728 | 0.00330 | 0.00199 |
| radius | 0.325 | 0.00130 | 0.00125 |

The difference (body less line) is not positive definite in any of the three links. No set of positive point masses along the line can carry it, so the fix adds a set of zero total mass.

**The fix** (`biomech::bone::loads`):
- The line stays as it was, so gravity's distribution along the bone is unchanged.
- At each slice, `second_moment_set` adds seven points:
  - two at `± r_k` along each principal direction of the missing second moment, each of mass `± m_slice / 6`, with `r_k² = 3 |λ_k| / M`;
  - one point at the slice's centre carrying minus their sum.
- The slices together make up the link's whole missing second moment, so each link's mass, centre of mass and inertia tensor are now those of the model's body exactly.
- Each set has no mass and no first moment. On a rigid link it adds no weight and no net inertial force: only the couple `−(ΔI α + ω × ΔI ω)`, spread along the bone like the mass.
- A cut never divides a set: all its points take their slice's place along the axis.
- Bodies beyond the segment keep their equimomental sets as before.
- `carried_mass` counts the line and the equimomental points only, so its value is unchanged bit for bit.
- New unit test: `a_second_moment_set_has_no_mass_and_the_asked_second_moment` (zero mass and first moment to 1e-15; an indefinite second moment reproduced).

**Balance.** The unaccounted moment falls from 0.0100 to **0.0002 N·m** of 8.0 N·m, which is the finite differences' error. The tolerance is unchanged.

**Peaks on the committed recording and the line curl** (base `cea1f7e4`, before → after the fix):

| Run, set | Humerus peak | Forearm peak | Hand error, peak |
|---|---|---|---|
| Tissue curl, central | −519 → −519 µε | −1063 → −1062 µε | 3.70 → 3.70 mm |
| Tissue curl, soft | −739 → −739 | −1747 → −1745 | 5.60 → 5.59 |
| Tissue curl, stiff | −401 → −401 | −799 → −798 | 2.52 → 2.52 |
| Line curl, central | −449 → −449 | −776 → −775 | 4.40 → 4.40 |
| Line curl, soft | −637 → −637 | −1275 → −1275 | 5.68 → 5.68 |
| Line curl, stiff | +347 → +347 | −583 → −582 | 2.78 → 2.78 |

- **Per frame** (71 printed frames, central set), the forearm's strain moves by at most 2 microstrain, its rotation by at most 0.002°, and the hand error by at most 0.01 mm.
- **The humerus is unchanged**: it is held still in these runs, so its inertia carries no load.
- **Static values are unchanged** (section 3's 2 kg hold, the R18f checks), as they should be, since the correction carries no weight.
- **The ceiling.** The tissue curl still reaches 26 % (humerus) and 53 % (forearm) of it.
- **Earlier values.** The central values of section 4.1 (−529 / −1054 µε, 3.74 mm) were computed before grasp round 2 and wrist round 2. The base's values above are what those rounds left.

Nothing in the dynamics, the models or any other post-processor changed.

