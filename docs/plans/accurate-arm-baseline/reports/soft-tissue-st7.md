# Soft-tissue round ST7: the fat's layers held under large slide; MULTIS's probe face; the anterior sections counted

Soft-tissue lane, round ST7, 2026-12-01. Base `feature/accurate-arm-baseline` at `b2de9049` (tissue round 22 merged).
Brief: task 1, the fat-layer tie under large sliding and the probe's edge as MULTIS's probe is, then the anterior sections
like for like; task 2, the staged forearm-ratio curl only after tissue round T24 (the defaults slice) has merged.

**Task 2 was not run: T24 had not merged into `feature/accurate-arm-baseline` at hand-back** (last checked at
`8120406a` (R54a merged)). No default of the arm changed.

**Labels.**
- *Measured*: a number a source gives, or one this round's runs printed (logs in `tools/research/st7/out/`).
- *Derived*: computed from measured values.
- *Judged*: a reading no measurement decides.

Timings are at 45 W on a machine shared with another repository's builds (cargo `-j 2`, `RAYON_NUM_THREADS=2`, one run
at a time). Costs are given by counts.

## Summary

| Step | What was done | Outcome |
|---|---|---|
| Why the layers crossed | traced with a new monitor of each sliding interface against the surface's true closest point (`Block::interface_health`) | **three faults, not one.** (1) ST4–ST6's held planes drifted 0.36–1.1 mm from the surface over a balance and let go of points past the 1 mm reach (2–5 points unpaired at 12.7–15.3 mm push); renewing them until they settle cycles, because a held plane drops the surface's curvature, the only thing that holds a frictionless slide. (2) Searched inside the energy instead, the layers stay together, but Newton's method crawled (300 iterations at 2–4 × 10⁻⁶ N): its stiffness lacked the faceted surface's folds. (3) The tie is one-way: the deep face's nodes passed up through the superficial face between its nodes, by **0.74–1.45 mm** in the limb's sections, off the probe's centre line where ST6's check did not look |
| The fix (solver and set-up) | the tied normal's stiffness at a fold or corner, `k A (I − t tᵀ)` or `k A I` (`interface.rs`, used only when the closest point is searched inside the energy and the interface opts in, `folds`); the probe block's sliding layers searched inside the energy (`ST7_PAIRING`, default `energy`); each sliding pair guarded the other way by frictionless contact beyond 50 μm (`ST7_SIDES`); the crossing check read across the whole block, both ways (`Block::crossed_anywhere`) | the layers slide and **never cross by more than 0.06 mm** at any site, flat block or section, under either probe; every section reaches its peak in 28–34 balances. No tolerance a measured test rests on changed; the crossing check is stricter than ST6's |
| MULTIS's probe | the face read from **MULTIS's own probe meshes** (`multis-probe-stl`, the meshes MULTIS placed in its indentation models), and the 14L5's drawing on the MULTIS wiki | **neither probe has a flat face or square edges.** 14L5: a lens rising 0.2 mm over its middle 7 mm, edges rounded at a radius of 3.4–5.7 mm, flanks at 50–65°; 9L4: a lens of radius 24 mm to ±4.7 mm, a shoulder, edges of radius 2–3 mm. Fitted (lens circle, edge arc, flank; rms 0.08–0.09 mm) and built as a rigid, frictionless, convex face (`ProbeProfile`, `ST7_PROBE`, default `profile` in plane strain) |
| The anterior sections | re-run like for like, both ratios | **both now give readings, and both are counted. UA_A fails: 301 mm/MPa against 591 ± 208, too stiff (−1.40 SD). LA_A fails at the default ratio: 197 against 315 ± 113 (−1.05 SD), and passes with the staged ratio, 238 (−0.68 SD); its fat fails at both (15 against 86 ± 66, −1.1 SD)** |
| The other sites | the flat block (the standing T-F3) and the sections again under the fixes | UA_P passes on both (1,003; section 544, −0.97 SD). **LA_P now passes at the default ratio too** (flat 351, section 326) as well as the staged (294 / 296): ST6's LA_P failure was partly the held planes' fault |
| Task 2, the staged curl | not run | **pending T24** |

## 1. MULTIS's probe face

### 1.1 What MULTIS documents

| Source | What it gives | Label |
|---|---|---|
| `multis-wiki-instrumented` (Infrastructure/InstrumentedUltrasound) | 14L5 "Transducer head dimensions: 4.5 x 0.8 cm"; 9L4 "4.5 x 1.5 cm". Its attachment *Load Cell Probe Placement.pdf* reproduces the 14L5's dimensioned drawing: head 57.4 × 29.6 mm, the lens window 45.5 × 8.6 mm set inside it. No edge radius, no face curvature | measured (manufacturer's drawing, read at 300 dpi; the PDF's text layer reads 8.4) |
| `multis-wiki-layered` (Specifications/LayeredModelDevelopment1 and 2) | "The probe Stls can be found at https://simtk.org/svn/multis/app/Registration/Probe%20STLS/": MULTIS placed these meshes, as rigid bodies, in its own indentation models | — |
| `multis-probe-stl` | `14L5.stl` (118,895 triangles, 57.4 × 110.1 × 30.8 mm) and `9L4.stl` (353,228 triangles, 62.3 × 115.5 × 31.7 mm). The 14L5 mesh's width matches the drawing's 57.4 mm | measured (MULTIS's meshes; scan or CAD not stated) |

The meshes are third-party data the model's code does not read. They stay in git-ignored `local/research-data/multis-probe-stl-st7/`
(`tools/research/st7/fetch_probe_stl.sh` fetches them and checks their sha256). The repository states no licence (data
request 1.ST7). Only the derived profile is committed. No PDF or image is committed.

### 1.2 The face across the limb (`tools/research/st7/probe_face.py`; `out/probe_face.txt`, `probe_face.csv`)

MULTIS held the array along the limb, so the face across the limb is the probe's thin (elevation) direction. The script
sections each mesh at 13 stations along the array's middle 30 mm, takes off a tilt of the mesh (0.86° and 0.32°), and
averages the stations and the two sides into the face's height `h(s)` above its apex at `s` across.

| `s` across (mm) | 14L5: `h` (mm) | slope | local radius (mm) | 9L4: `h` (mm) | slope |
|---|---|---|---|---|---|
| 0 | 0 | 0° | 11 | 0 | 0° |
| 2.0 | 0.15 | 5° | 13 | 0.08 | 5° |
| 3.5 | 0.22 | 5° | 5.0 | 0.25 | 8° |
| 4.0 | 0.29 | 12° | 3.9 | 0.33 | 9° |
| 5.0 | 0.65 | 27° | 3.4 | 0.47 | 5° |
| 6.0 | 1.41 | 45° | 5.7 | 0.50 | 0° |
| 7.0 | 2.58 | 53° | 15 | 0.54 | 8° |
| 8.0 | 4.07 | 58° | 23 | 0.67 | 3° |
| 9.0 | 5.84 | 62° | 41 | 0.89 | 28° |
| 10.0 | 7.88 | 66° | 85 | 1.81 | 54° |

- **14L5** (UA_A, LA_A, LA_P): the lens rises 0.2 mm over its middle 7 mm (a radius of about 18–25 mm), then the edge
  rounds over at a local radius of 3.4–5.7 mm between ±3.5 and ±6 mm, and the flanks run at 50–65°. Its chord is 9.3 mm
  wide at 0.5 mm below the apex, 13.1 mm at 2 mm and 15.9 mm at 4 mm. The stations scatter by 0.04 mm on the lens
  (scan-like).
- **9L4** (UA_P): a lens of radius 24 mm to ±4.7 mm, a shoulder at 0.5 mm out to ±8.3 mm, an edge of radius 2–3 mm,
  flanks at 55–70°.

**So the flat face with square edges of ST3–ST6 is not the probe.** The skin wraps a rounded edge of several millimetres'
radius, not a corner.

### 1.3 The model's face (`out/probe_face_fit.csv`)

A lens circle, an edge arc tangent to it, then a straight flank, so that a node sliding over the face meets no corner.
Fitted by least squares to each face's first 8 mm (the default; derived), and to its first 4 mm (`ST7_PROFILE=shallow`, a
sensitivity):

| Probe | Fitted to | Lens radius | Lens to `±s` | Edge radius | Flank | rms |
|---|---|---|---|---|---|---|
| 14L5 | 8 mm | 28.4 mm | 3.09 mm | 5.57 mm | 60.6° | 0.08 mm |
| 14L5 | 4 mm | 25.3 mm | 3.84 mm | 3.95 mm | 52.9° | 0.03 mm |
| 9L4 | 8 mm | 43.5 mm | 8.36 mm | 2.99 mm | 67.4° | 0.09 mm |
| 9L4 | 4 mm | 43.3 mm | 8.70 mm | 2.05 mm | 61.3° | 0.09 mm |

The 14L5's fitted half-chords at 0.5, 2 and 4 mm below the apex are 4.46, 6.64 and 7.92 mm, against the mesh's 4.66, 6.53
and 7.96 (`multis_probe_faces_are_smooth_and_hold_the_measured_chord`).

**How it is built** (`soft_tissue_block::ProbeProfile`, `ProbeContact`): a rigid, frictionless body above the face,
extruded along the limb (plane strain only; the 3-D block keeps the flat face), pressed on every top node of the probe's
side by ST4's penalty (a thousand times the stiffest layer's shear modulus over the finest spacing). The gap and the
normal come from the closest point on the profile's three pieces. The pressure is still the force over MULTIS's nominal
face, 45 × 8 or 45 × 15 mm, as R25b read the trials, and the layers are read on the probe's centre line, as the images
were. ST4's 1 mm rounded edge stalled Newton's method in about half the trials; the measured face, rounded over 3–6 mm,
converged at every site.

## 2. Why the fat's layers passed through each other

### 2.1 The traces (`out/diagnosis.txt`)

A monitor was added that reads each sliding interface's points against the surface's true closest point, with no reach
(`Block::interface_health`): the points left unpaired, the deepest point below the surface, and the drift, the largest
difference between a point's gap against its held plane and against the true surface.

**At LA_A (the section, staged ratio, ST6's set-up):**

| Push (mm) | After the first solve: drift / deepest | After the second (ST6 read this) | Unpaired |
|---|---|---|---|
| 4.7–4.9 (preload) | 0.04 / −0.01 | 0.00 / −0.00 | 0 |
| 7.5 | 0.36 / −0.36 | 0.07 / −0.07 | 0 |
| 10.1 | 0.40 / −0.40 | 0.35 / −0.35 | 0 |
| 12.7 | 1.09 / −1.05 | unpaired / −0.71 | 2 |
| 15.3 | unpaired / −1.08 | unpaired / −1.29 | 5 |

- **The held plane is a small-slide assumption.** Each point is held against the plane through its closest point, with
  the normal fixed, for a whole solve. Over a solve the superficial fat slides millimetres over a curved deep fat, and the
  plane's error grows as the square of the slide over the curvature's radius. One renewal between two solves left 0.35 mm
  at 10 mm of push.
- **Points past the reach were let go.** A point more than the pairing's 1 mm from the surface at a renewal was left
  unpaired and stored nothing: from then on nothing held it, and it fell through (ST6's 51 mm).

### 2.2 What did not work

- **Renewing until the pairing settles** (`ST7_PAIRING=settled`, a sensitivity): each balance solved again until every
  point's held plane lay within 25 μm of the surface (8 solves at most). The renewals cycle: drift 0.011 ↔ 0.023 mm at
  6.0 mm of push (period 2) on the square-edged probe, and 0.03 → 0.17 → 0.22 → 0.05 mm (period 4) at 8.5 mm under the
  profiled probe; the press failed before or after the preload. The reason is general: for a frictionless slide, the
  surface's curvature is the only thing that holds a point tangentially, and a held plane has none. Each renewal turns
  the plane, and the point slides the other way.
- **The pairing's reach at 4 mm** (ST6) only moved where points were let go.

### 2.3 The closest point inside the energy, with the fold's stiffness (solver)

`SharedInterface` can search the closest point inside every evaluation of the energy (`held: None`, round P10). Then the
tied normal with no rest gap is `½ k A d²`, `d` the distance to the faceted surface: one potential, continuous in its
gradient, which carries the surface's shape into every Newton step. P10 measured Newton's method stalling on it. Traced
here: LA_A's section held the layers within 3 μm but took 300 iterations at 2–4 × 10⁻⁶ N (tolerance 10⁻⁷ N) from 4.8 mm
of push on.

**The cause is the stiffness, not the energy.** The search was given the Gauss–Newton part `k A u uᵀ`, exact where the
closest point lies inside a triangle. On a faceted surface a sliding point spends its time on the folds (the triangles'
edges) and corners, where the closest point stays on the feature as the point moves, and the exact second derivative is
`k A (I − t tᵀ)` on an edge along `t` and `k A I` at a corner (times `(g − g₀)/g`, which is 1 with no rest gap). The
fold's stiffness is what the Gauss–Newton part leaves out, and it is the discrete form of the surface's curvature.

Added: `SharedInterface::feature_block` (`crates/biomech/src/tissue/interface.rs`), used only for a sliding law searched
inside the energy; the factor is kept in [0, 1] so that the block stays positive semi-definite where a rest gap is held.
The projector holds only inside the fold's own region, whose width is the gap times the fold's angle. Applied to every
interface searched inside the energy, it broke P10's `the_saturating_interface_carries_the_bounded_shear` (two blocks on a
flat face: Newton stopped at 2.5 × 10⁻⁹ N against 10⁻¹⁰): on a nearly flat patch a step leaves the region at once, and the
projector holds the free slide by the full penalty. Taking it only past a fold angle of one degree passed P10's test but
brought the crawl back on the probe block (UA_P's flat block: 1,746 Newton iterations against 302). So it is the
interface's own choice (`SharedInterface::folds`, off by default: every existing interface as before), and the probe
block sets it. P10's tests pass.
A new test, `a_tied_point_over_a_fold_is_held_by_the_folds_stiffness` (`tissue_interface.rs`), checks it against the
derivative of the gradient on an edge and at a corner. **With it, LA_A's section reached its peak in 31 balances and
1,323 Newton iterations** (the most a balance took: 150), the layers within 0.06 mm.

**Reach of the change.** Only an interface that sets `folds` takes it, and only the probe block does. The arm's default
path does not search inside the energy (its interfaces are held, or none); P10's tests keep the Gauss–Newton part.

### 2.4 The tie is one-way (set-up)

The tie holds the superficial face's nodes on the deep face's triangles. Nothing held the deep face's nodes out of the
superficial face, and a fold of the deep face can pass up between the superficial face's nodes. ST6's check read only the
probe's centre line. **Read across the whole block, both ways round** (`Block::crossed_anywhere`, a monitor never in the
energy), the one-way tie crosses:

| One way only (`ST7_SIDES=one`) | UA_A | UA_P | LA_A | LA_P |
|---|---|---|---|---|
| Sections: crossed anywhere (mm) | 1.17 | 0.74 | 1.45 (staged 1.23) | 1.04 (staged 0.82) |
| Flat block: crossed anywhere (mm) | 0.11 | 0.07 | 0.10 | 0.55 |
| Sections: on the centre line (ST6's check) | 0.01 | 0.02 | 0.04 | 0.00 |

So the one-way readings are faults, and not counted, even where the centre line saw nothing.

**The guard** (default): each sliding pair is also held the other way, the deep face's nodes against the superficial face's
triangles, by frictionless contact (`Touching`) that acts only beyond `LAYER_GUARD` = 50 μm (judged: half `LAYERS_CROSSED`,
above the faceted faces' own sag as they slide, 1–30 μm). It adds no tie and no second shear. A second tied normal instead
(`ST7_SIDES=tied`) gives readings within 2–7 % of the guard's (section 3.3). With the guard the layers cross by at most 0.05–0.06 mm
anywhere, at every site.

**The crossing check is now stricter**: a reading counts only if the layers crossed by no more than `LAYERS_CROSSED`
(0.1 mm, unchanged) anywhere across the block, not only on the centre line.

## 3. Results

Plane strain, the solver's muscle at the trials' rate, the trials' preload and hold, every default as ST6's except the
three fixes and the probe's face. Measured: mean ± SD, the sexes weighted equally (MULTIS's 95 subjects).

### 3.1 The flat block (the standing T-F3; `out/plane.txt`)

| Site | Fat / fat + muscle, default ratio (mm/MPa) | Staged forearm ratio | ST6 (default / staged) | Measured | Verdict |
|---|---|---|---|---|---|
| UA_A | 47.5 / **525.4** | same | 38.5 / 561.9 | 62.4 ± 100.7 / 591.0 ± 207.5 | both within |
| UA_P | 132.2 / **1,002.5** | same | 113.0 / 1,079.2 | 272.7 ± 362.0 / 922.3 ± 390.9 | both within |
| LA_A | 60.7 / 293.7 | 58.7 / 260.1 | 55.3 / 314.8; 54.0 / 281.0 | 85.7 ± 65.6 / 314.5 ± 112.5 | **not counted** (the floor at 11.3 mm, ST5 4.3) |
| LA_P | 23.8 / **351.0** | 23.5 / **293.9** | 22.4 / 398.3; 16.6 / 323.1 | 36.4 ± 39.2 / 263.3 ± 101.6 | **default within (+0.86 SD); staged within (+0.30 SD)** |

Layers crossed: 0.05 mm at every site. Costs: 24–61 s a site, 28–34 balances, 319–1,120 Newton iterations.

**LA_P's mesh scatter** (`out/mesh_la_p.txt`):

| Mesh at LA_P | Default ratio | Staged |
|---|---|---|
| default (0.5 mm across, 1 mm top cell, 2 wedges a mm) | 351.0 | 293.9 |
| 0.25 mm across | 355.7 | 289.7 |
| 4 wedges a mm through the fat | 351.2 | 293.4 |
| halved (0.25 mm, 0.5 mm top cell, 4 wedges a mm) | 338.4 | 298.5 |
| finest (0.125 mm, 0.25 mm top cell, 8 wedges a mm) | stopped by hand after 26 min | not run |
| **range against 263.3 ± 101.6 (within up to 364.9)** | **338–356: within on all four** (+0.74 to +0.91 SD) | **290–299: within on all four** (+0.26 to +0.35 SD) |

ST6's held planes gave 348–398 at the default ratio (outside on four of five meshes) and 310–325 at the staged. The finest
mesh (9,170 nodes in ST6) did not finish in 26 minutes under the searched pairing on the shared machine; it was stopped.

### 3.2 The limb's sections (`out/sections.txt`)

| Site | Fat / fat + muscle, default ratio | Staged | ST6 (default / staged) | Measured | Verdict |
|---|---|---|---|---|---|
| UA_A | 14.9 / **300.8** | same | no result | 62.4 ± 100.7 / 591.0 ± 207.5 | fat within; **fat + muscle fails, too stiff (−1.40 SD)** |
| UA_P | 67.5 / **544.1** | same | 45.6 / 855.6 | 272.7 ± 362.0 / 922.3 ± 390.9 | both within (−0.97 SD) |
| LA_A | **14.7** / **196.7** | **15.2** / **238.1** | crossed 51 mm; crossed 2.3 mm | 85.7 ± 65.6 / 314.5 ± 112.5 | default: **fat fails (−1.08 SD), fat + muscle fails (−1.05 SD; borderline, −0.95 SD at 0.25 mm)**; staged: **fat fails (−1.07 SD)**, fat + muscle within (−0.68 SD) |
| LA_P | 0.9 / **326.2** | 6.5 / **296.4** | 0.5 / 407.3; 18.2 / 330.1 | 36.4 ± 39.2 / 263.3 ± 101.6 | both within, at both ratios |

Layers crossed: at most 0.06 mm anywhere at every site. Costs: 28–34 balances, 705–1,903 Newton iterations, 75–126 s a site
(was 5–12 minutes in ST6).

- **UA_A and LA_A now give like-for-like readings and are counted.** UA_A is too stiff in the section, while the flat block
  passes (525): the section's fascia under its resting tension, its septa and the humerus's hull carry the probe. LA_A's
  bulk fails at the default ratio and passes at the staged; its fat thins too little at both.
- **The side force.** Held square to the section's ray and fixed across the limb, the curved face carries a side force of
  0.15–0.31 of its normal force on the asymmetric sections (0 on the flat block), against the trials' 0.11–0.18 (R25b's
  site medians). The hand-held probe could drift across the limb; the model's cannot (data request 1.ST7).

### 3.3 Sensitivities on the sections (`out/sections_sensitivity.txt`)

Fat + muscle (mm/MPa), the default ratio unless named; the largest crossing anywhere in brackets (mm).

| Case | UA_A | UA_P | LA_A | LA_P |
|---|---|---|---|---|
| **default** (MULTIS's face fitted to 8 mm, the guard) | **300.8** (0.06) | **544.1** (0.06) | **196.7** (0.06) | **326.2** (0.06) |
| the flat, square-edged face (with the guard) | 251.2 (0.06) | 771.4 (0.07) | 222.4 (0.06) | 417.7 (0.06) |
| MULTIS's face fitted to its first 4 mm | 299.5 | 543.5 | 196.7 | 363.5 |
| a tied reverse pass in place of the guard | 310.1 (0.01) | 534.5 (0.02) | 189.1 (0.03) | 303.2 (0.01) |
| the one-way tie (ST4–ST6) | 373.8 (1.17) | 566.7 (0.74) | 249.8 (1.45) | 339.9 (1.04) |
| 0.25 mm across (3,440–3,956 nodes) | 304.7 (0.06) | — | 208.0 (0.07); staged 222.3 | — |
| measured | 591.0 ± 207.5 | 922.3 ± 390.9 | 314.5 ± 112.5 | 263.3 ± 101.6 |

- **UA_A fails in every counted case** (251–310, −1.35 to −1.64 SD). It is not the probe, the guard or the mesh.
- **LA_A at the default ratio is borderline**: −1.05 SD at the default mesh, −0.95 SD at 0.25 mm. The staged ratio is within
  on both (238, 222). Its fat fails on both meshes (15, 11 against 86 ± 66).
- **The probe's face matters**: the flat, square-edged face reads UA_P 42 % and LA_P 28 % more compliant, and puts LA_P
  outside (418). The fitted face's depth matters only at LA_P (326 against 364, both within).
- **The guard against a second tie**: within 2–7 %. The one-way tie's readings are faults.

## 4. What this means for the forearm ratio

- **LA_P no longer separates the two ratios.** Under the fixed solver LA_P passes at the default ratio too (flat 351,
  section 326), so ST6's "LA_P passes only with the staged ratio" was partly the held planes' fault. The staged ratio
  lies nearer the trials' mean (flat +0.30 SD against +0.86; section +0.33 against +0.62).
- **LA_A's section, now counted, does separate them:** the bulk fails at the default ratio (197, −1.05 SD) and passes at
  the staged (238, −0.68 SD). Its fat fails at both, a fault of the fat or of the readout depth (the trials' 11.3 mm
  "muscle" there, ST5 4.3), not of the ratio.
- The staged ratio therefore still passes every measured check it reaches, and now passes one (LA_A's bulk) that the
  default fails. The owner's rule for an abstract-only value (an independent measured check passes) is met. It still waits
  for the staged curl.

## 5. Task 2: the staged forearm-ratio curl

Not run. Tissue round T24 (the defaults slice: ECRB plus the controller option) had not merged into
`feature/accurate-arm-baseline` at hand-back (last checked at `8120406a` (R54a merged); its newest tissue merge is tissue round 22). The
curl with `matrix-anisotropic:forearm` waits for it.

## 6. Recommendation

1. **Keep the three fixes as the probe block's default** (in-energy pairing with the fold's stiffness, the guard, the
   crossing read anywhere) and the measured probe face. They remove three solver faults, and every reading now rests on
   layers that do not cross.
2. **Report T-F3 as it now stands**: UA_A fails on the section (too stiff), LA_A fails on the section at the default
   ratio (bulk and fat) and on its fat at the staged; UA_P and LA_P pass. The standing plane-strain test still fails
   only on LA_A's uncounted floor.
3. **The forearm ratio**: make it the forearm's default after the staged curl (after T24), as ST6 recommended; the case is
   stronger now (LA_A's section).
4. **Next for the lane**:
   - why UA_A's section is twice as stiff as the trials and the flat block (the fascia's resting tension, the septa,
     the hull held rigid: each a judged boundary);
   - the probe free across the limb, or tilted as the IMU logged it, to meet the trials' side force like for like;
   - the arm's own layer bodies (`tissue_soft.rs`, `add_layer_slide`) use the held planes too: whether the arm's
     membranous layer slides far enough for them to drift (it did not in ST4's slip test) should be measured before
     the skin is made a default.

## 7. For the lead

1. **The fat's layers no longer cross.** The cause was three solver faults (held planes under large slide, a missing
   stiffness at the surface's folds, a one-way tie); all three are fixed, the last two in the solver's interface and the
   probe block, and the crossing check now reads the whole block.
2. **MULTIS's probe has no square edges.** MULTIS's own probe meshes show a lens with edges rounded over 3–6 mm; the probe
   is now built that way, and the anterior sections give readings.
3. **UA_A and LA_A are counted: both fail** (UA_A too stiff; LA_A's bulk at the default ratio and its fat at both). LA_P
   now passes at the default ratio too.
4. **Owner question:** the section at UA_A is twice as stiff as the trials while the flat block agrees. Should the
   sections (with their judged fascia tension, septa and rigid hull) or the flat block be the arm's T-F3 of record? The
   brief's like-for-like rule points to the sections, which now fail at UA_A.

## 8. Checks

**Workspace tests:** measure profile, `--no-fail-fast`, after merging the base at `8120406a` (own-mesh stage 5, R54a
and the rounds before them since `b2de9049`): **1,570 passed, 57 failed, 151 ignored.** One of the 57 was this round's new
`multis_probe_faces_are_smooth_and_hold_the_measured_chord`: its smoothness bound left out the slope's own growth on the
flanks (a fault of the test, not the face); bounded instead by the normal's turn over the arc, it passes (rerun alone).
**So 1,571 passed, 56 failed, 151 ignored**, against tissue round 22's 1,570 / 57 / 150 on its own base.

- **This round's soft-tissue failures, both honest:**
  - `soft_tissue_probe::the_probe_section_matches_each_sites_measured_compliance` (T-F3, plane strain): now outside only on
    LA_A's floor, not counted ("LA_A fat + muscle 293.7: not counted, the flat block's floor at the trials' 11.3 mm is not
    the bone"). UA_A, UA_P and LA_P pass; ST6 also failed LA_P;
  - ST4's `tissue_fat_pads` pads test (`biomech_arm --lib`), unchanged.
- **The other 54** are in code this round does not reach: the base's list (the atlases, the carpus, the hand, the joints,
  the nerves, the real elbow's rounds, `tissue_belly` ×2, the labs' three targets, the desktop's `headless`) and tissue
  round 22's `tissue_muscles` (the ledger records it as that round's).
- **Why nothing else can have moved:** the fold stiffness is the interface's opt-in (`folds`, off by default) and only the
  probe block sets it; the pairing modes, the guard, the monitors and the probe face live in the probe block's test module;
  `soft_tissue_slip.rs` only gained the new field. P10's interface tests pass unchanged.
- **New tests, passing:** `tissue_interface::a_tied_point_over_a_fold_is_held_by_the_folds_stiffness`;
  `soft_tissue_probe::multis_probe_faces_are_smooth_and_hold_the_measured_chord`.

**Other checks:**
- Clippy (`biomech`, `biomech_arm`, all targets, measure profile, `-D warnings`): clean. rustfmt on the changed files.
- `arm_builder --check` and `--volume --check`: pass. No model file changed.
- `sources.py check`: 2,651 ok.
- `./book/build.sh`: built. Its HTML warning is the generated `appendix/sources.md`'s, as before.
- `labcheck`: 113 laboratories, 0 failed.
- Proofs not touched.

## 9. Sources

New registry entries (`reference/sources/soft-tissue-st7.toml`):

| Id | What | Read | Licence |
|---|---|---|---|
| `multis-wiki-instrumented` | MULTIS wiki, Infrastructure/InstrumentedUltrasound, and its *Load Cell Probe Placement.pdf* (the 14L5 drawing) | full | not stated |
| `multis-wiki-layered` | MULTIS wiki, LayeredModelDevelopment1 and 2 (the probe meshes' location and use) | full (the probe sections) | not stated |
| `multis-probe-stl` | MULTIS's probe meshes `14L5.stl`, `9L4.stl` (SimTK Subversion, revision 1079) | full (analysed) | not stated (local only) |

Cited, already registered: `multis-simtk`, `multis-wiki-invivo`, `schimmoeller2020`, `neumann2018`, `yin2018swe`,
`smith2023mre`, `romano2021`, `gennisson2010`, `eby2015`.

Data requests (listed, never sent): `data-requests.md` 1.ST7.

Files:
- `crates/biomech/src/tissue/interface.rs` (the fold's stiffness); `crates/biomech/tests/tissue_interface.rs` (its test);
- `crates/biomech_arm/tests/soft_tissue_block/mod.rs` (`ProbeProfile`, the pairing modes, the guard, the monitors,
  `interface_health`, `crossed_anywhere`);
- `crates/biomech_arm/tests/soft_tissue_probe.rs` (`ST7_PROBE`, `ST7_PROFILE`, the profile test);
- `crates/biomech_arm/tests/soft_tissue_slip.rs` (the new field);
- `tools/research/st7/` (`probe_face.py`, `fetch_probe_stl.sh`, `run_cases.sh`, the logs).

Logs (`tools/research/st7/out/`), in the order they were made:
- `diagnosis.txt`: the LA_A traces of section 2;
- `plane_onesided.txt`, `sections_onesided.txt`: searched pairing with the folds, one-way tie, the centre-line check only
  (both probes, both ratios);
- `plane_twosided_tied.txt`, `sections_twosided_tied.txt`: a tied reverse pass, the centre-line check;
- `plane_guard_centreline.txt`, `sections_guard_centreline.txt`: the guard, the centre-line check;
- `plane.txt`, `sections.txt` (**the round's defaults**), `mesh_la_p.txt`, `sections_sensitivity.txt`: the guard and the
  crossing read anywhere; `sections.txt` also holds the one-way tie under the anywhere check;
- `confirm.txt`: the defaults again after the fold stiffness became the interface's opt-in (`folds`).
