# R12d: muscles as parametric objects, and remeshing the atlas

Research round R12d, 2026-11-17. The owner wants to consider building the muscles, and later the other tissues, as parametric objects. The aims are clean topology, easy adjustment and personalisation, and less dependence on BodyParts3D. The owner also wants that compared with remeshing the atlas surfaces. This round compares the two and recommends a plan. It builds nothing: no code, spec, book, plan, issue, ledger or registry file was changed, and no cargo was run.

**How to read the labels.** These follow `r10a-connective-tissue.md`.
- `full`: the methods and the parts the numbers come from were read.
- `abstract`: only the abstract, a landing page or a search summary was read. Its numbers are leads, not inputs.
- `not read`: the work is cited only to name a method. Nothing about its results is claimed.
- **Computed here**: this round's own arithmetic. It was done with pure-Python scripts in the session scratch directory (`r12d/scripts/shape_fit.py`; output in `r12d/shape_fit.out`) on the BodyParts3D release-4.0 meshes in `models/atlas/bodyparts3d/original/release4.0_isa_obj99/`. These are the raw atlas meshes, not the builder's overlap-free surfaces.
- **(judgement)**: a reading of the evidence that no single source states.

Proposed registry ids are given in the Sources table (section 9). Ids already in the registry are used as they are.

**Correction (2026-11-17, owner).** `kneifl2023-darus` is not an original anatomical source. It is a simulated data set: forward-simulation results of a finite-element model whose geometry was modelled after the Visible Human Male. It may be used to compare simulations with simulations, not as anatomical data, and so not as a second, independent subject or geometry. The text below that calls it so is kept as written and marked "[corrected]".

## Summary

1. **The atlas meshes are poor input for contact and for anything thinner than a cell** (computed here, section 1).
   - About half the triangles of the four muscles have a smallest angle under 10°. The median smallest angle is 9–11°.
   - The longest 1 % of edges exceed 20–37 mm, and the longest edges are 34–106 mm.
   - Contact is checked at vertices, so a gap of that size between neighbouring vertices goes unseen. That is the "contact gaps between sparse vertices" seen in runs.
   - Remeshing to even 3 mm edges would give the four muscles about 4,300–5,400 triangles each.
2. **A swept-section parametrisation reproduces the fusiform muscles with about a hundred numbers** (computed here, section 2.1).
   - A cross-section of K = 4 Fourier harmonics is fitted, with its coefficients carried along the length by 10 cubic B-spline control points: about 110 numbers per muscle.
   - Biceps long head, short head and brachioradialis then come within 0.65–0.69 mm RMS radial error of the atlas.
   - The atlas long head stores 2,124 vertex coordinates.
   - **This fails for brachialis.** 27 of its 45 sections are not star-shaped about their centroid, because it is crescent-shaped where it wraps the humerus. Brachialis needs a block parametrisation (bone face, superficial face) or closed spline contours, not a radial Fourier series.
3. **Precedents.**
   - Blemker & Delp 2005 mapped a cube template onto each muscle slice by slice and mapped fibre templates (parallel, pennate, curved, fanned) through the same map.
   - Ng-Thow-Hing & Fiume 2002 fitted B-spline solids to Visible Human contours. Their own figure shows the fibres of a contour-built solid running wrongly in soleus. Internal architecture must come from fibre data or templates, not from the outline.
   - Gilles & Magnenat-Thalmann 2010 fitted generic hip and thigh muscles to MRI (7 subjects, against expert segmentations):
     - 5.5 mm mean error with bones and generic shape only;
     - 3.8 mm with contact between neighbours;
     - 1.6 mm with image forces.

   That 1.6–5.5 mm range is a fair estimate of how far a template personalised without images will sit from a real person **(judgement)**.
4. **No statistical shape model of any upper-limb muscle was found.** Muscle shape models exist only for the calf: triceps surae, soleus and medial gastrocnemius (`lindemann2025`, `binghouth2022`, `binghouth2025`).
   - In the calf, the first mode, mostly width and thickness, explains 27–42 % of the shape variance (`lindemann2025`).
   - An upper-limb shape model would need the on-request NICT set (`fukuda2024`, 88 men) or new segmentations.
5. **Open data to drive and check shapes is thin but real** (section 4).
   - Under CC BY: Stuttgart's five Visible-Human elbow muscles (`kneifl2023-darus`, now confirmed CC BY 4.0, 7.1 GB HDF5; [corrected]: simulation results, not anatomical data) and OpenArm's volumetric ultrasound of the biceps at three elbow angles and three loads (`openarm_simtk`).
   - Volumes: Holzbaur 2007 and Vidt 2012, already committed as numbers.
   - Cross-section profiles every 1 % of length for biceps, brachialis and brachioradialis are in `kobayashi2026`, CC BY but blocked to our fetchers.
6. **Remeshing tools** (section 5):
   - Isotropic remeshing (Botsch–Kobbelt) is short and has permissive Rust implementations: `remesh` (MIT/Apache), `baby_shark` (MIT) and the `pmp` C++ library (MIT).
   - Tetrahedral meshers: fTetWild is MPL-2.0. TetGen is AGPL-3.0, so its Rust wrapper `tritet` becomes AGPL when its TetGen feature is enabled. Isosurface stuffing (dihedral angles 10.7°–164.8°) is a lattice method that fits this project.
7. **How the options feed the solver** (section 6).
   - The element in `crates/biomech/src/tissue/element.rs` already accepts arbitrary eight-corner hexahedra (`Brick::new`) with mean dilatation. So a parametric muscle can feed the solver in three ways:
     - (a) as a clean surface embedded in today's lattice, with no solver change;
     - (b) as a conforming, muscle-aligned hex mesh using the existing element;
     - (c) as a trivariate spline for isogeometric analysis (IGA), which needs a new element, an F-bar treatment for near-incompressibility (`elguedj2008`) and spline-surface contact.
   - Linear tetrahedra from fTetWild or TetGen lock under near-incompressibility and would need a mixed or F-bar form.
8. **Recommendation** (section 7). In order:
   - (1) Remesh the nine atlas bodies to even triangles, keeping attachment boundaries and volume, and run them in today's lattice.
   - (2) Build parametric versions of the biceps heads, brachialis and brachioradialis, written out as surfaces into the same lattice. This is an A/B test of the geometry alone.
   - (3) From the same parameters, build conforming hex meshes with template fibres, compared on the sub-cell problems (the biceps groove, folding near origins).
   - (4) Do IGA only if (3) shows the hex count needed is too costly.
   - Every version is scored on the same metrics: cross-section along length, volume, footprints, surface distance to the atlas, and shape under contraction.

## 1. What the atlas surfaces are like (computed here)

Raw release-4.0 meshes, duplicates welded. "Smallest angle" is each triangle's smallest interior angle.

| Muscle (file) | Triangles | Area cm² | Edge 1st / 50th / 99th percentile, max (mm) | Triangles with smallest angle < 10° / < 20° | Length along principal axis (mm) | Largest section (mm², at mm along) |
|---|---|---|---|---|---|---|
| Biceps long head (FJ1478) | 1,426 | 188.4 | 0.27 / 5.9 / 36.9, 48.9 | 49 % / 78 % | 352.5 | 788 at 172 |
| Biceps short head (FJ1512) | 1,856 | 166.2 | 0.15 / 4.2 / 32.1, 57.6 | 48 % / 78 % | 271.6 | 645 at 112 |
| Brachialis (FJ1486) | 1,746 | 209.3 | 0.31 / 4.9 / 34.3, 105.8 | 45 % / 74 % | 225.6 | 699 at 98 |
| Brachioradialis (FJ1487) | 4,874 | 193.8 | 0.28 / 3.8 / 20.4, 34.1 | 54 % / 81 % | 350.4 | 627 at 208 |

- **Contact.** The tissue arm checks contact between bodies at surface vertices and triangle centres (`tissue/mesh_contact.rs`). A neighbour can sink between two vertices 30–100 mm apart without being detected **(judgement)**. Even triangles of edge `e` bound that gap by about `e`.
- **Triangle counts for even edges** (computed here: area ÷ (√3/4 · e²)):

| Edge e | Biceps long | Biceps short | Brachialis | Brachioradialis | Vertices, four muscles |
|---|---|---|---|---|---|
| 4 mm | 2,719 | 2,399 | 3,022 | 2,798 | ≈ 5,500 |
| 3 mm | 4,834 | 4,265 | 5,372 | 4,974 | ≈ 9,700 |
| 2 mm | 10,876 | 9,596 | 12,086 | 11,191 | ≈ 21,900 |

  The nine bodies now carry 9,578 surface vertices in all (`p1-solver-performance.md`). At 3 mm the four muscles alone would carry about as many. Contact cost grows with the vertex count, so 3–4 mm is the sensible first target on 8 mm cells: two or three vertices per cell edge **(judgement)**.
- **Volumes against measurement** (computed here; the atlas volumes include tendon):

| | Atlas | Holzbaur 2007, young, mixed sex (n 10) | Vidt 2012, older (n 18; men / women) |
|---|---|---|---|
| Biceps, both heads | 169.5 cm³ (95.5 + 74.0) | 143.7 ± 68.7 | 142.8 ± 50.6 (178.7 / 97.9) |
| Brachialis | 76.7 | 143.7 ± 63.7 | 96.7 ± 25.1 (111.0 / 78.9) |
| Brachioradialis | 79.1 | 65.1 ± 36.0 | 41.7 ± 16.5 (54.2 / 26.1) |

  Relative to the measured means, the atlas brachialis is about half the young adults' mean and the atlas brachioradialis is above it. Brachialis to brachioradialis is 1 : 1.03 in the atlas, against 2.2 : 1 (Holzbaur) and 2.3 : 1 (Vidt) *(computed here)*. If the atlas's volumes are kept, the atlas's distribution of strength between the flexors is kept too. A parametric model can instead be set to a measured volume per muscle **(judgement)**. (Source rows: `b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv`, `g_vidt2012_table3_older_adult_muscle_volumes.csv`.)

## 2. Parametric shape representations

### 2.1 Swept centreline with cross-section contours

**What it is.** A centreline curve c(s), a frame along it, and at each s a closed cross-section contour. The contour can be:
- an ellipse: centre, two semi-axes and an angle;
- a radial Fourier series r(θ) = a₀ + Σₖ (aₖ cos kθ + bₖ sin kθ) about the centroid;
- a closed periodic B-spline.

The contour's parameters are themselves splines in s.

**Precedents.**
- **Ng-Thow-Hing & Fiume 2002** (`ngthowhing2002`, full):
  - They fitted B-spline solids to Visible Human contour stacks of soleus and gastrocnemius.
  - The centreline runs through the contour centroids. w (the radial parameter) runs from the axis to the boundary. The other two parameters run around the contour and along the axis.
  - They used degree 2 around and along, and degree 1 radially. Arc-length parametrisation along the axis avoided twisting.
  - Their profile-curve modeller adds origin, insertion and mid-section curves, with Bloomenthal's rotation-minimising frame along the axis.
  - Two limits, in their own words: fibres built from contour data "do not match muscle architecture observed in real muscle" (their Figure 2, posterior soleus); and B-spline solids cannot "inherently model branching structures", for which they suggest subdivision solids.
- **Blemker & Delp 2005** (`blemker-delp-2005`, full):
  - Hex meshes were made in TrueGrid by mapping a cube-shaped template mesh so that "each slice of the mesh corresponds to an outline in the segmentation". Slice edges were projected onto the outline and the internal nodes smoothed.
  - Surface error against MR at 55° hip flexion was 1.7–5.2 mm.
  - Runs took 5–10 CPU hours.
- **Zhou & Lu 2005** (`zhou2005`, full, methods and examples):
  - A NURBS surface of a Visible Human muscle belly, cubic with 56 control points, was "shrunk" onto its centreline to make a trivariate solid of 63 control points (189 degrees of freedom), then simulated as an active fibre-reinforced solid.
  - Fibres were the tangents of the parametric curves.
  - Their κ/μ is only 50 (500 against 10 N/cm²). Locking at this project's κ/μ ≈ 2 × 10⁴ is not addressed.
- **Gilles & Magnenat-Thalmann 2010** (`gilles2010`, full):
  - A medial-axis representation with radii, sampled at 8 mm, stores a muscle 14 times more compactly than its surface, at an error of 0.61 ± 0.65 mm.
- **Patient-specific vessels for IGA** (`zhang2007-vascular`, abstract) and **swept-volume IGA** (`aigner2009`, abstract): sweep a cross-section along a guiding curve into an analysis-ready NURBS volume.

**How well a sweep fits the atlas** (computed here).
- **Method.**
  - Slices every 5 mm square to the mesh's principal axis.
  - The largest loop of each slice, sampled by 72 rays from its centroid, fitted with K harmonics.
  - Then each coefficient sequence was fitted along the length with a clamped cubic B-spline of n control points (least squares). The centroids were kept exact and counted as 2 numbers per control point.
- **Simplifications.** A straight axis, not a swept curve. The radius is measured along rays, so it overstates the normal distance on oblique parts.

| Muscle | Sections not star-shaped about the centroid | Per-section RMS (max) at K = 2 | K = 4 | K = 8 | Whole muscle, K = 4, n = 10: numbers, RMS (max) | K = 6, n = 16 |
|---|---|---|---|---|---|---|
| Biceps long head | 0 of 71 | 0.54 (5.2) mm | 0.29 (4.1) | 0.14 (2.7) | 110, 0.65 (9.3) mm | 240, 0.47 (8.4) |
| Biceps short head | 7 of 54 | 1.15 (6.0) | 0.61 (3.5) | 0.34 (2.8) | 110, 0.69 (3.7) | 240, 0.53 (3.5) |
| Brachioradialis | 6 of 70 | 0.94 (7.0) | 0.58 (5.6) | 0.32 (4.2) | 110, 0.68 (4.8) | 240, 0.45 (5.0) |
| Brachialis | **27 of 45** | 1.40 (8.2) | 0.94 (6.3) | 0.39 (3.1) | 110, 2.29 (14.0) | 240, 1.71 (12.5) |

Per-section figures are over the star-shaped sections only. The whole-muscle figures are over all sections.

**Reading.**
- An ellipse (K = 2) leaves 0.5–1.2 mm RMS on the fusiform muscles. Four harmonics halve that.
- Along the length, 10–16 control points suffice. More barely help, because the largest errors (4–9 mm) sit at the ends, where a straight-axis slice cuts the tendon obliquely **(judgement: a curved centreline and end caps would remove most of these)**.
- About 110–240 numbers describe a muscle to about the atlas's own precision. A median edge of 4–6 mm with slivers is no finer than 0.5 mm **(judgement)**.
- Brachialis is not a tube. It lies on the humerus over 36 cm² (tissue report) with a crescent section. A radial series about a centroid cannot represent it.

**Variants for awkward shapes (judgement).**
- **Closed periodic spline contours** with points matched between slices by arc length from a landmark: the method of `ngthowhing2002` and `blemker-delp-2005`. These handle any simply connected section, crescents included.
- **A block parametrisation** for broad-origin muscles such as brachialis, the triceps medial head and supinator:
  - u runs along the muscle;
  - v runs across the origin's width;
  - w runs from the bone face to the superficial face or aponeurosis.

  This is Blemker & Delp's cube template used as a cube. It carries the origin footprint as the face w = 0, and it gives the pennate fibre template directly (section 3).
- **Branching** (biceps long and short heads joining a common distal tendon; triceps heads): use one patch per head, plus a patch for the shared tendon and internal aponeurosis, tied over a shared face. The anatomy to encode is in R10b:
  - the heads join at mid-arm in 59 % (`szewczyk2022`);
  - an internal tendon 63.8 × 12.0 mm (`walton2015`);
  - an internal aponeurosis over 34 ± 4 % of the long head's length (`asakawa2002jmmb`, abstract).

### 2.2 NURBS and trivariate spline volumes

- **Definition.** A tensor-product spline x(u,v,w) = Σ Nᵢ(u)Nⱼ(v)Nₖ(w) Pᵢⱼₖ, rational if weighted. A swept-section model becomes one by sampling the sweep and fitting the control points. Ng-Thow-Hing's "continuous volume sampling function" (`ngthowhing2002`) is exactly this. Martin, Cohen & Kirby 2009 fit a single trivariate B-spline through harmonic coordinates (`martin2009`, abstract).
- **What it gives.**
  - Exact smooth geometry, C¹ or better for degree ≥ 2.
  - Intrinsic muscle coordinates (u along the fibres, v and w across).
  - The fibre direction as a derivative, ∂x/∂u or a template pushed forward (`zhou2005`).
  - A direct path to IGA (section 6).
- **Costs and limits.**
  - Tensor-product patches do not branch. Multi-patch with conforming or tied interfaces is needed (`ngthowhing2002`; `aigner2009` builds multi-patch sweeps).
  - The "shrink to the centreline" construction (`zhou2005`, `ngthowhing2002`) has a zero Jacobian on the axis. That is harmless for drawing but gives degenerate elements for analysis **(judgement)**. The usual cure is an O-grid of five patches, a square core and four outer blocks, which the swept-volume literature uses for tubes (`aigner2009`, abstract level only).
- **The earlier arm-scale precedent.** An Iowa thesis built 28 arm muscles as isogeometric "tensor-product rods" with harmonic coordinates and NURBS, with fibres as parametric lines (`boss2012`, abstract). No validation numbers were read.

### 2.3 Subdivision surfaces and solids

- **Surfaces.** Catmull–Clark subdivision (`catmull1978`, not read) gives a smooth limit surface from a coarse quad control cage of any topology, so branching is no problem. Two uses:
  - as the shape-editing cage (a few hundred control points per muscle);
  - as the analysis basis for **thin membranes**, as in subdivision thin-shell finite elements (`cirak2000`, not read).

  The second is the natural representation for the deep fascia sleeve, septa, aponeuroses and skin that R10a ranks highest **(judgement)**.
- **Solids.** Catmull–Clark solids have been used directly as IGA bases (`burkhart2010`, not read). That is the branching-capable answer Ng-Thow-Hing pointed to.
- **Cost.** Irregular points (extraordinary vertices) need special quadrature. No muscle simulation on subdivision solids was found.

### 2.4 Statistical shape models and template fitting

- **Statistical shape models.**
  - Calf only:
    - triceps surae, 36 adults (`lindemann2025`, abstract): landmark-free generalised Procrustes surface analysis. PC1 (width, thickness) explains 27.2–42.3 % and PC1–10 explain 69–79 %. Age and sex effects appear on PC1 and PC2. Data on Figshare, licence not verified.
    - soleus in cerebral palsy (`binghouth2022`, abstract).
    - a combined shape and fibre-orientation model of medial gastrocnemius from DTI (`binghouth2025`, abstract).
  - Cuff fibre atlases, built separately by sex because a mixed-sex atlas would not register (`zhang2025-cuffatlas`, R10b).
  - **No statistical shape model of biceps, brachialis, brachioradialis or triceps was found.**
- **Template fitting.**
  - `gilles2010` (full), Table 3, mean error against expert segmentations of 21 hip and thigh muscles in 7 subjects:

    | Step | Error ± SD |
    |---|---|
    | Attachment wrapping only | 24.7 ± 22.6 mm |
    | Skinning by joint angles | 5.75 ± 5.68 mm |
    | Generic shape parameters | 5.48 ± 5.82 mm |
    | Plus contact between neighbouring muscles | 3.79 ± 3.68 mm |
    | Plus image forces | 1.58 ± 1.92 mm (about 8 min) |
  - `fukuda2024` (registered, full) builds arm segmentations by free-form deformation of a 24-element template.
  - `modenese2020` (abstract) generates fibre sets automatically from a surface plus attachment areas: a parallel template, 100 fibres, about 20 ms per muscle.
- **For personalisation (judgement).** The parameters that matter are:
  - length (scaling with the segment);
  - volume (Holzbaur's volume fractions; `akagi2010`'s regression on thickness, arm length, age and sex, R10b);
  - footprint placement on bone landmarks (R7, R10b);
  - a few cross-section modes.

  The first three have data now. The fourth needs a shape model that does not yet exist for the arm. A parametric muscle exposes exactly these as named numbers. A remeshed atlas does not.

### 2.5 Implicit and signed-distance shapes

- **Definition.** The shape is a level set of a function: an analytic blend of primitives, or a sampled signed-distance field.
- **Good for:** inside tests and contact (the tissue arm already uses signed-distance grids for bones and winding numbers for inside tests; `jacobson2013-winding`); smooth unions such as two heads blending into one tendon; offset layers (a fascia sleeve of fixed thickness, a fat layer).
- **Precedent.** Implicit skinning in graphics (`vaillant2013`, not read).
- **Poor at:** giving coordinates along and across the muscle, so fibres, footprints and personalisation all need a second structure **(judgement)**.
- **Recommended role.** A derived product of the parametric model for contact and layering, not its primary form.

### 2.6 Comparison

| Representation | Numbers per muscle (order) | Branching | Fibre coordinates built in | Personalise by | Feeds lattice | Feeds hex or tet | Feeds IGA |
|---|---|---|---|---|---|---|---|
| Atlas surface, remeshed | 10³–10⁴ vertices | any | no (Laplacian solve) | free-form deformation only | yes, directly | via fTetWild or TetGen | no |
| Swept centreline plus Fourier or spline sections | 10²–10³ (computed here: 110–240) | multi-patch | u along, θ around, r radial | length, volume, section modes | sample to surface | O-grid sweep gives hexes | fit gives NURBS |
| Block (cube) parametrisation | 10²–10³ | multi-patch | u along, v across, w deep | footprint size and place, thickness | yes | direct hex | direct |
| Trivariate B-spline or NURBS | 10²–10³ control points | multi-patch | yes | control points or derived parameters | yes | yes | yes, natively |
| Subdivision surface or solid | 10² cage points | yes | surface no, solid partly | cage | yes | surface to tets | subdivision IGA (research stage) |
| Statistical shape model | mean plus k modes | as template | inherits the template | mode weights | yes | yes | if the template is a spline |
| Implicit or signed distance | grid or primitives | yes | no | primitive parameters | inside test only | via isosurface stuffing | immersed only |

## 3. Fibre architecture from the parametrisation

- **Template mapping** (`blemker-delp-2005`, full).
  - Four templates live in the unit cube as rational quadratic Bézier curves interpolated between attachment control curves:
    - parallel: one set;
    - pennate: attachments on opposite faces;
    - curved: attachments on the same side;
    - fanned: four sets.
  - For an integration point, invert the mesh map to template coordinates, find the template fibre through it by least squares, and map its tangent forward: fibdir_target = ϕ(fibdir_template).
  - In a parametric muscle the map ϕ is the parametrisation itself, so no inversion or search is needed: the fibre at (u,v,w) is ∇ϕ · t(u,v,w)/|…| **(judgement)**.
  - Internal tendons become sheets in parameter space: for example, the face v = ½ over the distal third for the biceps internal aponeurosis. A pennate template then starts its fibres on them.
- **Laplacian and streamline fields.**
  - Laplacian fields: `choi2013-laplacian-fascicles` (abstract), already the basis of `tissue/fibre_field.rs`.
  - CFD streamlines: `inouye2015`, abstract.
  - Rule-based Laplace–Dirichlet coordinates from cardiac modelling: several harmonic coordinates, along, across and through the wall, combined by rules into a fibre angle field (`bayer2012`, not read).
  - These need no parametrisation and work on any mesh. But they send fibres from attachment to attachment and cannot produce pennation about an internal sheet unless the sheet is a boundary condition (`bodies-from-surfaces.md`, "What this model leaves out").
  - With a parametric muscle, the parameters themselves are harmonic-like coordinates (`martin2009`, abstract), and the rule-based approach applies directly **(judgement)**.
- **DTI-based fields.**
  - The arm: none with numbers for the elbow muscles (R10b). The forearm was traced by DTI at 3 T (`froeling2012`, abstract). FCR and FDP in children and young adults are in figures only (`joshi2025`, R10b).
  - The method is best developed for the calf. Anatomically constrained tractography that ends fascicles on the aponeuroses (`bolsterlee2018`, abstract, soleus fascicles 37 ± 8 mm, 31 ± 3°, curvature 17 ± 4 /m in six adults) has test–retest ICCs of 0.81 for fascicle length and 0.73 for pennation (`bolsterlee2019`, abstract).
  - Until arm DTI exists, DTI can validate the method on the calf but cannot supply the arm's fields.
- **Digitised architecture as truth.**
  - The Agur laboratory digitises every fibre bundle (`ravichandiran2009`, `lee2015-pa`, `mcgee2026`, `campisi2023`; R10b), and its soleus work was the data behind Ng-Thow-Hing's fibre-set solids (`agur2003`, not read; `ngthowhing2002`).
  - Fibre-set solids interpolate between digitised fibres (bilinear between four neighbouring fibre curves) and so reproduce the measured architecture by construction.
  - The point clouds are on request only (R10b).
- **What this means here (judgement).** A parametric muscle lets the fibre field be chosen per muscle:
  - parallel or curved template for the biceps heads and brachioradialis belly;
  - pennate from the bone face to the superficial aponeurosis for brachialis (pennation 9° relaxed, `herbert1995`, R10b);
  - pennate about the internal aponeurosis for the distal biceps.

  The current Laplacian field runs from origin to insertion. It gives brachialis a 23.0° mean angle to the line and triceps lateral 44.3° (tissue report), with no sheet to spread the load from the broad origin, which R10b section 4 links to the folding.

## 4. Data that could drive and validate the shapes

Licence policy (shared brief): cite anything; derived values may feed the model; verbatim copies of share-alike (SA) or non-commercial (NC) material stay git-ignored. "Commit" below means whether derived numbers, or the data itself, may be committed.

| Data | What it gives for shape | Licence | Derived numbers committed? | Data itself committed? | Read |
|---|---|---|---|---|---|
| BodyParts3D 4.0 (`bodyparts3d-licence`) | the current surfaces | CC BY 4.0 | yes | yes, with attribution and a change notice; remeshed or fitted surfaces are adaptations and stay CC BY 4.0 (`LICENSE-AND-ATTRIBUTION.md`) | full |
| Stuttgart upper-arm FE data (`kneifl2023-darus`) | node and element meshes of biceps, brachialis, brachioradialis, triceps and anconeus from the Visible Human Male; a second, independent geometry [corrected: a simulated data set, for comparing simulations only]. Tet counts 52,188–272,313 per muscle (`avci-rohrle-2024`) | CC BY 4.0 (DaRUS landing page, read this round) | yes | yes, with attribution (7.1 GB: extract the meshes only) | landing page |
| Visible Human (`vhp-nlm-terms`, `nlm-vhp-terms`) | cryosections every 1 mm (male), CT, MRI; no segmentation | NLM Terms and Conditions: credit "Courtesy of the U.S. National Library of Medicine", no endorsement | yes | own segmentations probably yes, with the credit (lead's judgement already noted in the registry) | full |
| OpenArm 1.0 and 2.0 (`openarm_simtk`) | volumetric ultrasound of the arm at 30, 60 and 90° and three loads; biceps (and humerus) ground-truth segmentations | CC BY 4.0 | yes | yes | full |
| Holzbaur 2007 (`holzbaur2007vol`) | upper-limb muscle volumes (33 rows in the committed Table 2) in 10 young adults (MRI), and volume fractions | publisher copyright; author-lab copy | yes (already committed as numbers) | no | full |
| Vidt 2012 (`vidt2012`) | the same in 18 older adults, by sex | PMC author manuscript | yes (already committed) | no | full |
| Kobayashi 2026 (`kobayashi2026`) | MRI cross-sections every 1 % of length, biceps, brachialis and brachioradialis, 21 adults | CC BY | yes, once read | yes | abstract (HTTP 403 to fetchers) |
| Hallock 2018 (`hallock2018`) | biceps cross-section deformation with angle and load (OpenArm paper) | IEEE; data CC BY | yes | data yes | full |
| Zhong 2008, Akagi 2011, Pappas 2002 (registered) | contraction strains, thickness and width change, non-uniform shortening | publisher | yes | no | full, abstract, full |
| NICT upper-limb MRI (`fukuda2024`) | 88 men, 22 elements segmented: the only route to an arm shape model | article CC BY 4.0; data on request | terms to be agreed | terms to be agreed | full |
| MULTIS cadaver limbs (`schimmoeller2020`) | raw CT and MRI of 9 whole arms, unsegmented, with donor data | CC BY 4.0 (with a use agreement) | yes | yes | registry (R10b) |
| Visible Korean (`shin2012-vkh`) | 286 muscle surfaces in a 3-D PDF | article CC BY-NC 3.0; meshes have no stated licence | yes (derived values only) | no | full |
| Z-Anatomy (`z-anatomy`) | derived from BodyParts3D | CC BY-SA 4.0 | yes (derived values only) | no (git-ignored at most) | registry |
| Kerkhof 2018 forearm (`kerkhof2018`) | 7 T MRI and CT of one forearm, STL | MorphoSource licence not verified | yes | no, until verified | abstract |
| Agur-lab digitisations (`lee2015-pa`, `ravichandiran2009`, `mcgee2026`, `campisi2023`) | fibre-bundle point clouds | on request; terms unknown | numbers from papers, yes | unknown | abstract or full (R10b) |
| Lindemann 2025 triceps surae (`lindemann2025`) | method and calf statistical shape model data | article CC BY 4.0; Figshare licence not verified | yes | check first | abstract |
| Modenese 2020 (`modenese2020`) | hip surfaces plus attachment point clouds, fibre code | article CC BY 4.0; repository licence not stated | yes | no, until a licence is found | abstract |

What is missing for the four muscles:
- an open cross-section profile along the length (`kobayashi2026` is the lead; a manual download by the owner is needed, as R10b already asks);
- the brachialis origin footprint (R10b);
- any upper-limb shape statistics;
- arm DTI with numbers.

## 5. Remeshing the atlas surfaces to even triangles

### 5.1 Method

- **Isotropic remeshing** (`botsch2004`, not read; the standard algorithm). For a target edge length L, repeat 5–10 times:
  1. split edges longer than 4/3 L;
  2. collapse edges shorter than 4/5 L;
  3. flip edges to bring vertex valences towards 6;
  4. smooth each vertex tangentially;
  5. project it back to the original surface.

  The projection keeps the shape. Tangential-only smoothing keeps volume to first order **(judgement)**.
- **Keeping what matters, in this project's terms (judgement).**
  1. Weld duplicates and drop specks first. The atlas long head has 336 duplicate vertices and 3 components (`quality.csv`). The builder already does this.
  2. **Attachments.** Compute each attachment's contact patch on the original surface by the builder's rule (2 mm reach, `tissue-spec.toml`), trim it by the measured footprint, and mark its boundary loop as feature edges. Feature edges are only split or collapsed along themselves and their vertices slide only along the loop. Then the footprint area is preserved to within one triangle row, about L × perimeter.
  3. **Volume.** After remeshing, restore the enclosed volume exactly with the builder's own move, one common normal offset of the free vertices (tissue report, "Shapes free of overlap"). Report the offset. It should be a few hundredths of a millimetre.
  4. **Overlap.** Remesh before the overlap-free step (I46), so that the step works on even triangles.
  5. **Grading.** Use a uniform L first. Curvature-adaptive L, finer at tendons, is a later refinement. The atlas biceps tendon is about 5 mm across (`bodies-from-surfaces.md`), so L ≤ 2 mm there.
- **Field-aligned quad remeshing** (Instant Meshes, `jakob2015`; QuadriFlow, `huang2018`; neither read). This gives quads aligned to curvature or to a chosen direction field. Aligned with the fibre direction it yields a structured-looking surface, a step towards a hex mesh. It is not needed for the lattice **(judgement)**.
- **Tetrahedral meshing.**
  - TetWild and fTetWild (`hu2018`, `hu2020`). fTetWild (abstract) meshed 98.7 % of the Thingi10k models in under 2 minutes. It is robust to bad input, but it no longer guarantees that every input triangle is in the output.
  - TetGen (`si2015`, not read): constrained Delaunay with quality bounds.
  - Isosurface stuffing (`labelle2007`, abstract): tets on a body-centred cubic (BCC) lattice cut to an implicit surface, with dihedral angles guaranteed between 10.7° and 164.8°. It is the tetrahedral cousin of the present lattice, and the meshing method closest to the Teran–Sifakis line already cited by the book (`teran2005`, which embedded Visible Human muscles in a BCC lattice).

### 5.2 Tools and licences

Licence files were read for each, through the GitHub licence API, the raw files or crates.io, on 2026-11-17.

| Tool | What it does | Licence | Language | Note |
|---|---|---|---|---|
| `remesh` crate 0.0.5 | isotropic remeshing (split, collapse, flip, smooth, project), QEM mode | MIT or Apache-2.0 | Rust | experimental; its to-do list notes "smooth + projection sometimes causes overlaps" |
| `baby_shark` 0.3.12 | isotropic remeshing with projection, voxel remeshing, decimation | MIT | Rust | no tet meshing |
| `halfedge` 0.3.0 | half-edge structure, subdivision, decimation, parametrisation | MIT or Apache-2.0 | Rust | |
| `quadrs` 1.0.0 | quad remeshing after Instant Meshes | MIT | Rust | experimental |
| `axiolid-refine` 0.3.4 | isotropic remeshing, fairing, subdivision | MPL-2.0 or commercial | Rust | |
| `curvo` 0.3.3 | NURBS curves and surfaces | MIT | Rust | no volumes |
| `truck` (truck-modeling 0.6) | B-rep CAD with NURBS | Apache-2.0 | Rust | |
| `delaunay` 0.8.4 | d-dimensional Delaunay with exact predicates | BSD-3-Clause | Rust | a basis for one's own tet mesher |
| `tritet` 3.4 | wraps Triangle and TetGen | MIT without TetGen; **AGPL-3.0 with the `with_tetgen` feature** | Rust and C | its README warns it is not thread-safe |
| PMP library | isotropic remeshing (Botsch–Kobbelt), smoothing, subdivision | MIT | C++ | a reference implementation |
| OpenMesh | half-edge processing | BSD-3-Clause | C++ | GitHub repository not found (hosted by RWTH); licence from memory, not re-checked |
| Geogram | remeshing (CVT), Delaunay 3-D | BSD-3-Clause | C++ | |
| Instant Meshes | field-aligned quad or triangle meshes | BSD-3-Clause | C++ | |
| QuadriFlow | quad remeshing | BSD-3-Clause style | C++ | |
| fTetWild | robust tet meshing | MPL-2.0 | C++ | can be run offline as a tool; its output meshes are not covered by MPL |
| TetWild | robust tet meshing | MPL-2.0 core with GPL-3.0 parts | C++ | |
| TetGen | quality constrained-Delaunay tets | AGPL-3.0 (commercial licence otherwise) | C++ | do not link into Apache-2.0 code |
| libigl | geometry processing | MPL-2.0 core, GPL parts | C++ | |
| CGAL | remeshing, tet meshing | GPL-3.0 or LGPL by package, or commercial | C++ | |
| Netgen | tets | LGPL-2.1 | C++ | |
| mmg | tet remeshing, adaptation | LGPL-3.0 | C | |
| Quartet (Bridson's isosurface-stuffing-like mesher) | BCC tets cut to a level set | ISC (GitHub) | C++ | |

**Reading (judgement).**
- Botsch–Kobbelt is a few hundred lines. The two permissive Rust crates show it is practical, and the PMP library is a permissive reference. Writing it in `arm_builder` (Apache-2.0) is the cleanest route.
- For tets, run fTetWild offline as a cross-check, or write isosurface stuffing on the existing lattice. Do not link TetGen.

### 5.3 What remeshing fixes, and what it does not

- **Fixes:**
  - contact gaps between sparse vertices;
  - sliver triangles in contact normals and in the rendering of stresses;
  - uneven surface sampling in the filled-fraction and winding-number queries.
- **Does not fix (judgement).** Features smaller than a lattice cell still move with the cell: the short head's groove, the 5 mm tendon, the supinator thinner than 5 mm. The surface rides inside 8 mm cells whatever its triangles. Only a finer or muscle-aligned body (section 6) changes that.

## 6. How each option feeds the simulation methods

| | Lattice (today: trilinear cubes, filled fractions, embedded surface) | Conforming hexahedra | Tetrahedra | IGA (trivariate splines) |
|---|---|---|---|---|
| From the remeshed atlas | directly. No solver change. Better contact sampling | no structured route; a hex-dominant mesher would be needed (not surveyed) | fTetWild or TetGen | none (would need a volumetric fit, as in `martin2009`) |
| From a parametric muscle | sample the sweep to an even surface, then as above | **direct**: a structured O-grid or block, one element per parameter cell, fed to `Brick::new` (general eight corners, mean dilatation, already in `element.rs`) | via its surface, as above | **direct**: the fitted solid is the analysis basis (`hughes2005`, abstract) |
| Fibres | Laplacian on the lattice (`fibre_field.rs`) | template pushed forward through the map (section 3) | Laplacian or template via the inverse map | the template or ∂x/∂u at each quadrature point (`zhou2005`) |
| Near-incompressibility (κ/μ ≈ 2 × 10⁴ here) | mean dilatation per cube | mean dilatation (the same code). Trilinear hexes also stiffen in bending when thin, which is not covered by mean dilatation (judgement) | linear tets lock: a mixed (u–p), F-bar or averaged-nodal-pressure form is needed, or quadratic tets | F-bar or B-bar projection for higher-order NURBS (`elguedj2008`, abstract); not addressed in `zhou2005` |
| Contact | surface vertices against frozen planes (`mesh_contact.rs`) | the same, on the mesh's outer faces | the same | spline-surface contact (`delorenzis2014`, not read); new code |
| Sub-cell features | not resolved below about one cell | resolved if the mesh has two or more elements across the feature | resolved | resolved, smoothly |
| Size, for the biceps long head | 1,413 cubes at 5 mm (tissue report); 134–541 per body at 8 mm (P1) | e.g. 4 × 4 across × 44 along ≈ 700 hexes, sections 6–8 mm across (computed here from the 788 mm² peak section and 353 mm length) | 52,000–272,000 linear tets per muscle in the Stuttgart model (`avci-rohrle-2024`) | 63 control points for a belly in `zhou2005`; about 10³ for a full muscle with tendon (judgement) |
| New code | the remesher only | mesh builder, attachment and tie by face, fibre template | element (mixed or F-bar) and mesher interface | element, quadrature, F-bar, spline contact, patch coupling |

Further notes:
- **IGA's gain.** Higher-order smooth bases give more accuracy per degree of freedom on smooth problems (`hughes2005`, abstract). The exact surface removes the staircase and embedding questions.
- **IGA's cost.** Near-incompressibility needs F-bar or B-bar, which the literature calls effective for any degree but costly in its global form (`elguedj2008`, abstract; noted in the search summary of a 2023 follow-up). Contact between spline surfaces is a research area in its own right (`delorenzis2014`). Multi-patch coupling is needed at every branch.
- **No error-against-DOF study for muscle was found** comparing IGA with hex or tet meshes. That number is unknown and would have to be measured here.
- **A middle route that needs no parametrisation.** Raise the lattice itself to quadratic B-spline cells: the finite cell or immersed IGA methods (`schillinger2015`, not read; `elbadry2025`, abstract). This keeps the embedded atlas or remeshed surface and the lattice machinery and gives C¹ fields.
  - Its costs are ill-conditioning from small cut cells, which `elbadry2025` handles with fictitious-domain penalisation and diagonal scaling (the matrix became "nearly singular" at degree 6 without them), and the same locking question.
  - It is a solver-side option for the other R12 rounds, not a geometry one **(judgement)**.

## 7. Recommendation

### 7.1 Plan

1. **Remesh all nine atlas bodies** (small; no solver change).
   - Botsch–Kobbelt in `arm_builder`, written in Rust, with the PMP library or the `remesh` crate as a reference.
   - Target L = 3 mm, 2 mm on the thin tendons.
   - Footprint boundary loops kept as feature edges. Volume restored by the existing common normal offset.
   - The overlap-free step (I46) then run on the remeshed surfaces.
   - Run the 2 kg curl against today's version.
   - Expected: no contact misses between vertices, and the same volumes. Expected not to change: the groove and the folding, if their cause is the 8 mm cell.
2. **Parametric versions of four muscles, written out as surfaces into the same lattice.**
   - **Biceps long head and short head:** swept sections with closed periodic spline contours, or K = 4 Fourier where the section is star-shaped. Curved centreline with rotation-minimising frames. Separate patches, plus a shared distal patch carrying the internal tendon (63.8 × 12 mm, `walton2015`) and the free tendon at its measured section (22–23 mm², `blaker2026`, `smart2021`). The heads are fused over the lower half (`szewczyk2022`).
   - **Brachialis:** a block parametrisation. The bone face is the measured origin (to within about 25 mm of the joint, R10b) and the ulnar footprint (`kamineni2015-brachialis`, `cucchi2022`). The superficial face lies under the biceps.
   - **Brachioradialis:** swept, with the origin ending at 68.6 mm above the lateral epicondyle (finding `brachioradialis-origin-upper-end`) and the long flat tendon (2.4 × 6.7 mm, `blaker2026`).
   - **Fitting:** first to the remeshed atlas, to measure how far the parametrisation can reach (target ≤ 0.7 mm RMS, as computed here). Then a "data" variant set to measured volumes, footprints and thicknesses: Holzbaur or Vidt volumes by sex, R10b footprints, and the thickness in front of the humerus (`sato2021`, `attarieh2025`).
   - Same lattice, same solver, so any difference is due to geometry alone.
3. **Conforming hex meshes from the same parameters, with template fibres.**
   - An O-grid for the tubes and a block for brachialis, about 500–1,000 hexes each.
   - Fibre templates: pennate for brachialis and the distal biceps, parallel or curved elsewhere.
   - Attachments are faces of the parametrisation. Ties are shared faces.
   - Compare with the lattice at equal unknowns on the sub-cell problems: the short head's groove, the folds near the brachioradialis and ECRL origins (I44), and the I38 moment signs.
4. **IGA only if step 3 shows that resolving thin parts with hexes costs more than its gain.** It would need trivariate quadratic B-splines from the same parameters, F-bar, and spline contact. Until then, keep the spline parametrisation so the option stays open.
5. **Later tissues.** Fascia sleeve, septa, aponeuroses and skin as subdivision or spline *surfaces* (`cirak2000`) offset from the muscle parametrisation. Fat as an offset layer of a signed-distance field. This is where parametric construction does most to reduce dependence on BodyParts3D, which has none of these tissues (R10a).

### 7.2 Metrics for comparing every version against data

| Metric | How | Data | Pass mark (judgement) |
|---|---|---|---|
| Cross-section along the length | sections square to the curved centreline at every 1 % of length; normalised profile A(s)/A_max and the place of the peak | `kobayashi2026` (when obtained), `hallock2018` (peak at 46 %), atlas (biceps 41–49 %, computed here) | peak within ±5 % of length; RMS of the normalised profile ≤ 0.1 |
| Volume | enclosed volume; muscle part only (tendon split by the existing rule) | `holzbaur2007vol`, `vidt2012` by sex | within 1 % of the chosen target; target within 1 SD of the cohort |
| Footprint areas | contact patch by the 2 mm rule, trimmed to the measured footprint | R10b tables: conjoint coracoid 48.9 mm² (`chahla2018`), biceps insertion 48 / 60 mm² (`athwal2007`), brachialis ulnar 224 mm² (`kamineni2015-brachialis`), brachioradialis origin bounds | inside the source's 95 % CI, or ±20 % where no CI is given |
| Surface distance to the atlas | symmetric mean, 95th percentile and Hausdorff distance, both ways, vertex to surface | atlas (remeshed); and the Stuttgart Visible Human geometry (`kneifl2023-darus`) as a second subject, which gives the spread between subjects [corrected: it is simulation output, not a subject; use it only to compare simulations] | atlas-fit variant: mean ≤ 0.7 mm, 95th percentile ≤ 2.5 mm. Data variant: report it; no pass mark, since the atlas is one man |
| Thickness in front of the humerus | anterior ray from the humeral axis (R10b's method) | `sato2021`, `attarieh2025` | within the measured range for the target sex |
| Shape under contraction | at 30, 60 and 90° and three loads: mid-belly thickness and width change, section profile, principal strains in the mid-sagittal plane | `openarm_simtk` volumes (biceps), `zhong2008` (core −0.23 / +0.34), `akagi2011` (thicker and narrower), `pappas2002` (non-uniform shortening), `shi2008` (+10 % thickness at MVC) | right sign at every level; magnitude within 1 SD where an SD is given |
| Mesh quality (for the solver) | smallest triangle angle; edge-length spread; for hexes, the Jacobian at Gauss points and its ratio | — | 99 % of triangles above 25°; every Jacobian positive, ratio ≤ 10 |
| Cost | Newton iterations, factorisation size, wall time for the curl's first 12 steps (P1's protocol) | P1 baseline | reported, not passed or failed |

## 8. What is unknown

- No error-against-DOF comparison of lattice, hex, tet and IGA for an incompressible fibre-reinforced muscle was found. It must be measured here.
- No upper-limb muscle shape model exists in the open literature found. Personalising cross-section shape (as opposed to length, volume and footprints) has no data until `fukuda2024`'s set or new segmentations are obtained.
- Whether the groove and the folding come from the 8 mm cell or from the geometry and attachments: steps 1–3 are designed to separate these.
- How much of the atlas's 4–9 mm end error in the sweep fit is real anatomy and how much is the straight-axis slicing. It needs the curved-centreline fit.
- Licences still to check: the Figshare data of `lindemann2025`, the 3d-muscles repository (`modenese2020`), MorphoSource P419 (`kerkhof2018`).

## 9. Sources

New ids proposed for the registry. Existing ids used above are not repeated. Read depths are as defined at the top.

| Proposed id | Citation | DOI / URL | Licence (if known) | Read |
|---|---|---|---|---|
| ngthowhing2002 | Ng-Thow-Hing V, Fiume E (2002). Application-specific muscle representations. Proceedings of Graphics Interface 2002, 107–115 (pages per the proceedings, not checked) | https://graphicsinterface.org/proceedings/gi2002/gi2002-13 ; author copy https://www.dgp.toronto.edu/papers/vngthowhing_GI2002.pdf | not stated | full |
| ngthowhing1997 | Ng-Thow-Hing V, Fiume E (1997). Interactive display and animation of B-spline solids as muscle shape primitives. Computer Animation and Simulation '97, 81–97 | 10.1007/978-3-7091-6874-5_6 | publisher | not read |
| (not registered: no record or address confirmed) ngthowhing2001 | Ng-Thow-Hing V (2001). Anatomically-based models for physical and geometric reconstruction of humans and other animals. PhD thesis, University of Toronto | — | — | not read |
| agur2003 | Agur AMR, Ng-Thow-Hing V, Ball KA, Fiume E, McKee NH (2003). Documentation and three-dimensional modelling of human soleus muscle architecture. Clinical Anatomy 16:285–293 | 10.1002/ca.10112 | publisher | not read (author list from memory; check) |
| zhou2005 | Zhou X, Lu J (2005). NURBS-based Galerkin method and application to skeletal muscle modeling. Proceedings of the 2005 ACM Symposium on Solid and Physical Modeling, 71–78 | 10.1145/1060244.1060253 | © ACM | full (methods and examples) |
| boss2012 | Boss MJ (2012). Analysis-ready isogeometric model of skeletal muscles. MS thesis, University of Iowa | 10.17077/etd.j7imnnia | In Copyright, free to read | abstract |
| gilles2010 | Gilles B, Magnenat-Thalmann N (2010). Musculoskeletal MRI segmentation using multi-resolution simplex meshes with medial representations. Medical Image Analysis 14(3):291–302 | 10.1016/j.media.2010.01.006 ; author copy https://www.lirmm.fr/~gilles/papers/gilles_MEDIA10.pdf | Elsevier; author copy for non-commercial research | full |
| modenese2020 | Modenese L, Kohout J (2020). Automated generation of three-dimensional complex muscle geometries for use in personalised musculoskeletal models. Annals of Biomedical Engineering 48(6):1793–1804 | 10.1007/s10439-020-02490-4 ; PMC7280327 | CC BY 4.0 (article); repository licence not stated | abstract (page summary) |
| kohout2014 | Kohout J, Kukačka M (2014). Real-time modelling of fibrous muscle. Computer Graphics Forum 33(8):1–15 | 10.1111/cgf.12354 | publisher | not read |
| lindemann2025 | Lindemann I, Cieri RL, Clemente CJ, Dick TJM (2025). Landmark-free statistical shape modelling reveals effects of age and sex on whole muscle morphology among the triceps surae. Royal Society Open Science 12(4):250198 | 10.1098/rsos.250198 ; PMC11978459 | CC BY 4.0; data at Figshare 10.6084/m9.figshare.23896254.v1 (licence not verified) | abstract (page summary) |
| binghouth2022 | Bin Ghouth SG, Williams SA, Reid SL, Besier TF, Handsfield GG (2022). A statistical shape model of soleus muscle morphology in spastic cerebral palsy. Scientific Reports 12:7711 | 10.1038/s41598-022-11611-z | CC BY (journal; not checked) | abstract (search snippet) |
| binghouth2025 | Bin Ghouth S, Besier T, Handsfield G (2025). Statistical shape and fibre orientation model for muscle architecture characterisation of the medial gastrocnemius. Annals of Biomedical Engineering 53(12):3376–3388 | 10.1007/s10439-025-03866-0 | not checked | abstract (search snippet) |
| froeling2012 | Froeling M, Nederveen AJ, Heijtel DFR, Lataster A, Bos C, Nicolay K, Maas M, Drost MR, Strijkers GJ (2012). Diffusion-tensor MRI reveals the complex muscle architecture of the human forearm. Journal of Magnetic Resonance Imaging 36(1):237–248 | 10.1002/jmri.23608 | publisher | abstract |
| bolsterlee2018 | Bolsterlee B, Finni T, D'Souza A, Eguchi J, Clarke EC, Herbert RD (2018). Three-dimensional architecture of the whole human soleus muscle in vivo. PeerJ 6:e4610 | 10.7717/peerj.4610 | CC BY 4.0 (PeerJ) | abstract (search snippet) |
| bolsterlee2019 | Bolsterlee B, D'Souza A, Herbert RD (2019). Reliability and robustness of muscle architecture measurements obtained using diffusion tensor imaging with anatomically constrained tractography. Journal of Biomechanics 86:71–78 | 10.1016/j.jbiomech.2019.01.043 | publisher | abstract (search snippet) |
| inouye2015 | Inouye JM, Handsfield GG, Blemker SS (2015). Fiber tractography for finite-element modeling of transversely isotropic biological tissues of arbitrary shape using computational fluid dynamics. Proceedings of the Summer Computer Simulation Conference 2015, 1–6 | https://simtk.org/projects/m3lab_cfd4fea | code on SimTK (licence not checked) | abstract |
| bayer2012 | Bayer JD, Blake RC, Plank G, Trayanova NA (2012). A novel rule-based algorithm for assigning myocardial fiber orientation to computational heart models. Annals of Biomedical Engineering 40(10):2243–2254 | 10.1007/s10439-012-0593-5 | publisher | not read |
| asakawa2002jmmb (already registered; proposed here as asakawa2002) | Asakawa DS, Pappas GP, Drace JE, Delp SL (2002). Aponeurosis length and fascicle insertion angles of the biceps brachii. Journal of Mechanics in Medicine and Biology 2(3–4):449–455 | 10.1142/S0219519402000484 | publisher | abstract |
| hughes2005 | Hughes TJR, Cottrell JA, Bazilevs Y (2005). Isogeometric analysis: CAD, finite elements, NURBS, exact geometry and mesh refinement. Computer Methods in Applied Mechanics and Engineering 194(39–41):4135–4195 | 10.1016/j.cma.2004.10.008 | publisher | abstract |
| elguedj2008 | Elguedj T, Bazilevs Y, Calo VM, Hughes TJR (2008). B̄ and F̄ projection methods for nearly incompressible linear and non-linear elasticity and plasticity using higher-order NURBS elements. Computer Methods in Applied Mechanics and Engineering 197(33–40):2732–2762 | 10.1016/j.cma.2008.01.012 | publisher | abstract |
| aigner2009 | Aigner M, Heinrich C, Jüttler B, Pilgerstorfer E, Simeon B, Vuong A-V (2009). Swept volume parameterization for isogeometric analysis. Mathematics of Surfaces XIII, LNCS 5654:19–44 | 10.1007/978-3-642-03596-8_2 | publisher | abstract |
| martin2009 | Martin T, Cohen E, Kirby RM (2009). Volumetric parameterization and trivariate B-spline fitting using harmonic functions. Computer Aided Geometric Design 26(6):648–664 | 10.1016/j.cagd.2008.09.008 | publisher | abstract |
| zhang2007-vascular | Zhang Y, Bazilevs Y, Goswami S, Bajaj CL, Hughes TJR (2007). Patient-specific vascular NURBS modeling for isogeometric analysis of blood flow. Computer Methods in Applied Mechanics and Engineering 196(29–30):2943–2959 | 10.1016/j.cma.2007.02.009 | publisher | not read |
| delorenzis2014 | De Lorenzis L, Wriggers P, Hughes TJR (2014). Isogeometric contact: a review. GAMM-Mitteilungen 37(1):85–123 | 10.1002/gamm.201410005 | publisher | not read |
| schillinger2015 | Schillinger D, Ruess M (2015). The finite cell method: a review in the context of higher-order structural analysis of CAD and image-based geometric models. Archives of Computational Methods in Engineering 22(3):391–455 | 10.1007/s11831-014-9115-y | publisher | not read |
| elbadry2025 | Elbadry YT, Antolín P, Weeger O (2025). Immersed isogeometric analysis with boundary conformal quadrature for finite deformation elasticity. Archive of Applied Mechanics 95(9):219 | 10.1007/s00419-025-02924-2 ; PMC12399451 | CC BY 4.0 | abstract (page summary of the first 100,000 characters) |
| catmull1978 | Catmull E, Clark J (1978). Recursively generated B-spline surfaces on arbitrary topological meshes. Computer-Aided Design 10(6):350–355 | 10.1016/0010-4485(78)90110-0 | publisher | not read |
| cirak2000 | Cirak F, Ortiz M, Schröder P (2000). Subdivision surfaces: a new paradigm for thin-shell finite-element analysis. International Journal for Numerical Methods in Engineering 47(12):2039–2072 | 10.1002/(SICI)1097-0207(20000430)47:12<2039::AID-NME872>3.0.CO;2-1 | publisher | not read |
| burkhart2010 | Burkhart D, Hamann B, Umlauf G (2010). Iso-geometric finite element analysis based on Catmull-Clark subdivision solids. Computer Graphics Forum 29(5):1575–1584 | 10.1111/j.1467-8659.2010.01766.x | publisher | not read |
| vaillant2013 | Vaillant R, Barthe L, Guennebaud G, Cani M-P, Rohmer D, Wyvill B, Gourmel O, Paulin M (2013). Implicit skinning: real-time skin deformation with contact modeling. ACM Transactions on Graphics 32(4):125 | 10.1145/2461912.2461960 | © ACM | not read |
| botsch2004 | Botsch M, Kobbelt L (2004). A remeshing approach to multiresolution modeling. Proceedings of the Eurographics/ACM SIGGRAPH Symposium on Geometry Processing, 185–192 | 10.1145/1057432.1057457 | © ACM | not read |
| jakob2015 | Jakob W, Tarini M, Panozzo D, Sorkine-Hornung O (2015). Instant field-aligned meshes. ACM Transactions on Graphics 34(6):189 | 10.1145/2816795.2818078 | © ACM; code BSD-3-Clause | not read (licence file read) |
| huang2018 | Huang J, Zhou Y, Niessner M, Shewchuk JR, Guibas LJ (2018). QuadriFlow: a scalable and robust method for quadrangulation. Computer Graphics Forum 37(5):147–160 | 10.1111/cgf.13498 | code BSD-3-Clause style | not read (licence file read) |
| hu2018 | Hu Y, Zhou Q, Gao X, Jacobson A, Zorin D, Panozzo D (2018). Tetrahedral meshing in the wild. ACM Transactions on Graphics 37(4):60 | 10.1145/3197517.3201353 | code MPL-2.0 with GPL parts | not read (licence files read) |
| hu2020 | Hu Y, Schneider T, Wang B, Zorin D, Panozzo D (2020). Fast tetrahedral meshing in the wild. ACM Transactions on Graphics 39(4):117 | 10.1145/3386569.3392385 ; arXiv 1908.03581 | code MPL-2.0 | abstract |
| si2015 | Si H (2015). TetGen, a Delaunay-based quality tetrahedral mesh generator. ACM Transactions on Mathematical Software 41(2):11 | 10.1145/2629697 | code AGPL-3.0 or commercial | not read (licence read) |
| labelle2007 | Labelle F, Shewchuk JR (2007). Isosurface stuffing: fast tetrahedral meshes with good dihedral angles. ACM Transactions on Graphics 26(3):57 | 10.1145/1276377.1276448 | © ACM | abstract |
| remesh-0.0.5 (registered; proposed as sw-remesh-rs) | remesh crate 0.0.5 (eadf), isotropic remeshing in Rust | https://codeberg.org/eadf/remesh_rs ; https://crates.io/crates/remesh | MIT or Apache-2.0 | full (README and licence) |
| baby-shark-0.3.12 (registered; proposed as sw-baby-shark) | baby_shark 0.3.12 (dima634), geometry processing in Rust | https://github.com/dima634/baby_shark | MIT | full (README) |
| tritet-3.4 (registered; proposed as sw-tritet) | tritet 3.4 (cpmech), Triangle and TetGen wrappers for Rust | https://github.com/cpmech/tritet | MIT; AGPL-3.0 with `with_tetgen` | full (README licence section) |
| pmp-library (registered; proposed as sw-pmp) | PMP library (Sieger, Botsch), polygon mesh processing | https://github.com/pmp-library/pmp-library | MIT | licence only |
| geogram (registered; proposed as sw-geogram) | Geogram (Inria) | https://github.com/BrunoLevy/geogram | BSD-3-Clause | licence only |
| ftetwild (registered; proposed as sw-ftetwild) | fTetWild | https://github.com/wildmeshing/fTetWild | MPL-2.0 | licence only |
| tetgen (registered; proposed as sw-tetgen) | TetGen | https://github.com/tetgen/tetgen | AGPL-3.0 | licence only |

Existing ids updated by this round (the lead may merge):
- `kneifl2023-darus`: licence CC BY 4.0 and file list confirmed on the DaRUS landing page (arm_dataset.hdf5, 7.1 GB; load_data.py; README.md). The geometry is "modeled after the Visible Human Male dataset".
- `blemker-delp-2005`: the template-mapping method (cube template mapped slice by slice; four rational Bézier fibre templates; fibdir_target = ϕ(fibdir_template)) re-read this round, Methods, pp. 663–665.

The order of this file: the shared brief asks both for the Sources table "at the end" and for the report to end with the three planning sections. The table is placed just before those three sections so that they come last.

## 10. Proposed book chapters and sections

| Title | Principle it teaches | Prerequisites already in the book |
|---|---|---|
| **A muscle from a few numbers** (section in part "tissue", after "A muscle from its surface") | A shape as a centreline, a frame and a section per length. The volume of a swept section is the integral of its area when the centroid lies on the centreline (Pappus). A section as a Fourier series and what each harmonic does. How many numbers a muscle needs (the table of section 2.1 as the worked example) | `bodies-from-surfaces.md` (volume by filled fractions), `math/integrals.md`, `math/vectors.md` |
| **Even triangles** | Why sliver triangles and long edges matter: contact sampled at vertices, normals, interpolation. The four remeshing operations, and why projecting back keeps the shape. Keeping attachments as feature edges | `bodies-from-surfaces.md` (embedding), `contact.md` |
| **Coordinates that live in the muscle** | A parametrisation as a map from a cube to the muscle; its Jacobian, which must stay positive. Fibres as a template pushed forward by that map (Blemker & Delp). Internal tendon as a sheet in parameter space. Contrast with the Laplacian potential already taught | `deformation.md` (F, push-forward of a vector), `fibres.md`, `bodies-from-surfaces.md` (Laplacian fibres) |
| **Meshes that follow the muscle** | Conforming hexahedra from a parametrisation. The O-grid and why the "shrink to axis" map is singular. Locking under near-incompressibility in a bending bar, and how mean dilatation (already used) fixes volume locking but not shear stiffening | `elements.md`, `volume.md` (mean dilatation) |
| **Smooth elements** (later, only if step 4 happens) | B-spline bases as elements (isogeometric analysis): partition of unity, local support, continuity, refinement. Why near-incompressibility needs an F-bar projection | `elements.md`, the chapter above |
| **One muscle, many people** | Personalisation by named parameters (length, volume, footprints) and by shape modes (principal components). What data exists for each (volumes by sex, Holzbaur and Vidt; no arm shape model). The template-fitting error ladder of Gilles 2010 as the honest limit without images | the 1-D personalisation material in `muscle/`, the data appendix |

## 11. Proposed labs

| Lab | What the reader does | What it demonstrates | Rough size (WASM) |
|---|---|---|---|
| `section-fit` | Choose a muscle (biceps long head, short head, brachioradialis, brachialis), the number of harmonics K (0–12) and the number of control points along the length; watch the fitted surface over the atlas and a colour map of radial error | the error table of section 2.1; why brachialis fails (non-star sections highlighted); the Pappus volume against the mesh volume | about 70 sections × 72 rays, least squares with ≤ 24 unknowns; well under 10 ms per change |
| `remesh` | Set a target edge length (2–8 mm) and the number of iterations; toggle "keep footprint boundaries" | smallest-angle histogram before and after; Hausdorff distance and volume change; footprint area preserved or lost | 1,400 → about 5,000 triangles, 5–10 iterations; tens of ms per iteration |
| `fibre-template` | Pick a template (parallel, pennate, curved, fanned) and a parametric shape (straight tube, bent tube, block); compare with the Laplacian field of the existing `fibre-field` lab | template fibres pushed forward by ∇ϕ; the angle between template and Laplacian fibres; pennation about an internal sheet that the Laplacian field cannot make | a few thousand sample points; no solve beyond the existing Laplacian lab |
| `locking-bar` | Bend a nearly incompressible fibre-reinforced bar meshed by (a) trilinear hexes without mean dilatation, (b) with it, (c) quadratic B-spline elements with F-bar; vary κ/μ from 10 to 10⁵ and the elements across | volume locking and its cure; shear stiffening of thin trilinear hexes; that elements across a feature, not cell size, govern bending | ≤ 1,000 DOF per case; one Newton solve at a time, under a second |
| `muscle-o-grid` | Generate a hex mesh from a swept muscle with a chosen number of elements around and along; show Jacobian quality | the O-grid against the singular axis; element counts against the lattice (≈ 700 against 1,413 for the long head) | a mesh only, no solve |

## 12. Proposed Lean statements

**What can honestly be proved (definitions, invariants, small theorems).**
- **B-spline basics.** Cox–de Boor basis functions of degree p on a clamped knot vector are non-negative and sum to one on the parameter interval (partition of unity), with support on p + 1 knot spans. Consequence: a B-spline curve or solid lies in the convex hull of its control points.
- **A sufficient condition for a valid map.** If every Bernstein (Bézier) coefficient of the Jacobian determinant of a polynomial patch is positive, the Jacobian is positive on the whole patch. This follows from non-negativity and partition of unity of the Bernstein basis. (Positivity at the eight corners of a trilinear hex is *not* sufficient in general. That is a counterexample to state, not a theorem to prove.)
- **Area of a star-shaped Fourier section.** For r(θ) = a₀ + Σₖ₌₁ᴷ (aₖ cos kθ + bₖ sin kθ) with r > 0, the enclosed area ½∫₀^{2π} r² dθ equals π a₀² + (π/2) Σ (aₖ² + bₖ²). This is finite-sum orthogonality of the trigonometric functions, elementary for a finite K.
- **Volume of a swept section (Pappus form).** For a straight axis, V = ∫ A(s) ds (Cavalieri). For a curved centreline with a rotation-minimising frame and sections whose centroid lies on the centreline, V = ∫ A(s) ds also holds, provided curvature × section radius < 1 everywhere (no self-overlap). Without the centroid condition there is a correction term −κ(s) · (first moment of the section about the binormal axis).
- **Push-forward of fibres.** If ϕ is a C¹ map with det ∇ϕ > 0 and t a unit template field, then ∇ϕ t ≠ 0 everywhere, so the normalised fibre field is well defined. If t is tangent to a lateral face of the template, the pushed field is tangent to its image (fibres do not leave through the side). These are statements about definitions and the chain rule.
- **Discrete maximum principle for the fibre potential, in a restricted form.** For a graph Laplacian with non-negative edge weights and Dirichlet values 0 and 1, the solution lies in [0, 1]. The trilinear-brick discretisation in `fibre_field.rs` does not in general give non-negative weights, so the theorem covers only an M-matrix variant. Say so.

**What cannot be proved and must be tested.**
- That remeshing keeps volume, footprints and shape within the stated tolerances. These depend on the input mesh and are measured (section 7.2).
- That a fitted parametric surface is within a given distance of the atlas, or of a real arm.
- Convergence rates, error per degree of freedom, and absence of locking for the actual nonlinear muscle problem.
- Agreement with measured cross-sections, volumes or shape under contraction.
- Robustness of fTetWild or any mesher on the arm's surfaces.
