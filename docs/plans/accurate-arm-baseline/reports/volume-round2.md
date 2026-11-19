# Volume round 2: the triceps at the olecranon, muscle sizes by measured share, the wider box, and the curl on the volume's surfaces

Lane V, written on 2026-11-18, on branch `worktree-agent-ac216c26eef538e70` (from `feature/accurate-arm-baseline` at `7f60d8cf`). The owner approved the round on 2026-11-18 from P22 (`p22-volume-curl-and-muscle-geometry.md`, sections 2.4 and 3.5). Lane S1 changed the atlas tissue path and the elbow muscles' sizes at the same time; this round applies the same measured shares (`holzbaur2007vol`) in the volume's rules.

**Labels.** "Measured" is a number this round's runs or scripts printed (logs in the worktree's `target/runs/`, not committed). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Wall times were taken at machine loads of 10–14 with other agents running, and are for the record only.

## Summary

1. **The triceps medial head keeps its own deep insertion** (rules `[[insertion]]`, `crates/arm_volume/src/label.rs`). Where the atlas draws the head into the ulna, its end now follows the bone's surface over that footprint, up to 12.9 mm from the olecranon tip (`wegmann2022`: capsule 7.4 mm, then the deep insertion, 5.5 mm high). Next to the ulna it keeps what the atlas also draws in the other heads, and it keeps its 1.01 cm³ overlap with the posterior capsule (its deepest fibres).
   - Builder's insertion footprint: **3.68 cm², 7.5–13.8 mm from the tip, 25.2 mm across** (P22's volume 0.47 cm²; atlas 6.77). 82 nodes are bound to the ulna on 8 mm cubes (P18's volume 12, atlas 39). The measured deep insertion is 1.38 ± 0.30 cm² (`wegmann2022`). Its axial height (6.3 mm against 5.5 ± 1.3) and width (25.2 mm against an olecranon 25.3 ± 2.4 mm wide) match. The builder's area also counts the 2 mm ring round the patch, so it reads high on every footprint.
   - The head now ends 6 mm below the elbow centre's level (atlas 12, P22's volume 2). Its section 6 mm above the centre is 2.25 cm² (atlas 2.22, P22's volume 1.61).
2. **The common tendon is one label**, `triceps_tendon` (1.24 cm³): the tendon voxels of the three heads from 30 mm above the epicondyles (`barco2017`). The long head's body carries it in the builder. The lateral head is tied to it over 1.4 cm², as the short head of biceps is tied to the long head; on P22's volume the lateral head reached the ulna over 0.86 cm². The tendon's footprint is 3.29 cm², 7.7–20.7 mm from the tip. The superficial tendinous insertion measures 2.18 ± 0.41 cm² (`wegmann2022`).
3. **The olecranon fossa is no longer empty to the solver.** The posterior fat pad is now a rigid obstacle carried by the humerus (`[[obstacle]]`, `crates/arm_volume/src/obstacle.rs`; written into `tissue-volume.json` beside the bones). It fills the fossa to its rims, to the measured depth of its contents (9.6 mm, `yamamoto2026`), and stays 2 mm clear of every muscle in the atlas pose. Its volume is 0.79 cm³.
   - Sources for the representation: `mercer2007` (fat pads in every elbow, "deformable space fillers"), `kato2025` (the pad fills the space that extension opens) and R13c (sliding, no void).
   - On the medial head's deep side, 9.3 of the 16.4 cm² it shares with the capsule, fat and notch cartilage now lie within 2 mm of a solver surface, and 0.6 cm² lie more than 5 mm from one (section 1.3). The deformable fat body R13c asks for is not built.
4. **Muscles grow by measured share, not by distance** (`[[share]]`, `crates/arm_volume/src/grow.rs`).
   - **Elbow set** (Holzbaur fractions, the same factors as S1). Biceps 169.5 → 125.8 cm³ in the voxels (132.1 on the surface; share +0.17 SD, was +3.88). Brachialis 76.7 → 128.1 voxels (132.9; +0.02 SD, was −3.27). Brachioradialis 79.1 → 65.3 (62.5; +0.38, was +2.04). Pronator teres 17.1 → 33.7 (34.7; −0.04, was −3.70). Triceps kept as drawn (−0.40).
   - **Forearm.** Each muscle grows up to its share of the forearm's muscles and gap. No forearm muscle overshoots by distance now. APL, FCU, EDM, EPB, ECU, ECRB and FDS, which P22 found overshooting, grow 2–33 % (P22: 21–54 %), each only up to its share. Only PL (+2.1 SD) and FCU (+1.1 SD) lie above 1 SD, and both were already high in the atlas (PL +1.7, FCU +0.9).
5. **The box is widened** (z 660–1365 mm, and wide enough for the scapula, the clavicle and every muscle). None of the 8 muscles P22 left out is cut any more (section 3.3).
6. **P22's geometry script on the rebuilt surfaces** (section 4): every elbow-set share is now within 0.4 SD of `holzbaur2007vol`, against 2.0–3.9 SD before. The places of the largest sections are within 2 SD (brachioradialis −1.96, brachialis −1.29, biceps +0.49).
7. **The 2 kg curl on `surfaces=volume`:** **FAILED, twice; it did not complete.** Each run had a progress line at every step and a timeout, used today's defaults, and no solver option was changed.
   - **On the committed surfaces it diverged from about 70°.** The biceps long head pressed up to 7.2 mm into the brachialis at mid-arm. The tissue moment stayed at 5–6 N·m and then fell to 2.6 N·m, while the controller's line estimate rose to 51 N·m. The elbow fell 10° behind, and the tissue's kinetic energy reached 1.24 J. I stopped the run at 83° (t 0.885 s) after 1 h 21 min.
   - **With the elbow set kept as drawn** (a diagnostic variant; everything else as committed) **the whole motion to 110° completed**. It passed P22's 98.6°, with the elbow at most 2.8° behind and 29,219 iterations. It then diverged in the hold, 0.2 s before the end: the medial head pressed 4.5 mm into the lateral head, and the long head 3.6 mm. I stopped it at t 1.50 s after 1 h 51 min.
   - The cause of the first failure is the resized elbow flexors; the cause of the second is the three heads of triceps pressing on each other at full flexion (section 5). **No comparison with the atlas curl is possible**, because neither run completed.

## 1. The triceps

### 1.1 The medial head's deep insertion

P22 found that the volume's rules cut the medial head's end back off the olecranon. Bone and ligament won the voxels the atlas draws inside the ulna (1.45 cm³) and the capsule (0.95 cm³). The tendon rule ("a tendon keeps its course through a belly") gave the deep layer to the long head's thin tendon.

The rule (`[[insertion]]` in `volume-rules.toml`):

1. **Next to the bone the deep layer is the medial head's.** A voxel within 5.0 mm of the ulna, up to 12.9 mm along the olecranon's axis from its tip, that the atlas draws in both the medial head and the long or lateral head goes to the medial head.
   - 5.0 mm is chosen within the measured thickness of the small bundle deep to the triceps at the olecranon (4.1 ± 1.0 / 6.0 ± 1.4 mm, `yamamoto2026`). The medial head's own deep layer is not measured.
2. **It keeps its overlap with the posterior capsule** (1.01 cm³ in this build), as its deepest fibres (articularis cubiti, R13a) insert into the capsule. The built capsule keeps 1.92 cm³ of its 2.93 (it is 2.5 mm thick and bulges up to 21 mm off the bones in the atlas pose, `ligament-build-report.md`).
3. **Its end follows the bone's surface.** The atlas draws the head 1.17 cm³ into the ulna, over 4.26 cm² of the bone's surface. Over that footprint, up to 12.9 mm from the tip, the head takes the layer 5.0 mm deep, from unclaimed space and from the bodies of point 1. The ulna is not cut back.

**Not done, and why:** the stop at 12.9 mm is needed. Without it the head covered the whole olecranon to 20 mm from the tip, and the common tendon lost all contact with the bone (measured on the labelled voxels). In a further variant the head also took the common tendon's voxels next to the bone. The tendon then reached no bone at all, because the atlas draws it ending at 5–15 mm. So the medial head does not take the common tendon's voxels, and the tendon keeps its own bone contact (section 1.2).

Voxel faces on the ulna by distance from the olecranon tip (mm², 2.5 mm bins; `target/runs`, scratch script):

| s from tip (mm) | 0–2.5 | 2.5–5 | 5–7.5 | 7.5–10 | 10–12.5 | 12.5–15 | 15–17.5 | 17.5–20 |
|---|---|---|---|---|---|---|---|---|
| medial head, P22's rules | 157 | 138 | 35 | 11 | 2 | 0 | 0 | 0 |
| medial head, this round | 233 | 171 | 90 | 76 | 93 | 34 | 0 | 0 |
| common tendon, this round (P22: long + lateral) | 0 | 5 | 45 | 59 | 75 | 113 | 94 | 77 |

The builder's footprints (`tissue-volume-report.md`), against `wegmann2022` (82 embalmed elbows, 84 y; deep 138.1 ± 30.2 mm², superficial 218.2 ± 41.2 mm²):

| | P22's volume | this round | atlas (`tissue.json`) | measured |
|---|---|---|---|---|
| medial head, insertion | 0.47 cm², 7.6–12.1 mm, 4.0 mm across, 12 nodes | **3.68 cm², 7.5–13.8 mm, 25.2 mm across, 82 nodes** | 6.77 cm², 39 nodes | 1.38 ± 0.30 cm², 5.5 ± 1.3 mm high |
| long head (common tendon), insertion | 2.26 cm², 7.6–13.9 mm | 3.29 cm², 7.7–20.7 mm, 15.6 mm across | 2.53 cm² | 2.18 ± 0.41 cm², 12.0 ± 1.5 mm high |
| lateral head | 0.86 cm² on the ulna | tied to the common tendon over 1.4 cm² | 1.64 cm² on the ulna | ends on the common tendon |

### 1.2 The common tendon as one label

`[[tendon]]` `triceps_tendon` is made of the voxels of any of the three heads that are tendon by the tendon rule (thinner than a 3 mm radius), at or below level 0.89, 30 mm above the epicondyles. Over the last 20–30 mm the deep and superficial insertions are separate (`barco2017`, 10 of 10 limbs; `madsen2006`). They are one label, so no "deeper voxel wins" split between the heads remains. The label is written to `arm-surfaces.json` as its own surfaces, with a `joined` entry: the long head's body carries it, and the lateral head ends on it.

In `arm_builder --volume` (volume path only; `tissue-spec.toml` and `tissue.json` unchanged):

- `body("triceps_long")` is the long head's label with the tendon's;
- the lateral head's insertion becomes the long head over its whole contact with the tendon's surface (1.4 cm²), and its ulnar footprint is dropped.

A first form tied the lateral head to the far 15 mm of its contact with the whole long head, as the short head of biceps is tied. That tie took 14.7 cm² spread over 178 mm of the head, and its belly measured 50 mm. It was replaced by the tie to the tendon's surface. The lateral head's body is now 163 mm along its fibres (P22's volume 187), with fibre paths of 77 / 113 / 153 mm (10th / 50th / 90th percentile).

Not done: the medial head's superficial fibres into the tendon's medial edge (`barco2017`) are not tied; its tie to the posterior capsule (articularis, slack-capable) is not built, because the solver has no capsule body (`tubbs2006subanc`: pulled on, the layer compressed the capsule rather than retracting it).

### 1.3 What the medial head rests on: the fossa's fat pad as an obstacle

**Proposal** *(judgement, with sources)*. The space under the medial head over the olecranon fossa is the posterior fat pad under the capsule. The fat pad is intracapsular and extrasynovial. Fat pads lie opposite the olecranon, coronoid and radial fossae in all 28 elbows (`mercer2007`, "deformable space fillers"). The posterior pad moves into the fossa and then up between the triceps and the humerus as the elbow extends (`kato2025`, 40 living elbows). R13c asks for sliding against a deformable fat body, with no void.

The right representation is a deformable fat body, and the solver has none (P18 section 4, P22 2.4 item 4). Until it does, the fossa's contents are a **rigid obstacle carried by the humerus**:

- fat confined under the capsule is nearly incompressible, so a load across it reaches the bone;
- the solver's contact with a bone is frictionless, so the muscle slides over it.

Its shape is the fossa filled to its rims. In each layer of levels 0.92–1.12 it is the space inside the convex hull of the humerus's section (with its cartilage) that the bone does not fill. It lies behind the bone, within 9.6 mm of it (fossa floor to capsule edge, 9.6 ± 1.1 mm at 90°, `yamamoto2026`), and stays 2 mm clear of every muscle in the atlas pose.

It holds 0.79 cm³: ulna 0.35 (the olecranon sits in the fossa in the atlas pose; in flexion the pad fills that space), cartilage of the notch 0.14, fat pads 0.26, capsule 0.03. It is written to `tissue-volume.json` as the obstacle `olecranon_fossa_fat_pad` (170 vertices, closed). It is not used for attachments.

A first form, a 3-D closing with a 12 mm ball, filled only 0.11 cm³: the fossa opens toward the trochlea, so a ball cannot bridge it. The per-section hull replaced it.

What the medial head's deep side (within 10 mm of a bone) rests on that is no solver body, by how far that voxel lies from the nearest solver body or obstacle (`volume-report.md`, "what the muscles rest on"; cm²):

| neighbour | within 2 mm | 2–5 mm | beyond 5 mm |
|---|---|---|---|
| capsule_posterior | 1.16 | 1.18 | 0.00 |
| elbow_fat_pads | 4.27 | 1.66 | 0.08 |
| elbow_fat | 3.34 | 3.44 | 0.51 |
| cartilage_notch | 0.55 | 0.23 | 0.00 |
| intermuscular_filler (along the shaft) | 27.08 | 21.70 | 4.12 |

P22 measured the head on the capsule over 10.6 cm² and on the fat pads over 3.0–5.3 cm², none of it a solver body. Most of what is left in the 2–5 mm column is the 2 mm clearance plus the capsule and fat between muscle and bone in the atlas pose (extension). **What is still missing** *(judgement)*:

- the pad's own deformation and motion;
- the capsule as a body;
- the fat and filler along the shaft as bodies (roadmap step 3).

The anterior fossae are not filled; the same rule with `side = "anterior"` would do it.

## 2. Growth by measured share

`[[share]]` groups in `volume-rules.toml`, `crates/arm_volume/src/grow.rs`. The growth is still one front, nearest voxel first, with the measured filler budget per section (`gallagher2014`). What changed:

- **Targets.** In the `atlas` group (the elbow set) a member's target is its Holzbaur fraction's share of the members' atlas-surface volumes. Members above their target give voxels to members below theirs, along the interface between them: the brachialis takes the biceps' deep side.
  - They give only from their belly (sections ≥ ¼ of the largest), in each layer in proportion to the section, so the muscle shrinks evenly along its length. They never give tendon voxels.
- In the `space` group (the forearm) a member grows up to its share of the members' voxels plus the gap above the budget, and never past it. A member already above its share keeps its atlas size.
- **Into the gap, only a muscle's belly grows**, within its belly's levels; a tendon closes at most 3 mm (the tendon rule's radius), so that a tendon drawn short of its bone still reaches it.
  - Without this limit, ECRL grew round its tendon in the distal forearm. Its body then measured 298 mm of belly and 6 mm of tendon, with a tendon strain of 1.11 at peak force, and **the curl's first balance did not converge** (21.4 N at (85, 845, 260) mm, near the radius, measured). With distance growth the same rules balanced in 45 s.
  - A second form also confined what a member takes from another member to its own belly levels. The brachialis then reached only 0.85 of its target, and the largest sections moved by up to 5.5 SD from Kobayashi's places. That form was dropped.
- `--growth distance` reproduces P13's rule for comparison (`[choices] growth`, default `share`).

Elbow set (voxel volumes in cm³; `volume-report.md`):

| member | Holzbaur fraction | atlas | target | final | from gap | from members | given |
|---|---|---|---|---|---|---|---|
| biceps (both heads) | 5.6 % | 169.5 | 125.8 | 125.8 | 0 | 0 | 41.7 |
| brachialis | 5.7 % | 76.7 | 128.1 | 128.1 | 3.1 | 50.7 | 0 |
| brachioradialis | 2.5 % | 79.1 | 56.2 | 65.3 | 0 | 0 | 13.7 |
| pronator teres (both heads) | 1.5 % | 17.1 | 33.7 | 33.7 | 8.0 | 9.0 | 0 |
| triceps (three heads and tendon) | 14.5 % | 327.3 | kept | 318.6 | — | — | — |

The brachioradialis stops at 1.16 of its target: no member below its share can reach more of its belly. The factors on the atlas volumes are S1's (0.74, 1.67, 0.71, 1.97, 1.00). On the final surfaces they come out at 0.78, 1.73, 0.79, 2.03 and 1.01 (surfaces on 2 mm cells add 2–5 % to the voxels).

## 3. The wider box, and its cost

`[grid]`: z from 660 to 1365 mm (was 765–1345). `box_from` adds the scapula, the clavicle, supraspinatus, infraspinatus, subscapularis, teres major, the three parts of pectoralis major, extensor digitorum, extensor indicis and palmaris longus. The grid is 352 × 274 × 706 voxels, 68.1 M (P13: 18.7 M). A build takes 79 s at 1.36 GB; with the other three choices for the report, 2.5 min.

Every label's claimed volume is now within 1 % of its atlas surface (PEC 397.0 of 397.1, SUBSCAP 46.5 of 46.5, EDC 29.1 of 29.1). **Caveat:** the thorax and the phalanges are not in the committed atlas files. Round the pectoralis, the scapular muscles and the finger tendons, the space is labelled by the arm's rules (axillary fat, filler, subcutaneous fat, skin), which is not the anatomy there. Subcutaneous fat is 1,398 cm³ and skin 415 cm³ of voxels, most of them on the chest. The model's arm is the levels below the axilla.

## 4. P22's geometry script on the rebuilt surfaces

`python3 -I tools/research/p22/p22_muscle_geometry.py --table` (this round adds `triceps_tendon` to the triceps when the label exists). The script's check mode compares with P22's numbers and now fails by design; `p22_fossa.py` matches 11 of 15, and the 4 mismatches are the medial head's new values (section 1.1). z-scores, atlas → P22's volume → this round:

| muscle | measure | measured (source) | z atlas | z P22 volume | z this round |
|---|---|---|---|---|---|
| biceps | share of the elbow set | 18.8 ± 1.7 % (holzbaur2007vol) | +3.88 | +3.84 | **+0.17** |
| biceps | volume | 143.7 ± 68.7 cm³ (holzbaur2007vol) | +0.53 | +0.63 | −0.04 |
| biceps | largest ACSA | 7.20 ± 2.60 cm² (kobayashi2026) | +2.67 | +2.88 | +1.37 |
| biceps | place of the largest ACSA | 48 ± 3 % (kobayashi2026) | +0.29 | +0.67 | +0.49 |
| biceps | PCSA | 8.2 ± 3.4 cm² (holzbaur2007vol) | +1.92 | +2.08 | +0.95 |
| brachialis | share | 19.1 ± 2.3 % | −3.27 | −3.37 | **+0.02** |
| brachialis | volume | 143.7 ± 63.7 cm³ | −0.97 | −0.95 | −0.03 |
| brachialis | largest ACSA | 8.30 ± 2.60 cm² | −0.47 | −0.35 | +0.45 |
| brachialis | place of the largest ACSA | 56 ± 5 % | +0.08 | +0.17 | −1.29 |
| brachialis | muscle extent | 223 ± 21 mm | −1.58 | −1.48 | −0.14 |
| brachialis | volume against vidt2012's old men | 111.0 ± 20.0 cm³ | −0.77 | −0.68 | +2.73 |
| brachioradialis | share | 8.4 ± 1.7 % | +2.04 | +2.42 | **+0.38** |
| brachioradialis | volume against vidt2012's men | 54.2 ± 9.2 cm³ | +4.82 | +5.86 | +2.57 |
| brachioradialis | place of the largest ACSA | 57 ± 4 % | −1.42 | −2.61 | −1.96 |
| pronator teres | share | 5.0 ± 0.7 % | −3.70 | −2.67 | **−0.04** |
| pronator teres | PCSA | 6.5 ± 2.2 cm² | −1.76 | −1.42 | −0.37 |
| ECRL | volume | 37.5 ± 19.0 cm³ | −0.56 | −0.30 | −0.15 |
| triceps | share | 48.7 ± 2.3 % | +0.09 | −0.34 | −0.40 |

Every muscle label against `holzbaur2007vol` (volume z; P22's volume in brackets): APL +0.94 (+1.53), FCU +1.10 (+1.71), EDM +0.68 (+0.98), EPB +0.36 (+0.73), ECU +0.42 (+0.72), ECRB +0.29 (+0.53), FDS +0.34 (+0.31), FDP −0.53 (−0.69), FPL −1.10 (−1.33), PQ −0.16 (−0.25), SUP +0.25 (−0.22), ANC +0.14 (−0.15), FCR −0.28 (−0.41), EPL +0.23 (−0.04), CORACO −0.04, TMIN +0.45, DELT −0.18. The eight muscles P22 had to leave out: EDC +0.45, EIP +0.37, PL +2.14, TMAJ +0.52, SUPRA −0.71, INFRA −0.35, SUBSCAP −1.71, PEC +1.42 (PEC against the atlas's 469 cm³, which includes the whole muscle to the sternum).

Reading *(judgement)*:

- The elbow flexors are in measured proportion for the first time. Against Vidt's 75-year-old men the brachialis is now high (+2.7). That follows from the owner's choice of the young-adult reference (P22 3.5), which is also S1's.
- The biceps's largest section is still +1.4 SD against Kobayashi's mixed cohort.
- The biceps and brachialis extents are short of Holzbaur's muscle lengths, as on the atlas (definition not recorded; P22).

## 5. The 2 kg curl on `surfaces=volume`

Both runs used `tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, with `TISSUE_PATH=surfaces=volume` over today's defaults. `TISSUE_VERBOSE=1` printed a line at every step and `TISSUE_TRACE=1` a line at every search. They ran on 8 threads, in the measure profile, under `nice -n 10` and `timeout`, on the binary of `9eafa872` (before the merge of the new base; `--check` shows that the merge changes neither the volume nor `tissue-volume.json`). No solver option was changed.

### 5.1 Before the final rules: the first balance failed

On the first committed surfaces the first balance did not converge: 400 iterations left 21.4 N at (85, 845, 260) mm, near the radius in the distal forearm. The cause was ECRL's tendon, grown round by the forearm share rule: 298 mm of "belly" and a tendon strain of 1.11 at peak force (section 2). Two probes located it:

- without the fossa obstacle, the same failure;
- with P13's distance growth, a first balance in 45 s.

The rule "only a muscle's belly grows into the gap" removed it.

### 5.2 The two curls

| | committed surfaces (elbow set at measured shares) | variant: elbow set as drawn (diagnostic) |
|---|---|---|
| bodies | 6,971 nodes, 3,794 cubes, 57,954 surface vertices | 6,831 nodes, 3,736 cubes, 55,232 vertices |
| first balance / turn to 20° | 65 s / 9 solves, 120 s | 28 s / 9 solves, 109 s |
| iterations to 30° (lead-in included) | 4,502 | 785 |
| at 45° | 2.1° behind; tissue moment 8.7 N·m (line estimate 19.0) | 1.5° behind; 8.9 (17.7) N·m |
| at 60° | 2.2° behind; 6.6 (23.2) N·m; 7,572 iterations | 1.7° behind; 8.1 (19.1) N·m; 2,239 iterations |
| at 70° | 3.7° behind; 5.9 (33.9) N·m; KE 0.14 J | 1.3° behind; 8.1 (19.1) N·m; KE 0.018 J |
| at 80° | 7.7° behind; 5.2 (45.3) N·m | 0.7° behind; 6.5 (18.2) N·m |
| at 90° / 100° | — | 0.8° / 1.9° behind |
| at 110° (t 1.195 s) | — | reached; 16,766 iterations |
| end | **stopped at 83.2° (t 0.885 s)**: 2.6 N·m against a line estimate of 50.9, 10.3° behind, KE up to 1.24 J; 15,645 iterations in 178 steps; 1 h 21 min, 1.95 GB | **stopped in the hold at t 1.50 s, 110.4°**: 600–1,229 iterations a step, KE 0.85 J; 29,219 iterations in 301 steps; 1 h 51 min, 1.42 GB |

P22, on its volume: normal to 88° (3,247 iterations to 60°), stopped at 98.6°.

The deepest contact at each search (TISSUE_TRACE; bodies 0 biceps long, 2 brachialis, 4 pronator teres, 6–8 triceps long, lateral, medial; obstacles 0 humerus, 1 ulna):

| pair | committed: searches where it was deepest, of them > 1 mm, deepest | variant |
|---|---|---|
| biceps long in brachialis | 639, 417, **7.16 mm** (t 0.865 s, mid-arm, y 1,136 mm) | 69, 0, 0.83 mm |
| brachialis in humerus | 174, 2, 1.18 mm | 78, 1, 1.59 mm |
| pronator teres in brachialis / in the ulna | — | 243, 110, 2.10 mm / 125, 38, 2.74 mm |
| triceps medial in lateral | never deepest | 145, 110, **4.48 mm** (in the hold) |
| triceps medial in humerus (P22's failure) | never deepest | 16, 0, 0.46 mm |
| triceps lateral in long | — | 1, 1, 3.80 mm (in the hold) |

### 5.3 The causes

1. **P22's failure is gone.** In neither run was the medial head pressed into the humerus at the olecranon fossa. It reached 0.46 mm at most in the variant and was never the deepest contact in the committed run (P22: 1.0–3.2 mm, and the cause). The variant passed P22's stall at 98.6°.
2. **The committed run fails at the biceps–brachialis interface, which the resized elbow flexors made.** Its surfaces differ from the variant's only in the elbow set.
   - Against the variant, the biceps sits 9 times deeper in the brachialis, and the run takes 3.4 times the iterations to 60°.
   - The line muscles' peak forces follow the bodies' volumes (`line_peak_force`): brachialis 461 → 785 N, biceps long 433 → 309 N. The controller therefore expects more moment than the tissue gives.
   - **Body by body after the first 12 steps** (`volume_moment.rs`, `measure_the_moment_body_by_body`; merged binary): the tissue's moment is 3.94 N·m at 19.35°, against the atlas's 3.78 (round 13). So the resized set is not weak at 20°.
   - But the brachialis carries 249 N in its belly and **−43 N into its last station**. It binds 458 N to the humerus at the start of its belly, presses 69 N on the humerus and 29.9 N on the pronator teres, and the long head presses 20.2 N into it. Its line muscle pulls 233 N, and the body delivers 1.66 of the line's 2.66 N·m.
   - Reading *(judgement)*: the share rule moved the biceps–brachialis interface forward and grew the brachialis by 54 cm³ into the biceps' deep half. Its attachments (origin 36.4 cm², insertion 5.4 cm²), its fibre field and its internal tendon were not moved to match. The added bulk presses on its neighbours instead of pulling on the ulna, and in flexion it bulges into the biceps, which can no longer slide over it. This is a shape the resizing rule made, not a property of the measured shares: P22 3.5's "move the interface" is not enough without the brachialis's internal structure (the aponeurosis on its anterior face, R14g, P18 7.2.4).
   - **Not tested:** a brachialis grown with its aponeurosis on the new interface.
3. **The variant fails in the hold at 110°, between the triceps heads.**
   - The medial head pressed up to 4.5 mm into the lateral head, and the long and lateral heads into each other (2.2–3.8 mm). This is behind the distal humerus above the olecranon, (35–51, 1,053–1,083, 196–225) mm, where the three heads wrap the trochlea.
   - P22 saw the medial head 3.45 mm into the lateral head in its last step. With the medial head anchored, this is what remains.
   - Reading *(judgement)*: the heads lie on each other with neither a bond nor a sliding layer. R14a's shared sheets (`triceps_sheets`: the heads bonded where they insert on the same aponeurosis) are not built on the volume, and the lateral head is tied to the common tendon only at its end.
   - **Not tested:** `triceps_sheets` on the volume's surfaces (P18 7.2.2).
4. **Not run:** the atlas curl on the same binary. The brief's comparison applies only to a completed curl. Round 13's atlas curl (887 s, 4,942 iterations, MET) remains the reference.

**Recommendation:** keep `surfaces=atlas` as the default. On the volume, do these next, one curl after each:

1. rebuild the brachialis's aponeurosis and fibre field on the moved interface, or resize the elbow set only after that;
2. build the triceps' shared sheets.

Lane S1's resize of the atlas path uses the same factors under a different rule, and should be checked for the same biceps–brachialis behaviour **(judgement)**.

## 6. Runs and checks

| Run | Outcome | Wall | Peak memory |
|---|---|---|---|
| curl on the first committed surfaces (`107bf41c`) | stopped by me: that build distorted brachioradialis's profile (largest section −6.9 SD) | 3 min | — |
| curl on the second surfaces (`6ecf8be3`) | **first balance not converged**, 21.4 N (ECRL, section 5.1) | 3:08 | 1.06 GB |
| probe, without the obstacle | the same failure | 3:37 | — |
| probe, distance growth | first balance in 45 s; stopped by its timeout during the turn | 7:00 | — |
| curl on a build limiting growth to the taker's belly | stopped by me: that build distorted the profiles (brachialis −5.5 SD) | minutes | — |
| **curl, committed surfaces (`9eafa872`)** | **diverging from about 70°; stopped at 83.2°** | 1:20:42 | 1.95 GB |
| **curl, variant with the elbow set as drawn** | **110° reached; diverging in the hold; stopped at t 1.50 s** | 1:50:40 | 1.42 GB |
| 12 steps body by body, committed surfaces | 3.94 N·m at 19.35° | 4:40 | — |

**Toggles and the default path.**

- Nothing on the default (atlas) path changed. `arm_builder --check` passes before and after the merge, and `tissue.json` and its report are unchanged.
- The rules are build rules of the volume, whose solver toggle is P13's `surfaces=volume`.
- The volume tool gains `--growth distance|share` (default `share`).
- The builder's volume path reads two optional new fields of `arm-surfaces.json`, `joined` and `obstacles`. Older files have neither.

**Checks** (after merging `feature/accurate-arm-baseline` at `3dc05ea7`):

- `cargo test --workspace` (before the merge): 1,182 passed, 9 failed. These are the known nine:
  - three model failures: wrist strength, the supraspinatus fibre range, the atlas 2 kg curl;
  - six chapter-number tests: `fit_to_person_*` ×3, `joint_levers_reproduces_the_worked_example`, and the two `the_real_elbow_*` tests.
- `cargo clippy -p arm_volume -p arm_builder --all-targets`: clean. rustfmt on the changed files.
- `arm_volume --check` and `arm_builder --volume --check` pass after the merge.
- `./book/build.sh`, with the wasm32 build of `biomech`: built.
- `node tools/labcheck/labcheck.mjs`: 100 laboratories, 0 failed.
- `p22_muscle_geometry.py --table`: the tables of section 4.
- `p22_fossa.py`: 11 of 15 values match P22's. The other 4 are the medial head's new values.

## Sources

Registry ids: `wegmann2022`, `yamamoto2026`, `madsen2006`, `barco2017`, `belentani2009`, `wahlers2026`, `gray1918`, `mercer2007`, `kato2025`, `holzbaur2007vol`, `vidt2012`, `murray2000`, `kobayashi2026`, `gallagher2014`. Cited through R13a / R14a, proposed ids not in the registry: `benes2024`, `tubbs2006subanc`. No new sources.
