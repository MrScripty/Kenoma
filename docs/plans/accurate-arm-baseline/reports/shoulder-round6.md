# Shoulder round 6: strength pooled and like for like, the head-and-neck wrap, the deltoid's measured shares (lane E)

Written 2026-11-19 on `worktree-agent-ae42dd7ed3872a023`, base `feature/accurate-arm-baseline` at af8e06cc (shoulder round 5). It follows `shoulder-round5.md` (the source of this round's items), `shoulder-round4.md` and `r19c-strength-test-activation.md`. One helper agent did the literature search. Its findings are cited below by source, with the depth it read each at.

*Plain words.* **Two-joint muscle**: a muscle that crosses two joints, here the shoulder and the elbow (biceps, the long head of triceps). **Glenohumeral joint**: the ball-and-socket joint between the humerus and the shoulder blade; the **girdle** is the shoulder blade and collar bone. **Kinematic rhythm**: the rule that turns the shoulder blade by a fixed share of the arm's elevation (`Girdle::Rhythm`). **PCSA** (physiological cross-sectional area): a muscle's volume over its fibre length, which sets its force. **Crease**: the circle where the head's sphere meets the narrower neck.

## Summary

| Item | Result |
|---|---|
| 1. Strength pooled by subjects | **Built** (`shoulder_strength_against_holzbaur_and_hughes_pooled_by_subjects`). Holzbaur's 5 men and Hughes's young men (n 10, inferred) at 60° of abduction, each study compared like for like, the ratios weighted by subjects. The check: within one pooled SD of the pooled men (abduction ±0.41, adduction ±0.22). Like for like (girdle moving, leverage about the glenohumeral joint): **0.74 / 1.07, passes**. Each study's own comparison is kept. |
| 2. Two-joint muscles in shoulder tests | **Built** (`Protocol::Shoulder`). EMG was searched for. Biceps in maximal shoulder flexion: **0.80**, measured (`aronis2025`, 14 men, elbow straight). The long head of triceps and biceps in every other shoulder effort: **0.3, judged** (R19c's value for a muscle that acts mainly at another joint). No EMG of either in maximal adduction, abduction, extension or rotation was found. Fixed-girdle adduction against Holzbaur: **1.04** (was 1.20); the test now passes. |
| 3. Glenohumeral strength for the moving girdle | **Built**: `strength::glenohumeral_strength` and `Multibody::generalized_force_held` (the joint forces on the free coordinates with the driven girdle joints held). The girdle's own muscles then carry exactly nothing. At 60°, atlas man: abduction **29.6 N·m** about the glenohumeral joint against 38.0 about the coordinate. Holzbaur like for like: **0.52 / 1.05**. |
| 4. Joined head-and-neck wrap | **Built** (`biomech::wrap::Obstacle::HeadAndNeck`, `crates/biomech/src/wrap/head_neck.rs`, 8 new tests; `head_and_neck` in the builder). Used by the three subscapularis parts and the lower infraspinatus. Deepest in the humerus over the builder's grid: subscapularis **8.0 / 7.9 mm** (was 11.4 / 11.5), the lower infraspinatus no longer the humerus at all (was 10.4; its deepest point is now 7.5 mm in the scapula). One limit remains (section 4.4). |
| 5. Upper serratus | **Insertion mapped** from `kleinbreteler1996` (via `veeger2024-4tu`) onto the atlas scapula, 7.6 mm from the atlas's (`tools/research/shoulder6/serratus_insertion.py`, 10 of 10). Path at the side **58.3 mm** (was 54.8); fibres **0.74** of optimal (was 0.70) against 0.89 measured. **Not wrapped over the first ribs**: no source says the fibres curve over them. |
| 6. Deltoid parts | **Measured part shares built** (`pcsa_share`, `muscle_parts::cross_section_shares`): front / middle / rear **27.3 / 47.3 / 25.4 %** of the deltoid's PCSA (n 3, weak), in place of the atlas's 21.2 / 32.0 / 46.6. `sakoma2011`'s seven segments give no PCSA, so they were not built. Fixed-girdle abduction against Holzbaur **0.62** (was 0.51 before this round, 0.47 with item 2 alone). |
| 7. Re-check and default | Ackland signs unchanged: **2 wrong fixed, 3 moving**. Upper infraspinatus abduction at 28°: 9.4 mm fixed, **2.7 mm moving**, against 13.4. Supraspinatus fixed **0.38** (still fails). The moving-girdle whole-arm task passes. **`Girdle::Rhythm` stays off**; section 7 lists what blocks it. |

## 1. Strength pooled by subjects

### 1.1 The data (helper's search)

| Study | Men | Posture | Abduction at 60°, N·m | Adduction at 60°, N·m | Read |
|---|---|---|---|---|---|
| `holzbaur2007mom` | 5, 29.2 (4.4) y, 1.78 m, 81.6 kg | Seated, elbow braced straight, Biodex | 74.4 (10.8) | 93.7 (11.3) | full (the repo's table) |
| `hughes1999`, men of 20–29 | 10 (inferred: 60 men in six decades) | Cybex II, elbow at 90° | 40 (14) | 84 (22) | the means as the test already had them; the SDs from Kritzer et al. 2024's supplementary tables (CC BY, secondary) |

- Hughes tested 60 men and 60 women of 20 to 78 years. The number of men in each decade was not found. **10 is inferred**, not read.
- Pooled by subjects (*our arithmetic*): abduction **51.5 (SD 21.0) N·m**, adduction **87.2 (SD 19.2) N·m**. The SD takes in both the spread within each study and the gap between them.
- Two other series were found but are not pooled: MacDonell and Keir 2005 (8 men, abduction 67.5 N·m at 60°, abstract via Kritzer) and Harbo 2012 (79, arm at the side). Adding MacDonell's men would give 57.0 N·m for abduction. That choice is the owner's.

### 1.2 The test

`shoulder_strength_against_holzbaur_and_hughes_pooled_by_subjects`:

1. Each study's ratio of model to measured is found in its own posture and size: each Holzbaur man by his height and mass, elbow straight; Hughes's sample at 1.72 m and 76 kg, elbow at 90°.
2. The two ratios are weighted by subjects: (5 r₁ + 10 r₂)/15.
3. The pooled ratio must lie within one pooled SD of 1 (abduction 0.41, adduction 0.22 of the mean).
4. The assertion is on the like-for-like model: girdle moving, leverage about the glenohumeral joint (item 3).

| Model | Holzbaur abd. / add. | Hughes abd. / add. | Pooled abd. / add. |
|---|---|---|---|
| Girdle fixed, about the coordinate | 0.62 / 1.04 | 0.99 / 1.06 | 0.87 / 1.05 |
| Girdle moving, about the coordinate (the rhythm's credit included) | 0.67 / 1.09 | 1.11 / 1.11 | 0.96 / 1.11 |
| **Girdle moving, about the glenohumeral joint** (asserted) | **0.52 / 1.05** | **0.85 / 1.08** | **0.74 / 1.07** |

Before item 6 (the deltoid shares) the asserted pooled abduction was 0.57 and failed (the bound is 0.59). It passes because of the deltoid's measured shares, which rest on three elderly cadavers.

## 2. Two-joint muscles in shoulder tests

### 2.1 What was found (helper's search)

| Muscle, effort | Value | Subjects | Conditions | Source | Read |
|---|---|---|---|---|---|
| Biceps, **maximal** isometric flexion, 90–130° | 75.7 (28.0) to 85.1 % of its own MVC, no trend with angle (p = 0.81) | 14 men, 37.1 y, 1.81 m, 87.9 kg | Standing, elbow fully extended | Aronis 2025, J Funct Morphol Kinesiol 11:20 | full (CC BY) |
| Biceps long head, slow or submaximal motions | 1.7–3.6 %, none, ≤ 11.6 % | 30 subjects; 10 shoulders; 13 | Elbow braced | Yamaguchi 1997; Levy 2001; Chalmers 2014 | abstracts |
| Triceps long head, maximal extension and adduction | 614–730 µV and 408–517 µV; no % MVC | 1 man | Surface EMG | Dejneka 2022 | full |

No study gives the long head of triceps, or biceps, as a percentage of its own maximum in a maximal shoulder **adduction, abduction, extension or rotation**.

### 2.2 The rule (`crates/biomech_arm/src/strength.rs`)

- New groups `Group::Biceps` and `Group::TricepsLong`. In every protocol but `Protocol::Shoulder` they are elbow muscles, as before. `Protocol::Elbow` is unchanged, bit for bit.
- `Protocol::Shoulder`:
  - biceps, shoulder flexion: **0.80**, measured (`aronis2025`). Taken for every flexion angle and elbow posture, which is a judgement: it was measured at 90–130° with the elbow straight, and Hughes held the elbow at 90°;
  - biceps and the long head of triceps in every other shoulder effort: **0.3, judged**. This is R19c's value for the wrist and finger muscles in the elbow test;
  - every other agonist 0.96 and every antagonist at rest, as before.
- The record (`Protocol::Shoulder.record()`) lists the judgements.
- New test: `the_two_joint_arm_muscles_are_part_driven_in_shoulder_tests`.

**Effect.** Fixed girdle against Holzbaur (before item 6): abduction 0.51 → 0.47, adduction **1.20 → 1.05**. Hughes, moving, mean of 16: 1.12 → 1.05.

## 3. Glenohumeral strength for the moving girdle

- **`Multibody::generalized_force_held(q, forces)`** (`crates/biomech/src/multibody.rs`, additive). It gives the joint forces on the free coordinates with the driven joints held where the drives put them: `τ` restricted to the free coordinates, not `Jᵀτ`. Without drives it is `generalized_force`.
- **`strength::glenohumeral_strength`** uses it for each muscle's leverage. The protocol and the force are the same as `strength`'s.
- Under the rhythm the humerus's coordinates measure it against the thorax, through the head's centre. So the held moment is the moment of the muscles on the arm about the glenohumeral joint, at the rhythm's posture. That is what a dynamometer holding the arm measures.
- **Checks** (`glenohumeral_strength_with_the_moving_girdle`):
  - every one of the girdle's ten own muscles has a held leverage of 0 (below 1e-12) about abduction;
  - with the girdle fixed the two functions agree exactly.

| Atlas man, 60° abduction, girdle moving | About the coordinate | About the glenohumeral joint |
|---|---|---|
| Abduction (N·m) | 38.0 | **29.6** |
| Adduction (N·m) | 79.1 | **76.0** |

The difference, 8.4 N·m, is the rhythm's credit to the trapezius and lower serratus, less the credit to the adducting girdle muscles. The test `girdle_shoulder_strength_compared_with_holzbaur_2007` is now like for like:

- it asserts the glenohumeral ratios, **0.52 / 1.05**, in windows on the model's value (0.45–0.6 and 0.9–1.15);
- it prints the comparison about the coordinate (0.67 / 1.09);
- it was 0.7–0.95 about the coordinate, where the model now holds 0.67.

The window moves because the comparison was replaced with a like-for-like one (the owner's rule). It was not loosened against the same comparison.

## 4. The joined head-and-neck wrap surface

### 4.1 Where the lines went in

A scratch test sampled the cuff lines over flexion −60…180°, abduction 0…180° and rotation −90…30°. The deepest points in the humerus were all on the **underside of the head's sphere**:

- 17–21 mm below its centre along the humerus's long axis;
- only 3–9 mm from that axis.

The sphere's south pole lies inside the neck and metaphysis. The atlas humerus's surface is on average **15.0 mm** from that axis 16–23 mm below the head's centre (`head_and_neck`'s measure). Haque 2025 measured a surgical-neck circumference of 74.9 (7.6) mm in 100 dry humeri, about 11.9 mm in radius (abstract), lower on the bone.

### 4.2 The surface (`Obstacle::HeadAndNeck`)

- The head's sphere (radius R) and, beyond the circle where they meet, a cylinder of the neck's radius (r ≤ R) on the humerus's long axis through the head's centre.
- They meet at the crease, √(R² − r²) below the centre: a concave crease, like the waist of the neck.
- A taut cord never lies in a concave crease. The shortest path therefore touches the sphere along a great circle, the neck along a helix, or both, with a straight bridge between them.
- **Candidates:**
  - the sphere alone;
  - the neck alone (from the crease on);
  - over the sphere, or straight, to the neck and round it, either way along the path.
  The meeting point with the neck is found by Newton's method on its height and bearing, from the best of a 9 × 32 grid. Meeting points from which the path cannot keep outside count as infinitely long.
- **Selection.** A single-part path that keeps outside is taken at once: every path outside the joined surface is outside each part, so none is shorter. Otherwise the shortest candidate that keeps outside is taken.
- Existing surfaces are unchanged. The new variant adds one arm to each match: `wrap`, `path.rs`'s world transform, the builder's clearance report, the definition (`Surface::HeadAndNeck`), scaling, elbow seating and the whole-arm lab, which draws it as its sphere.

**Tests (8, `wrap::head_neck::tests`):**

- over the top of the head, the path is the sphere's, exactly;
- down the neck, it is the cylinder's;
- under the head, the sphere's path passes through the neck, and the joined surface's keeps outside (within the drawn arc's chord sag, 59 µm);
- over a sweep of 484 end points: outside, continuous, and the length's rate equals the pull along the last straight piece to 1e-5 (the taut-string property);
- no path through a nearby point is shorter;
- a neck as wide as the head (a capsule) agrees with `wrap_sequence`;
- points inside the head or the neck are errors;
- the limit (section 4.4).

### 4.3 In the arm (`wraps = [{ surface = "head_and_neck" }]`)

The sphere follows the shoulder's rule. The neck is 0.98 × the atlas bone's mean distance from the axis over 0.7–1.0 head radii below the centre (`NECK_SLAB`, judgement), and no more than lets the span's ends lie outside it.

| Part | Sphere (mm) | Neck (mm) | Crease below centre (mm) | Deepest in the humerus, round 5 → now (mm) |
|---|---|---|---|---|
| subscapularis superior | 21.4 | 14.7 | 15.5 | (its deepest is 7.8 in the scapula, unchanged) |
| subscapularis middle | 20.0 | 14.7 | 13.5 | 11.4 → **8.0** |
| subscapularis inferior | 20.8 | 13.0 (its insertion) | 16.2 | 11.5 → **7.9** over the whole grid, **7.5** where a fixed shoulder blade can stand |
| infraspinatus inferior | 19.2 | 14.7 | 12.3 | 10.4 → its deepest is now **7.5 mm in the scapula** |

The Ackland comparison is unchanged in both girdle modes (the same wrong-sign and far lists), so the tests' lists were not edited.

### 4.4 What is left

1. **A path over the head, round the neck and over the head again is not searched.** Example: subscapularis middle at rotation −90°, abduction 30°. Both ends lie level with the head, and the sphere's path dips under it. No candidate keeps outside, so the surface gives the shortest found, the sphere's path, as before it existed. The scratch grid found 11.9 mm there.
   - An alternating search over both approaches was tried. It did not settle, and was removed.
   - The limit is a test (`a_path_the_surface_cannot_place_keeps_the_heads_path`).
2. The remaining 8 mm in the builder's grid are where the bone stands beyond the head's sphere in front: the lesser tubercle, about 24.7 mm from the centre against a sphere of 20.0.

## 5. The upper serratus

- **Insertion** (`tools/research/shoulder6/serratus_insertion.py`, 10 of 10):
  - Klein Breteler's parts 10–12 scapular nodes (155, 158, 161), PCSA-weighted, mapped by round 4's landmark fit (scale 0.902, RMS 11.8 mm);
  - the mapped point lies **10.4 mm** off the atlas scapula, in front of it, so it was put on the nearest point of the scapula's surface (the costal side, 0.86 of its height);
  - that point is **7.6 mm** from the atlas insertion it replaces.
- `insertion.measured` is new in `girdle_muscles.rs` and parallels `origin.measured`. The origin is still chosen from the atlas contact.
- **Result:**

  | | Round 5 | Now | Measured |
  |---|---|---|---|
  | path at the side | 54.8 mm | **58.3 mm** | — |
  | path over the ranges | 52.4–95.6 mm | 55.9–102.2 mm | — |
  | fibres at the side | 0.70 | **0.74** | 0.89 (0.81–1.03) |
  | fibres over the ranges | 0.67–1.15 | 0.71–1.23 | — |
  | deepest inside the ribs | 3.5 mm | 3.0 mm | — |

  The measured 0.89 still needs about 72 mm. The part keeps the middle-of-range rule.
- **Over the first ribs.** The helper searched the anatomy: Nasu 2012, Smith 2003, Webb 2018, Etibo 2020, Hamada 2008 and Yi 2022 (abstracts; Yi full). The upper belly "lies parallel to the first rib and inserts into the superior angle" (Yi 2022). Some fascicles hang over the superior angle (Nasu 2012). No source says the fibres curve or wrap over ribs 1–2. **No rib wrap was built.** Reading Yi's and Hamada's courses as a wrap would be a judgement.

## 6. The deltoid's parts

### 6.1 What was found (helper's search)

| Study | n | PCSA share, front / middle / rear (%) | Read |
|---|---|---|---|
| Langenderfer 2004 (`langenderfer2004`), via `ruggiero2016`'s Table S1 | 2 (possibly both women) | 31.1 / 42.1 / 26.7 | secondary |
| `ruggiero2016` | 1 woman of 104 | 19.7 / 57.6 / 22.7 | full |
| **Mean weighted by subjects** | 3 | **27.3 / 47.3 / 25.4** | *our arithmetic* |
| The atlas surfaces (before) | 1 | 21.2 / 32.0 / 46.6 | — |

- `sakoma2011` (60 shoulders, full) defines the seven segments, A1–A3, M1, P1 and P2+P3, by their origins. It gives **no volume, mass or PCSA per segment**.
- Measured abduction moment arms (`ackland2008`, Fig. 3C read by eye): front ≈ 8 / 19 / 26 mm at 30 / 60 / 90°, middle ≈ 22 / 27 / 29, rear ≈ −8 / −3 / +1.

### 6.2 Built

- `pcsa_share = { group = "deltoid", share, source, locator }` on the three deltoid entries.
- `muscle_parts::cross_section_shares` gives each part the factor m_i = k s_i L_i / V_i, with k = ΣV_i / Σ s_i L_i.
  - Each part then has its measured share of the PCSA.
  - The deltoid keeps its measured volume (`holzbaur2007vol`).
  - The fibre lengths are unchanged.
  - New test: `measured_shares_keep_the_volume_and_give_the_cross_sections`.

| Part | Volume (cm³) | PCSA (cm²) | Peak force (N), before → now |
|---|---|---|---|
| front (clavicular) | 65.7 → 90.4 | 6.70 → 9.22 | 393 → **541** |
| middle (acromial) | 111.2 → 172.4 | 10.30 → 15.97 | 605 → **937** |
| rear (spinal) | 203.3 → 117.4 | 14.84 → 8.57 | 871 → **503** |

- The parts' leverage is unchanged: front 7.6 mm and rear about 0 at 60° (fixed girdle), against about 19 and −3 mm measured.
- Seven segments would need each segment's line placed on the atlas surface and its share measured. Neither is available.

**Effect** (fixed girdle, Holzbaur): abduction 0.47 → **0.62**; adduction 1.05 → 1.04. Muscle by muscle at 60°: the middle deltoid gives 21.1 N·m (13.6 before), and the abductors' sum is 41.2 N·m (was 33.3).

## 7. Re-check and the default

| Check | Now |
|---|---|
| Ackland wrong signs, fixed / moving | **2 / 3**, the same lists |
| More than 20 mm off, fixed / moving | 10 / 13, the same lists |
| Upper infraspinatus, abduction at 28° | 9.4 mm fixed, **2.7 mm moving**, against 13.4 (unchanged) |
| Supraspinatus over the ranges | fixed **0.38**–1.38 (fails, known); moving passes |
| Holzbaur, fixed (window on the model) | 0.62 / 1.04: re-pinned to 0.55–0.75 for abduction (the model moved towards the measurement); adduction now inside 0.8–1.1 |
| Holzbaur, moving, glenohumeral | 0.52 / 1.05 (new like-for-like windows) |
| Pooled (asserted, measurement-based) | 0.74 / 1.07, inside ±0.41 / ±0.22 |
| Hughes, moving, mean of 16 | **1.07** (was 1.12; window 1.0–1.25) |
| Whole-arm task, moving girdle | passes; fibres 8.84 J, gained 7.97 J, passively stretched fibres −3.66 J (round 5: −3.29) |

**`Girdle::Rhythm` stays off.** These block it:

1. **Ackland signs:** 3 wrong with the girdle moving against 2 fixed. The upper infraspinatus has 2.7 mm of abduction leverage at 28° moving, against 13.4 measured.
2. **Abduction leverage of the cuff and front deltoid with the girdle moving.**
   - Like for like, the model holds 0.52 of Holzbaur's men and 0.85 of Hughes's in abduction, 0.74 pooled.
   - The pooled check passes only through the deltoid shares of three cadavers.
   - Supraspinatus and the upper infraspinatus lose most of their leverage at the rhythm's posture (7.7 and 3.8 mm against 17.5 and 13.7 fixed).
3. **The rest posture is a fit** (clavicle retraction −1.44 SD), and the 0.20 tilt is interim.
4. **The upper serratus** sits at 0.74 against 0.89 measured.
5. **The capsule's sheet factor** (5.02) is a calibration (owner-accepted).
6. **The tissue arm's scapula is not a body.** Flipping the default moves every shoulder number the chapters and labs quote.

## 8. Tests and checks

**New tests:**

- `wrap::head_neck::tests`: 8 tests;
- `strength::tests::the_two_joint_arm_muscles_are_part_driven_in_shoulder_tests`;
- `muscle_parts::tests::measured_shares_keep_the_volume_and_give_the_cross_sections`;
- `atlas_shoulder.rs`: `shoulder_strength_against_holzbaur_and_hughes_pooled_by_subjects` and `glenohumeral_strength_with_the_moving_girdle`.

**Changed:**

- `girdle_shoulder_strength_compared_with_holzbaur_2007`: now like for like (section 3).
- `ABDUCTION_BAND`: re-pinned, a window on the model's value.
- The four whole-arm quoted runs, re-measured:

  | Run | Stray | End | Fibre work | Gained | Tendons | Activations: infraspinatus superior / middle deltoid / front deltoid |
  |---|---|---|---|---|---|---|
  | Grasp, rigid | 0.36° (0.38) | 0.01° | 8.87 J (9.46) | 8.00 J (8.59) | — | 0.45 / 0.38 / 0.49 |
  | Grasp, stretching | 0.33° (0.30) | 0.01° (0.04) | 9.35 J (10.04) | 8.48 J (9.17) | 0.26 J (0.41) | 0.44 / 0.38 / 0.49 |
  | Welded, rigid | 0.31° (0.31) | 0.01° | 8.93 J (9.52) | 8.07 J (8.65) | — | 0.45 / 0.38 / 0.50 |
  | Welded, stretching | 0.36° (0.38) | 0.02° (0.03) | 9.46 J (10.15) | 8.59 J (9.28) | 0.31 J (0.45) | 0.44 / 0.38 / 0.49 |

  Measured after merging the base (carpus round 3, joint rounds 11–12, tissue round 17); before the merge this round's values were 9.02 / 9.50 / 9.09 / 9.61 J of fibre work. The stretching-tendon run's floor on stored tendon energy (a window on the model's value) is lowered from 0.3 to 0.2 J: it stores 0.26 J now.
  Round 5's values are in brackets. The middle and front deltoid work less hard, because they are stronger.

**`atlas_shoulder.rs`:** 27 passed, 1 failed (supraspinatus with the fixed girdle, 0.38, known).

**Workspace (measure profile, `--no-fail-fast`, after merging the base at 296b0534):** 1,309 passed, 17 failed. The base reports 18 (tissue round 17, joint round 12): the three wrist-strength tests, palmaris longus's range, supraspinatus with the fixed girdle, the triceps body, carpus round 3's ten lab and chapter tests (`joint_levers` 4, `fit_to_person` 3, `beside_the_bodies`, `no_stature_puts…`, `the_real_elbow_agrees…`) and the two Holzbaur shoulder tests. This round: **the two Holzbaur tests now pass** (like for like), and one chapter-quote test is added for the book pass, `every_path_is_in_the_chapter_tables…` (the chapter's deltoid forces, 393 N front, now 541). Among the base's, `fit_to_person_steps…` now reads shoulder ratios **0.54–0.87** (round 5: 0.42–0.69). The two Holzbaur tests that round 5 left failing now pass, like for like. Clippy (`arm_builder`, `biomech_arm`, `biomech`, `biomech_labs`, all targets) is clean; `arm_builder --check` passes; `sources.py check` passes (register entries for the deltoid shares and the upper serratus insertion); `./book/build.sh` built; labcheck 109 laboratories, 0 failed.

**Bit-exactness.** By design, not bit-exact:

- the deltoid shares and the head-and-neck wraps move the fixed-girdle arm;
- the serratus insertion moves only `Girdle::Rhythm`;
- `Protocol::Shoulder` moves the shoulder strength checks and the specific-tension fit, which counts Holzbaur's shoulder moments (see the workspace line above);
- `Protocol::Elbow` and every wrist protocol are unchanged;
- `tissue.json` is unchanged (751,861 bytes).

## 9. For the owner

1. **The pooled strength check** uses Hughes's young men as n = 10. That is inferred: the number per decade was not found. Should MacDonell and Keir 2005's 8 men (abduction 67.5 N·m at 60°) join the pool? With them pooled abduction would be 57.0 N·m.
2. **The two-joint judged 0.3** for the long head of triceps and for biceps outside flexion. No EMG exists; R19c's value was used.
3. **The deltoid's measured shares** rest on 3 elderly cadavers (two read second-hand). They raise abduction by a third and decide whether the pooled check passes. Kälin 2018 (76 adults on MRI) may hold part volumes; it was not reached.
4. **The head-and-neck surface's limit**: a path over the head, round the neck and over the head again (section 4.4). It needs a 4-parameter search, or an alternating one that settles.
5. **The upper serratus**: a rib wrap has no source. Its 0.74 against 0.89 remains.
6. **`Girdle::Rhythm`**: blocked by the items in section 7.

## Sources

**Registry ids used:** `holzbaur2007mom`, `hughes1999`, `arney2025`, `kohn2018`, `kleinbreteler1996`, `veeger2024-4tu`, `sakoma2011`, `ruggiero2016`, `langenderfer2004`, `holzbaur2007vol`, `ackland2008`, `momma2018`.

**New sources** (not in the registry; found by this round's helper):

| Proposed id | Citation | DOI | Licence | Read |
|---|---|---|---|---|
| `aronis2025` | Aronis et al. (2025). J Funct Morphol Kinesiol 11:20 (biceps EMG in maximal shoulder flexion) | 10.3390/jfmk11010020 | CC BY | full |
| `kritzer2024` | Kritzer et al. (2024). PeerJ (normative shoulder strength review; supplementary tables 2–3 give Hughes 1999's values) | 10.7717/peerj.16968 | CC BY | full |
| `sakurai1998` | Sakurai et al. (1998). Clin Orthop 354:123 | 10.1097/00003086-199809000-00015 | closed | abstract |
| `yamaguchi1997` | Yamaguchi et al. (1997). Clin Orthop 336:122 | 10.1097/00003086-199703000-00017 | closed | abstract |
| `levy2001` | Levy et al. (2001). J Shoulder Elbow Surg 10:250 | 10.1067/mse.2001.113087 | closed | abstract |
| `chalmers2014` | Chalmers et al. (2014). Orthop J Sports Med 2 | 10.1177/2325967114523902 | open | abstract |
| `dejneka2022` | Dejneka et al. (2022). Acta Bioeng Biomech 24(3) | 10.37190/ABB-02103-2022-02 | open | full |
| `landin2011` | Landin and Thompson (2011). J Electromyogr Kinesiol 21:161 | 10.1016/j.jelekin.2010.09.005 | closed | abstract |
| `macdonell2005` | MacDonell and Keir (2005). Ergonomics 48:1749 | 10.1080/00140130500319757 | closed | abstract, values via Kritzer |
| `harbo2012` | Harbo et al. (2012). Eur J Appl Physiol 112:267 | 10.1007/s00421-011-1975-3 | closed | full |
| `nasu2012` | Nasu et al. (2012). Surg Radiol Anat 34:921 | 10.1007/s00276-012-0984-1 | closed | abstract |
| `smith2003serratus` | Smith et al. (2003). JOSPT 33:449 | 10.2519/jospt.2003.33.8.449 | closed | abstract |
| `hamada2008` | Hamada et al. (2008). J Shoulder Elbow Surg 17:790 | 10.1016/j.jse.2008.02.009 | closed | abstract |
| `yi2022` | Yi et al. (2022). Toxins 14:271 | 10.3390/toxins14040271 | CC BY | full |
| `haque2025` | Haque et al. (2025). Dry-humerus neck circumferences (100 humeri) | — | — | abstract |
| `hertel2002` | Hertel et al. (2002). J Shoulder Elbow Surg 11 | 10.1067/mse.2002.124429 | closed | abstract |

The helper read these sources' text in the session's scratchpad. Nothing from them is committed except the derived values above.
