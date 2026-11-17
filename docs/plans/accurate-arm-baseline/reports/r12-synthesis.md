# R12 synthesis: simulation and modelling methods for the soft tissue

Research round R12, merged 2026-11-17 from four reports:

- `r12a-volume-discretisation.md`: how the volumes are cut into unknowns;
- `r12b-membranes-tendons-contact.md`: thin sheets, rods against volumetric tendons, contact and interfaces;
- `r12c-solvers-compute.md`: solvers, compute, the tissue's weight and inertia, stress output;
- `r12d-parametric-geometry.md`: parametric muscles and remeshing the atlas.

This file builds nothing. It plans the engineering and the book. No code, chapter, laboratory or Lean file was written.

**Labels.** They follow the four reports.

- **(est.)**: an estimate, with its basis stated.
- **(judgement)**: a reading of the evidence that no single source states.
- **Computed here**: this synthesis's own arithmetic on numbers from the reports.

Numbers from sources read only to their abstract or record are leads, not inputs.

## 0. What was merged into the registry

- **New file:** `reference/sources/simulation-methods.toml`, with **162 new sources**, grouped by report and topic. By read depth:
  - 24 full;
  - 50 abstract;
  - 48 registry;
  - 40 not read.

  Its header states how the reports' labels map onto the registry's four levels:
  - "partial" and "sections" become `abstract`, and the notes name the sections read beyond it, as in `solver-performance.toml`;
  - "record" becomes `registry`.

  `tools/book/sources.py` gains one line, placing the file's sources under "Mathematics and numerical methods" on the credits page when their titles do not decide.
- **Duplicates merged (6).** Where a report proposed a new id for a source that was already registered or proposed elsewhere, the report's text now uses the surviving id:

  | Proposed | Kept | Why |
  |---|---|---|
  | `fan2014-elol` (R12a) | `fan2014` | Same DOI; R12b read it more deeply |
  | `zhou2005-nurbs-muscle` (R12a) | `zhou2005` | Same DOI; R12d read the methods |
  | `parvizian2007-fcm` (R12c) | `parvizian2007` | Same DOI |
  | `zienkiewicz-zhu-1992` (R12a) | `zienkiewicz-zhu-1992a` | Same DOI; Part 2 is `zienkiewicz-zhu-1992b` |
  | `asakawa2002` (R12d) | `asakawa2002jmmb` | Already registered (same DOI) |
  | `roehrle2017` (R12b, a misspelling) | `rohrle2017` | Already registered |

- **The same id proposed twice** (registered once): `maas2012-febio`, `an2008-cubature`, `cirak2000`, `hughes2005`, `elguedj2008`, `schillinger2015`, `hu2020` and `delorenzis2014`.
- **DOIs corrected against Crossref.** Four DOIs were the ACM conference-papers record, not the journal's: `an2008-cubature`, `kharevych2009`, `irving2007` and `molino2004`. Each is registered with the journal DOI, and R12a's table now says so.
- **Not registered (2).**
  - Mendez & Keys 1960 (muscle density). It is quoted by `ward2005-density`, but no record of it could be found, and a search suggests the citation may be confused with another 1960 paper by the same authors.
  - Ng-Thow-Hing's 2001 thesis. No record or address could be confirmed.

  The reports' tables mark both.
- **Software ids renamed to the registry's name-version convention** (as `faer-0.24`): `remesh-0.0.5`, `baby-shark-0.3.12`, `tritet-3.4`, `pmp-library`, `geogram`, `ftetwild` and `tetgen`.
- **Existing entries updated (10).**

  | Entry | Change |
  |---|---|
  | `heidlauf2013` | `registry` → **full** (R12a read §3.1 and Table 2); URL and licence corrected (CC BY 3.0) |
  | `febio-sliding-elastic` | `abstract` → **full** (R12b read the whole parameter list) |
  | `kneifl2023-darus` | `registry` → `abstract` (landing page read; CC BY 4.0 confirmed) |
  | `asakawa2002jmmb` | `not read` → `abstract` |
  | `mcadams2011-skinning`, `li2020-ipc`, `teran2005`, `blemker2005`, `blemker-delp-2005`, `pain2002` | Notes extended with what R12 read; read depth unchanged |

  - `li2020-ipc` is now read in most sections, but its supplement and parts of sections 3 and 6 were not read, so it stays at `abstract`.
- **Licence policy.**
  - No Wikipedia or OpenStax citation appears in the reports or the registry.
  - No share-alike or non-commercial material was copied. `pain2002` (CC BY-NC-ND copy) is only cited.
  - Of the code tools, TetGen (AGPL-3.0) is registered with the note that it must not be linked into Kenoma's code.
- **Check:** `python3 tools/book/sources.py check` passes with 1,346 sources. Its report lists 0 unclassified measurement rows and 43 local entries. `render` was run; the generated pages are git-ignored.

## (a) Where the four reports agree and disagree

**They agree on these points:**

1. **The 8 mm lattice stays as the production body, but three of the four observed faults are not cell-size faults.**
   - The contact gaps come from testing contact at the atlas's uneven vertices (R12a, R12b, R12d). The longest edges are 34–106 mm and about half the triangles are slivers (R12d).
   - The biceps short head's groove is a topology error: one cell holds two pieces of material (R12a; `teran2005` met the same case).
   - Remeshing alone does not fix the groove (R12d).
   - Contact is a property of the surface: a point-tested contact cannot pass the patch test (R12b).
2. **Thin sheets do not belong in the lattice.**
   - A 0.7 mm fascia is a twelfth of a cell.
   - Built as one brick through its thickness, it shear-locks. At aspect 11 it bends 3 % as far as it should, about 2.5 times as stiff as the 30 mm belly beneath it (R12b, computed).
   - Mean dilatation cures volume locking, not this. The book's bar shows the same residual (R12a).
3. **Tendons that wrap, twist, split or blend into an aponeurosis need their own volumetric mesh.**
   - A rod's beam-theory stress is wrong over the whole free tendon. The Saint-Venant zone, about b√(E/G) ≈ 200 mm or more, is longer than the 63–69 mm tendon (R12b).
   - At 8 mm a tendon is under one cell across (R12a).
4. **Meshless, particle, projective-dynamics, XPBD and reduced-order methods are not suited to the reference solution.**
   - Each changes or loosens the answer, or has no validated muscle-stress precedent (R12a §5.6–5.7, R12c §2.6).
   - Reduction stays useful for WASM labs and as a predictor or coarse space.
5. **At 8 mm the direct solver stays.**
   - Block-Jacobi CG lost by 3–10× on every lattice measured (R12c).
   - An iterative solver needs pressure as an unknown (a mixed u–p form) and pays only at 5 mm or finer (R12a, R12c).
6. **The quasi-static tissue is valid for the curl.**
   - Tissue accelerations are at most 0.14 g, and the forcing (≤ 2 Hz) is far below the measured 13–14 Hz wobble (R12c).
   - Gravity is the larger missing effect: millimetres of sag in relaxed muscle, and first-order in fat.
7. **The stress a display needs is already in the elements.**
   - Cauchy stress at the sample points.
   - Pressure averaged to the nodes, which cancels the Q1/P0 checkerboard exactly on a uniform lattice.
   - Patch recovery, and a Zienkiewicz–Zhu error map.
   - Fibre stress, pressure and principal stresses are the measures with physiological meaning, not von Mises (R12a §6, R12c §4).
8. **Nothing says yet how much refinement the arm needs.** A convergence study with a conforming reference is the only way to answer the owner's question with Kenoma's own numbers (R12a §8, R12c §4.3, R12d §8).

**Where they disagree, and which evidence is stronger:**

1. **The cost of a uniform 4 mm curl.**
   - R12a estimates 1.6–4 h. It uses a fitted cell count (×5.6 cells; the fit reproduces 3,394 against the measured 3,399 cubes) and an *assumed* factorisation exponent n^1.5–2.
   - R12c projects about 5 h. It uses a factorisation exponent *measured* on this crate's solver with the arm's material (n^2.2–2.3; ×64 from 8 to 4 mm), applied to a compact block's ×8 cells.
   - Each report is strongest on a different input. Combining R12a's cell ratio with R12c's measured exponent (computed here):
     - free coordinates ×6–7, so the factorisation grows ×52–88;
     - per iteration, 0.30 s × 5.6 + 0.07 s × (52–88) = 5.3–7.9 s, against 0.37 s today, ×14–21;
     - the curl takes **about 4–6 h with today's iteration counts**, and up to about 8.5 h if iterations grow 1.5 times as R12a allows.
   - **R12c's evidence is stronger on the dominant term.** Its exponent is measured, and R12a's lower end rests on an exponent below that measurement.
   - Both share two weak points:
     - the iteration count at 4 mm is unmeasured;
     - the exponent was measured on one block on one thread, not on nine bodies coupled by contact. Nested-dissection or body-wise factorisation would lower it.
   - The conclusion holds either way: uniform 4 mm costs 15–30 times today, and local refinement (×1.8–3.4, R12a) is the affordable route.
2. **How large contact's share of a step is.**
   - R12a uses about 25 %, from P2.3: contact terms 19.2 s plus readings 4.4 s of about 82 s, measured before C8 parallelised the per-point work.
   - R12b uses 4 % plus 3.7 %, from P1's whole-run profile. R12c uses 5 % for the readings.
   - The figure decides what Gauss-point contact costs: ×1.1–1.4 a step against ×1.1–1.2 (est.).
   - **Neither is current after C8.** The share must be re-measured before step 5 of the roadmap is costed. P2.3 is the more recent of the two measurements.
3. **Whether stress pictures need quadratic elements.**
   - R12a calls the cell-constant pressure "the weakest part" and proposes a Q2/P1 prototype.
   - R12c shows that nodal averaging removes the checkerboard exactly and that patch recovery suffices for display.
   - R12c's identity is exact but answers only the checkerboard, not resolution or cut cells.
   - Both defer the choice to the refinement study. **Recovery comes first; Q2/P1 only if the study shows smooth-field error dominates** (judgement).
4. **Which conforming model is the reference.**
   - R12a wants conforming quadratic tetrahedra (Tet10, mixed), meshed by fTetWild and solved in an external solver used only as an oracle.
   - R12d wants conforming hexahedra built from parametric muscles and solved by Kenoma's own brick.
   - **The Tet10 oracle is the stronger reference.** It is independent of Kenoma's element, and quadratic tetrahedra were the most efficient general element in `schneider2022-tet-hex`. Parametric hexahedra test a production alternative, not the truth (judgement). Both are in the roadmap, in that order.
5. **The cause of the folding near broad origins (I44).** Each report offers a different mechanism, and none has been tested:
   - binding that spreads one cell beyond the footprint, plus too few cells across thin parts to bend (R12a);
   - no fascia sleeve. Avci & Röhrle needed shell bands to keep upper-limb bellies from bending "unnaturally" (R12b);
   - balances near loss of stability: 72 % of Newton iterations used the positive stiffness before I46 (R12c);
   - a Laplacian fibre field with no internal sheet to spread the load (R12d, from R10b).

   The roadmap orders the cheap diagnostics first (steps 1, 2, 5 and 7), so that the fold counts of I44 can be re-measured after each.
6. **What the contact surface is.**
   - R12a would embed a separate resampled contact surface.
   - R12d would remesh the bodies themselves, before the overlap-free step (I46).
   - They are compatible. **R12d's route is preferred**: one even surface serves contact, attachments, display and stress sampling (judgement).

## (b) Engineering roadmap

One ordered list combining R12a §8, R12b §4, R12c §5 and R12d §7.

- Costs are for the 2 kg curl, today 994 s on 8 threads, and are all **(est.)** unless marked.
- "Fixes" names the issue in `issues.md`. The register holds two different issues numbered I43. "I43 (gaps)" here is the High one, the empty space around muscles.
- Steps 1–3 change no physics. Steps 4–8 fix the faults found at 8 mm. Step 9 measures. Steps 10–17 add resolution and tissues where the measurements say.

| # | Step | Depends on | Fixes | Rough cost or speed (est.) |
|---|---|---|---|---|
| 1 | Diagnose Newton's iteration count; try a shifted Newton | — | cost; informs I46, I44 | 1.5–3× faster if iterations fall; else 1× |
| 2 | Stress and strain output with a Zienkiewicz–Zhu error map | — | owner's stress aim; diagnoses I38, I44 and the groove | O(n) per frame, negligible |
| 3 | Factorisation in parallel; symbolic analysis on a superset pattern | — | cost | 1.3–1.8× at 8–16 threads |
| 4 | Remesh the nine atlas bodies to even 3 mm triangles | — | contact gaps (I43 gaps, R12d); slivers in display | surface points ×2, contact readings ×~2 |
| 5 | One interface table; Gauss-point contact both ways; non-separating sliding; binding by surface points | 4 | I43 (gaps), I37, I44 (binding spread), I35; P1's re-analyses | ×1.1–1.4 a step, offset by fewer balances |
| 6 | Topology-preserving cell duplication | 4 | biceps groove; I45 (heads separable) | +5–15 % nodes, ×1.05–1.2 |
| 7 | Fibres per sample point from a finer potential | — | fibre angles at broad origins (I44 in part) | build time only |
| 8 | Gravity on the tissue, with the tissue's mass taken off the segments | 5 | prerequisite for fat (I42); shape | none per iteration |
| 9 | Convergence study 8/6/5/4 mm, with a Tet10 oracle | 2, 3, 5–7 | answers the 4 mm question | single-muscle static runs; minutes to hours each |
| 10 | Local octree refinement where step 9 says | 9, 2, 6 | I38, I36, I44 (thin parts) | ×1.8–3.4 a step; curl 30–70 min |
| 11 | Adaptive steps; semismooth Newton for contact | 1, 5 | cost; contact exactness | 1.2–1.4× each |
| 12 | Membrane element; septa as bonded sheets | 5 | I43 (gaps) in part; groundwork for 13–14 | septa ~1,000 triangles: small |
| 13 | Distal biceps tendon as a volume with two subtendons; bicipital aponeurosis as a membrane | 5, 12 | I45; supination lever arms | +~5,000 unknowns (+25 %) |
| 14 | Deep fascia sleeve as a membrane, with fat as a lattice solid under gravity | 8, 12 | I43 (gaps), I44, I42 | +~18,000 unknowns, +~36,000 contact points; step ×2–4 |
| 15 | Parametric muscles: surfaces into the same lattice, then conforming hexahedra with fibre templates | 4, 7, 9 | brachialis volume and pennation; personalisation readiness | geometry only; hexahedra ~500–1,000 a muscle |
| 16 | Conditional: mixed u–p with lattice multigrid (then GPU); Q2/P1 embedded bricks; isogeometric analysis | 9, 10 | finer cells; stress quality | 2–4× at 4 mm on the linear solve; Q2 ×1.5–8 h curl |
| 17 | Later: skin membrane with a barrier option; tissue inertia | 14, 8 | external contact; fast motions | barrier: one solve a step; inertia 1–3× |

### Step 1. Diagnose Newton's iteration count (R12c rank 1)

- **What.**
  - Re-count iterations after I46. Before it there were 19.4 a step, 72 % of them projected.
  - At each failed factorisation, find the smallest shift σ for which K + σI factorises, and compare it with M/Δt² ≈ 20 N/m a node.
  - At each converged balance, test whether the exact stiffness is positive definite: is the balance a minimum or a saddle?
  - Then try a shifted Newton step, with σ lowered as steps succeed.
- **Validation.** Same 10 mN force test. Compare the balances by P1's I46 protocol (node distances, energy, joint force).
- **Effect.** 1.5–3× if the iterations fall towards the 2–4 of the hinge block; 1× if the balances are true saddles.
  - It also says whether I44's folds sit near loss of stability.

### Step 2. Stress and strain output, with an error map (R12c §4, R12a §6)

- **What.**
  - Cauchy stress at the sample points.
  - Pressure averaged to the nodes, with the checkerboard part reported as a diagnostic.
  - Patch recovery of F (or of the deviatoric stress) over whole and aggregated cells.
  - Fibre stress (active and passive), along-fibre shear and principal stresses.
  - Contact pressures and attachment reactions read directly from the solver.
  - A Zienkiewicz–Zhu map beside them.
- **Validation against data.**
  - The integral of recovered fibre stress over each station must equal the line muscle's station force (`belly.rs`).
  - Recovered pressure under contact must equal the contact pressures.
  - The trend of pressure with force can be compared with intramuscular pressure (`korner1984-imp`, a lead until read).
- **Fixes.** It gives the owner the stress view. It also shows where 8 mm is not enough: I38's pronator teres has cubes at 4.3 times optimal length, and the groove and I44's folds should appear in the map.
- **Cost.** O(n) per frame, negligible.

### Step 3. Same-answer speed (R12c rank 2)

- **What.**
  - Factorise body by body with a Schur complement on the contact coordinates, or order by METIS nested dissection.
  - Do the symbolic analysis once on a superset of the candidate contact pattern.
- **Validation.** Results equal to rounding, by the I46 comparison.
- **Effect.** 1.3–1.8×. The serial fraction falls from 36 % (computed in R12c from P2.6). The gain grows on finer cells, which makes step 9 cheaper.

### Step 4. Remesh the nine atlas bodies (R12d step 1)

- **What.**
  - Botsch–Kobbelt isotropic remeshing in `arm_builder`: L = 3 mm, 2 mm on thin tendons.
  - Footprint boundaries kept as feature edges.
  - Volume restored by the builder's common normal offset.
  - Run before the overlap-free step (I46).
- **Validation.**
  - Volume within 1 %.
  - Footprint area within one triangle row.
  - Symmetric surface distance to the atlas: mean ≤ 0.7 mm, 95th percentile ≤ 2.5 mm.
  - 99 % of triangles above 25°.
  - The curl re-run against today's.
- **Fixes.** Contact misses between vertices, and slivers in normals and in stress display. It is not expected to fix the groove or the folds.
- **Cost.** About twice today's 9,578 surface vertices, so contact readings ×~2 (est.).

### Step 5. One interface scheme (R12b §4, staging 1; R12a option B)

- **What.**
  - An interface table in the specification, giving every pair of surfaces one law: bonded, sliding non-separating, or contact.
  - Gauss points on each facet, run in both directions with half weights, against the other body's deformed triangles.
  - The existing penalty with augmentation, for every law.
  - Attachments bound by embedded surface points, not by every corner of the cells that hold them.
  - Always-touching pairs (muscle on muscle in a compartment) become non-separating: no active set and no augmentation loop for the normal part.
- **Validation.**
  - The contact patch test.
  - Hertz no worse than today's 4.4 %.
  - Sliding without friction needs no tangential force.
  - The deepest overlap measured on the exact surfaces at every frame (A7's no-interpenetration claim).
  - I44's fold counts before and after: 137 edges for brachioradialis, 88 for ECRL.
- **Fixes.**
  - I43 (gaps): anatomy keeps these surfaces together.
  - I37: muscle-to-muscle contact today fails to settle, leaving 17.4 mm overlaps.
  - The binding part of I44.
  - Probably I35's stalls under bone contact.
  - P1's 197 of 215 symbolic re-analyses.
- **Cost.** ×1.1–1.4 a step (est.; the contact share is unmeasured after C8), partly repaid by fewer balances.

### Step 6. Topology-preserving cell duplication (R12a step 1)

- **What.** Find the connected pieces of tissue inside each cut cell from the 27 sub-samples. Give each piece its own copy of the cell and its corner nodes. Merge the copies across faces where tissue continues (`teran2005` §VI, `nesme2009-composite`).
- **Validation.**
  - The short head's groove lips open under a load that should open them; today they cannot.
  - Bodies with no split cell are unchanged bit for bit.
  - Report the count of duplicated cells.
  - A7's volume change stays below 2 %.
- **Fixes.** The groove. It also lets the biceps heads be separable down to about 7.5 cm above the elbow (I45; `gray1918`).
- **Cost.** +5–15 % nodes (est., not measured).

### Step 7. Fibres per sample point (R12a step 3)

- **What.** Solve the fibre potential once on a 2–4 mm grid. Sample it at each sample point, not once per cell.
- **Validation.**
  - The bent tube's fibre angle error, 1.9–2.5° today.
  - Brachialis pennation against 9° relaxed (`herbert1995`, R10b).
  - Triceps lateral against its measured architecture (44.3° to the line today).
- **Fixes.** Part of I44: fibres at broad origins.
- **Cost.** Build time only.

### Step 8. Gravity on the tissue (R12c §3.5)

- **What.**
  - Nodal loads ρ g fill V/8 per cell corner, with ρ 1,060 kg/m³ for muscle and 960 kg/m³ for fat.
  - The modelled tissue's mass taken off the rigid segments: 0.61 kg (35 %) of the upper arm, 0.12 kg of the forearm.
- **Validation.**
  - Total weight unchanged.
  - Elbow moments change by under 1 %, so A3 and A7 are unaffected (est. 0.3 %).
  - Shape changes of millimetres, compared with A8's thicknesses.
- **Fixes.** It must come before fat (I42), which cannot be modelled without it.
- **Cost.** None per iteration.

### Step 9. Convergence study and conforming reference (R12a step 4; R12c §4.3; R12d §7.2)

- **What.**
  - Biceps short head and brachialis, alone, fully active, at 12° and 90°, on lattices of 8, 6, 5 and 4 mm, and 3 mm if affordable.
  - A conforming Tet10 mixed reference: fTetWild offline, and an external solver used only as an oracle.
  - Static poses, not the curl.
- **Measure.**
  - Pull at the insertion and moment about the elbow.
  - Surface distance.
  - Fibre stretch along the stations.
  - Pressure and fibre stress at fixed points.
  - Fit error ≈ C hᵖ to each.
- **Validation.** The order p for each quantity, the gap to the reference, and the ZZ map of step 2 against the true error.
- **Decides.** Steps 10, 15 and 16.
- **Cost.** Single-muscle runs. The 4 mm ones take minutes to an hour each (est., from R12c's block timings).

### Step 10. Local refinement (R12a step 5)

- **What.** Hanging-node ties as more rows of the existing `Extension`, and a 2:1 balance pass. Refine:
  - where a part is under 3 cells across;
  - at attachment bands and contact zones;
  - where the ZZ indicator says.
- **Validation.**
  - Reproduce uniform 4 mm within the step-9 tolerances at a measured fraction of the cost.
  - The moment signs of ECRL and pronator teres against their line muscles (I38: −0.51 against +3.60 N·m, and −0.68 against +1.07).
  - Brachioradialis' moment (I36).
  - A7's force within 5 % of the 1-D model.
- **Fixes.** I38: both bodies are under two cells across and have no whole cube. Also I36 and the thin-part share of I44.
- **Cost.** 20–40 % of the volume at 4 mm gives ×1.8–3.4 a step, a 30–70 min curl. This uses R12a's exponents; R12c's measured exponent puts it at the top of that range.

### Step 11. Adaptive steps and semismooth contact (R12c ranks 3–4)

- **What.**
  - TR-BDF2 or step-doubling error control, through the lead-in and the hold (0.7 of 1.7 s is waiting).
  - Contact pressures as unknowns in place of the augmentation loop (1.43 searches a step).
- **Validation.** A stated error tolerance, and each claim's tolerances.
- **Effect.** 1.2–1.4× each.
- **Note.** The answer changes to within the tolerance. This is a question for the owner (D3).

### Step 12. Membrane element, and septa (R12b §1.8, staging 2)

- **What.**
  - Constant-strain triangles of about 4 mm, with closed-form plane stress λ₃ = 1/(λ₁λ₂).
  - A hinge bending term for regularisation.
  - A two-family fabric law: Weiss–Maker fibres with fascia constants as an analogue (`bonaldi2023`, `grega2020`).
  - The septa first as sheets bonded along the humeral ridges (R10a stage 1).
- **Validation.**
  - Laplace's law T = p r on a sleeve over a cylinder.
  - The uniaxial and biaxial curves of the fitted law against `bonaldi2023`, and `aparicigil2025`'s along/across ratio of 6.1 in one axis and 2.1 biaxially.
- **Cost.** The septa add about 1,000 triangles.

### Step 13. Distal biceps tendon and lacertus (R12b §2.7, staging 3)

- **What.**
  - The free and internal tendon as a conforming hexahedral volume of about 1 mm, with at least three elements through the thickness.
  - Two subtendons with a sliding interface between them, run twice, frictionless and tied.
  - Bonded to the muscle lattice by a tie, and to bone over the measured footprints.
  - The bicipital aponeurosis as a membrane.
- **Validation.**
  - The tendon's resultants against a Cosserat rod's.
  - Supination lever arms with and without the sheet (`snoeck2021`).
  - Footprint areas: 48 and 60 mm² (`athwal2007`).
- **Fixes.** I45: the biceps' distal anatomy.
- **Cost.** About 5,000 unknowns, a quarter of today's system.

### Step 14. Fascia sleeve and fat (R12b staging 4; R10a stages 3–4; R9b stage b)

- **What.**
  - The upper-arm sleeve as a 4 mm membrane: about 12,000 triangles.
  - Bonded at the epicondyles and other fixed lines, sliding over the muscles.
  - Fat as a lattice solid (μ about 0.5 kPa) under gravity, sliding under the fascia with a weak spring.
- **Validation.**
  - I44's fold counts.
  - A8's thickness trends.
  - Compartment response (`pavan2017`, a lead).
- **Fixes.** I43 (gaps), I44 (the sleeve keeps bellies in shape, as the shell bands of `avci-rohrle-2024` did), I42.
- **Cost.** About 18,000 membrane unknowns and about 36,000 contact points: roughly double the system, ×2–4 a step by R12c's exponent (est.).

### Step 15. Parametric muscles (R12d steps 2–3)

- **What.**
  - Swept sections for the biceps heads and brachioradialis, and a block parametrisation for brachialis.
  - Written out as surfaces into the same lattice: first fitted to the atlas, then a data variant set to measured volumes, footprints and thicknesses.
  - Then conforming hexahedra from the same parameters, with fibre templates (pennate for brachialis and the distal biceps).
- **Validation.** R12d §7.2's metrics:
  - cross-section profile (`kobayashi2026`, `hallock2018`);
  - volume (`holzbaur2007vol`, `vidt2012`);
  - footprints (R10b);
  - shape under contraction (`openarm_simtk`, `zhong2008`, `akagi2011`);
  - surface distance to a second subject (`kneifl2023-darus`). [Corrected by the owner, 2026-11-17, below: it is a simulated data set, usable to compare simulations, not as a second subject.]
- **Fixes.**
  - The atlas brachialis is about half the measured young-adult mean (76.7 against 143.7 cm³), so the flexors' share of strength is the atlas's.
  - Pennation at broad origins.
  - It prepares for personalisation, without building it (owner's data policy).
- **Cost.** Geometry only. The hexahedral variant is about 500–1,000 hexahedra a muscle.

### Step 16. Conditional methods

- **Mixed u–p with lattice multigrid, then the GPU** (R12c ranks 5–6), only if steps 9–10 show that 5 mm or finer is needed widely.
  - Pressure un-condensed, MINRES or GMRES with a block preconditioner, and inexact Newton.
  - 2–4× at 4 mm and 10–15× at 2 mm on the linear solve. Then 3–8× on bandwidth-bound kernels, with 32-bit arithmetic inside the preconditioner.
- **Q2/P1 embedded bricks** (R12a step 6), on one muscle, only if step 9 shows that smooth-field error dominates or that stress pictures need it.
  - Curl 1.5–8 h at 8 mm (est.).
- **Isogeometric analysis** (R12d step 4) only if the hexahedra of step 15 cost more than they gain.

### Step 17. Later

- **Skin** as a dermis membrane bonded to the fat. A barrier (IPC) option only for skin against the outside world, off by default.
  - Validation: skin sliding of 19–79 mm over the elbow (`choi2023`) and about 3 mm per degree over the radius (`kulesh2015`).
- **Tissue inertia** for fast motions (R12c §3.5):
  - a lumped mass in the step's potential;
  - a non-dissipative integrator (trapezoidal or TR-BDF2), with damping from viscoelasticity;
  - coupling iterated if the added mass destabilises the staggered scheme.

  Validation: the 13–14 Hz wobble and its decay in about two cycles (`pain2002`).

## (c) Book layout

This section is the layout only. No chapter, laboratory or proof is written here.

**How the layout is built.**

- Principles first, as in the existing book. Every chapter answers one question with a worked example, a laboratory and a "what this model leaves out".
- The four reports proposed 27 chapters or sections and 21 laboratories. Merged, they become:
  - **24 new chapters and 2 new sections in existing chapters**;
  - **19 laboratories**;
  - **30 Lean statements**.

**Merges.**

- *Reading stress* (R12a + R12c) → one chapter.
- *Bricks that can curve* (R12a) + *Smooth elements* (R12d) → one chapter.
- *Other ways to cut a body* (R12a) absorbs R12d's tetrahedra notes.
- R12c's two inertia chapters → one.
- *Why the direct solver runs out* → a section of `linear-systems.md`.
- Laboratories: `stress-recovery` (R12a = R12c); `tet-lock` (R12a) + `locking-bar` (R12d) → `locking-bar`.

**Placement in SUMMARY.md.**

- Two sections join existing chapters.
- Two chapters join "Deformable tissue".
- Four chapters join "Solving".
- Three new parts follow "Solving", so that their chapters can use the solver chapters (barriers, coupling, trust).
- One chapter joins "The arm".

```
# Deformable tissue
  ...
- [A muscle from its surface](tissue/bodies-from-surfaces.md)      + section S1 "Two pieces in one brick"
  ...
- [Tissue pulling on bone](tissue/attachment.md)
- [Tissue that has weight](tissue/weight.md)                       NEW C1
- [Stage 5: a muscle in three dimensions](tissue/muscle-3d.md)

# Solving
- [Stiff equations and implicit steps](solving/stiff-steps.md)
- [Solving many equations at once](solving/linear-systems.md)       + section S2 "Fill-in in three dimensions"
- [Steps near a saddle](solving/saddles.md)                        NEW C2
- [Pressure as an unknown, and multigrid](solving/multigrid.md)    NEW C3
- [Tissue and skeleton together](solving/coupling.md)
- [When tissue's own inertia matters](solving/inertia.md)          NEW C4
- [How the simulator is checked](solving/trust.md)
- [Fast methods and what they converge to](solving/fast-methods.md) NEW C5

# Surfaces, sheets and tendons                                      NEW PART
- [Even triangles](interfaces/remeshing.md)                        C6
- [Surfaces that touch everywhere](interfaces/surface-contact.md)  C7
- [Stuck, sliding, or free to part](interfaces/interface-laws.md)  C8
- [Barriers that never let surfaces cross](interfaces/barriers.md) C9
- [Sheets that only pull](interfaces/membranes.md)                 C10
- [Bending a sheet, and why thin bricks refuse to](interfaces/thin-bending.md) C11
- [Fabrics: two families of fibres](interfaces/fabrics.md)         C12
- [Rods: a line and a frame](interfaces/rods.md)                   C13
- [Tendons as bodies](interfaces/tendon-volumes.md)                C14
- [Stage 6: the upper arm in its sleeve](interfaces/stage-6.md)    C15

# How good is the answer?                                           NEW PART
- [How fine is fine enough?](accuracy/convergence.md)              C16
- [Reading stress out of a body](accuracy/stress.md)               C17
- [Bricks of two sizes](accuracy/refinement.md)                    C18
- [Bricks that can curve](accuracy/higher-order.md)                C19
- [Other ways to cut a body](accuracy/other-methods.md)            C20

# Shapes from numbers                                               NEW PART
- [A muscle from a few numbers](shapes/swept-sections.md)          C21
- [Coordinates that live in the muscle](shapes/muscle-coordinates.md) C22
- [Meshes that follow the muscle](shapes/conforming-meshes.md)     C23

# The arm
  ...
- [Fitting the arm to a person](arm/scaling.md)
- [One muscle, many people](arm/shape-variation.md)                NEW C24
- [What the model leaves out](arm/limits.md)
```

File names are suggestions.

- **Stage 6 (C15)** is an integrating chapter of the existing "Stage" kind. It should be written only when roadmap steps 12–14 have run.
- **The last three parts** can be written in any order relative to each other. Each depends only on the parts before "Solving" and on "Solving" itself.

**Laboratory sizes.** "Runs in WASM" means one solve takes under about a second in the browser. faer is not built for WASM, so a laboratory solves small dense or banded systems, or shows the desktop's measured numbers as data.

### Sections added to existing chapters

**S1. "Two pieces in one brick"**, in `tissue/bodies-from-surfaces.md` after "Carrying the smooth surface along".

- **Principle.** Embedding glues together anything that shares a brick. The cure is to count the connected pieces of material inside each brick, give each its own copy of the brick and its corners, and merge copies across faces where material continues. The biceps groove is the worked case, Teran's own example.
- **Prerequisites.** The rest of that chapter (embedding, filled fractions, winding numbers).
- **Sources.** `teran2005`, `nesme2009-composite`, `molino2004`.
- **Laboratory `split-brick`.**
  - The reader pulls apart the two prongs of a U-shaped body, 4 mm apart on 8 mm bricks, with "duplicate bricks per piece" on or off.
  - It shows that without duplication the prongs move as one, and it counts the duplicated bricks.
  - Size: 100–300 bricks.
- **Lean.**
  - L7: duplication preserves affine motion (an affine motion of all nodes moves every embedded point affinely) and mass (the copies' filled fractions sum to the original's).
- **Tested, not proved.** That duplication fixes the groove's mechanics.

**S2. "Fill-in in three dimensions"**, in `solving/linear-systems.md` after "Solving by elimination".

- **Principle.**
  - On a 3-D lattice elimination creates fill-in that grows faster than the unknowns: nested dissection's O(n²) operations and O(n^{4/3}) memory.
  - Measured on this crate: 65–100× per halving of the cell, against about 8× for assembly. That is why the direct solver runs out below 5 mm.
- **Prerequisites.** The chapter itself (fill-in, the hub and beads example).
- **Sources.** `lipton1979-nested-dissection`, `george1973-nested-dissection`, `faer-0.24`, and R12c's measured table as the project's own computation.
- **Laboratory.** None new: a table of R12c's measurements, and the existing `matrix-order` laboratory.
- **Lean.** None. Fill-in counts on a lattice are combinatorics too large to be worth it.
- **Tested, not proved.** The measured exponents.

### Deformable tissue

**C1. Tissue that has weight** (`tissue/weight.md`).

- **Principle.**
  - A body force becomes nodal loads through the shape functions. On a cut cube only the filled part weighs.
  - Where the weight goes when the segments are rigid, and counting mass once.
  - The scale ρ g h / μ explains why weight matters for shape and not for force: about 416 Pa of stress against 5 × 10⁵ Pa of active stress, but a strain of 0.1–0.2 in relaxed muscle and 0.2–0.5 in fat.
- **Prerequisites.** `tissue/equilibrium.md`, `tissue/bodies-from-surfaces.md`, `rigid/force.md`, `skeleton/rigid-body.md`.
- **Sources.** `ward2005-density` (a lead), `woodard-white-1986` (to be read for skin and tendon), `deleva1996`, `eby2015`, R9's fat density (`clauser1969`, `marfelljones1984`).
- **Laboratory `sag-and-jiggle`, gravity preset.**
  - The reader toggles gravity on a soft bar bound at both ends and sets μ from 0.5 kPa (fat) to 50 kPa (active muscle).
  - It shows sag growing as ρ g L²/μ.
  - Size: 4 × 4 × 24 bricks.
- **Lean.**
  - L3: the nodal loads of a cut cube sum to its weight ρ g fill V, from the partition of unity (L1).
- **Tested, not proved.** The effect of gravity on A8's thicknesses; the sag of real muscles, which no source has measured in a known posture.

### Solving

**C2. Steps near a saddle** (`solving/saddles.md`).

- **Principle.**
  - When the stiffness is not positive definite, Newton's step points the wrong way.
  - Three cures, and what each costs:
    - projection to the positive stiffness, which converges only linearly and changes the path;
    - a shift K + σI, which restores quadratic convergence as σ → 0;
    - a trust region, which follows negative curvature.
  - A different path can reach a different balance (I46).
- **Prerequisites.** `tissue/equilibrium.md`, `solving/linear-systems.md` (Cholesky failing as information).
- **Sources.** `longva2023-pitfalls`, `teran2005-quasistatic`, `chen2024-abs-eigen`, `chen2024-trust-region-filter`, `steihaug-1983`, `nocedal-wright-2006`.
- **Laboratory `newton-shift`.**
  - The reader compresses a small block along its fibres until it buckles, then compares projected Newton, shifted Newton and Newton with a mass term.
  - It shows the iteration counts, and the quadratic convergence restored by a shift.
  - Size: 3 × 3 × 12 bricks.
- **Lean.**
  - L16: for symmetric K with xᵀKx ≥ −c‖x‖² and a diagonal M ≥ m > 0, K + M/Δt² is positive definite when m/Δt² > c.
- **Tested, not proved.** The arm's iteration counts; whether its balances are minima.

**C3. Pressure as an unknown, and multigrid on the lattice** (`solving/multigrid.md`).

- **Principle.**
  - A penalty against a saddle point.
  - Why condensed, nearly incompressible systems defeat smoothers: rate 0.9 at ν = 0.49.
  - Augmenting with pressure gives a V-cycle whose rate (0.26–0.28) does not depend on h or ν.
  - Block preconditioning.
- **Prerequisites.** `solving/linear-systems.md` (conjugate gradients, residual), `tissue/volume.md`, `tissue/elements.md` (mean volume ratio).
- **Sources.** `zhu2010-multigrid`, `klawonn1998`, `karabelas2022`, `mcadams2011-skinning`, `vanek-mandel-brezina-1996`, `eisenstat-walker-1996`.
- **Laboratory `solver-race`.**
  - The reader refines a tissue block from 2 × 2 × 8 to 12 × 12 × 48 bricks, raises κ/μ, and compares block-Jacobi CG with a two- or three-level geometric multigrid on the mixed form.
  - It shows CG's iterations growing with 1/h and κ/μ while multigrid's stay flat. The direct column comes from R12c's table.
  - Size: up to 25,000 unknowns, under 1 s a solve.
- **Lean.** None proposed. Multigrid rates on this problem cannot be proved here.
- **Tested, not proved.** The rates on the nonlinear, contact-coupled, cut-cell problem; the inf–sup behaviour of a mixed form on cut cubes.

**C4. When tissue's own inertia matters** (`solving/inertia.md`). It merges R12c's two inertia chapters.

- **Principle.**
  - A soft layer's lowest natural frequency is f ≈ √(μ/ρ)/(4h): 14 Hz for 40 mm of relaxed muscle, matching the measured 13–14 Hz.
  - Dynamic amplification is 1/(1 − (f/fₙ)²): 1.02–1.03 for the curl.
  - When inertia is needed, it enters the step's potential as ½‖x − x̃‖²_M/Δt², a stiffness that grows as the step shrinks.
  - Backward Euler damps a 13 Hz mode to 0.29 of its amplitude per period at 5 ms. The trapezoidal rule does not damp it.
- **Prerequisites.** `solving/stiff-steps.md` (TR-BDF2), `solving/coupling.md`, `tissue/equilibrium.md`, `tissue/fibre-speed.md`, `rigid/time-stepping.md`.
- **Sources.** `pain2002`, `pain2006`, `gast2015-optimization-integrator`, `bank-1985`, `zhu2010-multigrid` §8.
- **Laboratory `sag-and-jiggle`, motion preset.**
  - The reader moves the bar's ends by a minimum-jerk motion of chosen duration, and chooses backward Euler or trapezoidal.
  - It shows the quasi-static error against duration and fₙ, and numerical damping.
  - Size: 4 × 4 × 24 bricks, a few hundred steps of a few Newton iterations.
- **Lean.**
  - L17: a minimiser of the incremental potential satisfies backward Euler's momentum equation.
  - L18: backward Euler's amplitude factor on the linear oscillator is 1/√(1 + (ωΔt)²) < 1, and the trapezoidal rule's has modulus 1. This complements the existing `TimeStepping.lean`.
- **Tested, not proved.** The amplification on the real arm; the stability of the staggered coupling with added mass.

**C5. Fast methods and what they converge to** (`solving/fast-methods.md`).

- **Principle.**
  - "Fast at a fixed iteration count" is not "accurate".
  - What projective dynamics, XPBD, ADMM and model reduction solve when converged, and how fast they get there.
  - Their honest uses: previews, predictors, coarse spaces.
- **Prerequisites.** `tissue/equilibrium.md`, `solving/trust.md`.
- **Sources.** `bouaziz2014-pd`, `liu-bouaziz-kavan-2017`, `overby2017-admm-pd`, `macklin2016-xpbd`, `macklin2019-small-steps`, `barbic-james-2005`, `an2008-cubature`, `chen2018-coarsening`.
- **Laboratory.** None proposed by the reports. The existing `descent-paths` laboratory shows linear against quadratic convergence.
- **Lean.** None proposed.
- **Tested, not proved.** Every convergence claim.

### Surfaces, sheets and tendons (new part)

**C6. Even triangles** (`interfaces/remeshing.md`).

- **Principle.**
  - Sliver triangles and long edges matter because contact is sampled at points, and normals and interpolation follow the triangles.
  - The four remeshing operations (split, collapse, flip, smooth), and why projecting back keeps the shape.
  - Attachments are kept as feature edges.
- **Prerequisites.** `tissue/bodies-from-surfaces.md`, `tissue/contact.md`.
- **Sources.** `botsch2004`, `remesh-0.0.5`, `pmp-library`, `bodyparts3d-licence`; the atlas statistics are R12d's computation.
- **Laboratory `remesh`.**
  - The reader sets a target edge (2–8 mm) and the number of iterations, and toggles "keep footprint boundaries".
  - It shows the smallest-angle histogram, the Hausdorff distance, the change in volume, and the footprint area kept or lost.
  - Size: 1,400 to about 5,000 triangles, tens of ms an iteration.
- **Lean.** None proposed.
- **Tested, not proved.** That remeshing keeps volume, footprints and shape within tolerance.

**C7. Surfaces that touch everywhere** (`interfaces/surface-contact.md`).

- **Principle.**
  - Testing points lets a surface slip between them. Testing surfaces does not.
  - The contact patch test.
  - Node-to-segment (one and two pass), Gauss-point segment integration, and mortar.
- **Prerequisites.** `tissue/contact.md`, C6.
- **Sources.** `puso2004eccomas`, `puso-laursen-2004`, `el-abbasi-bathe-2001`, `zimmerman-ateshian-2018`, `popp2009`, `avci-rohrle-2024`.
- **Laboratory `contact-patch-test`.**
  - The reader presses two blocks on non-matching meshes together under uniform pressure, choosing one-pass, two-pass, Gauss-point or mortar contact.
  - It shows pressure oscillation, gaps between nodes, two-pass over-constraint, and mortar's uniform answer.
  - Size: 2-D, about 400 unknowns.
- **Lean.**
  - L15: on a flat interface with linear facets and a quadrature exact for linear functions, a uniform pressure gives nodal forces that sum to pressure × area, whatever the slave mesh.
- **Tested, not proved.** The patch test on the arm's curved surfaces; Newton's convergence with contact.

**C8. Stuck, sliding, or free to part** (`interfaces/interface-laws.md`).

- **Principle.**
  - Bonded, non-separating sliding and unilateral contact are three constraints on the same gap. An equality has no active set.
  - A tangential spring (an energy) against Coulomb friction (lagged).
  - Which tissues need which law, and what is unmeasured.
  - Bounding an unknown interface by two runs.
- **Prerequisites.** `tissue/contact.md`, `tissue/attachment.md` (to be written), C7.
- **Sources.** `fan2014`, `febio-sliding-elastic`, `febio-tied`, `diong2019`, `bernabei2016`, `stredanska2024`, `handsfield2017`, `diniz2022`, `rohrle2017`.
- **Laboratory `sliding-subtendons`.**
  - The reader pulls two strips side by side with unequal forces, bonded or frictionless between them.
  - It shows that sliding makes the displacement non-uniform, as `handsfield2017` found.
  - Size: 2-D, about 800 unknowns.
- **Lean.**
  - L9: E = ½kA·max(0, −g)² is C¹ with the stated gradient. A tie energy ½kA|x_a − x_b|² is positive semi-definite, and its null space is the common translations.
  - L2: the forces given to an embedded point's carriers sum to the point's force, and their moments balance, when the weights sum to 1.
- **Tested, not proved.** Whether a sliding pattern stays fixed; every friction value. No human value has been measured.

**C9. Barriers that never let surfaces cross** (`interfaces/barriers.md`).

- **Principle.**
  - A log barrier, and a line search that never crosses a surface.
  - What is guaranteed: no crossing.
  - What is not: exact contact (a gap up to d̂), convergence of lagged friction, and convergence under refinement in the original form.
- **Prerequisites.** `tissue/equilibrium.md`, `solving/stiff-steps.md`, `solving/trust.md`, C7.
- **Sources.** `li2020-ipc`, `li2021-cipc`, `li2023-convergent-ipc`.
- **Laboratory `penalty-augmented-barrier`.**
  - The reader presses a soft block on a rigid table, chooses penalty, augmented Lagrangian or barrier, and drags k or d̂.
  - It shows overlap against stiffness and iterations, the barrier's gap, and why augmentations cost solves.
  - Size: 2-D, about 300 unknowns.
- **Lean.**
  - L10: b(d) = −(d − d̂)² ln(d/d̂) tends to ∞ as d → 0⁺. It and its first two derivatives vanish at d̂, so the clamped barrier is C². It is decreasing and convex on (0, d̂).
  - L11: if each accepted step is shorter than a certified time of impact along a linear path, the distance stays positive along the whole path.
- **Tested, not proved.** Friction's convergence; robustness on the arm.

**C10. Sheets that only pull** (`interfaces/membranes.md`).

- **Principle.**
  - A thin sheet stores energy by stretching in its plane.
  - Its thickness follows from incompressibility: λ₃ = 1/(λ₁λ₂).
  - Under compression it wrinkles and stores nothing, which leaves the solver a singular matrix unless the sheet has a soft matrix or a hinge term.
  - Laplace's law T = p r for a sleeve round a pressed body.
- **Prerequisites.** `tissue/stored-energy.md`, `tissue/fibres.md`, `tissue/volume.md`, C8.
- **Sources.** `tepole2015`, `steigmann1990`, `baraff-witkin-1998`, `grinspun2003`, `bonaldi2023`, `pirri2021`, `avci-rohrle-2024`.
- **Laboratory `sleeve-and-belly`.**
  - A soft disc (a belly's cross-section) shortens and swells. The reader toggles a membrane sleeve, its stiffness, and bonded or sliding contact.
  - It shows that the sleeve caps the swelling, that hoop tension equals p r, and that a tied sleeve drags the surface.
  - Size: 2-D plane strain, about 500 unknowns plus a 64-segment ring.
- **Lean.**
  - L12: with J = λ₁λ₂λ₃ = 1 and zero normal stress, λ₃ = 1/(λ₁λ₂), and the membrane energy follows by substitution.
  - L13: a regular N-gon of circumradius r with equal side tensions T, loaded at each vertex by p times one side's length, balances exactly when T = p r.
- **Tested, not proved.** Wrinkling behaviour; the fascia law against tissue data.

**C11. Bending a sheet, and why thin bricks refuse to** (`interfaces/thin-bending.md`).

- **Principle.**
  - Bending stiffness scales as t³ and membrane stiffness as t.
  - A brick one element thick shear-locks. Its deflection falls as (t/L)²: 23 % at aspect 4, 3 % at 11.
  - The averaged volume ratio does not cure it. Solid-shell elements, or membranes with hinges, do.
  - This is the same straight-edge stiffness as the 5.5 % shortfall in `tissue/elements.md`.
- **Prerequisites.** `tissue/elements.md` (volume locking, the beam yardstick), C10.
- **Sources.** `hauptmann1998`, `reese2007`, `bathe-dvorkin-1985`, `kiendl2009`, `cirak2000`, `simo-rifai-1990`, `bower-solids`.
- **Laboratory `thin-brick-locking`.**
  - The reader drags the thickness of a one-row cantilever of bilinear quadrilaterals, and switches between volume at each point, the averaged ratio, and a membrane with a hinge.
  - It shows R12b §1.5's table live.
  - Size: 2-D, 10–40 elements, under 200 unknowns.
- **Lean.** None beyond C10's. The locking factor is a computation.
- **Tested, not proved.** The size of shear locking for a given element.

**C12. Fabrics: two families of fibres** (`interfaces/fabrics.md`).

- **Principle.**
  - Tension-only fibre families in a soft matrix, which keeps the sheet determinate.
  - Coupling between directions: sheep fascia's along/across ratio is 6.1 in one axis and 2.1 biaxially, and two independent families cannot reproduce that.
  - Fitting from biaxial tests.
- **Prerequisites.** `tissue/fibres.md`, `joints/ligaments-3d.md` (the capsule's fabric), C10.
- **Sources.** `bonaldi2023`, `grega2020`, `aparicigil2025`, `gasser2006`, `limbert2017`, `flynn2011b`, `shan2019`.
- **Laboratory.** None proposed. The existing `ligament-law` laboratory can be given a second family.
- **Lean.** None proposed.
- **Tested, not proved.** Fits to biaxial data.

**C13. Rods: a line and a frame** (`interfaces/rods.md`).

- **Principle.**
  - A rod is a 1-D centre line carrying an assumed, rigid cross-section, with six strains.
  - Its resultants give back beam-theory stress, but only far from where load enters. In fibre-reinforced material, "far" is b√(E/G), longer than the arm's free tendons.
- **Prerequisites.** `tissue/elements.md` (beam theory), `tissue/deformation.md`, `muscle/tendon.md`.
- **Sources.** `simo1985-beam`, `antman2005`, `bergou2008`, `sueda2008`, `zhang2019-elastica`, `horgan1982`, `choi-horgan-1977`, `steinbrecher2020`.
- **Laboratory `saint-venant-tendon`.**
  - The reader loads a fibre-reinforced strip over part of one end (an enthesis) and drags E/G.
  - It shows the stress across the strip against a rod's beam theory, and how far down the strip they disagree.
  - Size: 2-D, about 2,000 unknowns.
- **Lean.**
  - L14: for a homogeneous section with y measured from the centroid, σ = N/A + M y/I integrates back to N and M.
- **Tested, not proved.** The decay length in a real tendon's geometry. `horgan1982` is read only to its abstract and must be read in full before this chapter rests on it.

**C14. Tendons as bodies** (`interfaces/tendon-volumes.md`).

- **Principle.**
  - When a tendon must be a volume: wrapping pressure, the enthesis as an area, a sheet becoming a cord, subtendons sliding, twist.
  - Ties to muscle, and footprints on bone.
  - A rod's resultants as the check.
- **Prerequisites.** C13, C8, `tissue/attachment.md`.
- **Sources.** `walton2015`, `blaker2026`, `handsfield2017`, `diniz2022`, `thorpe2012`, `genin2009`, `benjamin-ralphs-1998`, `seiler1995`, `snoeck2021`.
- **Laboratory.** `sliding-subtendons` (from C8) and `saint-venant-tendon` (from C13), reused.
- **Lean.** L14 reused.
- **Tested, not proved.** Lever arms in supination against `snoeck2021`; strains against in vivo values.

**C15. Stage 6: the upper arm in its sleeve** (`interfaces/stage-6.md`). An integrating chapter, written after roadmap steps 12–14.

- **Principle.** Fascia, septa, a volumetric distal tendon and the interface table, put together. What changed against Stage 5, against data.
- **Prerequisites.** C6–C14, Stage 5.
- **Sources.** As for the steps.
- **Laboratory.** A recorded run played back. There is no solve in WASM, as for the other whole-arm laboratories.
- **Lean.** None.
- **Tested, not proved.** Everything against measurement (A7, A8).

### How good is the answer? (new part)

**C16. How fine is fine enough?** (`accuracy/convergence.md`).

- **Principle.**
  - An answer that changes with the brick size is not yet an answer.
  - Error ≈ C hᵖ. Read p from three sizes; Richardson extrapolation.
  - Which quantities converge slowly: stress at a surface, contact.
- **Prerequisites.** `tissue/elements.md`, `tissue/bodies-from-surfaces.md`, `math/derivatives.md`, `solving/trust.md`.
- **Sources.** `schneider2022-tet-hex`, `longva2020-embedded-ho`, `allgower1986-mesh-independence`, and the project's own study (roadmap step 9).
- **Laboratory `convergence-bar`.**
  - The reader bends the 60 × 10 × 10 mm bar on bricks of 10, 5, 3.3 and 2.5 mm, trilinear or 27-node, and reads a log–log plot.
  - It shows the order of convergence, and that quadratic bricks reach an error with fewer unknowns.
  - Size: up to 1,000 trilinear or 200 quadratic bricks.
- **Lean.**
  - L8: for e(h) = C hᵖ exactly, p = log₂((u_h − u_{h/2})/(u_{h/2} − u_{h/4})).
- **Tested, not proved.** Convergence rates of the nonlinear, nearly incompressible, contact-coupled problem.

**C17. Reading stress out of a body** (`accuracy/stress.md`). It merges R12a and R12c.

- **Principle.**
  - Stress lives at sample points. P, S and σ.
  - Fibre stress, pressure and principal stresses, and why von Mises misleads for tissue.
  - The Q1/P0 checkerboard, and nodal averaging.
  - Superconvergent points and patch recovery.
  - Recovering F and then evaluating the law.
  - The ZZ error map.
  - Reactions and contact pressures as the most accurate forces.
  - Checking a picture against the force through a cross-section.
- **Prerequisites.** `tissue/deformation.md`, `tissue/stored-energy.md`, `tissue/volume.md`, `tissue/fibres.md`, `tissue/elements.md`.
- **Sources.** `zienkiewicz-zhu-1987`, `zienkiewicz-zhu-1992a`, `zienkiewicz-zhu-1992b`, `barlow1976`, `sani1981`, `holzapfel2000`, `bonet-wood-2008`, `korner1984-imp`.
  - The Zienkiewicz–Zhu and Barlow papers are registered only to their records and must be read before the chapter is written.
- **Laboratories.**
  - `stress-recovery`:
    - a body with a notch or a bound end, showing raw sample-point stress, cell pressure with its checkerboard, nodal averages, patch recovery and the ZZ map, under refinement and κ/μ from 10 to 2,000;
    - it shows that averaging removes the checkerboard, that the error map points where refinement is needed, and that the force through a cut matches either way;
    - size: 2-D up to 64 × 64 cells, or 3-D 8 × 8 × 16.
  - `which-stress`:
    - a fibre-reinforced block, active or passive, under a plate, switching between fibre stress, pressure, principal stresses and von Mises;
    - it shows that von Mises misses the pressure and the fibre;
    - size: 6 × 6 × 12 bricks.
- **Lean.**
  - L19: P Fᵀ is symmetric for the model's neo-Hookean and fibre terms.
  - L20: λ_min(σ) ≤ a·σa ≤ λ_max(σ) for unit a.
  - L21: σ_vm(σ + pI) = σ_vm(σ).
  - L22: the volume-weighted nodal average of (−1)^{i+j+k} is zero at every interior node.
  - L23: a least-squares patch fit with a basis containing the linear polynomials reproduces a linear field exactly, given enough independent points.
- **Tested, not proved.** The accuracy of recovered stress against refinement and against measurement; behaviour in cut cells.

**C18. Bricks of two sizes** (`accuracy/refinement.md`).

- **Principle.**
  - Local refinement.
  - A small brick's corner on a big brick's face must follow that face: a tie, like the outer-node ties.
  - 2:1 balance.
  - Refine where it pays: thinness, attachments, contact, the error map. Not "the surface", because 60 % of cubes are cut at 8 mm.
- **Prerequisites.** `tissue/bodies-from-surfaces.md` (outer nodes tied), `solving/linear-systems.md`, C17.
- **Sources.** `badia2021-unfitted-nonlinear`, `badia2018-aggregated-unfitted`, `zienkiewicz-zhu-1992b`.
- **Laboratory `octree-bar`.**
  - The reader refines a clamped bar with a thin neck by one or two levels near the neck, against uniform refinement.
  - It shows most of the accuracy bought for a fraction of the unknowns, with the ties drawn as arrows.
  - Size: up to 2,000 bricks.
- **Lean.**
  - L6: with mid-edge nodes tied to the average of the edge's two nodes, and mid-face nodes to the average of the face's four, the fine interpolation on each sub-face equals the coarse face's restricted to it. Fields are continuous across a 2:1 face, and affine fields are exact on both sides.
- **Tested, not proved.** Accuracy and cost on the arm.

**C19. Bricks that can curve** (`accuracy/higher-order.md`). It merges R12a with R12d's "Smooth elements".

- **Principle.**
  - Quadratic (27-node) bricks: weights that are products of quadratic edge weights.
  - Why they bend without the trilinear shortfall.
  - Why the pressure must then vary linearly within a brick (Q2/P1, inf–sup).
  - The cost per brick.
  - Splines as elements: partition of unity, local support, continuity, and F-bar for near-incompressibility.
  - The finite cell idea: higher order on the present lattice.
- **Prerequisites.** `tissue/elements.md`, `tissue/volume.md`, C16.
- **Sources.** `longva2020-embedded-ho`, `heidlauf2013`, `almonacid2024`, `parvizian2007`, `schillinger2012-fcm-large`, `schillinger2015`, `hughes2005`, `elguedj2008`, `desouzaneto1996-fbar`.
- **Laboratory `locking-bar`.**
  - The reader bends a nearly incompressible, fibre-reinforced bar on a chosen element: trilinear without or with mean dilatation, 27-node with linear pressure, or a quadratic B-spline with F-bar. They vary κ/μ from 10 to 10⁵ and the number of elements across. C20 adds tetrahedra.
  - It shows volume locking and its cure, the shear stiffening of thin trilinear bricks, and that elements across a feature, not cell size, govern bending.
  - Size: up to 1,000 degrees of freedom, or 3,000 tetrahedra a case.
- **Lean.**
  - L1, for the 27-node weights: partition of unity and affine reproduction.
  - L25: Cox–de Boor basis functions on a clamped knot vector are non-negative, sum to 1 and have support on p + 1 spans, so a spline lies in the convex hull of its control points.
  - L4: θ = Σ w_g J_g with w_g ≥ 0 and Σ w_g = 1, so min J_g ≤ θ ≤ max J_g. θ = 1 does not imply J_g = 1, shown by a two-point counterexample.
  - L5: on an n × m × k block clamped on one face, the ratio of conditions to free coordinates tends to 8/3 with conditions at each sample point and to 1/3 with one per brick.
  - L4 and L5 belong with the existing `tissue/elements.md` too, and can be cited from there.
- **Tested, not proved.** Inf–sup stability, which Q1/P0 lacks; per-unknown advantage at κ/μ = 2,000 with active fibres; fibre locking in tendon cells.

**C20. Other ways to cut a body** (`accuracy/other-methods.md`).

- **Principle.** What each family trades:
  - tetrahedra: why the four-cornered one locks, and how nodal averaging, F-bar or ten nodes cure it;
  - conforming hexahedra: why they are hard to make;
  - meshless and particle methods, and **why this book rejects them for the reference model**: special treatment for near-incompressibility, poor boundary stress, no validated muscle precedent;
  - reduced and coarsened models: error not bounded in advance.
- **Prerequisites.** `tissue/elements.md`, `tissue/volume.md`, C19.
- **Sources.** `schneider2022-tet-hex`, `tadepalli2011`, `gee2009-ut4`, `bonet-burton-1998`, `thoutireddy2002`, `irving2007`, `artisynth-manual-incompressibility`, `blemker-delp-2005`, `teran2003-fvm`, `patterson2012-lattice`, `belytschko1994-efg`, `chen2000-rkpm`, `sulsky1994`, `silling2000`, `chen2018-coarsening`, `hu2020`, `labelle2007`.
- **Laboratory.** `locking-bar` with its tetrahedral modes (R12a's `tet-lock`): 4-node, nodally averaged and 10-node tetrahedra.
- **Lean.** None beyond C19's.
- **Tested, not proved.** Every efficiency ranking for the nonlinear muscle problem.

### Shapes from numbers (new part)

**C21. A muscle from a few numbers** (`shapes/swept-sections.md`).

- **Principle.**
  - A shape as a centre line, a frame and a section at each length.
  - A section as a Fourier series, and what each harmonic does.
  - The volume of a swept section is the integral of its area when the centroid lies on the centre line.
  - How many numbers a muscle needs: 110–240 for 0.65–0.69 mm RMS on the fusiform muscles.
  - Why brachialis, crescent-shaped, is not a tube.
- **Prerequisites.** `tissue/bodies-from-surfaces.md`, `math/integrals.md`, `math/vectors.md`.
- **Sources.** `ngthowhing2002`, `blemker-delp-2005`, `zhou2005`, `gilles2010`, `aigner2009`, `martin2009`, `holzbaur2007vol`, `vidt2012`.
- **Laboratory `section-fit`.**
  - The reader chooses a muscle, the number of harmonics K (0–12) and control points along the length.
  - It shows the fitted surface over the atlas, colour-mapped by error, with non-star-shaped sections highlighted, and the swept volume against the mesh volume.
  - Size: about 70 sections × 72 rays, at most 24 unknowns, under 10 ms.
- **Lean.**
  - L27: for r(θ) = a₀ + Σ(aₖ cos kθ + bₖ sin kθ) > 0, the area is π a₀² + (π/2) Σ(aₖ² + bₖ²).
  - L28: Cavalieri's V = ∫A(s) ds for a straight axis. The curved case with a rotation-minimising frame and centroid on the centre line is harder, and is to be attempted only after the straight case.
- **Tested, not proved.** Fits to the atlas or a real arm.

**C22. Coordinates that live in the muscle** (`shapes/muscle-coordinates.md`).

- **Principle.**
  - A parametrisation is a map from a cube to the muscle, whose Jacobian must stay positive.
  - Fibres as a template pushed forward by that map.
  - An internal tendon as a sheet in parameter space.
  - The contrast with the Laplacian potential, which cannot make pennation about an internal sheet.
- **Prerequisites.** `tissue/deformation.md` (push-forward), `tissue/fibres.md`, `tissue/bodies-from-surfaces.md` (Laplacian fibres), C21.
- **Sources.** `blemker-delp-2005`, `ngthowhing2002`, `choi2013-laplacian-fascicles`, `bayer2012`, `inouye2015`, `bolsterlee2018`, `herbert1995`.
- **Laboratory `fibre-template`.**
  - The reader picks a template (parallel, pennate, curved, fanned) and a shape (straight tube, bent tube, block), and compares it with the existing `fibre-field` laboratory.
  - It shows the angle between template and Laplacian fibres, and pennation about a sheet.
  - Size: a few thousand sample points.
- **Lean.**
  - L29: if det ∇ϕ > 0 and t is a unit field, then ∇ϕ t ≠ 0, so the normalised fibre field is defined; a template tangent to a lateral face stays tangent to its image.
  - L30: the discrete maximum principle for a graph Laplacian with non-negative weights. The book's trilinear discretisation is not of that kind, which the chapter must say.
- **Tested, not proved.** Fibre fields against digitised or DTI architecture.

**C23. Meshes that follow the muscle** (`shapes/conforming-meshes.md`).

- **Principle.**
  - Conforming hexahedra from a parametrisation.
  - The O-grid, and why the "shrink to the axis" map is singular.
  - Element counts against the lattice: about 700 against 1,413 for the long head.
  - The mesh is judged by its Jacobian.
- **Prerequisites.** `tissue/elements.md`, `tissue/volume.md`, C22.
- **Sources.** `blemker-delp-2005`, `aigner2009`, `zhou2005`, `boss2012`, `avci-rohrle-2024`.
- **Laboratory `muscle-o-grid`.**
  - The reader generates a hexahedral mesh from a swept muscle with chosen counts around and along.
  - It shows the Jacobian quality and the singular axis avoided.
  - Size: a mesh only, no solve.
- **Lean.**
  - L26: if every Bernstein coefficient of a polynomial patch's Jacobian determinant is positive, the Jacobian is positive everywhere on it. Corner positivity of a trilinear brick is not sufficient, and the chapter states a counterexample.
- **Tested, not proved.** Mesher robustness on real shapes.

### The arm

**C24. One muscle, many people** (`arm/shape-variation.md`).

- **Principle.**
  - Personalisation by named parameters (length, volume, footprints) and by shape modes (principal components).
  - What data exists for each: volumes by sex; no shape model of an arm muscle.
  - The template-fitting error ladder (24.7 → 5.5 → 3.8 → 1.6 mm) as the honest limit without images.
- **Prerequisites.** `arm/scaling.md`, `skeleton/scaling.md`, C21.
- **Sources.** `gilles2010`, `lindemann2025`, `binghouth2022`, `binghouth2025`, `fukuda2024`, `holzbaur2007vol`, `vidt2012`, `akagi2010`.
- **Laboratory.** None proposed. The existing `fit-to-person` laboratory can take a volume target.
- **Lean.** None proposed.
- **Tested, not proved.** Every comparison with a real person.

### The Lean statements in one list

All 30 statements are finite-dimensional algebra, inequalities or definitional facts provable with Mathlib. None is about convergence, stability of the discrete nonlinear problem, or agreement with data. Those are tested.

| # | Statement | Chapter | Note |
|---|---|---|---|
| L1 | Trilinear (and 27-node) weights: partition of unity; affine reproduction | S1, C19 | foundation for L2, L3, L7 |
| L2 | Embedded point: carriers' forces sum to its force; moments balance | C8 | already tested in code |
| L3 | Cut-cube body force sums to the weight | C1 | |
| L4 | Mean volume ratio is a weighted mean; θ = 1 ⇏ J_g = 1 | C19 | also for `tissue/elements.md` |
| L5 | Constraint counting tends to 8/3 and 1/3 | C19 | proves the claim in `tissue/elements.md` that refining "helps only a little" |
| L6 | Hanging-node ties keep fields conforming | C18 | |
| L7 | Duplication preserves affine motion and mass | S1 | |
| L8 | Richardson algebra for the order p | C16 | |
| L9 | Penalty energy C¹; tie energy PSD with translation null space | C8 | |
| L10 | IPC barrier: blows up at 0, C² clamp, convex and decreasing | C9 | |
| L11 | Safe line search keeps the distance positive | C9 | conditional on a certified time of impact |
| L12 | Incompressible plane stress, λ₃ = 1/(λ₁λ₂) | C10 | |
| L13 | Discrete Laplace law on an N-gon | C10 | the sleeve laboratory's check |
| L14 | Beam-theory recovery integrates back to N and M | C13 | |
| L15 | Flat segment-integration patch test | C7 | |
| L16 | Inertia shift makes the stiffness positive definite | C2 | |
| L17 | Stationary incremental potential = backward Euler | C4 | |
| L18 | Backward Euler amplitude < 1; trapezoidal modulus 1 | C4 | complements `TimeStepping.lean` |
| L19 | P Fᵀ symmetric for the model's laws | C17 | specific forms, not general objectivity |
| L20 | Fibre stress between the principal stresses | C17 | Rayleigh quotient |
| L21 | von Mises ignores pressure | C17 | |
| L22 | Nodal averaging annihilates the checkerboard | C17 | |
| L23 | Patch recovery reproduces linear fields | C17 | |
| L24 | Amdahl's bound 1/s | S2 or C3 | optional, low value |
| L25 | B-spline basis: non-negative, partition of unity, local support, convex hull | C19 | |
| L26 | Positive Bernstein coefficients ⇒ positive Jacobian | C23 | with a stated counterexample for corners |
| L27 | Fourier section area | C21 | |
| L28 | Swept volume (straight axis; curved case harder) | C21 | |
| L29 | Push-forward fibre field well defined and tangent | C22 | |
| L30 | Discrete maximum principle for an M-matrix Laplacian | C22 | covers only the M-matrix variant |

**What must be tested, not proved**, gathered from the four reports:

- convergence rates and error per unknown for the nonlinear, nearly incompressible, contact-coupled problem;
- inf–sup stability, or the practical absence of locking;
- cut-cell quadrature on atlas geometry;
- that duplication, remeshing or refinement fix the faults they target;
- Newton iteration counts, and whether the balances are minima;
- convergence of contact and of lagged friction;
- shear-locking factors;
- the Saint-Venant length in real tendons;
- multigrid rates;
- recovered stress against refinement and measurement;
- every cost figure and every comparison with data.

## (d) Questions for the owner

Gathered from the four reports and grouped, with duplicates removed. R12b §5 asked four questions explicitly. The others come from the decisions the reports leave open: R12a §7, R12c §2.4 and §3, R12d §4 and §7.

### A. Run time and resolution

**A1. How long may the reference 2 kg curl take?** (R12a §7, R12c §1.4)

- Options:
  - (i) about 16–30 min: 8 mm with the fixes of roadmap steps 4–7;
  - (ii) 30–70 min: plus local refinement;
  - (iii) 4–8 h: uniform 4 mm.
- **Recommendation:** (ii) as the reference. Uniform 4 mm only for static checks in the convergence study.
- Real time is not required, but a curl that takes hours makes every round slow.

**A2. Build a mixed-pressure multigrid solver for cells of 5 mm or finer?** (R12c rank 5)

- Options: now; only if the convergence study shows it is needed; never.
- **Recommendation:** only if the study shows it. It buys nothing at 8 mm.

**A3. Use the GPU, and tie the simulator to NVIDIA (CUDA)?** (R12c §2.4)

- Options: CUDA kernels; wgpu with 32-bit arithmetic inside a preconditioner only; no GPU.
- **Recommendation:** no GPU until an iterative solver exists. Then wgpu inside the preconditioner, avoiding CUDA lock-in. The GPU's 64-bit rate gives no gain.

### B. Tendons and sheets

**B1. Are stresses wanted inside the tendons, near the bone, or are force and line of action enough?** (R12b Q1)

- Options: volumetric tendons (about 5,000 unknowns for the distal biceps); rods (a hundredth of the cost).
- **Recommendation:** volumetric for the distal biceps and triceps tendons and the common origins, since the owner wants stress in every tissue. Rods stay in the 1-D layer and serve as a check.

**B2. Build the fascia and bicipital aponeurosis as membranes, a new element type, or first as thin solid sheets like the capsule?** (R12b Q2)

- Options: a membrane element; thin bricks of the capsule's kind.
- **Recommendation:** the membrane element. A 0.7 mm brick on 8 mm cells is about 30 times too stiff in bending, 2.5 times the belly beneath it. The capsule may stay as it is.

### C. Interfaces

**C1. Is a stated barrier gap d̂ (IPC) acceptable anywhere in the model?** (R12b Q3)

- Options: nowhere; only for skin against the outside and other pairs that open and close; everywhere.
- **Recommendation:** only skin against the outside and opening pairs, off by default, with d̂ stated like the penalty's overlap.

**C2. With no measured friction or shear stiffness between human muscles, is running each result twice, frictionless and bonded, acceptable as the way to report that uncertainty?** (R12b Q4)

- Options: two bounding runs for every result; only for headline results; one assumed value.
- **Recommendation:** bounding runs for headline results (the acceptance claims and the tendon lever arms). A stated sensitivity elsewhere. It doubles their cost.

### D. Physics and accuracy rules

**D1. Give the soft tissue its own weight, taking its mass off the rigid segments?** (R12c §3)

- Options: yes; no; only once fat is added.
- **Recommendation:** yes, now. It costs nothing per iteration, changes joint moments by under 1 %, and must come before fat.

**D2. When should the tissue get inertia, and may a mass term be used to help Newton?** (R12c §3.4–3.5, rank 1)

- Options:
  - only for fast motions and jiggle, later;
  - now, as a mass term, which makes the model dynamic and so changes the physics;
  - never.
- **Recommendation:** not for the curl. Try a numerical shift first, which leaves the answer unchanged. Add true inertia, with a non-dissipative integrator, when fast motions are wanted.

**D3. May an answer change within a stated error tolerance?** (R12c ranks 3–4)

- This covers adaptive time steps, and semismooth contact replacing augmentation.
- Options: yes, with the tolerance stated per claim; no, bit-for-bit only.
- **Recommendation:** yes, with each claim's tolerance stated. The 10 mN balance test stays.

### E. Stress display

**E1. Which stresses should the display show?** (R12a §6, R12c §4.1)

- Options: von Mises; fibre stress (active and passive), pressure, along-fibre shear and principal stresses; all of them.
- **Recommendation:** the physiological measures. Use von Mises only as a deviatoric magnitude. Show raw cell values beside recovered ones, so that smoothing is not mistaken for data.

### F. Geometry and data

**F1. Keep the atlas's muscle volumes, or set measured volumes?** (R12d §1)

- The atlas brachialis is 76.7 cm³ against 143.7 (young) and 96.7 (older) cm³ measured. The atlas brachioradialis is above its means.
- Options: keep the atlas; a data variant set to cohort means by sex.
- **Recommendation:** under the best-informed-composite policy, adopt the data variant as the composite target once the parametric track (step 15) can produce it. Keep the atlas run as the A/B comparison. Record the cohort metadata; do not personalise yet.

**F2. Pursue parametric muscles, or remeshing only?** (R12d §7)

- Options: remeshing only; parametric surfaces and hexahedra as a parallel track; full isogeometric analysis.
- **Recommendation:** remesh now (step 4). Run the parametric track after the convergence reference exists (step 15). Defer isogeometric analysis.

**F3. Data the owner must fetch or request.** (R12d §4, R10b)

- `kobayashi2026` cross-sections are CC BY but blocked to the fetchers. NICT's 88-man arm MRI set (`fukuda2024`) is on request.
- **Recommendation:** download `kobayashi2026` manually into `/home/jeremy/Downloads/medical kenoma` now, since it is the main validation for step 15. Request the NICT data only when personalisation begins.

**F4. May external tools serve as offline references?** (R12a §8, R12d §5.2)

- fTetWild (MPL-2.0) for meshing; an external finite element solver, for example FEBio, as an oracle for the Tet10 reference.
- **Recommendation:** yes, offline only and never linked. Commit their outputs only if the tool's licence allows. FEBio's licence was not checked in R12 and must be before use. TetGen (AGPL-3.0) is not to be linked.

## Owner decisions after this synthesis (2026-11-17)

- Shapes built from published measurements are the project's own. A remesh of the atlas stays under CC BY; a new object built with the atlas as one reference among other data is original.
- Started at once, each technique as a toggle (off by default unless bit-exact): the cheapest speed-ups (roadmap steps 1, 3, 11; round P3), a Rust multigrid solver (step 16, brought forward; P4), tissue inertia with gravity and a non-damping time stepper (steps 8 and 17, brought forward; P5), and stress recovery and display (step 2; P6). The owner: "Ignoring inertia may be fine for the curl, but it will fail on faster movements."
- Open questions in section (d) that these decisions do not settle remain open.
- Owner, 2026-11-17: "i agree with your recomendations for 1-8". Decided:
  1. curls of about 30–70 min with local refinement are acceptable; multigrid as studied, no GPU yet;
  2. volumetric tendons and a new membrane element for fascia, septa and aponeuroses;
  3. frictionless and bonded runs bracket results where no inter-muscle friction data exist;
  4. the barrier (IPC) gap only for skin against outside objects;
  5. parametric shapes target measured volumes and cross-sections first, the atlas-shaped version kept for comparison;
  6. remesh the atlas now, parametric muscles later;
  7. an external solver (e.g. FEBio, licence to be checked) may be used offline as a reference only, never linked or shipped;
  8. stress display: fibre stress, pressure and principal stresses, raw values beside recovered ones, von Mises only as a labelled extra.
- Owner, 2026-11-17: `kneifl2023-darus` is not an original source: it is a simulated dataset (forward-simulation results on a geometry modelled after the Visible Human Male). It may be used to compare simulations, not as anatomical data. Not downloaded (size), nor TotalSegmentator MRI.
