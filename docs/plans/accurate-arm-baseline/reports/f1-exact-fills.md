# F1: exact clipped fills, built and held back by the triceps' stall at 120°

Lane F1 ran on 14 December 2026, on branch `worktree-agent-a55df3e423f4f318f` from `feature/accurate-arm-baseline` at `f42b48a5` (V1 merged). The owner decided on 14 December to adopt V1's exact fills (`reports/v1-gpu-verification.md`, K3) in a round of their own, with one whole CPU curl to record again.

**Labels.** *Measured* numbers come from this lane's runs; their logs, state files and recordings are in the worktree's `target/f1/` and are not committed. The scripts are in `tools/research/f1/`. **(judgement)** marks a reading that no single number decides.

**Machine.** Intel Core Ultra 9 275HX at the owner's **45 W** limit; NVIDIA GeForce RTX 5090 Laptop GPU. Every build ran under `/tmp/kenoma-build.lock` with cargo `-j 2` and `nice -n 10`, in the `measure` profile. Lane T28 ran sampled simulations on the same machine and card throughout, so wall times are given only beside counts.

## Summary

- **Built:** exact clipped fills and exact eighths (`CubeFill::Exact`), behind `TISSUE_FILL=exact`. **The default stays sampled** (§8.4). The 0.02 floor stays; with exact fills exactly empty cubes are not kept (§2.1).
- **Lattices with exact fills:** 4,641 → 4,614 cubes, 718.09 → 712.46 cm³; 695 cubes below the floor adding 4.37 cm³ (§2.2).
- **T26's 1,045.8 cm³ and 5.11 cm³** came from the first census's `spacing³` at 8 mm applied to ECRB's 3 mm cubes; corrected in T26's report (§2.3).
- **Solver (counts), exact over sampled:** CPU iterations 0.871, trials 0.746, factorisations 1.004; card 0.838, 0.652, 1.014. Deterministic on both (§3).
- **Measured tests with exact fills:** Ettema, pennation and the single-body pulls and moments pass. **Murray fails**: the triceps' hold at 120° does not balance (§4).
- **Why (§8):** at 120° the long head presses up to 7.97 mm into the medial head behind the elbow (sampled: at most 1.02 mm), each hold step takes 1,212–2,313 iterations (sampled 114–684), and the sixth stalls. The cubes at the stalled nodes and at the pressing points differ between the rules by under 7 %, and the points sit in the same cubes at the same places. **(judgement)** The cause is the heads' contact behind the elbow, not a fill; it is not the front-of-elbow region T29 takes.
- **Not done:** the curl (not run, by the lead's direction).

## 1. What was built

- **`biomech::tissue::lattice::CubeFill`** (`Exact`, `Sampled`) and `LatticeSettings::fill`.
  - `Exact` takes each cube's fill from V1's clipping (`exact_fill::grid_moments`), and `Lattice::material_shares` takes each eighth's from the same clipping on the grid of half the spacing.
  - Rounding is removed at `EXACT_FILL_ROUNDING` (10⁻¹²): a fill at or below it is an empty cube, one at or above 1 − 10⁻¹² a whole one. The clipping agrees with whole volumes to about 10⁻¹⁵ of a cube (V1, section 3.1).
  - `Sampled` is the 3³ samples and the 2³ per eighth, unchanged.
  - `LatticeSettings::with_spacing` still samples. The laboratories' recorded tables (`lattice_volume.rs` and others) were made with the samples, and the laboratories are not this lane's. `LatticeSettings::exact` gives the exact fills.
- **`BodySettings::fill`**: exact by default at first; held at `CubeFill::Sampled` after §8 (a unit test checks it). `TISSUE_FILL=exact` or `sampled` selects either in `tissue_lift.rs`, `solver_cost.rs` and `tissue_muscles.rs` (`tests/common/mod.rs`, `fill`).
- **The 0.02 floor is unchanged** (`DEFAULT_MIN_FILL`, the solid's weight floor, and the eighths' floor in the shares). T26 measured it at the knee of the cost curve.
- **The relaxation tool stays on sampled fills.** `arm_builder`'s `tissue_overlap::relax` builds bodies to relax the committed shapes. Its outputs are committed and every body starts from them, so it keeps the fills it was run with, as S1 kept its volume rule. Relaxing again with exact fills would rebuild every committed shape: a change for a tissue round.
- **Unit tests** (`lattice.rs`): a corner tetrahedron on a 2 × 2 × 2 grid keeps exactly the four cubes that hold tissue (the four that touch it only at a point or along an edge are left out), holds its volume to 10⁻¹², and gives each corner cube its exact sixth; the exact eighths' shares are finite, average one, and put the largest share in the whole eighth.
- **Census** `exact_fills.rs` `measure_the_exact_lattices` (ignored, under a second): the model's exact lattices against the sampled ones.

## 2. The exact lattices, and the cut-cell grid (measured)

### 2.1 How the grid builds its cubes, and what dropping empty cubes does

`Lattice::from_surface` keeps a cube of the bounding grid when its fill is above zero, or when a vertex of the surface lies in it and no fuller cube can hold that vertex. A vertex on a face, edge or corner shared by several cubes goes to the fullest of them (`locate_with`, within 10⁻⁹ of a spacing). With the samples, a vertex in a cube none of whose samples was inside gave that cube `UNRESOLVED_FILL` (10⁻⁹), which the solid floors to 0.02.

With exact fills the same rule now does what the brief asks:
- an exactly empty cube (fill ≤ 10⁻¹²) has fill zero, so it is not kept;
- a vertex on the face of an empty cube goes to the neighbour across that face, which holds tissue, so the empty cube is not called back in;
- only a vertex that no cube with tissue touches keeps an empty cube, at `UNRESOLVED_FILL`, as before.

Nothing downstream assumes the old set. The aggregation's roots are the cubes at or above `INTERIOR_FILL` (1 − 10⁻⁹), and the fibre field's whole cubes the same; the exact fills' rounding is removed well inside that. The shares treat a cube at or above 1 − 10⁻¹² as whole, as before.

### 2.2 The census

`measure_the_exact_lattices` (8 mm cubes, ECRB on its own 3 mm), sampled → exact:

| Body | Cubes | Only sampled | Only exact | Kept for a vertex | Whole | Volume (cm³) | With the 0.02 floor (cm³) |
|---|---|---|---|---|---|---|---|
| biceps long | 378 → 374 | 5 | 1 | 0 → 0 | 33 → 33 | 71.731 → 70.886 | 72.256 → 71.429 |
| biceps short | 297 → 296 | 1 | 0 | 0 → **1** | 13 → 13 | 55.622 → 54.957 | 56.018 → 55.380 |
| brachialis | 587 → 584 | 3 | 0 | 1 → 0 | 50 → 51 | 128.674 → 128.085 | 129.386 → 128.797 |
| brachioradialis | 336 → 333 | 3 | 0 | 0 → 0 | 9 → 9 | 56.909 → 56.173 | 57.419 → 56.704 |
| pronator teres | 180 → 175 | 5 | 0 | 1 → 0 | 1 → 1 | 24.384 → 23.964 | 24.770 → 24.341 |
| ECRL | 236 → 233 | 3 | 0 | 0 → 0 | 4 → 5 | 33.601 → 32.911 | 34.003 → 33.343 |
| triceps long | 538 → 535 | 3 | 0 | 0 → 0 | 85 → 86 | 133.832 → 133.245 | 134.353 → 133.765 |
| triceps lateral | 515 → 514 | 1 | 0 | 0 → 0 | 83 → 83 | 130.411 → 129.893 | 130.836 → 130.323 |
| triceps medial | 318 → 318 | 0 | 0 | 0 → 0 | 18 → 18 | 64.678 → 64.146 | 64.996 → 64.497 |
| ECRB (3 mm) | 1,256 → 1,252 | 4 | 0 | 1 → 0 | 230 → 230 | 18.245 → 18.199 | 18.294 → 18.246 |
| **All** | **4,641 → 4,614** | **28** | **1** | **3 → 1** | **526 → 529** | **718.087 → 712.459** | **722.330 → 716.825** |

- **28 cubes leave the model.** They are V1's 27 exactly empty cubes among the 113 the samples put below 10⁻⁴, and one cube of the long head of biceps that the samples credited with 2.5 × 10⁻⁴ and that holds nothing (`target/f1/fills.csv`, V1's census with `V1_FILLS_CSV`). None was needed: every vertex is embedded in the exact lattice (asserted).
- **One cube joins** (biceps long): it holds tissue that no sample saw and no vertex marked.
- **One cube is kept for a vertex** (biceps short, grid cube 0, 17, 6). The samples gave it 6.4 × 10⁻⁴; its exact fill is **negative**, −9.3 × 10⁻⁷, so the surface there encloses −4.8 × 10⁻⁴ mm³: it folds over itself (the rounding in every other cube is below 10⁻¹⁵). It holds a vertex and no cube with tissue touches that vertex, so it is kept at `UNRESOLVED_FILL` and floored, as three cubes were kept with the samples. **(judgement)** The fold is a defect of the committed surface, about a micrometre deep; it is recorded on the gap list and not fixed here.
- **Three more whole cubes** (brachialis, ECRL, triceps long): cubes the samples put just below whole are whole. So the aggregation has three more roots.
- **The volumes** are the surfaces' own: each lattice's volume equals the surface's signed volume to 10⁻¹⁴ (biceps short's to 9 × 10⁻¹², once its folded cube is counted).

### 2.3 T26's census, under each rule; T26's volume corrected

T26's `measure_the_partly_filled_cubes`, run on this lane's binary (`target/f1/census-{sampled,exact}.log`):

| | Cubes | Whole | Below 10⁻⁴; 10⁻³; 5 × 10⁻³; 0.02 | Tissue | Added by the 0.02 floor |
|---|---|---|---|---|---|
| Sampled (`TISSUE_FILL=sampled`) | 4,641 | 526 | 113; 110; 196; 262 (681 below 0.02) | 718.09 cm³ | 4.243 cm³ (0.59 %) |
| **Exact (default)** | **4,614** | **529** | 107; 126; 196; 266 (**695** below 0.02) | **712.46 cm³** | **4.366 cm³ (0.61 %)** |

**Why T26's 1,045.8 and 5.11 cm³ do not reproduce.** T26's census first multiplied every body's fills by the volume of a cube of the run's spacing, 8 mm, and ECRB's cubes are 3 mm. Commit `72e7731e` (T26's own, later) changed it to each body's own lattice spacing, which is the code today; T26's report quotes the log made before.
- ECRB's fills sum to 18.245 cm³ at 3 mm, which at 8 mm is 18.245 × (8/3)³ = 345.98 cm³; 718.09 − 18.245 + 345.98 = **1,045.83 cm³**, T26's figure.
- ECRB's floor adds 0.048 cm³ at 3 mm, 0.910 cm³ at 8 mm; 4.243 − 0.048 + 0.910 = **5.11 cm³**, T26's figure.
- So the right figures at the time were **718.1 cm³ and 4.24 cm³ (0.59 %)**, not 1,045.8 and 5.11 (0.49 %). T26's counts are unaffected. T26's report gets a correction note; `solving/efficiency.md` quoted the 0.49 % and is corrected.

### 2.4 The regions and the internal tendons move with the fills (measured)

The tendon regions are decided by cross-sections along the muscle, and the internal tendons by the cubes in a reach of the insertion; both sum the cubes' fills. With the exact fills some cubes change region (`measure_the_internal_tendons_force_by_station`, `target/f1/stations-{sampled,exact}.log`):

| Body | Origin tendon cubes | Muscle | Internal tendon (stations) | Insertion tendon | Fibres ending on the internal tendon | Largest station stress, fibres that have ended (MPa) |
|---|---|---|---|---|---|---|
| biceps long | 54 → 52 | 269 → 271 | 14 (45–47) → **9** (46–47) | 41 → 42 | 0.739 → 0.998 | 5.8 → 5.0 |
| biceps short | 43 → 44 | 222 → 221 | 10 → 10 | 22 → 21 | 0.688 → 0.530 | 3.8 → **28.7** |
| brachialis | 0 | 528 → 525 | 12 (6–10) → 12 (5–10) | 47 → 47 | 0.425 → 0.525 | 8.5 → 13.1 |
| brachioradialis | 0 | 277 → 273 | 4 (12–15) → **2** (12–13) | 55 → 58 | 0.304 → 0.269 | 10.9 → 7.1 |
| ECRL | 0 | 181 → 179 | 3 (1–2) → **5** (0–2) | 52 → 49 | 1.000 → 0.778 | 5.2 → **19.1** |

- **Why they move.** Each region is decided by a threshold on a sum of fills: a tendon is where the cross-section is below a quarter of the largest, and the internal tendon takes the cubes within a reach of the insertion and a part of each cross-section. A cube near a threshold changes side when its fill changes by a few per cent, and the exact fills move a cube's fill by 2.7 × 10⁻³ on average and by up to 0.10 (V1, section 3.3). The fibre field, which is solved with the internal tendon held at 1, then sends a different share of the fibres to it.
- **The stations' stresses.** Under the default tendon law (T27) these stresses are reported, not used: no stiffness depends on them. Two stations now carry a sliver of the tendon's whole cross-section: biceps short's station 51 (one cube filled 0.29, 4.4 mm² of tendon, 28.7 MPa) and ECRL's station 0 (19.1 MPa). Measured human wrist tendons carry 2.3–4.1 MPa at their muscles' peak force and fail at 51.6–74 MPa (`loren1995`). **(judgement)** These are what T26's sliver was: a station that one thin cube crosses. They are the regions' discreteness, not an error of the fills; they are put on the gap list with T26's open point on the ECRL tendon. The book's table of these stresses (`interfaces/tendon-volumes.md`) is updated.
- **What the arm feels.** The internal tendon's cubes take the measured tendon law, so moving 2–5 cubes of tissue between muscle and tendon changes each body's stiffness and its fibres' lengths. That is part of the change the pairs and the curl measure; it is not separated from the volume's here.

## 3. The solver: interleaved pairs (measured)

B = the sampled fills (`TISSUE_FILL=sampled`, the rule before), A = the exact fills (the default), the same binary each time, B A B A B A (`tools/research/f1/pairs.sh`, tables by `pairs_table.py`). Each run is `solver_cost.rs measure_the_curl_setup_and_its_first_steps` with `TISSUE_PATH=near` and `RAYON_NUM_THREADS=8`, capped by `timeout`, with its state files dumped. The load and the card's other users were recorded at each run's start and end (`target/f1/pair-*.{load,gpu}`).

**On the card** (`--features biomech/parallel,biomech/cuda`, `KENOMA_SOLVER=cuda`), 14 December from 04:59:

| Run | Load | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | 12 steps | Whole run | Step 12 |
|---|---|---|---|---|---|---|---|---|---|
| 1B | 6.61–5.71 | 525 | 1264 | 585 | 845 | 727 / 241 | 91.6 s | 197.5 s | 18.922278°, 4.106795 N·m |
| 1A | 5.71–10.82 | 440 | 824 | 509 | 857 | 756 / 325 | 83.5 s | 188.1 s | 18.904888°, 4.002952 N·m |
| 2B | 10.82–22.48 | 525 | 1264 | 585 | 845 | 727 / 241 | 84.0 s | 170.1 s | 18.922278°, 4.106795 N·m |
| 2A | 22.48–11.37 | 440 | 824 | 509 | 857 | 756 / 325 | 68.2 s | 159.8 s | 18.904888°, 4.002952 N·m |
| 3B | 11.37–4.52 | 525 | 1264 | 585 | 845 | 727 / 241 | 70.0 s | 145.3 s | 18.922278°, 4.106795 N·m |
| 3A | 4.52–7.57 | 440 | 824 | 509 | 857 | 756 / 325 | 65.6 s | 142.5 s | 18.904888°, 4.002952 N·m |

| Pair | Iterations A/B | Trials A/B | Factorisations A/B | 12 steps A/B | Whole run A/B |
|---|---|---|---|---|---|
| 1 | 0.838 | 0.652 | 1.014 | 0.912 | 0.952 |
| 2 | 0.838 | 0.652 | 1.014 | 0.812 | 0.939 |
| 3 | 0.838 | 0.652 | 1.014 | 0.937 | 0.981 |
| median | 0.838 | 0.652 | 1.014 | 0.912 | 0.952 |

- **Deterministic.** Each side gave the same counts in every pair, and its 28 state files were the same byte for byte (1A = 2A = 3A, 1B = 2B = 3B).
- **B reproduces the base.** 525 iterations, 1,264 trials, 845 factorisations and step 12 at 18.922278°, 4.106795 N·m: T27's default and V1's audit-off run to every printed digit.
- **The 12 steps with exact fills:** **0.838 of the iterations** (440 against 525) and **0.652 of the line-search trials** (824 against 1,264), with 1.4 % more factorisations (857 against 845: more shifted factorisations tried, 756 against 727).
- **The setup:** first balance 255 against 301 iterations; the turn to 20° 352 against 312.
- **Time (secondary):** the 12 steps took a median 0.91 of the time, the whole run 0.95. The card had other users throughout: T28's `solver_cost` (0.9–1.0 GB) in 3 of the 12 snapshots and a 33 MiB Python process in all; the load ran 4.5–22.
- **The answer moves.** Step 12 moves by −0.017° and **−0.104 N·m (−2.5 %)**. The bodies hold 0.79 % less tissue, and the thin flexors, whose fills were most overstated, lose most (section 2.2), so they pull a little less for the same activation. **(judgement)** This is a change of the model, as XR1 and V1 expected, judged by the measured tests (section 4) and the re-recorded curl (section 5).

**On the CPU** (`--features biomech/parallel`, `KENOMA_SOLVER=cpu`), 14 December from 05:16:

| Run | Load | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | 12 steps | Whole run | Step 12 |
|---|---|---|---|---|---|---|---|---|---|
| 1B | 6.86–6.43 | 449 | 923 | 513 | 746 | 651 / 212 | 214.3 s | 489.3 s | 18.921242°, 4.091594 N·m |
| 1A | 6.43–7.51 | 391 | 689 | 462 | 749 | 645 / 270 | 204.1 s | 558.5 s | 18.905199°, 4.010725 N·m |
| 2B | 7.51–4.96 | 449 | 923 | 513 | 746 | 651 / 212 | 202.2 s | 497.3 s | 18.921242°, 4.091594 N·m |
| 2A | 4.96–23.55 | 391 | 689 | 462 | 749 | 645 / 270 | 433.0 s | 736.2 s | 18.905199°, 4.010725 N·m |
| 3B | 23.55–19.54 | 449 | 923 | 513 | 746 | 651 / 212 | 280.9 s | 592.2 s | 18.921242°, 4.091594 N·m |
| 3A | 19.54–4.37 | 391 | 689 | 462 | 749 | 645 / 270 | 177.2 s | 429.0 s | 18.905199°, 4.010725 N·m |

| Pair | Iterations A/B | Trials A/B | Factorisations A/B | 12 steps A/B | Whole run A/B |
|---|---|---|---|---|---|
| 1 | 0.871 | 0.746 | 1.004 | 0.952 | 1.141 |
| 2 | 0.871 | 0.746 | 1.004 | 2.141 | 1.480 |
| 3 | 0.871 | 0.746 | 1.004 | 0.631 | 0.724 |
| median | 0.871 | 0.746 | 1.004 | 0.952 | 1.141 |

- **Deterministic** as on the card: the same counts in every pair, the 28 state files the same byte for byte within each side.
- **B reproduces the base**: 449 iterations, 923 trials, 746 factorisations, T27's CPU default.
- **The 12 steps with exact fills:** **0.871 of the iterations** (391 against 449), **0.746 of the trials** (689 against 923), and the same factorisations (749 against 746).
- **The setup:** first balance 305 against 293 iterations; the turn to 20° 352 against 345.
- **Time (secondary):** no conclusion. The load ran from 4.4 to 23.6 (another repository's builds and T28's runs), and pair 2's A run took twice its B's under a load that rose to 23.6. Medians 0.95 (12 steps) and 1.14 (whole run). Another repository's `headless` program was on the card in 3 of 12 snapshots.
- **The two back ends with exact fills** differ at step 12 by 0.0003° and 0.008 N·m (CPU 18.905199°, 4.010725 N·m; card 18.904888°, 4.002952 N·m), against 0.001° and 0.015 N·m with the samples. The moment moves by −0.081 N·m on the CPU and −0.104 N·m on the card.

**(judgement)** The exact fills cost no more: fewer iterations and trials on both back ends, the same factorisations. The answer moves by about 2 % of the moment, the size the bodies' lost volume and the moved tendon cubes lead one to expect.

## 4. The measured tests (measured)

CPU, measure profile, the saved binary `target/f1/bin/tissue_muscles-cpu`, `nice -n 10`, 14 December 06:11–07:16. The base column is T27's measured-law column (sampled fills); Murray was also rerun here with `TISSUE_FILL=sampled` as the control.

| Test | Exact fills | Base (sampled) | Result |
|---|---|---|---|
| Ettema, ECRB lever at 60°, 85°, 110° | +4.2, +4.9, +4.7 mm | 4.2, 4.9, 4.7 mm | **passes**, unchanged |
| Pennation and shape (brachialis, biceps long) | fibre angles within their windows | — | **passes** |
| Beside the line muscles: brachialis pull at 90°, 110° | 354.6 N, 274.0 N | 350.8, 276.2 N | **passes** |
| Beside: biceps long pull at 90°, 110° | 175.6 N, 136.1 N | 162.8, 115.3 N | **passes** (+8 %, +18 %) |
| Beside: moments (brachialis 90°, 110°; biceps long 90°, 110°) | 8.51, 6.83, 6.28, 4.00 N·m | 8.43, 6.90, 5.81, 3.37 N·m | **passes** |
| **Murray, triceps over 30°–120°** | 23.4, 23.1, 21.7, 19.6, 17.6 mm to 90°; **then fails** | 23.4, 23.1, 21.7, 19.7, 17.5, 14.3 mm (control rerun: passes, 633 s) | **FAILS** |

**The Murray failure.** With exact fills the three heads reach 120° but the hold there does not balance: `held at 120.0°: the bodies [0, 1, 2] did not reach equilibrium: 400 iterations left 25.38 N unbalanced, most at (0.0552, 1.0610, 0.1997) m` after 2,390 s (the sampled control: 633 s, passes). Every lever up to 90° agrees with the sampled run to 0.1 mm, all inside Fig. 5's band.

A diagnostic (`TISSUE_ANGLES=120`, turning straight from the atlas pose) **does** balance at 120°: lever 13.8 mm (sampled 14.3; Fig. 5's nine arms 10.7 to 19.0 mm), 17,445 iterations against the sampled run's 12,033, deepest in bone 0.85 mm against 0.39. (That run fails only the peak assertion, as any one-angle run must.) So the value is inside the measured band; what fails is the solve on the path 90° → 120° and its hold, which needed more iterations everywhere at the deep angle.

The triceps' lattices barely change (census: long 538 → 535 cubes, lateral 515 → 514, medial 318 → 318; whole cubes 85/83/18 → 86/83/18). Which cube carries the 25 N, and why the hold stalls, is **not yet found**.

**(judgement)** This is a measured test failing under the new default. Under the brief, the default change and the curl wait for the lead. Nothing was loosened and no window was re-pinned.

## 5. The curl: not run

The one approved CPU curl was **not** started, because §4's measured test fails under exact fills. `models/arm/recordings/elbow-curl.kenrun` is unchanged (T27's). The chapters that quote the curl (whole-arm-3d, load-sharing, muscle-3d, inertia, nerves, limits and the rest) are unchanged; so is R55's hold-activation comparison. Disk was 146 GB free and the scripts are ready (`tools/research/f1/curl.sh`, `watchdog.sh`, `compare.sh`).

## 6. For the lead

1. (First hand-back.) Whether the default goes ahead with Murray failing. The lead's answer: find what stalls the hold first; §8 does, and holds the default at sampled.
2. The curl, its comparison with T27 and the book's curl numbers wait until the triceps' heads balance at 120° with exact fills.

## 7. Checks (14 December, after merging `feature/accurate-arm-baseline` at `a9434397`, T28)

- **Workspace tests** (measure profile, no `cuda`, `--no-fail-fast`): **1,626 passed, 82 failed, 164 ignored**, in the same 26 binaries as V1's 82. In the binaries this lane touched: `tissue_muscles`' one failure, `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` (body over line 1.2506 at 60°), fails the same way with `TISSUE_FILL=sampled` (1.2500), so it is the base's; `biomech_arm --lib`'s failure is `tissue_fat_pads` (base). The new lattice and tissue-arm unit tests pass. Not run with `cuda` (the card pairs ran through `solver_cost` with `cuda`).
- **Clippy** clean with and without `cuda`.
- **`arm_builder --check` and `--volume --check`** failed first: `models/arm/tissue-report.md` and `tissue-volume-report.md` print the bodies built with the default fills. Regenerated and committed (the lattice-over-atlas volume ratio is now 1.0000 for every body; sampled 1.0016–1.0083); after that both checks pass.
- `sources.py check` 2,733 ok; `./book/build.sh` under the lock, the base's three warnings; labcheck 113, 0 failed.

## 8. What stalls the triceps at 120° (measured; the lead's follow-up)

One exact-fill Murray run with a diagnostic, capped at 60 min (CPU, measure profile, `nice -n 10`, the build lock, `-j 2`), then the same with `TISSUE_FILL=sampled`; logs `target/f1/stall-{exact,sampled}.log`, `stall-cubes.txt`.

**The diagnostic** (off unless asked for; it changes nothing the solver computes):
- `System::name_last_term` and `System::node_force_parts` (`biomech::tissue::system`): the force on one node split into the material and each named term. `CoupledTissue` names the terms only when `trace` is set.
- On a stall, with `trace` set, `CoupledTissue` traces the eight free nodes with the most unbalanced force, each with its body, node and the parts above 0.1 N.
- `TISSUE_STALL_PROBE=x,y,z` in `tissue_muscles.rs`'s triceps measurement: traces the last angle's hold and, after each hold step, the forces and cubes (fill, weight, region, station) at the nodes nearest the point.
- `exact_fills.rs` `measure_the_cubes_around_nodes` (`F1_NODES`, `F1_POINTS`): the cubes around lattice nodes and the cubes that hold contact points, under both rules, with their eighths.

### 8.1 Where and when

The path to 90° is the same under both rules (levers to 0.1 mm). The difference starts on the turn from 90° to 120°:

| | Exact | Sampled |
|---|---|---|
| Iterations of each hold step at 120° | 2,313; 1,812; 1,530; 1,212; 2,106; **6th fails** | 114; 516; 684 (settled) |
| Deepest pair overlap in the hold's contact updates | **7.97 mm**, long head's points in the medial head (points 97, 920, 1155, 2356, 2666, 3289, 3683) | 1.02 mm |
| Deepest at the hold's first update | 4.35 mm, long in medial | 0.39 mm, lateral in the humerus |

The failing step is tried four times (0.05 s, then halved three times); the worst node is left with 3.1, 5.7, 2.9 and finally **27.6 N**. In the last try the worst nodes are all in the three heads where they meet behind the elbow, near the olecranon:

| Body, node | Unbalanced | Parts of the force on it |
|---|---|---|
| lateral 441 | 27.6 N | material 32.8 N; pressed by the medial head 34.5 N and the long head 16.8 N |
| medial 573 (the reported point, 0.0552, 1.0610, 0.1997 m) | 26.5 N | material 54.2 N; pressed by the long head 53.9 N and the lateral head 60.7 N |
| medial 593 | 23.7 N | material only |
| lateral 442, 617, 618 | 20.8, 15.2, 13.5 N | material 15–20 N; the humerus 8.7 N and the medial head 8.0 N at 442 |
| long 793 | 9.1 N | material 128.6 N; the humerus 51.9 N, the medial head 50.7 N, the lateral head 30.0 N |

### 8.2 The cubes there, under both rules

- **Medial node 573**: cubes [0,5,6] 0.344 → 0.342, [1,5,6] 0.0243 → 0.0243, [0,6,6] 0.275 → 0.271, [1,6,6] 0.0113 → 0.0112 (floored both ways), **[0,5,7] 0.0205 → 0.0184** (one of the 43 that cross the floor downwards; its weight goes from 0.0205 to 0.0200), [0,6,7] 5.2 × 10⁻⁴ → 1.9 × 10⁻⁴ (floored both ways).
- **Medial node 593**: held only by cube [0,6,7], floored both ways, with the same eighths (one eighth 7.86, the rest 0.02).
- **Lateral nodes 441, 442, 617, 618**: cubes filled 0.33 to 1.0; no fill changes by more than 0.8 %.
- **The long head's pressing points**: every vertex sits in the same cube at the same local place under both rules; those cubes' fills differ by at most 7 % ([3,5,5] 0.195 → 0.183, [1,7,8] 0.201 → 0.191), their eighths by at most 0.17.
- **The only cubes that differ in kind**: four empty cubes the samples keep and the exact rule drops (long [2,6,4], [5,22,3], [4,0,10]; lateral [4,0,5]; sampled fills 1.5 × 10⁻⁸ to 5.6 × 10⁻⁵, weighted 0.02 by the floor, holding no vertex). Two lie at the heads' distal end by the olecranon.
- Of the 43 cubes that cross the floor downwards, 8 are in the triceps; only medial [0,5,7] is at the stall.

### 8.3 What it is

- **Not a near-empty exact cube carrying a load that the sampled one did not.** The pressing points and the stalled nodes sit in the same cubes with nearly the same fills and weights under both rules. Where a fill falls below the floor, the weight is 0.02 under both.
- **(judgement)** The stall is the three heads' contact with each other and with the humerus behind the elbow at 120°. A perturbation of a few percent in the weights sends the long head into the medial head by 4–8 mm on the turn from 90°, and from there the hold's searches take 10–20 times as long and finally stall. Contact that a 2 % change of weight decides is the fault to fix.
- **Not T29's region.** It is behind the elbow (the extensors and the olecranon), not the front (brachialis and brachioradialis, T28's squeeze). T29's contact work may share the cause: both are bodies pressed together as the elbow closes.
- **Not tried:** exact fills with the four empty cubes kept, which would say whether those cubes alone tip it. Keeping empty cubes would be a patch, not a derivation, so it was not run.

### 8.4 What was done

- **Default held at sampled** (`BodySettings::fill = CubeFill::Sampled`; `TISSUE_FILL=exact` selects the exact fills). `models/arm/tissue-report.md` and `tissue-volume-report.md` are back to their sampled form; `arm_builder --check` and `--volume --check` were rerun.
- With the sampled default the code is the base's: the sampled Murray control passes (§4), and the B side of every pair reproduces T27's counts (§3).
- No fill, floor or cap was changed; no test was loosened or re-pinned. The curl was not run.
- Book: `tissue/bodies-from-surfaces.md` says the exact fills are built and why they wait; `solving/efficiency.md` lists them among the things built and left off; `interfaces/tendon-volumes.md` gives their regions and stresses as what would change.
