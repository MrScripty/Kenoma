# Tissue round 18: the triceps test converged, the fascia as membranes, vessels displacing muscles, the volume curl's lost moment

Lane T, 2026-11-19. Base `feature/accurate-arm-baseline` at `556b43eb` (tissue round 17 merged). Brief: the triceps test at its converged resolution; the solver features round V1 needs (a sliding fascia sleeve, the deep fascia and septa as membranes, the forearm fascia with the lacertus fibrosus, the articularis cubiti's capsule ties), each with a 2 kg curl and made the default if met; vessels displacing atlas muscles; a diagnosis of the volume curl; `bae2021` registered.

**Labels.** *Measured* is a number this round's runs printed (logs in the worktree's `target/runs/`, not committed). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`. Runs were made at machine loads of 10–25 (other lanes' runs); wall times are for the record only.

## Summary

| Task | Outcome |
|---|---|
| 1. The triceps long head's test | **Fixed by convergence, not by a looser limit.** Over 8/7/6/5/4 mm cubes the half-active body pulls 0.850/0.885/0.877/0.873/0.885 of its line muscle in the atlas pose and 0.924/0.958/0.951/0.944/0.945 at 60°: converged from 7 mm down; the 8 mm value's discretisation error is −0.028 and −0.023. The test now runs on 5 mm cubes (passes: 0.873, 0.944; limits unchanged). |
| 2. Solver features | **Built:** membranes on nodes of their own (`biomech::tissue::membrane_body`; `CoupledTissue::add_membrane`, `add_slide`), built stretched for a resting tension, held to the bodies by P10's interface with a new **frictionless contact law that may lift off** (`InterfaceLaw::Touching`) or bonded. Laplace within 0.9 % on a test sleeve. |
| 2. Anatomy, each with a 2 kg curl | **Sliding sleeve: MET (default).** **Deep fascia's septa as membranes: MET (default with the sleeve).** **Forearm fascia with the lacertus fibrosus: met by its claim only** (stray 2.95°, brachialis at full activation, model-error −35 N·m): **a toggle, not adopted.** **Articularis cubiti's capsule ties: not built** (no capsule surface in the tissue solver; the research says the tie carries little). Re-recorded on the merged base: MET, 0.12° off, stray 1.03°. |
| 3. Vessels displacing muscles | **Built, on in the committed volume rules:** 12.30 cm³ (12.88 before vessels round 2's centrelines) of atlas muscle within the measured vessels' tubes becomes bundle filler, inside the measured filler budget; the share growth restores every muscle's measured volume. |
| 4. The volume curl | **Diagnosed:** the moment is lost first in the volume's brachialis body (0.18 of its line at 80°, pulling on its own origin) and second in the biceps–brachialis contact. **Not retried** (the cause is in the brachialis's body, not rebuilt this round). |
| 5. `bae2021` | **Registered** (read in full; CC BY-NC 4.0). |

Curls run: six 2 kg curls, all reported (sections 2.1 and 3): two stopped after their first balance (the tied-normal sleeve; a forearm run without its lacertus), four completed (sleeve, sleeve with septa, all four parts, the default re-recorded on the merged base).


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

The plane-stress matrix at the measured hoop stretch (1.00218) and free along the cylinder shortens it by 0.0435 mm over 40 mm *(our arithmetic)*; the frictionless sleeve slips by more than that because the squeezed rubber's surface bulges the other way. **The pass marks, each derived from the mechanics, not from a run** (stated in the test's comments). Laplace: the reading may differ from the circle's `F λ / r` by the ring's discretisation error, the 24-gon's `1 − cos(π/24)` plus the cylinder's 48 facets' `1 − cos(π/48)`, 1.07 % (measured −0.9 %). Frictionless: the slip exceeds the plane-stress shortening (the rubber's surface moves the other way). Touching: identical to the tied normal to a millionth where every node presses (measured identical). Bonded: the slip is at most the bond's give, pressure over penalty, 6.8 µm (measured 0.94 µm). The mark first set before any run, "the free end moves five times as far frictionless as bonded", failed at 4.6 because a bonded sleeve moves with the rubber's surface; it is replaced by the derived marks above, and the first draft's 3 % and 2 % marks, which were not derived, are gone. P10's `tissue_interface.rs` tests pass unchanged (6 passed).

### 2.3 The anatomy builder (`crates/biomech_arm/src/tissue_fascia.rs`, new)

Toggle `BodySettings::fascia` (`FasciaParts`: `sleeve`, `septa`, `forearm`, `lacertus`; all off in `with_spacing`), env `TISSUE_FASCIA` (read in `tests/common/mod.rs`; `septa` brings the sleeve, `lacertus` the forearm's fascia). The module description gives every value and its source; in short:

- **Brachial sleeve:** rings square to the humerus's axis every cube edge from 0.30 to 0.93 of the shoulder-to-elbow length, each the convex hull of the bodies' and the humerus's vertices within half a cube edge of the plane (the hull stands in for the fascia, as R14g2 4.2 uses it), cut into 32 nodes by rays at equal angles. Nodes within half a cube edge of a body are laid on it and **touch it frictionlessly**; the others span the grooves. Law: 0.60 mm in front, 0.80 mm behind (`pirri2021`), C₁ 0.30 MPa, fibres 80 MPa (fascia lata, `szotek2024`, `bonaldi2023`), ±38° to the axis, and along (0.6) and round (0.4) within 60 mm above the elbow (`macchi2014`, R14g2 1.3). **Built stretched** round the limb so that by Laplace's law it holds the resting 8 mmHg (R14g2 2.2; no prestrain of limb fascia is measured, R14g2 section 3): λ₀ − 1 = p r / k with the sheet's hoop stiffness `k = t₀ (8 C₁ + E_f Σ wᵢ sin⁴φᵢ)` (a unit test checks it against the law): λ₀ 1.0013–1.0054. Bound: the top ring to the humerus (standing in for its continuation into the deltoid and axillary fascia, **judgement**), and the lowest ring's nodes within a cube edge of the humerus (the supracondylar ridges). 736 nodes, 1,408 triangles, 444 cm², 41 bound.
- **Septa** (with the sleeve): per ring, a strip from the humerus's most medial (lateral) vertex in the ring's plane, bound to the humerus, to the sleeve's node furthest that way, over R14g2 4.2's levels (medial 0.30–0.90, lateral 0.40–0.95, cut at the sleeve's end). 1.0 mm (`tubbs2009`), fibres 80 MPa along the axis (0.8) and across (0.2) (`dones2015`). No resting tension. The muscles do not touch the septa (the septa hold the sleeve to the bone; the bodies keep apart by their own contact).
- **Forearm fascia:** as the sleeve round the forearm's three bodies (brachioradialis, pronator teres, ECRL) and the ulna and radius, from 15 mm below the elbow's centre to 0.55 of the ulna's length; 0.71 mm (`pirri2021`); nodes within 3 mm of the ulna bound to it (the subcutaneous border), the top ring's nodes within a cube edge of the humerus bound to it (the epicondyles). Over the forearm muscles that have no bodies (tissue round 15) it spans the hull's chord **(judgement)**.
- **Lacertus fibrosus:** a band of four triangles from three nodes **bonded** to the short head of biceps, across 18 mm (`joshi2014` 15.7–17.6 mm) on its medial face 10 mm above the elbow's centre, to the three forearm-fascia nodes nearest the medial front 35 mm below the fascia's start (`stecco2009myo` 4.7 cm high; `caetano2018` 4.5–6.2 cm). R14g table 3.2: 0.85 mm (`blasi2019`), C₁ 0.185 MPa, fibres 100 MPa, the main family along the band (0.8) and one along the tendon (0.2); slack at its built length (R14g 3.3).
- `TissueArm::fascia` keeps what was built; `tissue_lift.rs` prints each membrane and, for each body it lies on, the mean and largest pressure, largest slip and gap, after the first balance and at the end. The stress recorder (`tissue_stress.rs`, three lines) reads the muscle bodies only.


## 3. The 2 kg curls with the fascia

Every curl: `tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight` (measure profile, `--features biomech/parallel`), 8 threads, `nice -n 10`, `TISSUE_VERBOSE=1`, recording to `target/runs/`; base `556b43eb` (with the helper's volume merge for the last). The comparison is tissue round 17's default, recorded on its merged base (`496428d4`); this round's base adds only round 17's merge, and the fascia-free path is unchanged.

| | Round 17 default (no fascia) | **A. Sleeve** (`TISSUE_FASCIA=sleeve`) | **B. Sleeve and septa** (`septa`) | **C. And the forearm fascia with the lacertus** (`all`) |
|---|---|---|---|---|
| Claim | MET, 110.2°, 0.07° off | **MET**, 110.1°, 0.08° off (0.030 rad/s) | **MET**, 110.2°, 0.06° off (0.030 rad/s) | MET by its claim, 110.2°, 0.11° off (0.066 rad/s) |
| Largest stray: lead-in; from the move's start | 1.28°; 1.01° | 1.30°; 1.03° | 1.31°; 1.14° | 1.35°; **2.95°** |
| At the end: wanted; model-error estimate; tissue; line muscles in the same state | 6.61; −12.84; 5.78; 18.41 N·m | 6.71; −14.59; 5.74; 20.14 N·m | 6.74; −14.86; 5.71; 20.43 N·m | 6.36; **−35.03**; 4.93; **39.51** N·m |
| Brachialis at the end: activation; pull, its line's | 0.502; 157.9, 367.3 N | 0.545; 172.4, 399.3 N | 0.553; 174.4, 404.6 N | **1.000**; 319.0, 724.7 N |
| Into bone; between paired muscles (1 mm limits) | 0.40; 0.40 mm | 0.40; 0.67 mm | 0.40; 0.82 mm | 0.40; 0.58 mm |
| Deepest overlap of any two (unpaired) | 0.68 mm (brachioradialis in biceps long) | **4.95 mm** (biceps short in triceps medial, 1.25 s) | **5.27 mm** (the same, 1.40 s) | 4.52 mm (the same, 1.30 s) |
| Fibres; passive structures and contacts stored | 12.12; 1.02 J | 12.42; 1.34 J | 12.49; 1.36 J | 19.92; **8.78 J** |
| Stored energy changed in place by the contact updates and the membranes' re-pairings | (not quoted) | +11.73 J | +8.67 J | +15.10 J |
| On the skeleton: tissue, line muscles; skeleton gained; unaccounted | 10.22, 0.93; 10.448; −0.0001 J | 10.18, 0.96; 10.449; −0.0001 J | 10.18, 0.96; 10.447; −0.0001 J | 9.74, 1.38; 10.453; −0.0001 J |
| Newton iterations (a solve) | 8,043 (15.3) | 14,026 (22.4) | 11,957 (20.3) | 12,561 (21.9) |
| Steps; whole run; memory | 1,376 s; 1,518 s; 402 MB | 3,519 s; 3,743 s; 537 MB | 2,619 s; 2,839 s; 533 MB | 2,737 s; ~2,960 s; 543 MB |

The membranes' interfaces, after the first balance and at the end (measured; mean pressure over each interface's reference area, mmHg):

| Membrane on | A: start → end | B: start → end | C: start → end |
|---|---|---|---|
| biceps long | 3.5 → 41.9 | 2.2 → 35.6 | 2.2 → 57.6 |
| biceps short | 3.3 → 25.3 | 3.1 → 22.9 | 3.1 → 41.9 |
| brachialis | 4.5 → 23.8 | 3.9 → 26.1 | 3.8 → 28.9 |
| triceps long; lateral; medial | 2.4, 2.0, 1.0 → 23.6, 16.2, 96.6 | 1.9, 2.1, 1.9 → 12.6, 10.6, 63.6 | 1.8, 2.1, 2.0 → 16.7, 17.2, 73.1 |
| forearm fascia on brachioradialis; pronator teres; ECRL | — | — | 2.9, 13.5, 1.9 → 69.2, 36.3, 45.0 |
| largest slip over a body | 60–64 mm (biceps) | 61–65 mm | 64–69 mm |

Peaks are 10–30 times the means (233 mmHg at the start, up to 2,139 mmHg at the end on the triceps's medial head): a node carries the pressure of its whole area, and the hull's corners carry the hoop tension's turn **(judgement: a finer ring would spread them)**. Built: the arm sleeve 736 nodes, 1,408 triangles, 444 cm², 41 nodes bound; with the septa 776 nodes, 1,484 triangles, 588 cm², 81 bound; the forearm fascia 515 nodes, 964 triangles, 212 cm² with the lacertus's 6.5 cm², 38 bound; the lacertus's three bonded nodes on the long head's common tendon. (With the septa, a sleeve node at a septum's outer edge counts the septum's triangles in its area, so those interfaces' areas and the means over them are inflated by up to 50 %; noted, not corrected.)

**Against measurements.**
- **Resting pressure** (R14g2 2.2: 8 mmHg, range 2–15, `rydholm1983`, `blangsted2005`): after the first balance the sleeve holds **1.0–4.5 mmHg** on the bodies (built for 8 mmHg by Laplace; the bodies give way and the hull's grooves lift off). Inside the measured range for most bodies, below its centre.
- **During contraction** (`blangsted2005`, `vedsted2006`: 30–49 mmHg in biceps at 10 % of MVC, 42 at 20 %, mid-belly; less beneath the fascia, `sejersted1984`): at the end of A and B, with biceps at 0.26 activation, **23–42 mmHg** beneath the sleeve over biceps and brachialis. Of the measured order, not a test of it **(judgement)**.

**Readings.**
- **A and B meet the claim and pass the curl's checks** (contact within its limits; the skeleton's energy accounted for to 0.0001 J). The stray and the model-error estimate move little (1.01 → 1.03 and 1.14°; −12.8 → −14.6 and −14.9 N·m), the bodies deliver about what they did (5.7 against 5.8 N·m at the end), and the brachialis is driven a little harder (0.55 against 0.50).
- **What got worse (before every pair was kept apart, section 3.1):** the iterations (1.5–1.7 times), the time (about twice; the machine was also busier), the energy the re-pairings and contact updates put in place (8.7–11.7 J; P5 measured 0.3–2.2 J a curl for the contact alone; this round did not separate the two), and **the deepest overlap of an unpaired pair: the short head of biceps in the triceps's medial head, 5 mm** (round 17: 0.68 mm). That pair is not among the 19 kept apart (their surfaces are more than a cube apart in the atlas pose), and it is the pair tissue round 16 found 13 mm deep with the medial septum's band: the sleeve's pressure drives the two compartments together on the medial side where nothing separates them **(judgement)**. The septa as built do not touch the muscles, so they do not stop it.
- **C (the forearm fascia and the lacertus) is met by its claim only:** the elbow lags 2.95° in the move, the passive structures store 8.8 J (1.4 without), the controller's estimate of the model's error is −35 N·m and the brachialis ends at full activation. The forearm fascia, bound to the humerus at its top ring and along the ulna, and wrapping the forearm's bodies, resists flexion **(judgement: its top ring is bound across the joint; the real fascia there is continuous with the brachial fascia and the epicondylar origins, which this construction does not have)**. It is the area-binding verdict of round 17 again: met, every other measure worse.

**Defaults (the owner's rule: met and its checks pass):**
- **The sleeve and the septa are the default** (`tissue_fascia::DEFAULT_PARTS` in `BodySettings::with_spacing`; built only when every body of the definition is, so measurements of bodies alone are unchanged; the builder's relaxation never builds them). `TISSUE_FASCIA=none` restores the bodies as before.
- **The forearm fascia with the lacertus stays a toggle** (`TISSUE_FASCIA=all`).
- The default recording, `models/arm/recordings/elbow-curl.kenrun`, is section 3.1's run (every pair kept apart). Before that, the default (sleeve and septa, 19 pairs) was re-run on the merged base `31e0a0fe` (joint rounds 12–13 and the rounds before them; `300a4d70`, merged after, changes no tissue input): **MET**, peak 110.2°, **0.12°** off at the end (0.044 rad/s), stray **1.28°** in the lead-in and **1.03°** once moving; at the end wanted 6.53, model-error estimate **−13.64**, tissue 5.80, line muscles in the same state 19.13 N·m; brachialis 0.521 (167.5 against 380.7 N); 0.68 mm into bone, 0.40 mm between paired muscles, unpaired overlap 4.45 mm (biceps short in triceps medial at 1.10 s); fibres 12.50 J, on the skeleton 10.18 and 0.97 J, stored 1.35 J, unaccounted −0.0000 J, the contact updates and re-pairings **+32.1 J** in place (B: 8.7 J on the base before; not separated); **12,261** iterations (18.5 a solve); steps 2,578 s, run 2,825 s, 523 MB. Pressures under the sleeve at the end: biceps long 40.7, short 21.5, brachialis 45.7, triceps medial 13.2 mmHg.

### 3.1 Every pair kept apart (after the lead's review)

With the sleeve, the short head of biceps sank 4.5–5.3 mm into the triceps's medial head. That pair was not kept apart, because the contact keeps apart only the pairs whose surfaces come within a cube (8 mm) of each other in the atlas pose (19 of the 36), and these two are 10.4 mm apart as built (nearest vertices, *our arithmetic*; nine pairs lie 9–24 mm apart, the other eight further). The sleeve presses the compartments together, so any of them can meet. **Now, with the fascia on the whole arm, all 36 pairs of the nine bodies are kept apart** (`TissueArm::build`; without the fascia, the 19 as before), and the curl's contact check (the deepest point of a paired muscle under 1 mm) covers them all. R22b's 85 interface pairs are those of the forearm's 21 future bodies; for the nine bodies there are 36 pairs, and all are held.

**The default curl, re-run and re-recorded** (sleeve and septa, 36 pairs; base `8efebc42` with joint round 14; the later merges change no tissue input): **MET**, peak 110.2°, **0.13°** off (0.008 rad/s), stray **1.28°** in the lead-in and **1.05°** once moving; at the end wanted 6.80, model-error estimate **−13.54**, tissue 5.79, line muscles in the same state 19.19 N·m; brachialis 0.520 (171.0 against 381.7 N); **0.68 mm** into bone (brachialis in the humerus at 0.72 s), **0.40 mm** between paired muscles, **the deepest overlap of any two surfaces 0.39 mm** (biceps long in brachialis; was 4.45 mm); fibres 12.47 J, on the skeleton 10.18 and 0.97 J, stored 1.30 J, unaccounted −0.0000 J; contact updates and re-pairings +34.9 J in place; **12,524** iterations (20.0 a solve); steps 3,926 s and run 5,264 s at load 34–64; 593 MB.

Every pair over the recorded frames (`measure_where_the_recorded_bodies_overlap`, which now prints this table; surface points outside the attachment zones, either way, the deeper):

| Pair | Deepest | At | Pair | Deepest | At |
|---|---|---|---|---|---|
| biceps short in biceps long | 0.30 mm | 0.85 s | brachialis in brachioradialis | 0.37 mm | 1.15 s |
| biceps long in brachialis | **0.39 mm** | 1.00 s | pronator teres in brachialis | 0.20 mm | 0.60 s |
| pronator teres in biceps long | 0.36 mm | 1.45 s | triceps lateral in brachialis | 0.08 mm | 0.95 s |
| biceps short in brachialis | 0.30 mm | 1.60 s | brachialis in triceps medial | 0.14 mm | 1.70 s |
| **biceps short in triceps medial** | **0.22 mm** | 1.00 s | brachioradialis in pronator teres | 0.09 mm | 0.55 s |
| triceps lateral in ECRL | 0.34 mm | 0.80 s | ECRL in brachioradialis | 0.05 mm | 0.85 s |
| triceps lateral in brachioradialis | 0.18 mm | 1.15 s | ECRL in pronator teres | 0.04 mm | 0.70 s |
| triceps long in lateral; in medial | 0.11; 0.11 mm | 0.60; 0.90 s | triceps lateral in medial | 0.09 mm | 0.50 s |
| triceps medial in ECRL | 0.01 mm | 1.00 s | the other 15 pairs | 0.00 mm | — |

Every pair stays under 0.4 mm. **The sleeve and septa stay the default** (met with the pairs held, and the checks pass). Against the 19-pair run, the stray (1.05 against 1.03°), the model-error estimate (−13.54 against −13.64 N·m) and the iterations (12,524 against 12,261) barely move.

**Runs not completed, reported:** the first sleeve curl with the tied normal, stopped after its first balance (section 2.1); a forearm-fascia curl stopped after its first balance when it was found the lacertus had not been built (the short head's body ends 25 mm above the elbow's centre; the band is now bonded to the long head's common tendon).


## 4. Vessels displacing the muscles (the volume's rules)

Built by this round's helper; the full account, with every table, is `reports/tissue-round18-volume.md` section 1 (commits `473442a6`, `4c7405b9`, `119d80e0`, merged here).

- **The rule:** `[gap.displace]` of the `neurovascular_bundles` gap rule in `models/arm/volume/volume-rules.toml`, `bundles = "vessels" | "all" | "none"`. Where a vessel's measured centreline (`vessels_interim/centrelines.json`, R18b) lies inside the deep fascia, at the rule's levels, the muscle voxels within its tube (radius plus the 0.5 mm sheath) become bundle filler: **research beats the atlas**, which draws muscles over its own vessels. Those voxels count toward the measured filler share (6.2 %, `gallagher2014`); the share growth gives the muscles their volume back elsewhere (an atlas-basis group's total leaves the displaced voxels out). Tendon voxels stay tendon; the nerves do not displace (R18a's paths are coarse); the basilic vein does not (`displaces = false`: it took flexor carpi ulnaris and the triceps's medial head where it should be subcutaneous, **judgement**). A unit test checks the rule.
- **Measured (the helper's build, before vessels round 2):** the bundles' reserved space 5.94 → **18.82 cm³**, 12.88 cm³ of it taken from muscle (the medial brachial vein from the short head of biceps 4.21, the brachial artery from the short head 1.42 and brachialis 1.10, the ulnar vein from FDS 1.27, the ulnar artery from FDP 0.93, the deep brachial artery from the triceps's medial head 0.72, the radial artery from pronator teres 0.53 cm³). Every elbow-group member ends at 1.00 of its target (brachialis 126.6 against 128.2 cm³ in round 17); forearm members within 0.03 of round 17. Filler and bundles stay within 6.2 % in every section but z 813.5 mm (14.7 %, over before this round). `bundles = "none"` reproduces round 17's volume voxel for voxel.
- **Rebuilt from vessels round 2's centrelines** (its six re-made vessels, and its three second venae comitantes added as the bundles `brachial_vein_lateral`, `radial_vein_lateral`, `ulnar_vein_medial`), on the shortened ulna: **12.30 cm³** displaced and 6.40 cm³ of empty space kept; the medial brachial vein, now at its own size beside its artery, takes 1.20 cm³ of the short head of biceps (4.21 before) and its pair 0.55 cm³; tendon left as tendon 2.00 cm³.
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

## 8. Checks and toggles

| Toggle | Default | Off |
|---|---|---|
| `TISSUE_FASCIA` (`BodySettings::fascia`, `tissue_fascia::FasciaParts`) | **`sleeve` + `septa`** (`DEFAULT_PARTS`), built only for the whole arm | `none`: the bodies as before (the membranes' code does not run: no membrane, no slides) |
| `TISSUE_FASCIA=forearm`, `lacertus`, `all` | off | — |
| `InterfaceLaw::Touching` | used by the fascia only | the other laws unchanged |
| the volume's `[gap.displace] bundles` | `"vessels"` | `"none"`: round 17's volume voxel for voxel |

- **Workspace tests, last run** (merged `c12d90ae`, with every pair kept apart and the rebuilt volume): **1,334 passed, 20 failed**, the same functions as below less the bone-bending lab, which bone round 4 fixed. **Earlier run** (measure profile, `--no-fail-fast`, merged `300a4d70`): **1,316 passed, 21 failed**, none of them this round's. The base reported 22 (joint round 14's ledger: its 21 and the bone-bending lab's chapter number); the one fewer is **`a_muscle_held_at_both_ends…`, which now passes**. The 21: the four wrist-strength and fibre-range tests of `atlas_forearm`, the shoulder's fibre lengths, the chapter-number and lab tests of `arm_catchup` (bone bending, beside the bodies, grasp, held tendons), `arm_part` (`joint_levers` ×4, `fit_to_person` ×3, `every_path_is_in_the_chapter_tables…`, `no_stature_puts…`), `interfaces_remesh`, and the real elbow's two (`flexion_moment_arms…`, `the_real_elbow_agrees…`), as joint rounds 13 and 14 list them.
- New tests, passing: `membrane_body` (3 unit tests), `tissue_membrane_body.rs` (1), `tissue_fascia` (3 unit tests); the helper's `bundles` unit test.
- `cargo clippy -p biomech -p biomech_arm -p arm_builder -p arm_volume --all-targets`: clean. rustfmt on every changed file (the workspace's other unformatted files, `arm_builder/src/elbow/seating.rs` and `biomech_labs/tests/joints.rs`, are not this round's).
- `arm_builder --check`: passes (the relaxation never builds the fascia; `tissue.json` unchanged).
- `sources.py check`: 2,040 sources ok (after the helper's displacement rule was given the atlas's registry id, `bodyparts3d-2009`, in place of `judgement`).
- `./book/build.sh`: built (with the wasm32 build of `biomech`). `node tools/labcheck/labcheck.mjs`: 109 laboratories, 0 failed.
- **`arm_volume --check` and `arm_builder --volume --check` pass** (fixed). After joint round 13 shortened the ulna, the rebuilt volume's **triceps long head joined with its common tendon** (`arm-surfaces.json`'s `joined`, drawn as one body) had **3 edges used by four triangles**: the tendon touched the long head along an edge only, two other labels between. `surface::make_manifold` repaired each label alone, not a joined group, so the builder refused the joined body as not closed. **Fix:** `make_manifold_grouped` also repairs each joined group as one label (`lib.rs` builds the groups from the tendon rules): 4 more cells changed, 0 problems left, the joined body closed; unit test `a_tendon_and_its_muscle_drawn_as_one_body_are_closed_together`. The volume was then rebuilt from vessels round 2's centrelines (section 4), and `tissue-volume.json` and its report from it.


## 9. For the owner

1. **The sleeve and septa are on by default** (their curls met with the checks passing), **with all 36 pairs of the nine bodies kept apart** (section 3.1: every pair under 0.4 mm over the curl). Costs measured: about 1.5 times tissue round 17's Newton iterations and two to three times its wall time (at much higher machine load). `TISSUE_FASCIA=none` restores the old bodies and the 19 pairs.
2. **The re-pairings' energy.** The contact updates and the membranes' re-pairings change the stored energy in place by 8.7–32 J a curl (P5: 0.3–2.2 J for the contact alone). The skeleton's energy still closes to 0.0001 J, but the tissue's own ledger does not separate the two; a finer ring (more nodes, each carrying less) or a smoothed patch would lower it.
3. **The forearm fascia with the lacertus is a toggle**: its curl strayed 2.95° and stored 8.8 J passively. Its top ring is bound across the joint (humerus and ulna), and the forearm's flexors have no bodies to rest it on. Next: tie it to the brachial sleeve over the elbow instead of the epicondyles, or wait for the forearm's bodies (roadmap step 5).
4. **The articularis cubiti's ties** wait for a capsule surface in the tissue solver.
5. **The volume:** keep the vessels' displacement on (no default run reads the volume). Retry the volume curl only after R13a's two-headed brachialis is built; the medial brachial vein is one tube for a pair (about 1.8 times their area).
6. **The resting pressure** under the sleeve is 1–4.5 mmHg against the composite 8 mmHg (range 2–15): built for 8 mmHg, the bodies give way and the grooves lift off. Whether to build it tighter waits for a measured fascial prestrain (R14g2 section 3 proposes how to measure it).

## Sources

Registry ids: `murray2002`, `pirri2021`, `szotek2024`, `bonaldi2023`, `macchi2014`, `tubbs2009`, `joshi2014`, `caetano2018`, `blasi2019`, `vedsted2006`, `sejersted1984`, `gallagher2014`, `holzbaur2005`, `gray1918`, `tubbs2006subanc`, `benes2024`, `bodyparts3d-2009`, `bae2021` (registered this round). Cited through R14g and R14g2 but not in the registry (their proposed ids): `dones2015`, `stecco2009myo`, `rydholm1983`, `blangsted2005`. No new sources were read this round besides `bae2021`.

