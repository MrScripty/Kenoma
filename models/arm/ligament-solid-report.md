# The elbow's ligaments as deformable bodies: first round (issue I39)

Written by hand, 2026-11-15. What the bodies are and how they were built is
in `ligament-spec.toml` (every value with its source or the word *chosen*
or *constructed*) and in the build's own report, `ligament-build-report.md`.
The numbers below were measured by the tests in
`crates/biomech_arm/tests/ligament_solids.rs`; the long ones are `#[ignore]`d
and their outputs are copied here.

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
- **Lateral side.** The lateral bodies do not hold varus: 15° at 30° and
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
