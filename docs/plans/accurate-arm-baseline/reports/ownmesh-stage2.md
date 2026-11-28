# Own-mesh stage 2: shape models of the humerus, ulna and radius from nine MULTIS donors, in our own Rust code

Written on 2026-11-28 by the own-mesh lane, stage 2 of R22a (`r22a-own-mesh-pipeline.md`), on branch `worktree-agent-a78e2fb2f6c198e9d` from `feature/accurate-arm-baseline` at `c7a0d396`. ShapeWorks was not installed (the owner's choice): the correspondence, Procrustes and principal components are a new workspace crate, `crates/bone_shape`. No solver, tissue, joint, hand or book file was touched, and the model's bones are unchanged. No helper was used.

**Labels.**
- **Computed here** marks `crates/bone_shape` and `tools/research/ownmesh2/`. The numbers are in `models/imaging/multis-invitro/shape/shape_model.json` and `tools/research/ownmesh2/out_tables.txt`, `out_atlas.txt`.
- **Constructed** marks a rule chosen here. **(judgement)** marks a reading of the evidence.
- "Stage 1" is `ownmesh-stage1.md`; its meshes, frames and landmarks are the only input.

## Summary

**State: stopped early at the coordinator's request (the owner needed the machine).** The shape models are built and committed; the measurement check ran on the mean and on donors 004 and 008 only; the byte-for-byte rerun (`--check`) and the workspace tests were not run. Section 8 says how to resume.

1. **Code.** `crates/bone_shape` (Rust, no new dependency): PLY I/O, non-rigid template fit, generalised Procrustes (size kept and removed), principal components with leave-one-out generalisation and specificity; 14 unit tests on synthetic shapes with known answers, all passing; clippy and rustfmt clean.
2. **Correspondence.** A genus-0 template per bone (the medoid donor remeshed to 1.5 mm edges, then the first pass's mean), fitted to each donor in its ISB frame, held to the surface landmarks. Both-ways surface distance per donor: mean 0.026–0.065 mm, 95th percentile 0.074–0.196 mm, RMS ≤ 0.14 mm (stage 1's criterion: under 0.65 mm). Every fitted surface has Euler characteristic 2: the four stage-1 handles are gone. Folds: 0–0.8 % of triangles, at tips and creases (section 2.2).
3. **Statistics.** Form (size kept): mode 1 is size (94–97 % of the variance; |r| 0.91 with stature); by the stated leave-one-out rule 2 modes are kept per bone. Size-free shape: 3 (humerus), 1 (ulna), 0 (radius) modes.
4. **The mean against the measurements** (section 4): lengths, head, TEW and the elbow-end relations match the nine donors' means within 0.1–0.8 mm (H1 323.9 against 324.0; ulna − radius 17.64 against 17.40; olecranon span 27.85 against 27.40; coronoid −2.25 against −2.35). The mean's ulnar styloid reads 0.66 mm beyond the dome against the donors' 2.54 (averaging blunts it), and the notch arc 180.0° against 190.2° (the surface input reads about 6° low).
5. **The atlas against the mean:** 4.4–4.7 % shorter; scaled to the same area and aligned, 1.1–2.0 mm apart on average; the ulna's surface area is 27 % smaller.
6. **Not swapped.** Section 6 is the stage 3 plan; two owner questions (sex weighting; size).

## 1. Inputs and code

- **Inputs** (stage 1, committed): the 27 surfaces `models/imaging/multis-invitro/bones/d<donor>_<bone>.ply` (closed, 1.3 mm edges, CT world frame; four with one to three handles), and each donor's ISB frames and landmarks (`tools/research/ownmesh1/out/d<donor>_measure.json`). Nine right arms, 4 F and 5 M, 39–65 y, statures 145–198 cm (mean 171.6). No CT was read.
- **Crate `bone_shape`** (Apache-2.0 like the workspace; follows the Standards Engine's Rust and library profiles):
  - `ply`: the binary PLY that stage 1 writes, read with every count checked against the bytes present;
  - `fit`: the non-rigid registration (section 2);
  - `procrustes`: alignment (Umeyama's rotation and scale, `umeyama1991`) and generalised Procrustes (`gower1975`), size kept or removed;
  - `pca`: principal components from the Gram matrix, leave-one-out generalisation, specificity (`davies2002ssm`'s three measures);
  - `rng`: a seeded SplitMix64 generator for the sampled measure;
  - the binary `bone_shape`, which rebuilds every output from the stage-1 files, and with `--check` compares them byte for byte.
- **Dependencies.** No new crate: `biomech`'s triangle mesh, closest-point hierarchy and isotropic remesher (`botsch2004`), `nalgebra`'s SVD and symmetric eigensolver, and `faer` 0.24's sparse Cholesky (already in the lock file for `biomech`'s tissue solver, same features). One factorisation of the normal equations solves the three coordinates.
- **Unit tests** (14, synthetic shapes with known answers): PLY round trip and a truncated file; a known similarity recovered exactly and no reflection returned; generalised Procrustes undoing known rotations, translations and sizes, and the mean of noisy copies near the truth; two known deformation fields found as exactly two modes with their scores; leave-one-out exact (to 1e-9) once those two modes are kept, on a shape whose mirror symmetries make the best alignment exactly the identity; a template fitted to itself staying put (1e-9); a sphere fitted to a finer ellipsoid with a bump (mean 0.05, largest 0.6 of 10), keeping its triangles; landmarks carrying correspondence round a sphere turned 20° (each held point within 0.2 of its place, its neighbours more than half-way); the generator's normal deviates.

## 2. Correspondence: a genus-0 template fitted to every donor

### 2.1 The method (constructed; `bone_shape::fit`)

Each donor's surface is moved into its own ISB frame (stage 1, section 4). A template surface is placed on it by the similarity (rotation, translation, scale) that best maps the template's landmarks onto the donor's, and then fitted by iterative closest points with a smoothness term whose weight falls in steps (the approach of `amberg2007nicp`). Each iteration solves, by sparse Cholesky, the least-squares problem

- **template to donor:** each template vertex to the closest point of the donor's surface;
- **donor to template:** each donor vertex to the closest point of the present template surface (its triangle's corners with barycentric weights), weighted by the template's vertex count over the donor's, so the two directions weigh alike. This direction pulls the template into the donor's tips and ridges, which the first alone leaves short;
- **smoothness:** α |L (X − X₀)|², the bending of the displacement by the uniform Laplacian L of the template's vertex graph. It is nearly zero for any affine map of the template, so the starting size and orientation cost nothing and only local distortion is resisted;
- **landmarks:** each surface landmark held to the donor's (weight 10).

Correspondences further apart than 8 mm, or whose surfaces face more than 60° apart, are dropped. α falls 1000, 300, 100, 30, 10, 3, 1, with at most 15 iterations each (a level ends when no vertex moves 0.01 mm). The template keeps its triangles, so every fitted surface has the template's topology: a genus-0 template closes the donors' handles by construction.

**Landmarks.** Placing: GH, EL, EM (humerus); the coronoid and olecranon tips, the dome's centre point and US (ulna); RS, the distal-end centre, the head's top centre and the sigmoid notch's base (radius). Held during the fit: the same, less GH, which is a sphere's centre and not on the surface. Each is projected onto its surface (template and donor alike).

**Template.**
- **Pass 1:** the donor whose surface lies nearest the others' (mean of the two one-way mean distances, each other donor placed on it by the landmark similarity), among those with Euler characteristic 2. Chosen: humerus 005 (2.04 mm), ulna 010 (2.23 mm), radius 007 (1.61 mm). Remeshed by `biomech`'s isotropic remesher to 1.5 mm edges (6 iterations): edges 1.26–1.81 mm (5th–95th percentile), triangle centres within 0.03 mm (mean) and 0.46 mm (largest) of the donor's surface.
- **Pass 2:** the pass-1 mean (size kept, section 3) as the template, lightly smoothed (5 Taubin iterations, `taubin1995`) and placed by the donors' mean landmarks, so that every donor is fitted from the same central shape, not from one donor's. Pass 2 is what the statistics use.
- Templates: humerus 15,029 vertices (30,054 triangles), ulna 5,999 (11,994), radius 5,173 (10,342).

### 2.2 Fit residuals (pass 2; `shape_model.json`, `fits`)

Surface distance, both ways (each surface's vertices to the other surface), mm:

| Bone | Mean, per donor | 95th percentile | RMS | Largest | Landmark error, largest | Folded triangles | Volume, fitted / donor |
|---|---|---|---|---|---|---|---|
| Humerus | 0.026–0.038 | 0.074–0.110 | 0.040–0.076 | 0.50–2.93 | 0.04 | 0–45 of 30,054 | 0.9992–1.0003 |
| Ulna | 0.032–0.065 | 0.089–0.196 | 0.047–0.140 | 0.53–2.06 | 0.19 | 0–92 of 11,994 | 0.9956–0.9996 |
| Radius | 0.031–0.051 | 0.089–0.149 | 0.044–0.089 | 0.50–2.22 | 0.05 | 0–23 of 10,342 | 0.9982–1.0003 |

Per donor in `out_tables.txt`. Readings:

1. **Stage 1's criterion** (section 7.5, judgement: RMS under half an edge, 0.65 mm) is met by a factor of 4.6 or more in every fit.
2. **The largest distances** are a handful of points at the bones' ends. At most 74 donor vertices of 10,846–33,427 (0.4 %) lie more than 1 mm from the fit (computed here, donors 008–010). In the humerus they are at the head (88–98 % of the length from the distal end) and the distal 5 %, where stage 1 found the handles (86–93 % and the distal 3 %), and at 009's head pockets (stage 1 section 2.2). In the radius they are at the head's rim (96 %).
3. **The handles are gone.** Every fitted surface has Euler characteristic 2, including the four donors whose surfaces do not (humerus 007, 009, 010; radius 010).
4. **Folds.** A triangle is counted folded when its normal has turned more than 90° from the template's. Folds are 0–0.8 % of the triangles, in patches of a few triangles at the styloid tips, the olecranon and the coronoid. The worst is ulna 009 (92; its surface has 28 edges whose two triangles face more than 90° apart, against 1–9 in 004, 005 and 010: computed here). Radius 010's 23 are at its handles.
   - **What was tried (computed here, on the ulna):** stopping the schedule at α = 10 (fewer folds in five donors, as many or more in four, 009 74 against 92; mean residuals about doubled); a membrane term; point-to-plane distances; Taubin-smoothing the template (5 or 20 iterations); dropping the correspondences of vertices round a fold; smoothing the folds open after the fit (which also took 009's styloid off). None removed them without a cost elsewhere. The second pass halved them (in all nine: humerus 233 → 204, ulna 232 → 148, radius 40 → 23).
   - (judgement) They follow creases of the donors' surfaces below the 1.3 mm grid of stage 1's meshes. They are small against the residuals that matter here (the measures, section 4) and are recorded per donor; a fit that cannot fold (a diffeomorphic or as-rigid-as-possible registration) is a later improvement, not needed for the means.
5. **Cost** (45 W CPU limit, one thread, under this session's other load): 1,832, 1,786 and 1,763 factorisations; 300, 117 and 100 s for the humerus, ulna and radius, both passes.

## 3. Shape statistics

### 3.1 Procrustes and principal components (`shape_model.json`, `statistics`)

- Generalised Procrustes converges in 3–6 iterations (the shapes start in their ISB frames). **Form** keeps size (rotation and translation only), as the model's default anatomy needs; **shape** scales every donor to unit centroid size first.
- The mean form is put back in the donors' frame: the rigid map of the Procrustes mean onto the average of the fits as they lie in their own ISB frames ("the mean ISB frame").

Variance shares of the first modes, and the leave-one-out error (each donor reconstructed by a model of the other eight; mean vertex distance, mm, mean over the nine):

| Bone | Form: mode 1, 2, 3 | Form LOO error, 0 / 1 / 2 / 3 / 7 modes | Shape: mode 1, 2, 3 | Shape LOO error, 0 / 1 / 2 / 3 modes |
|---|---|---|---|---|
| Humerus | 96.2, 1.9, 0.8 % | 10.40 / 2.53 / 2.18 / 2.16 / 1.67 | 51.1, 17.8, 14.4 % | 2.30 / 1.89 / 1.79 / 1.57 |
| Ulna | 93.9, 2.5, 1.2 % | 7.23 / 2.09 / 1.72 / 1.68 / 1.55 | 36.4, 19.0, 15.1 % | 1.93 / 1.67 / 1.65 / 1.58 |
| Radius | 97.1, 1.2, 0.6 % | 7.48 / 1.52 / 1.38 / 1.32 / 1.16 | 35.4, 29.6, 13.6 % | 1.53 / 1.48 / 1.30 / 1.12 |

- **Form mode 1 is size.** Its scores correlate with centroid size at |r| 1.00 and with stature at |r| 0.91 in all three bones (computed here, n 9). Its SD moves the surface by 11.7 (humerus), 7.9 (ulna) and 8.3 mm (radius) RMS.
- **The rest is small.** Form mode 2 moves the surface 1.6, 1.3 and 0.9 mm RMS at 1 SD. Its scores correlate with no recorded variable above |r| 0.45 (stature, sex, age).
- **Specificity** (1,000 shapes drawn from each model, RMS distance to the nearest donor) (form) rises from 2.3–3.8 mm with no mode to 3.0–3.9 mm with all eight: drawn shapes stay about as near the donors as the donors are to each other.

### 3.2 How many modes (constructed rule)

A projection on more modes can only bring a held-out donor nearer, so every lowering of the leave-one-out error is positive and a test against its spread decides nothing. The rule used: **keep modes in order of variance while each lowers the mean leave-one-out error by at least 5 % of the error before it, and at most 3** (stage 1 section 7.4, n 9).

| | Humerus | Ulna | Radius |
|---|---|---|---|
| Form: lowering by mode 1, 2, 3 | 75.7, 14.0, 0.6 % | 71.0, 17.9, 2.2 % | 79.6, 9.3, 4.8 % |
| **Form modes kept** | **2** | **2** | **2** |
| Shape: lowering by mode 1, 2, 3 | 17.6, 5.4, 12.2 % | 13.4, 1.3, 4.4 % | 3.1, 11.7, 13.9 % |
| Shape modes kept | 3 | 1 | 0 |

- **Form: size and one more mode** in each bone, written in `<bone>_mean.ply` (columns `m1x`–`m2z`, the displacement at +1 SD).
- **Shape:** the radius's first size-free mode (35 %) does not generalise (3.1 %); its second and third do (11.7, 13.9 %). (judgement) With nine donors, which directions of size-free shape generalise is itself uncertain. All eight modes' variances, the leave-one-out table and each donor's scores are kept in `shape_model.json` for later personalisation (the data policy), with sex, age, stature and mass.
- The humerus form's mode 4 lowers the error by 21.5 % although mode 3 lowers it by 0.6 %. (judgement) The order by variance in eight donors is not the order of what generalises; another rule (keep the k modes whose reconstruction comes within a share of the all-mode error) would keep 4 or more. The 5 % rule is stated here so that it can be changed.

## 4. The mean against the measurements, the atlas and the joint fit

### 4.1 Method (`tools/research/ownmesh2/measure_shapes.py`)

Stage 1's rules, unchanged, as stage 1 applied them to the atlas: each surface sampled 0.5 mm apart; R24a's `measure`, R24b's `extras` and `distal`, stage 1's humerus measures and frames. Cases: `mean` (the three mean forms put together by the mean placement), `fit:<d>` (donor d's fitted templates), `mesh:<d>` (donor d's stage-1 surfaces). The rules start from the scanner's distal axis (for the mean, the donors' mean of it), because the radius's distal-shaft axis (`jr13`'s `shaft_axis`) does not converge to one line from every start: on 004's surfaces, started from the ulna's ISB axis (10° away) it reads the radial styloid beyond the rim 11.35 mm and the variance 1.19 mm; from the scanner's axis, 7.73 and 2.97 (voxels 5.53 and 3.83; computed here). Each case takes about 8 min.

**Measured before the stop:** `mean`, `fit:004`, `mesh:004`, `fit:008`. Not measured: `mesh:008`, the fits and surfaces of the other donors (section 8).

### 4.2 Results

| Quantity (mm unless stated) | Donors, voxels (stage 1), n 9 | **Mean shape** | Mean − donors | STOP 250 band (stage 1) | 004: surface − voxels; fit − surface | Atlas |
|---|---|---|---|---|---|---|
| Humerus H1 (chord) | 324.0 ± 33.6 | **323.9** | −0.1 | 0.29 | −0.00; −0.05 | 309.8 |
| Head sphere radius | 24.80 ± 2.37 | **25.07** | +0.27 | 0.31 | +0.39; −0.44 | 23.27 |
| TEW | 65.7 ± 6.9 | **64.9** | −0.8 | 0.28 | −0.64; +0.01 | 63.2 |
| Trochlear groove least radius | 9.88 ± 1.03 | **10.12** | +0.24 | 0.19 | +0.28; −0.02 | 8.27 |
| Capitellum sphere radius | 11.50 ± 1.30 | **12.13** | +0.63 | 0.51 | +0.11; +0.07 | 10.09 |
| Ulna M1 | 266.3 ± 25.7 | **266.2** | −0.1 | 0.16 | −0.04; +0.15 | 255.1 |
| Radius M1 | 248.9 ± 25.4 | **248.6** | −0.3 | 0.50 | −0.32; −0.11 | 237.5 |
| Ulna − radius | 17.40 ± 2.48 | **17.64** | +0.24 | 0.34 | +0.28; +0.26 | 17.60 |
| Ulnar styloid beyond the dome, ulna's axis (jr13) | 2.54 ± 1.79 | **0.66** | −1.88 | 3.17 | +0.24; −0.19 | 0.44 |
| Ulnar variance (jr13; posture) | −0.92 ± 2.90 | **−0.84** | +0.08 | 1.25 | −0.86; −0.18 | +2.76 |
| Radial styloid beyond the rim (posture) | 7.92 ± 1.79 | **6.16** | −1.76 | 2.62 | +2.21; +0.57 | 7.71 |
| Olecranon tip beyond the head's top (posture) | 29.75 ± 1.72 | **30.09** | +0.34 | 0.27 | +0.14; +0.31 | 22.86 |
| Coronoid beyond the head's top (posture) | −2.35 ± 0.92 | **−2.25** | +0.10 | 0.28 | −0.33; −0.03 | +1.07 |
| Coronoid beyond the rim plane (posture) | −2.30 ± 1.19 | **−1.89** | +0.41 | 0.40 | +0.14; −0.14 | −0.08 |
| Olecranon to coronoid tip, ulna's axis | 27.40 ± 1.51 | **27.85** | +0.45 | 0.11 | −0.19; +0.28 | 23.93 |
| Trochlear notch arc (°) | 190.2 ± 7.8 | **180.0** | −10.2 | 1.10 | −6.42; +0.53 | 187.7 |
| Forearm rotation proxy (°) | 63 ± 33 | **59** | −4 | 0.87 | −1.36; +0.40 | 18 |

(Atlas: stage 1's row, the same rules. 004's columns: computed here; 008's fit is in `out/` but its surface case was not run.)

Readings:

1. **The mean form keeps the donors' means.** Every length, the head, the TEW and the four elbow-end relations lie within 0.8 mm of the nine donors' means, a small fraction of their SDs. The elbow-end relations on which the atlas is −4.0 SD (olecranon) and +3.7 SD (coronoid) read as the donors do.
2. **The fit itself changes little** (004, fit − surface): ≤ 0.31 mm on every length and elbow relation, 0.44 mm on the head radius, 0.57 mm on the radial styloid. The surface input against the voxels (surface − voxels) is about as large or larger on the same quantities (TEW −0.64, radial styloid +2.21, notch arc −6.4°): part of each mean-against-voxels difference is the change of input, not the model. With one donor this is indicative only.
3. **The styloid is blunted by averaging.** The mean's landmark-based styloid (US beyond the dome centre along Y) is 2.09 mm against the donors' 2.23 (computed here), but by the jr13 rule it reads 0.66 and by the neck rule 0.00. The donors' styloids sit at different angles round the head (US 10 mm dorsal to 6 mm volar in their frames), so their mean lies nearer the head's centre line, inside the rule's 3 mm "dome" core. (judgement) For the model, the styloid needs either a landmark at its base in the fit or the joint fit's styloid term `s` on the mean bone; the rule's reading on a mean shape is not a population mean.
4. **The notch arc** reads 180.0° on the mean, 179.5° on 004's fit and 179.0° on its surface, against 185.4° on its voxels: the rule reads about 6° lower on surfaces than on voxels (R24b already found it fragile, up to 10°).
5. **Posture.** The mean placement is a mean pose (rotation proxy 59°); the posture-dependent relations (marked) are read in it.

### 4.3 The atlas against the mean (`compare_atlas.py`, `out_atlas.txt`)

| Bone | By the ISB frames, mean distance (mean→atlas; atlas→mean) | Atlas scaled by area | After scaling and rigid ICP | Share of the mean > 2 mm away, fifths from distal |
|---|---|---|---|---|
| Humerus | 3.63; 3.71 mm | × 1.053 | 2.00; 1.78 mm (95th 5.39; 4.79) | 49, 17, 39, 24, 53 % |
| Ulna | 4.28; 2.88 | × 1.126 | 1.45; 1.32 (4.28; 4.21) | 28, 11, 22, 5, 37 % |
| Radius | 2.42; 1.72 | × 1.074 | 1.35; 1.12 (3.62; 2.95) | 41, 15, 7, 2, 30 % |

The atlas bones are smaller (by area 10, 27 and 15 %) and differ most at the ends, where the joints are: the elbow end of the humerus and ulna and both ends of the radius.

### 4.4 The joint fit's relations on the mean (`../jr15/joint_fit.py`)

| Relation | Target | Mean shape | Atlas |
|---|---|---|---|
| `difference` | 17.2 ± 3.17 | 17.64 (+0.14 SD) | 17.60 (+0.13) |
| `styloid` | 2.55 ± 1.86 | 0.66 (−1.02; see 4.2 item 3) | 0.44 (−1.14) |
| `olecranon_span` | 27.46 ± 1.52 | 27.85 (+0.26) | 23.93 (−2.32) |
| `radius_m1`, `ulna_m1` (hong2021 × atlas stature) | 240.2, 257.5 ± 13 | 248.6, 266.2 (+0.65, +0.67) | 237.5, 255.1 |
| `head_coronoid` | 0.57 ± 0.74 | −2.25 (−3.8) | +1.07 (+0.68) |
| Reported: olecranon beyond the head's top | 29.78 ± 1.65 | 30.09 (+0.19) | 22.86 (−4.19) |
| Reported: radial styloid beyond the rim | 7.23 ± 1.60 | 6.16 (−0.67) | 7.71 (+0.30) |

## 5. What is committed, and reproducibility

- `crates/bone_shape/` (workspace member) with its tests.
- `models/imaging/multis-invitro/shape/` (5.9 MB; derived from MULTIS, Cleveland Clinic Foundation, simtk.org/projects/multis, CC BY 4.0; the changes, segmented, meshed, template-fitted and averaged, are named in each file's header and in `shape_model.json`'s `credit`):
  - `<bone>_mean.ply`: the mean form in the mean ISB frame (mm), with the two kept form modes as +1 SD displacement columns;
  - `<bone>_donors.ply`: the same triangles, the mean and each donor's fitted template in its own ISB frame: the correspondence everything else is computed from;
  - `shape_model.json`: templates, both passes' residuals, Procrustes, all modes' variances, leave-one-out and specificity tables, each donor's scores with metadata, the mean landmarks, and the mean placement of the ulna and radius in the humerus frame (the chordal mean of the nine donors' rotations, the mean of their translations; constructed).
- `tools/research/ownmesh2/`: `measure_shapes.py` and `check_tables.py` (section 4), `compare_atlas.py`, `run.sh`, `README.md`, the tables and `out/`.
- **Reproducible:** single thread, fixed orderings (sorted maps), a seeded generator, f32 outputs; `bone_shape -- . --check` rebuilds everything in memory and compares bytes. **Not confirmed** this round: a `--check` run was started and stopped before it finished (the wind-down), so the committed files come from one run and no second run was compared.
- `reference/sources/shape-models.toml`: the five method sources (below).

## 6. For stage 3: what replacing the atlas bones would change

Nothing was swapped. The atlas humerus, ulna and radius (`FJ3368`, `FJ3391`, `FJ3349`) enter the model in these places (found by name in the repository):

- **The skeleton** (`arm_builder/src/skeleton.rs`, `models/arm/spec.toml`): joint centres and axes measured on the atlas bones; segment masses from body-segment proportions.
- **The elbow** (`elbow-spec.toml`, `elbow-seated.json`, `elbow/seating.rs`, joint rounds 5–18): the seated ulna and radius slide, the trochlea's refitted lateral flank, the notch widening, the cartilage map; the DRUJ and forearm paths (`elbow-druj.json`, `elbow-forearm-paths.json`); the ulna shortened to the measured variance (`ulna_length.rs`, the joint fit's `c`).
- **Muscles** (`muscles.rs`): attachments are where each atlas muscle surface lies on its bone (within `contact_reach_mm`), wrapping surfaces are sized from the atlas pose, shafts are cylinders on the bones. Every attachment on the three bones is defined by contact with the atlas bone surface.
- **Ligaments, cartilage, footprints** (`ligaments.json`, `cartilage.json`, `footprints/`), the **tissue and volume** builds (`tissue-spec.toml`, `volume/volume-rules.toml`), **bone strain** (`bone_strain.rs`, `bone_surfaces.rs`), and the labs that draw the bones (`biomech_labs`, `labs/arm/bones.rs`).

**Stage 3, proposed** (constructed):

1. **Map the atlas onto the mean.** Remesh each atlas bone to 1.5 mm and fit it to the mean form with `bone_shape::fit`, held to the same landmarks (the atlas has them: stage 1's `atlas_measure.json`). This gives every atlas surface point its place on the mean bone. Report the fit's residuals as in section 2.2.
2. **Carry every attachment through the map.** Each muscle attachment, ligament insertion, cartilage patch and footprint is a set of atlas-bone points (or is found by contact with them); map those points, not the muscles. Where a measured attachment position exists (the cuff footprints of `vanbeesel2025-cuff`, the measured infraspinatus footprint, the elbow ligaments of the joint rounds), compare the mapped site with it, like for like. The atlas muscle surfaces then no longer touch the bones everywhere; the builder's contact rule needs the mapped sites as input instead (a builder change, owned by the tissue and joint lanes).
3. **Re-seat the elbow and re-run the joint fit on the mean bones.** On the mean (section 4): the olecranon span reads 27.85 mm against the target 27.46 ± 1.52 (atlas 23.93, which needed the olecranon correction `o` = 3.56 mm); the olecranon projection 30.09 against 29.78 ± 1.65 (atlas 22.86, −4.2 SD); the coronoid at the head's top −2.25 against −2.32 ± 0.94 (atlas +1.07, +3.6 SD). So `o` should fall to about zero. The ulna shortening `c` (3.9 mm) and the head seating `dr`, `dv` (2.3, 0.8 mm) were fitted to the atlas's +2.76 mm variance and its DRUJ; the mean reads −0.84 mm (the donors −0.92 ± 2.90; mean pose), so they are to be re-fitted, not carried over. `head_coronoid` (Doornberg's +0.57 ± 0.74) stays unresolved: MULTIS and its mean read −2.3 (R24b item 3). The styloid relation needs the styloid first (section 4).
4. **Sizes and what moves with them.** The mean form is longer than the atlas: humerus 323.9 against 309.8 mm (+4.6 %), ulna 266.2 against 255.1 (+4.4 %), radius 248.6 against 237.5 (+4.7 %); and thicker, most in the ulna (surface area +27 %, section 4.2; bone round 2 found the atlas's forearm sections 17–22 % smaller). Every quantity the model computes from bone geometry moves: muscle path lengths and moment arms, tendon slack lengths (they take up the rest of the path), joint centres, bone strain sections, the tissue volume. Measured tests stay as they are; regression windows that pin the model's own values are re-pinned with a comment.
5. **Validate before the switch** (the anatomy-not-optional rule): the measured elbow and forearm tests on the mean bones, each against its measurement, before the mean becomes the default; until then a toggle stages it.

**Owner questions (genuine trade-offs):**
- **Sex weighting.** The mean weights the donors by number (4 F, 5 M; R22a section 3.3 left this to the owner). Weighting the sexes equally would move it by a few millimetres in length (men are 28–40 mm longer, stage 1 section 5.2 item 6). Should the default bones weight the sexes equally, or by n?
- **Size.** The donors' mean stature is 171.6 cm, the model's 1.72 m; but their bones are about 4 % longer than `hong2021`'s proportions of their recorded statures (stage 1 section 5.2 item 3), and the atlas subject's lie at −0.4 SD. Should the default take the mean form at its own size (the data policy's measured mean, n 9), or the mean shape scaled to the bone lengths a 1.72 m adult has by `hong2021`'s proportions?

## 7. Checks run

- `cargo test --profile measure -p bone_shape`: 14 passed, 0 failed (before the last clippy edits; those changed only how four comparisons are written).
- `cargo clippy --profile measure -p bone_shape --all-targets`: clean; `cargo fmt -p bone_shape -- --check`: clean.
- `python3 tools/book/sources.py check` after merging `feature/accurate-arm-baseline`: 2,263 sources ok.
- **Not run** (the coordinator stopped the round to free the machine): the workspace tests, `arm_builder --check`, `./book/build.sh`, labcheck, and a completed `bone_shape --check`. No solver, builder, book, lab or proof file was changed.

## 8. What remains, and how to resume

1. **Measurement check, the other donors** (about 8 min a case, one at a time): `<main>/.tools/seg-env/bin/python -I tools/research/ownmesh2/measure_shapes.py . mesh:008 fit:012 mesh:012 fit:005 fit:006 fit:007 fit:009 fit:010 fit:011`, then `python3 -I tools/research/ownmesh2/check_tables.py --write`. The table then gives the fits' mean and SD (n 9) against the mean shape, and fit − surface on 004, 008 and 012. Done: `mean`, `fit:004`, `mesh:004`, `fit:008`.
2. **Reproducibility:** `cargo run --profile measure -p bone_shape --bin bone_shape -- . --check` (about 9 min at 45 W), and `cargo test --profile measure -p bone_shape` once more.
3. **The common brief's checks:** workspace tests (one profile), `arm_builder --check`, the book build, labcheck.
4. **Improvements found:** a landmark at the ulnar styloid's base (section 4.2 item 3); a registration that cannot fold (section 2.2 item 4); a mode rule that does not follow the variance order (section 3.2).
5. **Stage 3** as in section 6, after the owner's two answers.

## Sources

| Id | Citation | Use |
|---|---|---|
| `multis-simtk`, `schimmoeller2020` | MULTIS in vitro (Cleveland Clinic Foundation), CC BY 4.0 | the donors (through stage 1) |
| `wu-isb-upper-limb-2005` | Wu et al. 2005 | the frames (stage 1) |
| `amberg2007nicp` (**new**, registry) | Amberg, Romdhani, Vetter 2007, CVPR | the fit's approach, named |
| `umeyama1991` (**new**, registry) | Umeyama 1991, IEEE TPAMI 13:376 | alignment, named |
| `gower1975` (**new**, registry) | Gower 1975, Psychometrika 40:33 | generalised Procrustes, named |
| `davies2002ssm` (**new**, registry) | Davies et al. 2002, IEEE TMI 21:525 | compactness, generalisation, specificity, named |
| `taubin1995` (**new**, registry) | Taubin 1995, SIGGRAPH 95 | the pass-2 template's smoothing, named |
| `botsch2004` | Botsch & Kobbelt 2004 | the remesher (`biomech`), named |
| `bodyparts3d-2009` | the atlas | comparison |
| `hong2021`, `doornberg2006`, `vanriet2007`, `waris2023uv` | the joint fit's targets | comparison (unchanged) |

The five new entries were checked on Crossref (bibliographic record) and are named as methods, not read; the code is held by its own tests.
