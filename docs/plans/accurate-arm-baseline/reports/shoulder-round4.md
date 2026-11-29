# Shoulder round 4: serratus from Klein Breteler's cadaver, subscapularis on its measured footprint (lane E)

Written 2026-11-19 on `worktree-agent-a35c6d450924600d6`, base `feature/accurate-arm-baseline` at 58c8da5b (the cleanup merge). It follows `shoulder-round3.md`, `r21a-serratus-fibres.md`, `r21b-cuff-meshes.md` and `r18c-shoulder-joints.md`. The owner approved the four items on 2026-11-19. No helper agents were used.

*Plain words.* **Optimal fibre length**: the fibre length at which a muscle pulls hardest; "0.96 of optimal" is 96 % of it. **Operating length**: where on that curve a muscle sits in a stated posture. **Sarcomere**: the repeating contractile unit, whose measured length over the optimum (2.7 µm) gives the operating length. **Tendon slack length**: the tendon's unloaded length. **Footprint**: the area on bone where a tendon attaches. **Registration**: the move, turn and scale that lays one bone's surface on another's. **Moment arm**: a muscle's leverage about a joint axis; its sign says which way it turns the joint.

## Summary

| Item | Result |
|---|---|
| 1. Serratus with measured fibres | **Built.** All three parts take `kleinbreteler1996`'s fibres (cited through the CC0 deposit `veeger2024-4tu`), no longer bounded by the atlas path: 8.47, 11.02 and **16.43 cm** (were 7.19, 9.43 and 6.26). The lower part's rib origin is Klein Breteler's, mapped onto the atlas by her file's seven landmarks: its path is **156.1 mm** at the side (was 105.0; target about 157). It is set at the measured **0.96** of optimal at the side and runs **0.50–0.98** over the ranges (was 0.41–1.65, 1.59 at rest). The upper part's provenance now matches its value (parts 10–12), and no element is counted twice. The upper and middle parts cannot reach their measured operating lengths on the atlas paths (section 1.4). |
| 2. Cuff insertions from van Beesel | **Built for subscapularis; infraspinatus transferred but not used.** The human humerus registers to the atlas humerus with an RMS gap of **0.91 mm**. The subscapularis footprint, scaled to `gabardo2024`'s 37.3 × 16 mm, puts the three parts' insertion centres **22.2 mm** apart end to end (was 15.3). The infraspinatus footprint lands 16 mm short of the atlas tendon's lateral reach; with it the upper part's path at the side is shorter than its measured fibres, and the build fails (section 2.4). |
| 3. The 0.20 posterior tilt | **Kept, labelled interim** in `spec.toml` and in the rhythm's provenance. Re-checked with the rest posture: unchanged (z −0.83 to +0.72; clavicle retraction −1.44). A joint fit needs a rhythm that holds the scapula on the gliding surface, which is not built. |
| 4. Re-check and default | **The default stays `Girdle::Fixed`.** Fixed since round 3: the middle subscapularis's corner (now 0.58–1.33), the lower serratus at rest (0.96), its passive energy (3.13 J released in the whole-arm task, was 10.7 J). Still blocking: 3 wrong Ackland signs with the girdle moving (2 fixed); Holzbaur strength with the girdle moving, abduction **0.59** and adduction **1.23** (were 0.94 and 1.14); the rest-posture fit and the interim tilt; the tissue arm's scapula. Supraspinatus passes with the girdle moving (0.42–1.47) and fails fixed (0.38). |

## 1. Serratus anterior with measured fibres

### 1.1 The fibres and the provenance

**Source.** Klein Breteler's cadaver l1091r: one embalmed man of 56, right side, the humerus 6.4° from the anatomical position. Each serratus part's optimal fibre length comes from three fibre bundles measured by ruler and their sarcomere lengths by laser diffraction, normalised to 2.7 µm. Cited as `kleinbreteler1996` through the CC0 deposit `veeger2024-4tu` (doi 10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f.v1), never through the paywalled `kleinbreteler1999` (owner's instruction). The values are R21a's, PCSA-weighted with the Delft file's PCSA.

| Part | Klein Breteler's parts | Optimal fibre (cm) | Before (cm) | Share of the surface's volume | Peak force (N) |
|---|---|---|---|---|---|
| superior | 10–12 | **8.47** | 7.19 (DAS3's serr_ant12 alone, bounded) | 0.130 (was 0.146) | 128 (169) |
| middle | 4–9 | **11.02** | 9.43 (serr_ant_4–11, bounded) | 0.287 (0.271) | 217 (240) |
| inferior | 1–3 | **16.43** | 6.26 (bounded) | 0.583 (0.583) | **296** (778) |

- **The bound is gone.** `fibre_share_of_path` is removed from the three serratus entries. The other girdle muscles keep it (not in this round's approval).
- **The provenance mismatch is fixed.** The superior part's note named elements 10–12 but used element 12 alone (9.45 cm). It now uses parts 10–12. The middle part's "4 to 11" counted 10 and 11 twice; it is now 4–9.
- **The shares** follow the round-2 rule, `webb2018`'s PCSA times each part's fibre length: 1.3 × 8.47, 2.2 × 11.02 and 3.0 × 16.43 cm³, of 84.55 *(our arithmetic)*.
- **Pennation** stays 16.8° (`ruggiero2016`, whole muscle). The Delft file gives none.
- **Peak force.** The lower part's force falls from 778 to 296 N, because its cross-section is now volume over a measured fibre length. Its 5.0 cm² is close to `webb2018`'s 3.0 cm² and Klein Breteler's 2.8 cm² *(our arithmetic: 82.9 cm³ / 16.43 cm)*.

### 1.2 The lower part's rib origin (`tools/research/shoulder4/serratus_origin.py`, 13 of 13 values match)

R21a found the atlas path too short: the origin, the centre of the atlas surface's band of digitations on ribs 4–9, sits higher and further back than the cadaver's.

**The map.** The Delft file holds no thorax landmarks except the sternoclavicular joint, so R21a's proposed map by IJ, PX, C7 and T8 cannot be built from it. Instead, a similarity fit (rotation, translation, one scale) of the seven landmarks it does hold, each against the atlas's by the builder's own rules:

| Landmark | IJ | SC | AC | GH | AA | TS | AI |
|---|---|---|---|---|---|---|---|
| Residual after the fit (mm) | 5.1 | 12.4 | 15.0 | 12.1 | 4.3 | 11.9 | 16.2 |

- **Fit.** Scale 0.902, rotation 12.3°, RMS residual 11.8 mm.
- **The origin.** The PCSA-weighted centre of parts 1–3's rib nodes (129, 132, 135), mapped: (144.6, 1172.3, 139.6) mm in world axes. It lies on the atlas gliding surface (elliptic radius 1.02), 72° from forward.
- **What it replaces.** The atlas centre lay 55.5 mm away, at (96.1, 1184.7, 115.6) mm. The builder records both in the provenance (`origin.measured`, new in `girdle_muscles.rs`).
- **The rejected alternative.** A map from Klein Breteler's thorax ellipsoid to the atlas gliding surface, axis by axis, puts the origin 58.9 mm away and the cadaver's AI 33.9 mm from the atlas's. The atlas surface was fitted only over the lateral sector of the cage, so that map is poor towards the back.

### 1.3 Its operating length and range

**The rule.** The builder now accepts a measured operating length at the side (`[operating.serratus_inferior]`, 0.96, measured): the fibres are set at that length in the reference pose with the girdle at rest. A length the path cannot give is an error, not a silently shorter fibre.

| Lower serratus | Before (round 3) | Now | Measured (Klein Breteler) |
|---|---|---|---|
| path at the side (mm) | 105.0 | **156.1** | 154–160 straight, 165–172 wrapped |
| tendon slack (mm) | 7.2 | **5.7** | 7–25 (muscle length less fibre) |
| fibre at the side (of optimal) | 1.59 | **0.96** | 0.95–0.97 |
| path over the shoulder's ranges (mm) | 25.6–108.6 | 72.4–159.6 | — |
| fibre over the ranges | 0.41–1.65 | **0.50–0.98** | — |
| abduction leverage at 30 / 90 / 150° (mm) | — | 34.2 / 34.1 / 19.1 | — |
| deepest inside the ribs (mm) | 1.2 | 0.8 | — |

- **The excursion is 87 mm.** Klein Breteler's simulated abduction shortens the lower parts by about 6 cm (Fig. D1, read by eye, ±1 cm; R21a). The larger excursion is probably the 0.20 tilt bringing the inferior angle round onto the origin (judgement; section 3).
- **New test:** `the_lower_serratus_works_where_klein_breteler_measured_it` holds the fibre at the side within 0.95–0.97 and the path within 144–182 mm.

### 1.4 The upper and middle parts: each part's operating range

| Part | Path over the ranges (mm) | At the side (mm) | Tendon (mm) | Fibre over the ranges | At the side | Measured at the side |
|---|---|---|---|---|---|---|
| superior | 55.9–92.3 | 57.8 | 1.0 | **0.71–1.12** | 0.73 | 0.89 (0.81–1.03) |
| middle | 95.1–107.8 | 100.2 | 1.0 | **0.90–1.01** | 0.95 | 1.09 (0.90–1.23) |
| inferior | 72.4–159.6 | 156.1 | 5.7 | **0.50–0.98** | 0.96 | 0.96 (0.95–0.97) |

- **The upper and middle parts keep the middle-of-range rule.** Set at the measured length at the side, the upper part would need a 72 mm path and the middle 115 mm (the atlas paths are 57.8 and 100.2 mm). The tendons would be shorter than the shortest allowed, and the new rule refuses that. So they keep the middle-of-range rule, which gives the same 1 mm tendons; `spec.toml` says why.
- **So both sit short of the measured operating length.** The upper part is at 0.73 against 0.89, the middle at 0.95 against 1.09. Klein Breteler's muscle lengths are 7.4 and 12.4 cm against the atlas's 5.8 and 10.0. Moving their origins too is the owner's decision (section 5).

### 1.5 The passive energy

In the whole-arm task with the girdle moving (`the_whole_arm_moves_a_held_kilogram_with_the_moving_girdle`, passes):

- passively stretched fibres give up **3.13 J** (round 3: 10.7 J; with the girdle fixed, 2.23 J);
- fibre work is 9.22 J and the energy gained 8.35 J;
- the account closes to 1.1e-6 J.

The lower serratus is now the hardest-working muscle of that run (0.41 of full activation), followed by the ascending trapezius (0.32).

## 2. The cuff's insertions from van Beesel 2025

### 2.1 The transfer (`tools/research/shoulder4/cuff_footprints.py`)

**Source.** `vanbeesel2025`'s Zenodo record 14063538 (CC BY 4.0), specimen 36: a man of 81, fresh-frozen, footprints pinned at dissection and drawn on his CT humerus. The archive in the main checkout's `local/research-data/vanbeesel2025/` is read in memory and never extracted.

**Method.**

1. **Registration.** Each humerus copy is fitted to the atlas humerus FJ3368 over the proximal 35 % of its length:
   - a similarity transform, by trimmed ICP (the worst 10 % of point pairs dropped, Umeyama's closed form at each step);
   - started from the long axes laid together, at twelve turns about the axis, each with and without a mirror;
   - the best fit by RMS is refined.
2. **Transfer.** The patch moves with its humerus copy and is projected onto the atlas humerus.
3. **Scaling.** The patch is stretched in its own plane to the measured mean size and projected again, repeated until the sizes settle (owner's rule: a default is the measured mean).
4. **Resampling.** The patch is cut into 1.5 mm cells, each with its area.

| | Subscapularis | Infraspinatus |
|---|---|---|
| Registration RMS / median (mm) | 0.91 / 0.69 | 0.91 / 0.69 |
| Scale (atlas over donor), mirrored | 0.828, no | 0.828, no |
| Patch to the atlas humerus after the transform, median (mm) | 0.41 | 0.81 |
| Scaled to | `gabardo2024` 37.3 × 16.0 mm (12 shoulders) | the registered series by number: 31.1 × 14.0 mm (`curtis2006` 29 × 19, n 20; `mochizuki2008` 32.7 × 10.2, n 26) |
| Final size (mm) and area (mm²) | 37.3 × **16.3**, 241 | 31.0 × 14.0, 392 |
| Cells | 202 | 267 |

- **Subscapularis width.** The width stops at 16.3 mm, 2 % over the target. The stretch and the projection onto the curved bone do not fully settle in twelve passes.
- **Infraspinatus target.** `gabardo2024` measures only subscapularis, so its target is the other registered series' means. Their area, 392 mm², is twice `dugas2002`'s 176 ± 40: the series disagree (length × width against a digitised area).
- **Reproducible.** A second run without `--write` reproduces the committed file byte for byte.

**Committed:** `models/arm/footprints/vanbeesel2025-cuff.json`. It holds only the transferred points and their areas, with the attribution and the list of changes that CC BY 4.0 asks for.

### 2.2 Subscapularis's insertion bands (built)

`muscle_parts.rs` gains `footprint()`: where a part's insertion names a `footprint`, its band is cut from the measured area in place of the atlas tendon's far end. The rule and direction are unchanged, and the line of pull ends at the footprint's centre. `muscles.rs` records the provenance as `path: insertion`, kind measured, source `vanbeesel2025`.

- **The footprint's centre** lies 12.9 mm from the atlas tendon end's. It overlaps the atlas surface's contact with the humerus: forward 80–98 mm against 77–100.
- **The bands' centres** lie 10.8 and 11.5 mm above and below the middle. The end-to-end span is **22.2 mm**, against 15.3 before. New test: `the_subscapularis_parts_insert_across_the_measured_footprint` (18–30 mm).
- **Tendon slack lengths** of the three parts are now 29.7, 45.4 and 53.1 mm (were 41.1, 47.7 and 58.9).
- **A cost.** The head sphere now shrinks to 20.0–21.4 mm (from 21.9–22.6 mm) to clear the lower insertions. The middle and lower parts' lines then pass up to 11.4 and 11.5 mm inside the humerus at some poses, where the bone stands beyond the sphere (build report, cause 2). Before, the deepest was 8.2 mm, inside the scapula.

### 2.3 Moment arms against `ackland2008`

Each cell is the model's moment arm at the angle where Ackland's is largest, in mm: round 3, then now. Bold marks a sign opposite to the measured one.

| Part, motion | Fixed girdle | Moving girdle | Measured |
|---|---|---|---|
| subscapularis superior, abduction at 94° | −11.0 → −7.8 | −1.8 → −2.4 | −9.5 |
| subscapularis middle, abduction at 94° | −5.3 → **−10.9** | **5.2** → −3.8 | −12.7 |
| subscapularis inferior, abduction at 90° | −3.5 → **−17.3** | **2.1** → −9.4 | −16.6 |
| subscapularis superior, flexion at 2.5° | 5.1 → 2.1 | 7.7 → 4.9 | 35.3 |
| subscapularis middle, flexion at 2.5° | **−1.8 → −7.0** | 5.4 → **−4.8** | 24.2 |
| subscapularis inferior, flexion at 2.5° | **−11.6 → −14.1** | **−8.7 → −12.7** | 10.4 |
| infraspinatus inferior, abduction at 75° | 8.0 | **−3.3 → −4.6** | 10.9 |

- **Abduction at 90–94° now agrees.** The subscapularis parts' adduction leverage matches Ackland's within 2 mm with the girdle fixed, and has the right sign with it moving.
- **Flexion at the start does not.** Ackland's 24–35 mm for the upper two parts exceed the head's radius, which lines lying on the head cannot reach (round 3). The middle part now extends the arm with the girdle moving too.
- **Wrong signs.** Fixed girdle: **2 of 34**, the same two as before; 10 more than 20 mm off. Moving girdle: **3 of 34** (was 4): the lower infraspinatus at 75°, and the middle and lower subscapularis at the start of flexion; 13 more than 20 mm off (was 11).
- **The middle subscapularis's corner is gone.** With the girdle moving it runs 0.58–1.33 (it reached 0.37). `shoulder_fibre_lengths_with_the_moving_girdle` no longer names an exception.

### 2.4 Infraspinatus: transferred, not used

- **Where it lands.** The registered footprint lies over the posterosuperior margin of the head. Its centre is 18.4 mm from the head's centre (the head's radius is 22.9 mm). Its lateral edge stops 13 mm short of the greater tubercle's lateral edge, which the atlas surface's contact reaches.
- **Why it cannot be used.** The upper part's band then lies so close to its origin that its path at the side is shorter than its fibres at `ward2006cuff`'s measured 1.178 of optimal. The build stops: "tendon slack length must be positive and finite, but is −0.00048".
- **Which is right is not settled.** This donor's infraspinatus footprint is also short by R21b's measure (18.4 mm against 29–33 mm). It may record only part of the insertion, or the atlas tendon may reach too far (judgement).
- **So the infraspinatus parts keep the atlas tendon's far end.** The patch is committed for the owner's decision (section 5).

### 2.5 Strength (the fixed girdle moves too)

| Comparison | Round 3 after the cleanup pass | Now | Test band |
|---|---|---|---|
| Holzbaur, fixed girdle: abduction / adduction | 0.53 / 1.03 | 0.52 / **1.20** | 0.4–0.6 / 0.8–1.1: **adduction fails** |
| Holzbaur, moving girdle: abduction / adduction | 0.94 / 1.14 | **0.59 / 1.23** | 0.7–0.95 / 0.9–1.15: **both fail** |
| Hughes, moving girdle, mean of 16 | 1.26 | **1.12** | window re-pinned, 1.0–1.25 |
| Hughes, abduction at 30 / 60 / 90° | up to 1.91 at 90° | 0.95 / 0.97 / 1.22 | — |
| Hughes, adduction at 30 / 60 / 90° | — | 1.61 / 1.28 / 1.10 | — |
| Hughes, internal rotation at 15 / 90°; external at 15 / 90° | 0.56 at 90° | 0.92 / 0.61; 1.76 / 1.25 | — |

**What moved the numbers:**

- **Adduction** grows because the subscapularis now adducts at 60° with the measured leverage, and it is a large muscle (×3.55 its atlas volume, round 3).
- **Abduction with the girdle moving** falls because the lower serratus's 778 N came from its artificially short fibre. At its measured cross-section it gives 296 N.

**What the two studies say:**

- Against `hughes1999`'s young men the moving girdle is now near the measurement in abduction (0.95–1.22).
- Holzbaur's five men were the strongest abductors of every sample read (round 2).

The two Holzbaur tests compare with a measurement and are left failing, not loosened. The Hughes mean is a window on the model's own value, and it moved towards the measurement, so it is re-pinned.

## 3. The 0.20 posterior tilt

- **Labelled interim.** The `[girdle.rhythm]` comment and the rhythm's provenance now say "interim (owner, 2026-11-19)". The provenance had still described the composite's 0.10.
- **The rest posture, re-checked.** It is unchanged, because the girdle code is not touched:

  | Angle | Model at rest (°) | Measured (SD) | z |
  |---|---|---|---|
  | scapular protraction | 22.9 | 28.7 (7.0) | −0.83 |
  | upward rotation | 9.4 | 9.9 (5.4) | −0.09 |
  | posterior tilt | −12.8 | −8.3 (5.7) | −0.79 |
  | clavicle retraction | 15.1 | 22.6 (5.2) | −1.44 |
  | clavicle elevation | 9.7 | 6.9 (3.9) | +0.72 |

- **The tilt and the sliding points.** From rest to 150° the tilt goes from −14.0° to +15.0°; the composite's 0.10 would give 15° in place of 29°. AI stays 1.6–17.8 mm and TS 6.4–8.0 mm off the gliding surface.
- **The joint fit.** The rest posture and the rhythm can be fitted together only with a rhythm that solves the scapula's two angles per pose to hold AI and TS on the surface (Seth's constraint). That is not built. Until then the 0.20 also sets the lower serratus's excursion (section 1.3).

## 4. The default

`Girdle::Fixed` stays the default.

**What is better with the girdle moving:**

- the lower serratus's operating length and passive energy;
- the middle subscapularis's range;
- supraspinatus (0.42–1.47);
- the subscapularis's abduction signs;
- the Hughes mean, 1.12.

**What still blocks `Girdle::Rhythm`:**

1. **Ackland signs.** 3 of 34 wrong with the girdle moving, against 2 with it fixed. The middle subscapularis's flexion sign is new.
2. **Strength against Holzbaur's men.** Abduction 0.59 and adduction 1.23 with the girdle moving, and adduction 1.20 with it fixed. Both tests fail as model disagreements.
3. **The rest posture is a fit** (clavicle retraction −1.44 SD), and the 0.20 tilt is interim.
4. **The upper and middle serratus** sit at 0.73 and 0.95 of optimal at the side, against 0.89 and 1.09 measured.
5. **The capsule's sheet factor** (5.02) is a calibration (owner-accepted).
6. **The tissue arm's scapula is not a body.** Flipping the default moves every shoulder number the chapters and labs quote.

## 5. For the owner

1. **The upper and middle serratus's origins.** Move them to Klein Breteler's attachments too, by the same landmark map? Their atlas paths are 1.6 and 2.4 cm shorter than her muscles.
2. **The infraspinatus footprint.** Options:
   - leave the atlas tendon end (now);
   - use the patch's shape but centre it on the atlas tendon end;
   - wait for a second open infraspinatus footprint.
   Also: which mean to scale it to, given that `gabardo2024` measures only subscapularis.
3. **Holzbaur's shoulder strength.** It now fails in adduction with either girdle, and in abduction with the girdle moving, while Hughes's men agree better. Is a study-by-study view (as in the strength refit) the right check for the shoulder?
4. **The subscapularis's head sphere.** The middle and lower lines pass up to 11.5 mm inside the humerus at some poses. A wrap on the lesser tubercle's shaft, as the front deltoid has, would be the next step.

## 6. Tests and checks

**New tests:**

- `the_lower_serratus_works_where_klein_breteler_measured_it`
- `the_subscapularis_parts_insert_across_the_measured_footprint`

**Changed tests:**

- `GIRDLE_WRONG_WAY`: 4 → 3 entries.
- `GIRDLE_FAR`: 11 → 13.
- `shoulder_fibre_lengths_with_the_moving_girdle`: no exception.
- The Hughes window: re-pinned to 1.0–1.25, a window on the model's value, which moved towards the measurement.
- The whole-arm quoted numbers (regression values the chapter quotes), all re-measured:

  | Run | Stray | End | Fibre work | Gained | Tendons | Activations: infraspinatus superior / middle deltoid / front deltoid |
  |---|---|---|---|---|---|---|
  | Grasp, rigid | 0.37° (0.38) | 0.01° | 9.67 J (9.50) | 8.81 J (8.63) | — | 0.48 / 0.50 / 0.60 |
  | Grasp, stretching | 0.32° (0.26) | 0.03° | 10.23 J (10.05) | 9.36 J (9.18) | 0.41 J | 0.47 / 0.50 / 0.60 |
  | Welded, rigid | 0.34° (0.30) | 0.01° | 9.74 J (9.57) | 8.87 J (8.70) | — | 0.48 / 0.50 / 0.60 |
  | Welded, stretching | 0.37° (0.34) | 0.03° | 10.34 J (10.16) | 9.47 J (9.29) | 0.45 J | 0.47 / 0.50 / 0.60 |

  Earlier values are in brackets.

**`atlas_shoulder.rs`:** 21 passed, 3 failed:

- `shoulder_fibre_lengths_over_the_ranges_of_motion` (supraspinatus 0.38, known);
- `shoulder_strength_compared_with_each_man_of_holzbaur_2007` (adduction 1.20, new);
- `girdle_shoulder_strength_compared_with_holzbaur_2007` (abduction 0.59, new).

**Bit-exactness.** Not bit-exact, by design. The girdle muscles change only with `Girdle::Rhythm`. The subscapularis change moves the fixed-girdle arm as well, as round 3's parts did. `tissue.json` was rebuilt and is unchanged.

**Workspace (measure profile):** 1,285 passed, 13 failed.

- The base's 8: three wrist tests, supraspinatus fixed, palmaris longus, the triceps body, the held ECRB tendon and the weight-curl lab's framing.
- This round's 2 Holzbaur model disagreements.
- 3 chapter-quote tests that wait for the book pass:
  - `joint_levers_steps_read_as_the_chapter_says`: the superior subscapularis reads 3.109 mm, the chapter 10.65;
  - `fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold`;
  - `fit_to_person_steps_read_as_the_chapter_says`: shoulder ratios 0.43–0.70, the chapter 0.44–0.71 (after merging the base at ee5edd33, whose labs run at 0.96 activation). After that merge `atlas_shoulder.rs` gives the same 21 passed and 3 failed, and the welded whole-arm runs pass.

**Other checks:**

- clippy is clean;
- `arm_builder --check` passes;
- `sources.py check` passes;
- `./book/build.sh` built;
- labcheck: 109 laboratories, 0 failed.

## Sources

**Registry ids used:** `kleinbreteler1996`, `veeger2024-4tu`, `vanbeesel2025`, `gabardo2024`, `curtis2006`, `mochizuki2008`, `dugas2002`, `ward2006cuff`, `webb2018`, `ruggiero2016`, `ackland2008`, `holzbaur2007mom`, `hughes1999`, `chadwick2014`, `seth2019`.

**New sources** (not in the registry):

| Proposed id | Citation | DOI | Licence | Read |
|---|---|---|---|---|
| `vanbeesel2025-zenodo` | van Beesel J, Melillo S, Vereecke E (2025). 3D Reconstruction of Shoulder Muscles in Hominoid Primates: Correlating Scapular Attachment Areas with Muscle Volume [data set]. Zenodo. | 10.5281/zenodo.14063538 | CC BY 4.0 | full for the files used (specimen 36's humerus copies and the subscapularis and infraspinatus patches) |
