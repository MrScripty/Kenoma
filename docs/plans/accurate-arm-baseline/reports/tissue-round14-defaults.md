# Tissue round 14: correcting the default model, and one re-measure

Round of 2026-11-18, lane S1, on branch `worktree-agent-a4de57d3ebf4ce4cf` (from `feature/accurate-arm-baseline` at `7f60d8cf`). The owner approved four changes the same day, to be made in order and followed by one re-measure:

1. the elbow muscles at their measured sizes (P22, sections 3.4–3.5);
2. binding by area as the default (`TISSUE_BIND=area`, tissue round 13), if a curl with it holds;
3. P21's controller fix as the default (`Tracking::stretch_from_present_pose`);
4. the wrist flexion-peak check restored against the measurement.

**Labels.** "Measured" is a number this round's runs printed (section 8). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`. Wall times were taken at machine loads of 9–19 (other agents' runs) and are for the record only.

## Summary

| Step | Outcome |
|---|---|
| 1. Elbow muscles at measured shares | **Line model: done, the default.** Factors from `holzbaur2007vol`'s shares (biceps ×0.7426, brachialis ×1.6697, brachioradialis ×0.7102, pronator teres ×1.9734); peak forces through PCSA. Variant `vidt-men`. **Tissue bodies: built (`tissue/size.rs`), not the default**: the 2 kg curl on them did not hold (peak 81.5° and 102.4°). |
| 2. Binding by area | **Not adopted.** On the atlas sizes the curl peaked at 107.0° and ended 8.5° short; alone and fully active, ECRL pulls 0.15 of its line muscle with it (0.44–0.48 without; measured on the scaled shapes). Stays a toggle. |
| 3. P21's controller reckoning | **Done, the default.** The atlas arm's 2 kg curl passes (stray 0.029°, was 0.22°). |
| 4. Wrist flexion-peak check | **Restored** against `delp1996`'s 40° of flexion and one SD; fails openly. |
| 5. Re-measure | **The 2 kg tissue curl: MET**, 110.3°, 0.20° off, stray 1.51°, 6,550 iterations; re-recorded. Every moved test number updated (section 6); book items in `book-pass-numbers.md`. |

Workspace tests after merging the newest base: 1,210 pass and 8 fail (section 8): four are other lanes' or the book pass's, four come from this round's model change and are reported as failures (section 7).

## 1. The elbow muscles at their measured sizes

### 1.1 The reference subject and the factors

The atlas body (BodyParts3D, built on TARO) is a man of 22 years; the model stands for a man of 1.72 m and 65 kg. P22 found the atlas's elbow flexors out of measured proportion: as shares of the elbow set (biceps, brachialis, brachioradialis, pronator teres with both heads, triceps), biceps is +3.9 SD and brachialis −3.3 SD against `holzbaur2007vol`'s ten young adults. The atlas draws biceps 2.2 times brachialis; those adults have them equal.

- **Default: `holzbaur2007vol`** (MRI, 10 young adults, 5 F and 5 M, 28.6 ± 4.5 y, 1.715 m, 69.2 kg), Table 2's volume fractions. Young adults, as the atlas body is.
- **Variant `vidt-men`: `vidt2012`** (MRI, the men's column, 10 M, 75.6 y, 1.76 m, 81.0 kg), Table 3's men's means. Biceps is 1.6 times brachialis there. Muscle volume falls with age, but shares are size free, so the variant stands for an older man of the atlas's total **(judgement)**. The pronator teres and triceps rows are in the local copy R14n withdrew (`local/r14n-withdrawn-2026-11-18/`); only the shares derived from them are in `variants.toml`, as the licence policy allows.

**The rule** (P22 section 3.5): each muscle takes its measured share of the elbow set, and the set keeps the atlas man's total, 669.6 cm³ *(our arithmetic)*. Shares are size free, so no body-size scaling enters. Triceps is already at its share (48.9 % of the atlas set against 48.7 %, +0.1 SD; factor 0.9956) and is not scaled.

| Muscle (Holzbaur row) | Atlas volume (cm³) | Share, `holzbaur2007vol` | Factor (default) | Share, `vidt2012` men | Factor (`vidt-men`) |
|---|---|---|---|---|---|
| biceps, both heads (BIC) | 169.46 | 5.6 / 29.8 = 0.1879 | **0.7426** | 178.7 / 754.2 = 0.2369 | 0.9363 |
| brachialis (BRA) | 76.71 | 5.7 / 29.8 = 0.1913 | **1.6697** | 111.0 / 754.2 = 0.1472 | 1.2848 |
| brachioradialis (BRD) | 79.10 | 2.5 / 29.8 = 0.0839 | **0.7102** | 54.2 / 754.2 = 0.0719 | 0.6084 |
| pronator teres, both heads (PT) | 17.08 | 1.5 / 29.8 = 0.0503 | **1.9734** | 41.2 / 754.2 = 0.0546 | 2.1417 |
| triceps, three heads (TRI) | 327.28 | 14.5 / 29.8 = 0.4866 | 1 (0.9956) | 369.1 / 754.2 = 0.4894 | 1 (1.0013) |

The factors are stated in `spec.toml` (`size = { volume_factor, source, locator }`) on each head. `crates/arm_builder/src/size_shares.rs` recomputes the default factors from the atlas surfaces and Table 2 and fails if `spec.toml` differs by more than 5e-5; `atlas_forearm.rs`'s fibre test recomputes them from the atlas OBJ files.

### 1.2 What the scaling changes, and why

- **Volume and cross-section, not length.** Muscle length follows bone length (`holzbaur2007vol`: radius length explains 48 % of its variance), and the attachments are measured footprints. A muscle of another volume at the same length differs in cross-section.
- **Fibre lengths are kept.** They are measured (`holzbaur2005`, R14a2) and do not follow volume. PCSA = V / L₀ (`holzbaur2007vol`'s definition), so **peak force follows the volume**: the line model's peak force is the specific tension (50.8 N/cm², `saul2015`) times the scaled volume over the optimal fibre length.
- **Tendon slack lengths are unchanged.** They come from the path and the fibre length in the operating pose, neither of which changes.

| Line muscle | Peak force before → after (N) |
|---|---|
| biceps_long | 418.0 → 310.4 |
| biceps_short | 284.8 → 211.5 |
| brachialis | 453.1 → 756.6 |
| brachioradialis | 232.3 → 164.9 |
| pronator_teres | 125.9 → 248.4 |
| pronator_teres_ulnar | 51.2 → 101.0 |
| biceps (BIC row) | 702.8 → 521.9 |
| pronator teres (PT row) | 177.1 → 349.4 |

### 1.3 The tissue surfaces

`crates/arm_builder/src/tissue/size.rs` scales a tissue body's surface to the same volume:

- across the line from its origin's centre to its insertion's, each vertex about the centre of its own section; nothing moves along the line;
- the belly only: full scale where a section is at least 25 % of the largest (the builder's belly rule), none below 10 % (the free tendons are 2–7 %; P22 section 3.1);
- the attachments (origin, insertion and held area) unmoved, and no scale within the contact reach of a bone, rising to full 5 mm beyond it (chosen), so that a face lying on bone stays on it;
- one belly scale bisected to the volume. The overlap left with neighbours is removed by the builder's relaxation, which also restores each volume.

A first version scaled each section about its bound part. It sheared the sections (brachialis's largest move 32 mm) and was replaced.

**A bug found on the way.** `tissue.rs`'s `section()` turned each cut segment by the order of the triangle's edges. That turns it one way or the other depending on which corner lies alone on its side of the plane, so the sections of the atlas surfaces partly cancelled: brachialis's largest section read 3.5 cm² for 7.2 cm². It now turns each segment by the triangle's orientation, as P22's script does. Only the new scaling reads it: the tendon thinning that also calls it has no entries in `tissue-spec.toml`, and `tissue.json` is unchanged by the fix. A test with corners listed from different starts fails on the old code.

Scaled bodies (default factors, on the builder's relaxation with binding by area):

| Body | Volume (cm³) | Belly scale | Largest section (cm²) | Largest move (mm) |
|---|---|---|---|---|
| biceps_long | 95.5 → 70.9 | 0.824 | 7.97 → 5.78 | 3.2 |
| biceps_short | 74.0 → 55.0 | 0.844 | 6.49 → 4.63 | 3.0 |
| brachialis | 76.7 → 128.1 | 1.360 | 7.03 → 12.04 | 11.2 |
| brachioradialis | 79.1 → 56.2 | 0.819 | 6.27 → 4.23 | 4.1 |
| pronator_teres (humeral head) | 12.1 → 24.0 | 1.487 | 1.48 → 3.18 | 5.8 |

### 1.4 The curl on scaled bodies did not hold

Two curls were run on the scaled bodies (`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, 8 mm cubes, 8 threads). Both were built with the builder's relaxation binding by area (step 2 was being tried with step 1).

| | Round 13 (committed, atlas sizes, vertex rule) | **A: scaled, binding by area** | **B: scaled shapes of A, run with the vertex rule** |
|---|---|---|---|
| Claim | MET, 110.3°, 0.21° off | **NOT MET**: peak 81.5°, ends 33.4° short | **NOT MET**: peak 102.4°, ends 9.9° short |
| Largest stray from the move's start | 1.56° | 35.47° | 10.10° |
| Overlap at the start (bone; paired muscles) | — | 0.30; 0.80 mm | 0.55; 1.71 mm |
| Into bone; between paired muscles (limits 1 mm) | 0.39; 0.40 mm | 0.40; **1.85 mm** | 0.40; **1.02 mm** |
| Tissue moment at the end; line muscles in the same state | 6.85 N·m | 7.54; 53.96 N·m | 7.62; 52.73 N·m |
| Newton iterations (a solve) | 4,942 (8.1) | 5,035 (13.0) | 8,880 (15.5) |
| Steps / whole run | 887 s / 1,167 s | 915 s / 985 s | 1,341 s / 1,597 s |
| Fibre work; work on the skeleton | 12.90; 11.10 J | 12.64; 6.43 J | 16.32; 9.75 J |
| Peak memory | 434 MB | 499 MB | 445 MB |

What failed (A and B alike; measured):

- Every flexor reached full activation and the elbow stalled: in A at 76–81° from 0.9 s, in B at 100–102° from 1.0 s. The tissue's moment stayed at 5–10 N·m while the line muscles in the same state would have given 49–60 N·m.
- The bodies pulled a fraction of their line muscles at the end (B: biceps short 52 against 178 N, brachialis 382 against 698 N, pronator teres 122 against 250 N, ECRL 74 against 155 N).
- The contact between paired muscles exceeded its 1 mm check (A 1.85 mm; B 1.02 mm). In A, pronator teres pressed into brachialis with contact pressures up to 111 MPa.
- B is not a clean test of the vertex rule: its shapes were relaxed binding by area and it started with 1.71 mm of overlap between paired muscles. With the vertex rule the builder's relaxation itself left 2.75 mm (0.31 mm with the round-13 shapes).

**Reading (judgement).** The scaled anterior compartment is crowded in flexion: brachialis gains 51 cm³ and pronator teres 12 cm³ close to the elbow crease, where biceps gives up its volume higher in the arm. The anatomy is not wrong (these are measured shares), but the model has none of the structures that let real muscles make room: no fascia that slides, no fat that is displaced, and only the atlas's shapes, grown in place. **The scaled tissue is therefore not the default.** It is the variant `sizes-tissue` (and `vidt-men` builds its bodies likewise), for the tissue round that adds those structures.

The line model takes the measured sizes: its strength is checked against measurements and moves within them (section 6).

## 2. Binding by area

**Not adopted: the curl with it does not hold.** With binding by area as the default, the builder's relaxation binds the same way, so `tissue.json` was rebuilt for the test (relaxed overlap 0.38 mm in bone and 0.36 mm between bodies, against 0.07 and 0.31 mm with the vertex rule).

| | Round 13 (vertex rule) | **C: atlas sizes, binding by area** |
|---|---|---|
| Claim | MET, 110.3°, 0.21° off | **NOT MET**: peak 107.0°, ends 8.5° short, still turning at 0.48 rad/s |
| Largest stray (lead-in) | 1.56° (0.88°) | 15.42° (0.86°) |
| Into bone; between paired muscles | 0.39; 0.40 mm | 0.69; 0.89 mm |
| Deepest overlap of any two surfaces | 2.02 mm | 1.63 mm (brachioradialis in biceps long) |
| Tissue moment at the end; line muscles in the same state | 6.85 N·m | 6.65; 49.20 N·m |
| Newton iterations (a solve) | 4,942 (8.1) | 5,777 (13.8) |
| Steps / whole run | 887 s / 1,167 s | 855 s / 937 s |
| Fibre work; work on the skeleton | 12.90; 11.10 J | 16.07; 10.03 J |
| Peak memory (process) | 434 MB | 433 MB (1.08 GB resident with the stress recorder) |

The elbow overshot to 107° at 1.25 s, fell back to 95° and was recovering at the end; the flexors were at full activation from 1.2 s.

**Each body alone** (`tissue_muscles.rs`, `measure_where_each_body_loses_force_and_moment`, on the scaled shapes of A, 8 mm cubes, fully active), body pull over line pull:

| Body | 12°: area / vertex | 90°: area / vertex |
|---|---|---|
| biceps_long | 0.801 / 0.803 | 0.904 / 0.832 |
| brachialis | 1.181 / 1.249 | 0.675 / 0.687 |
| brachioradialis | 1.312 / 1.475 | 0.929 / 0.902 |
| pronator_teres | 0.938 / 0.934 | 0.668 / 0.598 |
| **extensor_carpi_radialis_longus** | **0.147 / 0.440** | **0.153 / 0.484** |
| triceps_long | 0.833 / 0.810 | 0.909 / 0.891 |
| triceps_lateral | 0.585 / 0.529 | 0.842 / 0.842 |
| triceps_medial | 0.797 / 0.834 | 0.900 / 0.806 |

Binding by area costs ECRL two thirds of its pull: its weakest station carries 37 N of a 145 N line muscle. The other bodies move by up to 0.12. Round 13 measured only the long head of triceps.

Also found: on 5 mm cubes, binding by area left pronator teres (scaled) with an island of cubes whose every corner was bound to one end, so its fibre field could not be found and the builder's 5 mm report failed. A fallback (the nearest cube's direction) was written and removed again with the default.

`BodySettings::bind_by_area` stays `None` by default; `TISSUE_BIND=area` still selects it, and `TISSUE_BIND=vertex` now names the default. The shared share is `tissue_binding::DEFAULT_SHARE` (0.1).

## 3. The controller: the tendon's rate of stretch in the present pose

`Tracking::critically_damped` now sets `stretch_from_present_pose`; `with_stretch_from_predicted_pose` restores the old reckoning (kept to reproduce earlier runs). It is the correction of a reckoning (P21), not a new technique. P21's duplicate toggle-on test is removed: the default test is now that test.

Measured on the merged tree (line model at the measured shares):

| Run, stretching tendons | Largest stray before → after |
|---|---|
| atlas arm, 2 kg curl (`atlas_lift.rs`; limit 0.1°) | 0.22° (fails) → **0.029°** (passes); 0.040° with P21's toggle alone at the atlas sizes |
| whole arm, 1 kg to a pose (`atlas_shoulder.rs`) | 1.69° → 0.32° |
| weight-curl lab, step 6 | 0.22° → 0.03° |

Rigid-tendon runs and the tissue elbow (which plans with rigid line tendons) do not read the option.

## 4. The wrist flexion-peak check

`wrist_strength_compared_with_measurements` (`crates/biomech_arm/tests/atlas_forearm.rs`). The line-model round wrist-hand had re-baselined the flexion checks to the model's own peak: 40–60° of extension, and 1.5–2.5 SD above the men's peak. Both are replaced, at the end of the test so that they hide none of the checks before them:

- the model's flexion peak within one 10° step of the measured 40° of flexion (`delp1996`, abstract; the tested angles are not recorded, so the step is a choice **(judgement)**);
- the peak within one SD of the ten men's (12.2 ± 3.7 N·m), as extension is held.

The test **fails, openly**, with a comment that gives the cause as far as it is known: the model's flexion moment rises as the wrist extends, to 19.3 N·m at 50° of extension (+1.9 SD), because its flexors are near optimal length with the wrist straight and their leverage hardly changes with angle. Today it stops first at the ulnar-deviation check (+3.8 SD, the FCU lane's), which comes before it; unchanged by this round.

## 5. The re-measure

On the defaults this round leaves: the line model at the measured shares, the tissue bodies at the atlas sizes (`tissue.json` byte for byte the base's), the vertex rule, and P21's reckoning. The tissue elbow plans with rigid line tendons, so P21's reckoning does not enter it, and its line model takes each body's peak force from the body's own volume (`tissue_arm::line_peak_force`), so the line muscles' new sizes do not enter it either. The run was made before merging the newest base; the rounds merged since report their changes outside the curl's inputs (carpus round 1: the mass matrix and every path unchanged bit for bit; shoulder round 2: the deltoid and the girdle's lines, none of the nine; joint round 6: the seated elbow's cartilage).

| | Round 13 (committed before) | **This round (recorded)** |
|---|---|---|
| Claim | MET, 110.3°, 0.21° off | **MET, 110.3°, 0.20° off** |
| Largest stray (lead-in) | 1.56° (0.88°) | **1.51° (0.88°)** |
| Moment at the end (tissue; line muscles in the same state) | 6.85 N·m | 6.88; 16.22 N·m |
| Overlap at the start (bone; paired muscles) | — | 0.58; 0.32 mm |
| Into bone; between paired muscles | 0.39; 0.40 mm | 0.39; 0.40 mm (passes) |
| Deepest overlap of any two surfaces | 2.02 mm (biceps long in brachioradialis) | 2.01 mm (the same pair, at 0.60 s) |
| Newton iterations (all searches; per tissue solve) | 4,942 (8.1) | 6,550 (8.7; 383 solves, 613 searches) |
| Steps / whole run | 887 s / 1,167 s (load 10) | 1,048 s / 1,324 s (load 9–12, the workspace tests alongside) |
| Fibre work; work on the skeleton | 12.90; 11.10 J | 12.78; 11.10 J |
| Stored by the contact updates | — | +0.32 J |
| Peak memory | 434 MB | 442 MB (706 MB resident with the stress recorder) |

The difference from round 13 comes from the rounds merged between (round 13's recording predates the line-model round's separate forearm bone masses), not from this round's changes. The recording is rewritten to `models/arm/recordings/elbow-curl.kenrun` (2,015,408 bytes). The stress file (8.6 MB) is in `tmp/runs/round14.kenstress` of this worktree and in the main checkout's `local/recordings/round14-2kg-curl.kenstress`, not committed.

## 6. Every number that moved

All measured; "before" is the merged base where it differs from this round's own base (shoulder round 2 and joint round 6 also moved some).

**Strength against measurements** (`atlas_arm.rs`; the model scaled to Frey-Law's 30 men, `freylaw2012`; measured mean ± SD):

| Elbow | Flexion before → after (N·m) | z before → after | Extension before → after (N·m) |
|---|---|---|---|
| 15° | 30.4 → 29.6 (56.4 ± 13.5) | −1.93 → −1.98 | 37.1 → 36.9 |
| 40° | 49.5 → 46.8 (62.9 ± 14.8) | −0.91 → −1.09 | 37.9 → 38.1 |
| 65° | 67.0 → 66.3 (63.0 ± 12.9) | +0.31 → +0.26 | 38.9 → 39.1 |
| 90° | 64.9 → 68.2 (60.3 ± 12.6) | +0.37 → +0.62 | 42.4 → 42.5 |
| 110° | 54.4 → 59.1 (56.4 ± 14.0) | −0.14 → +0.19 | 43.4 (unchanged) |

Every point stays within the test's two SD. The flexion curve peaks later and higher: brachialis, now the strongest flexor, has its longest lever late in flexion. Against each of Holzbaur's five men (`holzbaur2007mom`) flexion is 0.92 of theirs on average (0.90 before), extension 0.69 (unchanged). The wrist and forearm are unchanged.

**Specific tension refit** (`muscle_dynamics.rs`, saul2015's method on Holzbaur's men): 0.985 → **0.981** of the specification's 50.8 N/cm² (49.9 N/cm², SE 3.6). Inside one SE, so 50.8 is kept (not refitted).

**Line-model runs** (each before → after):

| Run | Stray | End | Fibre work | Damping | Gained | Tendons | Steps |
|---|---|---|---|---|---|---|---|
| atlas 2 kg curl, rigid | 0.017° → 0.018° | 0.000° | 8.686 → 8.953 J | 0.705 J | 7.98 → 8.248 J | — | 714 → 723 |
| atlas 2 kg curl, stretching | 0.22° → 0.029° | 0.000° | 8.926 → 9.143 J | 0.705 J | 8.221 → 8.438 J | — | 746 |
| whole arm, rigid | 0.30° → 0.35° | 0.01° | 9.91 → 10.16 J | 0.87 J | 9.04 → 9.29 J | 0 | — |
| whole arm, stretching | 1.69° → 0.32° | 0.07° → 0.02° | 10.52 → 10.81 J | 0.87 J | 9.65 → 9.94 J | 0.41 → 0.52 J | — |
| real elbow (`real_elbow.rs`) | 0.021° → 0.023° | 110.00° | 8.770 → 9.053 J | 0.705 J | 8.062 → 8.344 J | — | 1,753 → 2,012 |

Whole-arm largest activations (rigid; stretching): infraspinatus 0.61 → 0.60 (0.60 → 0.59), deltoid acromial 0.76 → 0.74 (0.76 → 0.73), deltoid clavicular 0.65 → 0.60 (0.65 → 0.61).

**The real elbow** (`real_elbow.rs`, the chapter's quoted list): peak joint force 408 → **488 N** at 26° → 31°; ulna on humerus 303 → 411 N; radius on humerus 110 → 86 N; holding at the end 225 → 269 N (11.5 → 13.7 times the weight; the peak 20.8 → 24.9 times); largest slide 1.19 → 1.15 mm; tip or twist 1.8° → 2.5°; deepest overlap 17.4 → 16.7 % of the cartilage (with joint round 6's law); stored in the ligaments 2.7 → 2.5 mJ and in the cartilage 24.7 → 28.6 mJ. Brachialis pulls close to the joint with a short lever, so the same moment needs more force and the joint carries more.

**Laboratories:**

| Lab | Number | Before → after |
|---|---|---|
| joint levers (`arm_part.rs`), biceps long | force; torque | 377.0 → 280.0 N; 17.14 → 12.72 N·m (chart label "45.5 mm, 12.72 N·m") |
| joint levers, brachioradialis | force; torque | 228.4 → 162.2 N; 11.74 → 8.341 N·m |
| joint levers, brachialis | force; torque | 441.5 → 737.2 N; 11.85 → 19.78 N·m |
| joint levers | all, fully active, positive; negative | 69.26 → 67.27; −34.26 → −34.27 N·m |
| fit to person, M1 | elbow bending at own size; model; ÷ measured | 55.82 → 56.67; 62.43 → 63.42 N·m; 0.798 → 0.811 |
| fit to person, M1 | elbow straightening at own size; model; ÷ measured | 31.55 → 31.65; 35.37 → 35.48 N·m; 0.568 → 0.569 |
| fit to person | sideways raise, five men | 0.34–0.55 → 0.34–0.56 (with shoulder round 2) |
| fit to person | men above 1.0 in elbow bending | M2 → M2 and M5 (1.08, 1.00) |
| fit to person, M4 and F5 | elbow bending, model | 63.02 → 64.31 N·m; M4 over M1 1.010 → 1.014; F5's ratio 2.08 → 2.12 |
| fit to person, M2 | ÷ measured; with stature cubed | 1.062 → 1.081; 0.871 → 0.887 |
| fit to person | five men's mean; with stature cubed | 0.897 → 0.916; 0.793 → 0.810 |
| weight curl (`arm.rs`), step 1–3 | fibre work; stretch; gained | 8.69 → 8.95; −2.47 → −2.20; 7.98 → 8.25 J |
| weight curl | first muscle on at 20° | biceps long → **brachialis** (0.091; biceps long 0.074) |
| weight curl | biceps long in the lift; at 110° | 0.32 → 0.30; 0.17 → 0.12 |
| weight curl | brachioradialis in the lift; at 110° | 0.18 → 0.12; 0.18 → 0.12 |
| weight curl | brachialis at 110° | 0.16 → 0.25 |
| weight curl, no weight | fibre work; stretch | 1.18 → 1.45; −2.47 → −2.20 J |
| weight curl, fast | fibre work; largest distance; biceps long | 9.41 → 9.68 J; 0.61° → 0.75°; 0.91 → 0.77 |
| weight curl, stretching | largest distance; fibre work; gained | 0.22° → 0.03°; 8.94 → 9.14 J; 8.24 → 8.44 J |
| weight curl, 9 kg | the run | finished → **stops at 0.20 s, 0.2 N·m short** (failing, section 7) |
| real elbow (`joints.rs`) | holding 2 kg at 110°, 60°, 25° | 225.2, 280.2, 304.0 → 268.6, 327.8, 340.2 N |
| real elbow | 10° to 140° | 220–305 N (10–16 times the weight) → 251–351 N (12–18 times) |
| real elbow | posterior bundle at 140° | 8.33 → 8.51 % |

**Test changes that are not numbers:**
- `tendon_friction.rs`: the elbow strength with and without the sheaths' friction now differs in the last bit (61.51131697934576 against …75 N·m), from another order of operations; the check allows 1e-12.
- `tissue_muscles.rs`, `the_tissue_definition_belongs_to_the_arm`: the arm's peak force is the body's times the size factor (read from the new provenance entry `peak_force: size`).
- `atlas_lift.rs`: P21's duplicate test removed; the default test now passes.
- `atlas_forearm.rs`, the fibre test: recomputes the size factors from the atlas OBJ files and Table 2 (tolerance 1e-4 for the four-decimal factors).

**The variant `vidt-men`** builds (line peak forces: biceps 658.1 N, brachialis 582.2 N, brachioradialis 141.3 N, pronator teres 379.2 N, against the default's 521.9, 756.6, 164.9 and 349.4 N) and its own scaled tissue (relaxed overlap 0.20 mm in bone, 0.31 mm between bodies, with brachialis grown ×1.28 instead of ×1.67). No curl was run on it. `KENOMA_VARIANT=vidt-men` reads it in the tests.

## 7. For the owner

1. **The tissue bodies at the measured sizes.** Built and measured, not the default: the curl stalls (81.5° binding by area, 102.4° with the vertex rule) as brachialis (+51 cm³) and pronator teres (+12 cm³) crowd the front of the elbow. The line model has the measured sizes, so the tissue and line models now differ in four muscles' sizes until this is solved. Proposed: the sliding fascia sleeve and the filler (roadmap steps 2–3), then the curl again on `sizes-tissue`; or a curl on `vidt-men`'s milder growth first, as a sensitivity run.
2. **Binding by area**: not adopted (curl NOT MET at 107.0°; ECRL loses two thirds of its pull). It stays a toggle. If it is to be pursued, ECRL's insertion on the metacarpal is where to look.
3. **The weight-curl lab's heaviest weight.** With the measured shares the arm is weaker near extension, and the lab's 9 kg run stops at 0.20 s, 0.2 N·m short. Two tests fail (`weight_curl_raises_its_heaviest_weight…`, step 7 of `weight_curl_gives_the_numbers…`). Lower the control's maximum (to the heaviest weight the model lifts), or keep 9 kg and change what the chapter's step says: an owner and book decision, not a model one.
4. **The biceps twitch** (`an_evoked_twitch_of_the_elbow_flexors_relaxes_as_measured`) fails: a twitch of biceps alone now reaches 0.176 of the flexors' maximum, short of arney2025's 0.228. Whether that study's stimulation reached brachialis is the question; the deactivation time (85 ms) was fitted to the old shares.
5. **The specific tension** refit is 0.981 of 50.8 N/cm², within one SE; kept.
6. **The wrist flexion peak** check fails openly (section 4), behind the FCU lane's ulnar-deviation check.

## 8. Runs and checks

| Run | Command (all `cargo test --profile measure --features biomech/parallel -p biomech_arm`, 8 threads, `nice -n 10`) | Wall | Peak memory |
|---|---|---|---|
| A: curl, scaled bodies, binding by area | `--test tissue_lift -- --ignored measure_the_tissue_elbow_curling_a_two_kilogram_weight` | 16:25 | 499 MB |
| B: curl, A's shapes, `TISSUE_BIND=vertex` | same | 26:42 | 445 MB |
| C: curl, atlas sizes, binding by area (default and relaxation) | same | 15:52 | 1.08 GB (stress recorder on) |
| **D: curl on the defaults (recorded)** | same, `TISSUE_STRESS_OUT=tmp/runs/round14.kenstress` | 22:15 | 706 MB |
| bodies alone, both bindings | `--test tissue_muscles -- --ignored measure_where_each_body_loses_force_and_moment`, `TISSUE_ANGLES=11.9,90` | 1:06 each | — |
| builds | `cargo run -p arm_builder` (5 builds while trying the scaling and the binding), `--check`, `--volume --check`, `--variants` with `KENOMA_VARIANTS=vidt-men,sizes-tissue` | about 4 min each | — |

Machine load was 9–19 throughout (other agents); B and D ran alongside other work, so their wall times are not comparable with round 13's.

**Checks** (after merging `feature/accurate-arm-baseline` at `3dc05ea7`):

- **Workspace tests** (measure profile): **1,210 passed, 8 failed**, 99 ignored. The base before this round had 1,182 passing and 9 failing.
  - Fixed by this round: the atlas 2 kg curl (P21's reckoning), the two real-elbow quoted lists, and the joint-levers and fit-to-person worked examples and steps (numbers updated).
  - Still failing, not this round's: wrist strength (ulnar deviation, the FCU lane; the restored flexion-peak check sits after it), the supraspinatus fibre range (shoulder lane), `joint_levers_steps_read_as_the_chapter_says` (shoulder round 2's deltoid, in its book-pass list), `fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold` (reads the chapter's table; the book pass).
  - Failing because of this round, reported: `every_path_is_in_the_chapter_tables_with_the_models_fibre_length_and_force` (reads the chapter's force table: biceps long 418 against the model's 310; the book pass), `an_evoked_twitch_of_the_elbow_flexors_relaxes_as_measured`, `weight_curl_raises_its_heaviest_weight_with_muscles_at_full_activation` and `weight_curl_gives_the_numbers_its_chapter_quotes` (section 7, items 3 and 4).
- **Clippy** (`biomech`, `biomech_arm`, `arm_builder`, `biomech_labs`, all targets): clean. rustfmt on the changed files (the files' other unformatted lines, not this round's, left as they were).
- **`arm_builder --check` and `--volume --check`** pass; `--variants` builds `vidt-men` and `sizes-tissue`.
- **`python3 tools/book/sources.py check`**: passes, with the six size factors entered in `models/arm/register/arm.toml` (derivation `calibrated`, candidates `holzbaur2007vol` (used) and `vidt2012`).
- **`./book/build.sh`** (WASM and mdBook): built. **labcheck:** 100 laboratories, 0 failed.
- **Bit for bit with the toggles off:** `tissue.json` and `tissue-report.md` are byte for byte the base's on the defaults; the volume path is unchanged (`--volume --check`).

## 8. Runs and checks

RUNS

## Sources

Registry ids: `holzbaur2007vol`, `vidt2012`, `holzbaur2005`, `saul2015`, `delp1996`, `freylaw2012`, `holzbaur2007mom`, `kobayashi2026`, `murray2000`. No new sources.
