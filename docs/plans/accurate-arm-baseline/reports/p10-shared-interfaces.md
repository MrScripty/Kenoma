# P10: shared-surface interfaces between tissues

Round P10, written on 2026-11-17. It builds and measures the owner's proposal that R13c section 6 evaluated: each interface between two tissues is one shared surface, and the solver settles only the forces across it from the tissue on either side, instead of two closed surfaces pressed against each other with contact switching on and off.

Branch `worktree-agent-aa64a52dce54616a6`: `066b0585` (the work), `c3ed6a9f` (merge of `feature/accurate-arm-baseline` at `a876d5d5`, with P7), and the commit that adds this report. Every number below was measured on a machine at load 40–50 (other agents' curls, and a game); wall times are given for the record only, the counts decide.

## Summary

1. **Built, off by default:** `biomech::tissue::interface` (new module) with three laws written as energy terms: bonded; tied normal (frictionless); tied normal with R13c's saturating shear `τ = τ_max tanh(k_t δ/τ_max)` (defaults `k_t` = 1e6 Pa/m, `τ_max` = 300 Pa, selectable). Traction output per point (pressure, shear, slip, gap, both sides). A hook in `CoupledTissue` replaces the mesh-contact pairs by interfaces when `TissuePath::interfaces` is set (`TISSUE_PATH` `interfaces=shared|shared-free|shared-bonded`, `interface-reach=MM`, `interface-inside`, `interface-repair=N`).
2. **All options off: bit-exact with `bb61354e`.** The curl's setup and first 12 steps (`solver_cost.rs`, 28 state dumps) are the same byte for byte as a build of `bb61354e`.
3. **Prototype 1, two blocks: passes its marks** (bonded against one block, tied-normal sliding of 12 mm, the bounded shear law). But it is **not cheaper than today's contact** on this problem: 162–204 Newton iterations against 138 for the 14 loads.
4. **Prototype 2, sleeve and core (one shared surface from the start): passes its marks** (Laplace's `T = p a` within 1.4 %, no gap, frictionless > saturating > bonded shortening), and takes **43 Newton iterations against 140** for today's contact on the same problem, 4 symbolic analyses against 119, with no void (today's opens 0.25 mm).
5. **Prototype 3, biceps against brachialis (all 20 muscle pairs) on the existing atlas surfaces: fails its pass mark.**
   - With the closest point inside the energy (R13c's true potential), the arm's first balance does not converge: the search stalls at 0.075 N for 400 iterations at one place, on the creases of the closest-point distance.
   - With the closest point held through each search and renewed at the start of each solve, it runs: but the 12 steps take **584 Newton iterations against 296** (2.0×; the pass mark was under half), and the turning to 20° 1,391 against 322. Renewed within each solve as well, re-pairing never settles: 63–127 points change triangle at every renewal, and the 12 steps take 1,590 iterations.
   - Iterations begun below 1 N: 291 of 584 against 132 of 296. The share does not fall.
   - The whole 2 kg curl ran (2.41° largest stray, 0.34° from 110° at the end) but took 2.9× the Newton iterations, left nine of the twenty pairs with no interface (their surfaces more than 2 mm apart at rest), so the triceps' medial head ended 4.68 mm inside the lateral, and carried up to 1.9 MPa across interfaces whose points kept their atlas gaps after 40–50 mm of slip; the renewals changed the stored energy by 9.1 J.
6. **Energy (P5's trapezoidal rule on the blocks) does not hold** with either form of the shared interface: the largest change of kinetic plus stored energy is 0.91 (held pairing) and 6.4 (inside the energy) times the starting energy, against 0.06 with today's contact on the same problem. R13c's judgement that a closest point inside the energy would cure the trapezoidal rule's failure is not borne out.
7. **What the gaps do:** on the atlas surfaces each point keeps its rest gap `g₀` (up to the 2 mm reach either way). A held plane then reads a different gap on each neighbouring triangle, and the 1.25e9 Pa/m penalty turns microns of that difference into forces above the 10 mN tolerance; that is what keeps re-pairing from settling. The method needs the gap-free shared surfaces of R13c 6.4, which are a later round.

The sections below give the design, the pass marks (set before each run), the measurements, the double-sided rendering data, the checks, and the owner's decisions.

## 1. What was built

### 1.1 `crates/biomech/src/tissue/interface.rs` (new)

- **`SharedInterface`**, an `EnergyTerm`: A's points on the interface (`InterfacePoint`: the nodes that carry it, its reference area, its *anchor* — the triangle and barycentric place of B's side that faced it at rest — and its rest gap `g₀` and rest offset `r₀`), B's side (`InterfacePatch`: triangles of B's surface carried by B's lattice, `closed` when they are B's whole surface), and `InterfaceSettings` (law, penalty, reach).
- **Laws (`InterfaceLaw`):**
  - `Bonded`: `½ k A |r|²` with `r = x_a − a(x) − r₀`, the anchor carried by B's nodes (the tie of `tie.rs` anchored on B's surface).
  - `Sliding(Tangential::Free)`: `½ k A (g − g₀)²`, the tied normal: an equality, no active set.
  - `Sliding(Tangential::Saturating { stiffness, limit })`: the tied normal plus `A φ(|r|)`, `φ(s) = (τ²/k_t) ln cosh(k_t s/τ)`. `Tangential::loose_tissue()` gives R13c's 1e6 Pa/m and 300 Pa (`LOOSE_TISSUE_SHEAR_STIFFNESS`, `LOOSE_TISSUE_SHEAR_LIMIT`).
  - **The slip is a chord to a material anchor**, not R13c's convected surface coordinate. That keeps the shear term linear in the nodes and its second derivative exact. On a curved interface the chord's normal part is carried by the tied normal; the shear traction stays bounded by `τ` (module documentation).
- **Signed gap:** from the winding number of B's closed surface (as `mesh_contact.rs`), or from the face normal on an open patch. The face normal at edges and corners gave sign errors on the atlas surfaces, which made the energy jump and the arm's first search stop with no acceptable step after 25 iterations (94 N left); the winding number fixed that.
- **Two ways of pairing** (`SharedInterface::held`):
  - *inside the energy*: the closest point is searched at every evaluation. A true potential; its gradient `k A (g − g₀) u` is exact (envelope theorem), its stiffness the Gauss–Newton part.
  - *held*: each point is held against the plane through its closest point (`HeldPairing`), so the gap is linear in the nodes and the stiffness exact; `SharedInterface::renew` pairs again and reports how many points changed triangle and how many changed gap by more than `STALE_GAP_FRACTION` (1e-3) of the reach.
  - An exact second derivative of the distance round edges and corners (`k A (g − g₀) P/d`) was tried for the inside form and removed: points above flat neighbouring faces were classified into edge regions by rounding, and the term then spoilt Newton's convergence on the blocks (a 200-iteration stall at 6e-9 N).
- **Outputs:** `tractions(x)` (per point: A's point and B's closest point, B's normal, triangle, area, traction on A, pressure positive in compression, shear, slip, gap), `load(x)` (force on B, largest gap and slip, unpaired points), `pairing(x)`, `pairings(x)`.
- **Couplings:** the anchor's and the held pairing's node groups are declared, so the stiffness pattern of a held search is fixed (symbolic analyses: 28 against 136 on the blocks).
- `interface_samples`: the vertices and chord centres of a list of triangles, with areas from those triangles only.

### 1.2 Shared files (small edits)

- `coupled.rs` (+165 lines): `TissuePath::interfaces: Option<SharedInterfaces>`; `PairTerm::Shared`; `make_interfaces` (one interface per pair of bodies kept apart against each other's triangles, paired in the shape of the first balance; the second direction of a pair gets none); `hold_interfaces` (renewal at the start of each solve, and up to `repairings` times after it; the change of energy is added to `augmentation_energy`); `interface_tractions()`. Nothing runs when the option is `None`.
- `mod.rs`: `pub mod interface;`.
- `biomech_arm/tests/common/solver.rs`: the `TISSUE_PATH` keys.
- `biomech_arm/tests/tissue_lift.rs`: when interfaces are on, the largest slip, pressure, shear and gap per interface over the recorded frames.
- New test file `crates/biomech/tests/tissue_interface.rs`: derivatives, the prototypes with their pass marks, and three measurements run by hand.

### 1.3 Licences

No dependency was added. No GPL/AGPL code was used or read.

## 2. All options off: bit-exact

`solver_cost.rs` (`measure_the_curl_setup_and_its_first_steps`, 8 threads, `SOLVER_DUMP`) with a build of `bb61354e` (from `git archive`) and with this branch before the P7 merge: all 28 dumps (settled, turned, steps 1–12, nodes and surfaces) are identical byte for byte. Counts, identical in both: first balance 126 iterations, turning 322, 12 steps 296. The code path when off: `make_interfaces` and `hold_interfaces` return at once; `terms` reads an empty list.

## 3. Prototypes (R13c 6.6), pass marks set before running

### 3.1 Two blocks (`tissue_interface.rs`)

Rubber (μ = 10 kPa, K = 10 MPa) on 2.5 mm cubes, triangles 1.25 mm, penalty 1e9 Pa/m.

| Test | Pass mark (set before) | Measured | Verdict |
|---|---|---|---|
| (a) bonded pair, top moved 1 mm sideways and 0.5 mm down, against one block of the combined size | every node within 2 % of the largest move plus 2 τ/k | worst node 0.80 µm; largest move 1,118 µm; τ/k 1.52 µm | pass |
| (b) tied normal, frictionless: top pressed 0.5 mm, dragged 12 mm in 1 mm steps (several cubes; up to 801 re-pairings a step), then lifted 0.5 mm above rest | sideways force under 1 % of the vertical at every step; all points paired; gap ≤ 1.5 p/k; vertical force reverses on lifting | sideways at most 0.25 % (0.0013 N against 0.52 N); none unpaired; gap ≤ 7.7 µm; 0.52 N push becomes 0.48 N pull | pass |
| (c) saturating law on stiff blocks (μ = 1 MPa), slid 0.05–10 mm | force `τ tanh(k_t δ/τ)` × area within 2 % | 1.8 % at 0.05 mm, 1.6 % at 0.1, 0.8 % at 0.3, < 0.01 % from 1 mm (0.1200 N = 300 Pa × 4 cm²) | pass |
| derivatives | gradient = energy slope (1e-6), net force and moment zero (1e-9), positive stiffness PSD, exact stiffness of bond and shear | as stated | pass |

**(d) Against today's contact** (`measure_blocks_sliding_against_todays_contact`): the 14 loads of (b), searches to 1e-6 N. Today's contact: the upper block's points against the lower block's closed surface, held planes, augmented pressures (tolerance a twentieth of a cube), as `CoupledTissue` drives it.

| Way | Searches | Newton iterations | Symbolic analyses | Line-search trials | Re-pairings / active-set changes | Sideways force (largest) | Deepest / widest gap |
|---|---|---|---|---|---|---|---|
| today's contact | 14 | 138 | 97 | 189 | 4,618 active-set changes, 0 updates | 0.0034 N | 20.7 µm in; 20.4 µm open; on lifting the block leaves (0 N, 500 µm gap) |
| shared, frictionless, inside | 14 | 195 | 136 | 463 | 9,884 | 0.0013 N | 7.7 µm |
| shared, frictionless, held (renewed up to 10×) | 28 | 162 | 28 | 241 | 10,965 (3,293 with another gap) | 0.0026 N | 7.8 µm |
| shared, saturating, inside | 14 | 204 | 119 | 510 | 9,581 | 0.12 N (the law's 0.12 N) | 12.1 µm |
| shared, saturating, held | 28 | 144 | 28 | 172 | 10,651 | 0.12 N | 12.4 µm |
| shared, bonded | 14 | 132 | 14 | 161 | — | 2.9 N at 12 mm | 32.8 µm (the bond's stretch) |

So on a flat, pressed interface today's contact is not slow: it needed no pressure update, and the shared interface takes as many or more iterations. Its gains are elsewhere: it pulls (no opening on lifting), and when held its pattern is fixed (28 analyses against 97).

### 3.2 Sleeve and core

A core of radius 10 mm and a sleeve from 10 to 13 mm, both 40 mm long, the core's side and the sleeve's inner face one surface (the same vertices), both held at the lower end. The core's fibres run along it (muscle law, peak 20 kPa, raised to full activation in four steps); the sleeve is rubber three times stiffer (μ = 30 kPa). Penalty `0.1 K / h`. The pass marks were set for 1.5 mm cubes and run on 2 mm cubes with the pairing held through each search and renewed between the four activation steps: on 1.5 mm cubes with the pairing renewed within each search (up to ten times), one law took over 50 minutes because the renewals never settled (21,000–43,000 points with another gap per activation step on the faceted cylinder).

| Law | Core shortening | Interface pressure (middle third) | `p a` | Hoop force `∫σ_θθ dr` from the sleeve's bricks | Largest gap (mark: 2 p_max/k) | Largest slip | Unpaired |
|---|---|---|---|---|---|---|---|
| frictionless | 9.675 mm | 2,383 Pa at a = 11.65 mm | 27.76 N/m | 28.16 N/m (+1.4 %) | 51.9 µm (103.9 µm) | 7.92 mm | 0 |
| saturating (1e6 Pa/m, 300 Pa) | 9.250 mm | 2,217 Pa | 25.71 N/m | 25.93 N/m (+0.9 %) | 54.6 µm (109.3 µm) | 6.80 mm | 0 |
| bonded | 5.867 mm | 423 Pa | 4.72 N/m | 7.21 N/m | 46.3 µm (stretch of the bond) | 0.05 mm | 0 |

- **Laplace (frictionless): pass,** 1.4 % against the 10 % mark. (For the bonded sleeve the interface also carries axial shear, so `∫σ_θθ dr = p a` is not expected to hold.)
- **No gap: pass,** every point paired, largest gap half the mark.
- **Bracket: pass,** 9.675 > 9.250 > 5.867 mm.
- Iteration counts against today's contact: below (measurement `measure_sleeve_against_todays_contact`, on 2 mm cubes).

| Way (2 mm cubes, four activation steps, searches to 1e-6 N) | Searches | Newton iterations | Symbolic analyses | Line-search trials | Updates / renewals | Wall | Shortening | Largest gap | Deepest overlap | Hoop force |
|---|---|---|---|---|---|---|---|---|---|---|
| today's contact (core's side against the sleeve's closed surface, held planes, augmented) | 8 | 140 | 119 | 182 | 4 pressure updates; 12,708 active-set changes | 313 s | 9.452 mm | 253 µm open | 72.5 µm | 27.74 N/m |
| shared, frictionless, held | 4 | 43 | 4 | 44 | 16,781 re-pairings (renewed between steps only) | 156 s | 9.675 mm | 51.9 µm | — | 28.16 N/m |
| shared, saturating, held | 4 | 38 | 4 | 38 | 16,068 | 91 s | 9.250 mm | 54.6 µm | — | 25.93 N/m |
| shared, bonded | 4 | 23 | 4 | 23 | — | 52 s | 5.867 mm | 46.3 µm | — | 7.21 N/m |

Here, where the two sides start on one surface, the shared interface does what R13c expected: **a third of today's Newton iterations** (43 against 140), one symbolic analysis per search (4 against 119), no void (today's contact opens 0.25 mm), and Laplace's law within 1.4 %. The 0.22 mm difference in shortening between the frictionless interface and today's contact is today's gaps and overlaps (up to 0.25 mm open, 0.07 mm in).

### 3.3 Biceps over brachialis on the atlas surfaces (the curl's setup and first 12 steps)

R13c's step 3 asks for the 6.4 pipeline (only these bodies plus a filler). That pipeline is a later round, so as the brief says the existing surfaces were paired: every pair of muscles `CoupledTissue` keeps apart against each other's triangles (the 20 pairs of `MuscleContact::Near`, biceps over brachialis among them) became one interface, law `shared` (saturating shear), reach 2 mm, penalty the pair penalty (1.25e9 Pa/m). Contact with bone and cartilage is unchanged.

**Pass marks (R13c 6.6, set before running):** fewer than half today's Newton iterations per solve; zero voids; overlap under 0.4 mm; the frictionless and spring runs bracketing the bonded one.

`solver_cost.rs`, 8 threads, `diagnose` for the step records ("below 1 N": iterations begun with the largest unbalanced force under 1 N):

| Way | First balance | Turning to 20° (9 solves) | 12 steps | of them below 1 N | Analyses in the 12 steps | Elbow after 12 steps | Moment after 12 steps |
|---|---|---|---|---|---|---|---|
| off (today) | 126 | 322 | 296 | 132 (45 %) | 84 | 19.3721° | 3.905 N·m |
| shared, inside the energy | not converged: 400 iterations, 0.075 N left at one place | — | — | — | — | — | — |
| shared, held, renewed at each solve's start | 136 | 1,391 | 584 | 291 (50 %) | 42 | 19.2883° | 3.707 N·m |
| shared, held, renewed up to 10× a solve | 513 | 2,973 | 1,590 | 878 (55 %) | 442 | 19.2902° | 3.712 N·m |

- **Fails the iteration mark:** 2.0× today's iterations, not under half. The turning, where the bound nodes move most, costs 4.3×.
- **Re-pairing:** renewed within each solve it never settles: each of the 200 renewals in the 12 steps moved 63–127 points to another triangle (that run counted triangle changes; the gap test of `renew` came after it), so every solve used all ten renewals. Renewed once per solve, it changes the answer by 0.08° and 0.20 N·m after 12 steps (the interfaces are a different model, not a different path).
- **Analyses fall by half** (42 against 84), as expected of a fixed pattern.
- The curl over the whole move: section 3.4.

### 3.4 The 2 kg curl with `interfaces=shared`

`tissue_lift.rs` (`measure_the_tissue_elbow_curling_a_two_kilogram_weight`), `TISSUE_PATH=interfaces=shared` (saturating shear, reach 2 mm, held pairing renewed at the start of each solve), 8 threads at load about 45; built from this round's code before the P7 merge (the same interface code path). Compared with the default curl as last measured (P3's whole-curl counts; tissue round 10's motion and overlap, `execution-ledger.md`), which are from earlier commits on quieter machines, so only large differences count.

| | Default (P3 counts; round 10 motion) | `interfaces=shared` |
|---|---|---|
| Newton iterations over the 340 steps | 5,857 (17.2 a step) | 17,260 (50.8 a step, **2.9×**) |
| tissue searches / solves | 565 searches | 1,096 searches in 400 solves |
| with the positive stiffness | 72 % | 81 % |
| symbolic analyses | 1,057 | 400 |
| wall time | 994 s quiet (5,430 s at load 80–110) | 5,558 s at load about 45 |
| largest distance from the target (move) | 1.82° | 2.41° |
| at the end | 0.09° from 110° | 0.34° from 110° |
| deepest into bone | 0.40 mm | 0.40 mm |
| deepest overlap between paired muscles | 0.39 mm | **4.68 mm** (triceps medial in lateral) |
| energy changed in place by updates of pressures and planes (here also the interfaces' renewals) | 0.3–2.2 J a curl (P5) | **9.13 J** |

Largest values over the recorded frames, by interface (`interface_tractions()`):

| Interface | Largest slip | Largest pressure | Largest shear | Largest `|g − g₀|` |
|---|---|---|---|---|
| biceps long / brachialis | 42.0 mm | 1.67 MPa | 300 Pa | 1.34 mm |
| biceps short / brachialis | 49.4 mm | 1.12 MPa | 300 Pa | 0.90 mm |
| biceps long / short | 12.4 mm | 0.84 MPa | 300 Pa | 0.67 mm |
| brachialis / brachioradialis | 16.8 mm | 1.04 MPa | 300 Pa | 0.84 mm |
| brachioradialis / ECRL | 23.0 mm | 1.87 MPa | 300 Pa | 1.49 mm |
| triceps long / lateral; long / medial | 16.9; 23.8 mm | 0.98; 1.32 MPa | 300 Pa | 0.78; 1.06 mm |
| 9 of the 20 pairs (e.g. triceps lateral / medial, brachioradialis / pronator teres) | 0 | 0 | 0 | no point of the first body lay within 2 mm of the second at rest: no interface |

**Against the pass marks: fails.**
- Iterations: 2.9× today's, not under half.
- Zero voids: no. Nine of the twenty pairs got no interface points at all (their surfaces lie more than 2 mm apart outside the attachment zones at rest), and with the contact replaced those pairs are free of each other: the triceps' medial head ends 4.68 mm inside the lateral head, against the 0.4 mm overlap mark.
- The bracket (frictionless, spring, bonded) was not run on the curl: one curl costs 1.5 h on this machine, and the spring run already fails.
- **The slip is large but plausible in size:** 42 mm (long head) and 49 mm (short head) of biceps over brachialis over 20–110°, against R13c's kinematic 25–35 mm (section 2.4; a crude estimate from average moment arms). Part of the excess is the chord measure of slip on curved surfaces and part the anchors set at the atlas pose; no measurement exists to judge it (R13c section 8).
- **The pressures are not.** Each point keeps the rest gap it had in the atlas pose; after tens of millimetres of slip it lies over a part of the neighbour where the gap was different, and the tied normal holds the old gap with the 1.25e9 Pa/m penalty: up to 1.5 mm of stretch and 1.9 MPa, in tension as well as compression. That is an artefact of the gaps, not tissue mechanics (R13c's loose tissue carries at most kilopascals). The shear is at its limit, 300 Pa, everywhere it slides.

## 4. Energy with P5's trapezoidal rule

`measure_energy_with_the_trapezoidal_rule`: the blocks of 3.1, the upper block given 0.25 m/s along the face and 0.05 m/s into it, only the lower block's bottom held, 40 steps of 2 ms, lumped mass, 1000 kg/m³, no damping.

| Way | Kinetic + stored energy at start | Largest change | As a fraction | Energy changed by renewals / updates | Iterations | Slip at the end |
|---|---|---|---|---|---|---|
| shared, held, renewed at each step | 1.30e-4 J | 1.18e-4 J | 0.91 | 8.1e-4 J by renewals | 149 | 14.2 mm |
| shared, inside the energy (searches stopped at 1e-5 N; at 1e-7 N they stall near 6e-7 N) | 1.30e-4 J | 8.3e-4 J | 6.4 | — | 433 | 22.4 mm |
| today's contact | 1.30e-4 J | 7.7e-6 J | 0.06 | 4.1e-7 J by plane updates | 124 | — |

The energy does not hold with either form. Held, each renewal moves a point's plane by its slide over the step times the tilt between neighbouring faces of the indented block, a few microns, and the 1e9 Pa/m penalty turns that into the 8e-4 J. Inside the energy the potential is single-valued but creased, and the trapezoidal rule's energy balance needs the force to vary smoothly over a step; a block sliding across many triangles a step meets many creases. Today's contact did better here because, on a flat face pressed only lightly, few planes changed (0 pressure updates).

## 5. What the gaps do on the atlas surfaces

- Each point is paired at rest with any point of the neighbour within the reach (2 mm), and keeps its rest gap `g₀` and rest offset `r₀` (`InterfacePoint`). Overlaps of the atlas (up to 0.63 mm at the start) are kept as overlaps, gaps as gaps; neither is closed. Points further than the reach are not on the interface: there the bodies are free of each other, as with no contact at all, so a void beyond 2 mm stays a void and may open further.
- A point keeps its own `g₀` as it slides, so the gap field is carried with A's material, not fixed in space.
- The gaps are what make the held pairing stale: with `g₀ ≠ 0` the gap read against one face of B differs from that read against the next by about `g₀` times the angle between them, microns that the penalty makes into tens of millinewtons. On a shared surface `g₀ = 0` and the two readings agree at the surface.
- Points that slide past the edge of where they were paired are held to the nearest point of B's whole surface, which on the atlas can be another part of B.

## 6. For double-sided rendering (not built)

Each side of an interface should show its own stress. Per interface and per frame the viewer needs, from `CoupledTissue::interface_tractions()` (`InterfaceTraction`):

- the pair `(a, b)`;
- per point: A's position (`on_a`) and B's closest point (`on_b`), B's outward normal, the reference area, the pressure (Pa, positive in compression, the same on both sides), the shear vector on A (B gets minus it), the slip vector and the gap;
- to draw on the surfaces rather than as points: the point's place on A's surface (a vertex index, or a triangle for a chord centre: `interface_samples` makes the vertices first, then one centre per triangle in the order of the triangles) and its triangle and barycentric place on B (`triangle`, plus the barycentric weights from `pairings`). Those indices are not yet kept in the recording; the recording format (`tissue_recording.rs`) and the stress companion file (`TISSUE_STRESS_OUT`) would gain a per-interface block of these fields, and each side's surface would be coloured from its own list (A's at its vertices; B's by spreading each point's traction to its triangle's corners with the barycentric weights).
- **Fields worth showing:** pressure; shear magnitude and direction; slip magnitude (directly comparable with ultrasound sliding, R13c 6.2); gap.

## 7. Checks

- `crates/biomech/tests/tissue_interface.rs`: 6 tests pass (217 s in the `measure` profile); its three measurements run by hand.
- Workspace tests (dev profile, after merging `a876d5d5`): 937 passed, 7 failed — the known seven (wrist strength, elbow strength against Frey-Law at 15°, supraspinatus fibre length, the 2 kg curl's stray, the two chapter-table tests, `a_muscle_held_at_both_ends_pulls…`).
- Clippy on the workspace with and without `biomech/parallel`, all targets: clean. `cargo fmt`: clean.
- `./book/build.sh` (with the wasm32 build of `biomech`): built. `node tools/labcheck/labcheck.mjs`: 74 laboratories, 0 failed.

## 8. For the owner

1. **Do not adopt the shared interfaces on the atlas surfaces.** On them the method is slower (2× the iterations in 12 steps, 4.3× in the turning), its energy under the trapezoidal rule is worse than today's, and in R13c's preferred form (closest point inside the energy) the arm's first balance does not converge.
2. **Whether to build R13c 6.4's gap-free shared surfaces before trying again.** The block and sleeve prototypes, where the two sides start on one surface, behave; the failures on the arm come from the gaps and overlaps the existing surfaces keep.
3. **Whether a smoother distance is wanted for the inside form** (R13c 4.3: a smoothed surface as in `surface_contact.rs`, or mortar integration), which removes the creases that stall it.
4. **The tangential law** (k_t, τ_max) stays a judgement; the tests show it does what it says (within 2 %), not that the numbers are right.

## Sources

No new sources. Cited: R13c (`r13c-tissue-interfaces.md`) and the registry ids it uses for the law's parameters (`iatridis2003` and `bernabei2016` for k_t, `tian2012` and `diong2019` for τ_max, as R13c proposed them), `nike3d-manual-1995` through `mesh_contact.rs`'s held planes.
