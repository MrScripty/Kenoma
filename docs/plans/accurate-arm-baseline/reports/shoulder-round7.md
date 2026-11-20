# Shoulder round 7: strength over four studies, the head–neck–head wrap, the cuff's leverage under the rhythm (lane E)

Written 2026-11-19 on `worktree-agent-a5f63373bee12780c`, base `feature/accurate-arm-baseline` at 4de60844 (shoulder round 6). It follows `shoulder-round6.md` (the source of this round's items) and rounds 3–5. One helper agent did the literature search for items 1 and 2 and part of 4. Its findings are cited by source, with the depth it read each at.

*Plain words.* **Pooled**: several studies' men counted as one sample, each study weighted by its number of men. **Pooled SD**: the spread of all those men about the pooled mean. It counts the spread within each study and the gaps between studies. **Glenohumeral joint**: the ball and socket between the humerus and the shoulder blade. **Kinematic rhythm** (`Girdle::Rhythm`): the rule that turns the shoulder blade by a fixed share of the arm's elevation. **Crease**: the circle where the humeral head's sphere meets the narrower neck. **Active set**: in a search with bounds, the unknowns held on their bound for a step.

## Summary

| Item | Result |
|---|---|
| 1. Strength pool | **Hughes's n not verified.** No source read gives the men aged 20–29. Kritzer 2024 tabulates Hughes in **five** age bands, not six, so round 6's 10 does not hold; **12 is used, inferred**. **Two studies added**, each in its own posture and size: MacDonell & Keir 2005 (8 men, abduction only) and Saul 2015 (5 men, Holzbaur's protocol). The pool is now 30 men in abduction and 22 in adduction. Four larger series state no arm angle, so they are not pooled. Like for like (girdle moving, about the glenohumeral joint): **0.68 / 1.12** against bounds of ±0.33 / ±0.23. **It passes by 0.01**, and it fails under any of four plausible changes (section 1.3). |
| 2. Deltoid part shares | **No better data found.** No adult MRI series splits the deltoid's three parts: Kälin 2018's 76 adults give the whole deltoid only (abstract). The best candidate is Peterson & Rayan 2011 (`peterson2011`, 10 limbs of 5 cadavers), but its values were not reached. Langenderfer 2004's part PCSAs, read through a 2025 paper, confirm the shares already used (31 / 42 / 27 %). **Not replaced.** |
| 3. Head–neck–head path | **Built** (`HeadAndNeck::round_neck_between`). It is a search on four unknowns (Newton's method with an active set on the crease), run only when no simpler candidate keeps outside. Over flexion −60…180°, abduction 0…180° and rotation −90…30°, fixed and moving girdle, every head-and-neck line now keeps outside the surface (worst 0.06 mm, the drawn arcs' chord sag). Without the search the surface is entered by **13.4 mm** and the bone by **12.0 mm**. Every path the surface placed before is unchanged: `arm_builder --check` passes and the Ackland lists are the same. |
| 4. Blockers to the rhythm | **(a)** The 3 wrong Ackland signs: unchanged. **(b)** The cuff's leverage, diagnosed. The upper infraspinatus at 28° has **7.6 mm about the glenohumeral joint** with the girdle moving, against 2.7 mm about the coordinate and 13.4 mm measured. The difference is the scapula turning with the humerus, which the model's rhythm does from 10° on. What Ackland's rig did below 30° was not read. **(c)** The rest fit and the interim tilt: no new evidence. **(d)** The upper serratus: no new evidence. **(e)** The capsule: tissue round 18's membrane solver is **not in the base**, so this round gives a plan (section 4.5). |
| 5. Default | **`Girdle::Rhythm` stays off.** Section 5 lists exactly what blocks it. |

## 1. The strength pool

### 1.1 The data (helper's search)

| Study | Men | Posture and device | Abduction at 60°, N·m | Adduction at 60°, N·m | Read |
|---|---|---|---|---|---|
| `holzbaur2007mom` | 5; 29.2 y, 1.78 m, 81.6 kg | Seated, elbow straight, Biodex | 74.4 (10.8) | 93.7 (11.3) | the repo's table, one man at a time |
| `hughes1999`, men aged 20–29 | **12, inferred** | Modified Cybex II; abduction and adduction at 30, 60 and 90° (companion paper, abstract). The elbow at 90° is round 6's reading; this round did not confirm it. | 40 (14) | 84 (22) | Kritzer 2024 S2/S3 (secondary). Saul 2015 independently quotes Hughes's men aged 50–59 at 37 / 75. |
| MacDonell & Keir 2005 (proposed `macdonell2005`) | 8; 30.4 (3.8) y, 1.79 m, 79.9 kg | Cybex II at 30 / 60 / 90° abduction. Plane, seat and elbow not found; **elbow taken straight, judged**. | 67.5 (7.4) | not measured | abstract and Kritzer 2024 |
| Saul et al. 2015, J Appl Biomech 31:484 (proposed `saul2015strength`) | 5; 53.4 (6.3) y, 1.763 m, 80.9 kg | 60° abduction, seated, torso restrained, hand braced, Biodex 3, Holzbaur's protocol | 58.1 (14.9) | 75.7 (18.3) | full text |

- **Hughes's number.**
  - The abstract gives 60 men and 60 women of 20–78. Kritzer tabulates five bands: 20–29, 30–39, 40–49, 50–59 and 60+.
  - Round 6's "six decades, so 10" therefore fails.
  - **12** assumes equal bands. It is inferred, not read.
  - The size used (1.72 m, 76 kg) is both sexes' (Kritzer S1).
- **Not pooled, no arm angle found:**
  - Mayer 1994 (32 men; 47 / 72 N·m);
  - Harbo 2012 (93 men; abduction only);
  - Lannersten 1993 (179);
  - Kim 2009 (107).
  
  Douma 2014's 172 N·m (as Kritzer lists it) looks like a unit error and is not used.
- **Women** (MacDonell 7, Saul 5, Hughes) are listed in the helper's notes. They are not pooled, because the model is the atlas man.

### 1.2 The test (`shoulder_strength_against_every_study_pooled_by_subjects`)

It replaces round 6's `…_against_holzbaur_and_hughes_pooled_by_subjects`.

- **Like for like.** Each study is compared in its own posture and size:
  - Holzbaur man by man;
  - the others at their sample's mean height and mass, with their elbow angle.
- **Pooling.** The ratios are weighted by men: abduction over all four studies, adduction over the three that measured it.
- **The bound.** It is one pooled SD of the measured men. Holzbaur's spread comes from his men, the other studies' from their SDs, and the gaps between studies count too:
  - abduction **56.1 (SD 18.3) N·m** over 30 men, ±0.33;
  - adduction **84.3 (SD 19.5) N·m** over 22 men, ±0.23.
- **The assertion** is on the like-for-like model: girdle moving, leverage about the glenohumeral joint. The assertion is unchanged; the comparison gained two studies' men.

| Model | Holzbaur | Hughes | MacDonell | Saul | **Pooled** |
|---|---|---|---|---|---|
| Fixed girdle, about the coordinate | 0.62 / 1.04 | 0.99 / 1.06 | 0.65 / — | 0.76 / 1.26 | 0.80 / 1.10 |
| Moving, about the coordinate | 0.67 / 1.09 | 1.11 / 1.11 | 0.71 / — | 0.83 / 1.33 | 0.89 / 1.16 |
| **Moving, about the glenohumeral joint** (asserted) | 0.52 / 1.05 | 0.85 / 1.08 | 0.56 / — | 0.65 / 1.27 | **0.68 / 1.12** (bound 0.67–1.33 / 0.77–1.23) |

Abduction / adduction ratios of model to measured.

### 1.3 How robust the pass is (printed by the test)

| Change | Pooled abduction | Bound | Passes? |
|---|---|---|---|
| As built | 0.68 | ≥ 0.67 | yes, by 0.01 |
| Holzbaur left out | 0.72 | (≈ 0.67) | yes |
| **Hughes left out** | **0.57** | (≈ 0.67) | **no** |
| MacDonell left out | 0.73 | (≈ 0.67) | yes |
| Saul left out | 0.69 | (≈ 0.67) | yes |
| **Hughes's men as 10** (round 6's inference) | **0.67** | ≥ 0.68 | **no** (0.6725 against 0.685) |
| **Langenderfer 2004's deltoid shares alone** (31.1 / 42.1 / 26.7 %) | **0.65** | ≥ 0.67 | **no** |
| **The atlas's deltoid shares** (21.2 / 32.0 / 46.6 %) | **0.52** | ≥ 0.67 | **no** |

The bound in brackets is the full pool's. Leaving a study out changes the bound too; the test prints only the ratio.

**Verdict: the pass is not robust.**
- Adduction passes in every variant (1.07–1.16).
- Abduction depends on two things:
  - Hughes's weak young men, whose number is inferred;
  - the deltoid's part shares, which rest on three elderly cadavers. Langenderfer's two alone fail by 0.02.
- The model is consistently weak in abduction against the three studies that used a straight elbow and a Biodex or Cybex (0.52–0.65). It matches only Hughes (0.85).

The cause round 5 found still stands: the front and rear deltoid have little abduction leverage (front 7.6 mm at 60°, fixed girdle, against about 19 measured).

## 2. The deltoid's parts

| Source | n | Front / middle / rear | Read |
|---|---|---|---|
| Langenderfer 2004 (`langenderfer2004`), part PCSAs 5.5 / 7.4 / 4.7 cm² (fibres 101 / 112 / 142 mm), via PMC12226825's Table 1 | not found (round 6: 2, via `ruggiero2016`) | **31 / 42 / 27 %** of PCSA | secondary |
| Peterson & Rayan 2011 (`peterson2011`) | 10 limbs of 5 fresh cadavers, mean age 73 | mass, fibre length and PCSA per part, **values not reached** | snippet |
| Kälin et al. 2018, Skeletal Radiol (76 adults, 3-T Dixon MRI) | 76 | the whole deltoid only (abstract) | abstract |
| Holzbaur 2007 (`holzbaur2007vol`) | 10 | the whole deltoid only, 380.5 (157.7) cm³ | full |
| A paediatric MRI series (11 children) | 11 | front / rear 43.4 / 56.6 % by volume, no middle part | snippet |

- No source better than the three cadavers was reached, so **the shares are kept.**
- Langenderfer's value read independently agrees with the share already used.
- **Peterson & Rayan 2011 is the one data request** that could replace them. It has 10 limbs, is in the registry, and was read at abstract level only.

## 3. The head–neck–head path (`crates/biomech/src/wrap/head_neck.rs`)

### 3.1 The search

- `HeadAndNeck::path_to_neck` is factored out of `via_neck`, with the same arithmetic: the path from an end over the sphere (or straight) to a point of the neck.
- `HeadAndNeck::round_neck_between(p, s)` finds the path over the head, round the neck and over the head again.
  - **Unknowns:** the meeting point's height and bearing, the leaving point's height, and the angle `t ≥ 0` the helix turns through. The winding direction is fixed by the start.
  - **Length:** the two ends' pieces plus the cylinder's geodesic, `√((r t)² + Δh²)`.
  - **Start:** the best pair from two 9 × 32 grids of the neck (one per end), both ways round. Each end's reach is computed once per grid point.
  - **Refinement:** Newton's method with central differences on all four unknowns, through a new `minimise` (backtracking line search, gradient step where the Hessian is not positive definite).
  - **Bounds:** the heights stay at or past the crease and the turn stays non-negative. An unknown on its bound with the length rising off it is fixed there for the step, and snapped onto the bound.
- **In the poses that needed it, the helix lies on the crease itself** (the heights end on their bound). The cord, pressed up by the sphere and in by the neck, runs round the circle where they meet. The module's old claim that "a taut cord never lies in a concave crease" is corrected.
  - Without the active set, the search stalled 1.5 × 10⁻⁸ m off the crease. The length then wobbled by about 10⁻¹⁰ m, and the length's rate at an end missed the cord's pull by 0.4.
  - With the active set, the rate agrees with the pull to 2 × 10⁻⁶.
- **Where it is used:** `around_head_and_neck` calls the search **only when no other candidate keeps outside**. Every path the surface placed before is therefore unchanged, bit for bit. If the search also fails, the shortest path found is still given, the sphere's among them.

### 3.2 Tests

- **`wrap::head_neck::tests::a_path_over_the_head_round_the_neck_and_over_the_head_keeps_outside`** replaces round 6's limit test. Round 6's limit pose (subscapularis middle at rotation −90°, abduction 30°) is checked:
  - the sphere's path goes more than 1 mm inside;
  - the new path keeps outside to within the chord sag;
  - it is longer than the sphere's path;
  - no path through nearby points is shorter;
  - the length's rate at the end equals the pull of the last straight piece to 10⁻⁵.
- **`atlas_shoulder::the_head_and_neck_lines_keep_outside_the_head_and_neck_over_the_ranges`** (new). Subscapularis superior, middle and inferior and the lower infraspinatus, over 315 poses each (flexion −60…180°, abduction 0…180°, rotation −90…30°, every 30°), girdle fixed and moving. Each must keep outside its head-and-neck surface to 0.1 mm.

| Line | Deepest inside the surface, fixed / moving (mm) | Deepest in the atlas humerus, fixed (mm, pose) | moving (mm, pose) |
|---|---|---|---|
| subscapularis superior | 0.060 / 0.060 | 5.1 (0, 180, 30) | 7.6 (−60, 0, −90) |
| subscapularis middle | 0.050 / 0.050 | 7.9 (30, 0, −90) | 7.9 (60, 180, 0) |
| subscapularis inferior | 0.058 / 0.058 | 8.5 (30, 0, −90) | 8.4 (0, 0, −90) |
| infraspinatus inferior | 0.047 / 0.048 | 8.1 (180, 150, −90) | 8.1 (180, 150, −90) |

Poses are (flexion, abduction, rotation) in degrees.

- **Checked against the old surface.** With the search switched off in a scratch build, the test fails: subscapularis middle goes **13.4 mm** inside the surface and **12.0 mm** into the humerus (flexion 0°, abduction 30°, rotation −90°). Round 6 found 11.9 mm with its scratch grid.
- **What remains** in the bone (5–8.5 mm) is where the atlas humerus stands beyond the head's sphere: the lesser and greater tubercles (24.7 mm from the centre against a 20 mm sphere, round 6 section 4.4). This grid is wider than the builder's, so the 8.5 mm is new, not a regression. The builder's grid is unchanged.

## 4. The blockers to `Girdle::Rhythm`

### 4.1 Ackland's signs

- Unchanged: **2 wrong with the girdle fixed, 3 with it moving**, the same lists (`atlas_shoulder.rs` passes its list tests).
- The moving list:
  - the lower infraspinatus in coronal abduction;
  - the middle and lower subscapularis at the start of flexion. These two are also wrong with the girdle fixed: the lines lie on the head, below its centre, where Ackland measured arms longer than the head's radius.

### 4.2 The cuff's leverage under the rhythm (a diagnosis, nothing changed)

A scratch run gave each part's abduction moment arm three ways:
- fixed girdle;
- moving girdle, about the coordinate (what the Ackland comparison uses);
- moving girdle, about the glenohumeral joint with the girdle held at the rhythm's posture (`generalized_force_held`, round 6).

| Part, at 28° (Ackland's angle) | Fixed | Moving, about the coordinate | Moving, about the glenohumeral joint | Ackland |
|---|---|---|---|---|
| infraspinatus superior | 9.4 | 2.7 | **7.6** | 13.4 |
| supraspinatus | 19.0 | 8.6 | **17.1** | — (not compared at 28°) |
| deltoid acromial | 24.2 | 17.5 | 23.3 | — |

Moment arms in mm.

- About the coordinate, the moving model's cuff loses most of its leverage from 8° on. Supraspinatus, for example, gives 11.1 mm at 8° (17.7 about the joint).
- **The cause.** The cuff runs from the scapula to the humerus. When the rhythm turns the scapula with the arm, the cuff's length changes less per degree of the arm.
- **Ackland's rig.** It pivoted the scapula 1° for every 2° of the humerus **beyond 30°** (registry note, Experimental protocol). What it did below 30° was not read: the PMC page and the publisher's PDF could not be fetched this round.
  - If the rig held the scapula still below 30°, then at 28° Ackland's excursion was purely glenohumeral. The like-for-like model value is then the 7.6 mm about the joint, not 2.7.
  - The model's rhythm turns the scapula from 10° (`linear_from`).
  - That one sentence of Ackland's protocol decides whether the comparison at 28° is like for like.
- **The next step** is to read Ackland 2008's Experimental protocol below 30°. If the scapula was still, compare the moving girdle at Ackland's angles below 30° about the glenohumeral joint (a like-for-like replacement, the owner's rule). Above 30°, compare with a rhythm of Ackland's 2:1 ratio.
- Even about the joint, the upper infraspinatus is 7.6 against 13.4 mm: the fixed girdle's own shortfall (9.4) remains.

### 4.3 The rest posture and the interim tilt

- No new evidence this round. The fit is unchanged (clavicle retraction −1.44 SD) and the 0.20 tilt stays interim.
- The open item is round 5's: a rhythm that holds the scapula on the gliding surface, fitting the rest posture and the tilt together.
- The rhythm sources in `data-requests.md` (de Groot & Brand 2001, Ludewig 2009's supplementary appendix, Xu 2014 / Grewal 2013) remain what this needs.

### 4.4 The upper serratus

- No new evidence. Klein Breteler 1999's per-part optimal fibre lengths were not retrieved, and no source says the fibres curve over ribs 1–2.
- It stays at **0.74** of optimal at the side, against 0.89 measured, on the middle-of-range rule.

### 4.5 The capsule's 5.02 factor: a plan

- **Tissue round 18's membrane solver is not in the base.** The latest tissue round merged is 17. `crates/biomech/src/tissue/membrane.rs` holds the incompressible sheet law (`SheetLaw`, plane stress through λ₃ = 1/(λ₁λ₂)) and the pressed ring, not a solver for a sheet spanning two moving bones.
- When that solver lands:
  1. **Geometry.** The capsule as a sleeve from the glenoid's rim (labrum) to the humerus's anatomical neck. The footprints are those already used for the six lines: Moore 2010 and Nourissat 2024, reconciled in round 2.
  2. **Material.** `SheetLaw` with the bands' fibre families (superior, middle and inferior glenohumeral ligaments) at their measured directions, and the sheet between them.
  3. **Coupling.** The membrane's resultant moment about the glenohumeral centre replaces the six lines' `VerondaWestmann` areas and the 5.02 factor. The lines stay as a toggle until the membrane validates.
  4. **Validation, like for like.** The calibration target the factor now meets (the external-rotation torque at the fit pose), and `the_capsule_restrains_only_the_ends_of_the_range` (slack mid-range, restraint at the ends), both reached **without** a fitted factor.
- **Owner-accepted until then.**

## 5. The default

**`Girdle::Rhythm` stays off.** These block it:

1. **Ackland's signs.** 3 wrong with the girdle moving (2 fixed). A like-for-like comparison below 30° awaits one sentence of Ackland's protocol (4.2).
2. **Abduction strength.** It passes the four-study pool by 0.01. It fails without Hughes, with Hughes's men as 10, or with any deltoid shares but the three-cadaver mean (1.3).
3. **The rest fit** (−1.44 SD clavicle retraction) and the interim 0.20 tilt.
4. **The upper serratus** at 0.74 against 0.89.
5. **The capsule's calibrated 5.02 factor.** The membrane solver is not in the base.
6. **The tissue arm's scapula is not a body**, and flipping the default moves every shoulder number the chapters and labs quote (round 6).

## 6. Tests and checks

- **New tests:**
  - `wrap::head_neck::tests::a_path_over_the_head_round_the_neck_and_over_the_head_keeps_outside`, which replaces `a_path_the_surface_cannot_place_keeps_the_heads_path`;
  - `atlas_shoulder::the_head_and_neck_lines_keep_outside_the_head_and_neck_over_the_ranges`;
  - `atlas_shoulder::shoulder_strength_against_every_study_pooled_by_subjects`, which replaces `…_against_holzbaur_and_hughes_pooled_by_subjects`.
- **`wrap` tests:** 21 passed.
- **`atlas_shoulder.rs`:** 28 passed, 1 failed (`shoulder_fibre_lengths_over_the_ranges_of_motion`, supraspinatus with the fixed girdle at 0.38, known).
- **Bit-exactness:**
  - The new path is used only where round 6's surface gave its fallback.
  - `arm_builder --check` passes (the committed arm, tissue and report files are unchanged).
  - The Ackland lists, the Holzbaur and Hughes windows and the whole-arm quoted runs are unchanged.
  - The pooled test's numbers moved because the pool changed, not the model.
- **Workspace:** workspace (measure profile, `--no-fail-fast`) **1,308 passed, 17 failed**, the same 17 as the base after round 6: supraspinatus with the fixed girdle (`shoulder_fibre_lengths_over_the_ranges_of_motion`), the triceps body (`a_muscle_held_at_both_ends…`), `fibre_lengths_stay_within_reach…` (forearm), `the_real_elbow_agrees…`, `no_stature_puts…`, `every_path_is_in_the_chapter_tables…` (round 6's chapter quote), and the lab and chapter tests of `joint_levers` (4), `fit_to_person` (3), `beside_the_bodies` and `arm_catchup`'s one. None is in a file or path this round changed.
- **Clippy** (`biomech`, `biomech_arm`, `arm_builder`, all targets) is clean. `./book/build.sh` built (wasm32 included); labcheck 109 laboratories, 0 failed.

## 7. For the owner

1. **The strength pool now passes by 0.01**, and fails under four plausible changes (1.3). Hughes's young men are inferred as 12 (five bands). Should the pool:
   - keep the arm-at-60° studies only (as built);
   - also take the four large series once their arm angle is read (Mayer 32 men, Harbo 93, Lannersten 179, Kim 107);
   - or weight Hughes by his whole male sample's age bands?
2. **MacDonell & Keir's elbow** is taken straight (judged). Only the two-joint muscles depend on it.
3. **The deltoid's shares** are unchanged: no better data was reached. Peterson & Rayan 2011 (10 limbs) is the data request.
4. **Ackland's protocol below 30°** decides whether the moving girdle's cuff should be compared about the glenohumeral joint there (7.6 mm, not 2.7, for the upper infraspinatus).
5. **The capsule membrane** waits for the membrane solver (plan in 4.5).

## Sources

**Registry ids used:** `holzbaur2007mom`, `hughes1999`, `harbo2012`, `ackland2008`, `langenderfer2004`, `peterson2011`, `holzbaur2007vol`, `ruggiero2016`, `kleinbreteler1996`, `moore2010`.

**New sources** (not in the registry; found by this round's helper):

| Proposed id | Citation | DOI | Licence | Read |
|---|---|---|---|---|
| `saul2015strength` | Saul KR et al. (2015). J Appl Biomech 31:484 (isometric shoulder strength of 5 men and 5 women of about 53, Holzbaur's protocol). The registry's `saul2015` is a different paper (CMBBE 18:1445). | 10.1123/jab.2014-0177 | closed | full |
| `macdonell2005` | MacDonell CW, Keir PJ (2005). Ergonomics 48:1749 | 10.1080/00140130500319757 | closed | abstract, values via Kritzer |
| `kritzer2024` | Kritzer et al. (2024). PeerJ (normative shoulder strength review, supplementary tables S1–S8) | 10.7717/peerj.16968 | CC BY | full (supplements) |
| `hughes1999b` | Hughes RE et al. (1999). Arch Phys Med Rehabil 80:1324 (companion paper: angles tested) | 10.1016/s0003-9993(99)90037-0 | closed | abstract |
| `mayer1994` | Mayer F et al. (1994). Int J Sports Med 15 S1:S19 | — | closed | abstract via Kritzer |
| `lannersten1993` | Lannersten L et al. (1993) (isometric shoulder strength, 179 men) | — | — | via Kritzer |
| `kim2009shoulder` | Kim et al. (2009) (Isobex, 107 men) | — | — | via Kritzer |
| `kalin2018` | Kälin PS et al. (2018). Skeletal Radiol (shoulder muscle volume and fat, 76 adults, 3-T Dixon) | 10.1007/s00256-018-2945-1 | closed | abstract |
| — | PMC12226825 (2025), Table 1: the deltoid's part PCSAs and fibre lengths after Langenderfer 2004 | — | open | secondary, snippet |

The helper's downloaded text is in the session scratchpad. Nothing from it is committed except the derived values above.
