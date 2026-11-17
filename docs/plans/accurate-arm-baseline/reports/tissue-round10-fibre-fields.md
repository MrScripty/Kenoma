# Tissue round 10: fibre fields from data, then the re-binding and the septa on top

Round of 2026-11-17, approved by the owner. It builds R10b's stage 4 (`r10b-muscle-geometry.md`, the staged table): fibres that leave each broad origin and end on the muscle's internal tendon, from measurements, with the line-based field kept where nothing better is supported. On top of it, the round redoes round 9's re-binding (I44, I45) and the septa (I43), kept on branch `tissue-round9-bindings`, and checks the 2 kg curl after each step.

**Marks.** *(constructed)* marks a choice made here without a source. *(our arithmetic)* marks a number computed here. Every run below is on 8 mm cubes, in the `measure` profile with 8 threads, from the overlap-free start of round 9 (I46). Logs are in the session's scratch directory; the numbers quoted are copied from them.

## Summary

| Step | What | 2 kg curl: peak, end, largest stray, into bone, between paired muscles | I44 folds (all, near the origin) | Kept? |
|---|---|---|---|---|
| Baseline (`ec145f38`, rerun) | fibres from origin to insertion | 110.1°, 0.05° off, 1.62°, 0.39 mm, 0.40 mm | 469, 299 | — |
| 1 | fibres onto internal tendons (biceps, brachialis, brachioradialis, ECRL) | 110.1°, 0.09° off, 1.82°, 0.40 mm, 0.39 mm | 430, 256 | yes, committed (`6f96c8d5`) |
| 1, variant | the same with each fibre's own path as its resting length | 110.1°, 0.14° off, 2.00°, 0.40 mm, 0.48 mm | 478, 278 | no: a setting, off |
| 1, variant | internal tendons also in the three heads of triceps | peaks at 81.8°, ends 28.4° short | — | no: left out of the spec |
| 2 | round 9's re-binding on the new fields | overshoots to 112.5°, ends 2.5° off, 4.22°, 0.40 mm, 0.73 mm | 678, 434 | no: branch `tissue-round10-rebinding` |
| 2, partial | the same without the capsule-level origins of brachialis and the medial head | 110.8°, 0.50° off, 2.29°, 0.49 mm, 0.82 mm | 549, 335 | no: branch `tissue-round10-rebinding-partial` |
| 3 | the septa on top of step 2, partial | peaks at 37.9°, ends 72.1° short | — (never bent past 38°) | no: branch `tissue-round10-septa` |

Only step 1 is kept. Its stray rose 0.2° and its end 0.04°; its folds fell by 39, most of them in brachioradialis (92 to 70) and ECRL (79 to 64), and its contact between muscles eased (0.40 to 0.39 mm). The owner may judge that trade differently. Steps 2 and 3 failed as in round 9, for the same reason: the newly bound distal origins of the medial head of triceps (and, with the septa, the septal origin down to the epicondyle) give fibres a few centimetres long that cross the joint, and neither field, the old one nor this round's, can lay them anywhere else. The curls of steps 2 and 3 ran while the machine's load average was 80 to 100 on 24 threads (other agents' runs), so their wall times (2.3 to 3.2 h) are not comparable with step 1's (15 min).

## 1. Fibre fields from data

### What was built

- **`biomech::tissue::internal_tendon`** (new). The internal tendon's cubes are chosen from the body's field from origin to insertion: belly cubes within a measured reach of the insertion end, measured along the body, in a band through the middle of each cross-section (`Core`, a measured width) or the outer layer away from a bone (`AwayFrom`, 1.5 cubes deep). A cube touching the origin is never chosen. The fibre field is then solved again, 0 on the origin and the tendon of origin, 1 on the insertion, the tendon of insertion and the internal tendon: its field lines are the belly's fibre paths, each from where the belly begins to the first tendon it meets.
- **`FibreField::solve_along`** (new). The field may conduct `k` times more along the muscle than across it (`D = I + (k − 1) a aᵀ`), with the fibres along the flux. Isotropic Laplacian fibres between a broad origin and an aponeurosis facing it cross straight over (brachialis 40° to its line; triceps lateral 56°); `k` lays them along the muscle. The stations weigh by the gradient along the flux, so their areas are square to the fibres. With `k = 1` it is the old field bit for bit (unit test).
- **The fit.** `k` is fitted per body, between 1 and 1000, so that the median fibre path through the belly is as long as the line muscle's fibres in the atlas pose: the measured optimal fibre length (holzbaur2005, murray2000 cadavers) times the line model's normalised length there. This uses the measured fibre length as the datum and leaves pennation as a check.
- **Materials.** The internal tendon's cubes carry the line model's tendon curve along the muscle at its own reference strain (0.049), with the line muscle's peak force over the internal tendon's cross-section in each station. Each muscle cube takes the cross-section of its station of the new field and no pennation from the belly law (the field draws it). Its fibres take their own path's change of length over the line muscle's optimal length (as before).
- **Per-path resting lengths** (`BodySettings::own_fibre_lengths`): each fibre's optimal length its path's length over the normalised length, every fibre at one sarcomere length in the atlas pose *(constructed)*. Built and measured; off (below).
- **Measures added.** The curl now reports, per body at the frames nearest 20° and 110°, inverted and nearly inverted cubes (Gauss-point volume ratio under 0.2), the ratio of principal stretches (distortion), and the fibres' angle to the muscle's line and to the tendon's direction (`TissueArm::cube_deformation`). A new measurement gives pennation and shape against activation (`measure_pennation_and_shape_under_contraction`).

### Sources and choices (`models/arm/tissue-spec.toml`, register `tissue.toml`)

| Muscle | Internal tendon | Reach from the insertion | Where | Source |
|---|---|---|---|---|
| biceps, long head | internal tendon | 126.7 mm (free 63.0 + internal 63.8) | core, 12.0 mm wide | `walton2015` (full); core position *(constructed)* |
| biceps, short head | the same tendon | 63.8 mm from its end | core, 12.0 mm | `walton2015`; its end taken as the junction *(constructed)* |
| brachialis | superficial aponeurosis | 75 mm, half the body *(constructed)* | outer layer away from the humerus | `herbert1995` (full), `gray1918` pp. 444–445 (read this round), `leonello2007`, `ma-chang-2011` (abstracts) |
| brachioradialis | its tendon | 127.5 mm, a lower bound | core, 6.7 mm | `blaker2026` (full; CC BY-SA data, means our arithmetic) |
| ECRL | its tendon | 220.6 mm, a lower bound | core, 6.1 mm | `blaker2026` |
| triceps, three heads | laminae | 150 / 115 / 115 mm | tried and left out | `wahlers2026` (full), `gray1918` |

Gray 1918 pp. 444–445 was read in the Internet Archive's text of the scan this round, and its registry notes extended: brachialis's fibres converge to a thick tendon; the triceps tendon begins about the middle of the muscle as two laminae, one subcutaneous over the lower half, one in the substance of the muscle; the medial head's fibres go partly to the olecranon, partly to the tendon.

### What the fields came out as (atlas pose)

On 5 mm cubes (`models/arm/tissue-report.md`): conduction ratio 30.6–59.9 for the long head of biceps, 89 for brachialis, 94 for ECRL; 1000 (the bound, target not reached) for the short head and brachioradialis, whose paths stay shorter than their measured fibres (109 and 141 mm against 132 and 173 mm). Median path ÷ normalised length against the measured optimal length: biceps long 116.0 / 116 mm, brachialis 86.0 / 86, ECRL 81.0 / 81 (fitted), short head 109 / 132, brachioradialis 141 / 173.

Fibre angle to the line muscle's path, belly cubes, 8 mm (10th, 50th, 90th percentile; `measure_fibre_directions_against_the_line_paths`), baseline → step 1: biceps long 3.9, 5.8, 9.0° → 3.8, 5.8, 11.5°; brachialis 3.1, 16.1, 52.2° → 2.5, 16.6, 50.1°; brachioradialis 2.2, 6.5, 11.7° → 2.0, 6.3, 11.4°; ECRL 0.3, 2.9, 48.4° → 0.9, 6.9, 29.2°. The new fields change the bulk of these muscles little and turn ECRL's outliers in.

### Checks against data

- **Pennation of brachialis** (`herbert1995`, read in full; 8 living adults). Angle of the fibres to the tendon's direction, the ultrasound measure: 8.2° in the atlas pose, 9.2° relaxed at 11.9° and 9.5° at 90° against 9.0 ± 2.0° relaxed at any angle: **within the SD**. Fully active at 90°: 11.1° against 22–30° (24.7 ± 2.4°): **too little, by more than five SDs**. The body's fibres rotate only 2–3° under contraction. Against the muscle's line (station centroids) the angle is 35.5°, as it was (34.6°) without the internal tendon: the brachialis body's broad origin sets that, not the tendon.
- **Thickening and narrowing** (`akagi2011`, abstract; `zhong2008`, full). Biceps long at 11.9°, relaxed → fully active: thickness 30.4 → 34.7 mm (thickens, as measured), width 36.5 → 40.0 mm (widens; measured: narrows). Brachialis at 90°: 23.0 → 22.5 mm (thins; herbert1995 saw it thicken), width 52.1 → 51.3 mm (narrows, as measured). Without internal tendons the biceps widened as well (36.8 → 44.0 mm) and brachialis thickened (23.3 → 24.1 mm) and narrowed (51.4 → 47.6 mm). So: biceps thickening yes, narrowing no in either model; brachialis loses its thickening.
- **Digitised maps** (anconeus `mcgee2026`, FDS `campisi2023`). Neither muscle is a body in the tissue arm, so no comparison is possible; their point clouds are not published (R10b section 5).
- **Brachialis pull.** Fully active at 90°, alone: 322.8 N against 333.2 N without the internal tendon; relaxed at 11.9°: 46.6 N against 39.3 N (line muscle 43.2 N).

### Inside the cubes during the curl (I44)

Summed over the nine bodies (inverted; nearly inverted, volume ratio under 0.2 at a Gauss point; distorted, principal stretch ratio over 2):

| Frame | Baseline | Step 1 | Step 1, own lengths |
|---|---|---|---|
| 20° | 0, 160, 905 | 0, 161, 901 | 0, 166, 901 |
| 110° | 0, 277, 2237 | 0, 254, 2253 | 0, 255, 2288 |

No cube inverts in any run. At 110°, nearly inverted cubes: brachioradialis 68 → 62, ECRL 38 → 30, brachialis 43 → 34; most are cut cubes holding little tissue (the distortion's median is 1.2–3.4, its 99th percentile up to 109 in brachioradialis). Folds (I44's count, 30° → 60°): baseline 469 (299 near the origins) → 430 (256): brachioradialis 92 → 70, ECRL 79 → 64, brachialis 39 → 41, pronator teres 43 → 31.

### What was tried and left out

- **Internal tendons in the three heads of triceps.** With the laminae (150, 115, 115 mm from the olecranon), placed as the outer layer away from the humerus, the long head held at both ends pulled 0.39 of its line muscle half active (0.36 when the layer was only the cut cubes, whose outer corners follow the whole cubes beside them); placed through the middle (the lamina "in the substance of the muscle"), 0.64. Relaxed and alone at 110°, the lateral head pulled 578 N and the medial head 531 N (146 and 16 N without; the line muscles 47 and 12 N), with each fibre on the line muscle's optimal length; with own lengths, 1522 and 897 N. The curl with them (and own resting lengths, then the default) peaked at 81.8° and ended 28.4° short, the relaxed lateral and medial heads pulling 666 and 432 N at the end. The data are kept in the spec as comments.
- **Own resting lengths.** With each fibre's optimal length its own path's, short paths stretch hard: the curl met its target but strayed 2.00° and pressed 0.48 mm into a paired muscle, and folds rose to 478 (brachioradialis 61, brachialis 66). The setting is kept, off.

### I38 and the failing test

- **I38.** Fully active at 90°, alone: ECRL −0.35 N·m with its internal tendon (pull 58.7 N) against −0.65 N·m without (93.3 N); its line muscle +4.26 N·m. The sign is still wrong; the body still lengthens as the elbow bends (−3.0 mm/rad against the line's +14.5). Pronator teres has no internal tendon and is unchanged (−0.85 N·m against +1.16).
- **`a_muscle_held_at_both_ends_pulls…`**: unchanged at 0.805 (the long head of triceps keeps its old field). With an internal tendon it fell to 0.39–0.65.

## 2. Re-binding on the new field

Round 9's commit `2530df16` was cherry-picked: brachioradialis bound on bone from 45.2 to 68.6 mm above the lateral epicondyle (`bernholt2020`), the short head tied to the long head along the shared internal tendon up to 126.7 mm above the long head's insertion (`walton2015`), the long head's free tendon thinned toward 23 mm² (`smart2021`, `blaker2026`), and brachialis and the medial head bound down to 2.5 cm above the articular margin (`gray1918`), 29.5 mm above the epicondyles. The short head's own internal tendon (step 1) was dropped: its tie is now where its fibres end. The definition was rebuilt, the overlap-free shapes with it.

- **Curl: failed.** The elbow overshot to 112.5° and swung back to 107.5° (ends 2.48° off, still turning at 0.19 rad/s); largest stray 4.22°; 0.40 mm into bone, 0.73 mm into a paired muscle. 38.4 iterations a solve, 23 s a step. At the end the relaxed medial head pulled 252 N (its line muscle 9 N) and brachialis, at activation 0.81, 30 N (line 312 N): the same failure as round 9 (257 N).
- **Alone on 8 mm cubes, relaxed:** the medial head 217 N at 90° and 256 N at 110° (13 and 16 N with its old origin); brachialis turned the elbow the wrong way at 90° (−0.02 against +0.39 N·m) and its fibre field crossed straight over (fibres 71° to its line on 5 mm cubes, against 28°): the deep origin now faces the superficial aponeurosis along most of its length. Brachioradialis behaved (+0.57 N·m at 90° against its line muscle's +0.77).
- **I44:** folds 678 (434 near the origins): brachialis 171, brachioradialis 106, medial head 95. No cube inverted; 280 nearly inverted at 110°.
- **The cause is not the resting lengths.** Round 9 put it down to the newly bound distal regions' short fibres taking the whole muscle's resting length. This round gave them their own (the own-length setting) and found the medial head stiffer still (897 N alone at 110° with an internal tendon); without one, its distal fibres span the joint over a few centimetres from the bound origin to the olecranon, and any law that makes them carry the triceps's excursion over that length stretches them far past their optimal length.

**Partial re-binding (step 2, partial).** Without the two capsule-level footprints (the fibre-span rule binds brachialis and the medial head again), keeping brachioradialis's measured origin, the short head's tie and the thinned tendon:

- **Curl: met, but worse than step 1 in every measure.** Peak 110.8°, ends 0.50° off, largest stray 2.29°, 0.49 mm into bone, 0.82 mm into a paired muscle, 33.8 iterations a solve (10.0 in step 1).
- **I44:** folds 549 (335 near the origins); brachioradialis 95 (70 in step 1; 92 in the baseline): binding it only up to the ridge's top does not reduce its folds, as round 9 found (90 → 125). The short head, tied along the internal tendon, pulled 174 N at the end against 89 N for its line muscle.
- Kept on branch `tissue-round10-rebinding-partial` (`493a8ca5`) and reverted on this round's branch (`b94a8acd`).

## 3. Septa on top

Round 9's septa (`0d6844f7`: the lateral and medial intermuscular septa as rigid sheets on the humerus, the septal origins of brachialis, brachioradialis, ECRL and the lateral head bound to the lateral one, of brachialis and the medial head to the medial one; `gray1918`, `wegiel2023`, `ferremartinez2023`, `tubbs2009`) were cherry-picked onto step 2b and the definition rebuilt.

- **Curl: failed.** The elbow peaked at 37.9° and stopped 72.1° short; largest stray 72.19°; 0.40 mm into bone and 0.79 mm into a paired muscle. The relaxed medial head of triceps pulled 1443 N half way through and 1485 N at the end (its line muscle 4 N), against the six flexors all at full activation. 11.4 s a step, 13.9 iterations a solve (loaded machine).
- **Cause.** The medial septum binds the medial head down to the epicondyle's level, below even round 9's capsule-level footprint, so its distal fibres again span the joint over a few centimetres. Alone on 8 mm cubes it did not reach balance turning to 90° (16 mN left after 400 iterations); the relaxed lateral head pulled 245 N at 110° (146 N without the septa). Round 9's own "floors" (no septal origin lower than the bony one) did not converge either and were reverted there.
- **Kept on branch `tissue-round10-septa`** (`02b504c5`), reverted on this round's branch (`5944b52b`). The septa need the same treatment as the capsule-level origins: a binding that stops where the fibres would be shorter than the measured fibre length allows, or fibres that run up the septum onto a tendon. Neither is measured.

## Owner's decisions

1. **Step 1's trade.** The curl strays 0.2° more (1.82° against 1.62°) and ends 0.04° further off; folds fall from 469 to 430 and contact between muscles eases. It is committed on this round's branch; merge or not.
2. **Pennation and thickening under contraction are not reproduced** in any variant: brachialis reaches 11° at full activation where herbert1995 measured 22–30°, and thins slightly; the biceps widens where akagi2011 has it narrow. A fibre law with a constant-width (planar) pennation and an isotropic ground substance does not rotate the fibres enough. Choosing what to change (the matrix's anisotropy, the aponeurosis's stiffness, the lattice) needs a decision and a measurement plan.
3. **The triceps laminae** (wahlers2026, gray1918) are in the spec only as comments. Built as a lamina through the middle or as the outer layer, they made the relaxed lateral and medial heads pull hundreds of newtons: their atlas bodies are thin and broad, so fibres from the humeral origin reach any lamina in a few centimetres. A triceps with laminae probably needs the three heads as one body around a shared tendon.
4. **The re-binding and the septa** fail for one reason: distal origins near the joint. The data say the medial head and brachialis arise to within 2.5 cm of the joint (gray1918) and the septa reach the epicondyles, yet the measured fibre lengths (holzbaur2005: 114 and 86 mm) cannot fit between there and the olecranon or coronoid. Either those regions' fibres run up to a tendon that is not built (the deep lamina, the capsule's attachment) or the distal binding should be loose (fascia that lets the muscle slide). Which one is an anatomical question for a research round before another build.
5. **Own resting lengths** (each fibre's optimal length its own path's) are physically the natural choice once fibre paths are real fibres, but with this geometry they made the curl worse; the setting stays, off.
