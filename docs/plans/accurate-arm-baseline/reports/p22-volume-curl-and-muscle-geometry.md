# P22: the 2 kg curl on the volume's surfaces, and the muscles' geometry against measurements

Round P22 (lane A2), written on 2026-11-18, on branch `worktree-agent-a11cef1e602574f96` (from `feature/accurate-arm-baseline` at `f7f60017`). The owner approved the round on 2026-11-18. Its aim is to decide, on evidence, whether the labelled volume's surfaces (P13, `surfaces=volume`) should replace the atlas surfaces as the default. It builds on P18 (`p18-volume-moment.md`), P13, P10, P11, P15, P16 and P17.

**Labels.** "Measured" means a number this round's runs or scripts printed. **(judgement)** marks a reading that no measurement decides. Logs are in the worktree's `tmp/runs/` and are not committed. Wall times were taken at a machine load of 5–15 and are given for the record only.

## Summary

1. **The whole 2 kg curl on the volume's surfaces still does not complete.** It ran on today's defaults (P17's, which P18's runs did not have) with a progress line at every step. It flexed normally to 88°: 6,779 Newton iterations, under about 150 per step. Then the work per step grew without bound: 222–3,482 iterations, up to 5 solves a step. The tissue's kinetic energy rose from 0.01 J to 7.8 J, and the tissue's elbow moment fell from about 8 N·m to −4.9 N·m. I stopped the run at 98.6° (t 0.990 s) after 1 h 34 min. **This is a failure.**
2. **The cause is the triceps medial head's distal end, not the biceps–brachialis contact.**
   - From 88° on, the deepest contacts are the medial head pressed 1.0–3.2 mm into the humerus at the olecranon fossa and 1.5–3.5 mm into the lateral head.
   - The long head of biceps never pressed more than 0.66 mm into the brachialis in the whole run.
   - **P18's failure point, (61, 1058, 212) mm, is the same place.** It lies behind the humerus in the olecranon fossa: 1.2 mm from bone, 3.0 mm from the medial head, 9.2 mm from brachialis and 22.9 mm from the biceps long head. P18 read it as "in front of the arm … where the biceps tendon and the brachialis cross the elbow". The geometry does not support that reading.
3. **The volume's rules made the medial head's end unanatomical.**
   - The atlas draws the head's end inside the ulna (1.45 cm³), the built posterior capsule (0.95 cm³) and the humerus (0.65 cm³). Bone and ligament win those voxels, so the end retracts above the olecranon.
   - Volume against atlas: the head ends 2 mm below the elbow centre's level against 12 mm; its insertion footprint is 0.47 against 6.77 cm².
   - Its deep face lies on the capsule label (10.6 cm²) and the fat pads (3.0 cm²). Neither is a solver body, so the solver sees empty space under it.
   - Anatomy (R14a, from `wegmann2022`, `madsen2006`, `barco2017`, `wahlers2026`): the medial head has its own deep, muscular insertion on the olecranon beyond the capsule's 7.4 mm, and deep fibres into the capsule.
   - The fix belongs in the volume's rules (section 2.4). It was not built this round, and the solver was not tuned.
4. **Geometry against measurements (section 3):**
   - The two sets differ from each other by 1–4 % for the arm muscles and 10–54 % for the forearm muscles, which grow into the forearm gap on the volume.
   - Both share the atlas's main error: **a biceps 2.2 times its brachialis.** Size-free shares of the elbow set against `holzbaur2007vol`: biceps +3.9 SD, brachialis −3.3 SD. The biceps' largest section is +2.7 SD against `kobayashi2026`. Triceps volume and share are on the mean.
5. **Recommendation:** keep the atlas as the default. The volume's surfaces become a candidate again once the triceps insertion is fixed in the volume rules and a curl completes on them. The elbow-flexor proportions need fixing on both sets (section 3.5).

## 2. Part 1: the 2 kg curl on the volume's surfaces

### 2.1 The run

- **Test:** `tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`.
- **Settings:** `TISSUE_PATH=surfaces=volume` over today's defaults (`gravity, dynamics=bossak:0.5, start=consistent, matrix=prony, matrix-anisotropic, tendon=prony, damping=tendon, voigt-rate=backward, ncg, lm=100, estop=1e-6, balance-cap=0.01`). `TISSUE_VERBOSE=1` printed a progress line at every step, and `TISSUE_TRACE=1` a line for every search.
- **Machine:** measure profile, 8 threads, `nice -n 10`, under `timeout`.
- **Model:** the committed model and `tissue-volume.json` as merged at `f7f60017`. Tissue round 13 (`4225193e`, merged afterwards) changed the anchorage on both definitions (the long head by its tendon of origin only, the lateral head of triceps above the radial groove, brachioradialis on the styloid base) and 6 lines of `tissue-volume.json`. It did not change the triceps medial head's insertion (still 0.47 cm² on the volume, `p22_fossa.py`). The curl was not repeated on the merged files.

### 2.2 What it did

| Phase | Measured |
|---|---|
| Bodies | 9 bodies, 6,769 nodes, 3,704 cubes, 55,194 surface vertices |
| Setup | first balance 43 s; turn to 20° in 9 solves, 136 s |
| Curl, start to 60° (t 0.685 s) | 3,247 iterations |
| Curl, start to 88° (t 0.870 s) | 6,779 iterations (one solve a step, 4–150 iterations, a few to 341) |
| 88° → 98.6° (t 0.870–0.990 s) | 16,888 more iterations; per step 114–439 to 92°, then 154–871, then 1,162–3,482 with 3–5 solves |
| Tissue kinetic energy | about 0.01 J to 96°, then 0.07, 0.13, 0.26, 1.10 and 7.79 J over the last five steps |
| Tissue elbow moment against the controller's line estimate | 8.0 against 39.1 N·m at 92°; 1.6 against 45.8 N·m at 98.3°; −4.9 against 47.4 N·m at 98.6° |
| Elbow behind its target | 0.5–2° to 90°; 5.4° at 98.6° |
| Stopped | at 98.6° (t 0.990 s), 1 h 34 min wall, 1.51 GB peak; 266 solves, 23,667 iterations in the curl |

**Deepest contact at each search** (the trace's "deepest point", over the whole curl). Bodies: 0 biceps long, 2 brachialis, 4 pronator teres, 6–8 triceps long, lateral and medial; obstacle 0 the humerus.

| Pair | Searches where this pair was the deepest | Of them deeper than 1 mm | Deepest (mm) |
|---|---|---|---|
| triceps medial in humerus | 125 | 22 | 1.72 before the last step, 3.17 in it |
| brachialis in humerus | 123 | 1 | 1.10 |
| biceps long in brachialis | 98 | 0 | 0.66 |
| pronator teres in brachialis | 49 | 0 | 0.59 |
| triceps medial in triceps lateral | 24 | 5 | 1.55, then 3.45 in the last step |
| triceps lateral in humerus | 6 | 5 | 1.79 |

Every contact deeper than 1 mm appears at 88.6° or later, and all but one of them (brachialis in the humerus, 1.10 mm at 93.2°) are between the triceps heads or between a triceps head and the humerus, at the olecranon fossa: (49–63, 1040–1062, 211–223) mm.

### 2.3 The cause

`tools/research/p22/p22_fossa.py` (15 of 15 values match):

- **P18's failure point** (61, 1058, 212) mm. The humerus does not move in the curl, so this is the same point of the bone at every angle.
  - Nearest vertices on the volume: humerus 1.2 mm, triceps medial 3.0 mm, brachialis 9.2 mm, biceps long 22.9 mm.
  - On the atlas (after tissue round 13): humerus 3.2, triceps medial 6.1, brachialis 11.4, biceps long 28.0 mm.
  - Along the line from back to front through it (y 1058, z 212), the volume puts the medial head at x 48–58 mm, the humerus at 62–70, the brachialis at 71–84 and the biceps at 84–89 (x points forward).
  - The point lies just behind the bone, in the olecranon fossa. The stall's deepest contact with the humerus, (63.2, 1041.7, 216.2) mm, is 2.2 mm from a humerus vertex, at the same fossa.
- **The medial head's distal end:**
  - It ends 2 mm below the elbow centre's level on the volume, against 12 mm on the atlas.
  - Its section 6 mm above the elbow centre is 1.61 against 2.22 cm².
  - Its insertion footprint is 0.47 against 6.77 cm² (12 bound nodes against 39, P18).
  - On the volume it touches the ulna over 2.69 cm², mostly within the capsule's 7.4 mm of the olecranon tip, where the footprint rule does not bind. It lies on the `capsule_posterior` label over 10.6 cm² and on the fat-pad labels over 5.3 cm². Measured on `arm-surfaces.json`.
  - Neither label is a solver body, so the head's free end has nothing under it but bone.
- **How the rules made this.** `volume-report.md` ("Overlaps") shows the atlas draws the medial head 1.45 cm³ into the ulna, 0.95 cm³ into the built posterior capsule and 0.65 cm³ into the humerus. The rules give each such voxel to the body of higher kind (bone, then ligament, then muscle; the tendon exception does not apply to a head this thick). The head's insertion end is cut back off the olecranon.
- **What the anatomy says.** R14a, section 1, from `wegmann2022`, `madsen2006`, `barco2017`, `belentani2009` and `wahlers2026`, with the medial head's deep fibres described in R13a:
  - the medial head has its own deep, muscular insertion on the olecranon, just beyond the posterior capsule's 7.4 mm from the tip, separate from the common tendon over the last 2–3 cm;
  - it is "muscular almost to the bone";
  - its deepest fibres (articularis cubiti) attach to the posterior capsule.
  The volume's head reaches none of these. **This is an unanatomical shape created by the volume's rules.** The atlas build keeps the head on the olecranon because its relaxation pushes overlaps apart instead of cutting them.
- **Mechanism (judgement).** In flexion the long and lateral heads wrap the back of the trochlea. They press on the medial head's end, which is barely anchored and has empty space (capsule and fat pad, not bodies) between it and the fossa. It is driven into the bone and into the lateral head, the contact pressures fight it, and the tissue's motion grows instead of settling.
- **The candidates in the brief:**
  - *Biceps–brachialis pressure:* not the cause on this path (0.66 mm at most, never the deepest after 88°). The biceps' size against the brachialis is an atlas error on both sets (section 3); the volume did not create it.
  - *Re-pairing with `interfaces=shared`:* not run. The contact path fails at the triceps first, and shared interfaces would not change that shape.
  - *Surface density (7–9 times the atlas):* to 88° the volume's steps took under about 150 iterations, so density alone does not stall the curl.
  - *`ncg,lm=100` and `estop`:* both are now defaults and were in this run. P18's curl, without them, failed at the same place.
  - *Lagged contact:* not tried. It would not anchor the head.
  - In line with the brief, no solver option was changed to get past the triceps.
- **What was not measured.** The atlas curl on the same binary was started for a step-by-step comparison but stopped before its result, so no atlas run of this round is reported. P17's recording of the atlas curl on these defaults (969 s, 5,318 iterations, completed) is the reference.

### 2.4 The fix, in the volume's rules (not built)

Each item is sourced in R14a. A curl on the rebuilt surfaces decides whether it is enough.

1. **The medial head keeps its insertion.** Where a muscle overlaps its own insertion bone, the bone still wins the voxels. The muscle's end should then follow the bone's surface, not be cut back. Equivalently, the build takes the insertion footprint from the muscle–bone overlap the atlas draws, as the atlas build's relaxation effectively does. Measured footprint: `wegmann2022` (via `tissue-spec.toml`'s 7.4 mm start).
2. **The medial head's deep fibres keep their overlap with the posterior capsule**, as articularis cubiti does (R13a, R14a). Built thin, the capsule label should not take the muscle's end.
3. **The triceps' common tendon as one label** (P13 9.5, P18 7.2), with the medial head's separate deep insertion beside it (`madsen2006`, `barco2017`).
4. **On the solver side (later rounds),** the posterior capsule and fat pads as bodies or interfaces (roadmap steps 2–3), so that the space under the medial head is not empty.

## 3. Part 2: the muscles' geometry against measurements

### 3.1 How it was measured

`tools/research/p22/p22_muscle_geometry.py` (standard library, `python3 -I`; `--table` prints the tables below, without it the script checks every row of them against this report and exits 1 on a mismatch). It reads the two surface sets the solver builds from, `models/arm/tissue.json` (the atlas surfaces after the builder's overlap relaxation) and `models/arm/tissue-volume.json` (the labelled volume's shared surfaces), and for every muscle label of the volume the two volumes `models/arm/volume/volume-report.md` prints (the atlas surface's own and the final shared surface's).

**Terms.**
- *Volume*: the volume enclosed by the closed surface. The atlas fuses each muscle's tendons into its surface, so these volumes include the tendons (a few cm³ at most for these muscles).
- *ACSA* (anatomical cross-sectional area): the area of a section of the muscle square to a line. Here the line is the limb segment's axis (shoulder centre to elbow centre for the arm, elbow centre to wrist centre for the forearm), as an axial MRI slice cuts it. Sections every 2 mm.
- *Muscle extent*: the length over which the muscle's sections are at least 10 % of its largest. The free tendons of these surfaces are 2–7 % of the largest section, so this is the length over which an MRI slice shows muscle. *Belly (builder's rule)*: the same at 25 %, the rule `tissue-report.md` uses for the belly.
- *Muscle–tendon length*: from the insertion footprint's centre through the centres of the sections square to the muscle's own line to the origin footprint's centre.
- *PCSA* (physiological cross-sectional area): volume over optimal fibre length, as `holzbaur2007vol` defines it (no cosine of pennation), with the model's optimal fibre lengths (`arm.json`; the same for both surface sets, so PCSA moves with volume).
- *z*: (model − measured mean × k) / (measured SD × k), where k scales the measurement to the atlas man (1.72 m, 65 kg, `arm.json`).

**Size (the project's rule: scale only what research shows follows size).**
- Volume and PCSA × body mass (`reports/scaling-rule-change.md`: each muscle is a nearly constant share of the total, r² 0.85 in `holzbaur2007vol`; the model takes the total to follow body mass). k = 65 / 69.2 = 0.939 for Holzbaur's ten, 65 / 81.0 = 0.802 for Vidt's men.
- Lengths × radius length (`holzbaur2007vol`: radius length explains 48 % of the variance of muscle length). The atlas radius measures 237.7 mm along the forearm axis; k = 0.990 (Holzbaur, 240 mm), 0.994 (Murray, 239.2 mm).
- Sections and their places are not scaled (no body size in the registry's `kobayashi2026` rows).
- Size-free check: each muscle's share of the elbow set (biceps, brachialis, brachioradialis, both heads of pronator teres, triceps), against `holzbaur2007vol`'s volume fractions (with their SD) and Vidt's men's means.

**Sources and their subjects.**
- `holzbaur2007vol`: MRI of the dominant arm, 10 young adults (5 F, 5 M), 28.6 ± 4.5 y, 1.715 m, 69.2 kg. Biceps and triceps are given only as whole muscles. How "muscle length" was taken from the images is not recorded in the registry; the comparison with the extent is therefore indicative.
- `vidt2012`: MRI, older adults; the men's column (10 M, 75.6 y, 1.76 m, 81.0 kg). Muscle volume falls with age, so these are low for the atlas man's age.
- `murray2000`: 10 cadaver arms (5 F, 5 M), 6–10 by head; optimal muscle length, tendon length and PCSA by head. Cadaver PCSA (embalmed, older) runs well below MRI PCSA; it is listed, not relied on.
- `kobayashi2026`: MRI, 21 young untrained adults (11 F, 10 M); the largest ACSA and its place, read by eye from a figure (registry note).
- Not used: `ruggiero2016` (one 104-year-old woman) and `mirakhorlo2016` (one 87-year-old woman). No registered measurement gives the triceps heads' volumes separately (`maeo2023` has them; read as abstract only).

### 3.2 The nine bodies and the two groups

| Muscle | Measure | Atlas | Volume | Measured mean ± SD (source, method, n, sex, age) | Size factor k | z atlas | z volume |
|---|---|---|---|---|---|---|---|
| biceps | volume (cm³) | 169.5 | 175.9 | 143.7 ± 68.7 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | +0.53 | +0.63 |
| biceps | volume (cm³) | 169.5 | 175.9 | 178.7 ± 37.5 (vidt2012 men, MRI, n 10 M, 75.6 y) | 0.802 | +0.87 | +1.08 |
| biceps | share of the elbow set's volume, both heads of PT (%) | 25.3 | 25.2 | 18.8 ± 1.7 (holzbaur2007vol volume fractions, n 10; size free) | 1.000 | +3.88 | +3.84 |
| biceps | share of the elbow set's volume, both heads of PT (%) | 25.3 | 25.2 | 23.7 ± 5.0 (vidt2012 men, n 10, 75.6 y; SD over the set's mean; size free) | 1.000 | +0.32 | +0.31 |
| biceps | PCSA = V / L₀ (cm²) | 13.8 | 14.4 | 8.2 ± 3.4 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | +1.92 | +2.08 |
| biceps | largest ACSA, axial (cm²) | 14.13 | 14.70 | 7.20 ± 2.60 (kobayashi2026, MRI, n 21 (11 F, 10 M), young, not scaled) | 1.000 | +2.67 | +2.88 |
| biceps | place of the largest ACSA (% of extent from the top) | 49 | 50 | 48 ± 3 (kobayashi2026, MRI, n 21 (11 F, 10 M), young; ± reading error) | 1.000 | +0.29 | +0.67 |
| biceps | muscle extent, axial slices ≥ 10 % (mm) | 176.0 | 180.0 | 270.0 ± 26.0 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y; by radius length) | 0.990 | -3.55 | -3.39 |
| biceps_long | PCSA = V / L₀ (cm²) | 8.2 | 8.5 | 2.5 ± 1.1 (murray2000, cadaver, n 6 (of 5 F, 5 M), adult, not scaled) | 1.000 | +5.21 | +5.47 |
| biceps_long | largest ACSA, axial (cm²) | 7.82 | 8.16 | no measurement registered |  | — | — |
| biceps_long | muscle extent along its own axis ≥ 10 % (mm) | 178 | 180 | 216 ± 45 (murray2000, cadaver, n 6 (of 5 F, 5 M), adult; optimal muscle length; by radius length) | 0.994 | -0.82 | -0.77 |
| biceps_long | muscle-tendon length, origin to insertion (mm) | 384 | 388 | not like for like: murray2000 optimal muscle 216 + tendon 229 = 445 (tendon includes the aponeuroses beside the belly) |  | — | — |
| biceps_long | belly, builder's rule ≥ 25 % (mm) | 150 | 154 | (the model's own rule; no measurement) |  | — | — |
| biceps_short | PCSA = V / L₀ (cm²) | 5.6 | 5.8 | 2.1 ± 0.6 (murray2000, cadaver, n 8 (of 5 F, 5 M), adult, not scaled) | 1.000 | +5.84 | +6.23 |
| biceps_short | largest ACSA, axial (cm²) | 6.48 | 6.71 | no measurement registered |  | — | — |
| biceps_short | muscle extent along its own axis ≥ 10 % (mm) | 174 | 176 | 234 ± 42 (murray2000, cadaver, n 8 (of 5 F, 5 M), adult; optimal muscle length; by radius length) | 0.994 | -1.40 | -1.35 |
| biceps_short | muscle-tendon length, origin to insertion (mm) | 270 | 269 | not like for like: murray2000 optimal muscle 234 + tendon 183 = 417 (tendon includes the aponeuroses beside the belly) |  | — | — |
| biceps_short | belly, builder's rule ≥ 25 % (mm) | 144 | 148 | (the model's own rule; no measurement) |  | — | — |
| brachialis | volume (cm³) | 76.7 | 78.1 | 143.7 ± 63.7 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | -0.97 | -0.95 |
| brachialis | volume (cm³) | 76.7 | 78.1 | 111.0 ± 20.0 (vidt2012 men, MRI, n 10 M, 75.6 y) | 0.802 | -0.77 | -0.68 |
| brachialis | share of the elbow set's volume, both heads of PT (%) | 11.5 | 11.2 | 19.1 ± 2.3 (holzbaur2007vol volume fractions, n 10; size free) | 1.000 | -3.27 | -3.37 |
| brachialis | share of the elbow set's volume, both heads of PT (%) | 11.5 | 11.2 | 14.7 ± 2.7 (vidt2012 men, n 10, 75.6 y; SD over the set's mean; size free) | 1.000 | -1.23 | -1.33 |
| brachialis | PCSA = V / L₀ (cm²) | 8.9 | 9.1 | 14.4 ± 5.9 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | -0.83 | -0.80 |
| brachialis | PCSA = V / L₀ (cm²) | 8.9 | 9.1 | 5.4 ± 1.3 (murray2000, cadaver, n 9 (of 5 F, 5 M), adult, not scaled) | 1.000 | +2.71 | +2.83 |
| brachialis | largest ACSA, axial (cm²) | 7.08 | 7.38 | 8.30 ± 2.60 (kobayashi2026, MRI, n 21 (11 F, 10 M), young, not scaled) | 1.000 | -0.47 | -0.35 |
| brachialis | place of the largest ACSA (% of extent from the top) | 56 | 57 | 56 ± 5 (kobayashi2026, MRI, n 21 (11 F, 10 M), young; ± reading error) | 1.000 | +0.08 | +0.17 |
| brachialis | muscle extent, axial slices ≥ 10 % (mm) | 188.0 | 190.0 | 223.0 ± 21.0 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y; by radius length) | 0.990 | -1.58 | -1.48 |
| brachialis | muscle extent along its own axis ≥ 10 % (mm) | 188 | 168 | 212 ± 29 (murray2000, cadaver, n 9 (of 5 F, 5 M), adult; optimal muscle length; by radius length) | 0.994 | -0.79 | -1.48 |
| brachialis | muscle-tendon length, origin to insertion (mm) | 190 | 173 | not like for like: murray2000 optimal muscle 212 + tendon 116 = 328 (tendon includes the aponeuroses beside the belly) |  | — | — |
| brachialis | belly, builder's rule ≥ 25 % (mm) | 132 | 128 | (the model's own rule; no measurement) |  | — | — |
| brachioradialis | volume (cm³) | 79.1 | 86.8 | 65.1 ± 36.0 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | +0.53 | +0.76 |
| brachioradialis | volume (cm³) | 79.1 | 86.8 | 54.2 ± 9.2 (vidt2012 men, MRI, n 10 M, 75.6 y) | 0.802 | +4.82 | +5.86 |
| brachioradialis | share of the elbow set's volume, both heads of PT (%) | 11.8 | 12.5 | 8.4 ± 1.7 (holzbaur2007vol volume fractions, n 10; size free) | 1.000 | +2.04 | +2.42 |
| brachioradialis | share of the elbow set's volume, both heads of PT (%) | 11.8 | 12.5 | 7.2 ± 1.2 (vidt2012 men, n 10, 75.6 y; SD over the set's mean; size free) | 1.000 | +3.79 | +4.32 |
| brachioradialis | PCSA = V / L₀ (cm²) | 4.6 | 5.0 | 3.9 ± 1.8 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | +0.54 | +0.80 |
| brachioradialis | PCSA = V / L₀ (cm²) | 4.6 | 5.0 | 1.2 ± 0.6 (murray2000, cadaver, n 10 (of 5 F, 5 M), adult, not scaled) | 1.000 | +5.62 | +6.36 |
| brachioradialis | largest ACSA, axial (cm²) | 6.27 | 7.20 | 5.60 ± 1.70 (kobayashi2026, MRI, n 21 (11 F, 10 M), young, not scaled) | 1.000 | +0.40 | +0.94 |
| brachioradialis | place of the largest ACSA (% of extent from the top) | 51 | 47 | 57 ± 4 (kobayashi2026, MRI, n 21 (11 F, 10 M), young; ± reading error) | 1.000 | -1.42 | -2.61 |
| brachioradialis | muscle extent, axial slices ≥ 10 % (mm) | 226.0 | 232.0 | 235.0 ± 25.0 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y; by radius length) | 0.990 | -0.27 | -0.03 |
| brachioradialis | muscle extent along its own axis ≥ 10 % (mm) | 224 | 232 | 260 ± 47 (murray2000, cadaver, n 10 (of 5 F, 5 M), adult; optimal muscle length; by radius length) | 0.994 | -0.74 | -0.56 |
| brachioradialis | muscle-tendon length, origin to insertion (mm) | 316 | 314 | not like for like: murray2000 optimal muscle 260 + tendon 169 = 429 (tendon includes the aponeuroses beside the belly) |  | — | — |
| brachioradialis | belly, builder's rule ≥ 25 % (mm) | 164 | 168 | (the model's own rule; no measurement) |  | — | — |
| pronator_teres | volume (cm³) | 12.1 | 15.5 | 38.4 ± 17.2 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | -1.48 | -1.27 |
| pronator_teres | volume (cm³) | 12.1 | 15.5 | 41.2 ± 13.7 (vidt2012 men, MRI, n 10 M, 75.6 y) | 0.802 | -1.90 | -1.59 |
| pronator_teres | share of the elbow set's volume, both heads of PT (%) | 2.6 | 3.2 | 5.0 ± 0.7 (holzbaur2007vol volume fractions, n 10; size free) | 1.000 | -3.70 | -2.67 |
| pronator_teres | share of the elbow set's volume, both heads of PT (%) | 2.6 | 3.2 | 5.5 ± 1.8 (vidt2012 men, n 10, 75.6 y; SD over the set's mean; size free) | 1.000 | -1.60 | -1.22 |
| pronator_teres | PCSA = V / L₀ (cm²) | 2.5 | 3.2 | 6.5 ± 2.2 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | -1.76 | -1.42 |
| pronator_teres | PCSA = V / L₀ (cm²) | 2.5 | 3.2 | 2.8 ± 0.9 (murray2000, cadaver, n 9 (of 5 F, 5 M), adult, not scaled) | 1.000 | -0.36 | +0.41 |
| pronator_teres | largest ACSA, axial (cm²) | 1.60 | 2.32 | no measurement registered |  | — | — |
| pronator_teres | muscle extent, axial slices ≥ 10 % (mm) | 124.0 | 126.0 | 161.0 ± 23.0 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y; by radius length) | 0.990 | -1.56 | -1.47 |
| pronator_teres | muscle extent along its own axis ≥ 10 % (mm) | 132 | 134 | 176 ± 29 (murray2000, cadaver, n 9 (of 5 F, 5 M), adult; optimal muscle length; by radius length) | 0.994 | -1.49 | -1.42 |
| pronator_teres | muscle-tendon length, origin to insertion (mm) | 154 | 153 | not like for like: murray2000 optimal muscle 176 + tendon 120 = 296 (tendon includes the aponeuroses beside the belly) |  | — | — |
| pronator_teres | belly, builder's rule ≥ 25 % (mm) | 108 | 100 | (the model's own rule; no measurement) |  | — | — |
| extensor_carpi_radialis_longus | volume (cm³) | 25.3 | 29.9 | 37.5 ± 19.0 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | -0.56 | -0.30 |
| extensor_carpi_radialis_longus | PCSA = V / L₀ (cm²) | 3.1 | 3.7 | 2.7 ± 1.2 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | +0.52 | +1.02 |
| extensor_carpi_radialis_longus | PCSA = V / L₀ (cm²) | 3.1 | 3.7 | 1.5 ± 0.5 (murray2000, cadaver, n 10 (of 5 F, 5 M), adult, not scaled) | 1.000 | +3.24 | +4.37 |
| extensor_carpi_radialis_longus | largest ACSA, axial (cm²) | 2.24 | 2.67 | no measurement registered |  | — | — |
| extensor_carpi_radialis_longus | muscle extent, axial slices ≥ 10 % (mm) | 198.0 | 198.0 | 222.0 ± 18.0 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y; by radius length) | 0.990 | -1.23 | -1.23 |
| extensor_carpi_radialis_longus | muscle extent along its own axis ≥ 10 % (mm) | 198 | 198 | 139 ± 21 (murray2000, cadaver, n 10 (of 5 F, 5 M), adult; optimal muscle length; by radius length) | 0.994 | +2.87 | +2.87 |
| extensor_carpi_radialis_longus | muscle-tendon length, origin to insertion (mm) | 315 | 314 | not like for like: murray2000 optimal muscle 139 + tendon 248 = 387 (tendon includes the aponeuroses beside the belly) |  | — | — |
| extensor_carpi_radialis_longus | belly, builder's rule ≥ 25 % (mm) | 146 | 150 | (the model's own rule; no measurement) |  | — | — |
| triceps | volume (cm³) | 327.3 | 333.7 | 372.1 ± 177.3 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | -0.13 | -0.10 |
| triceps | volume (cm³) | 327.3 | 333.7 | 369.1 ± 53.6 (vidt2012 men, MRI, n 10 M, 75.6 y) | 0.802 | +0.72 | +0.87 |
| triceps | share of the elbow set's volume, both heads of PT (%) | 48.9 | 47.9 | 48.7 ± 2.3 (holzbaur2007vol volume fractions, n 10; size free) | 1.000 | +0.09 | -0.34 |
| triceps | share of the elbow set's volume, both heads of PT (%) | 48.9 | 47.9 | 48.9 ± 7.1 (vidt2012 men, n 10, 75.6 y; SD over the set's mean; size free) | 1.000 | -0.01 | -0.15 |
| triceps | PCSA = V / L₀ (cm²) | 31.9 | 32.5 | 40.0 ± 15.4 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y) | 0.939 | -0.39 | -0.35 |
| triceps | largest ACSA, axial (cm²) | 21.96 | 22.71 | no measurement registered |  | — | — |
| triceps | muscle extent, axial slices ≥ 10 % (mm) | 244.0 | 238.0 | 270.0 ± 32.0 (holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y; by radius length) | 0.990 | -0.74 | -0.93 |
| triceps_long | PCSA = V / L₀ (cm²) | 9.9 | 10.2 | 4.3 ± 1.8 (murray2000, cadaver, n 9 (of 5 F, 5 M), adult, not scaled) | 1.000 | +3.14 | +3.30 |
| triceps_long | largest ACSA, axial (cm²) | 9.63 | 9.98 | no measurement registered |  | — | — |
| triceps_long | muscle extent along its own axis ≥ 10 % (mm) | 244 | 228 | 356 ± 76 (murray2000, cadaver, n 9 (of 5 F, 5 M), adult; optimal muscle length; by radius length) | 0.994 | -1.45 | -1.66 |
| triceps_long | muscle-tendon length, origin to insertion (mm) | 270 | 270 | not like for like: murray2000 optimal muscle 356 + tendon 217 = 573 (tendon includes the aponeuroses beside the belly) |  | — | — |
| triceps_long | belly, builder's rule ≥ 25 % (mm) | 184 | 184 | (the model's own rule; no measurement) |  | — | — |
| triceps_lateral | PCSA = V / L₀ (cm²) | 14.4 | 14.6 | 10.5 ± 5.2 (murray2000, cadaver, n 8 (of 5 F, 5 M), adult, not scaled) | 1.000 | +0.76 | +0.79 |
| triceps_lateral | largest ACSA, axial (cm²) | 9.92 | 10.32 | no measurement registered |  | — | — |
| triceps_lateral | muscle extent along its own axis ≥ 10 % (mm) | 206 | 206 | 291 ± 52 (murray2000, cadaver, n 8 (of 5 F, 5 M), adult; optimal muscle length; by radius length) | 0.994 | -1.61 | -1.61 |
| triceps_lateral | muscle-tendon length, origin to insertion (mm) | 227 | 223 | not like for like: murray2000 optimal muscle 291 + tendon 187 = 478 (tendon includes the aponeuroses beside the belly) |  | — | — |
| triceps_lateral | belly, builder's rule ≥ 25 % (mm) | 166 | 170 | (the model's own rule; no measurement) |  | — | — |
| triceps_medial | largest ACSA, axial (cm²) | 4.80 | 5.38 | no measurement registered |  | — | — |
| triceps_medial | muscle-tendon length (mm) | 167 | 144 | no measurement registered |  | — | — |
| triceps_medial | belly, builder's rule ≥ 25 % (mm) | 178 | 170 | (the model's own rule; no measurement) |  | — | — |

Reading the table:
- **Whole volumes are inside one SD almost everywhere, on both sets**, because Holzbaur's SDs (half the mean) mix women and men. The size-free shares are sharper: **biceps +3.9 SD, brachialis −3.3, brachioradialis +2.0 to +2.4, pronator teres −2.7 to −3.7 against young adults; triceps on the mean.** Against Vidt's old men the signs are the same, smaller for biceps (+0.3), brachialis (−1.2) and pronator teres (−1.2 to −1.6) and larger for brachioradialis (+3.8 to +4.3) (their SD is approximate: the per-muscle SD over the set's mean, which includes the men's size spread).
- **The atlas (BodyParts3D, built on TARO) draws a biceps 2.2 times its brachialis** (169.5 against 76.7 cm³); Holzbaur's young adults have them equal (143.7 and 143.7 cm³), Vidt's men 1.6 to 1. The biceps' largest section, 14.1 cm², is twice Kobayashi's mean (+2.7 SD, a cohort half women); the brachialis' is at −0.4 SD. The volume rebuild inherits this from the atlas: it changes each by 1–4 %.
- **Places of the largest section** agree with Kobayashi for biceps and brachialis on both sets (within 0.7 SD); the brachioradialis' lies 6 (atlas) and 10 (volume) points above Kobayashi's 57 % (−1.4 and −2.6 by his reading error): the volume grew it in the proximal forearm.
- **Extents** are short of Holzbaur's muscle lengths everywhere (−0.4 to −1.6 SD), and the biceps group by −3.4 to −3.6 SD (176–180 against 267 mm). Each head alone is within 0.9–1.4 SD of Murray's optimal muscle length. The atlas puts both heads' bellies at one level; Holzbaur's 27 cm is close to the long head's whole course below the groove, so the definition (not recorded) may include tendon. **Indicative, not a finding.**
- **Muscle–tendon lengths are not scored**: Murray's "tendon length" includes the aponeuroses beside the belly (his brachialis carries 11.6 cm of tendon on a muscle with almost no free tendon), so muscle plus tendon overshoots the path from origin to insertion. No registered study gives origin-to-insertion lengths for these muscles.
- **PCSA** follows volume (same fibre lengths): biceps +1.9 to +2.1 against Holzbaur's MRI PCSA, brachialis −0.8, pronator teres −1.4 to −1.8, the rest within 1 SD. Against Murray's cadaver PCSA nearly everything is high, as expected of embalmed older tissue.
- **Atlas against volume**: the volume is larger by 1–4 % for the arm muscles (the 2 mm surface cells) and by 10–32 % for the forearm muscles, which grew into the forearm's gap (P13). For brachioradialis that moves it away from the measurements (+2.4 against +2.0 share SD; place −2.6 SD); for pronator teres towards them (−2.7 against −3.7 share SD). The triceps medial head is 23 mm shorter from origin to insertion on the volume (144 against 167 mm) because its distal end lost its insertion to the common tendon (section 2.3).

### 3.3 Every muscle of the volume's labels: volume

| Holzbaur muscle | Labels | Atlas surface (cm³) | Volume surface (cm³) | Volume ÷ atlas | holzbaur2007vol mean ± SD (n 10) | z atlas | z volume | vidt2012 men mean ± SD; z atlas / volume |
|---|---|---|---|---|---|---|---|---|
| BIC | biceps_long + biceps_short | 169.5 | 175.9 | 1.04 | 143.7 ± 68.7 | +0.53 | +0.63 | 178.7 ± 37.5; z +0.87 / +1.08 |
| BRA | brachialis | 76.7 | 78.1 | 1.02 | 143.7 ± 63.7 | -0.97 | -0.95 | 111.0 ± 20.0; z -0.77 / -0.68 |
| BRD | brachioradialis | 79.1 | 86.8 | 1.10 | 65.1 ± 36.0 | +0.53 | +0.76 | 54.2 ± 9.2; z +4.82 / +5.86 |
| PT | pronator_teres + pronator_teres_ulnar | 17.1 | 22.6 | 1.32 | 38.4 ± 17.2 | -1.18 | -0.83 | 41.2 ± 13.7; z -1.45 / -0.95 |
| ECRL | extensor_carpi_radialis_longus | 25.3 | 29.9 | 1.18 | 37.5 ± 19.0 | -0.56 | -0.30 | — |
| ECRB | extensor_carpi_radialis_brevis | 19.8 | 24.9 | 1.26 | 21.6 ± 9.1 | -0.06 | +0.53 | — |
| TRI | triceps_long + triceps_lateral + triceps_medial | 327.3 | 333.7 | 1.02 | 372.1 ± 177.3 | -0.13 | -0.10 | 369.1 ± 53.6; z +0.72 / +0.87 |
| ANC | anconeus | 7.5 | 9.4 | 1.26 | 10.8 ± 5.2 | -0.55 | -0.15 | 7.8 ± 2.3; z +0.65 / +1.70 |
| SUP | supinator | 11.3 | 16.8 | 1.48 | 19.7 ± 8.4 | -0.91 | -0.22 | 19.0 ± 6.7; z -0.73 / +0.28 |
| CORACO | coracobrachialis | 21.1 | 23.2 | 1.10 | 25.2 ± 16.6 | -0.17 | -0.03 | 14.7 ± 3.0; z +3.84 / +4.76 |
| TMIN | teres_minor | 32.8 | 32.4 | 0.99 | 28.0 ± 13.9 | +0.50 | +0.47 | 31.1 ± 5.0; z +1.95 / +1.87 |
| DELT | deltoid_acromial + deltoid_clavicular + deltoid_spinal | 318.4 | 326.4 | 1.02 | 380.5 ± 157.7 | -0.26 | -0.21 | 370.1 ± 39.8; z +0.67 / +0.92 |
| EDM | extensor_digiti_minimi | 6.7 | 9.7 | 1.45 | 7.0 ± 3.4 | +0.04 | +0.98 | — |
| ECU | extensor_carpi_ulnaris_humeral + extensor_carpi_ulnaris_ulnar | 16.6 | 21.0 | 1.26 | 17.0 ± 7.4 | +0.09 | +0.72 | — |
| APL | abductor_pollicis_longus | 15.9 | 19.4 | 1.22 | 11.9 ± 5.7 | +0.89 | +1.53 | — |
| EPL | extensor_pollicis_longus | 5.0 | 6.1 | 1.22 | 6.6 ± 3.4 | -0.38 | -0.04 | — |
| EPB | extensor_pollicis_brevis | 3.7 | 5.6 | 1.54 | 4.4 ± 2.2 | -0.22 | +0.73 | — |
| FCR | flexor_carpi_radialis | 22.0 | 26.1 | 1.19 | 34.8 ± 17.1 | -0.67 | -0.41 | 46.9 ± 8.6; z -2.27 / -1.68 |
| FCU | flexor_carpi_ulnaris_humeral + flexor_carpi_ulnaris_ulnar | 46.4 | 56.7 | 1.22 | 37.1 ± 13.6 | +0.90 | +1.71 | 48.4 ± 8.5; z +1.10 / +2.62 |
| FDS | flexor_digitorum_superficialis_humeroulnar + flexor_digitorum_superficialis_radial | 64.4 | 77.7 | 1.21 | 74.2 ± 27.4 | -0.20 | +0.31 | — |
| FDP | flexor_digitorum_profundus | 54.0 | 60.5 | 1.12 | 91.6 ± 39.3 | -0.87 | -0.69 | — |
| FPL | flexor_pollicis_longus | 5.5 | 8.2 | 1.50 | 17.1 ± 6.3 | -1.79 | -1.33 | — |
| PQ | pronator_quadratus | 6.5 | 9.2 | 1.40 | 11.2 ± 5.8 | -0.73 | -0.25 | 8.2 ± 2.8; z -0.01 / +1.15 |

(Labels whose volume the box cuts are left out: EDC (box holds 26.9 of 29.1 cm³); EIP (box holds 2.6 of 3.0 cm³); PL (box holds 13.6 of 15.7 cm³); TMAJ (box holds 33.1 of 37.4 cm³); SUPRA (box holds 20.3 of 33.6 cm³); INFRA (box holds 52.9 of 106.3 cm³); SUBSCAP (box holds 18.1 of 46.5 cm³); PEC (box holds 90.9 of 469.4 cm³).)

- On both sets every muscle the box holds is within 2 SD of Holzbaur's mean (the largest |z|: FPL −1.8 atlas, FCU +1.7 volume, APL +1.5 volume), again because the SDs are wide.
- The volume's growth into the forearm gap (1.10–1.54 times the atlas volume) moves the thin forearm muscles toward the means where the atlas draws them small (FPL, supinator, PQ, pronator teres, FDP, EPL, ECRL) and past them where the atlas is already near or above (APL, FCU, EDM, EPB, ECU, ECRB, FDS, brachioradialis). The growth rule (the nearest muscle takes the gap) has no measurement in it.
- Against Vidt's men, brachioradialis (+4.8 / +5.9) and coracobrachialis (+3.8 / +4.8) stand out; Vidt's men are 75 years old.

### 3.4 Which set, muscle by muscle

| Muscle | Better set | Why |
|---|---|---|
| biceps (both heads) | atlas, narrowly | both oversized against the brachialis (share +3.9 SD); the volume adds 4 % |
| brachialis | volume, narrowly | both undersized (share −3.3 SD); the volume adds 2 % |
| brachioradialis | atlas | the volume's growth makes it larger (share +2.4 against +2.0) and moves its largest section proximally (−2.6 SD against −1.4) |
| pronator teres | volume | the atlas's is small (share −3.7, both heads); the volume's growth brings it to −2.7 |
| ECRL | volume | −0.3 against −0.6 SD |
| triceps (three heads) | atlas | volumes and share equal; the volume's medial head lost its insertion (0.47 against 6.78 cm²) and ends 1 cm above the olecranon (section 2.3) |
| the other forearm muscles | volume for FPL, supinator, PQ, FDP, EPL, PT; atlas for APL, FCU, EDM, EPB, ECU, ECRB, FDS | where the atlas is small the growth helps; where it is not, it overshoots |

**Overall:** for geometry against measurements neither set is clearly better; the differences between them (1–4 % for the arm muscles) are far smaller than both sets' shared error, the atlas's elbow-flexor proportions. **The one place the volume is worse in a way that matters to the simulation is the triceps' insertions.**

### 3.5 What the volume's rules would need, to match the measurements better

1. **Elbow-flexor proportions from measurement (the largest error, on both sets).** The `--build composite` choice already scales muscles to measured largest sections (`kobayashi2026`), but its target is a cohort of 11 women and 10 men, and it halves the biceps (P13: 95.6 → 49.5 cm³ for the long head). A target with the subject's size taken out would scale each muscle to its measured **share** of the elbow set, keeping the atlas man's total: at `holzbaur2007vol`'s fractions the factors are:

   | Muscle (both heads of PT) | Atlas volume (cm³) | At holzbaur2007vol's share of the atlas's elbow set (cm³) | Factor |
   |---|---|---|---|
   | biceps | 169.5 | 125.8 | 0.74 |
   | brachialis | 76.7 | 128.1 | 1.67 |
   | brachioradialis | 79.1 | 56.2 | 0.71 |
   | pronator_teres | 17.1 | 33.7 | 1.97 |
   | triceps | 327.3 | 325.8 | 1.00 |

   The brachialis would have to grow by two thirds, against the humerus and under the biceps, which only a rule that moves the biceps–brachialis interface can do; the composite step today scales sections about each muscle's centre. Whether to use young adults' shares (Holzbaur, n 10) or men's (Vidt, n 10, 75 y: biceps 1.6 times brachialis) is a choice of reference subject **(owner's decision)**.
2. **The triceps' common tendon as one label, and the medial head's own deep insertion** (P13 9.5, P18 7.2; anatomy in R14a: `madsen2006`, `barco2017`, `belentani2009`, `wahlers2026`: the medial head inserts on the olecranon by its own deep, muscular insertion, separate from the common tendon over the last 2–3 cm). The rule "between two tendons the deeper wins" gives the olecranon to the long and lateral heads; it should give each head its own footprint (`tissue-spec.toml` already has them separate). This is the shape behind P18's failure point (section 2.3).
3. **Growth into the forearm gap by measured share, not by distance.** The nearest-muscle rule grows APL, FCU, EDM, EPB and brachioradialis past their measured means; growing each muscle towards its measured share of its compartment (Holzbaur's forearm fractions) would use the same space.
4. **The box.** Supraspinatus, infraspinatus, subscapularis, pectoralis major, teres major, extensor digitorum, extensor indicis and palmaris longus are cut by the volume's box and cannot be compared; the 3-D shoulder and hand steps need the box widened.

## 4. For the owner

1. **Default surfaces.** Keep `surfaces=atlas` as the default. The volume's surfaces fail the curl at 98.6° because of a shape their rules made (section 2). Their geometry is otherwise no further from the measurements than the atlas's (section 3).
2. **The triceps insertion fix in the volume's rules** (section 2.4, items 1–3). Approve it for tissue round V1 (roadmap step 2), followed by one curl on the rebuilt surfaces.
3. **Elbow-flexor proportions, on both sets.** Scale biceps, brachialis, brachioradialis and pronator teres to their measured shares of the elbow set (section 3.5, item 1). This means choosing the reference subject: young adults (`holzbaur2007vol`) or older men (`vidt2012`).
4. **P18's reading of its failure point** (in front, at the biceps) is corrected here (section 2.3). P18's own recommendations 7.2.2 (triceps common tendon) and 7.2.3 (articularis to the capsule) were aimed at the real cause.

## 5. Runs and checks

| Run | `TISSUE_PATH` | Outcome | Wall | Peak memory |
|---|---|---|---|---|
| whole 2 kg curl, volume | `surfaces=volume` (today's defaults) | **stopped while diverging** at 98.6°, t 0.990 s | 1:33:32 | 1.51 GB |
| whole 2 kg curl, atlas, same binary | defaults | stopped before its result (handed back early); no result | — | — |

- **No Rust, model file or book changed.** The workspace tests, the book build and labcheck were therefore not run. Clippy and `python3 tools/book/sources.py check` were run after merging the base (execution ledger).
- `python3 -I tools/research/p22/p22_muscle_geometry.py`: every table row above matches. The tables are computed on the files as merged with tissue round 13. On the atlas this changed some lengths and sections by up to 29 mm and 0.01 cm² from the pre-merge files, and no conclusion. The script reads the vidt2012, holzbaur2007vol and murray2000 rows that R14n withdrew from the git-ignored `local/r14n-withdrawn-2026-11-18/`, as R14a2's script does. Without that local copy it cannot run.
- `python3 -I tools/research/p22/p22_fossa.py`: 15 of 15.

## Sources

Registry ids: `holzbaur2007vol`, `vidt2012`, `murray2000`, `kobayashi2026`, `wegmann2022`, `madsen2006`, `barco2017`, `belentani2009`, `wahlers2026` (the last five through R14a and `tissue-spec.toml`), `maeo2023` (not used: abstract only), `ruggiero2016` and `mirakhorlo2016` (not used: single elderly donors). No new sources.
