# Tissue round 12: the triceps, from research R14a and R14a2

Round of 2026-11-17. It builds R14a's four recommendations (`r14a-triceps.md`, section 5) behind options, with the medial head's fibre length from R14a2 (`r14a2-triceps-fibre-scaling.md`: 85 mm, range 70–100, replacing R14a's 75 mm), and the owner's ruling of the same day: every triceps part is anchored only over its anatomical attachments and slides everywhere else, and a step that cannot follow the anatomy is reported as a failure, not replaced by a non-anatomical bond.

**Marks.** *(constructed)* marks a choice made here without a source. *(our arithmetic)* marks a number computed here. Runs are on 8 mm cubes in the `measure` profile with 8 threads. The machine's load average was 110–210 on 24 threads throughout (other agents' runs), so wall times are not comparable with earlier rounds; iteration counts are.

## Summary

| Variant (changes) | 2 kg curl: peak, end off, largest stray | Newton iterations (a solve) | into bone, into a paired muscle | folds (near the origins) | relaxed triceps at the end: long / lateral / medial / articularis (line muscles 18 / 44 / 19 / 7 N) |
|---|---|---|---|---|---|
| committed, rerun | 110.1°, 0.09°, 1.82° | 5,357 (10.0) | 0.40, 0.39 mm | 430 (256) | 25.6 / 145.3 / 12.4 N (line 8.8) / — |
| `medial-85` (1) | 110.1°, 0.10°, 1.84° | 5,585 (10.3) | 0.40, 0.40 mm | 458 (260) | 26.9 / 147.5 / 22.3 / — |
| `medial-85-origins` (1, 2) | 110.4°, 0.26°, 2.46° | 8,562 (13.6) | 0.39, 0.40 mm | 470 (240) | 24.3 / 38.0 / **335.9** / — |
| `medial-85-origins-sheets` (1–3) | 110.7°, 0.38°, 3.66° | 8,547 (12.9) | 0.39, 0.38 mm | 602 (265) | **355.2** / 36.4 / **355.4** / — |
| `r14a` (1–4) | 110.5°, 0.35°, 2.82° | 15,642 (22.4) | 0.40, 0.39 mm | 533 (289) | 33.0 / 136.7 / 85.5 / **87.3** |

Every variant met the curl's claim, but only change 1 met it as well as the committed model.

1. **Change 1, the medial head at 85 mm (R14a2; sensitivity at 70 and 100 mm), is recommended.** The line model's medial head gets a 25 mm tendon in place of 3.8 mm (issue I10) and 1.34 times the cross-section. Elbow extension rises by 1.6–2.3 N·m at every angle of Frey-Law 2012: within 0.27–1.11 SDs of the 30 men, against 0.41–1.28. Against Holzbaur 2007's five men the model holds 0.665 of their extension moment (0.626). Flexion and the known failing test (flexion at 15°, 2.02 SDs low) are unchanged. In the tissue curl nothing moves beyond the run-to-run noise: stray 1.84° against 1.82°, +4 % iterations.
2. **Change 2, each head bound only over its anatomical origin, fails for the medial head.** The lateral head, bound only above the radial groove, now follows its line muscle: alone and relaxed it pulls 0.82–0.88 of it, against 2.8–3.1 times before. The medial head, bound down to 2.5 cm above the trochlea as Gray describes, pulls 256–336 N relaxed at 90–110° against its line muscle's 17–22 N, as in rounds 9 and 10. R14a's pass mark (about twice the line muscle) fails by a factor of 7 to 8. The cause is the fibre model: one optimal length per body, fibres from origin to insertion. The anatomy's distal fibres end on the deep lamina and the aponeurosis, or are the articularis's own 50 mm fibres; the model cannot draw them on the atlas body (round 10's internal tendons failed the same way).
3. **Change 3, ties along the shared sheets, fails on the geometry.** The atlas shapes, made free of overlap, lie within the contact reach of each other over a patch that depends on the relaxation, not on the sheets. With the bands, the superficial aponeurosis finds no contact at all between 25 and 115 mm; with the articularis, both sheets shrink to one or two vertices. Where the intramuscular tendon does tie, it carries the medial head's failure into the long head (355 N relaxed).
4. **Change 4, the articularis cubiti as its own body**, is anchored on the humerus above the fossa (191 mm²) and on the top of the olecranon (340 mm²). Carving it out of the medial head removes much of change 2's failure: alone and relaxed, the medial head pulls 55 / 85 N at 90 / 110° (256 / 336 without it). The articularis itself pulls 15 / 35 N against its line muscle's 6 / 8 N, and 87 N at the end of the curl. Its loose ties to the posterior capsule are **not built** (no capsule body exists), and the curl costs 2.8 times the iterations. Neither change 2 nor change 4 passes R14a's mark.

**Nothing committed changes.** `cargo run -p arm_builder -- --check` passes: `arm.json`, `tissue.json` and their reports are the same byte for byte. Every change is a *variant*, built from the two specifications by `cargo run -p arm_builder -- --variants` (into the git-ignored `models/arm/variants/<name>/`) and selected in a measurement with `KENOMA_VARIANT=<name>`.

## 1. What was built

- **Variants** (`models/arm/variants.toml`, `crates/arm_builder/src/variants.rs`). A variant replaces fibre entries of `spec.toml` and turns on options of `tissue-spec.toml`. It is built with the builder's own code, so the line model's tendon slack length and peak force are recomputed exactly as for the committed model. `KENOMA_VARIANTS=a,b` builds only those. The tests read a variant through `crates/biomech_arm/tests/common/variant.rs` (`tissue_lift.rs`, `tissue_muscles.rs`, and `scaled_atlas`, which the strength tests of `atlas_arm.rs` use). Unset, they read the committed files.
- **Origin bands** (option `triceps_origins`; `crates/arm_builder/src/tissue/triceps.rs`). The radial groove is constructed as a straight line on the unrolled back of the humerus, from its medial border 171 mm to its lateral border 109 mm above the lateral epicondyle (`carlan2007`'s limits of the nerve's contact with bone; the direction from `gray1918` p. 591 and `gerwin1996`). A strip 5 mm either side is bound to neither head. The lateral head is bound only above the strip. The medial head is bound only below it, from 29.5 mm above the epicondyles' middle (2.5 cm above the trochlea, `gray1918` p. 444), less the pre-tricipital space over the medial condyle (35.5–50.5 mm above the olecranon tip on the medial third of the shaft; `akamatsu2020`). For these two heads the bands replace the rule that cut the origin at the line muscle's fibre span (which kept 0.40 of the medial head's contact).
- **Sheets** (option `triceps_sheets`). The definition gains optional `ties` (`TissueTieDefinition`). `TissueArm::build` turns each into a `BodyTie`, the tie anchors of `biomech::tissue::tie` that already join the short head of biceps to the long head; tied nodes take no part in contact. The builder ties the medial head into the long head along the intramuscular tendon (25–150 mm above the olecranon tip; `yamamoto2025`, `wahlers2026`) and into the lateral head along the superficial aponeurosis (25–115 mm). It ties only where the two shapes, as written, lie within the contact reach (2 mm) of each other. Below 25 mm the cleavage plane of `barco2017` and `madsen2006` leaves them apart. Elsewhere the heads slide, kept apart by contact as before.
- **Articularis cubiti** (option `articularis`). A slab 50 × 38 × 6 mm (`benes2024`) is laid on the hindmost bone above the olecranon tip, from 5 mm below the tip's level up the humerus's axis. It is carved out of the medial head's deep surface (the medial head's vertices over its outline are moved back by its thickness plus 1 mm, the move fading over 20 mm of depth and 4 mm beyond the outline), and made free of overlap with the others by the builder's usual relaxation. It is bound to the humerus over the top rows of its deep face and to the ulna where it lies on it. It gets a line muscle: 50 mm fibres (derived, R14a section 3), no pennation, its fibres optimal at 70°, peak force from its volume at 50.8 N/cm². The medial head keeps the force of the volume left to it (in the variant's `arm.json`, times 0.928, or 0.970 with the origin bands).
- **Measurements.** `tests/triceps_variants.rs` (ignored) prints the triceps' line parameters, normalised fibre lengths over 0–145° and the elbow's strength against Frey-Law 2012 and Holzbaur 2007 for the variant named.

No `TISSUE_PATH` option was added: these change the model, not the solver, so they are variants of the model's files rather than solver toggles. Every option is off unless a variant names it, and with none on the results are unchanged: the committed files are reproduced exactly, and the code paths they add are empty loops on the committed definition.

## 2. Change 1: the medial head's fibre length

R14a2's 85 mm replaces R14a's 75 mm; the variants are `medial-85`, with `medial-70` and `medial-100` for the sensitivity. The line model (`arm.json`) at fixed volume (64.1 cm³ of the atlas surface):

| Variant | Optimal fibre length | Tendon slack | Peak force | PCSA ratio to committed |
|---|---|---|---|---|
| committed | 114.0 mm | 3.8 mm | 285.8 N | 1.00 |
| medial-100 | 100.0 mm | 14.0 mm | 325.9 N | 1.14 |
| **medial-85** | **85.0 mm** | **25.0 mm** | **383.4 N** | **1.34** |
| medial-70 | 70.0 mm | 36.1 mm | 465.5 N | 1.63 |

The 3.8 mm tendon of issue I10 becomes 25 mm, above I10's 20 mm mark.

**Normalised fibre length over the elbow's range** (tendon at slack length, shoulder and forearm at zero; `triceps_variants.rs`):

| Elbow | long | lateral | medial 114 | medial 100 | **medial 85** | medial 70 |
|---|---|---|---|---|---|---|
| 0° | 0.722 | 0.709 | 0.723 | 0.719 | 0.713 | 0.706 |
| 60° | 0.887 | 0.952 | 0.886 | 0.905 | 0.932 | 0.971 |
| 90° | 0.970 | 1.074 | 0.967 | 0.998 | 1.042 | 1.105 |
| 110° | 1.026 | 1.156 | 1.022 | 1.060 | 1.116 | 1.194 |
| 145° | 1.123 | 1.299 | 1.118 | 1.170 | 1.244 | 1.351 |

At 85 mm the medial head works over 0.71–1.24 of optimal, between the long and the lateral heads; at 114 mm it copied the long head's range.

**Elbow strength against Frey-Law 2012** (30 men, the model scaled to 1.801 m and 81.5 kg; extension, N·m, and the difference in SDs):

| Elbow | measured mean (SD) | committed | medial-100 | **medial-85** | medial-70 |
|---|---|---|---|---|---|
| 15° | 40.2 (11.3) | 35.6 (−0.41) | 36.3 (−0.35) | 37.2 (−0.27) | 38.4 (−0.16) |
| 40° | 50.5 (14.7) | 35.1 (−1.05) | 35.9 (−0.99) | 37.0 (−0.92) | 38.7 (−0.80) |
| 65° | 52.8 (13.6) | 35.4 (−1.28) | 36.3 (−1.21) | 37.7 (−1.11) | 39.7 (−0.97) |
| 90° | 50.7 (11.6) | 38.3 (−1.07) | 39.2 (−0.99) | 40.6 (−0.87) | 42.4 (−0.71) |
| 110° | 45.4 (10.8) | 39.4 (−0.56) | 40.3 (−0.48) | 41.4 (−0.37) | 42.5 (−0.26) |

Flexion is unchanged at every angle; **flexion at 15° stays 2.02 SDs below the mean** (the known failure of `elbow_strength_compared_with_frey_law_2012`, which this change cannot touch). Against the five men of Holzbaur 2007 at 90° the model holds 0.626 of their extension moment committed, 0.642 / **0.665** / 0.696 at 100 / 85 / 70 mm (flexion 0.889 throughout). `elbow_strength_compared_with_each_man_of_holzbaur_2007` holds extension to 0.45–0.70, the known shortfall; all three variants stay inside it.

**The tissue body, alone and relaxed** (`measure_the_passive_elbow_moment_of_every_muscle`, 8 mm cubes, committed origin): the body's pull beside its line muscle.

| Elbow | committed body / line | medial-85 body / line |
|---|---|---|
| 11.9° | 5.1 / 5.4 N | 6.8 / 7.2 N |
| 50° | 8.4 / 7.0 N | 12.2 / 10.4 N |
| 90° | 12.8 / 9.7 N | 20.8 / 16.6 N |
| 110° | 15.8 / 11.6 N | 26.8 / 21.8 N |

The body follows its line muscle as before (1.2–1.3 of it at 90–110°): the shorter fibres stretch further relative to their optimum, so both pull more.

**The 2 kg curl** (`medial-85` against the committed model rerun this round): met in both; largest stray 1.84° against 1.82°; end 0.10° off against 0.09°; 0.40 mm into bone and 0.40 against 0.39 mm into a paired muscle; 5,585 Newton iterations against 5,357 (10.3 against 10.0 a solve, +4 %). The relaxed medial head pulled 22.3 N at the end (its line muscle 18.6 N), against 12.4 N (8.8 N). Folds (I44's count, 30° → 60°): 458 against 430 (medial head 37 against 47, long head 54 against 42), 260 against 256 near the origins. Its fibres' active stress at the end, mean / 95th percentile / largest: 6.2 / 12.2 / 16.9 kPa against 4.8 / 9.9 / 12.2 kPa (relaxed; σ₀ 749 against 559 kPa). The committed run reproduces tissue round 10's step 1 (stray 1.82°, folds 430 and 256).

**Change 1 is recommended.** It does what R14a2 asks of the line model, moves extension strength toward the measurements by 1.6–2.3 N·m, removes issue I10's near-rigid tendon, and leaves the curl as it was.

## 3. Change 2: each head bound only over its origin

### Anchored and sliding areas, per body

The owner asked for a map of every triceps part's anchored and sliding areas. Areas are of the atlas surfaces' vertices (a third of each triangle's area to each corner), in the atlas pose, from the variants' `tissue-report.md`.

| Body | Anchored | Area | Where | Source | Sliding (lies on bone or muscle, not bound) |
|---|---|---|---|---|---|
| long head | origin | 5.6 cm² | infraglenoid tubercle of the scapula (its whole contact) | atlas contact; `nasu2019` (R10b) | everything else; the shoulder is held, so it never moves against the scapula |
| long head | insertion | 254 mm² | olecranon, 7.5–14.8 mm from the tip along the ulna, 19.4 mm across | `wegmann2022` (no binding over the capsule's 7.4 mm) | the rest of its 484 mm² contact with the ulna |
| lateral head | origin (committed) | 32.2 cm² | the back of the humerus wherever it lies within 2 mm, less the part nearer the insertion than its fibres are long (0.97 of its contact) | the builder's fibre-span rule, not anatomy | 1.0 cm² |
| lateral head | origin (`triceps_origins`) | **17.2 cm²** | the back of the shaft above the radial groove | `gray1918` pp. 211–212, 444; groove `carlan2007` | 6.7 cm² on the nerve's strip, 9.3 cm² below the groove (where it lies on the medial head and the septum), of 33.2 cm² in contact |
| lateral head | insertion | 161 mm² | olecranon, 7.8–14.2 mm from the tip, 8.8 mm across | `wegmann2022` | 65 mm² of its contact with the ulna |
| medial head | origin (committed) | 23.5 cm² | the back of the humerus, cut at the fibre span (0.40 of its contact) | the builder's fibre-span rule, not anatomy | 35 cm², including most of the shaft's lower third |
| medial head | origin (`triceps_origins`) | **29.7 cm²** | the back of the shaft below the radial groove, from 29.5 mm above the epicondyles | `gray1918` p. 444; `carlan2007`; `akamatsu2020` | 6.6 cm² on the nerve's strip, 5.2 cm² above the groove, 14.3 cm² over the last 2.5 cm, the olecranon fossa and the capsule, 2.2 cm² over the medial condyle's space; of 58.0 cm² |
| medial head | insertion | 677 mm² | olecranon, 7.6–21.1 mm from the tip, 23.1 mm across (its deep muscular insertion and the medial edge of the common tendon) | `wegmann2022`, `kamineni2024` | 143 mm² of its contact with the ulna |
| medial head | to the long head (`triceps_sheets`) | 9.7 cm² (26 vertices) | where the two lie together 33–130 mm above the olecranon tip (window 25–150 mm) | `yamamoto2025`, `wahlers2026`, `barco2017` | every other face against the long head |
| medial head | to the lateral head (`triceps_sheets`) | 6.8 cm² (11 vertices) | 41–73 mm above the tip (window 25–115 mm) | `yamamoto2025`, `wahlers2026` | every other face against the lateral head |
| articularis cubiti (`articularis`) | origin | 191 mm² (22 vertices; stated 138) | the top rows of its deep face, on the back of the humerus 40–45 mm above the olecranon tip, above the fossa | `benes2024` (place); area `wegmann2022`, as the brief states (no origin area is measured) | its deep face over the fossa and the capsule, 1.8 cm² of humerus contact |
| articularis cubiti | insertion | 340 mm² | the top of the olecranon, where the slab lies on the ulna | `benes2024` (mainly the superior olecranon) | — |
| articularis cubiti | to the capsule | **not built** | — | `benes2024`, `tubbs2006subanc` | **failure**: the tissue model has no capsule body (see section 5) |

The upper ends of the lateral head's and the medial head's origins are the atlas's contact (`gray1918`: up to the teres minor and the teres major insertions). The septal origins of both heads (`gray1918`: the lateral and the whole medial intermuscular septum) are not built: the septa of round 9 are not in the committed model (tissue round 10, section 3).

### What it does

**The anatomical origins fail R14a's pass mark.** R14a set it beforehand: the relaxed medial head should pull no more than about twice its line muscle at 90–110°. Alone and relaxed on 8 mm cubes (`measure_the_passive_elbow_moment_of_every_muscle`):

| Elbow | medial head: committed | origins (114 mm) | medial-85-origins | line muscle (114 / 85 mm) | lateral head: committed | with origins | line |
|---|---|---|---|---|---|---|---|
| 11.9° | 5.1 N | 4.9 N | 6.3 N | 5.4 / 7.2 N | 8.6 N | 8.7 N | 13.7 N |
| 50° | 8.4 N | 121.8 N | 108.7 N | 7.0 / 10.4 N | 41.6 N | 17.9 N | 20.6 N |
| 90° | 12.8 N | **216.2 N** | **255.5 N** | 9.7 / 16.6 N | 97.7 N | 30.5 N | 34.6 N |
| 110° | 15.8 N | **271.0 N** | **335.7 N** | 11.6 / 21.8 N | 145.8 N | 39.0 N | 47.3 N |

- **The lateral head improves.** Bound only above the groove, it pulls 0.82–0.88 of its line muscle at 90–110°. Committed, it pulled 2.8–3.1 times its line muscle: the fibre-span rule bound it below the groove too.
- **The medial head fails, as in rounds 9 and 10** (217 and 256 N there): 15–22 times its line muscle. Bound down to 2.5 cm above the trochlea, its distal fibres run a few centimetres from the bone to the olecranon across the joint. Its median fibre path through the body falls from 106 to 68 mm. With one optimal length per body, such fibres stretch far past their optimum as the elbow bends. 85 mm fibres make it worse (256 against 216 N at 90°), because the same stretch is a larger fraction of a shorter optimum.
- **What the anatomy says those fibres do** (R13a section 3; R14a section 2.2): the distal fibres end on the deep lamina, on the medial aponeurosis, or (the deepest) on the olecranon as the articularis cubiti, with fibres about 50 mm long. None of them crosses from the shaft to the olecranon as a fibre 85 mm long. The model cannot draw such fibres on the atlas body: round 10's internal tendons for the triceps failed in the same way (531 N), and with one optimal length per body it has no per-region resting length that these fibres could take. **This step therefore fails**, as the owner's ruling requires it to be reported; no non-anatomical bond was put in its place.

**The 2 kg curl, `medial-85-origins` (changes 1 and 2):** met, but worse than change 1 alone in every measure. It peaks at 110.4° and ends 0.26° off (0.10°). Largest stray 2.46° (1.84°). 0.39 mm into bone, 0.40 mm into a paired muscle. 8,562 Newton iterations (13.6 a solve) against 5,585 (+53 %). Folds 470, 240 near the origins (458, 260): medial head 84 (37), lateral head 30 (98). At the end the relaxed medial head pulled **335.9 N** against its line muscle's 18.6 N; the lateral head 38.0 N against 44.1 N (147.5 N committed). The flexors worked harder to carry it: biceps long head 0.557 activation at the end (0.493), brachialis 0.561 (0.494). The fibres delivered 17.0 J against 14.7 J, 5.8 J of it into passive structures. Medial-head stress at the end, active fibres 3.0 / 8.0 / 14.5 kPa, tendon nominal mean / 95th percentile / largest 1,151 / 10,259 / 59,405 kPa, pressure 5th–95th percentile −1,088 / 1,169 kPa (committed: no tendon stress, −81 / 311 kPa).

## 4. Change 3: the heads tied through their shared sheets

The ties are built on the shapes as written. On the committed shapes (variant `sheets`) the medial head lies within 2 mm of the long head over 9.7 cm² (26 vertices, 33–130 mm above the olecranon tip) and of the lateral head over 6.8 cm² (11 vertices, 41–73 mm). Built with the origin bands, the builder's overlap relaxation gives slightly different shapes. There the intramuscular tendon holds 11.7 cm² (40 vertices, 30–130 mm), and the superficial aponeurosis **is not built: the medial head lies nowhere within 2 mm of the lateral head between 25 and 115 mm.** With the articularis carved out as well (variant `r14a`), the ties shrink to 1.5 and 1.4 cm² (one and two vertices). So the atlas's shapes do not carry the sheets where the anatomy has them: the bonded area depends on how the overlap relaxation happens to leave the gap between two surfaces, not on the sheets' measured extent. This is a failure of the geometry, reported as such. Bridging the gap with ties across it would be a bond the anatomy does not have, and was not done.

**The 2 kg curl, `medial-85-origins-sheets` (changes 1–3):** met, but worse again. It peaks at 110.7° and ends 0.38° off, still turning at 0.048 rad/s. Largest stray 3.66°. 8,547 iterations (12.9 a solve). Folds 602 (265 near the origins): long head 103, medial head 101. The tie passes the medial head's pull to the long head. At the end the relaxed long head pulled **355.2 N** (its line muscle 18.0 N) and the medial head 355.4 N (18.7 N). The fibres delivered 22.3 J, 11.1 J of it into passive structures. Long-head tendon stress at the end: mean 1,984 kPa, largest 608 MPa at a single cube. Tying the heads moves the medial head's failure into the long head rather than relieving it.

## 5. Change 4: the articularis cubiti

**Construction** (`models/arm/variants/articularis/tissue-report.md`): the slab encloses 11.40 cm³ in 714 vertices; 71 of its 357 deep-face points, beside the narrow shaft, lie at their row's middle depth. Its origin is 22 vertices, 191 mm², the two top rows of its deep face on the humerus, 40–45 mm above the olecranon tip. That exceeds the stated 138 mm², because one row on a 2.5 mm grid holds 95 mm². Its insertion is 24 vertices, 340 mm², where its lower end lies on the ulna. Carving moved 155 of the medial head's vertices back by up to 7 mm; after the relaxation the medial head encloses 59.5 cm³ (62.2 cm³ with the origin bands), against 64.1 cm³. In the variant's `arm.json` the medial head's peak force is scaled by the volume left (×0.928; ×0.970 in `r14a`). The articularis's line muscle: 115.8 N, 50 mm fibres, no pennation, tendon slack 13.9 mm (its path is 63.9 mm at 70°). It runs straight: the medial head's wrapping cylinder (radius 18 mm) is wider than the olecranon tip lies from the elbow's axis, and the first build failed on it. At rest in the atlas pose its fibres sit at 0.655 of optimal.

**Two places where it does not follow the anatomy (failures, as the owner's ruling asks):**

- **No ties to the posterior capsule.** Benes 2024 describes winding connective bands to the capsule, attached just below the posterior fat pad. The tissue model has no capsule body, so there is nothing to tie to. Tubbs 2006 found that pulling the layer compressed the capsule rather than retracting it, so in these motions such a tie would carry little tension; that does not make the omission anatomical.
- **Its insertion overlaps the medial head's.** The medial head's measured footprint (7.6–21.1 mm from the olecranon tip, 677 mm²; `wegmann2022`) and the articularis's insertion both lie on the top of the olecranon. Both are bound, so the relaxation cannot separate them there: the bodies start 3.62 mm into each other near those ends (0.63 mm in the committed model). Wegmann's 138 mm² deep muscular insertion is, anatomically, where the medial head's deep fibres and the articularis end together. A footprint split between them is not measured.

**Alone and relaxed** (8 mm cubes): the articularis pulls 1.1 / 3.9 / 14.3 / 37.1 N at 11.9 / 50 / 90 / 110° (line muscle 1.5 / 3.1 / 6.0 / 7.9 N). Its body lengthens along its fibres by only 8 mm/rad (its line 15–18 mm/rad) but is stiffer than its line. Without the origin bands the carved medial head pulls 11.1 / 13.4 N at 90 / 110°, about the committed head's 12.8 / 15.8 N. With the bands (variant `r14a`, 85 mm fibres) it pulls 55.1 / 85.1 N, against 255.5 / 335.7 N without the articularis. The lateral head pulls 34.2 / 41.7 N (line 34.6 / 47.3 N).

**The 2 kg curl, `r14a` (changes 1–4):** met. Peak 110.5°, end 0.35° off, still turning at −0.045 rad/s. Largest stray 2.82°. 26 pairs kept apart (20 committed), 0.39 mm the deepest. Iterations 15,642, 22.4 a solve (2.8 times change 1's). Folds 533, 289 near the origins; the medial head's rose to 71 with 18 near its origin. At the end the relaxed triceps pulled 33.0 / 136.7 / 85.5 N (long / lateral / medial) and the articularis 87.3 N, against line muscles of 18.0 / 44.2 / 18.1 / 7.0 N. The lateral head's improvement under the bands is lost here. Its contact with the paired muscles reached 10.8 MPa, and its tendon stress 135 MPa at one cube. Stress at the end, active fibres mean / 95th percentile / largest: medial 4.1 / 11.1 / 15.7 kPa, articularis 2.7 / 5.2 / 6.2 kPa; pressures 5th–95th percentile −584 / 539 kPa (medial) and −176 / 121 kPa (articularis).

## 6. Other findings

- **R14a's lateral head.** R14a2 found R14a's "96 mm at 2.7 µm" for the lateral head a conversion slip; the model uses 89.7 mm (`murray2000` renormalised), as `arm.json` has.
- **The long head.** The model's 134 mm (`holzbaur2005`) is not Murray's 122.5 mm at 2.7 µm (R14a2). Reported, not changed this round.
- **The measurement table.** `reference/measurements/k_multi_triceps_r14a.csv` holds R14a's rows whose sources are registered (`friden2001deltoid`, `langenderfer2004` as quoted, `yamamoto2025`, `barco2017`, `ettema1998`, R14a's 75 mm composite), with a new subject record for `friden2001deltoid`. The rows of `li2016tong`, `carlan2007`, `gerwin1996`, `akamatsu2020`, `piquilloud2011`, `woodley2012`, `sakuma2014`, `saito2016` and `watson2007horse` wait for their sources to be registered (R14a's Sources table; the registry is another agent's this round). Spec entries citing them leave `source` empty and name them in their notes, so `tools/book/sources.py check` passes.
- **Register.** `spec.toml:muscles[triceps_medial].fibres.optimal_fibre_length_m` keeps 0.114, now recorded as unsupported, with R14a's candidates and R14a2's 85 mm; finding `triceps-medial-copied` notes both. The 23 new numbers of `tissue-spec.toml` have entries in `register/tissue.toml`.

## 7. Owner's decisions

1. **Adopt the medial head's 85 mm** (variant `medial-85`) into `spec.toml`, with R14a2's range 70–100 mm as its stated uncertainty? It needs `arm.json`, the build report, the register's value, five book sentences (`book-pass-numbers.md`) and I10's status changed together. Nothing else in the committed model moves.
2. **The anatomical origin of the medial head cannot be built with one fibre length per body.** The choices R13a and R14a name are all outside this round: per-region fibre fields with their own resting lengths onto a deep lamina; the three heads as one body around a shared tendon (R14a's 3b); or a medial head whose distal part is all articularis (change 4 goes some way: 85 N rather than 336 N). Which to pursue is the owner's call. Until then the committed fibre-span rule stays. It is not anatomical: it binds the lateral head below the groove too, which makes that head pull 3 times its line muscle.
3. **The sheets need surfaces that touch where the sheets are.** On the atlas shapes, made free of overlap, the ties cover 1–12 cm² by accident of the relaxation. R13c 6.4's gap-free surfaces, which P10 also needed, are the prerequisite.
4. **The articularis needs a capsule to tie to** and a measured split of the deep olecranon footprint between it and the medial head. Its origin area (138 mm², here 191 mm²) is not measured either.
5. **The long head's 134 mm** (holzbaur2005, against Murray's 122.5 mm at 2.7 µm; R14a2) is reported and not changed.

## Sources

No source was added to the registry. New ids used in notes (proposed by R13a and R14a, not yet registered): `carlan2007`, `gerwin1996`, `akamatsu2020`, `benes2024`, `kawakami1993`, `tubbs2006subanc`, `xia2026`, `woodley2012`, `li2016tong`; citations in `r14a-triceps.md` (Sources) and `r13a-distal-attachments.md`. R14a2's own sources (`son2024`, `akima2020`) are cited only through R14a2.
