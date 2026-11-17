# R12b: thin structures, tendons and the interfaces between tissues

Research round R12 (simulation and modelling methods), topic b. Written on 2026-11-17 by one delegated research task. It answers three questions the tissue arm now raises:

1. How should the thin sheets still to be added be built: the deep fascia sleeve, the intermuscular septa, the aponeuroses, the joint capsule (built already, as a sheet of bricks) and the skin?
2. Is a rod (a 1-D Cosserat model) good enough for a tendon, given that the owner wants stresses inside every tissue?
3. How should bodies touch, slide and stick to each other, in one scheme that serves muscle against muscle, bone, fascia, fat and skin?

It builds nothing. No code, book chapter, plan, issue, ledger, specification or source registry was changed. No cargo was run. One small calculation in Python (the bending of one brick, section 1.5) was run in the session's own scratch directory and is reported as "computed here".

**How to read the labels.** They follow `r10a-connective-tissue.md`.

- `full`: the methods and the parts the numbers come from were read.
- `partial`: the named sections were read and the rest was not.
- `abstract`: only the abstract was read. Its numbers are leads, not model inputs.
- `record`: only the bibliographic record was checked, sometimes with a search engine's summary. Nothing is taken from it except that the method exists. It is listed so that the lead can decide whether to read it.
- "As quoted": a number read in one paper and attributed by it to another.
- "Computed here": this round's arithmetic.
- **(judgement)**: a reading of the evidence that no single source states.

Registry ids in `code font` that already exist are used as they are. New sources carry a proposed id and are listed in the Sources table at the end.

## Summary

1. **Every sheet the arm still needs works mainly as a membrane, not as a plate** (computed here).
   - Deep fascia: about 40–150 N/mm along its fibres (R10a). In bending, a 0.7 mm sheet of 102 MPa is about 2.9 N·mm, a twelfth of a 30 mm slab of relaxed muscle (35 N·mm).
   - So the sheets act by tension in their own plane: they limit how far a belly bulges and they carry force round corners.
   - A small bending stiffness is still worth having. Without it a slack or compressed sheet has no defined shape, and the solver has nothing to push against.
2. **Built as one layer of bricks, a thin sheet locks in bending.** Computed here for one brick through the thickness, with the averaged volume ratio the tissue arm already uses:
   - a sheet 4 times as long per brick as it is thick bends 23 % as far as it should;
   - 8 times: 6 %;
   - 11 times: 3 %. Eleven is the 0.7 mm fascia on 8 mm cells.
   - At an aspect ratio of 11, a locked fascia brick is about 2.5 times as stiff in bending as the whole 30 mm belly beneath it. The averaged volume ratio cures volume locking, not this (shear locking).
   - The lattice also cannot hold a 0.7 mm sheet at all: the sheet is a twelfth of a cell.
3. **The recommended sheet is a triangle membrane with a light hinge bending term,** made from its own surface mesh, about 4 mm on a side. Its law is a two-family, tension-dominated fabric of the kind the capsule already uses, with measured analogue constants (`bonaldi2023`, `grega2020`).
   - The whole upper-arm sleeve would be about 12,000 triangles and 6,000 nodes (computed here). The septa add little.
   - Solid-shell bricks are the choice where pressure across the sheet matters: skin under an external load, a capsule pinched in a joint.
   - Isogeometric shells are accurate but need smooth spline patches the atlas does not have. They are not recommended now.
4. **A rod is a 1-D centre line carrying an assumed, rigid cross-section.**
   - A special Cosserat rod (Simo–Reissner) has six strains: stretch, two shears, two bends and twist. From its six section forces it gives back the beam-theory stress across the section.
   - That stress is only right far from where the load enters. In a fibre-reinforced strip the end effects reach a distance of order b√(E/G) (`horgan1982`). For the distal biceps tendon this is about 200 mm with the highest shear modulus found, and more with lower ones (computed here). The free tendon is 63–69 mm long (R10b).
   - So a rod cannot give the stress field the owner wants anywhere in that tendon. It also cannot give the pressure where the tendon wraps the radius, the graded enthesis, the 12 mm wide internal tendon it grows out of, the 90° twist of its fibres, the bifid form found in 4 of 10 arms, or its fascicles sliding.
   - **Recommendation:** build the arm's tendons as volumes with their own fine mesh, about 1 mm, roughly 5,000 unknowns for the distal biceps tendon (computed here). Keep rods for the 1-D layer and as a check.
5. **Coupling a rod to a volume exists and is verified in engineering, not validated in tissue.**
   - The mortar beam-to-solid methods of the Popp group pass patch tests and converge (`steinbrecher2020`). They are meant for thin, stiff fibres inside a coarser solid.
   - Their line load makes the stress in the solid next to the rod singular, which defeats the purpose here.
   - No validated rod-tendon-to-volume-muscle model was found.
6. **Contact: the tissue arm's problems come from testing points, not surfaces.**
   - Today a penalty acts at vertices and triangle centres. Between them two bodies can overlap or leave gaps unnoticed, and the set of touching pairs keeps changing: 197 of 215 symbolic analyses were redone for that reason (P1).
   - Segment-to-segment integration, with Gauss points on each facet, tests the surface itself. The mortar form of it is the one that passes the contact patch test without over-constraint (`puso2004eccomas`).
7. **Most tissue interfaces in the arm never open.** Muscles in a compartment, muscle against its fascia, fat against fascia: these always touch and only slide.
   - A non-separating sliding constraint is an equality, not an inequality. It has no active set to discover, no gaps and a fixed pattern.
   - This is how one graphics system keeps an upper arm's muscles in sliding contact without gaps (`fan2014`). FEBio offers the same as the `tension` option of its sliding interface.
8. **IPC (Li et al. 2020) guarantees no intersection and no inversion at every iterate.** It does not guarantee the following:
   - exact contact: a gap of up to d̂ is left;
   - convergence of its lagged friction: the authors say so;
   - convergence of its contact forces as the mesh is refined. The original discrete barrier prevents it (`li2023-convergent-ipc`).
   - It is a good tool for contacts that open and close, such as skin against the outside world. It is not needed for bonded or always-touching interfaces.
9. **Friction between muscles, fascia and fat is small and barely measured** (R10a, R9b).
   - The only coefficient is a proxy of 0.03–0.06.
   - Healthy neighbours pass at most 0.1 % of MVC to each other.
   - Rat connective tissue between muscles acts like a spring of 0.14–0.24 N/mm.
   - Frictionless sliding, with an optional weak tangential spring for the loose tissue, matches what is known **(judgement)**.
10. **Recommendation (section 4).** One interface table: every pair of surfaces is given one of three laws, all discretised the same way and all enforced by the penalty-plus-augmentation already in the code:
    - **bonded:** tendon to aponeurosis, septum to the fibres that arise from it, fascia to bone, skin to fat;
    - **sliding, non-separating:** muscle–muscle within a compartment, muscle–fascia, fat–fascia, tendon in its bursa;
    - **contact:** muscle–bone, tendon wrapping bone, skin against anything outside.

    Each law can add a tangential law: none, an elastic spring, or regularised friction.

## 0. What the tissue arm does now (the starting point)

Read in `book/src/tissue/contact.md`, `crates/biomech/src/tissue/{contact,mesh_contact,surface_contact,layer_contact,tie}.rs`, `models/arm/ligament-build-report.md` and `docs/plans/accurate-arm-baseline/reports/p1-solver-performance.md`.

- **Contact with bone.** A penalty E = ½kAd² at each embedded surface point, against a signed distance grid, with augmented-Lagrangian pressure updates (McAdams et al. 2011 scheme, `mcadams2011-skinning`; `alart-curnier-1991`, `simo-laursen-1992`).
- **Contact between muscles.** Points of one surface are held against frozen planes through their closest point on the other's deformed triangles (`mesh_contact.rs`). Pressures and planes are updated between balances, up to 10 times a step.
- **Joint cartilage.** A slave point against a bilinear master grid: the closest point is paired, the gap is linear in five nodes, and the contact is frictionless (`layer_contact.rs`). This is a node-to-segment scheme.
- **Ties.** A penalty E = ½kA|x_a − x_b|² at points of one surface against the material of another (`tie.rs`). The short head of biceps is tied to the long head this way.
- **Friction:** none anywhere (`contact.md`, "What this model leaves out").
- **A thin sheet already exists.** The capsule is a separate swept mesh of bricks two layers thick:
  - anterior 18 × 15 × 2 bricks, about 2.0 × 3.6 × 0.65 mm;
  - posterior 26 × 10 × 2 bricks, 2.0 × 3.2 × 1.25 mm (`ligament-build-report.md`).

  Its bulk modulus is lowered to 100 C₁ "so that the sheet does not lock" (`ligament-spec.toml`). In round 3 it became a tension-only two-family fabric over a soft matrix, after an isotropic sheet pulled 17 N on the humerus at rest.
- **Cost of contact** (P1, settling and the curl's first steps):
  - contact terms are 4 % of the time and contact readings 3.7 %;
  - but contact changes the matrix pattern: 52,700 extra 3 × 3 blocks per factorisation, and 197 of 215 symbolic analyses redone within a search;
  - and it costs repeated balances: 8 extra searches in 12 steps.

## 1. Membranes and shells: fascia, septa, aponeuroses, capsule and skin

### 1.1 What the sheets have to do (computed here from R10a's numbers)

| Sheet | Thickness | In-plane stiffness | Bending stiffness D = E t³/12 | Source of inputs |
|---|---|---|---|---|
| Brachial fascia, along its fibres | 0.60–0.81 mm | E t ≈ 34–155 N/mm (E 56–192 MPa) | 2.9 N·mm at E 102 MPa, t 0.7 mm | `bonaldi2023` (fascia lata analogue), `pirri2021` |
| Brachial fascia, across | same | 3–9 N/mm | about 0.1–0.3 N·mm | `bonaldi2023` |
| Bicipital aponeurosis | 0.85 mm | unknown (only test closed, `ocran2025`) | unknown | `blasi2019` (abstract) |
| Porcine triceps aponeurosis | 0.51–0.63 mm | fibre modulus 44 MPa → about 25 N/mm | about 0.6 N·mm | `grega2020` |
| Dermis | 0.9–1.3 mm | very method-dependent: E from 8 kPa to 83 MPa | anywhere from 10⁻³ to 7 N·mm at 1 mm | `wang2023skin`, R10a section 9 |
| For comparison: a 30 mm slab of relaxed muscle | 30 mm | μ t ≈ 0.16 N/mm (μ 5.2 kPa) | E t³/12 = 35 N·mm (E = 3μ = 15.6 kPa) | `eby2015` via R10a |

What follows from the table **(judgement)**:

- In its plane a fascia is 200–1000 times as stiff as the belly it wraps. In bending it is about a twelfth as stiff.
- So the sleeve works by tension. It sets the belly's girth, like a hose round a balloon. Its bending decides only folds and wrinkles a few millimetres long.
- A pure membrane is enough for the arm's shapes and forces.
- Under compression a membrane wrinkles and has no stiffness. That is the physics, and it is also a numerical trap: the solver meets a singular matrix there. The capsule met it, and its cure was a soft matrix of C₁ 0.01 MPa. The same cure, or a small hinge bending energy, is needed for every sheet.

### 1.2 The theories

- **Membrane.** Only stretch in the plane is stored. The thickness enters as a factor. For a nearly incompressible sheet, the stretch across the thickness follows from the two in the plane, λ₃ = 1/(λ₁λ₂), in closed form (`tepole2015`, full, section 3: plane stress enforced through the constitutive law, not the kinematics).
- **Tension-field theory.** The sheet's energy is relaxed so that compressive directions store nothing: an exact description of a fabric that wrinkles at a scale below the mesh (Steigmann 1990, `steigmann1990`, record). The capsule's tension-only fibre families are a version of it.
- **Kirchhoff–Love shell.** Membrane plus bending, with the normal kept normal: no transverse shear. The bending energy needs the curvature, so the displacement must be smooth (C¹) across element edges. That is easy with splines and hard with ordinary triangles.
- **Reissner–Mindlin shell.** The normal may tilt (transverse shear), so only continuity of position is needed. Low-order elements of this kind lock in shear when the sheet is thin. The standard cure is mixed interpolation of the shear strains: MITC (Bathe & Dvorkin 1985, `bathe-dvorkin-1985`, record).
  - For tissue a tenth to a hundredth of a millimetre thick at a 4 mm mesh, transverse shear is negligible, and Kirchhoff–Love is the right limit **(judgement)**.

### 1.3 Ways of building a sheet

| Method | What it is | Fits the atlas's triangles? | Anisotropic, nonlinear laws? | Bending | Biomechanics precedent | Remarks |
|---|---|---|---|---|---|---|
| **Membrane triangles** (constant strain) | Each triangle has one in-plane deformation; graphics cloth is the best-known use (Baraff & Witkin 1998, `baraff-witkin-1998`, record) | yes | yes: any 2-D law, with plane stress closed-form for incompressible tissue | none; add a hinge term | the capsule's fabric, as bricks; FEBio shells (`maas2012-febio`, record) | cheapest; no locking in the plane; wrinkling must be regularised |
| **Discrete shells** | Membrane triangles plus a bending energy at each interior edge, from the dihedral angle; built "geometrically for triangle meshes" (Grinspun et al. 2003, `grinspun2003`, abstract) | yes | the membrane part: yes. The bending part is isotropic and approximate | yes, approximate | graphics only (hats, leaves, cloth) | the cheapest bending. On irregular meshes its accuracy depends on the mesh **(judgement; not measured here)** |
| **Subdivision-surface shells** | Kirchhoff–Love on Loop subdivision surfaces, which are C¹ on triangle meshes (Cirak, Ortiz & Schröder 2000, `cirak2000`, record) | yes (needs a regular-enough triangle mesh) | yes | exact Kirchhoff–Love | none found in soft tissue | the triangle-mesh route to rotation-free Kirchhoff–Love |
| **Isogeometric Kirchhoff–Love** | Kirchhoff–Love on NURBS patches, C¹ inside each patch (Kiendl et al. 2009, `kiendl2009`, record). Shown for biological membranes with Mooney–Rivlin, May-Newman–Yin and Gasser–Ogden–Holzapfel laws (`tepole2015`, full) | no: needs spline patches fitted to the surface, and joins between patches need extra bending strips | yes; `tepole2015` integrates through the thickness with 3 Lobatto points | exact | skin expansion, heart valve leaflets (`tepole2015`) | inflated membrane converged to the same deflection (19.311 mm) under h- and k-refinement from 5 to 40 elements a side. Verified against analytic biaxial tests, not against tissue experiments (`tepole2015`) |
| **Reissner–Mindlin (MITC) shells** | Engineering standard | yes (with quadrilaterals or MITC3 triangles) | yes | yes | avci-rohrle-2024's support bands (below) | rotations as extra unknowns. Locking is cured by MITC |
| **Solid-shell bricks** | An 8-node brick, one element through the thickness. It passes thin-shell tests through assumed natural strains and enhanced strains (Hauptmann & Schweizerhof 1998, `hauptmann1998`, record), or through reduced integration with hourglass stabilisation (Reese 2007, `reese2007`, record) | yes: sweep a surface mesh outward by the thickness | yes: any 3-D law, unchanged | yes, and pressure across the thickness | none found for fascia (one search) | contact on both faces is natural. Each brick is a few times dearer than a plain one (condensing the enhanced strains) |
| **Plain bricks, thin** | The capsule today | yes, as a sweep | yes | locks (section 1.5) | aponeuroses as stiff solid layers tied to muscle (`blemker-delp-2005`, `rehorn-blemker-2010`, `knaus2022`; Rahemi et al. 2014, `rahemi2014`, record: 3 mm thick hex aponeurosis) | fine when several bricks span the thickness, or when the sheet is about 1.5–3 mm thick and stays nearly flat |

### 1.4 Laws for fabrics

- **Two fibre families in a soft matrix** (Holzapfel–Gasser–Ogden type).
  - Fascia lata per donor: C₁ 0.107–0.681 MPa plus fibre terms (`bonaldi2023`, full).
  - The dispersed-fibre generalisation (Gasser, Ogden & Holzapfel 2006, `gasser2006`, record) is the form `tepole2015` uses for membranes, with two-dimensional dispersion for a sheet.
- **Transversely isotropic Ogden plus a fibre term** for aponeurosis: c₁ 0.185 MPa, m₁ 41.0, fibre modulus 44.0 MPa, λ* 1.023; or two families with a transverse fibre modulus of 2.35 MPa (`grega2020`, full preprint).
- **Weiss–Maker** (already in the code for ligaments).
  - Its fibre term with C₅ scaled is the capsule's fabric.
  - It is the natural first fascia law in this code: a two-family Weiss–Maker fabric whose matrix is the measured fascia C₁, instead of the capsule's 0.01 MPa **(judgement)**.
- **Coupling between the directions.** In sheep fascia, stretching one direction stiffens the other. The along/across ratio is 6.1 in one-axis tests and 2.1 in equal biaxial tests (`aparicigil2025`, R10a). Two independent fibre families do not reproduce that.
  - A coupled term, or fitting to the biaxial rather than the one-axis data, is needed if the sleeve's girth stiffness matters **(judgement)**.
- **Skin.** The review literature uses Lanir-type structural models, Gasser–Ogden–Holzapfel and others. Tested relative to Langer lines, both 2-D and 3-D GOH models failed to capture bulge-test anisotropy (Tonge et al., as quoted by Limbert 2017, `limbert2017`, partial).
  - In vivo forearm skin needed Ogden-type laws plus quasi-linear viscoelasticity and pre-stress. In-plane data predicted out-of-plane response poorly (`flynn2011b`, abstract).
  - So skin cannot be fitted from one test mode.

### 1.5 Thin layers as bricks: locking and cost

**Locking, computed here.** One bilinear element through the thickness, in plane strain, was bent in pure bending with the transverse displacements left free. The table gives its deflection divided by beam theory's. The script (pure Python, about 60 lines, not committed) was `/tmp/claude-1000/-media-jeremy-OrangeCream-Linux-Software-repos-owned-graphics-3d-Kenoma/adb6303d-7943-469d-974b-ae10e84f1c93/scratchpad/q4lock.py`. A scratch directory can be cleared, so the method is stated here: 2×2 Gauss points, curvature imposed through the axial nodal displacements u = xy/(ab), transverse displacements solved for, energy compared with plane-strain beam theory.

| Element length ÷ thickness | ν = 0.3, volume term at each point | K/μ = 2000, at each point | K/μ = 2000, averaged volume ratio (as the tissue arm) |
|---|---|---|---|
| 2 | 0.38 | 0.002 | 0.75 |
| 4 | 0.15 | 0.002 | 0.23 |
| 8 | 0.042 | 0.002 | 0.061 |
| 11 | 0.023 | 0.002 | 0.033 |
| 16 | 0.011 | 0.002 | 0.016 |

- The middle column is volume locking. The book's chapter on bricks shows the same, and the averaged volume ratio cures it.
- What remains in the last column is **shear locking**. A straight-sided element can only bend by shearing, so it stores spurious shear energy. The deflection falls as the square of thickness over length: from 8 to 16 it falls by a factor of 3.9.
  - Neither refining along the sheet nor the averaged volume ratio removes it, until the elements are about as long as they are thick.
  - The known cures are the solid-shell element's assumed strains and enhanced modes (`hauptmann1998`, `reese2007`).
- **Consequence for a fascia brick** (computed here): 0.7 mm thick on 8 mm cells, aspect 11. Its effective bending stiffness is 2.9 ÷ 0.033 ≈ 88 N·mm, 2.5 times the 30 mm belly's 35 N·mm. A fascia that should hardly resist bending would act as a stiff plate.
  - At 4 mm (aspect 5.7) the factor is about 8, about 25 N·mm, still comparable to the belly.
- **The capsule today** has 2 bricks through its thickness, each 0.65 mm (anterior) or 1.25 mm (posterior) thick and 2.0–3.6 mm in the plane. The aspect per brick is 3.1–5.5 anterior and 1.6–2.6 posterior. By the table it is over-stiff in bending by roughly 1.5 to 7 times, depending on the sheet and the direction **(judgement: two bricks through are not the one-brick case computed)**. Because it acts mostly in tension, the error is small in its role as a joint restraint. It would matter if its shape were to be compared with images.

**Why the lattice cannot hold a sheet.** A sheet thinner than a cell cannot be resolved by refining the lattice where it lies.

- The lattice's shape inside a cell is trilinear, so a 0.7 mm sheet embedded in an 8 mm cell would stiffen the whole cell.
- A cell containing an inextensible plane cannot stretch along that plane anywhere inside it (judgement, from the trilinear interpolation).
- The sheet's real thickness of strained tissue is replaced by 8 mm of it.

**Cost, computed here.** The upper arm's sleeve is about 30 cm long and 28 cm round (R10a's circumference), about 840 cm²; with the forearm, about 1,500 cm².

| Discretisation of the upper-arm sleeve | Elements | Nodes | Unknowns |
|---|---|---|---|
| Membrane triangles, 4 mm edges | about 12,100 | about 6,100 | about 18,000 |
| Membrane triangles, 8 mm edges | about 3,000 | about 1,500 | about 4,500 |
| One layer of solid-shell bricks, 4 mm in plane | about 5,300 | about 10,500 | about 31,500 |
| Plain bricks of aspect 1 (0.7 mm cubes) | about 170,000 | about 350,000 | about 1,000,000 |
| For comparison: the nine muscle bodies today | 3,399 bricks | 6,351 | about 19,000 |

- The two septa, about 20 × 2 cm each, add about 1,000 triangles at 4 mm.
- A 4 mm membrane roughly doubles the system and adds a stiff, low-rank block. Its contact with the muscles is the larger cost (section 3).

### 1.6 Joining a sheet to a volume

| Kind | How | Precedents | Fit to the lattice |
|---|---|---|---|
| **Shared nodes** | the sheet's nodes are the volume's surface nodes | aponeurosis "attached rigidly by coincident nodes" (`knaus2022`); `rehorn-blemker-2010`'s tied coinciding nodes | no: the lattice's nodes are not on the surface |
| **Node-to-surface tie (penalty or multiplier)** | each sheet node is held to the material point of the volume it lay on | `tie.rs`; FEBio's tied interfaces, node-on-facet and facet-on-facet (`febio-tied`, record) | yes: this is the existing tie |
| **Mortar tie** | the tie is integrated over the overlap of the two surfaces, so it is exact for constant tractions on non-matching meshes and does not over-constrain (Puso 2004, `puso2004-mortar-tie`, record) | engineering | yes: the slave surface's Gauss points are carried by the lattice's trilinear weights |
| **Embedding** | the sheet's nodes are slaves of the host volume, with no unknowns of their own (embedded and rebar elements in engineering codes; the 1-D analogue is `steinbrecher2020`) | the tissue arm's own surfaces and fibres are embedded in this way (`mcadams2011-skinning`) | yes, but the sheet then cannot slide and cannot be finer than the host's trilinear field (section 1.5) |
| **Sliding** | contact between the sheet and the volume, with a gap offset of half the sheet's thickness on each side | C-IPC keeps shell mid-surfaces at least their thickness apart (`li2021-cipc`, abstract); FEBio's sliding interface has flags for which side of a shell contacts (`febio-sliding-elastic`, re-read this round) | yes |

### 1.7 Precedents in biomechanics

**Fascia.**

- **Teran et al. 2005** (`teran2005`, full). The fascia that keeps muscles near the skeleton is modelled two ways:
  - as extra resistance to elongation near the muscle boundary;
  - as links from embedded surface nodes to the closest point on neighbouring muscles, a frictionless muscle–muscle contact. Without it the forearm's muscles separate from bone.
- **Avci & Röhrle 2024** (`avci-rohrle-2024`, full).
  - Muscle–muscle and muscle–bone contact by a mortar formulation.
  - Two non-anatomical elastic bands of 4-node shells, 1 mm thick, E 100 MPa, "prevent the m. brachioradialis and m. biceps brachii to bend unnaturally". They stand in for fascia, retinacula and skin.
  - This is the closest precedent to the tissue arm's I44 folding: a shell sleeve was needed to keep upper-limb bellies in shape.
- **Pavan et al. 2017** (`pavan2017`, abstract). An anterior leg compartment in 3-D. The crural fascia is "composed of three layers", a hyperelastic fibre-reinforced material; the muscles are lumped as one Hill-type solid. It was compared with measured radial deformation and intracompartmental pressure in concentric contraction.
  - A search summary (not read here) says the muscle–fascia interface was frictionless. The 2-D transverse section of the same group fitted fascia data along and across the leg (`pavan2015`, record).
- **Fan, Litven & Pai 2014** (`fan2014`, partial: sections 1–4 and 8). The upper arm's muscles are wrapped "using an incompressible soft tissue" that is hollow inside and has close-contact constraints with every neighbouring muscle and bone. The incompressible filler pressing on the bellies does the job of a sleeve.
- **No membrane or shell model of human deep fascia in a whole-muscle model was found**, beyond the stand-in bands above (two searches).

**Aponeurosis.**

- Every model read builds it as a stiff solid layer tied to or sharing nodes with muscle:
  - `blemker-delp-2005`;
  - `rehorn-blemker-2010`: about 3 mm proximal, 1 mm distal;
  - `knaus2022`: 1.5 mm extruded, fibres in the plane;
  - `rahemi2014`: 3 mm hex.
- The Achilles model of Diniz et al. (`diniz2022`, full) meshes the aponeurotic and free tendon together in quadratic tetrahedra (C3D10H, 0.9 mm). Each subtendon is one continuous solid from aponeurosis to calcaneus.
- None uses a membrane. At 1–3 mm thick and tied on one or both faces, a thin solid is reasonable **(judgement)**. At 0.5–0.9 mm (the bicipital aponeurosis, the triceps' superficial layer) on 8 mm cells it is not.

**Skin.**

- Limbert's review (`limbert2017`, partial): skin is "often described as a membrane" but is more accurately "a multi-layer shell structure" because of its non-negligible bending stiffness.
  - Image-based models mesh the stratum corneum (15–30 µm), the viable epidermis (about 200 µm) and the dermis separately, with adaptive refinement.
  - Pre-stress "would significantly influence its mechanical response". No magnitudes are given there; `flynn2011b` gives 28–92 kPa in the forearm and upper arm (abstract).
- Isogeometric Kirchhoff–Love skin under tissue expansion (`tepole2015`, full).
- Graphics:
  - thin skin as a 2-D hyperelastic sheet sliding in an Eulerian frame over the body (Li, Sueda, Neog & Pai 2013, `li2013-thinskin`, record);
  - skin emerging as the outer surface of an incompressible soft-tissue layer (`fan2014`).
- R9b found the skin–fat bond strong and the fat–deep-fascia interface a sliding plane with sparse ties. The arm's skin moves 19–79 mm over the elbow in flexion (`choi2023`) and about 3 mm per degree over the dorsal radius in pronation (`kulesh2015`).

### 1.8 Reading for the arm (judgement)

| Sheet | Recommended form | Joined how | Law |
|---|---|---|---|
| Intermuscular septa | Membrane, or rigid at first (R10a stage 1: a 1 mm sheet held along its length to bone) | bonded to the humerus along the ridge; bonded to the fibres that arise from it; sliding elsewhere | fascia fabric |
| Deep fascia sleeve | Membrane triangles of about 4 mm with a hinge bending term for regularisation | bonded to bone at the epicondyles, olecranon, ulnar border and styloids (R10a); bonded to the septa and to the aponeurotic expansions; sliding over the muscles; sliding with weak ties under the fat | two-family fabric, fascia lata constants (analogue) |
| Bicipital aponeurosis | Membrane (0.85 mm, tension-only in effect) | bonded to the biceps tendon and short head over its origin (R10a), and to the sleeve over the flexor–pronator mass | aponeurosis fabric (`grega2020`; `shan2019`'s ratio 100–500 along/across) |
| Internal and superficial aponeuroses of biceps and triceps | Part of the tendon volume (section 2) where it is 1–3 mm thick; membrane bonded into the muscle where it is under 1 mm | bonded | aponeurosis fabric |
| Capsule | As now (two bricks), or as a membrane if its shape is ever compared with images | as now | as now |
| Skin | A membrane of dermis bonded on the outer surface of a solid fat layer (R9b stage b) at first; solid-shell bricks if external contact or wrinkles are wanted | bonded to fat | Ogden-type, pre-stressed (`flynn2011b`, abstract only so far) |

## 2. Tendons: what a rod can and cannot do

### 2.1 What a rod is

A rod is a curve, the centre line, with a frame attached at each point. The frame says how the cross-section is turned. The cross-section itself is assumed: its shape and area are data, and it stays plane and rigid in its own plane. So a rod is 1-D, not 2-D. Nothing across the tendon is an unknown. The hierarchy:

| Model | Unknowns per section | Strains it has | Precedent for muscle or tendon |
|---|---|---|---|
| **Spline strand** (Sueda, Kaufman & Pai 2008, `sueda2008`, partial: sections 3 and 7) | position only: a cubic B-spline, "3n degrees of freedom" for n control points | stretch, and bending if an energy is added; no twist | hand tendons routed by sliding constraints through sheaths and over bones. The authors' limit: it "should work well" where tendons are near the surface with little fat, and more work is needed "for areas of the body with volumetric muscles, such as the shoulder" |
| **Kirchhoff rod / discrete elastic rod** (Bergou et al. 2008, `bergou2008`, record) | position + one twist angle | stretch (or none), bend, twist; no shear | graphics hair and cables |
| **Special Cosserat (Simo–Reissner) rod** (Simo 1985, `simo1985-beam`, record; Antman 2005, `antman2005`, record) | position + rotation (6) | stretch, two shears, two bends, twist | `zhang2019-elastica` (full): biceps heads as "a bundle of 18 viscoelastic Cosserat rods", tapered passive tendons, rigid-ish bone rods, joints as soft constraints; claimed "bend, twist, shear, and stretch"; incompressibility through a dilatation factor of the cross-section. Biceps area change at 90° was about 28 %, against 30–34 % observed. Isometric and isokinetic torques matched, partly by calibration |
| **Directed rods with deformable directors** (Rubin 2000, `rubin2000`, record) | position + directors that may stretch and shear | as above, plus uniform deformation of the cross-section | none found in tissue |

### 2.2 Recovering a stress field from a rod

- A Cosserat rod gives six section resultants at each point: the axial force N, two shear forces, two bending moments and the torque T.
- The stress across the section is then recovered by beam theory:
  - axial σ = N/A + M₂y/I₂ − M₃z/I₃;
  - torsion and shear stresses from T and the shear forces, with the section's warping functions;
  - all for a homogeneous section that stays plane.
- That is a real stress field over the section, and it is cheap.
- It is only valid where Saint-Venant's principle holds: far from where loads enter and leave, in a slender, uniform, homogeneous bar.

**How far is far, in a tendon.**

- For a highly anisotropic, fibre-reinforced strip, the decay length of end effects is "of order b(E/G)^1/2, where b is the maximum dimension perpendicular to the fibres". End effects "are transmitted over a distance which is of the order of several specimen widths", against about one width in isotropic material (Horgan 1982, `horgan1982`, abstract; Choi & Horgan 1977, `choi-horgan-1977`, abstract).
- Computed here, for the distal biceps tendon: b = 7.5 mm (the major axis of the 3.8 × 7.5 mm ultrasound ellipse, `blaker2026` via R10b) and E = 1.2 GPa (tibialis anterior tendon at high stress, `maganaris1999`, in the registry).

| Longitudinal shear modulus G assumed | Source | √(E/G) | b√(E/G) |
|---|---|---|---|
| 1.72 MPa | human MCL in shear along its fibres, the peak value (`weiss2002`, abstract; a ligament analogue) | 26 | about 200 mm |
| 50 kPa | `tissue-spec.toml`'s assumed tendon shear modulus (`blemker2005`) | 155 | about 1,200 mm |

- The free tendon is 63–69 mm long (`walton2015`, `blaker2026`, `beeler2021`, R10b).
- Even with a factor of 1/π in front, which is about the isotropic strip's rate, the end zone is at least 63 mm: the whole free tendon.
- The insertion loads only part of the end: the short head's fibres reach the distal tuberosity after a 90° turn, and the long head's the proximal (R10b). So the end loads are far from uniform.

**Reading (judgement).**

- In the arm's tendons, beam-theory stress recovered from a rod is wrong everywhere that matters.
- The stress is not uniform across the tendon at any station between muscle and bone, and a rod cannot say how it varies.
- This is a property of fibre-reinforced material, not of the rod's numerics, and no rod theory with rigid sections can remove it.
- A rod's resultants (the tendon's force, moment and torque) remain right, and they are what the 1-D layer needs.

### 2.3 What a rod misses in the arm's tendons

| Effect | Evidence | Can a rod carry it? |
|---|---|---|
| **Pressure across the tendon where it wraps bone** | In pronation the distal biceps tendon fills 85 % of the proximal radioulnar space and compresses its bursa (`seiler1995`, abstract; `tamborrini2020`, full; R10a section 7). Tendons that wrap bone grow fibrocartilage, an adaptation to compression (Benjamin & Ralphs 1998, `benjamin-ralphs-1998`, record) | Only a line force from wrapping against a surface with an assumed round section. Not a pressure distribution, and not the flattening of the section |
| **Area contact and wrapping** | The tendon winds round the radius in rotation, inside a bursa (R10a) | Rod–surface contact is possible: line-to-surface with the radius as an offset, as C-IPC does (`li2021-cipc`), and rod–rod contact (Meier, Wall & Popp 2017, `meier2017-beam-contact`, record). The contact area and its pressure are not resolved |
| **The enthesis** | The attachment is a graded material in mineral and fibre direction, believed to reduce stress concentrations (Genin et al. 2009, `genin2009`, abstract; Thomopoulos et al. 2006, `thomopoulos2006`, record). The footprint is an area (R7, R10b) | No: a rod ends at a point or a rigid section |
| **Blending into the aponeurosis** | The distal biceps' internal tendon is 63.8 ± 11.6 mm long and 12.0 ± 4.2 mm wide above the muscle–tendon junction. It continues into the 63 mm free tendon of about 6 × 3 mm, bifid in 4 of 10 (`walton2015`, R10b). Kenoma's body of the long head has an 80.9 mm insertion tendon region (`models/arm/tissue-report.md`) | No: a sheet becoming a cord is a change of dimension a rod cannot represent |
| **Fascicles sliding inside the tendon** | Equine energy-storing tendon: a softer interfascicular interface lets fascicles slide before they stretch (Thorpe et al. 2012, `thorpe2012`, abstract). Achilles model: eliminating intratendon sliding reduced displacement nonuniformity by 96 % (`handsfield2017`, full). With sliding allowed the free tendon's strain was 4.19–4.37 %, against 3.04 % tied and 6.4 ± 3.1 % in vivo (`diniz2022`, full) | Only as separate rods for separate subtendons, coupled by contact |
| **Twist of the fibres** | The short head's fibres turn 90° to reach the distal tuberosity (`walton2015`) | Twist yes (Cosserat rods). The redistribution of fibre strain across the section that twist causes, no |

### 2.4 Where the arm needs volumetric tendons (judgement)

**Volumetric:**

- **The distal biceps tendon and its internal tendon.** It wraps, sits in a bursa, twists and splits in two. Its lever arm in supination depends on where on the tuberosity each part inserts. It is the second insertion for the lacertus (R10a). The supination results of `snoeck2021` depend on all of this.
- **The triceps tendon and its superficial aponeurosis.** A 15 cm sheet becomes a W-shaped insertion over the olecranon (`barco2017`), in contact with the olecranon and the bursa.
- **The common flexor and extensor origins.** These are shared tendinous sheets and septa with no free cord (R10a section 4.3).
- **The long head's tendon in the bicipital groove,** once the shoulder moves.

**Rods are enough for:**

- the 1-D layer;
- long tendons in sheaths in the hand and wrist (Sueda's domain), where only force, excursion and the path matter;
- a check on the volumetric tendon's resultants.

### 2.5 Rod-to-volume coupling: exists, verified, not validated in tissue

- **Steinbrecher et al. 2020** (`steinbrecher2020`, partial: the arXiv text, sections 2–4).
  - Geometrically exact beams are embedded in 3-D solids on non-matching meshes. Lagrange multipliers on the centre line, discretised by mortar, couple them.
  - Patch tests are exact "up to machine precision". The method shows "optimal spatial convergence" within its assumptions: "relatively high beam stiffness compared to the solid stiffness as well as relatively small beam cross-section dimensions compared to the solid finite element sizes".
  - The coupling is a line load in the solid, and its exact solution "has a singularity ... not only in the stress field, but also in the displacement field" (the Kelvin problem).
  - The coupling ties positions only, not rotations, so twist about the centre line can be unconstrained.
  - Follow-ups:
    - consistent coupling of rotations as well (Steinbrecher, Popp & Meier 2022, `steinbrecher2022`, record);
    - coupling a beam to a solid's surface rather than its volume (`steinbrecher2025`, abstract via the group's announcement and the arXiv preprint 2210.16010). It shows that only a coupling including the surface normal conserves angular momentum.
- **Reading (judgement).**
  - The 1-D-to-3-D form suits fibres inside a coarser solid. It does not suit a tendon whose end must carry the muscle's force into a volume, because the muscle's stress next to it is singular by construction.
  - The surface form is the right kind for a tendon meeting a muscle or bone over an area. Its validation is numerical: patch tests, convergence and conservation, plus a vascular stent example. It has not been validated against tissue.
- **In biomechanics:**
  - `zhang2019-elastica` uses rods throughout and couples them by soft spherical, hinge and fixed joints.
  - A crash-safety human body model (Ansys Hans) couples 1-D extended Hill elements to a passive hyperelastic 3-D matrix "through shared nodes". The tendon lives inside the 1-D element (`thirugnanasambanthar-esv`, abstract). Its validation is at system level against tibialis anterior stress–strain data. It is a muscle coupling, not a rod-tendon coupled to a volume.
  - **No model coupling a rod tendon to a volumetric muscle and validated against measurement was found** (two searches).

### 2.6 Costs (computed here)

- **A Cosserat rod** for one tendon: 30–60 nodes × 6 unknowns, 200–400 unknowns.
- **A volumetric distal biceps tendon.**
  - Its volume is the free tendon (22.2 mm² × 66.9 mm ≈ 1,490 mm³) plus the internal tendon (about 64 × 12 × 1 mm ≈ 770 mm³), about 2,300 mm³.
  - In bricks of 1 × 1 × 2 mm (finer across than along): about 1,150 bricks, 1,700 nodes, about 5,000 unknowns. In 0.75 mm cubes: about 5,400 bricks.
  - This is a quarter of today's nine-body system for the most complex tendon of the arm.
- **The stiffness contrast** between tendon (E about 1.2 GPa) and relaxed muscle (μ about 5 kPa) is about 10⁵. A direct solver copes; iterative ones would need care (P1's finding against algebraic multigrid on stiff systems, `li2020-ipc`).

### 2.7 Recommendation for tendons (judgement)

1. **The arm's distal biceps, triceps and common-origin tendons as volumes** with their own conforming mesh: hexahedra about 1 mm across, at least three through the thickness.
   - Fibres follow the tendon's axis and twist.
   - The Weiss–Maker law, with tendon constants, is already in the code.
2. **Bonded to the muscle lattice by a mortar tie** over the internal tendon and the muscle–tendon junction, the way the short head is tied to the long head today.
3. **Bonded to bone over the measured footprint** (R7, R10b), not at a point. The enthesis's grading is left for later and stated as left.
4. **For the distal biceps, two subtendons** (short head to the distal tuberosity, long head to the proximal) with a sliding interface between them. Run it twice, frictionless and tied, as the two bounds that `handsfield2017` and `diniz2022` used, since the matrix between them is not measured.
5. **Rods stay in the 1-D layer,** and serve as the resultant check: the volumetric tendon's force, moment and torque at each station against a rod's.

## 3. Contact and sliding between deformable bodies

### 3.1 How the gap is measured (discretisation)

| Scheme | What is tested | Strengths | Weaknesses | Precedent |
|---|---|---|---|---|
| **Node-to-segment, one pass** | the slave surface's nodes against the master's facets | simple; cheap per point | fails the contact patch test; force jumps as nodes cross facet edges; a master corner can pass between slave nodes. In a frictional sliding test of two blocks on non-matching meshes, the one-pass run "blew up less than half way through" (`puso2004eccomas`, partial) | the tissue arm's points (vertices and triangle centres); `layer_contact.rs` |
| **Node-to-segment, two pass** | both surfaces' nodes against each other | no penetration either way | over-constrains: the "potential locking" of node-on-segment (`puso2004eccomas`; El-Abbasi & Bathe 2001, `el-abbasi-bathe-2001`, record). Its forces are not smooth in sliding: in the same test, "convergence was not attainable within fifty Newton iterations for several time steps" (`puso2004eccomas`) | the tissue arm tests both bodies' points |
| **Gauss-point-to-segment (segment-to-segment, non-mortar)** | quadrature points on each slave facet against the master | tests the whole facet, so no gaps between nodes; smoother | not exactly patch-test passing for non-matching meshes; one-sided unless run twice | FEBio's facet-on-facet sliding interfaces (`febio-sliding-elastic`): penalty or augmented Lagrangian, verified on Hertz contact and patch tests to high accuracy (Zimmerman & Ateshian 2018, `zimmerman-ateshian-2018`, abstract) |
| **Mortar** | the constraint is integrated over the overlap of the two surfaces with a multiplier field | passes the patch test "when the element segments are affine"; smooth force under large sliding; no over-constraint. In the authors' words, it "eliminated the over-constraint that caused 'locking' and provided smooth force variations in large sliding" (`puso2004eccomas`, of their earlier method, Puso & Laursen 2004, `puso-laursen-2004`, record). In the sliding test the mortar runs with 27-node and refined 8-node bricks "nearly overlap". Dual multipliers can be condensed out so that no unknowns are added (Popp, Gee & Wall 2009, `popp2009`, record) | the 3-D clipping of facet against facet is the expensive and delicate part **(judgement)**. The two-pass mortar variant "doesn't encounter any locking although does posses pressure modes", harmless with penalty and augmentation but needing stabilisation with true multipliers (`puso2004eccomas`) | `avci-rohrle-2024` (upper limb, muscle–muscle and muscle–bone) |

**Fit to the lattice.**

- Each of these needs only surface points and their derivatives with respect to the nodes.
- A point on an embedded triangle is a trilinear combination of its cell's eight nodes. So a Gauss point on a slave facet has a gap whose gradient spreads over its cell's nodes, exactly as the vertices' do today. Nothing about the lattice prevents segment-to-segment or mortar integration **(judgement)**.
- The patch test then holds for the surface, but the bulk is still limited by the 8 mm cells. A groove narrower than a cell still moves with it.

### 3.2 How the constraint is enforced

| Method | Constraint met | Extra unknowns | Conditioning | Precedent and convergence |
|---|---|---|---|---|
| **Penalty** | approximately; overlap p/k | none | worsens with k | the tissue arm's rule: overlap of 1/20 of a cell at the largest expected pressure (`contact.md`) |
| **Augmented Lagrangian** (Uzawa updates) | to a tolerance, after updates | none | the penalty's | the tissue arm on bone; FEBio's default is at most 10 augmentations (`febio-sliding-elastic`). Each update is another balance: P1's 8 extra searches in 12 steps |
| **Lagrange multipliers with an active set** (semismooth Newton) | exactly | one per contact point or mortar node (condensable with dual mortar) | indefinite saddle-point matrix | `alart-curnier-1991`; `popp2009` |
| **Barrier (IPC)** | strictly: distances stay above 0, and contact force acts only within d̂ | none | grows as gaps shrink below d̂ | `li2020-ipc` (section 3.3) |

### 3.3 IPC and what it guarantees

Read this round: `li2020-ipc`, the authors' paper, sections 2, 4–5, 8 and 9. The registry already held sections 4, 5 and 7.

**What it is.**

- A smoothly clamped log barrier, b(d) = −(d − d̂)² ln(d/d̂) for d < d̂ and 0 beyond, is added to the incremental potential.
- The minimiser is a projected Newton method whose line search first runs continuous collision detection, so that no step crosses a surface.
- The tissue arm already minimises an energy with Newton and a backtracking line search, so the structure fits. In a quasi-static solve the incremental potential is the potential itself **(judgement)**.

**What it guarantees** (section 2.1 and the conclusion):

- admissibility and injectivity at every iterate, and exact positivity of the contact forces;
- trajectories modified only "in an arbitrarily small, user-controlled (by ϵ) region near object boundaries";
- across its benchmark, IPC was "unconditionally robust across all test cases and time steps". The other constraint methods tried needed small steps or large offsets and often failed.

**What it does not guarantee:**

- **Exact contact.** Complementarity holds only to d̂: two touching bodies keep a gap between 0 and d̂. For tissue whose interfaces carry the whole force (muscle on bone), d̂ must be small beside the features. P1 already named this as a change of model.
- **Friction.** "We emphasize that we have no guarantee for convergence of lagged friction for λ and T (although we do for stiction)". The authors found cases of large deformation where the lagged iterations did not converge.
- **Convergence under mesh refinement.** The original "purely discrete formulation prohibits convergence under refinement" (`li2023-convergent-ipc`, abstract). The 2023 reformulation fixes that, and a later paper argues that its smoothing grows less smooth as the mesh is refined (search summary, not read).

**Thin bodies.** Codimensional IPC (`li2021-cipc`, abstract) keeps shell mid-surfaces and rod centre lines at least their thickness apart. It treats solids, shells, rods and points in one framework with friction. This is the closest existing method to one framework for muscle, fascia, tendon and skin.

**Cost.**

- One frictionless nonlinear solve per step. For example, 7,000 nodes and 28,000 tetrahedra: 2.8 s per step and 6.6 Newton iterations on a 4-core 2.9 GHz Intel Core i7 ("Ball on points", Fig. 23).
- Collision detection inside each line search is the extra cost; culling it saved about 50 % of its cost and about 10 % of the total.
- Against the tissue arm's up to 10 augmentation balances per step, a barrier would replace several solves by one.

**For this project (judgement).**

- IPC is the right tool for contacts that open and close and must never cross: skin against the world, the forearm against the arm in deep flexion, a tendon lifting off bone.
- It is not needed for interfaces that are bonded or never open (section 3.5), which are most of the arm's.
- Its d̂ is a modelling parameter that the book would have to state, like the penalty's overlap today.

### 3.4 Friction

- **Coulomb friction**, regularised near zero slip, is standard. FEBio has a coefficient on its sliding interface (`febio-sliding-elastic`). IPC smooths static friction over a slip speed ϵ_v and lags the sliding basis (`li2020-ipc`, section 5).
- **Anisotropic friction** has been used in tendon. `diniz2022` set μ 1 across and 0 along between Achilles subtendons, an arbitrary choice they state, "since ... no in vivo data quantifying friction between subtendons has been published".
- **A tangential elastic interface** (a shear spring per area, k_t in Pa/m) is the better physical description of loose areolar tissue and the deep retinacula **(judgement)**. Those tissues are fibres that stretch, not surfaces that rub. Unlike Coulomb friction it is an energy, so it fits the tissue arm's energy minimisation without lagging.

### 3.5 Tied, sliding, non-separating

| Law | Normal | Tangential | Where in the arm | Precedent |
|---|---|---|---|---|
| **Bonded (tied)** | equality | equality | tendon to aponeurosis and muscle; septum to the fibres arising from it; fascia to bone at its fixed lines; skin to fat; capsule to bone | `tie.rs`; FEBio tied interfaces; `knaus2022`, `rehorn-blemker-2010` |
| **Bonded, breakable** | equality until a traction | equality | not needed now | FEBio's sticky interface, which breaks when the normal traction exceeds `max_traction` (`febio-sticky`, record) |
| **Sliding, non-separating** | equality | free, or an elastic spring | muscle–muscle within a compartment; muscle–fascia; fat–fascia; tendon in its bursa | `fan2014`'s close contact: "the constraint is written as v_rel · g = 0". Pairs are tagged from anatomy, which turns the contact problem into "a linear system" and "prevents muscles from separating"; FEBio's `tension` flag: "prevents surfaces from separating normally while still allowing sliding" (`febio-sliding-elastic`) |
| **Contact (unilateral)** | inequality | free, friction, or spring | muscle–bone; tendon–bone wrapping; skin–outside; muscle against itself in deep folding | the tissue arm today; `li2020-ipc` |

**Why the non-separating law matters here (judgement).**

- The tissue arm's "contact gaps between sparse vertices" and I43's empty space are both failures to keep surfaces together that anatomy keeps together.
- A non-separating law has no active set to discover and no augmentation loop for its normal part (penalty or multiplier), and it pulls as well as pushes.
- Its pattern still changes as points slide from one master facet to the next. Reserving each Gauss point's neighbourhood, as P1's rank-7 idea proposes, keeps the pattern fixed for small sliding.

### 3.6 What is measured about sliding and friction between tissues

R10a sections 2 and 6 and R9b section 2 hold the data. They are not repeated here, only their bearing:

- **friction coefficient:** only a rabbit-fascia stand-in on silicone, 0.029–0.056 (`stredanska2024`);
- **force passed between healthy neighbours:** at most 0.1 % of MVC (`diong2019`, full); rat lumped connective tissue 0.14–0.24 N/mm (`bernabei2016`, full);
- **sliding:** pectoralis major over minor about 2 mm (`zhao2024`); thigh superficial fascia 13 % of the muscle's motion (`wilke2020`); the skin over the elbow in flexion and the forearm in rotation (`choi2023`, `kulesh2015`);
- **wrist tendons:** subsynovial connective tissue shear modulus 2.7 kPa, 22.8 kPa in carpal tunnel syndrome (`osamura2007`, abstract);
- **fat–deep fascia ties:** 0.05–0.13 N/mm per tested strip, area unknown (`si2023`);
- **new lead this round:** tendon-to-pulley gliding resistance in the finger was measured by Uchiyama et al. 1995 (`uchiyama1995`, record). The coefficients quoted for it in search summaries were not read and are not given here.

**Contact is load-bearing in the upper limb.** In a two-muscle continuum upper limb, contact forces between muscle and humerus reached up to 71 % of the muscle force, while fibre stretch changed by under 3 % (`rohrle2017`, abstract). Getting the muscle–bone contact right therefore matters for joint loads even when it barely changes the muscle's own force.

**Unknown:** any human friction coefficient or shear stiffness per area between muscle and muscle, muscle and fascia, or fascia and fat. The 0.14–0.24 N/mm rat value has no area. So a tangential spring cannot yet be given a measured value per area. It must be a sensitivity parameter bounded by frictionless and bonded runs, the way `handsfield2017` and `diniz2022` bounded the subtendons.

### 3.7 Costs in the tissue arm's terms (estimates unless stated)

| Change | Effect on cost | Why |
|---|---|---|
| Points → Gauss points on slave facets (3 a triangle, both passes) | contact terms perhaps 3–6 times today's 4 % of the time (est.: 57,000 points against 9,578 vertices plus centres) | more points; each is as cheap as a vertex today |
| Gauss points → mortar segmentation | a further 2–5 times per facet pair (est.) | polygon clipping in 3-D |
| Unilateral → non-separating for always-touching pairs | fewer balances per step (P1: 8 extra searches in 12 steps were augmentation and pattern updates); far fewer re-analyses | no active set; pattern changes only by sliding |
| Penalty and augmentation → barrier | one solve per step instead of up to 11; adds collision detection to every line search | `li2020-ipc` |
| A 4 mm fascia membrane on the upper arm | about 18,000 unknowns (computed here) and about 36,000 contact Gauss points against the muscles | section 1.5 |
| Volumetric distal biceps tendon at 1 mm | about 5,000 unknowns (computed here) | section 2.6 |

## 4. Recommendation: one interface scheme for every pair

**The scheme (judgement, built from the precedents above).**

1. **One interface table** in the specification, listing every pair of surfaces that can touch with its law. The laws are bonded, sliding non-separating and contact (section 3.5), each with an optional tangential law: none, an elastic spring k_t, or regularised Coulomb μ. Each row records its source or says it is constructed, as the spec does now.
2. **One discretisation for all laws:** Gauss points on the slave facets of the embedded surfaces, and the gap to the master's deformed triangles found with the existing closest-point and winding-number machinery (`mesh_contact.rs`).
   - Run in both directions with half weights, so that neither surface is favoured.
   - This removes the gaps between vertices and passes the patch test approximately.
   - Mortar segmentation is a later refinement, needed if pressure fields on non-matching meshes must pass the patch test exactly.
3. **One enforcement for all laws:** the penalty with augmented-Lagrangian updates already in the code.
   - For non-separating and bonded laws the penalty acts on the signed gap in both directions.
   - Their augmentations converge in one or two updates because there is no active set **(judgement; to be measured)**.
4. **A barrier option (IPC) for the unilateral subset only:** skin against the outside, and any pair whose surfaces open and close. It is off by default, because its d̂ changes the model (P1).
5. **Thin sheets are bodies of their own,** triangle membranes with hinge bending (section 1.8). They join this table like any other surface: bonded where they attach and sliding where they glide, with a thickness offset of half their thickness.
6. **Tendons are volumes of their own** (section 2.7), bonded into the muscle lattice by a mortar tie and to bone over their footprints. Subtendons slide on each other.

**The arm's pairs under it.**

| Pair | Law | Tangential | Basis |
|---|---|---|---|
| Muscle–muscle within a compartment (biceps heads, brachialis under biceps, triceps heads) | sliding, non-separating | none (sensitivity: spring bounded by bonded) | `diong2019`, `bernabei2016`, `huijing2011` (R10a); `fan2014` |
| Short head into long head where the bellies fuse | bonded | — | `tie.rs` today; R10b |
| Muscle–bone (brachialis on humerus, triceps on humerus away from its origin) | contact | none | today; `rohrle2017` |
| Muscle–septum where fibres arise | bonded | — | R10a stage 1 |
| Muscle–septum elsewhere, muscle–fascia sleeve | sliding, non-separating | none; μ 0.03–0.06 as a proxy only | `stredanska2024`; `pavan2017` (frictionless, by the search summary) |
| Proximal forearm muscles arising from the fascia's deep face | bonded | — | R10a section 2 |
| Fascia–bone at the epicondyles, olecranon, ulnar border, styloids | bonded | — | `pirri2026` via R10a |
| Fat–deep fascia | sliding, non-separating | elastic spring (deep retinacula) | R9b sections 2.1–2.2 |
| Skin–fat | bonded | — | R9b |
| Skin–outside world | contact, barrier option | Coulomb | not needed for the curl |
| Distal biceps tendon–radius (tuberosity and bursa) | contact (bursa as frictionless) | none | `seiler1995`, `skaf1999` (R10a) |
| Subtendons of the distal biceps | sliding, non-separating | bounded by frictionless and bonded | `handsfield2017`, `diniz2022` |
| Tendon–muscle over the internal tendon | bonded (mortar tie) | — | `walton2015` |
| Cartilage–cartilage | contact, as now (`layer_contact.rs`), or the same Gauss-point scheme | none | R8 |

**Checks to build before the arm uses it.** Each has an exact answer.

1. **The contact patch test.** Two blocks on non-matching meshes under a uniform pressure. The pressure must come out uniform to rounding for mortar, and to a stated tolerance for Gauss points, with no point-wise gaps. The tissue arm's point contact is not expected to pass it **(judgement; not run)**, which is itself a lesson.
2. **Hertz, as now** (`contact.md`): the existing 4.4 % on the largest block must not get worse.
3. **A non-separating sleeve over a cylinder.**
   - A thick-walled soft cylinder inside a membrane sleeve, with the cylinder's fibres made to shorten. By Laplace's law the sleeve's hoop tension is T = p r.
   - The cylinder's response is Lamé's thick-walled solution in the small-strain limit.
   - The sleeve must stay in contact everywhere.
4. **Sliding without friction.** A block dragged along a bonded-elsewhere sleeve must need no tangential force.
5. **A tendon's resultants.** The volumetric tendon's force, moment and torque at mid-length against a Cosserat rod's, under the same end loads. The stresses near its ends against the rod's beam-theory stresses: the difference shows the Saint-Venant zone of section 2.2.

**Staging (advice).**

1. Gauss-point contact and the non-separating law on the existing nine bodies. This tests whether I43's gaps and I44's folds respond, at no new body cost.
2. The septa as rigid sheets bonded to the humerus (R10a stage 1).
3. The distal biceps tendon as a volume with two subtendons, and the bicipital aponeurosis as a membrane (R10a stage 2). Then `snoeck2021`'s lever arms with and without the sheet.
4. The fascia sleeve as a membrane, with the filler or fat layer (R10a stages 3–4, R9b stage b).
5. Skin and the barrier option, when external contact is wanted.

## 5. Open questions for the owner

1. Are tendon stresses wanted inside the tendon itself, near the bone? A volumetric tendon answers that. Or are force and its line of action enough, which a rod gives at a hundredth of the cost?
2. Should the bicipital aponeurosis and the fascia be built as membranes, a new element type, or first as thin solid sheets of the capsule's kind, accepting the bending over-stiffness of section 1.5?
3. Is a d̂ gap of IPC acceptable as a stated part of the model anywhere? If so, where?
4. The interface between muscles has no measured human shear stiffness or friction. Is running every result twice, frictionless and bonded, acceptable as the way to report that uncertainty?

## 6. Proposed book chapters and sections

| Title | Principle it teaches | Prerequisites already in the book |
|---|---|---|
| **Sheets that only pull** (membranes) | A thin sheet stores energy by stretching in its plane. The thickness follows from incompressibility (λ₃ = 1/λ₁λ₂). A sheet under compression wrinkles and stores nothing; Laplace's law T = p r for a sleeve round a pressed body | `tissue/stored-energy.md`, `tissue/fibres.md`, `tissue/volume.md` |
| **Bending a sheet, and why thin bricks refuse to** | Bending stiffness scales as t³, membrane stiffness as t. Shear locking of thin bricks; its (t/L)² law; the cures (solid-shell, membranes plus hinges) | `tissue/elements.md` (volume locking, beam theory yardstick) |
| **Fabrics: two families of fibres** | Tension-only fibre families, a soft matrix for determinacy, coupling between directions, fitting from biaxial tests | `tissue/fibres.md`, the capsule in the ligament chapters |
| **Rods: a line and a frame** | A rod is a 1-D centre line with an assumed section. Its six strains; resultants and beam-theory stress; Saint-Venant's principle, and why fibre-reinforced bars break it over b√(E/G) | `tissue/elements.md` (beam theory), `tissue/deformation.md` |
| **Tendons as bodies** | When a tendon must be a volume: wrapping, enthesis, aponeurosis, subtendons. Ties to muscle and footprints on bone | the rods chapter, `tissue/attachment.md` |
| **Surfaces that touch everywhere** | Testing points against testing surfaces; the contact patch test; segment integration and mortar | `tissue/contact.md` |
| **Stuck, sliding, or free to part** | Bonded, non-separating sliding and unilateral contact as three constraints on the same gap; tangential springs against friction; which tissues need which, and what is unmeasured | `tissue/contact.md`, `tissue/attachment.md` |
| **Barriers** | Log barriers and a line search that never crosses a surface; what is guaranteed (no crossing) and what is not (exact contact, friction, refinement) | `tissue/equilibrium.md`, `solving/stiff-steps.md`, `solving/trust.md` |

## 7. Proposed labs (all 2-D or tiny 3-D, for WASM)

| Lab | What the reader does | What it shows | Size |
|---|---|---|---|
| **thin-brick-locking** | Drag the thickness of a cantilever made of one row of bilinear quads; switch between a volume term at each point, the averaged ratio, and a hinge-membrane model | Deflection against beam theory: the table of section 1.5 live; the (t/L)² law; the averaged ratio does not cure it | 2-D, 10–40 elements, under 200 unknowns |
| **sleeve-and-belly** | A soft disc (a belly's cross-section) shortens along its axis and swells. Toggle a membrane sleeve, its stiffness, and bonded or sliding contact | The sleeve caps the swelling. Hoop tension equals pressure times radius (Laplace). A tied sleeve drags the surface, a sliding one does not | 2-D plane strain, about 500 unknowns plus a 64-segment ring |
| **contact-patch-test** | Two blocks on non-matching meshes under uniform pressure. Choose node-to-segment one pass, two pass, Gauss points or mortar | Pressure oscillation, gaps between nodes, two-pass over-constraint; the uniform answer of mortar | 2-D, about 400 unknowns |
| **penalty-augmented-barrier** | A soft block pressed on a rigid table. Choose penalty, augmented Lagrangian or barrier; drag k or d̂ | Overlap against stiffness and iterations; the barrier's gap; why augmentations cost solves | 2-D, about 300 unknowns |
| **saint-venant-tendon** | A fibre-reinforced strip loaded on part of one end (an enthesis). Drag E/G | The stress across the strip against the beam theory a rod would give, and how far down the strip the two disagree, scaling as b√(E/G) | 2-D, about 2,000 unknowns |
| **sliding-subtendons** | Two strips side by side (two subtendons) pulled by unequal forces, bonded or frictionless between | `handsfield2017`'s finding in miniature: sliding makes the displacement nonuniform | 2-D, about 800 unknowns |

## 8. Proposed Lean statements

**What can honestly be proved:**

1. **Action and reaction for an embedded point.** If interpolation weights sum to 1, the forces assigned to a point's carriers sum to the point's force. Their moments about any point also balance when the carriers' weighted position is the point. This is already tested in code; a proof is short.
2. **Penalty and tie energies.** E = ½kA·max(0, −g)² is C¹ with gradient −kA·max(0, −g)·∇g. A tie energy ½kA|x_a − x_b|² is a positive semi-definite quadratic form whose null space is the common translations.
3. **The IPC barrier is C² and clamps correctly.** For b(d) = −(d − d̂)² ln(d/d̂) on (0, d̂), and 0 beyond:
   - b → ∞ as d → 0⁺;
   - b, b′ and b″ are 0 at d = d̂, so the clamped function is C² on (0, ∞);
   - b is decreasing and convex on (0, d̂).
4. **A safe line search keeps surfaces apart.** If every iterate is accepted only at a step below a certified time of impact along a linear path, then the distance stays positive along the whole path. This depends only on that certification, not on how CCD computes it.
5. **Plane stress for an incompressible membrane.** With J = λ₁λ₂λ₃ = 1 and zero normal stress, λ₃ = 1/(λ₁λ₂), and the membrane energy follows by substitution, for any isotropic or fibre-reinforced W given as a function of the stretches.
6. **Laplace's law for a cylindrical membrane:** a uniform hoop tension T on a circle of radius r balances a pressure p = T/r. The discrete form: a regular N-gon of circumradius r with equal tensions T in its sides, loaded at each vertex by p times one side's length, is in balance exactly when T = p r. That is a trigonometric identity (2T sin(π/N) = 2pr sin(π/N)), and it is the check the sleeve lab uses.
7. **Beam-theory recovery is consistent.** For a homogeneous section, σ = N/A + M y/I integrates back to N and M when y is measured from the centroid. A precondition worth stating: the recovery assumes it.
8. **Segment-integration patch test, flat case.** For a flat interface with linear facets and a quadrature exact for linear functions, a uniform pressure gives nodal forces that sum to the pressure times the area and are the same for any slave mesh.

**What must be tested, not proved:**

- the size of shear locking for a given element (section 1.5's table is a computation);
- Newton's convergence with contact;
- convergence of lagged friction (unproved even by IPC's authors);
- whether a sliding pattern stays fixed;
- the Saint-Venant decay length in a real tendon's geometry;
- every comparison with measurement.

## Sources

Proposed ids for sources not yet in the registry, followed by registry sources whose reading was extended this round. Sources only cited from earlier rounds (R7, R8, R9b, R10a, R10b) are not repeated.

| Proposed id | Citation | DOI / URL | Licence (if known) | Read depth this round |
|---|---|---|---|---|
| `li2021-cipc` | Li M, Kaufman DM, Jiang C (2021). Codimensional incremental potential contact. ACM Transactions on Graphics 40(4):170 | 10.1145/3450626.3459767; arXiv 2012.04457 | arXiv preprint | abstract |
| `li2023-convergent-ipc` | Li M, Ferguson Z, Schneider T, Langlois T, Zorin D, Panozzo D, Jiang C, Kaufman DM (2023). Convergent incremental potential contact. arXiv 2307.15908 | https://arxiv.org/abs/2307.15908 | arXiv | abstract |
| `tepole2015` | Buganza Tepole A, Kabaria H, Bletzinger K-U, Kuhl E (2015). Isogeometric Kirchhoff–Love shell formulations for biological membranes. Computer Methods in Applied Mechanics and Engineering 293:328–347 | 10.1016/j.cma.2015.05.006; PMC4522709 | NIH author manuscript | full |
| `kiendl2009` | Kiendl J, Bletzinger K-U, Linhard J, Wüchner R (2009). Isogeometric shell analysis with Kirchhoff–Love elements. Computer Methods in Applied Mechanics and Engineering 198(49–52):3902–3914 | 10.1016/j.cma.2009.08.013 | closed | record |
| `cirak2000` | Cirak F, Ortiz M, Schröder P (2000). Subdivision surfaces: a new paradigm for thin-shell finite-element analysis. International Journal for Numerical Methods in Engineering 47(12):2039–2072 | 10.1002/(SICI)1097-0207(20000430)47:12<2039::AID-NME872>3.0.CO;2-1 | closed | record |
| `grinspun2003` | Grinspun E, Hirani AN, Desbrun M, Schröder P (2003). Discrete shells. Proc. ACM SIGGRAPH/Eurographics Symposium on Computer Animation, 62–67 | Eurographics handle 10.2312/SCA03/062-067 (not resolved by Crossref); https://diglib.eg.org/handle/10.2312/SCA.SCA03.062-067 | — | abstract |
| `baraff-witkin-1998` | Baraff D, Witkin A (1998). Large steps in cloth simulation. Proc. SIGGRAPH 98, 43–54 | 10.1145/280814.280821 | — | record |
| `bathe-dvorkin-1985` | Bathe K-J, Dvorkin EN (1985). A four-node plate bending element based on Mindlin/Reissner plate theory and a mixed interpolation. International Journal for Numerical Methods in Engineering 21(2):367–383 | 10.1002/nme.1620210213 | closed | record |
| `hauptmann1998` | Hauptmann R, Schweizerhof K (1998). A systematic development of 'solid-shell' element formulations for linear and non-linear analyses employing only displacement degrees of freedom. International Journal for Numerical Methods in Engineering 42(1):49–69 | 10.1002/(SICI)1097-0207(19980515)42:1<49::AID-NME349>3.0.CO;2-2 | closed | record |
| `reese2007` | Reese S (2007). A large deformation solid-shell concept based on reduced integration with hourglass stabilization. International Journal for Numerical Methods in Engineering 69(8):1671–1716 | 10.1002/nme.1827 | closed | record |
| `gasser2006` | Gasser TC, Ogden RW, Holzapfel GA (2006). Hyperelastic modelling of arterial layers with distributed collagen fibre orientations. Journal of the Royal Society Interface 3(6):15–35 | 10.1098/rsif.2005.0073 | — | record |
| `steigmann1990` | Steigmann DJ (1990). Tension-field theory. Proceedings of the Royal Society A 429(1876):141–173 | 10.1098/rspa.1990.0055 | closed | record |
| `limbert2017` | Limbert G (2017). Mathematical and computational modelling of skin biophysics: a review. Proceedings of the Royal Society A 473(2203):20170257 | 10.1098/rspa.2017.0257; PMC5549575 | CC BY 4.0 | partial (first 100,000 characters: layers, constitutive models, thickness) |
| `li2013-thinskin` | Li D, Sueda S, Neog DR, Pai DK (2013). Thin skin elastodynamics. ACM Transactions on Graphics 32(4):49 | 10.1145/2461912.2462008 | — | record |
| `fan2014` | Fan Y, Litven J, Pai DK (2014). Active volumetric musculoskeletal systems. ACM Transactions on Graphics 33(4):152 | 10.1145/2601097.2601215; https://www.cs.ubc.ca/sites/default/files/research/papers/2014/06/papfinal.pdf | author copy | partial (sections 1–4, 8; close contact, Table 1) |
| `levin2011-eulerian` | Levin DIW, Litven J, Jones GL, Sueda S, Pai DK (2011). Eulerian solid simulation with contact. ACM Transactions on Graphics 30(4):36 | 10.1145/2010324.1964931 | — | record |
| `pavan2017` | Pavan PG, Pachera P, Forestiero A, Natali AN (2017). Investigation of interaction phenomena between crural fascia and muscles by using a three-dimensional numerical model. Medical & Biological Engineering & Computing 55(9):1683–1691 | 10.1007/s11517-017-1615-0 | closed | abstract |
| `pavan2015` | Pavan PG, Pachera P, Stecco C, Natali AN (2015). Biomechanical behavior of human crural fascia in anterior and posterior regions of the lower limb. Medical & Biological Engineering & Computing 53(10):951–959 | 10.1007/s11517-015-1308-5 | closed | record |
| `rahemi2014` | Rahemi H, Nigam N, Wakeling JM (2014). Regionalizing muscle activity causes changes to the magnitude and direction of the force from whole muscles—a modeling study. Frontiers in Physiology 5:298 | 10.3389/fphys.2014.00298 | CC BY | record (search summary only) |
| `zhang2019-elastica` | Zhang X, Chan FK, Parthasarathy T, Gazzola M (2019). Modeling and simulation of complex dynamic musculoskeletal architectures. Nature Communications 10:4825 | 10.1038/s41467-019-12759-5; PMC6811595 | CC BY 4.0 | full (first 100,000 of 118,610 characters: methods, elbow, limitations) |
| `sueda2008` | Sueda S, Kaufman A, Pai DK (2008). Musculotendon simulation for hand animation. ACM Transactions on Graphics 27(3):83 | 10.1145/1360612.1360682; https://www.cs.ubc.ca/labs/sensorimotor/projects/hands_sig08/SuedaKaufmanPai08.pdf | author copy | partial (sections 3, 7) |
| `bergou2008` | Bergou M, Wardetzky M, Robinson S, Audoly B, Grinspun E (2008). Discrete elastic rods. ACM Transactions on Graphics 27(3):63 | 10.1145/1360612.1360662 | — | record |
| `simo1985-beam` | Simo JC (1985). A finite strain beam formulation. The three-dimensional dynamic problem. Part I. Computer Methods in Applied Mechanics and Engineering 49(1):55–70 | 10.1016/0045-7825(85)90050-7 | closed | record |
| `antman2005` | Antman SS (2005). Nonlinear Problems of Elasticity, 2nd ed. Springer | 10.1007/0-387-27649-1 | closed | record |
| `rubin2000` | Rubin MB (2000). Cosserat Theories: Shells, Rods and Points. Springer (Solid Mechanics and Its Applications 79) | 10.1007/978-94-015-9379-3 | closed | record |
| `meier2017-beam-contact` | Meier C, Wall WA, Popp A (2017). A unified approach for beam-to-beam contact. Computer Methods in Applied Mechanics and Engineering 315:972–1010 | 10.1016/j.cma.2016.11.028 | — | record |
| `steinbrecher2020` | Steinbrecher I, Mayr M, Grill MJ, Kremheller J, Meier C, Popp A (2020). A mortar-type finite element approach for embedding 1D beams into 3D solid volumes. Computational Mechanics 66(6):1377–1398 | 10.1007/s00466-020-01907-0; arXiv 1912.04153 | arXiv preprint | partial (arXiv text: sections 1–4: singularity, patch tests, GPTS against mortar, convergence) |
| `steinbrecher2022` | Steinbrecher I, Popp A, Meier C (2022). Consistent coupling of positions and rotations for embedding 1D Cosserat beams into 3D solid volumes. Computational Mechanics 69:701–732 | 10.1007/s00466-021-02111-4 | open access | record |
| `steinbrecher2025` | Steinbrecher I, Hagmeyer N, Meier C, Popp A (2025). A consistent mixed-dimensional coupling approach for 1D Cosserat beams and 2D surfaces in 3D space. Computational Mechanics 76(5):1233–1260 | arXiv 2210.16010 | open access | abstract |
| `thirugnanasambanthar-esv` | Thirugnanasambanthar M, Gromer A, Ditthardt M, Kleinbach C, Martynenko OV, Schmitt S. Investigating the influence of the 3D muscle representation with hybrid active properties in the Ansys Hans human body model for vehicle safety applications. 28th International Technical Conference on the Enhanced Safety of Vehicles (ESV), paper 26-0163 (year as printed in the paper number; not checked further) | https://static.nhtsa.gov/esv/pdf/ESV/Proceedings/28/ESV26-0163_Paper_Mukund_Thirugnanasambanthar.pdf | not stated | abstract (and section headings) |
| `horgan1982` | Horgan CO (1982). Saint-Venant end effects in composites. Journal of Composite Materials 16(5):411–422 | 10.1177/002199838201600506 | closed | abstract |
| `choi-horgan-1977` | Choi I, Horgan CO (1977). Saint-Venant's principle and end effects in anisotropic elasticity. Journal of Applied Mechanics 44(3):424–430 | 10.1115/1.3424095 | closed | abstract |
| `handsfield2017` | Handsfield GG, Inouye JM, Slane LC, Thelen DG, Miller GW, Blemker SS (2017). A 3D model of the Achilles tendon to determine the mechanisms underlying nonuniform tendon displacements. Journal of Biomechanics 51:17–25 | 10.1016/j.jbiomech.2016.11.062; PMC6383718 | NIH author manuscript | full |
| `diniz2022` | Diniz P, Quental C, Violindo P, Veiga Gomes J, Pereira H, Kerkhoffs GMMJ, Castelo Ferreira F, Folgado J (2023; online 2022). Design and validation of a finite element model of the aponeurotic and free Achilles tendon. Journal of Orthopaedic Research 41(3):534–545 | 10.1002/jor.25408; Amsterdam UMC repository PDF | Wiley; the downloaded copy states OA articles are governed by the Creative Commons licence, which was not confirmed | full (methods, mesh convergence, results) |
| `thorpe2012` | Thorpe CT, Udeze CP, Birch HL, Clegg PD, Screen HRC (2012). Specialization of tendon mechanical properties results from interfascicular differences. Journal of the Royal Society Interface 9(76):3108–3117 | 10.1098/rsif.2012.0362; PMC3479922 | CC BY | abstract |
| `genin2009` | Genin GM, Kent A, Birman V, Wopenka B, Pasteris JD, Marquez PJ, Thomopoulos S (2009). Functional grading of mineral and collagen in the attachment of tendon to bone. Biophysical Journal 97(4):976–985 | 10.1016/j.bpj.2009.05.043; PMC2726319 | — | abstract |
| `thomopoulos2006` | Thomopoulos S, Marquez JP, Weinberger B, Birman V, Genin GM (2006). Collagen fiber orientation at the tendon to bone insertion and its influence on stress concentrations. Journal of Biomechanics 39(10):1842–1851 | 10.1016/j.jbiomech.2005.05.021 | — | record |
| `benjamin-ralphs-1998` | Benjamin M, Ralphs JR (1998). Fibrocartilage in tendons and ligaments—an adaptation to compressive load. Journal of Anatomy 193(4):481–494 | 10.1046/j.1469-7580.1998.19340481.x | — | record |
| `uchiyama1995` | Uchiyama S, Coert JH, Berglund L, Amadio PC, An KN (1995). Method for the measurement of friction between tendon and pulley. Journal of Orthopaedic Research 13(1):83–89 | 10.1002/jor.1100130113 | closed | record |
| `puso-laursen-2004` | Puso MA, Laursen TA (2004). A mortar segment-to-segment contact method for large deformation solid mechanics. Computer Methods in Applied Mechanics and Engineering 193(6–8):601–629 | 10.1016/j.cma.2003.10.010 | closed | record |
| `puso2004eccomas` | Puso MA, Laursen TA, Solberg J (2004). A 3D frictional segment-to-segment contact method for large deformations and quadratic elements. ECCOMAS 2004; LLNL report UCRL-JRNL-203338 | https://www.osti.gov/servlets/purl/15014076 | US government report | partial (abstract, introduction, examples) |
| `puso2004-mortar-tie` | Puso MA (2004). A 3D mortar method for solid mechanics. International Journal for Numerical Methods in Engineering 59(3):315–336 | 10.1002/nme.865 | closed | record |
| `popp2009` | Popp A, Gee MW, Wall WA (2009). A finite deformation mortar contact formulation using a primal–dual active set strategy. International Journal for Numerical Methods in Engineering 79(11):1354–1391 | 10.1002/nme.2614 | closed | record |
| `el-abbasi-bathe-2001` | El-Abbasi N, Bathe K-J (2001). Stability and patch test performance of contact discretizations and a new solution algorithm. Computers & Structures 79(16):1473–1486 | 10.1016/S0045-7949(01)00048-7 | closed | record |
| `zimmerman-ateshian-2018` | Zimmerman BK, Ateshian GA (2018). A surface-to-surface finite element algorithm for large deformation frictional contact in FEBio. Journal of Biomechanical Engineering 140(8):081013 | 10.1115/1.4040497; PMC6056201 | NIH author manuscript | abstract |
| `maas2012-febio` | Maas SA, Ellis BJ, Ateshian GA, Weiss JA (2012). FEBio: finite elements for biomechanics. Journal of Biomechanical Engineering 134(1):011005 | 10.1115/1.4005694 | — | record |
| `febio-tied` | FEBio developers. FEBio Feature Manual: tied-elastic, tied-facet-on-facet, tied-node-on-facet interfaces | https://febiosoftware.github.io/febio-feature-manual/features/solid_surfaceinteraction_tied-elastic | — | record (search summary) |
| `febio-sticky` | FEBio developers. FEBio Feature Manual: sticky interface | https://febiosoftware.github.io/febio-feature-manual/features/solid_surfaceinteraction_sticky | — | record (search summary) |
| `yucesoy2002` | Yucesoy CA, Koopman BHFJM, Huijing PA, Grootenboer HJ (2002). Three-dimensional finite element modeling of skeletal muscle using a two-domain approach: linked fiber-matrix mesh model. Journal of Biomechanics 35(9):1253–1262 | 10.1016/S0021-9290(02)00069-6 | closed | record (a lead for myofascial force transmission as two linked meshes; not used above) |

**Registry entries whose reading was extended this round** (notes to add):

| Existing id | What was read now |
|---|---|
| `li2020-ipc` | Sections 2.1 (accuracy definitions: admissibility, positivity, injectivity, ϵ-complementarity), 5 (lagged friction: "we do not have convergence guarantees for lagging"), 8.1–8.2 (comparisons: "unconditionally robust"), 9 (conclusion), Fig. 23 (e.g. 7K nodes, 28K tets: 2.8 s and 6.6 iterations per step). Authors' PDF |
| `febio-sliding-elastic` | Full parameter list: facet-on-facet; `tension` prevents separation while allowing sliding; `fric_coeff`; `two_pass`; shell flags |
| `teran2005`, `avci-rohrle-2024`, `knaus2022`, `rehorn-blemker-2010`, `blemker-delp-2005`, `rohrle2017`, `weiss2002`, `maganaris1999` | Used as registered; nothing new read |
