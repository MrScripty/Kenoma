# R12a: how to discretise the soft-tissue volumes

Research round R12a, 2026-11-17. This round compares ways of cutting a nearly incompressible, fibre-reinforced, large-deformation soft tissue into unknowns: skeletal muscle first, then fat, cartilage and ligament. It asks what Kenoma should use for muscle bellies. The owner's concern is cost: "an 8x cell increase (4 mm) looks too costly". The question is whether some method resolves features under 8 mm without paying for that.

Three problems seen in runs prompted the round:

- features smaller than a cell (the groove of the biceps short head around the long head) move rigidly;
- bodies fold near broad origins;
- contact leaves gaps between sparse vertices.

This round reads and computes. It builds nothing. No code, book chapter, registry, plan, issue or ledger was changed, and no cargo was run.

**How to read the labels.** These follow `r10a-connective-tissue.md`.

- `full`: the methods and the parts the numbers come from were read. "Full (summarised)" means the full text was read through a fetch tool that summarised it; its quoted numbers were checked against the tool's table, but not against the PDF by eye.
- `abstract`: only the abstract, a landing page or a search summary was read. Its numbers are leads, not inputs.
- `not read`: the work is cited only to name a method. Nothing about its results is claimed.
- **Computed here**: this round's own arithmetic, in `r12a/scripts/costs.py` in the session scratch directory (output `r12a/costs.out`). It uses the atlas volumes and areas and the cube counts in `models/arm/tissue-report.md`, and the time shares in `reports/p1-solver-performance.md` (P2.3).
- **(est.)**: an estimate made here, with its assumptions stated.
- **(judgement)**: a reading of the evidence that no single source states.

Proposed registry ids are in the Sources table (section 10). Ids already in the registry are used as they are.

## Summary

1. **A 4 mm lattice costs about 5.6 times the cells, not 8, but 6–15 times the time** (computed here; est.).
   - The nine bodies are mostly surface. A fit of cell count to volume and area, N(h) = V/h³ + 0.855·A/h², reproduces the measured 3,399 cubes at 8 mm (predicted 3,394).
   - It predicts 19,000 cubes at 4 mm (×5.6) and 6,800 at 6 mm (×2.0).
   - The time grows faster than the cells because the sparse factorisation grows faster than linearly with the unknowns. Element work is about 55 % of a step today, contact 25 % and factorisation 20 % (P2.3). A uniform 4 mm step then costs 6–10 times today's. With 1–1.5 times as many Newton iterations, the whole 16-minute curl would take about 1.6–4 h (est.).
2. **Three of the four observed problems are not cell-size problems, and each has a fix that costs almost nothing in unknowns** (judgement, with precedents).
   - **The groove is a topology error of the embedding.** Teran et al. 2005 met exactly this case: "the concavity between the two heads of the bicep". They fixed it by duplicating each coarse element once for each disconnected piece of material inside it (`teran2005`, section VI, full). Nesme et al. 2009 do the same on hexahedral grids (`nesme2009-composite`, section 4.3, full). The duplicates add unknowns only where a cell holds two pieces.
   - **The contact gaps belong to the contact sampling, not to the volume.** Points are checked at the atlas's uneven vertices (R12d). A resampled contact surface, or segment-to-segment contact, closes the gaps at any cell size.
   - **Folding near broad origins** is partly the binding: every corner of a cell that holds an attachment vertex is bound, so binding spreads up to one cell beyond the footprint. Binding by embedded surface points instead of cell corners removes that. Folding is also partly a lack of bending resolution in thin parts. That part does need more unknowns, locally.
3. **Locking is already handled; bending resolution is not** (computed in the book; sources).
   - Kenoma's bricks charge the volume energy once per brick on the mean volume ratio. This is the mean-dilatation, Q1/P0 idea (`nagtegaal1974`, `simo1985`).
   - In the book's laboratory, a bar bends to 26 % of beam theory with the volume taken at each sample point. With one volume ratio per brick it bends to 94.5 %, and with bricks half the size to 97 % (`book/src/tissue/elements.md`).
   - The remaining stiffness is the trilinear brick's poor bending when few cells span a part. At 8 mm the bellies are 1.5–4.2 cells across (computed here). Pronator teres (12 mm) and ECRL (14 mm) are under two cells, and tendons are under one.
4. **Higher-order elements give the most accuracy per unknown, but they do not make a step cheaper at the same cell size** (sources; est.).
   - Embedded (finite-cell) 20-node hexahedra matched embedded 8-node hexahedra with 11,572 nodes against 121,692 (10.5× fewer) and ran 8.1× faster per step, at equal surface error in a large twist with ν = 0.48. Conforming linear tetrahedra needed 320,000 nodes and 157× the Hex20 step time; conforming Tet10 needed 31,805 nodes and 1.6× (`longva2020-embedded-ho`, Table 1, full).
   - Quadratic tetrahedra were "generally more efficient than P1, Q1, Q2" across thousands of meshes and five elliptic problems; in beam bending they were about 4× faster than trilinear hexahedra for a given error (`schneider2022-tet-hex`, sections 4.3 and 6, full).
   - But a 27-node brick on 8 mm cells has about as many nodes as an 8-node brick on 4 mm cells. Its element work per unit volume is 0.4–7× as much (computed here). The saving comes only if larger cells can be used for the same accuracy, or if the accuracy at 8 mm is worth having.
5. **Conforming meshes are the accuracy reference, not the production path** (judgement).
   - Quadratic tetrahedra with a mixed pressure resolve the groove and the surface exactly and can be meshed automatically from bad surfaces (fTetWild, `hu2020`). But every muscle then needs a new element, a pressure field, re-meshing whenever the geometry changes, and attachments carried through the mesher.
   - Conforming hexahedra need manual or template meshing: Blemker & Delp 2005 mapped a cube template per muscle in TrueGrid (`blemker-delp-2005`, full).
   - Linear tetrahedra lock and give noisy stress. In a heel-pad model, hybrid linear tets overestimated peak pressure by 49 % against hybrid hexahedra (647 against 434 kPa). Quadratic tets (C3D10I) came within 7.5 % at 4.8× the wall time (`tadepalli2011`, full, summarised).
6. **Meshless, particle and reduced-order methods are not suited to the reference model** (judgement).
   - EFG, SPH, MPM and peridynamics each need special treatment for near-incompressibility, and stresses near boundaries are poor. No precedent was found of any of them predicting muscle forces or stresses against data.
   - Reduced-order and coarsened models are approximations whose error is not bounded in advance. Numerical coarsening is the closest to what the owner asks: a coarse model with shape functions built from a fine one. It matched fine simulations with 8× fewer elements (`chen2018-coarsening`, full). Its bases are built at rest and degrade with "very large and highly nonlinear deformation" (its section 4.4). It is a research lead, not a choice.
7. **Recommendation for muscle bellies** (judgement; section 8). Keep the embedded trilinear lattice with mean dilatation, and add in order:
   1. topology-preserving duplication of cut cells;
   2. a resampled contact and attachment surface, with binding by surface points;
   3. fibres sampled per Gauss point from a finer potential;
   4. a convergence study at 8, 6, 5 and 4 mm plus a conforming quadratic-tetrahedron reference on two muscles, to measure which errors matter;
   5. then local octree refinement to 4 mm where the study says, for 1.8–3.4× a step (est.), not 6–10×;
   6. quadratic (27-node, linear-pressure) embedded bricks, as a single-muscle prototype for stress visualisation. Adopt them only if the study shows smooth-field error dominates.

## 1. What Kenoma does now, and where the cells go

**The discretisation** (`book/src/tissue/elements.md`, `bodies-from-surfaces.md`, `crates/biomech/src/tissue/`):

- An axis-aligned lattice of trilinear 8-node cubes, 8 mm in production, laid over each atlas surface.
- Each Gauss point is weighted by the tissue in its eighth of the cube (`Lattice::material_shares`), never less than 0.02 of the cube.
- The volume energy is charged once per cube on its mean volume ratio θ. This is mean dilatation, or Q1/P0 with the pressure eliminated by a penalty.
- The outer nodes of cut cubes are tied to whole cubes beside them (the aggregated unfitted FEM, `badia2018-aggregated-unfitted`).
- The surface rides in the cubes.
- One fibre direction per cube comes from the gradient of a Laplace potential; cut cubes are averaged over 27 neighbours.
- Contact is checked at surface vertices and triangle centres.

This is, nearly point for point, the "lattice deformer" of Patterson, Mitchell & Sifakis 2012 (`patterson2012-lattice`, full for sections 2–3 and 6):

- trilinear lattice cells;
- a volume constraint averaged per cell, "in order to mitigate locking";
- cut-cell quadrature matched to the tissue's moments;
- muscles as "sub-voxel features".

They added a per-cell pressure unknown (a mixed formulation) to avoid "problematic conditioning even at the incompressible limit" (section 2.1). They ran a whole human body at a 10 mm grid (about 101,000 voxels) and at 20 mm (13,500). Kenoma's 8 mm is finer than that graphics precedent. Its bulk-to-shear ratio, about 2,000 (`blemker2005`), is far higher than the ratios graphics work tolerates: Teran et al. 2005 used K = 60 kPa against a Mooney–Rivlin c₁ of 30 kPa (`teran2005`, section V).

**Cells per body** (computed here). Fitting N(h) = V/h³ + c·A/h² to the biceps long head on 5 mm cubes (1,413 cubes, 95.5 cm³, 189.8 cm²) gives c = 0.855. Over the nine bodies (690 cm³, 1,532 cm²):

| Cube edge | 12 mm | 10 mm | 8 mm | 6 mm | 5 mm | 4 mm | 3 mm | 2 mm |
|---|---|---|---|---|---|---|---|---|
| Cubes (predicted) | 1,309 | 2,000 | 3,394 (3,399 measured) | 6,833 | 10,759 | 18,967 | 40,107 | 118,987 |
| Ratio to 8 mm | 0.39 | 0.59 | 1 | 2.0 | 3.2 | 5.6 | 11.8 | 35 |
| Share of cubes wholly inside | 0.31 | 0.34 | 0.40 | 0.47 | 0.51 | 0.57 | 0.64 | 0.72 |

At 8 mm most cubes are cut. The code's own measure agrees: "82 % of brachialis's muscle volume lies in cut cubes" (`tissue_arm.rs`, step 7). Refining only the surface layer therefore saves little for these slender bodies (section 5.4).

**Cells across each belly** (computed here; diameter of a circle with the mean belly area of `tissue-report.md`):

| Body | Biceps long | Biceps short | Brachialis | Brachioradialis | Pronator teres | ECRL | Triceps long | Triceps lateral | Triceps medial |
|---|---|---|---|---|---|---|---|---|---|
| Equivalent diameter, mm | 25.2 | 24.0 | 29.1 | 21.8 | 11.9 | 14.2 | 27.4 | 33.5 | 25.4 |
| Cubes across at 8 mm | 3.1 | 3.0 | 3.6 | 2.7 | 1.5 | 1.8 | 3.4 | 4.2 | 3.2 |
| Cubes across at 4 mm | 6.3 | 6.0 | 7.3 | 5.5 | 3.0 | 3.6 | 6.9 | 8.4 | 6.3 |

Triceps medial is a sheet "about 8 mm" thick where it lies on the humerus (`tissue_arm.rs`, contact settings): one cube through its thickness. A body one trilinear cell thick can stretch and shear but can hardly bend **(judgement, consistent with the book's bending laboratory)**.

**The project's own evidence that 8 mm is not converged.** With the outer nodes tied, fully active bodies pulled 0.78–1.09 of their line muscles on 8 mm cubes. Brachialis at 12° pulled 0.87 on 6 mm cubes and 0.88 on 5 mm (`tissue_arm.rs`, step 8; `tests/tissue_muscles.rs`). The change from 6 to 5 mm is small, but no study has followed one quantity down to 4 mm or against a conforming reference.

**Where the time goes** (P2.3, release, 8 threads, the curl's first 12 steps). Treated here as shares of a step (est.):

- element work: bricks, positive stiffness and the reduction to the unknowns, about 55 %;
- contact terms and readings, about 25 %;
- symbolic analysis and factorisation, about 20 %.

The factorisation and analysis run on one thread, which is why gains stop near 8 threads (P2.6).

## 2. Volumetric locking, and how it stiffens bending

**What it is.** A nearly incompressible material asks each element to keep its volume. A low-order element has too few ways to deform while keeping its volume at every sample point, so it refuses to deform ("locks"). The book's chapter `elements.md` explains this and counts it for its bar: 324 free coordinates against 384 sample-point conditions.

**Evidence that it stiffens bending:**

| Evidence | What was bent | Result | Read |
|---|---|---|---|
| Book laboratory `brick-bending` | Rubber bar 60 × 10 × 10 mm, κ/μ = 1000, 48 bricks | Volume at every Gauss point: 0.262 of beam theory. Mean volume ratio per brick: 0.945. Half-size bricks: 0.44 and 0.97. Mean-dilatation bricks reach 0.959, 0.946 and 0.945 at κ/μ = 10, 100, 1000; full-integration bricks fall to 0.743, 0.506 and 0.262 | the project's own computation |
| `schneider2022-tet-hex` §4.7 | 2D square at ν → 0.9999 (2D) | Q1 gives "a symmetric and smooth (but incorrect) result", linear triangles "an unstable output", quadratic elements agree with a stable mixed method | full |
| `schneider2022-tet-hex` §4.3 | Transversally loaded beam, ν = 0.3 | At equal error, P2 tetrahedra about 4× faster than Q1 hexahedra; Q1 outperforms P1 | full |
| `tadepalli2011` | Heel pad, Ogden, ν = 0.5, frictional contact | Hybrid linear tets (C3D4H): peak pressure 647 kPa against 434 kPa for hybrid hexahedra (C3D8H); fields "noisy and mesh dependent". At ν = 0.45 the linear tets' peak shear fell to 18 kPa against 183 kPa | full (summarised) |
| `longva2023-pitfalls` (registered) | Swinging beam, ν = 0.40 | Projected Newton needs more iterations as resolution grows | full |
| `artisynth-manual-incompressibility` | Hard element constraints on tetrahedra | About 5n constraints against 3n coordinates, "and hence locking"; nodal constraints leave 2n free | full (summarised) |

**Two kinds of excess stiffness remain after mean dilatation** (judgement; textbook knowledge, `bower-solids` §8.6):

- **Shear (parasitic) stiffness in bending.** A trilinear brick cannot curve its edges. In bending it shears, and the shear costs energy. This is the 5.5 % shortfall in the book's bar, which falls to 3 % at half the size. It does not depend on κ. Enhanced assumed strains (incompatible modes) cure it for distorted and coarse bricks (`wilson1973`, `simo-rifai-1990`), as do quadratic elements.
- **Anisotropic ("fibre") locking.** When fibres are much stiffer than the matrix, as in tendon or aponeurosis, near-inextensibility along an oblique fibre is a second constraint that low-order elements cannot meet. "The presence of constraints ... associated to a possible fiber inextensibility ... lead to so called locking-phenomena" (`wriggers2016-inextensible`, abstract). Mixed fibre-stretch fields cure it (`wriggers2016-inextensible`; `schroder2016-ska`, `zdunek2016-five-field`, abstracts). Kenoma's tendon cubes carry fibres far stiffer than their matrix, running obliquely to the axis-aligned lattice, so this may show in the tendon regions. It has not been measured.

## 3. Formulations against near-incompressibility

| Formulation | Element | Extra unknowns | Stable? (inf–sup) | Used in | Notes |
|---|---|---|---|---|---|
| Mean dilatation / B-bar, Q1/P0 | 8-node brick | none (penalty) or 1 pressure per cell | No: admits checkerboard pressure modes; works in practice | Kenoma; NIKE3D-style hexahedra (`blemker2005` used NIKE3D); `patterson2012-lattice` (mixed) | `nagtegaal1974`, `simo1985`. `almonacid2024` §3.3: "the element Q1 × P0 × P0 does not exhibit locking though the theory is lacking" |
| Three-field u–p–J (Simo–Taylor–Pister) | 8-node brick | p and J per cell, condensed | Same as Q1/P0 | FEBio `three-field-solid`, with augmented Lagrangian for J = 1 | "recommended for ... (nearly-) incompressible materials using linear hexahedral and pentahedral elements" (`febio-three-field`) |
| Q2/P1 (Taylor–Hood type, discontinuous linear pressure) | 27-node brick | 4 per cell (P1) | Yes | Röhrle group ("triquadratic/trilinear Lagrange finite elements (Taylor-Hood elements)", `heidlauf2013` §3.1); Sprenger's quadratic Lagrange hexahedra (`sprenger2015thesis`); Wakeling–Nigam Q2–P1–P1 (`almonacid2024` §3.3); Badia et al. 2021 on octrees | The standard for accurate incompressible solids |
| F-bar | 8-node brick, or a tetrahedron patch | none | Locking-free; hourglass-free | `desouzaneto1996-fbar`; tetrahedra `desouzaneto2005-fbar-tet`; NURBS `elguedj2008` | Non-symmetric tangent |
| Enhanced assumed strain (EAS) / incompatible modes | 8-node brick | condensed per element | Locking-free | `simo-rifai-1990`, `simo-armero-1992` | Spurious hourglass modes in large compression (`wriggers-reese-1996`, abstract). Risky for shortening muscle **(judgement)** |
| Nodally averaged tetrahedra | 4-node tet | none | Needs stabilisation | FEBio `ut4-solid` (`gee2009-ut4`); `bonet-burton-1998`; `puso-solberg-2006`; muscles in `irving2007` | `gee2009-ut4`: classical linear tets "perform very poorly" near incompressibility; the uniform-strain tet "exhibits spurious modes" until stabilised on its isochoric part |
| Composite / quadratic tetrahedra with linear pressure or F | 10-node tet | 4 or 0 per tet | Yes for P2–P1 (continuous pressure); composite tet locking-free | `thoutireddy2002`; Abaqus C3D10H/C3D10I as used in `tadepalli2011` | The quadratic tetrahedron is the automatic-meshing choice |
| One-point quadrature with stabilisation | 8-node brick | none | Needs stabilisation | `mcadams2011-skinning` | Speed, not accuracy; corotational |

**What Kenoma has and lacks** (judgement):

- Its mean dilatation by penalty works. Cell-constant pressure is what an 8-node brick can carry.
- Patterson et al. found the penalty form ill-conditioned at κ/μ in the thousands and moved to a per-cell pressure unknown for that reason (`patterson2012-lattice` §2.1). Kenoma's 83 % fallback rate to the positive stiffness (P1) has other causes too, but it is worth knowing that a mixed form changes the conditioning. That is a question for R12's solver topic.
- For stress pictures, a cell-constant pressure on 8 mm cells, with possible checkerboarding, is the weakest part of the present scheme (section 6).

## 4. The muscle precedents and what they used

| Work | Tissue / scope | Discretisation | Incompressibility | Size, cost | Read |
|---|---|---|---|---|---|
| Teran, Blemker, Ng-Thow-Hing & Fedkiw 2003 (`teran2003-fvm`) | Biceps and triceps, Visible Human | Linear tetrahedra (Molino meshes), finite volume method. "In this case of constant strain tetrahedra, linear basis functions, etc., FVM and FEM are identical methods" (§4.2) | Quasi-incompressible U(J) penalty | — | full (§4, §8) |
| Teran, Sifakis, Blemker et al. 2005 (`teran2005`) | 30 upper-limb muscles | About 10 M high-resolution tetrahedra embedded in about 1 M BCC tetrahedra; elements duplicated per connected piece of material, for "the concavity between the two heads of the bicep" (§VI); fascia as links from embedded nodes | K = 60 kPa (muscle), only 2 × c₁ | 4 min a frame on one Xeon | full |
| Lee, Sifakis & Terzopoulos 2009 (`lee2009-upperbody`) | Whole upper body | "A total of 354,000 Body-Centered-Cubic (BCC) tetrahedra ... animate the detailed deformation of the embedded high-resolution surfaces of the skin and each of the muscles" (`terzopoulos2009-review`, §2) | — | — | the review read in full; the paper not read |
| Patterson, Mitchell & Sifakis 2012 (`patterson2012-lattice`) | Whole body, muscles as sub-voxel features | Trilinear lattice, 10 mm (101 k voxels) and 20 mm; second-order cut-cell quadrature | Mixed, per-cell pressure; volume averaged per cell | — | full (§2–3, 6) |
| McAdams et al. 2011 (`mcadams2011-skinning`) | Characters, flesh | Cubic lattice, one-point quadrature with stabilisation, multigrid | Corotational | 106,567 cells at 5.5 s a frame | registered |
| Blemker, Pinsky & Delp 2005 (`blemker2005`) | Biceps long head | About 20,000 linear hexahedra, NIKE3D | Uncoupled energy (Weiss et al. 1996), κ = 10 MPa | — | full |
| Blemker & Delp 2005 (`blemker-delp-2005`) | Psoas, iliacus, gluteals | Hexahedral meshes by mapping a cube template (TrueGrid), fibre templates mapped the same way | NIKE3D, quasi-incompressible | 5–10 CPU h a simulation | full |
| Röhrle and co-workers (`heidlauf2013`, `sprenger2015thesis`, `rohrle-pullan-2007`, `rohrle2008-bridging`) | Masseter, tibialis anterior, upper limb (biceps, triceps) | Quadratic Lagrange hexahedra (CMISS); Taylor–Hood triquadratic/trilinear on the test cube; 1D fibre meshes embedded in the 3D elements | Pressure as a Lagrange multiplier (incompressible) | Test cube with 400 fibres: 177,759 s on 1 core | `heidlauf2013` full (summarised, §3.1); Sprenger full (registered); others abstract |
| Avci & Röhrle 2024 (`avci-rohrle-2024`) | Five elbow muscles | Four-node tetrahedra, 52 k–272 k per muscle; mortar contact | (not stated in the registry note) | — | registered full |
| Wakeling, Nigam et al. (`almonacid2024`) | Muscle blocks, MRI-derived meshes | Q2–P1–P1 three-field on structured hexahedra (deal.II; the Flexodeal code needs a structured hex mesh without hanging nodes) | Three-field | — | full (§3.3) |
| Böl & Reese 2008 (`bol-reese-2008`) | Micromechanical muscle | FE; element type not established in this round | — | — | abstract |
| FEBio (`maas2012-febio`) | General biomechanics | Hex8 three-field; Tet4 UT4; Tet10 | Augmented Lagrangian on J | — | feature manual read |
| ArtiSynth (`artisynth-manual-incompressibility`) | Tongue, jaw, airway | Tet, hex, quadratic elements; embedded meshes | Hard or soft; per element or per node. Tet meshes: nodal ("avoid locking"); hex: per element | — | manual §6.7 (summarised) |
| Fan, Litven & Pai 2014 (`fan2014`) | Volumetric muscles in close contact | Eulerian-on-Lagrangian grid | Volume preservation | — | abstract |
| Lee, Yu, Park et al. 2018 (`lee2018-volumetric`) | Volumetric muscle actuators in control | (not read) | — | — | abstract |
| Modi et al. 2021 (`modi2021-emu`) | Muscle activation in "deformation space" | Per-element deformation gradients as unknowns, "no model reductions, or geometric coarsening" | — | — | abstract |
| Zhou & Lu 2005 (`zhou2005`) | Muscle as a trivariate NURBS solid | NURBS-based Galerkin, built from a 56-point NURBS surface | — | — | abstract and introduction |

What the precedents agree on (judgement):

- Biomechanics groups that report validated forces or strains (Blemker, Röhrle, Wakeling–Nigam) use **conforming hexahedra**, linear with mean dilatation or quadratic with a pressure field. They pay for it in hand-built or template meshes.
- Graphics groups simulating many muscles at once (Teran, Lee, Patterson, McAdams) use **embedded lattices** and accept low bulk moduli or coarse cells.
- The upper-limb continuum models of Röhrle's group moved from quadratic hexahedra (Sprenger 2015) to many linear tetrahedra (Avci 2024), presumably for meshing convenience. Their formulation against locking was not established in this round.

## 5. The methods compared

Each subsection covers the same six questions: accuracy against unknowns, convergence, incompressibility and fibres, curved surfaces and contact, recovering internal stress, and the cost of meshing.

### 5.1 Embedded (immersed, fictitious-domain) hexahedral lattices: the present method

- **Accuracy against unknowns.** The lattice is cheap per unknown: one stored rest shape, identical cells, a regular pattern. Geometry is represented to second order through the filled fractions. Volume error fell about fourfold per halving, below 0.05 (h/R)² in the book's tests. The deformation, however, is trilinear per cell. Anything narrower than a cell moves with that cell's eight corners.
- **Convergence.** With the domain integrated accurately, embedded trilinear elements reach the optimal O(h²) in L2. Voxel staircases do not: "the poorly approximated geometry for the FEM leads to a dramatically reduced convergence rate, whereas the FCM simulations attain optimal convergence rates O(h²) and O(h³)" for Hex8 and Hex20 (`longva2020-embedded-ho` §6.6, linear elastic hemisphere). Small cut cells harm conditioning, not accuracy, provided they are aggregated or preconditioned (`badia2018-aggregated-unfitted`; Longva's additive-Schwarz preconditioner).
- **Incompressibility and fibres.** Mean dilatation per cell (Kenoma) or a per-cell pressure (Patterson). Fibres are one per cell today. They can be sampled per Gauss point from a potential solved on a finer grid at no cost to the mechanics' unknowns **(judgement)**.
- **Curved surfaces and contact.** The surface is carried exactly as an embedded mesh. Contact can be sampled on it at any density, independent of the cell size (`mcadams2011-skinning` §7: proxy points embedded in the lattice). The embedded surface deforms trilinearly, so a curved patch inside one cell is carried affinely-plus-trilinear and cannot develop a new local curvature.
- **Stress.** Gauss-point stresses in whole cells are as good as in any Q1 mesh. In cut cells, the Gauss points of nearly empty eighths stand for little tissue and their stresses are unreliable. Recovery by patch fitting (`zienkiewicz-zhu-1992a`) over whole cells, or evaluating F at the embedded surface points through the aggregated (extended) map, gives smoother surface stress **(judgement)**. Pressure is cell-constant.
- **Meshing cost.** Essentially none: 1.5–2.5 s for nine bodies with fibre fields and distance grids (`tissue_arm.rs`). This is the method's decisive advantage, and it survives any change of geometry (R12d's remeshed or parametric surfaces drop straight in).
- **Sub-cell topology.** The known flaw. Two pieces of material in one cell are glued: the groove, two heads, a tendon passing a belly. The cure is to duplicate the cell per connected component, with its own copies of the corner nodes, and then merge copies across faces where material continues (`teran2005` §VI; `nesme2009-composite` §4.3; `molino2004`, virtual nodes). Nesme et al. note that without it, "topologically distant parts" are "mechanically connected". They also note a second benefit: voids are "fully rigid with respect to interpolation, yet fully compliant with respect to stiffness". The cost in unknowns is only the duplicated cells' nodes **(est.: a few to 15 % of nodes; not measured)**.

### 5.2 Conforming linear and quadratic tetrahedra

- **Accuracy against unknowns.**
  - Linear tetrahedra are the least efficient element in every test of `schneider2022-tet-hex` (conclusion 1). In `longva2020-embedded-ho`'s twisting cylinder, a conforming Tet4 mesh needed 320,000 nodes and 56 s a step to match what Tet10 did with 31,805 nodes and 0.56 s (Table 1).
  - Quadratic tetrahedra are the best general choice in `schneider2022-tet-hex`: "we were not able to identify any disadvantages for these elements" (conclusion 3). These were elliptic, mostly linear problems with ν up to 0.9999 in 2D, and Neo-Hookean in 3D.
- **Convergence.** P2 is O(h³) in L2 for smooth solutions, against P1's O(h²).
- **Incompressibility.** Tet4 needs nodal averaging or nodal constraints (`gee2009-ut4`, `irving2007`, ArtiSynth). Tet10 needs a pressure field (P2–P1), a composite F (`thoutireddy2002`), or F-bar patches (`desouzaneto2005-fbar-tet`). The hybrid quadratic tetrahedra of Abaqus (C3D10H, C3D10MH) "all ended prematurely" in the heel model (`tadepalli2011`). Robustness at large compression is not guaranteed.
- **Fibres.** Per Gauss point from a potential on the same mesh, as Avci & Röhrle do ("fibres by a steady thermal (Laplacian) field", registry note).
- **Curved surfaces and contact.** The boundary is represented exactly as meshed: straight-sided for Tet4, curved for isoparametric Tet10. The contact surface is the mesh surface. That forces the contact sampling to equal the mesh's surface resolution, unless the surface is refined separately.
- **Stress.** Tet4 stress is constant per element and noisy ("noisy and mesh dependent", `tadepalli2011`). Tet10 stress is linear per element and smooth.
- **Meshing cost.**
  - Automatic and robust from bad input: fTetWild converts "triangle soups into high-quality tetrahedral meshes", with running time "comparable to less robust Delaunay-based" meshers (`hu2020`, abstract).
  - Licences are in R12d: fTetWild MPL-2.0; TetGen AGPL-3.0.
  - Attachment footprints, tendon regions and fibre potentials must be carried through each re-mesh.
- **Size for the nine muscles** (est.). A regular tetrahedron of edge L has volume 0.118 L³, there are about 5–6 tets per vertex, and Tet10 has about 7.5 times the Tet4 node count.
  - At a uniform 8 mm: about 11,000 tets and 16,000 Tet10 nodes, or 47,000 coordinates.
  - Graded at 10 mm in bellies and 3–4 mm in tendons and thin parts: 10–20 k nodes, 30–60 k coordinates.
  - Compare 6,351 nodes (about 9,300 free coordinates) today.

### 5.3 Conforming hexahedral meshes

- **Accuracy.** Per unknown, trilinear hexahedra (with mean dilatation or hybrid pressure) beat linear tetrahedra. Quadratic tetrahedra match or beat them at equal accuracy (`schneider2022-tet-hex`: "P2 overall performs better than Q1"). Quadratic tets (C3D10I) took 2–5× the wall time of hybrid Hex8 in the heel model, at similar results (`tadepalli2011`).
- **Convergence.** Q1 is O(h²) in L2, Q2 O(h³).
- **Incompressibility.** Mean dilatation, three-field or Q2/P1 (section 3).
- **Fibres.** Can be built into the mapping: Blemker & Delp map fibre templates through the same cube-to-muscle map as the mesh.
- **Curved surfaces.** Q2 (27-node) hexahedra follow curvature. Template-mapped meshes distort near branching or crescent shapes. R12d found brachialis crescent-shaped, with 27 of 45 sections not star-shaped.
- **Stress.** Smooth for Q2/P1. Q1/P0 pressure is cell-constant.
- **Meshing cost.**
  - High and partly manual. Blemker & Delp used TrueGrid template mapping per muscle.
  - `schneider2022-tet-hex` needed curated hexahedral datasets because automatic all-hex meshing is far less robust than tetrahedral meshing ("hexahedral elements, which require far more complex and less robust mesh generation", Introduction).
  - Grooved or two-headed shapes need block decompositions designed by hand **(judgement)**.

### 5.4 Adaptive and multi-resolution meshes (octrees, local refinement at interfaces)

- **What.** Cells split 2:1 where needed: thin parts, attachment bands, contact zones, regions of high error. The nodes on a face shared by a fine and a coarse cell ("hanging nodes") are constrained to the coarse cell's interpolation.
- **Precedent for nonlinear, incompressible, unfitted solids.** Badia, Caicedo, Martín & Principe 2021 combine octree refinement and coarsening with aggregated unfitted elements for large-deformation solids. They use "the Taylor-Hood mixed fe" (second-order displacement, first-order pressure) for incompressibility and 2:1-balanced octrees with constrained hanging dofs. They report 11.7 M dofs "in less than two hours on 3072 cores" (`badia2021-unfitted-nonlinear`, §3.2, §4.1, Table 3; full, summarised).
- **Fit to Kenoma.** A hanging node is a fixed linear combination of other nodes. Kenoma's outer-node ties (`extension.rs`, x_b = Σ φ_a(x_b) x_a) and the plan-based reduction (P2 change C2) already form E^T K E for exactly such constraints. Hanging nodes would be more rows in the same E **(judgement)**.
- **Accuracy and cost.** As good as the fine mesh where refined; the coarse cells set the error elsewhere. What fraction must be refined is unknown until the convergence study (section 8). If 20–40 % of the 8 mm volume goes to 4 mm, cells rise ×1.9–2.8 and a step costs ×1.8–3.4 (computed here, with the factorisation scaling as n^1.5–n^2; est.).
- **A caution for these bodies.** About 60 % of cubes are cut at 8 mm. Refining "the surface" is nearly uniform refinement. Refinement should be driven by thinness, by attachments and by an error indicator, not by the surface itself **(judgement)**.
- **Contact, fibres, stress.** As for 5.1, at the local cell size. Stress recovery across 2:1 interfaces needs care.
- **Meshing cost.** Low: the lattice builder plus a balance pass and the hanging-node table.

### 5.5 Isogeometric analysis (NURBS, T-splines, trivariate splines)

- **What.** The spline basis that describes the geometry also carries the solution (`hughes2005`).
- **Accuracy against unknowns.** The best per unknown on regular lattices: "SPLINE2 are also more efficient compared to P2 (3x faster solving time for the same accuracy) but with a much longer assembly time (12 times slower" (`schneider2022-tet-hex`, conclusion 4).
- **Convergence.** Quadratic C1 splines are O(h³) in L2, with continuous stress.
- **Incompressibility.** B-bar and F-bar projections for higher-order NURBS (`elguedj2008`).
- **Fibres.** Smooth fibre fields from the parametrisation (`zhou2005`: fibres "along the tangent direction of NURBS curves", abstract).
- **Curved surfaces and contact.** Exact spline boundaries with smooth normals. Isogeometric contact is reviewed in `delorenzis2014` (R12d).
- **Stress.** C1 continuous, the best for visualisation.
- **Meshing cost.** The obstacle.
  - A conforming trivariate parametrisation of each muscle must be built. R12d found a swept-section fit works for fusiform muscles and fails for brachialis.
  - Immersed IGA (the B-spline finite cell method, `schillinger2012-fcm-large`, `schillinger2015`) avoids this. It puts a quadratic B-spline basis on the present lattice.
- **Immersed quadratic B-splines on the present lattice** (computed here; est.).
  - About the same number of control points as today's nodes (n + 2 against n + 1 per direction, so 1.3–2× for these thin bodies).
  - 27 basis functions per cell, not 8, so 27²/8² more element-matrix work per Gauss point. With 27 Gauss points against 8 that is about 38× the assembly work per cell (computed here). It is less where material-law evaluation dominates, and reducible with fitted quadrature (Patterson's four-point rule; Longva's simplified quadrature, 15.8× fewer evaluations).
  - The stencil is 125 nodes, not 27, so the factor is denser (est. ×3–6).
  - Each basis function spans three cells (24 mm at 8 mm cells). Sub-cell topology then needs the same duplication as 5.1, and is harder to get right **(judgement)**.

### 5.6 Meshless and particle methods

| Method | Accuracy and convergence | Incompressibility | Boundaries, contact, stress | Verdict (judgement) |
|---|---|---|---|---|
| Element-free Galerkin (`belytschko1994-efg`), RKPM | Smooth, high-order consistent; quadrature is costly and error-prone (moment matrices per point) | Needs special treatment: `chen2000-rkpm` "improved reproducing kernel particle method for nearly incompressible finite elasticity" (abstract) | Essential conditions need Lagrange multipliers or Nitsche; smooth stress | Workable but no advantage over embedded FE for this geometry |
| Meshless total Lagrangian explicit dynamics (`horton2010-mtled`) | Brain-surgery simulation, explicit | Explicit time stepping limits κ/μ | — | Explicit dynamics does not suit a quasi-static, massless model |
| SPH | Low consistency, tensile instability, boundary deficiency | Weakly compressible or projection | Poor surface stress | Unsuitable for accurate stress. The only muscle example found is a real-time GPU model with shape matching (`navarro2020-sph`, not read: search summary only) |
| Material point method (`sulsky1994`) | First order; cell-crossing noise | Linear grids lock as FE does | Noisy stress; contact automatic through the grid | Built for fracture and extreme deformation (`ionescu2006-mpm`, soft-tissue failure, abstract). Not for accurate muscle stress |
| Peridynamics (`silling2000`) | Non-local; converges to local elasticity only as the horizon shrinks; surface effects | Ordinary state-based forms needed for ν ≠ 1/4 | Boundary softening; stress needs reconstruction | No muscle precedent found in this round |

### 5.7 Reduced-order, subspace and coarsening methods

| Method | What it does | Fit to Kenoma (judgement) |
|---|---|---|
| Modal and derivative subspaces (`barbic-james-2005`, registered), optimised cubature (`an2008-cubature`), subspace condensation (`teng2015`) | Solve in a few hundred global modes, with forces integrated at a few cubature points | The error is unbounded in advance. Contact and activation change the deformation's character, so a basis from rest fails. Good for WASM labs, not for the reference |
| POD / PGD for tissues (`niroomandi2008`, abstract) | Snapshot bases from full runs | As above: needs the full model first |
| Numerical coarsening (`kharevych2009`, `nesme2009-composite`, `torres2016`, `chen2018-coarsening`) | Coarse elements whose shape functions or stiffness are built from a fine discretisation of the same cell | The closest answer to "resolve sub-8 mm features without 8× the unknowns". Chen et al.: "our coarsened model with eight times less elements ... perfectly" matches the fine one (Fig. 1); ν = 0.4999 handled (Fig. 9); coarse runs "60 times faster" than fine. But the bases reproduce harmonic displacements at rest, built for linear elasticity with a corotational frame, and "may fail to capture very large and highly nonlinear deformation" (§4.4). Kenoma's active fibres change the stiffness by orders of magnitude with activation, which a rest-state basis does not know. Not tested for anisotropic active material |
| EMU (`modi2021-emu`) | Optimises per-element deformation gradients, claims better scaling than FEM | Abstract only; no accuracy data read |

## 6. Recovering and visualising internal stress

The owner wants stress in every tissue. Per method (judgement unless cited):

- **Q1/P0 lattice (today).**
  - The deviatoric stress is known at 8 Gauss points per cube. The pressure is one value per cube and can checkerboard, because Q1/P0 is not inf–sup stable.
  - For pictures, average the pressure over each node's cells, or fit the Gauss-point stress by superconvergent patch recovery (`zienkiewicz-zhu-1992a`). Report the raw cell values beside the picture so that smoothing is not mistaken for data.
  - On the embedded surface, evaluate F through the cell's (extended) map at each surface point.
  - Exclude, or mark, Gauss points whose eighth holds less than some share of tissue (Kenoma's 0.02 floor).
- **Q2/P1 bricks or Tet10.** Stress is linear per cell and the pressure field is stable, so pictures need little smoothing. Embedded Q2 makes the most of Kenoma's existing surface embedding.
- **Splines.** C1-continuous stress: the best pictures, at the costs of 5.5.
- **Meshless and particles.** Smooth (EFG) to noisy (SPH, MPM).
- **Reduced models.** Stress only as good as the basis.
- **What can be checked.** Total force through a cross-section equals the integral of traction. Kenoma's stations already carry the line muscle's force station by station (`belly.rs`), so the integral of recovered fibre stress over each station can be tested against it. Pressure under contact can be checked against the contact pressures.

## 7. What a "4 mm-equivalent" costs under each option

"4 mm-equivalent" here means: at least the accuracy of today's scheme on uniform 4 mm cubes, in pull, moment, surface position and smooth stress, and features of about 4 mm moving independently. All rows are **(est.)** from the arithmetic of section 1 and `costs.py`. Today is 3,399 cubes, 6,351 nodes, about 9,300 free coordinates and about 16 minutes for the curl on 8 threads. The factorisation is assumed to scale as n^1.5–n^2, and Newton iterations ×1–1.5 with resolution (`longva2023-pitfalls` §4.2).

| Option | Unknowns vs today | Cost of a step vs today | Curl (today 16 min) | Groove | Folding / thin parts | Contact gaps | Stress pictures | New code |
|---|---|---|---|---|---|---|---|---|
| A. Q1/P0 lattice, uniform 4 mm | cubes ×5.6, free coordinates ×6–7 | ×6–10 (elements ×5.6; factor ×15–42) | 1.6–4 h | only if the groove is ≥ 4 mm wide | better (3–8 cubes across) | unchanged | 4 mm cell-constant pressure | none |
| B. Q1/P0 at 8 mm + cell duplication + resampled contact surface + binding by surface points | ×1.05–1.15 (duplicates) | ×1.1–1.4 (contact points ×2–4 on 25 % of the step) | 18–30 min | **yes, topologically** (each piece moves with its own copies) | unchanged except at origins | **yes** | unchanged | duplication in the lattice builder; contact sampler; attachment by points |
| C. B + octree to 4 mm in 20–40 % of the volume (thin bellies, tendons, attachment bands, contact zones) | cubes ×1.9–2.8 | ×1.8–3.4 | 30–70 min | yes | **yes where refined** | yes | 4 mm where refined | hanging-node ties in `Extension`; 2:1 balance; refinement criteria |
| D. Q2/P1 embedded at 8 mm (27-node) | nodes ×6–8 (≈ Q1 at 4 mm), + 4 pressures per cell | elements 0.4–7× those of option A; factor ×1–2 those of A (wider stencil) | 1.5–8 h | needs B's duplication | **yes** (no shear stiffening) | needs B | **best of the FE options** | new element, quadrature, pressure field, Q2 cut-cell quadrature |
| D′. Q2/P1 or Hex20/P1 embedded at 10–12 mm, if it matches Q1 at 4 mm (Longva's 10× fewer nodes at equal error suggests it may) | nodes ×2–4 | ×2–6 | 30 min–1.6 h | worse: more pieces per cell | yes | needs B | good | as D, plus proof of equal accuracy |
| E. Immersed quadratic B-spline at 8 mm | control points ×1.3–2 | ×5–20 (assembly-bound; reducible by fitted quadrature) | 1.3–5 h | harder (support 24 mm) | yes | needs B | C1 stress | spline basis, cut-cell quadrature, F-bar |
| F. Conforming Tet10, mixed, graded 3–10 mm | coordinates 30–60 k (×3–6) | ×4–10 | 1–3 h | **yes, geometrically** | yes | yes (remeshed surface) | good | new element, pressure, meshing pipeline (fTetWild), re-mapping attachments and fibres |
| G. Numerical coarsening at 8 mm with bases from a 2 mm sub-lattice | as today (matrix-valued shape functions) | ×1–2 + offline basis solves | 20–40 min + pre-processing | yes, if the basis sees the components | partly | needs B | coarse | research; unproven for active anisotropic large strain |

How to read the table **(judgement)**:

- No option gives 4 mm-equivalent accuracy everywhere at today's cost.
- Option B fixes three of the four observed problems for about a tenth more time.
- Option C buys 4 mm where it matters for 2–4× the time, against 6–15× for option A.
- Options D, D′ and F buy accuracy per unknown, which matters for stress pictures and bending, at similar or higher cost per step than option A. They are justified only once the convergence study shows that smooth-field error, not topology or contact, is what remains.

## 8. Recommendation for muscle bellies

**(judgement throughout; each step has its check.)**

1. **Topology-preserving embedding** (option B, part 1).
   - **What.** In the lattice builder, find the connected components of tissue inside each cut cube. The filled-fraction sampling already places 27 sub-samples per cube; components are joined through sub-samples inside the surface. Make one copy of the cube, with its own corner nodes, per component. Then merge node copies across faces where tissue continues (`teran2005` §VI, union–find).
   - **Check.**
     - The two lips of the short head's groove move apart under a load that opens them; today they cannot.
     - Every existing body test passes unchanged where no cube was split.
     - Count the duplicated cubes per body.
2. **Contact and attachment sampled on an even surface** (option B, part 2).
   - **What.**
     - Remesh the contact surface to even triangles of about 2–3 mm. R12d gives the tools, and its counts: 4,300–5,400 triangles per muscle at 3 mm.
     - Embed the new surface in the lattice and check contact at its points.
     - Bind attachments by embedded surface points with penalties (as `mcadams2011-skinning` §7 does for constraints), not by binding every corner of the cubes that hold them.
   - **Check.**
     - The deepest overlap measured on the exact surfaces at every frame, not only at contact points.
     - Folding counts near the origins (I44) before and after.
3. **Fibres per Gauss point.**
   - **What.** Solve the fibre potential once on a finer lattice (2–4 mm) and sample its gradient at each Gauss point.
   - **Check.** Fibre angles on the bent tube (book: 1.9–2.5° today) and on broad origins.
4. **A convergence study and a reference** (before any refinement is chosen).
   - **What.**
     - Biceps short head and brachialis (thin, grooved, broad origin), alone, fully active, at 12° and 90°.
     - Lattices at 8, 6, 5 and 4 mm, and 3 mm if affordable.
     - A conforming Tet10 mixed reference (fTetWild mesh, P2–P1 or composite tetrahedra), in an external solver used only as an oracle: FEBio's Tet10, for example, or a scratch implementation.
   - **Measure.** Pull at the insertion, moment about the elbow, surface distance, fibre stretch along stations, pressure and fibre stress at fixed points. Fit error ≈ C hᵖ to each to get the order p.
   - This answers the owner's question with Kenoma's own numbers rather than with this report's estimates.
5. **Local refinement where the study says** (option C).
   - **What.** Add hanging-node ties to `Extension` and 2:1 balance to the lattice. Refine by thickness (fewer than 3 cells across), at attachment bands and contact zones, and by a recovered-stress error indicator (`zienkiewicz-zhu-1992a`).
   - **Check.** The refined model reproduces the uniform-4 mm results within the study's tolerances at a measured fraction of the cost.
6. **Quadratic embedded bricks as a single-muscle prototype** (option D).
   - **What.** 27-node bricks with discontinuous linear pressure, cut-cell quadrature with few points (`patterson2012-lattice` §3: four points matching the first and second moments; `longva2020-embedded-ho` §4: a point count that depends only on the polynomial degree), and per-Gauss-point analytic definiteness projection (`smith2019-analytic-eigen`) in place of 81 × 81 eigensolutions.
   - **Adopt** if, at equal time, it is closer to the Tet10 reference than options A or C, or if stress pictures need it.
7. **Not recommended now:**
   - linear tetrahedra;
   - conforming hexahedral templates per muscle (manual; R12d's step 3 tests them on parametric shapes);
   - full isogeometric analysis (needs R12d's parametrisation);
   - meshless, SPH, MPM, peridynamics;
   - reduced-order models for the reference (they suit WASM labs);
   - EAS bricks (hourglassing in compression, `wriggers-reese-1996`).
8. **Other tissues** (judgement, for later rounds):
   - **Fat:** thick, very soft, nearly incompressible. It suits the same lattice, but its cells need the same duplication where it wraps several muscles.
   - **Cartilage:** a thin layer. Today it is a layer; if a solid is wanted, it needs at least 2–3 quadratic or 4 linear elements through its 1–3 mm. Conforming prisms or hexahedra extruded from the bone surface are the natural choice.
   - **Ligaments:** Weiss–Maker solids with stiff fibres. Watch for fibre locking (section 2).
   - **Fascia and aponeuroses:** membranes, not volumes; another R12 topic.

**On the solver.** At 4 mm, anywhere, the single-threaded sparse factorisation becomes the largest cost: ×15–42 against elements ×5.6 (est.). Body-parallel or nested-dissection factorisation (P1 rank 9), or a preconditioned iterative solver, then pays. That belongs to R12's solver topic.

## 9. What is unknown

- How much of each body must be refined to reach 4 mm-equivalent results. Nothing measures it yet; step 4 of section 8 does.
- Whether Kenoma's mean-dilatation bricks show pressure checkerboarding at κ/μ = 2000 in the curl. Not inspected; plot the cell pressures.
- Whether fibre locking appears in the tendon cubes.
- How Newton iteration counts grow with resolution in this contact-rich problem. `longva2023-pitfalls` shows growth for projected Newton; Kenoma uses it 83 % of the time.
- The true factorisation exponent for these slender, contact-coupled bodies (1.5–2 assumed).
- Whether quadratic embedded bricks keep their per-unknown advantage at κ/μ = 2000 with active fibres. `longva2020-embedded-ho` used ν = 0.48 (κ/μ ≈ 25) and notes an erratum on its Lamé parameters (October 2021, errata PDF; not read).
- Böl's and Avci & Röhrle's element formulations against locking (not read in this round).

## 10. Sources

Read depth as defined above. "Registered" means the id is already in `reference/sources/`. The licence is that of the source; nothing was copied verbatim beyond short quotations.

| Proposed id | Citation | URL / DOI | Licence | Read |
|---|---|---|---|---|
| schneider2022-tet-hex | Schneider T, Hu Y, Gao X, Dumas J, Zorin D, Panozzo D (2022). A large-scale comparison of tetrahedral and hexahedral elements for solving elliptic PDEs with the finite element method. ACM Transactions on Graphics 41(3):23 | 10.1145/3508372; arXiv 1903.09332 | arXiv preprint (author copy) | full (introduction, §2.1, §4.3, §4.6–4.7, §6) |
| longva2020-embedded-ho | Longva A, Löschner F, Kugelstadt T, Fernández-Fernández JA, Bender J (2020). Higher-order finite elements for embedded simulation. ACM Transactions on Graphics 39(6):181 | 10.1145/3414685.3417853; https://animation.rwth-aachen.de/media/papers/72/2020-SA-EmbeddedSimulation.pdf | author copy | full (§6; methods §4–5 skimmed). Erratum of 2021 on Lamé parameters noted, not read |
| nesme2009-composite | Nesme M, Kry PG, Jeřábková L, Faure F (2009). Preserving topology and elasticity for embedded deformable models. ACM Transactions on Graphics 28(3):52 | 10.1145/1531326.1531358 (also 10.1145/1576246.1531358, the SIGGRAPH 2009 papers record); https://www.cs.mcgill.ca/~cg/projects/composite/composite.pdf | author copy | full (§3.5, §4, §5) |
| teran2005 | (registered) Teran J, Sifakis E, Blemker SS et al. (2005). Creating and simulating skeletal muscle from the visible human data set. IEEE TVCG 11(3):317–328 | 10.1109/TVCG.2005.42 | — | full (re-read §V–VI this round) |
| teran2003-fvm | Teran J, Blemker S, Ng-Thow-Hing V, Fedkiw R (2003). Finite volume methods for the simulation of skeletal muscle. Proc. ACM SIGGRAPH/Eurographics Symposium on Computer Animation, 68–74 | 10.2312/SCA03/068-074; https://math.ucdavis.edu/~jteran/papers/TSNF03.pdf | author copy | full (§4, §5, §8) |
| patterson2012-lattice | Patterson T, Mitchell N, Sifakis E (2012). Simulation of complex nonlinear elastic bodies using lattice deformers. ACM Transactions on Graphics 31(6):197 | 10.1145/2366145.2366216; https://pages.cs.wisc.edu/~sifakis/papers/nonlinear_lattice_deformer.pdf | author copy | full (§2–3, §5–6) |
| mcadams2011-skinning | (registered) McAdams A et al. (2011). Efficient elasticity for character skinning with contact and collisions. ACM TOG 30(4):37 | 10.1145/2010324.1964932 | — | registered as abstract; this round read the cell count and §4 in the PDF text |
| chen2018-coarsening | Chen J, Bao H, Wang T, Desbrun M, Huang J (2018). Numerical coarsening using discontinuous shape functions. ACM Transactions on Graphics 37(4):120 | 10.1145/3197517.3201386; https://jiong.netlify.app/pdf/dbf.pdf | author copy | full (abstract, Fig. 1, §4.2–4.6) |
| tadepalli2011 | Tadepalli SC, Erdemir A, Cavanagh PR (2011). Comparison of hexahedral and tetrahedral elements in finite element analysis of the foot and footwear. Journal of Biomechanics 44(12):2337–2343 | 10.1016/j.jbiomech.2011.05.006; PMC7458432 | author manuscript (PMC) | full (summarised) |
| badia2021-unfitted-nonlinear | Badia S, Caicedo MA, Martín AF, Principe J (2021). A robust and scalable unfitted adaptive finite element framework for nonlinear solid mechanics. Computer Methods in Applied Mechanics and Engineering 386:114093 | 10.1016/j.cma.2021.114093; arXiv 2012.00280 | arXiv preprint | full (summarised; §3–6 to 100 k characters) |
| badia2018-aggregated-unfitted | (registered) | 10.1016/j.cma.2018.03.022 | — | registered full |
| heidlauf2013 | (registered, read "registry") Heidlauf T, Röhrle O (2013). Computational and Mathematical Methods in Medicine 2013:517287. **Proposed upgrade:** §3.1 read: "eight triquadratic/trilinear Lagrange finite elements (Taylor-Hood elements)"; 400 fibre meshes of 60 linear elements; Table 2 timings | 10.1155/2013/517287; PMC3855958 | CC BY 3.0 (Hindawi) | full (summarised, §3.1, Table 2) |
| sprenger2015thesis | (registered) | — | — | registered full |
| avci-rohrle-2024 | (registered) | 10.1007/s10237-024-01821-x | — | registered full |
| rohrle-pullan-2007 | Röhrle O, Pullan AJ (2007). Three-dimensional finite element modelling of muscle forces during mastication. Journal of Biomechanics 40(15):3363–3372 | 10.1016/j.jbiomech.2007.05.011 | publisher | abstract (search summary) |
| rohrle2008-bridging | Röhrle O, Davidson JB, Pullan AJ (2008). Bridging scales: a three-dimensional electromechanical finite element model of skeletal muscle. SIAM Journal on Scientific Computing 30(6):2882–2904 | 10.1137/070691504 | publisher | not read |
| almonacid2024 | Almonacid JA, Domínguez-Rivera SA, Konno RN, Nigam N, Ross SA, Tam C, Wakeling JM (2024). A three-dimensional model of skeletal muscle tissues. SIAM Journal on Applied Mathematics 84(3):S538–S566 | 10.1137/22M1506985; arXiv 2207.02421 | arXiv preprint | full (§3.3, §5.2) |
| blemker2005 | (registered) | 10.1016/j.jbiomech.2004.04.009 | — | full (re-read §2.1–2.2) |
| blemker-delp-2005 | (registered) | 10.1007/s10439-005-1433-7 | — | full (re-read Methods) |
| lee2009-upperbody | (registered, registry only) | 10.1145/1559755.1559756 | — | not read |
| terzopoulos2009-review | Terzopoulos D (2009). The simulation of humans and lower animals. Proc. SPIE 7287:728702 (Crossref record; the author copy read) | 10.1117/12.817356; https://web.cs.ucla.edu/~dt/papers/spie09/spie09.pdf | author copy | full (§1–2) |
| bol-reese-2008 | Böl M, Reese S (2008). Micromechanical modelling of skeletal muscles based on the finite element method. Computer Methods in Biomechanics and Biomedical Engineering 11(5):489–504 | 10.1080/10255840701771750 | publisher | abstract |
| maas2012-febio | Maas SA, Ellis BJ, Ateshian GA, Weiss JA (2012). FEBio: finite elements for biomechanics. Journal of Biomechanical Engineering 134(1):011005 | 10.1115/1.4005694 | publisher | not read (named) |
| febio-three-field | FEBio Feature Manual: solid domain `three-field-solid` | https://febiosoftware.github.io/febio-feature-manual/features/solid_soliddomain_three-field-solid | documentation | full (summarised) |
| febio-ut4 | FEBio Feature Manual: solid domain `ut4-solid` | https://febiosoftware.github.io/febio-feature-manual/features/solid_soliddomain_ut4-solid | documentation | full (summarised) |
| artisynth-manual-incompressibility | ArtiSynth Modeling Guide, §6.7 Incompressibility | https://www.artisynth.org/doc/html/modelguide/Ch6.S7.html | documentation | full (summarised) |
| lloyd2012-artisynth | Lloyd JE, Stavness I, Fels S (2012). ArtiSynth: a fast interactive biomechanical modeling toolkit combining multibody and finite element simulation. In Payan Y (ed.), Soft Tissue Biomechanical Modeling for Computer Assisted Surgery, Springer, 355–394 | 10.1007/8415_2012_126 | publisher | not read (named) |
| weiss1996 | Weiss JA, Maker BN, Govindjee S (1996). Finite element implementation of incompressible, transversely isotropic hyperelasticity. Computer Methods in Applied Mechanics and Engineering 135(1–2):107–128 | 10.1016/0045-7825(96)01035-3 | publisher | not read (named) |
| fan2014 (registered; proposed here as fan2014-elol, merged with R12b's id) | Fan Y, Litven J, Pai DK (2014). Active volumetric musculoskeletal systems. ACM Transactions on Graphics 33(4):152 | 10.1145/2601097.2601215 | publisher | abstract |
| lee2018-volumetric | Lee S, Yu R, Park J, Aanjaneya M, Sifakis E, Lee J (2018). Dexterous manipulation and control with volumetric muscles. ACM Transactions on Graphics 37(4):57 | 10.1145/3197517.3201330 | publisher | abstract |
| modi2021-emu | Modi V, Fulton L, Jacobson A, Sueda S, Levin DIW (2021). EMU: efficient muscle simulation in deformation space. Computer Graphics Forum 40(1):234–248 | 10.1111/cgf.14185; arXiv 2006.08821 | arXiv preprint | abstract |
| zhou2005 (registered; proposed here as zhou2005-nurbs-muscle, merged with R12d's id) | Zhou X, Lu J (2005). NURBS-based Galerkin method and application to skeletal muscle modeling. Proc. 2005 ACM Symposium on Solid and Physical Modeling, 71–78 | 10.1145/1060244.1060253 | publisher (copy found online; not redistributed) | abstract and introduction |
| irving2007 | Irving G, Schroeder C, Fedkiw R (2007). Volume conserving finite element simulations of deformable models. ACM Transactions on Graphics 26(3):13 | 10.1145/1276377.1276394 (registered with the journal DOI) | publisher | abstract |
| molino2004 | Molino N, Bao Z, Fedkiw R (2004). A virtual node algorithm for changing mesh topology during simulation. ACM Transactions on Graphics 23(3):385–392 | 10.1145/1015706.1015734 (registered with the journal DOI) | publisher | abstract |
| nagtegaal1974, simo1985, bonet-wood-2008, holzapfel2000, bower-solids | (registered) | — | — | as registered |
| desouzaneto1996-fbar | de Souza Neto EA, Perić D, Dutko M, Owen DRJ (1996). Design of simple low order finite elements for large strain analysis of nearly incompressible solids. International Journal of Solids and Structures 33(20–22):3277–3296 | 10.1016/0020-7683(95)00259-6 | publisher | not read (named) |
| desouzaneto2005-fbar-tet | de Souza Neto EA, Pires FMA, Owen DRJ (2005). F-bar-based linear triangles and tetrahedra for finite strain analysis of nearly incompressible solids. Part I. International Journal for Numerical Methods in Engineering 62(3):353–383 | 10.1002/nme.1187 | publisher | not read (named) |
| simo-rifai-1990 | Simo JC, Rifai MS (1990). A class of mixed assumed strain methods and the method of incompatible modes. International Journal for Numerical Methods in Engineering 29(8):1595–1638 | 10.1002/nme.1620290802 | publisher | not read (named) |
| simo-armero-1992 | Simo JC, Armero F (1992). Geometrically non-linear enhanced strain mixed methods and the method of incompatible modes. International Journal for Numerical Methods in Engineering 33(7):1413–1449 | 10.1002/nme.1620330705 | publisher | not read (named) |
| wriggers-reese-1996 | Wriggers P, Reese S (1996). A note on enhanced strain methods for large deformations. Computer Methods in Applied Mechanics and Engineering 135(3–4):201–209 | 10.1016/0045-7825(96)01037-7 | publisher | not read (named; the hourglassing result is textbook knowledge, not taken from this read) |
| wilson1973 | Wilson EL, Taylor RL, Doherty WP, Ghaboussi J (1973). Incompatible displacement models. In Numerical and Computer Methods in Structural Mechanics, Academic Press, 43–57 | 10.1016/B978-0-12-253250-4.50008-7 | publisher | not read (named) |
| bonet-burton-1998 | Bonet J, Burton AJ (1998). A simple average nodal pressure tetrahedral element for incompressible and nearly incompressible dynamic explicit applications. Communications in Numerical Methods in Engineering 14(5):437–449 | 10.1002/(SICI)1099-0887(199805)14:5<437::AID-CNM162>3.0.CO;2-W | publisher | not read (named) |
| gee2009-ut4 | Gee MW, Dohrmann CR, Key SW, Wall WA (2009). A uniform nodal strain tetrahedron with isochoric stabilization. International Journal for Numerical Methods in Engineering 78(4):429–443 | 10.1002/nme.2493 | publisher | abstract |
| puso-solberg-2006 | Puso MA, Solberg J (2006). A stabilized nodally integrated tetrahedral. International Journal for Numerical Methods in Engineering 67(6):841–867 | 10.1002/nme.1651 | publisher | abstract |
| thoutireddy2002 | Thoutireddy P, Molinari JF, Repetto EA, Ortiz M (2002). Tetrahedral composite finite elements. International Journal for Numerical Methods in Engineering 53(6):1337–1351 | 10.1002/nme.337 | publisher | not read (named) |
| wriggers2016-inextensible | Wriggers P, Schröder J, Auricchio F (2016). Finite element formulations for large strain anisotropic material with inextensible fibers. Advanced Modeling and Simulation in Engineering Sciences 3:25 | 10.1186/s40323-016-0079-3 | CC BY 4.0 | abstract |
| schroder2016-ska | Schröder J, Viebahn N, Balzani D, Wriggers P (2016). A novel mixed finite element for finite anisotropic elasticity; the SKA-element. Computer Methods in Applied Mechanics and Engineering 310:475–494 | 10.1016/j.cma.2016.06.029 | publisher | not read (named) |
| zdunek2016-five-field | Zdunek A, Rachowicz W, Eriksson T (2016). A five-field finite element formulation for nearly inextensible and nearly incompressible finite hyperelasticity. Computers & Mathematics with Applications 72(1):25–47 | 10.1016/j.camwa.2016.04.022 | publisher | not read (named) |
| zienkiewicz-zhu-1992a (registered; proposed here as zienkiewicz-zhu-1992, merged with R12c's id) | Zienkiewicz OC, Zhu JZ (1992). The superconvergent patch recovery and a posteriori error estimates. Part 1: The recovery technique. International Journal for Numerical Methods in Engineering 33(7):1331–1364 | 10.1002/nme.1620330702 | publisher | not read (named) |
| hughes2005, elguedj2008, schillinger2015, hu2020, delorenzis2014 | (proposed by R12d; same ids) | see R12d | — | see R12d |
| schillinger2012-fcm-large | Schillinger D, Ruess M, Zander N, Bazilevs Y, Düster A, Rank E (2012). Small and large deformation analysis with the p- and B-spline versions of the finite cell method. Computational Mechanics 50(4):445–478 | 10.1007/s00466-012-0684-z | publisher | not read (named) |
| parvizian2007 | Parvizian J, Düster A, Rank E (2007). Finite cell method: h- and p-extension for embedded domain problems in solid mechanics. Computational Mechanics 41(1):121–133 | 10.1007/s00466-007-0173-y | publisher | not read (named) |
| ruess2012-fcm-bone | Ruess M, Tal D, Trabelsi N, Yosibash Z, Rank E (2012). The finite cell method for bone simulations: verification and validation. Biomechanics and Modeling in Mechanobiology 11(3–4):425–437 | 10.1007/s10237-011-0322-2 | publisher | not read (named) |
| burman2015-cutfem | Burman E, Claus S, Hansbo P, Larson MG, Massing A (2015). CutFEM: discretizing geometry and partial differential equations. International Journal for Numerical Methods in Engineering 104(7):472–501 | 10.1002/nme.4823 | publisher | not read (named) |
| belytschko1994-efg | Belytschko T, Lu YY, Gu L (1994). Element-free Galerkin methods. International Journal for Numerical Methods in Engineering 37(2):229–256 | 10.1002/nme.1620370205 | publisher | not read (named) |
| chen2000-rkpm | Chen JS, Yoon S, Wang HP, Liu WK (2000). An improved reproducing kernel particle method for nearly incompressible finite elasticity. Computer Methods in Applied Mechanics and Engineering 181(1–3):117–145 | 10.1016/S0045-7825(99)00067-5 | publisher | abstract (title only) |
| horton2010-mtled | Horton A, Wittek A, Joldes GR, Miller K (2010). A meshless total Lagrangian explicit dynamics algorithm for surgical simulation. International Journal for Numerical Methods in Biomedical Engineering 26(8):977–998 | 10.1002/cnm.1374 | publisher | not read (named) |
| sulsky1994 | Sulsky D, Chen Z, Schreyer HL (1994). A particle method for history-dependent materials. Computer Methods in Applied Mechanics and Engineering 118(1–2):179–196 | 10.1016/0045-7825(94)90112-0 | publisher | not read (named) |
| ionescu2006-mpm | Ionescu I, Guilkey JE, Berzins M, Kirby RM, Weiss JA (2006). Simulation of soft tissue failure using the material point method. Journal of Biomechanical Engineering 128(6):917–924 | 10.1115/1.2372490 | publisher | not read (named) |
| silling2000 | Silling SA (2000). Reformulation of elasticity theory for discontinuities and long-range forces. Journal of the Mechanics and Physics of Solids 48(1):175–209 | 10.1016/S0022-5096(99)00029-0 | publisher | not read (named) |
| navarro2020-sph | Navarro-Hinojosa O, Alencastre-Miranda M (2020). Simulation of skeletal muscles in real-time with parallel computing in GPU. Applied Sciences 10(6):2099 | 10.3390/app10062099 | CC BY 4.0 | not read (search summary only) |
| barbic-james-2005 | (registered) | 10.1145/1073204.1073300 | — | registered abstract |
| an2008-cubature | An SS, Kim T, James DL (2008). Optimizing cubature for efficient integration of subspace deformations. ACM Transactions on Graphics 27(5):165 | 10.1145/1409060.1409118 (registered with the journal DOI) | publisher | not read (named) |
| teng2015 | Teng Y, Meyer M, DeRose T, Kim T (2015). Subspace condensation: full space adaptivity for subspace deformations. ACM Transactions on Graphics 34(4):76 | 10.1145/2766904 | publisher | not read (named) |
| niroomandi2008 | Niroomandi S, Alfaro I, Cueto E, Chinesta F (2008). Real-time deformable models of non-linear tissues by model reduction techniques. Computer Methods and Programs in Biomedicine 91(3):223–231 | 10.1016/j.cmpb.2008.04.008; https://hal.science/hal-01007233 | HAL copy | not read (named) |
| kharevych2009 | Kharevych L, Mullen P, Owhadi H, Desbrun M (2009). Numerical coarsening of inhomogeneous elastic materials. ACM Transactions on Graphics 28(3):51 | 10.1145/1531326.1531357 (registered with the journal DOI) | publisher | not read (named) |
| torres2016 | Torres R, Rodríguez A, Espadero JM, Otaduy MA (2016). High-resolution interaction with corotational coarsening models. ACM Transactions on Graphics 35(6):211 | 10.1145/2980179.2982414 | publisher | abstract |
| longva2023-pitfalls, smith2019-analytic-eigen, li2020-ipc | (registered) | — | — | as registered |

## 11. Proposed book chapters and sections

| Title | Principle it teaches | Prerequisites already in the book |
|---|---|---|
| **How fine is fine enough?** (part "Deformable tissue", after "A muscle from its surface") | Convergence: an answer that changes with the brick size is not yet an answer. Error ≈ C hᵖ, reading p from three sizes, Richardson extrapolation, and which quantities converge slowly (stress at a surface, contact) | `elements.md` (bricks, bending yardstick), `bodies-from-surfaces.md` (filled fractions), `math/derivatives.md` |
| **Two pieces in one brick** (section of "A muscle from its surface") | Embedding glues together anything that shares a brick. Connected components inside a brick; duplicating bricks and corners; merging across faces. The biceps groove as the worked case (Teran 2005's own example) | `bodies-from-surfaces.md` (embedding, winding number) |
| **Bricks of two sizes** | Local refinement. A corner of a small brick lying on a big brick's face must follow that face: a tie, like the outer-node ties. 2:1 balance. Where refinement pays: thin parts, attachments, contact zones | `bodies-from-surfaces.md` (outer nodes tied), `solving/linear-systems.md` |
| **Bricks that can curve** | Quadratic (27-node) bricks: weights that are products of quadratic edge weights; why they bend without the 5 % shortfall; why the volume ratio is then allowed to vary linearly in a brick (one pressure per brick is too few); the cost per brick | `elements.md` (trilinear weights, locking, mean volume ratio) |
| **Reading stress out of a body** | Stress lives at sample points. Averaging to corners; patch recovery; why a cell-constant pressure can checkerboard; checking a stress picture against the force through a cross-section | `stored-energy.md`, `volume.md` (average stress = U′(J)), `elements.md` |
| **Other ways to cut a body** (short survey section) | Tetrahedra (and why the four-cornered one locks), conforming hexahedra (and why they are hard to make), splines, particles, reduced models: what each trades | `elements.md`, `volume.md` |

## 12. Proposed laboratories

| Lab | What the reader does | What it demonstrates | Rough size (WASM) |
|---|---|---|---|
| `convergence-bar` | Bend the book's 60 × 10 × 10 mm bar on bricks of 10, 5, 3.3, 2.5 mm; choose trilinear with mean volume ratio, or 27-node with linear pressure; read the log–log error plot | Order of convergence; quadratic bricks reach a given error with fewer unknowns; trilinear bricks' bending shortfall falls as h | ≤ 1,000 bricks trilinear, ≤ 200 quadratic; dense or small sparse solve, well under a second per load |
| `split-brick` | A U-shaped body (two prongs 4 mm apart) on 8 mm bricks; pull the prongs apart; toggle "duplicate bricks per piece" | Without duplication the prongs move as one; with it they separate. The count of duplicated bricks | ≈ 100–300 bricks |
| `octree-bar` | A bar clamped at one end with a thin neck; refine near the neck by one or two levels; compare deflection and cost against uniform refinement | Local refinement buys most of the accuracy for a fraction of the unknowns; hanging-node ties shown as arrows | ≤ 2,000 bricks |
| `stress-recovery` | Load a nearly incompressible block in bending; show the cell pressure, the corner-averaged pressure and the patch-recovered stress; raise κ/μ from 10 to 2,000 | Checkerboard pressure in Q1/P0 at high κ/μ; recovery smooths it; the force through a cut matches either way | ≤ 500 bricks |
| `tet-lock` (coordinate with R12d's proposed `locking-bar`, which overlaps) | The same bar on 4-node tetrahedra, nodally averaged tetrahedra and 10-node tetrahedra | Linear tetrahedra lock; nodal averaging or quadratic tetrahedra cure it | ≤ 3,000 tets |

## 13. Proposed Lean statements

What can honestly be proved (definitions, invariants, small theorems):

1. **Partition of unity and affine reproduction of the trilinear weights**: Σ N_a = 1, and Σ N_a x_a = A X + b when x_a = A X_a + b. This is why an embedded surface follows any affine motion of its brick exactly, as the book measured. The same statements hold for the 27-node quadratic weights.
2. **The mean volume ratio is a weighted mean.** θ = Σ w_g J_g with w_g ≥ 0 and Σ w_g = 1, so min J_g ≤ θ ≤ max J_g. If every J_g = 1 then θ = 1, but θ = 1 does not imply J_g = 1. A two-point counterexample makes that precise: the mean-dilatation brick asks strictly less, which is the cure for locking.
3. **Constraint counting.** For an n × m × k block of bricks clamped on one face: the number of free coordinates; the number of conditions with one volume condition per brick (nmk) and per Gauss point (8nmk); and that the ratio of conditions to coordinates tends to 8/3 per brick under refinement with Gauss-point conditions and to 1/3 with one per brick. This proves the book's statement that refining "helps only a little" against locking.
4. **Hanging-node ties keep affine fields conforming.** If the node at the middle of a coarse edge is tied to the average of the edge's two nodes, and the middle of a face to the average of its four, then the fine side's interpolation on each sub-face equals the coarse face's bilinear interpolation restricted to it, so any field is continuous across a 2:1 face, and affine fields are represented exactly on both sides.
5. **Brick duplication preserves affine motion and mass.** After splitting a brick into copies per component and merging across faces, an affine motion of all nodes moves every embedded point affinely. The sum of the copies' filled fractions equals the original brick's.
6. **Richardson extrapolation algebra.** For e(h) = C hᵖ exactly, p = log₂((u_h − u_{h/2}) / (u_{h/2} − u_{h/4})).

What cannot be proved here and must be tested:

- convergence rates of the nonlinear, nearly incompressible, contact-coupled problem;
- inf–sup stability, which Q1/P0 does not have, or its practical absence of locking;
- the accuracy of cut-cell quadrature on real atlas geometry;
- that duplication fixes the groove's mechanics;
- every cost figure in this report.

These belong to the convergence study of section 8 and to the labs.
