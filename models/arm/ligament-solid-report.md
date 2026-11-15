# The elbow's ligaments and capsule as deformable bodies (issue I39)

Written by hand, 2026-11-15. What the bodies are and how they were built is
in `ligament-spec.toml` (every value with its source or the word *chosen*
or *constructed*) and in the build's own report, `ligament-build-report.md`.
The numbers below were measured by the tests in
`crates/biomech_arm/tests/ligament_solids.rs`; the long ones are `#[ignore]`d
and their outputs are copied here (logs of round 2 were kept in the
session's scratch directory, not in the repository). Round 3 comes first,
then round 2 and round 1, unchanged except where a note says what a later
round changed. The cartilage layers of round 3 are reported here too; their
tests are in `crates/biomech_arm/tests/cartilage_layers.rs`.

# Round 3

Three steps were asked for: find and mend the over-stiffness at 90° (with
a rest pose at 120° with the capsule, and better ties of the capsule to the
medial bundles if feasible); build the cartilage as a solid layer; re-run
every validation for the lines, round 2 and round 3. Round 2 was re-run from
its own definition (`git show 132dc71:models/arm/ligaments.json`, given to
the tests as `LIGAMENTS_JSON`) and reproduced every number of its report
that was re-run, to the hundredth.

## Step 1: the over-stiffness at 90°

### What was measured

`diagnose_the_valgus_stiffness_at_90_degrees` (new) splits the joint force
on the valgus coordinate between every body (its bindings and contacts:
`SolidLigamentState::wrenches`, new), every line bundle and every pair of
joint surfaces, at rest at 90°, under 2 N·m of valgus (liu2022mcl's force
control) and with 5° held (roth2021's displacement control); tokens cut
bodies or lay the LUCL stress-free. Valgus under 2 N·m at 90°, and at rest
the pull on the humerus and the joint contact:

| Model | Valgus at 2 N·m | Held 5° | At rest: LUCL / AB / PB / RCL / posterior, anterior capsule (N on the humerus) | Humero-ulnar, humero-radial contact at rest | Shares of the 2 N·m: humero-radial / humero-ulnar / AB / LUCL |
|---|---|---|---|---|---|
| Lines | 2.21° | 9.24 N·m | 1.3 / 10.2 / 0 / 1.4 / – | 12.1 N, 0 N | 0.69 / 0.45 / 0.81 / 0.02 N·m |
| Round 2, all bodies | 1.11° | 8.48 | 26.2 / 22.2 / 13.2 / 8.7 / 17.0, 6.8 | 44.6 N, 16.2 N | 0.98 / 0.58 / 0.36 / 0.07 |
| Round 2, capsule cut | 1.35° | 8.15 | 26.6 / 22.0 / 13.3 / 8.6 / – | 41.0 N, 21.4 N | 0.96 / 0.48 / 0.47 / 0.08 |
| Round 2, posterior capsule cut | 1.46° | 8.03 | 26.6 / 22.0 / 13.4 / 8.7 / –, 6.8 | 37.7 N, 20.3 N | 0.92 / 0.47 / 0.52 / 0.09 |
| Round 2, LUCL stress-free as laid | 1.13° | – | 12.2 / 21.6 / 12.9 / 8.5 / 17.0, 6.8 | 40.6 N, 8.2 N | 0.88 / 0.74 / 0.32 / 0.04 |
| Round 2, LUCL cut | 4.71° | – | – / 14.5 / 8.9 / 11.5 / 18.5, 6.7 | 29.5 N, 9.1 N (joint off its seat: slides +1.1, −0.9, −0.6 mm, axial −7.4°) | 0.70 / 0.70 / 0.46 / – |
| Round 2, LUCL and capsule cut | 5.57° | 1.36 | – / 13.5 / 8.2 / 12.4 / – | 21.8 N, 15.1 N (slides +1.4, −1.3, −0.8 mm, axial −8.5°) | 0.68 / 0.56 / 0.58 / – |
| Fabric capsule only | 1.30° | 8.22 | 26.5 / 22.0 / 13.3 / 8.6 / 2.7, 0.5 | 41.9 N, 20.6 N | 0.97 / 0.50 / 0.44 / 0.08 |
| **Round 3** (fabric capsule, LUCL as laid) | **1.35°** | **8.01** | 12.5 / 21.4 / 13.0 / 8.4 / 2.7, 0.5 | 37.9 N, 13.2 N | 0.88 / 0.66 / 0.40 / 0.05 |

(Measured: 2.52 ± 0.80°, liu2022mcl; 6.23 ± 1.30 and 7.11 ± 3.15 N·m,
roth2021.)

### What it shows

1. **Bone contact, not a ligament, takes most of the valgus moment.** In
   every model the radial head on the capitellum takes 0.7–1.0 N·m of the
   2 N·m and the trochlea 0.45–0.75 N·m; the anterior bundle 0.3–0.8 N·m.
   The bodies' joint is stiffer than the lines' because it is pressed
   together harder at rest: 45 + 16 N of contact against the lines' 12 +
   0 N. A pressed joint resists a turn until one side lifts off.
2. **The ligament bodies, not the capsule, press it.** At rest at 90° the
   anterior bundle pulls 22 N (the line band 10 N), the posterior bundle
   13 N while pressing 20 N on the trochlea it wraps, the lateral ulnar
   band 26 N, the radial collateral 9 N. Cutting the whole capsule makes the
   joint 0.24° laxer; cutting the LUCL makes it 3.6° laxer, but by letting
   the joint fall 2 mm off its seat, not by removing a preload: the LUCL at
   12 N instead of 26 N changes nothing (1.13° against 1.11°).
3. **The lateral ulnar band's preload was a construction error.** Round 2's
   reference stretch (1.022–1.084) came from a ball path round the radial
   head shorter than the band's own path, so the band was strained 2–8 %
   in the atlas pose, pulling 12.7 N at 0° and 6.5 N at 30°, against the
   spec's stated rule (just taut in the atlas pose) and against the sources
   (slack in extension). `measure_a_band_stretch_along_its_own_path_on_the_hinge`
   (new) carried the band alone, stress-free as laid, from 0 to 30°: its
   fibre stretch stayed within 0.4 % of one in every column, so as laid it is
   just taut along its own path there.
4. **The capsule's 17 N was a material artefact.** The posterior sheet,
   built slack up to 110–120°, pulled 17 N at rest at 90°: a continuum sheet
   drawn bulging 21 mm cannot change its curvature without stretching in its
   plane, and the isotropic neo-Hookean of the shoulder capsule's tensile
   modulus resists that as it resists tension.
5. **The posterior bundle's 13 N is its matrix, not its fibres.** Carried
   alone on the hinge stress-free as laid, its columns lengthen 10–15 % by
   100°; its reference stretches (0.78–0.86) leave every fibre slack at 90°
   (total stretch 0.88–0.92), so the 13 N is the knee-MCL matrix (C₁ 1.44
   MPa, an analogue) stretched 12 % in a slack band wrapping the trochlea.
   No elbow measurement says how much a slack band resists; not changed.

### What was changed (on the grounds above)

- **The capsule is a fabric** (`[capsule.fabric]` in `ligament-spec.toml`;
  `StructureDefinition::fabric`, new): every brick twice over the same
  nodes, with tension-only fibres along the meridians (taut when a
  meridian is as long as drawn, the round-2 length rule) and across the
  sheet (taut as drawn), each in half the energy, the fibre term of the
  shared law scaled so that its linear region has moore2010's 2.97 MPa
  (factor 0.00636 on C₃, C₅), in a matrix of C₁ 0.01 MPa (chosen). On the
  hinge the sheets pull 0.1–2.5 N over 0–95°; at rest at 90° 2.7 and 0.5 N
  (round 2: 17.0 and 6.8 N). Geometry, attachments and lengths unchanged.
- **The LUCL is stress-free as laid** (rule `atlas_pose`, reference stretch
  1.000 in every column), slack in extension and lengthening in flexion as
  Noriego et al. measure it (44.1, 48.5, 46.8 mm at 0, 90, 130°). At rest
  it pulls 12.5 N at 90° (round 2: 26.2 N).
- Not changed: the anterior bundle's reference angles (chosen in round 1
  with the 90° tests in view), the posterior bundle (finding 5), the RCL.

The two changes bring the elbow at 90° from 1.11° to 1.35° under 2 N·m and
from 8.48 to 8.01 N·m at 5°; **both still fail** (2.52 ± 0.80°; 6.23 ± 1.30
and 7.11 ± 3.15 N·m). At 30° they bring liu2022mcl's laxity to 4.87°
(4.76 ± 1.86°; round 2 3.87°). What is left at 90° is the compression of the
joint by the anterior and posterior bundles and the lateral bodies,
findings 2 and 5.

### The capsule at 120° and its ties to the medial bundles

Not measured. The run that would have reached 120° (liu2022mcl's fourth
angle) was stopped at 60° when the shared drive fell below 3 GB (see
"Where the runs stopped"). On the hinge, carried from the atlas pose, the
fabric sheets pull 0.1–2.5 N up to 95° and the search converged at every
5° step (`trace_the_bodies_through_flexion_on_the_hinge`, stopped at 95°
for the same reason); round 2's sheet already pulled 17 N at 90°, so the
fabric removes the load that the search could not balance at 120° in
round 2, but whether it now balances there is open.

The ties were not improved. hoshika2019 fuses the capsule with the anterior
bundle only distal to the ulnohumeral joint line; the bundle's deep face
there is its ulnar footprint, a 12.3 mm strip from the sublime tubercle,
already bonded to the ulna, as is the sheet's distal row. Ties there would
join two bonded parts and carry nothing; more ties proximal to the joint
line would contradict the source (a synovial reflection separates them).
The posterior sheet still does not reach under the posterior bundle.

## Step 2: cartilage as a solid layer

### Design

- **Layers** (`crates/arm_builder/src/cartilage.rs`, `models/arm/cartilage-spec.toml`,
  `cartilage.json`, `cartilage-build-report.md`): on the humerus over the
  fitted trochlea (surface of revolution, 19.4 mm × 325°) and capitellum
  (ball, 273° × −60 to +53° of latitude), each covering what the forearm's
  layer passes over from 0 to 135° of flexion, 5° more each way; on the ulna
  over the trochlear notch's 180°; on the radius over its dish (60.8° about
  the fitted pole). The forearm layers are the mates of the humeral layers
  in the atlas pose, the elbow's clearance off them, as the foundation's
  patches are, so the fit of the joint is the foundation's. Each deep face is
  bonded to its bone (Kahmann et al. tie cartilage to bone too).
- **Thickness**: miyamura2019's medians, by zone: trochlea 0.87 / 1.08 /
  0.79 mm anterior / inferior / posterior, capitellum 1.05 / 1.23 / 0.67 mm,
  straight between the zones' middles (constructed); notch 1.04 mm at the
  coronoid to 0.78 mm at the olecranon; dish 0.75, 0.76, 0.79, 0.90, 1.15 mm
  from its deepest point to its rim. The deep faces are the fitted bone
  surfaces (the elbow's cartilage surfaces less 0.96 and 1.08 mm).
- **Material**: Kahmann et al. 2023 (read in full): linear elastic E fitted
  to their specimens' stiffness over 4–16 MPa, best at 6 MPa, ν fixed at 0.4,
  layer 0.7–1.1 mm; used here as the neo-Hookean matrix of the same
  small-strain moduli (G 2.14 MPa, K 10 MPa). It is a fitted short-time
  modulus, not a tissue test.
- **Contact between two deformable layers** (`crates/biomech/src/tissue/layer_contact.rs`,
  new): each node of the forearm layer's articular face is paired with the
  closest point of the humeral layer's face (a grid of bilinear cells),
  and while the pairing holds its gap along the face's normal is linear in
  five nodes: a frictionless penalty (10¹² Pa/m, ~80 times a millimetre
  layer's own stiffness per area) with exact gradient and Hessian and
  action equal to reaction. After each balance the element pairs again and
  balances again until a new pairing moves no overlap by more than a
  nanometre; the normal is interpolated from the nodes, because with each
  cell's own normal a point on a cell edge flipped between cells by 40 nm
  and the pairing never settled. `SolidLigaments::with_layer_contacts` puts
  such contacts between any of its bodies; the cartilage is its own
  element. (A kept symbolic factorisation was reused for a changed pattern
  with the same number of blocks and crashed the solver; the contact
  therefore declares no couplings and its blocks are compared one by one.)
- **Bricks**: 4,528 (trochlea 43 × 16 × 2, capitellum 44 × 18 × 2, notch
  24 × 16 × 2, dish 20 × 20 × 2), 4,938 free nodes, against round 2's
  estimate of 20,000 for three through at 0.3 mm. Two through, not R8's
  three, by `two_bricks_through_a_layer_carry_nearly_what_four_do`: two
  bonded 1 mm layers pressed by a 20 mm ball carry 7.79 N with four bricks
  through, 7.92 N with two (1.7 %) and 8.57 N with one (10 %); the
  thin-layer foundation of the same moduli gives 9.09 N (edge bulging makes
  the solids softer). 1.25 mm across (chosen) puts 40–60 nodes in roth2021's
  68 mm² patch. The humeral layers cover only the swept region, which
  halves them.
- **Selectable**: `ElbowOptions::cartilage` (`CartilageModel::Foundation`
  by default, unchanged; `CartilageModel::Layers`). With the layers the
  humero-ulnar and humero-radial foundation pairs are not elements;
  `RealElbow::state` reports the layers' contacts in their place. The
  proximal radio-ulnar joint (radius freed) keeps its foundation, and a
  replaced clearance is refused.

### Against measurement

Ligaments as lines (the bodies with the layers cost two balances an hour;
see Cost), forearm supinated, the turns held and the three slides free,
the load along the forearm's axis 200 mm distal of the joint
(`axial_load_against_kahmann_and_asik`):

| Load, flexion | Measured | Foundation (round 2's surfaces) | Layers |
|---|---|---|---|
| 100 N, 0°: radial share | 55 % (asik2022) | 0.0 % (radial head not touching) | 7.4 % |
| 250 N, 0°: radial share | – | 10.9 % | 22.4 % |
| 500 N, 0° | – | 23.4 %; peak 3.25 MPa | not reached |
| 1000 N, 0°: radial share; peak pressure | 57.2 ± 18.2 %; 10.1 ± 3.3 MPa (kahmann2023) | 34.1 % (within 2 SD); 4.67 MPa (below) | not reached |
| 100 N, 30 / 60 / 90 / 120°: radial share | 69 / 63 / 44 / 38 % (asik2022) | 0.0 / 2.9 / 4.4 / 1.2 % (far below) | not reached |
| Contact area, 250 N, 0°: ulnar, radial | – | 226, 95 mm² | 325, 159 mm² |
| Mean / peak pressure, 250 N, 0°: ulnar; radial | – | 0.99 / 2.36; 0.33 / 0.67 MPa | 0.60 / 2.11; 0.39 / 0.87 MPa |

- The layers spread the load: at 250 N they touch over 44 % more of the
  ulna and 67 % more of the radius than the foundation, at lower mean
  pressure, and the radial head takes twice the foundation's share. Both
  models load the radius far less than the cadavers at low loads
  (kahmann2023 itself found contact incomplete below about 400 N, and two
  of its specimens had no radiocapitellar contact up to 300–400 N). The
  share in flexion (asik2022, 38–69 %) is missed by an order of magnitude
  with the foundation; the layers were not run in flexion. The cause lies
  in the joint's fit, not its cartilage: the radial head sits 0.41 mm off
  the capitellum (the chosen clearance, I17) and is rigidly hinged to the
  ulna, so the ulna's notch takes the load first.
- roth2021's ulnohumeral patch at 5° held (68 ± 38 mm², mean 0.75, peak
  1.59 MPa) and jo2021's radiocapitellar patches (39–60 mm², mean
  0.35–1.05, peak 0.55–2.47 MPa, under muscle loads the registry gives only
  in part) were not reached with the layers: the run was at its third
  15° step towards 90° when it was stopped. For comparison, with the
  foundation and the round-3 bodies at 5° held the ulnohumeral contact is
  33 mm², mean 3.0 MPa, peak 6.73 MPa (about half the area and four times
  the peak of roth2021); with the lines 31 mm², peak 5.38 MPa.

### Where it stands

Built, selectable and tested in its parts; validated only partly. Done:
the layers and their builder, the contact between two deformable layers
and its tests (forces, projection, pairing, convergence through the
thickness), the elbow option, and the axial-load test at 0° up to 250 N.
Not done: the axial test at 500 and 1000 N and in flexion with the layers,
roth2021's contact patch and any ligament test with the layers (each
balance of the layered elbow took 5–8 minutes with the lines on a loaded
machine; with the bodies as well it would be twice that), jo2021 (its
tendon loads are only partly registered). To finish: re-run
`axial_load_against_kahmann_and_asik` and `valgus_contact_patch_against_roth`
(`AXIAL_ONLY=layers`, `ROTH_ONLY=layers`, `BODIES=1`), and any ligament
test with `CARTILAGE=layers`.

## Step 3: every validation

All three models through the same harness as round 2. "Round 2" is the
round-2 definition re-run; "round 3" the bodies of this round (capsule a
fabric, LUCL as laid), with the elastic foundation. A dash: not reached
before the runs were stopped (see below); round-2 values not re-run are
quoted from its report in brackets.

| Test | Measured | Lines | Round 2 | Round 3 |
|---|---|---|---|---|
| roth2021, 90°, torque at 5° valgus, intact | 6.23 ± 1.30; 7.11 ± 3.15 N·m | 9.24 | 8.48 | **8.01** (still above the first; within 1 SD of the second) |
| roth2021, slope 0–5°, intact | 2.29 ± 0.57; 2.16 ± 0.88 N·m/° | 1.58 | 1.68 | 1.57 (within 1 SD of the second) |
| roth2021, 5° after AB release | 1.90 ± 0.54; 3.31 ± 1.82 N·m | 0.89 | [2.40] | – |
| roth2021, slope after release | 0.91 ± 0.34; 1.24 ± 0.65 | 0.12 | [0.51] | – |
| solitro2021, 90°, stiffness 0.5–5 N·m, intact | 1.52 ± 0.51 N·m/° | 2.19 | 1.61 | – |
| solitro2021, AB (and TL) cut | 1.26 ± 0.32 N·m/° | 0.27 | [0.21] | – |
| huffman2023, AB strain at 5 N·m, 90° | 8.1 ± 5.7 %; 6.4 ± 3.9 % | 8.1 % | 8.0 % | – |
| liu2022mcl, valgus at 2 N·m, 30° | 4.76 ± 1.86° | 2.61° | 3.87° | **4.87° (within 0.1° of the mean)** |
| 60° | 3.70 ± 0.95° | 2.39° | 2.63° | **3.06° (within 1 SD)** |
| 90° | 2.52 ± 0.80° | 2.21° | 1.11° | **1.35°** (diagnosis run; still below 1.72) |
| 120° | 1.17 ± 0.70° | 1.67° | [no rest pose] | – |
| nielsen1999: cutting the capsule, valgus / varus at 30° | no change | – | 3.87 → 4.11° / 5.28 → 5.41° | 4.87° / 7.19° kept; cut not reached (capsule pulls 0.1 N at rest) |
| the same at 90° | no change | – | 1.11 → 1.35° / 2.99 → 2.94° (18 % valgus) | cut not reached; the fabric capsule takes 0.001 N·m of the 2 N·m (round 2: 0.006 N·m, and 0.24° by cutting) |
| kwak2021 proxy: 2 N·m varus, 30° | (no direct target) | 3.45° | 5.28° | 7.19° |
| 90° | | 2.93° | 2.99° | – |
| lateral complex cut, 30° / 90° | opens 4 / 2 mm more | without limit | [without limit] | – |
| Gravity varus, intact: varus at 30 / 45 / 60 / 90° | – | 4.21 / 4.12 / 3.81 / 2.63° | 5.03 / 4.80 / 4.20 / 1.61° | 7.34 / 6.96 / 6.19 / 3.49° |
| the same: ulnar axial turn | – | −1.71 / −2.32 / −2.99 / −4.20° | −2.39 / −3.38 / −4.11 / −4.17° | −3.92 / −4.85 / −5.56 / −5.98° |
| bauer2026: RCL and LUCL cut, 30 / 45 / 60 / 90° | +6.36° (5.72–7.01) more external turn | falls to 90–94° of varus | falls to 60–62° of varus (gap 27–31 mm), turn −8.9 / −17.0 / −24.9 / −42.5°: a dislocation | – |
| the same, annular cut too | – | – | 68–71° of varus | – |
| Radius freed, 30°: varus / valgus at 2 N·m | – | – | 5.56° / 4.17° (ring on the head 30.8 / 11.3 N) | – |
| Radius hinged, 30°: varus / valgus | – | – | 5.28° / 3.87° | 7.19° / 4.87° |
| Radius hinged, 90° | – | – | 2.99° / 1.11° | – |

What the comparison shows:

- **Medial side.** Round 3 meets liu2022mcl at 30° and 60° within one
  standard deviation (round 2 was below at 60°) and brings the torque at
  5° and the laxity at 90° towards the measurements, but both still fail:
  the joint at 90° is pressed together by the anterior and posterior
  bundles and the lateral bodies (Step 1, findings 2 and 5).
- **Lateral side.** The LUCL as laid makes the joint laxer in varus (7.19°
  at 30°, against 5.28° in round 2 and 3.45° for the lines) and under
  gravity varus (7.3° at 30°). No measurement of the intact joint's varus
  laxity was found (kwak2021 and bauer2026 measure changes after cuts), so
  this is a move away from the lines, not from a measurement.
- **Capsule.** It now carries 0.1–2.7 N at rest at 30° and 90° and takes
  0.001 N·m of a 2 N·m valgus moment at 90°, which is what nielsen1999's
  "no change on cutting" asks of it; the cut runs themselves were not
  reached.

### Where the runs stopped

The shared drive fell from 8.6 GB to 1.7 GB during the session (other
work), below the 3 GB at which this task was to stop. The worktree's
`target/` was deleted (2.8 GB free afterwards) and the remaining runs, which
wrote only to the scratch directory, were stopped: round 3's liu2022mcl at
90° and 120°, the AB-released and force-control halves of the 90° test,
kwak2021 at 90° and with the lateral complex cut, the cut states of the
gravity test, the freed radius and the capsule cut; round 2's liu2022mcl at
120° and kwak2021's cut state; the cartilage runs above. The final
`cargo test -p biomech -p biomech_arm -p arm_builder` could not be built
for the same reason (see the hand-over).

## Cost

- **Bodies.** Unchanged in kind: a balance of the seven-body elbow took
  5–8 minutes with 20 runs sharing the 24-thread machine (round 2: 4–10
  with eight). The fabric doubles the capsule's bricks (each brick is two
  elements over the same nodes) without changing the nodes; no slowdown was
  seen.
- **Cartilage layers.** 4,528 bricks, 4,938 free nodes, an element of its
  own. With the lines, two balances (rest at 15° and 30°) took 903 s
  against 0.1 s with the foundation, on the loaded machine; a balance near
  the start pose converges in one Newton iteration and two to four pairing
  rounds. With the bodies as well, a test would take twice as long as the
  body tests, which already take one to two hours each.
- **Diagnosis.** Each variant of `diagnose_the_valgus_stiffness_at_90_degrees`
  took 7–60 minutes.

## What round 3 makes inaccurate elsewhere

Not edited (outside this task's files):

- `docs/plans/accurate-arm-baseline/issues.md`, I39: "cartilage is not
  built" (it is, as selectable layers); "Fails: torque at 5° valgus intact
  8.48 N·m" (8.01 now) and "liu2022mcl at 90° 1.11° (2.52; 30° and 60° give
  3.87° and 2.63°...)" (1.35°; 4.87° and 3.06°); "varus at 2 N·m
  5.41°/2.94°" (7.19° at 30° now); "Cutting the capsule changes laxity by
  18 % at 90°" (the fabric capsule carries 0.1–2.7 N at rest; the cut was
  not re-run); "the capsule's material is an assumption from the shoulder"
  (now a tension-only fabric of that modulus, a construction); "Next: solid
  cartilage, the over-stiffness at 90° (LUCL preload, posterior capsule)"
  (both addressed; the over-stiffness remains, from the bundles'
  compression).
- `docs/plans/accurate-arm-baseline/plan.md`, M5: wherever cartilage is
  named as not built, or the capsule as an isotropic sheet.
- `docs/plans/accurate-arm-baseline/reports/r8-elbow-ligaments-3d.md`
  section 6.8, "Use at least 3 elements through the thickness" (two are
  used, after the convergence test above) and "Nearly incompressible
  neo-Hookean, E ≈ 10 MPa, ν ≈ 0.49" (Kahmann et al.'s 6 MPa and 0.4 are
  used); section 6.5's "Glenohumeral-analogue material" (now its modulus in
  a tension-only fabric); and section 3's list of how FE models treat
  cartilage (a fourth way: two layers in node-to-face contact) still
  describes the literature correctly.
- Round 2 of this report, Step 1, "Its reference stretch is new: each
  column just taut ... along its taut path round a ball" and the spec rule
  `taut_along_path`: no body uses that rule now. Step 3's "Material.
  Glenohumeral analogue ... no fibres" describes round 2's capsule only.
- `README.md`'s stage-4 row ("the atlas has no ligaments or cartilage, so
  both are constructed") still holds.

# Round 2

Five steps were asked for: find why the lateral side does not hold varus
and mend it; free the radius on the ulna so that the annular ligament
carries load; build the capsule; cartilage as a solid layer if time
remained; and re-run every validation for both models. Steps 1 to 3 and 5
were done; step 4 was not (see Step 4). The bodies now number seven:
the five ligaments of round 1 and the capsule's two sheets.

## Step 1: the lateral side

### What was measured

Round 1 gave 15.1° of varus at 30° and 8.7° at 90° under 2 N·m, against
3.45° and 2.93° for the lines (no direct measurement of intact varus laxity
was found; the lines are the comparison). The new diagnostic
`diagnose_the_lateral_side_under_varus` prints, for each lateral body at
rest and under 0.5, 1 and 2 N·m of varus, its fibre stretch over its
stress-free length, its pull on each bone, its contact force, the length of
its middle line against the chord of its footprint centres, and how far the
radial collateral ligament's tied end has moved off the ulna. With it (30°,
2 N·m varus, all five coordinates free, no gravity):

| Model | Varus | LUCL pull on humerus | RCL pull on humerus | RCL's tied end off the ulna |
|---|---|---|---|---|
| Lines | 3.45° | 22.6 N | 24.7 N | (fixed to the ulna) |
| Round 1 | 15.07° | 32.7 N | 14.4 N | 8.9 mm |
| Round 1, RCL cut | 16.65° | 48.5 N | – | – |
| Round 1, LUCL cut | 36.45° | – | 53.1 N | 22.9 mm |
| Ring contact mended, 5 mm band, LUCL inserted 24.4 mm below the joint line and kept out of bone | 17.29° | 16.7 N | 28.5 N | 9.6 mm |
| the same, the RCL's tied end bound to the ulna instead | 5.51° | 7.0 N | 37.9 N | 0 |
| **Round 2: the same, LUCL fused with the ring and just taut along its path** | **5.41°** | 37.0 N | 4.0 N | 3.3 mm |
| Round 2, the RCL's tied end bound to the ulna | 3.99° | 26.7 N | 16.2 N | 0 |
| Round 2, LUCL stress-free as laid | 7.22° | 36.5 N | 6.5 N | 4.5 mm |

At 90°: lines 2.93°, round 1 8.7°, round 2 2.94°, round 2 with the RCL
bound to the ulna 1.07°, with the LUCL stress-free as laid 4.80°.

### The causes

1. **The lateral ulnar collateral ligament straightened through the radial
   head before it carried load.** It had no bone contact and was laid in
   curves along the bone: its middle line was 40.8 mm long against a 31.3 mm
   chord between its footprint centres. With the RCL cut, 2 N·m of varus
   at 30° pulled the chord from 31.3 to 38.3 mm while the middle line grew
   only from 40.6 to 42.8 mm (5 %): the band carried 48.5 N only after its
   ends had moved 7 mm apart, and the joint turned 16.7°.
2. **Its contact could not have worked.** The radius contact keeps the band
   3.27 mm off the bone (the ring and the cartilage under it), but the
   obstacles' distance grid had a 2.5 mm narrow band, beyond which every
   value is clamped to 2.5 mm; no point could start clear of a 3.27 mm
   contact, so all would have been dropped or pushed with no direction. This
   is the likeliest reason the round-1 search "did not balance" with the
   LUCL's contact on.
3. **The radial collateral ligament pulled on a ring that gave way.** The
   annular ligament, laid along rays onto the faceted atlas radius and then
   smoothed, started a few hundredths of a millimetre inside its own
   contact as the element's distance grid reads the radius, so the element
   dropped those points: **38 of its 259 inner-face points took part**. The
   RCL's tied end moved 3.8 mm off the ulna under 0.5 N·m and 8.9 mm under
   2 N·m (23 mm with the LUCL cut): the RCL, calibrated at 15.5 N/mm, acted
   through a ring that gave about 1 N/mm. Binding the RCL's tied end to the
   ulna (the line model's attachment) instead brought varus at 30° from
   17.3° to 5.5°.
4. **The LUCL inserted too high, so it was too short.** Its insertion lay
   9.7 mm below the radiocapitellar joint line (the line model's crest
   point, from an abstract), against 24.4 mm for the footprint's centre
   (2.4 mm above the supinator tubercle, which is 26.8 mm below the line;
   bernholt2020, read in full): footprint centres 31.3 mm apart against
   44.1–48.5 mm measured (noriego2023).
5. **Not causes.** The flexion-axis origin of both lateral bands lies 5.7 mm
   anterior, 5.6 mm distal and 4.1 mm deep of the atlas lateral epicondyle,
   against 6.6, 5.6 and 1.6 mm for the RCL's measured footprint centre
   (bernholt2020): within a millimetre except 2.5 mm in depth. The RCL's
   reference stretch (slack below 60°, mean fibre stretch 0.92 at rest at
   30°) leaves it carrying little at 30° (4 N under 2 N·m), as Kim et al.
   2002 measure it lengthening 8 % from 0 to 90°; it was kept. The missing
   capsule (step 3) changes varus by
   0.05–0.13° (below).

### What was changed

- The obstacles' distance grid is shared by the builder and the element
  (`OBSTACLE_GRID`: 0.4 mm spacing, 5 mm narrow band, 6 mm padding), and
  the annular ligament's inner face is laid along its rays until it is 0.07
  mm outside its cartilage as that grid reads the radius (it moved up to
  0.69 mm): all 259 points take part (a test now asserts at least 98 % of
  every body's points take part).
- The LUCL inserts on the supinator crest 24.4 mm below the top of the
  atlas radial head (24.8 mm as placed), 1.4 mm anterior and 1.2 mm medial
  (bernholt2020); footprint centres 46.1 mm apart (noriego2023: 44.1 / 48.5
  / 46.8 mm), middle line 53.3 mm (kim2002: 63.5 mm).
- Its deep face is kept 0.5 mm off the humerus and ulna and a ring and
  cartilage further off the radius, and where it lies within 0.6 mm of the
  ring it is tied to the ring's material (11 nodes): fused in 40 % and
  joined by membrane in 23.6 % of 55 elbows (noriego2023), and R8 section
  6.4's one lateral sheet bonded round the ring.
- Its reference stretch is new: each column just taut in the atlas pose
  along its taut path round a ball of the head, ring and cartilage
  (1.022–1.084), not as laid. This is still a construction: the ball path
  is shorter than the band's real path over the bones, so the band pulls
  6.5 N on the humerus at rest at 30° (the line LUCL 0.1 N), 12.7 N at 0°.
  An attempt to measure the taut path by pulling the laid line tight over
  the bones themselves gave 75–80 mm (the radius's 3.3 mm layer engulfs
  the crest the band inserts on) and was not kept.
- The RCL is unchanged: tied into the ring.

Varus at 2 N·m with the bodies (no capsule): **5.41° at 30° and 2.94° at
90°** (round 1 15.1° and 8.7°; lines 3.45° and 2.93°). The ring still gives
3.3 mm at the RCL's tied end; the rest of the gap to the lines at 30° is the
RCL's slackness there and that give.

## Step 2: the radius freed on the ulna

`ElbowOptions::radius_free` (default false; only with ligament bodies,
otherwise an error, since nothing would hold the head) gives the radius two
slides on the ulna square to the forearm's axis (towards the radial notch
and across it), ahead of its rotation hinge, and adds a third pair of joint
surfaces: the radial head's cartilage surface, a cylinder of the atlas
head's 10.32 mm radius plus 0.61 mm of cartilage, against the notch, which
covers 81.25° of it (traverso2026) over the 6.3 mm where the atlas head is
within a millimetre of its full radius; the two cartilages are 1.53 mm
together (miyamura2019: 0.61 mm mean on the head's circumference, 0.92 mm
in the notch) on the same elastic foundation as the other pairs
(rahman2018mcl), 0.05 mm apart in the atlas pose (chosen). The slide along
the axis and the tilts stay held, standing for the interosseous membrane and
the distal radio-ulnar joint, which are not modelled. `ElbowCoordinates`
gains `radius_slides` and `free()`. Nothing in the stage-4 elbow blocked
it; existing tests are unchanged because the option is off by default.

Measured (`the_annular_ligament_holds_the_freed_radius`, bodies without the
capsule, 2 N·m):

| | 30° varus | 30° valgus | 90° varus | 90° valgus |
|---|---|---|---|---|
| Radius hinged | 5.41° | 4.11° | 2.94° | 1.35° |
| Radius freed | 5.74° | 4.46° | 3.03° | 1.56° |
| Radius's slides (to the notch, across) | −0.04, −0.39 mm | −0.65, −0.59 mm | +0.08, −0.09 mm | −0.34, −0.61 mm |
| Notch on the head | 42.8 N | 0.0 N | 42.5 N | 2.3 N |
| Ring on the head | 31.7 N | 13.8 N | 38.0 N | 28.2 N |

At rest the ring presses 4.3 N (30°) and 22.9 N (90°) on the head and the
notch 4.0 and 10.9 N. The annular ligament now carries load: under varus
the RCL and LUCL pull the ring, which pulls the head into the notch; under
valgus the head moves 0.65 mm out of the notch, held by the ring alone.
The freed radius makes the joint 0.1–0.35° more lax. Cost: 38 min for the
eight balances of both models.

## Step 3: the capsule

Two sheets, `capsule_anterior` and `capsule_posterior`
(`crates/arm_builder/src/ligaments/capsule.rs`; spec `[capsule]`):

- **Attachments.** Anterior, on the humerus: the synovial double arch of
  kamineni2015 (read in full) scaled to the atlas line (63.8 mm against
  66.8 mm): medial edge at 34.8 % of the transepicondylar line, apex over
  the coronoid fossa at 46.9 % and 11.6 mm above it, nadir 60.7 % and 3.6
  mm, apex over the radial fossa 67.3 % and 13.5 mm, lateral edge 6.5 mm
  from the lateral epicondyle; the edges' heights are not printed and are
  put on the line (constructed). On the forearm: the sublime tubercle
  (hoshika2019: the capsule reaches the cartilage there), 6 mm below the
  coronoid's tip (shimura2016 abstract, via nimura2024), on laterally at
  that level while the ulna is there, then the annular ligament's top
  edge, to which 35 nodes are tied (the capsule is the ring's inner stratum,
  martin1958). Its medial edge runs beneath the anterior bundle, from the
  bundle's origin to its insertion, with two meridians between (constructed,
  so that the AB can be tied to it). Posterior: on the humerus from 30 to
  80 % of the line, round the olecranon fossa 5 mm above the atlas
  olecranon's tip (gray1918, words: constructed); on the olecranon its
  footprint 21.9 mm wide, from 4 to 10.8 mm beyond the tip (barco2017).
- **Thickness** 1.3 mm anteriorly and 2.5 mm posteriorly (fukai2022),
  two bricks through; bricks about 2 mm along; 17 × 15 × 2 and 26 × 10 × 2
  bricks (1,030 in all), bound over one row on the humerus and two on the
  forearm, kept 0.5 mm off the bones.
- **Material.** Glenohumeral analogue: the mean of moore2010's five
  regional moduli, E 2.97 MPa, as a neo-Hookean matrix (C₁ = E / 6 =
  0.495 MPa), bulk modulus 100 C₁; no fibres. `StructureDefinition` may now
  carry such a matrix of its own.
- **Length (constructed).** Each meridian is as long as its taut path
  between its attachments, laid 1 mm off the bones with the forearm turned
  every 10°, at its longest over 0–120°, and is drawn in the atlas pose
  bulging out by a smooth bump that makes up the difference. The anterior
  meridians are longest at 0° (bulging up to 5.2 mm), the posterior ones at
  110–120° (41.5–61.8 mm as laid against 20–26 mm of bone-hugging path in
  the atlas pose, bulging up to 21 mm, more than the 9 mm by which the
  posterior capsule stands off the fossa at 90° in vivo, yamamoto2026). So
  the capsule is slack between full extension and 120°, as a capsule of
  23 ml capacity, least tense at 70–80° (odriscoll1990, abstract), would be
  in mid-range. A first try with 0–140° gave a 23 mm bulge.
- **Ties.** The medial bundles' deep faces are tied to the sheet where they
  lie within it or up to two layers of bricks beneath it, distal to a joint
  line 3.5 mm proximal of the sublime tubercle (hoshika2019; munshi2004,
  abstract). Only **2 nodes of the anterior bundle** meet the anterior sheet
  there, and none of the posterior bundle meets the posterior sheet (its
  medial edge was not run under the PB: the bricks there twisted and could
  not be mended). The requested fusion is therefore nearly absent.
- **Building it** needed a whole-sheet relaxation (meridians laid singly,
  then pushed off the bones and smoothed along and across together) and
  smoothed normals; even so the attachment lines turn sharply on the faceted
  atlas and one or two rounds of local smoothing mend twisted bricks.

### Against nielsen1999 (`cutting_the_capsule_against_nielsen`)

Bodies, radius hinged, 2 N·m:

| | 30° valgus | 30° varus | 90° valgus | 90° varus | Capsule's pull on the humerus at rest (anterior, posterior) |
|---|---|---|---|---|---|
| Capsule kept | 3.87° | 5.28° | 1.11° | 2.99° | 3.6 and 3.5 N at 30°; 6.8 and 17.0 N at 90° |
| Capsule cut | 4.11° | 5.41° | 1.35° | 2.94° | – |

Cutting the capsule with the ligaments intact changes varus by 0.05–0.13°
and valgus by 0.24° (6 %) at 30° and 0.24° (18 %) at 90°. nielsen1999
(abstract, 7 elbows, no numbers read) found no change; the model's change is
small at 30° but not at 90°, where the posterior sheet is already pulling
17 N at rest although its meridians were built to be just taut at 110–120°:
a sheet bulging 21 mm out from the bones is stiff in bending and stretching
across, so it carries load before its meridians straighten. The capsule is
therefore not yet slack in mid-range, as the construction intended. It did
not hold the joint with the lateral complex cut (below), though under
gravity varus with the RCL and LUCL cut it caught the forearm at about 60°
of varus instead of letting it hang at 90°.


## Step 4: cartilage as a solid layer (not done)

Not attempted for lack of time. What it needs, for the record: a layer on
each of the five articular surfaces with the Miyamura regional medians
(0.28–2.49 mm), at least three bricks through it, so elements of about
0.3 mm and some 20,000 bricks for the humeroulnar and humeroradial pairs
alone, twenty times the ligaments and capsule together; and frictionless
contact between two deformable layers, which the tissue code has only as a
body against a rigid distance field (a layer on one side against the other
bone's surface outset by its cartilage would be the way within the present
solver). At the present cost of a balance (below) such a model could not be
validated in a session. The elastic foundation stays. jo2021, roth2021's
contact patch and the Kahmann 2023 numbers (10.1 ± 3.3 MPa peak at 1000 N,
radius share 57.2 ± 18.2 %) were not checked.

## Step 5: every validation, both models

Both models through the same harness as round 1 (`rest` in 15° steps, no
gravity, forearm supinated, radius hinged, five loose coordinates free;
displacement control with valgus held). "Round 2" is the elbow with all
seven bodies (the default `LigamentModel::atlas_solids`); runs of 18–90
minutes each, eight at a time on the 24-thread machine.

| Test | Measured | Lines | Round 1 bodies | Round 2 bodies |
|---|---|---|---|---|
| roth2021, 90°, torque at 5° valgus, intact | 6.23 ± 1.30; 7.11 ± 3.15 N·m | 9.24 | 5.36 | 8.48 (above the first, within 1 SD of the second) |
| roth2021, slope 0–5°, intact | 2.29 ± 0.57; 2.16 ± 0.88 N·m/° | 1.58 | 0.91 | 1.68 (within 1 SD of the second) |
| roth2021, 5° after AB release | 1.90 ± 0.54; 3.31 ± 1.82 N·m | 0.89 | 1.91 | **2.40 (within 1 SD of both)** |
| roth2021, slope after release | 0.91 ± 0.34; 1.24 ± 0.65 | 0.12 | 0.38 | 0.51 (within 2 SD) |
| solitro2021, 90°, stiffness 0.5–5 N·m, intact | 1.52 ± 0.51 N·m/° | 2.19 | 1.43 | **1.61 (within 1 SD)** |
| solitro2021, AB (and TL) cut | 1.26 ± 0.32 N·m/° | 0.27 | 0.18 | 0.21 (far below; 22.4° at 5 N·m) |
| huffman2023, AB strain at 5 N·m, 90° | 8.1 ± 5.7 %; 6.4 ± 3.9 % | 8.1 % | 9.8 % | **8.0 % (within 1 SD)** |
| huffman2023, intact stiffness | 1.60–1.64 N·m/° | 2.19 | 1.43 | **1.61** |
| liu2022mcl, valgus at 2 N·m, 30° | 4.76 ± 1.86° | 2.61° | 5.34° | **3.87° (within 1 SD)** |
| 60° | 3.70 ± 0.95° | 2.39° | 4.37° | 2.63° (within 2 SD) |
| 90° | 2.52 ± 0.80° | 2.21° | 2.86° | 1.11° (below 1.72) |
| 120° | 1.17 ± 0.70° | 1.67° | 1.52° | no rest pose (the search failed on the way to 120°) |
| kwak2021 proxy: 2 N·m varus, 30° | (no direct target) | 3.45° | 15.1° | 5.28° |
| 90° | | 2.93° | 8.7° | 2.99° |
| lateral complex (LCL, annular) cut, 30° | joint opens 4 mm (2–5) more | without limit | without limit | without limit (no balance) |
| 90° | 2 mm (2–3) more | without limit | no rest pose | no rest pose |
| Gravity varus (bauer2026's set-up, supinated), intact: varus at 30 / 45 / 60 / 90° | – | 4.21 / 4.12 / 3.81 / 2.63° | – | 5.03 / 4.80 / 4.20 / 1.61° |
| the same: ulnar axial turn (external negative) | – | −1.71 / −2.32 / −2.99 / −4.20° | – | −2.39 / −3.38 / −4.11 / −4.17° |
| bauer2026: further external turn after cutting RCL and LUCL, 40–60° | +6.36° (5.72–7.01) | the joint falls to 94° of varus | – | the joint falls to 60° of varus (radiocapitellar gap 27–31 mm); external turn grows by 13.6 / 20.8° at 45 / 60°: a dislocation, not a comparable value |

Without the capsule (round 2's ligaments alone) the gravity-varus rows were
5.21 / 4.97 / 4.34 / 1.66° and −2.36 / −3.36 / −4.18 / −4.63°, and with the
RCL and LUCL (or the whole lateral complex) cut the forearm fell to 90° of
varus.

What the comparison shows:

- **Lateral side.** Mended: varus at 2 N·m is within 2° of the lines at 30°
  and equal at 90°. The cut states still fail for both models in the same
  way: with the lateral complex cut nothing in either model resists varus
  (the medial ligament slackens as the joint hinges on its medial side). In
  the cadavers of kwak2021 and bauer2026 the forearm's extensor and supinator
  muscles, which arise on the lateral epicondyle and were left in place, and
  the remaining capsule hold the opening to millimetres; this model has no
  passive muscle in these tests, and its capsule, slack by construction, does
  not catch the joint until it has dislocated. That is the structural gap
  behind "opens without limit", in the lines as in the bodies.
- **Medial side at 90°.** Round 2 is stiffer than round 1 and much nearer
  the measured slopes (1.68 against 0.91 N·m/° through rest; solitro and
  huffman stiffness 1.61 against 1.52–1.64), the neutral zone has gone
  (0.19° under 0.5 N·m against 1.7°), the AB strain is on the mean, and the
  released-AB torque is within one SD of both series; but the torque at 5°
  (8.48 N·m) is now above roth2021's first series and the valgus laxity at
  90° (1.11°) below liu2022mcl. The change comes from the lateral side and
  the capsule compressing the joint: at rest at 90° the LUCL pulls 12–13 N
  (its ball-path reference stretch, above) and the posterior capsule 17 N.
- **Flexion.** The valgus laxity still falls with flexion (3.9, 2.6, 1.1°
  at 30, 60, 90°; measured 4.8, 3.7, 2.5°) but now falls too fast; at 120°
  the seven-body elbow found no rest pose. Without the capsule it does (in
  602 s; varus there 0.77° under 2 N·m): the posterior sheet, built to be
  just taut at 110–120°, is what the search could not balance.
- **Still failing**, as in round 1: the stiffness with the AB cut (0.21
  against 1.26 N·m/°), for want of the flexor-pronator mass and the
  transverse ligament.


## Cost

- **What changed.** The element keeps the direct solver's symbolic
  analysis from one balance to the next (`newton::minimise_reusing`, redone
  whenever the pattern or held coordinates change), and its Newton search
  asks for a micronewton instead of a tenth of one. The second was not
  optional: with the capsule's sheets the search stalled at 0.25 µN, a
  rounding floor, ran its 200 iterations, halved its steps four times and
  failed at the first pose after about 15 minutes. A micronewton is a tenth
  of the out-of-balance force a statics search accepts on a slide at its
  default tolerance. The varus test at 30° without the capsule gave the
  same angles and slides to 0.01° and 0.01 mm either way, the rest pose in
  181 s against 274 s (the slower run shared the machine with more jobs, so
  the saving is not cleanly measured). No second solver was written.
- **What it costs now.** With all seven bodies (3,000 nodes and more than
  2,300 bricks) a 5° turn of the elbow on its hinge takes 14–19 s, 11 Newton
  iterations of which 5 or 6 use the positive stiffness (the exact one is
  not positive definite); round 1's five bodies took about 7 s. A balance of the elbow (the statics
  search, eleven tissue balances an iteration) took 4–10 minutes with eight
  such runs sharing the machine; the validation runs above took 21 minutes
  (gravity varus, four angles) to 89 minutes (liu2022mcl, failed at 120°)
  each, against under a second for the lines.
- **Where the time goes.** Half of every balance's Newton iterations fall
  back on the positive (eigenvalue-clipped) stiffness, which converges
  linearly. A clear further win would be a stiffness for the statics search
  from the tissue's own Hessian (its Schur complement on the bound nodes)
  instead of eleven finite-difference balances per iteration; that is a
  change to how the statics search gets its stiffness, not a second solver,
  but it was not attempted.

## What round 2 makes inaccurate elsewhere

Not edited (outside this task's files):

- `docs/plans/accurate-arm-baseline/issues.md`, I39: "capsule and
  cartilage are not built" (the capsule is); "fails: ... the whole lateral
  side (15.1°/8.7° at 2 N·m varus; opens without limit with the lateral
  complex cut)" (5.4°/2.9° now; the cut joint still opens without limit);
  "Next: lateral side, capsule, solid cartilage, freeing the radius on the
  ulna" (all but cartilage done).
- `docs/plans/accurate-arm-baseline/plan.md`, M5: "the lateral side of the
  solid ligaments (it fails passive varus tests), the capsule as a
  deformable sheet, ... the radius freed on the ulna so the annular
  ligament carries load" (done as options); "five ligament solids" (seven
  bodies).
- `docs/plans/accurate-arm-baseline/execution-ledger.md`, the round-1 entry
  is history, but its "the LUCL is 31.3 mm long" and "Deferred: ...
  capsule, radio-ulnar freedom, ... LUCL bone contact" no longer describe
  the model.
- `models/arm/elbow-spec.toml`, `attachments.lateral_ulnar_insertion`: the
  line model's LUCL insertion (from an abstract) lies 9.7 mm below the
  radiocapitellar line, against 24.4 mm in bernholt2020 (read in full); the
  line model was left as it is so that its validated results stand.
- R8 (`reports/r8-elbow-ligaments-3d.md`) section 6.5's "tie the AB and PB
  to its medial part" is followed only in form (2 nodes).
- README's stage-4 row ("the atlas has no ligaments or cartilage, so both
  are constructed") still holds.

# Round 1

## What was built

- **Law** (`crates/biomech/src/tissue/weiss_maker.rs`). The Weiss–Maker
  transversely isotropic hyperelastic law, `W = C₁(Ĩ₁ − 3) + F₂(λ̃) +
  K/2 (ln J)²`, with the piecewise exponential-linear fibre term of Ellis
  et al. 2006 (`ellis2006`, read in full; their equations 1 and 2) and the
  knee MCL's population-average constants (C₁ 1.44 MPa, C₃ 0.57 MPa, C₄ 48,
  C₅ 467.1 MPa, λ* 1.062, K = 100 C₁; Gardiner and Weiss 2003 as quoted by
  Ellis 2006): an **analogue**. C₆ is set for a continuous stress at λ*. A
  reference stretch λ₀ per group of elements gives the in situ strain. The
  volume term is the existing mean-dilatation brick's, so the nearly
  incompressible body does not lock. Unit tests: the stress equals the
  published branch function, energy and stress are each other's
  derivatives, the toe integral is exact to rounding, an isochoric stretch
  gives the analytic Cauchy stress `2C₁(λ² − 1/λ) + λ ∂F₂/∂λ`, and a block
  pulled along its fibres reaches the law's own semi-analytic uniaxial
  stress (lateral stretch by bisection) to 1e-5.
- **Force element** (`crates/biomech/src/joint/solid_ligament.rs`,
  `SolidLigaments`). Ligament bodies bound to skeleton links over their
  footprints, optionally kept out of bones (the existing smoothed obstacle
  contact) and tied into one another (zero-length ties to a material
  point). In every pose the existing tissue search
  (`tissue::newton::minimise`) balances them from the last shape, carrying
  the bound nodes in steps of at most 1 mm; bound nodes pull on their bones
  with minus the holding force and obstacles receive minus the contact
  force. No second solver. A unit test checks the joint forces against a
  difference of stored energies (virtual work).
- **Bodies** (`crates/arm_builder/src/ligaments.rs`, `models/arm/ligaments.json`,
  `crates/biomech_arm/src/ligament_solids.rs`). Five bodies on the atlas
  bones in the atlas pose (elbow at 11.9°):
  `mcl_anterior_bundle`, `mcl_posterior_bundle`, `lcl_radial`,
  `lcl_lateral_ulnar` and `annular`. A band is swept between its two
  footprints: its deep face lies on the bone over each footprint (a patch as
  wide as the band's end and as long as the footprint's area over that
  width) and rises over 4 mm to 1 mm off the bone between them; its width
  passes smoothly through the measured widths at the origin, middle and
  insertion of the free span; its section turns from one footprint's
  orientation to the other's by parallel transport, the remaining twist
  shared out. The bands are laid on the atlas bones read through a
  smoothed distance (1.5 mm grid), because the atlas surfaces are faceted
  at millimetre scale. The annular ligament is a ring of 278.75° (the radial
  notch's 81.25°, `traverso2026`) round the forearm's axis, its inner face
  the radial head's circumferential cartilage (1.06 → 0.28 mm,
  `miyamura2019`) off the atlas radius along each ray, bound to the ulna at
  both notch margins and 3 mm further at the posterior end (`martin1958`,
  words). The radial collateral ligament has no bony insertion: its last
  20 mm² of deep face are tied to the ring's material.
- **Selection**. `ElbowOptions::ligaments` is `LigamentModel::Lines` by
  default, so every existing elbow, lab and test is unchanged;
  `LigamentModel::Solids { definition, options }` replaces every line
  bundle with the bodies, and the elbow's `cut` applies to them by name
  (`cut: ["mcl"]` leaves the annular and lateral bodies).
  `RealElbow::solid_state` reports the bodies at a pose.

## Resolution and cost

Bricks about 1.2 mm long, **two through every thickness** (the posterior
bundle's bricks 0.5 mm thick, the lateral ulnar's 0.63 mm), four across each
band, 40 × 6 × 2 round the ring: 1,304 bricks and 2,466 nodes in all. A
balance of all five bodies after a change of pose of under a millimetre at
the footprints takes 7–16 Newton iterations and about 1 s in a dev build
(the `biomech` crate optimised); turning the elbow 5° takes about 7 s. A
statics search of the six-coordinate elbow evaluates the element about
eleven times per iteration, so one balance takes 1–4 minutes and the
validation runs below 10–30 minutes each (the line elbow: under a second).
The search's tolerance was loosened from 1e-9 J to 1e-8 J for these runs,
for both models.

## Geometry against measurement

| Body | Measured | Model |
|---|---|---|
| AB widths | 3.9 / 4.8 / 6.5 mm (ikezu2020) | 3.9 / 4.8 / 6.5 mm |
| AB thickness | 1.9 (ikezu2020) – 3.3 mm (potau2026) | 2.5 mm (chosen, R8) |
| AB middle section | 12–39 mm² (R8 check) | 12.0 mm² |
| AB footprints | 24.8 and 79.9 mm² (ikezu2020) | 24.8 (6.4 mm long) and 79.9 mm² (12.3 mm strip running distally from the sublime tubercle) |
| AB length | 21.8 ± 3.3 mm at 90° centre to centre (ikezu2020); 20.3–22.6 mm (camp2018) | footprint centres 27.2 mm (atlas pose), 28.7 mm at 90°; free span 18.1 mm. The centre of the 12.3 mm ulnar strip is 6 mm distal of the tubercle, which the line model uses |
| AB volume | 0.47–0.69 g excised (potau2026) | 481 mm³ (no tissue density is registered) |
| PB widths, thickness | 4.4 / 4.7 / 6.9, 1.0 mm (ikezu2020) | the same |
| PB footprints | 18.7 and 10.8 mm² | the same; ulnar footprint 3 mm medial of the line model's insertion (constructed: that point lies at the notch's edge) |
| PB length | 12.6 ± 2.2 mm at 90° (ikezu2020); 15.0–16.4 (camp2018) | 14.7 mm (atlas), 15.5 mm at 90°; free span 12.6 mm |
| RCL | width 5.8 mm at midpoint, length 16.9 ± 2.9 mm (kim2002); thickness 2.5 (potau2026); footprint 44.3 mm² (bernholt2020) | widths 5.8 / 5.8 / 8.7 mm (ends constructed), 2.5 mm, 44.3 mm²; centres 20.1 / 20.2 mm; free span 15.9 mm |
| LUCL | thickness 1.26 mm, insertion width 14.77 mm, length 44.1 / 48.5 / 46.8 mm at 0 / 90 / 130° (noriego2023); 63.5 mm (kim2002); footprints 16.6 and 13.6 mm² (bernholt2020) | 1.26 mm, 3.3 / 3.3 / 14.8 mm, 16.6 and 13.6 mm²; centres 31.3 mm at 0 and 90°; free span 35.5 mm round the radial head: shorter than both series |
| Annular | thickness 2.1 mm (potau2026); height 9.5 mm (barnes2018, abstract: chosen) | 2.1 mm, 9.5 mm, 279°, 55.3 mm round, 1,104 mm³ |
| Layer over the radial head | 4.8 ± 1.2 mm (fukai2022) | RCL 2.5 + ring 2.1 = 4.6 mm |

The AB's width direction turns 14° along its free span; its medial origin
edge ends on the posterior part of the insertion, which is what miyake2012
(abstract) reports for medial origins.

## Calibration (not a validation)

Each body's C₃ and C₅ are multiplied by one factor so that it is as stiff as
the line model's spring (`miguel2017`, `terzini2017`, from Regan 1991). The
straight bands are pulled in the finite-element model (origin held,
insertion moved along the line between the footprint centres, slope between
7 and 10 % of the free span) and scaled to 0.5 %; the wrapped bands are set
from their size.

| Body | Target | Factor | C₃, C₅ | Check |
|---|---|---|---|---|
| AB | 72.3 N/mm | 0.820 | 0.47, 383 MPa | pulled 72.0 N/mm |
| PB | 52.2 N/mm | 0.611 | 0.35, 286 MPa | pulled 52.1 N/mm |
| RCL | 15.5 N/mm | 0.052 | 0.03, 24 MPa | pulled 15.4 N/mm |
| LUCL | 57.0 N/mm | 0.606 | 0.35, 283 MPa | from size: tangent modulus 258 MPa |
| Annular | 28.5 N/mm | 0.171 | 0.10, 80 MPa | from size: 79 MPa over 279° of ring |

The AB's 383 MPa is above the 85–125 MPa that R8 section 2 derives from
the same spring over a 12–18 mm² section, because the free span is shorter
(18.1 mm) and the bound footprints carry no strain.

## Reference stretch (constructed)

R8 section 6.7's rule (the AB's anterior edge 2.7 % in extension, after
lujan2007; its posterior edge slack by 2.15 mm, after jordan2019) was built
first and not kept: on these footprints every column of the AB lengthens by
9 to 30 % between the atlas pose and 90° (chords between the footprints'
edges, forearm turned about the fitted axis), so the rule left the
posterior columns strained by 18 % and the bodies holding several hundred
newtons at rest at 90°. The line model's bands made continuous (taut from
0° anteriorly to 85° posteriorly) still strained the anterior columns
10–13 % at 90°. Kept, column by column:

- AB: just taut at an angle running from 60° (anterior edge) to 90°
  (posterior edge). Chosen with the 90° tests in view.
- PB: just taut where its chord is longest over 0–100° (Terzini's posterior
  band, active from 100°; with the line model's 80° the body held 72 N at
  rest at 90°, wrapping the trochlea).
- RCL: just taut where longest over 0–60° (constructed between "taut in the
  atlas pose", which strains it 12–30 % at 90°, and "slack over the arc").
- LUCL, annular: just taut in the atlas pose (as the line model).

At rest at 90° the bodies pulled on the humerus with AB 14 N, PB 9 N,
RCL 6 N, LUCL 4 N (measured before the lateral origins were moved to the
axis; line model: AB anterior band 10 N, the rest under 1.5 N).

## Validation against cadaver measurements (passive, no muscles)

Both models through the same harness (`rest` reached in 15° steps, no
gravity, forearm held supinated as in the atlas; force control with all
five loose coordinates free; displacement control with valgus held and
slides and axial turn free).

| Test | Measured | Line bundles | Bodies |
|---|---|---|---|
| roth2021, 90°, torque at 5° valgus, intact | 6.23 ± 1.30; 7.11 ± 3.15 N·m | 9.24 N·m (above both) | **5.36 N·m (within 1 SD of both)** |
| roth2021, slope 0–5°, intact | 2.29 ± 0.57; 2.16 ± 0.88 N·m/° | 1.58 (through rest; 2.3 from 1–5°) | 0.91 through rest; 1.4 from 1–5° (below) |
| roth2021, 5° after AB release | 1.90 ± 0.54; 3.31 ± 1.82 N·m | 0.89 N·m (below) | **1.91 N·m (within 1 SD of both)** |
| roth2021, slope after release | 0.91 ± 0.34; 1.24 ± 0.65 | 0.12 (below) | 0.38 through rest; 0.40 from 1–5° (below) |
| solitro2021, 90°, stiffness 0.5–5 N·m, intact | 1.52 ± 0.51 N·m/° | 2.19 (within 2 SD) | **1.43 (within 1 SD)** |
| solitro2021, AB and transverse ligament cut | 1.26 ± 0.32 N·m/° | 0.27 (far below) | 0.18 (far below; the joint opens 26.7° at 5 N·m) |
| huffman2023, AB strain at 5 N·m, 90° | 8.1 ± 5.7 %; 6.4 ± 3.9 % | 8.1 % | **9.8 % (within 1 SD)** |
| huffman2023, intact stiffness | 1.60–1.64 N·m/° | 2.19 | 1.43 |
| liu2022mcl, valgus at 2 N·m, 30° | 4.76 ± 1.86° | 2.61° | **5.34°** |
| 60° | 3.70 ± 0.95° | 2.39° | **4.37°** |
| 90° | 2.52 ± 0.80° | 2.21° | **2.86°** |
| 120° | 1.17 ± 0.70° | 1.67° | **1.52°** |
| kwak2021 proxy: 2 N·m varus, 30°, intact | (no direct target) | 3.45°, radiocapitellar gap 0.38 → −0.12 mm | **15.1°**, gap stays closed |
| 90°, intact | | 2.93° | 8.7°, gap −0.09 → 0.17 mm |
| lateral complex cut, 30° | joint opens 4 mm (2–5) more | opens without limit | opens without limit |
| lateral complex cut, 90° | 2 mm (2–3) more | opens without limit | no rest pose: the joint comes apart unloaded |

liu2022mcl was used to choose the line model's joint clearance (I17); the
bodies' reference angles were chosen with the 90° tests in view, so the
90° rows are not independent of that choice either. The valgus laxity of
the bodies falls with flexion as measured (5.3, 4.4, 2.9, 1.5° at 30, 60,
90, 120°; measured 4.8, 3.7, 2.5, 1.2°), each within one standard
deviation; the line model's hardly changes (2.6, 2.4, 2.2, 1.7°) and is
within one standard deviation only at 90°.

What the comparison shows:

- **Medial side, intact, at 90°.** The bodies meet roth2021's torque at 5°,
  solitro2021's stiffness and huffman2023's strain within one standard
  deviation, where the line bundles are too stiff in roth2021's test
  (9.2 N·m). The bodies have a neutral zone the lines lack: 1.7° under the
  first 0.5 N·m. In a pure valgus turn (slides held) they give 15.6 N·m at
  5°; with the slides free the ulna slides 1.4 mm back and 1.6 mm up and
  the moment is 1.9 N·m (measured before the lateral change below,
  `diagnose_where_the_valgus_moment_goes_at_90_degrees`): the bodies, bound
  over broad footprints, hold the ulna's translation less than the lines.
  Halving every reference strain (`sensitivity_of_the_valgus_response_to_the_reference_stretch`)
  changes the torque at 5° to 7.10 N·m and the laxity at 2 N·m to 3.13°;
  with every fibre just taut in the atlas pose (factor 0) they are 3.02 N·m
  and 4.25°. The result depends on the constructed reference stretch about
  as much as the measurements spread.
- **AB released.** With the anterior bundle cut, the bodies meet roth2021's torque at 5° (1.91 N·m against 1.90 and 3.31), where the lines fall below (0.89 N·m), but both models are far too lax under force control (solitro2021: 0.18 and 0.27 against 1.26 N·m/°): nothing but the posterior bundle and the bony fit is left to hold the medial side, and neither model has the capsule, the flexor-pronator mass or the transverse ligament that hold the cadaver joint (solitro2021 finds the AB and TL cut together only 17 % softer).
- **Lateral side** (round 2 found and mended the causes; see Round 2, step 1). The lateral bodies do not hold varus: 15° at 30° and
  8.7° at 90° under 2 N·m, against 3.5° and 2.9° for the lines. The lateral
  ulnar collateral ligament has no contact in this round (with contact the
  tissue search did not balance at the first pose), so under load it
  straightens through the radial head instead of wrapping it; the radial
  collateral ligament is slack below 60° by construction and pulls on the
  compliant ring. With the measured epicondyle offsets (bernholt2020)
  instead of the flexion-axis origin the varus laxity at 30° was 26.6°. The
  lateral targets (kwak2021, bauer2026) are not met and were not tried
  beyond this proxy.

## What is measured, chosen, constructed

- **Measured (elbow, full text):** footprint areas, widths, thicknesses
  (except the AB's, chosen within the measured range), the radial notch arc,
  the radial head's cartilage, the calibration targets (second-hand springs).
- **Analogue:** the law and its shape constants (knee MCL).
- **Chosen or constructed:** the AB thickness (2.5 mm), the RCL's end
  widths, the LUCL origin width, the ring's height (abstract only) and
  placement, the posterior ring attachment, the RCL's tie area, the 1 mm
  clearance and 0.5 mm contact gap, the smoothing of the atlas surfaces,
  the PB's footprint moved medially, the AB's ulnar strip running distally
  from the tubercle, the LUCL insertion at the crest without the measured
  2.4 mm proximal offset (that point lies on a proximally facing ledge of
  the coarse atlas ulna where a band cannot be laid), both lateral origins
  on the flexion axis, every reference stretch, and the mesh.

## Deferred, and why

(Round 2 built the capsule, the LUCL's bone contact and its fusion with the ring, and the radius free on the ulna as an option, and kept the factorisation between balances; see Round 2. The rest of this list stands.)

- **Transverse ligament.** Both its ends are on the ulna, a rigid body, so
  it would carry nothing; solitro2021 finds cutting it does not change
  stiffness, which the model would reproduce trivially.
- **Capsule, solid cartilage, the tissue arm on the real elbow** (later
  rounds, as asked). Cartilage stays the elastic foundation.
- **Contact between ligament bodies, and of the LUCL with bone.** Not built
  or switched off; the LUCL passes through the ring's place and the ring
  through nothing (it is bound to the ulna and contacts the radius, which
  is hinged to the ulna, so it carries nothing in these tests).
- **The radius free on the ulna.** The forearm's rotation hinge still stands
  for the proximal radio-ulnar joint, so the annular ligament cannot be
  loaded.
- **Twisting the AB's fibres as miyake2012 describes, the funnel of the
  annular ligament, the quadrate ligament, viscoelasticity, the AB's
  layering with the flexor-pronator tendons.**
- **A cheaper solve.** The bodies make a balance of the elbow a hundred
  times slower than the lines; a predictor for the free nodes and fewer
  ring bricks would help.
