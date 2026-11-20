# Tissue round 18: the triceps test converged, the fascia as membranes, vessels displacing muscles, the volume curl's lost moment

Lane T, 2026-11-19. Base `feature/accurate-arm-baseline` at `556b43eb` (tissue round 17 merged). Brief: the triceps test at its converged resolution; the solver features round V1 needs (a sliding fascia sleeve, the deep fascia and septa as membranes, the forearm fascia with the lacertus fibrosus, the articularis cubiti's capsule ties), each with a 2 kg curl and made the default if met; vessels displacing atlas muscles; a diagnosis of the volume curl; `bae2021` registered.

**Labels.** *Measured* is a number this round's runs printed (logs in the worktree's `target/runs/`, not committed). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`. Runs were made at machine loads of 10–25 (other lanes' runs); wall times are for the record only.

__SUMMARY__

## 1. The triceps long head's test at its converged resolution

`a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` holds the long head of triceps alone at both ends and asks that, half active, it pull between 0.85 and 1.0 of **its own line muscle** in the atlas pose and at 60°. It compares the body with the line model, not with a measurement, so the body must be resolved finely enough that the answer no longer depends on the cubes.

`measure_single_muscles_beside_their_line_muscles`, `TISSUE_MUSCLES=triceps_long TISSUE_SPACINGS=0.008,0.007,0.006,0.005,0.004 TISSUE_ANGLES=11.9,60 TISSUE_ACTIVATIONS=0.02,0.5` (measured, 63 s for all five):

| Cubes | Nodes | 11.9°, half active: body ÷ line | 60°, half active | 60°: moment body ÷ line | Volume change (worst) | Deepest in bone (contact points) |
|---|---|---|---|---|---|---|
| 8 mm | 933 | **0.850** (0.8497) | 0.924 | 0.791 | +0.152 % | 0.22 mm |
| 7 mm | 1,240 | 0.885 | 0.958 | 0.945 | +0.159 % | 0.10 mm |
| 6 mm | 1,740 | 0.877 | 0.951 | 0.958 | +0.158 % | 0.15 mm |
| **5 mm** | 2,604 | **0.873** | **0.944** | 0.881 | +0.156 % | 0.10 mm |
| 4 mm | 4,412 | 0.885 | 0.945 | 0.828 | +0.157 % | 0.05 mm |

- **The pull ratio has converged from 7 mm down**: 0.873–0.885 in the atlas pose and 0.944–0.958 at 60°, without a trend (the spread is the lattice's scatter, not a drift). Mean of 6, 5 and 4 mm: 0.878 and 0.947 *(our arithmetic)*.
- **The 8 mm value's discretisation error** against that mean: **−0.028** (0.850 against 0.878) and **−0.023** (0.924 against 0.947). The 0.8497 that failed the test is the 8 mm lattice's error, not the body's.
- The moment ratio at 60° has not converged as cleanly (0.79–0.96, not monotone); the test does not ask it.

**The change:** the test now runs on **5 mm cubes**, the finest of the three the brief names and within 0.012 of 4 mm in both poses; the limits (0.85–1.0) and every other assertion are unchanged. It passes: 0.873 and 0.944 (measured, 31.5 s in the measure profile). The test's comment carries the table above and says why. This is a convergence fix of a test against the line model; no measurement's limit was moved.

## 2. The solver features: membranes on nodes of their own, sliding or touching or bonded

### 2.1 What was built (`crates/biomech`)

- **`tissue::membrane_body`** (new). A membrane is a body with nodes and **no bricks** (`membrane_body::body`: a `Solid` with no elements), carrying the incompressible sheet of `embedded_sheet` (neo-Hookean matrix and tension-only fibre families, R14g 3.1 without the toe) with each triangle's corner a node of its own, weight one (`free_sheet`, `FreeTriangle`). A triangle may be **built stretched** along a direction in its plane (`FreeTriangle::prestretch`): its reference shape is the built one shortened by `1/λ₀` along that direction, which gives the sheet a resting tension. `node_areas` gives each node a third of its triangles' areas. Three unit tests: nothing stored as built; a prestretch along the fibres pulls the edge with the law's tension to 1e-9; the body has its nodes and no bricks.
- **`CoupledTissue::add_membrane`** (`coupled/membranes.rs`, new): appends a membrane to the group of a given body (offsets, held nodes, the per-body lists, the group's factorisation reset); refused after the first balance or once a body has mass, viscosity or Prony laws (`CoupledError::MembraneTooLate`). Activations are an empty list for it (`TissueArm::activations` adds them).
- **`CoupledTissue::add_slide`**: holds membrane nodes to a body's **closed surface** by a permanent interface of round P10 (`SharedInterface`), the body's surface as the patch, the penalty the contact penalty between bodies, held against the plane through each node's closest point and **paired again at the start of every solve** (`hold_slides`, which books the change of energy in `augmentation_energy`, as P10's renewals are). `slide_tractions` reports each point's pressure, shear, slip and gap.
- **`InterfaceLaw::Touching`** (new, `interface.rs`): **frictionless contact that may lift off**, `½ k A min(0, g − g₀)²`. Its stiffness block is added only while pressed. The other laws are unchanged arm for arm.
- **Shared-file edits, inert without a membrane:** `coupled.rs` +27 lines (the `slides` field, `GroupTerms::slides`, two calls, one error variant, the module); `mod.rs` one line. With no membrane `group_slides` is empty and `hold_slides` loops over nothing, so every run without `TISSUE_FASCIA` is the same computation as before, bit for bit by construction (the default curl was not re-run to show it; its recording is tissue round 17's on this base).

**Why not the tied normal.** The first sleeve curl used P10's frictionless tied normal (`Sliding(Free)`, an equality: the membrane can neither enter nor leave the body's surface). After its first balance the sleeve *pulled* the muscles outward on average (mean pressure −25 to +1 mmHg by body, measured), because the hull's nodes had been laid onto the bodies inward of the hull, so the ring is concave there and its tension pulls out. Fascia rests on the muscles through loose tissue that presses far more readily than it pulls **(judgement)**; the run was stopped after its first balance and the touching law built.

### 2.2 The test (`crates/biomech/tests/tissue_membrane_body.rs`)

A stiff rubber cylinder (shear modulus 1 MPa, radius 10 mm, 60 mm long, 2.5 mm cubes) bound at both ends; round its middle 40 mm a sleeve of 9 rings of 24 nodes on its surface vertices, fibres round the hoop, built stretched 0.5 % round it, its lowest ring bound, the brachial fascia's law (0.60 mm, C₁ 0.30 MPa, fibres 80 MPa). Measured:

| Law | Middle ring: pressure, Laplace's `F λ / r` | Free end: moved along the cylinder | Slip over the cylinder's surface | Shear on the cylinder |
|---|---|---|---|---|
| tied normal, frictionless | 10,717 Pa, 10,815 Pa (−0.9 %) | 0.0488 mm | 0.0883 mm | 0 |
| touching (frictionless contact) | 10,717 Pa, 10,815 Pa | 0.0488 mm | 0.0883 mm | 0 |
| bonded | — | 0.0106 mm | 0.0009 mm | — |

The plane-stress matrix at the measured hoop stretch (1.00218) and free along the cylinder shortens it by 0.0435 mm over 40 mm *(our arithmetic)*; the frictionless sleeve slips by more than that because the squeezed rubber's surface bulges the other way. **The pass marks were changed once, and are reported as such:** set before the first run, "the free end moves five times as far frictionless as bonded" failed at 4.6 times (the bonded sleeve moves with the rubber's own surface); the test now asks the slip over the surface (frictionless more than the plane-stress shortening; bonded under a fiftieth of it; touching within 2 % of the tied normal on a sleeve pressed everywhere) and Laplace within 3 %. P10's `tissue_interface.rs` tests pass unchanged (6 passed).

### 2.3 The anatomy builder (`crates/biomech_arm/src/tissue_fascia.rs`, new)

Toggle `BodySettings::fascia` (`FasciaParts`: `sleeve`, `septa`, `forearm`, `lacertus`; all off in `with_spacing`), env `TISSUE_FASCIA` (read in `tests/common/mod.rs`; `septa` brings the sleeve, `lacertus` the forearm's fascia). The module description gives every value and its source; in short:

- **Brachial sleeve:** rings square to the humerus's axis every cube edge from 0.30 to 0.93 of the shoulder-to-elbow length, each the convex hull of the bodies' and the humerus's vertices within half a cube edge of the plane (the hull stands in for the fascia, as R14g2 4.2 uses it), cut into 32 nodes by rays at equal angles. Nodes within half a cube edge of a body are laid on it and **touch it frictionlessly**; the others span the grooves. Law: 0.60 mm in front, 0.80 mm behind (`pirri2021`), C₁ 0.30 MPa, fibres 80 MPa (fascia lata, `szotek2024`, `bonaldi2023`), ±38° to the axis, and along (0.6) and round (0.4) within 60 mm above the elbow (`macchi2014`, R14g2 1.3). **Built stretched** round the limb so that by Laplace's law it holds the resting 8 mmHg (R14g2 2.2; no prestrain of limb fascia is measured, R14g2 section 3): λ₀ − 1 = p r / k with the sheet's hoop stiffness `k = t₀ (8 C₁ + E_f Σ wᵢ sin⁴φᵢ)` (a unit test checks it against the law): λ₀ 1.0013–1.0054. Bound: the top ring to the humerus (standing in for its continuation into the deltoid and axillary fascia, **judgement**), and the lowest ring's nodes within a cube edge of the humerus (the supracondylar ridges). 736 nodes, 1,408 triangles, 444 cm², 41 bound.
- **Septa** (with the sleeve): per ring, a strip from the humerus's most medial (lateral) vertex in the ring's plane, bound to the humerus, to the sleeve's node furthest that way, over R14g2 4.2's levels (medial 0.30–0.90, lateral 0.40–0.95, cut at the sleeve's end). 1.0 mm (`tubbs2009`), fibres 80 MPa along the axis (0.8) and across (0.2) (`dones2015`). No resting tension. The muscles do not touch the septa (the septa hold the sleeve to the bone; the bodies keep apart by their own contact).
- **Forearm fascia:** as the sleeve round the forearm's three bodies (brachioradialis, pronator teres, ECRL) and the ulna and radius, from 15 mm below the elbow's centre to 0.55 of the ulna's length; 0.71 mm (`pirri2021`); nodes within 3 mm of the ulna bound to it (the subcutaneous border), the top ring's nodes within a cube edge of the humerus bound to it (the epicondyles). Over the forearm muscles that have no bodies (tissue round 15) it spans the hull's chord **(judgement)**.
- **Lacertus fibrosus:** a band of four triangles from three nodes **bonded** to the short head of biceps, across 18 mm (`joshi2014` 15.7–17.6 mm) on its medial face 10 mm above the elbow's centre, to the three forearm-fascia nodes nearest the medial front 35 mm below the fascia's start (`stecco2009myo` 4.7 cm high; `caetano2018` 4.5–6.2 cm). R14g table 3.2: 0.85 mm (`blasi2019`), C₁ 0.185 MPa, fibres 100 MPa, the main family along the band (0.8) and one along the tendon (0.2); slack at its built length (R14g 3.3).
- `TissueArm::fascia` keeps what was built; `tissue_lift.rs` prints each membrane and, for each body it lies on, the mean and largest pressure, largest slip and gap, after the first balance and at the end. The stress recorder (`tissue_stress.rs`, three lines) reads the muscle bodies only.


__CURLS__

## 4. Vessels displacing the muscles (the volume's rules)

Built by this round's helper; the full account, with every table, is `reports/tissue-round18-volume.md` section 1 (commits `473442a6`, `4c7405b9`, `119d80e0`, merged here).

- **The rule:** `[gap.displace]` of the `neurovascular_bundles` gap rule in `models/arm/volume/volume-rules.toml`, `bundles = "vessels" | "all" | "none"`. Where a vessel's measured centreline (`vessels_interim/centrelines.json`, R18b) lies inside the deep fascia, at the rule's levels, the muscle voxels within its tube (radius plus the 0.5 mm sheath) become bundle filler: **research beats the atlas**, which draws muscles over its own vessels. Those voxels count toward the measured filler share (6.2 %, `gallagher2014`); the share growth gives the muscles their volume back elsewhere (an atlas-basis group's total leaves the displaced voxels out). Tendon voxels stay tendon; the nerves do not displace (R18a's paths are coarse); the basilic vein does not (`displaces = false`: it took flexor carpi ulnaris and the triceps's medial head where it should be subcutaneous, **judgement**). A unit test checks the rule.
- **Measured:** the bundles' reserved space 5.94 → **18.82 cm³**, 12.88 cm³ of it taken from muscle (the medial brachial vein from the short head of biceps 4.21, the brachial artery from the short head 1.42 and brachialis 1.10, the ulnar vein from FDS 1.27, the ulnar artery from FDP 0.93, the deep brachial artery from the triceps's medial head 0.72, the radial artery from pronator teres 0.53 cm³). Every elbow-group member ends at 1.00 of its target (brachialis 126.6 against 128.2 cm³ in round 17); forearm members within 0.03 of round 17. Filler and bundles stay within 6.2 % in every section but z 813.5 mm (14.7 %, over before this round). `bundles = "none"` reproduces round 17's volume voxel for voxel.
- **On in the committed volume rules**, rebuilt (`arm-surfaces.json`, `tissue-volume.json` and their reports); `arm_volume --check` and `arm_builder --volume --check` pass. No default run reads the volume, so no default curl changes. Its curl would be the volume curl, which section 5 says not to retry yet.


## 5. The volume curl's lost moment: diagnosed; not retried

The helper's measurement (`reports/tissue-round18-volume.md` section 2; a new ignored test, `measure_the_flexors_together_at_the_front_of_the_elbow`, and `measure_how_a_body_turns_the_elbow` reading the variant's tissue): the six flexors on round 17's volume at 80°, at the atlas curl's activations there, elbow moment by body (N·m, measured):

| Body | Line muscle | Atlas body, no pairs | Atlas, pairs | Volume body, no pairs | **Volume, pairs** |
|---|---|---|---|---|---|
| biceps (long and short) | 7.11 | 3.78 | 3.60 | 3.57 | **0.63** |
| brachialis | 10.81 | 6.25 | 5.39 | **2.16** | **1.38** |
| brachioradialis | 3.50 | 2.27 | 2.39 | 2.31 | 1.66 |
| pronator teres | 0.59 | −0.33 | 0.05 | −0.59 | 0.88 |
| ECRL | 0.84 | −0.09 | −0.35 | −0.23 | −0.20 |
| all six | 22.85 | 11.89 | 11.08 | 7.23 | **4.35** |

**Where the moment is lost:**
1. **The volume's brachialis body** (55–57 % of the six bodies' shortfall against their lines, 88–91 % of their shortfall against the atlas bodies). Fully active alone its pull is 0.27 / 0.18 / 0.14 of its line muscle at 60 / 80 / 90° (atlas 0.70 / 0.59 / 0.56) with the right lever (24.1 mm). Its pull saturates near 160 N at any activation: its fibres pull on its own bound origin (8.3 kN summed over the bound nodes, 178 N net), 31 % of its volume is stretched beyond 1.2 of optimal length, and grown to its measured share into the biceps's deep half it is 140 mm long (atlas 106 mm).
2. **The biceps–brachialis contact** (2.88 N·m, the atlas's 0.81): the biceps presses on the brachialis with 90.5 N (atlas 15.4 N) and its own pull falls from 108.5 to 30.8 N. Dropping that pair only moves the loss (brachialis then presses on pronator teres).
3. Pronator teres at twice the atlas's size is **not** the loss at the curl's activations.

At the failed curl's ×1.6 activations the order is the same without pairs (10.87 against 35.36 N·m); with pairs the six did not balance (0.26 N left after 400 iterations, stopped at 82 min), as the curl shook there. **The fix (judgement):** R13a's two-headed brachialis in the builder (a superficial head on a round tendon to the ulnar tuberosity, loosely held at its origin; a deep head fanning to the coronoid, firmly held; fibres 86 mm, `holzbaur2005`), not a volume rule (no measured brachialis length is registered to set one). Section 4's rebuild alone lifts the volume's brachialis at ×1.6 from 3.12 to 4.39 N·m and the six from 10.87 to 12.20 N·m: better, not enough.

**The volume curl was not retried** (the brief asked to diagnose before retrying): the diagnosis says its cause is in the brachialis's body, which this round did not rebuild, and a retry costs over an hour of the one long run this lane may have at a time **(judgement)**. It stays failed (tissue round 17: stopped at 79.8°). `surfaces=atlas` stays the default.


## 7. `bae2021` registered

`reference/sources/arm-connective-tissue.toml`, `[bae2021]`: Bae DW, An JY (2021), *Cross-sectional area reference values for high-resolution ultrasonography of the upper extremity nerves in healthy Asian adults*, Medicine (Baltimore) 100(18):e25812, doi 10.1097/md.0000000000025812, PMC8104199. Read in full this round (Europe PMC full text): 107 healthy Korean adults (mean 46.2 y, 24–75, 56 women) screened by nerve conduction; one examiner, Siemens ACUSON S2000, 6–18 MHz; dominant side only. Table 3, musculocutaneous nerve at the axilla: under 40 y 3.78 (1.25), 40–59 y 3.9 (1.43), 60 y and over 3.74 (1.13) mm² (no age effect, P 0.96); men 4.18 (1.35), women 3.48 (1.13) mm² (P 0.004). Licence printed on the article: CC BY-NC 4.0 (`non-commercial`; the derived area feeds the model, no verbatim copy is kept). `sources.py check`: 2,040 sources ok. Subject metadata for the 107 adults (R14f asks for `subjects/connective-tissue.toml`) are not entered: there is no `reference/subjects/` directory on this base.

__CHECKS__

__OWNER__
