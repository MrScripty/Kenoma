# Line-model forearm share round: the forearm muscles at their measured shares (lane T, item 4)

Written 2026-11-28 on `worktree-agent-a34569495236531ba`, merged with `feature/accurate-arm-baseline` at af85a62f. That merge brings joint round 15 parts 1 and 2, P19, nerves rounds 1–2, H2, H2b and tissue round 19.

There is one implementation of the rule. This round's first three commits (`dbf392fb`, `f3f4132b`, `684139e4`) were merged into the baseline through tissue round 19, which reports them as its item 4 (`tissue-round19-forearm-f0.md` section 4). This report is their full account, with the follow-ups the lead asked for: the grasp failures' causes, FDS against FDP, and Kursa's press. Section 4 is measured on the merge before tissue round 19 (69e8ce15); section 6 is on the final merge. It implements the owner's decision on R22b section 5.2 (`r22b-forearm-muscles-3d.md`). It follows the elbow set's rule (tissue round 14, P22 section 3.5) and the shoulder set's (`shoulder-round3.md` section 3). The tissue solver is not touched. No helper agents were used.

## Summary

| Item | Result |
|---|---|
| The forearm set | **Built.** The 18 rows of `holzbaur2007vol` Table 2 outside the elbow and shoulder sets each take their measured share of the set. This is the same set as the labelled volume's `[[share]] forearm` group. |
| The set's total | **Raised to the measured proportion of the elbow set**, the owner's decision. The atlas elbow set is 669.6 cm³. It is multiplied by the measured forearm-to-elbow ratio, 445.3 / 763.0 = 0.5836 (the atlas has 0.5352). That gives **390.8 cm³**, 1.0905 times the atlas forearm's 358.4 cm³. |
| Basis | **Mean volumes, not the printed fractions** (section 2). On the fractions the ratio would be 0.6007 and the factor 1.1224. |
| FCU | **32.56 cm³, factor 0.7021.** This replaces carpus round 2's pooled in-vivo 34.61 cm³ (0.7463). R22b's 29.9 cm³ is the share at the *unscaled* atlas total: 29.9 × 1.0905 = 32.6. |
| ECRL's tissue body | **Grows with its factor 1.3018, 25.3 → 32.9 cm³.** `tissue.json` sizes bodies by name from the same factors. The overlap pass moves the other eight bodies' surfaces slightly. |
| Strength | Radial deviation comes into its window. Flexion grows further above the measurements. Extension and ulnar deviation weaken a little. Grip 446 N against 402 (131) N. Garland's moment arms are unchanged (section 4). |
| New failures | Two `grasp.rs` checks, from FDP's ×1.49 against FDS's ×1.01 (section 4.4). |

## 1. The rule (`crates/arm_builder/src/size_shares.rs`)

- **Shares.** Each row's share of the set is its measured mean volume over the set's summed mean volumes, 445.3 cm³. A surface drawn once and modelled as several lines counts once. Heads of one row (FDS, FCU, ECU) take one factor and keep the atlas split. For FCU, `liu2014`'s dissected 34 : 66 is not applied; the atlas has 56 : 44.
- **Total.** The target is the atlas elbow set's total times the measured ratio of the forearm set to the elbow set, on the same basis (`forearm()`). It is computed in code from the atlas surfaces and Table 2, not hard-coded.
- **The base.** The base is the atlas elbow set's total, 669.6 cm³. This is also the elbow set's total at its own measured shares: the test asserts the two are equal to 1e-12 m³. The line model's elbow set is 671.0 cm³ only because triceps is left at factor 1.0 (it computes to 0.9956), and that is not the rule's total.
- **Each factor** is target × share / atlas volume. `spec.toml` states it to four figures, and `the_forearm_muscles_take_their_measured_shares_of_a_scaled_set` checks every one to 5e-5. The test also checks that the 18 rows are the volume's forearm group, and that the two R22b ratios (0.535 and 0.584) are reproduced. It prints the fraction-basis alternative.

| Row | Atlas cm³ | Share | Target cm³ | Factor | Peak force before → after, N |
|---|---|---|---|---|---|
| FCR | 21.96 | 0.0781 | 30.54 | 1.3906 | 204.6 → 284.6 |
| PL | 15.74 | 0.0225 | 8.78 | 0.5574 | 144.4 → 80.5 |
| FDS (2) | 64.43 | 0.1666 | 65.12 | 1.0107 | 370.6 + 130.4 → 374.6 + 131.7 |
| FCU (2) | 46.37 | 0.0833 | 32.56 | 0.7021 | 223.8 + 174.6 → 210.5 + 164.2 |
| FDP | 53.97 | 0.2057 | 80.39 | 1.4896 | 403.0 → 600.4 |
| FPL | 5.45 | 0.0384 | 15.01 | 2.7537 | 58.2 → 160.2 |
| ECRL | 25.28 | 0.0842 | 32.91 | 1.3018 | 183.2 → 238.5 |
| ECRB | 19.77 | 0.0485 | 18.96 | 0.9587 | 196.7 → 188.6 |
| EDC | 29.12 | 0.0642 | 25.10 | 0.8620 | 252.5 → 217.6 |
| EDM | 6.71 | 0.0157 | 6.14 | 0.9153 | 57.9 → 53.0 |
| ECU (2) | 16.61 | 0.0382 | 14.92 | 0.8980 | 147.2 + 90.6 → 132.2 + 81.4 |
| ANC | 7.46 | 0.0243 | 9.48 | 1.2697 | 99.6 → 126.4 |
| APL | 15.94 | 0.0267 | 10.44 | 0.6553 | 246.2 → 161.3 |
| EPB | 3.67 | 0.0099 | 3.86 | 1.0520 | 58.2 → 61.3 |
| EPL | 4.99 | 0.0148 | 5.79 | 1.1604 | 54.3 → 63.0 |
| EIP | 3.02 | 0.0094 | 3.69 | 1.2208 | 30.0 → 36.7 |
| SUP | 11.30 | 0.0442 | 17.29 | 1.5307 | 200.9 → 307.5 |
| PQ | 6.55 | 0.0252 | 9.83 | 1.4999 | 137.4 → 206.1 |

Every target is R22b's table times 1.0905; R22b used the atlas total. Fibre lengths are kept, so the PCSA and the peak force follow the volume (58.7 N/cm²).

## 2. Why mean volumes and not fractions (a choice for the lead to confirm)

The lead's brief asked for fractions over the set's summed fractions, "as P22's rule", and for the ratio from the fractions. Implementing that literally does not give the owner's figure:

- On fractions, the forearm/elbow ratio is 17.9 / 29.8 = 0.6007, which is ×1.1224.
- On mean volumes, it is 445.3 / 763.0 = 0.5836, which is ×1.0905. This is the 0.584 and ≈1.09 of R22b section 5.2 on which the owner decided.
- R22b's shares, its script (`tools/research/r22b/r22b_shares.py`) and the volume's forearm group all use mean volumes. The reason is that the fractions are printed to 0.1 %, which is 25–50 % of the smallest muscles' fractions (EIP and EPB 0.2 %, EPL and EDM 0.3 %). The elbow and shoulder rows are 0.9 % or more.

So the model uses `Basis::MeanVolume`. `Basis::Fraction` is one argument away. On fractions FCU would be 0.7268, FPL 2.8862, EIP 1.4884 and EPB 1.2243.

## 3. ECRL, the one tissue body in the set

`tissue::build` takes `spec::sizes(&spec)` by name, so ECRL's body takes 1.3018:

- volume 25.3 → 32.9 cm³; area 99.4 → 110.9 cm²;
- belly scaled 1.1613 across its line; largest section 2.24 → 3.02 cm²; largest move 1.9 mm; 194 end and held vertices unmoved.

The overlap pass (`tissue_overlap.rs`) then moves the other eight bodies a little. Their areas change by about 0.1 cm², and their volumes by less than 1e-4 cm³. `tissue.json` and `tissue-report.md` are rebuilt by the builder. The 2 kg tissue curl is the lead's to re-run. `tissue-volume.json` does not depend on the factors: `build_volume` passes empty sizes.

## 4. What moved (measured on the merged model)

"Before" is `feature/accurate-arm-baseline` at 69e8ce15 (joint round 15 part 2, H2). "After" is this round merged onto it. Both are release builds.

### 4.1 Wrist strength (`atlas_forearm.rs`)

All three strength tests fail before and after. No window is loosened.

| Comparison | Before | After | Measured |
|---|---|---|---|
| `delp1996` flexion peak, N·m | 18.4 at −30° (+1.7 SD) | 20.1 at −30° (+2.1 SD) | 12.2 (3.7), at 40° of flexion |
| extension peak | 6.5 (−0.3 SD) | 6.3 (−0.4 SD) | 7.1 (2.1) |
| radial deviation peak | 7.5 (**−1.8 SD, fails**) | 9.4 (−0.8 SD, passes) | 11.0 (2.0) |
| ulnar deviation peak | 8.1 (−0.7 SD) | 7.3 (−1.0 SD) | 9.5 (2.2) |
| flexion at 40° of flexion | (not reached) | 16.5 (+1.16 SD, **fails**) | 12.2 (3.7) |
| `holzbaur2007mom`, five men: mean ratio flexion / extension | 0.78 / 0.48 | 0.86 / 0.45 | window 0.9–1.1 (fails both) / 0.45–0.7 |
| every isometric study of men, weighted mean SD: extension, flexion, ulnar, radial | −1.65, +0.70, +0.01, −1.42 | −1.83, +1.27, −0.68, −0.44 | each within ±1 |

- Radial deviation comes into its window. The radial extensors grow: ECRL ×1.30, and APL shrinks ×0.66, but FCR ×1.39 and the thumb's long muscles add.
- Flexion grows further above the measurements, mainly from FDP ×1.49, FPL ×2.75 and FCR ×1.39. Flexion was already failing.
- Extension and ulnar deviation lose a little, from EDC ×0.86, ECU ×0.90 and FCU ×0.94.
- `wrist_strength_compared_with_measurements` now stops at flexion at 40° (+1.16 SD) instead of radial deviation. Ulnar (−1.0) and the flexion peak (+2.1) would fail after it.
- `fibre_lengths_stay_within_reach…` fails before and after (PL 0.372, ECRL 0.355). Volume does not enter it.

### 4.2 Moment arms

Unchanged, as expected for a change of volume only.

- `carpus_round2`: FCU 13.4 and 14.3 mm in flexion, 13.3 and 14.2 mm in deviation (`garland2018` 11.7 (4.2)), before and after.
- All 12 of Garland's moment arms are within 2 SD (`carpus_round3`, `atlas_forearm` moment-arm tests pass).
- The ulnar-deviation breakdown of `carpus_round2` changes only in forces: peak flexion 20.8 → 22.6 N·m, ulnar 16.9 → 16.6 N·m at 20° (every muscle fully active).

### 4.3 Grip and the grasp

- **Grip** (`grip_strength_…`, measured 402.1 (131.4) N, `mcfarland2023` after `odriscoll1992`): strongest 377 → **444 N** at 80° of extension (−0.19 → +0.32 SD). At 40° of flexion 284 → 336 N (337 N on the final merge), 24 % weaker (27 % measured). Passes. Quotes re-pinned (379/285 quoted before).
- **The grasp lab, worked example** (2 kg, μ 0.45, least squeeze 21.8 N):
  - FDS 27.2 → 18.3 N, FDP 26.5 → 38.9 N, interossei 14.5 → 9.6 N;
  - 2.74 → 2.92 N of FDS + FDP per newton held;
  - strongest squeeze with the wrist straight 326 → 384 N.

  At the margin of 1.67 it is 4.88 N per newton (4.87 on the final merge). Quotes re-pinned.
- **The arm's grasp tests** (`grasp.rs`):
  - for 2 kg held still, FDS 37.2 → 25.1 N and FDP 36.3 → 53.3 N; FDP:FDS 0.98 → 2.12 (1.6 measured in vivo, `kursa2005`); 3.75 → 4.00 N per newton held;
  - the 2 kg curl: FDS + FDP 34.5–127.6 → 34.5–133.8 N; welded 31.9–37.0 → 38.6–43.6 N.

### 4.4 New failures this round causes (not loosened)

1. **`grasp.rs::a_held_weight_needs_a_squeeze_the_finger_flexors_make`.** It asks 4.00 N of FDS + FDP per newton held. R18e's derived band is 1.5–3.9, with `kursa2005` at its top.
   - The model's own FDP:FDS window was 0.9–1.1. It is re-pinned to 2.0–2.25 with a comment, and checked first.
   - The cause is least squared activation, which loads each muscle as the square of its strength. FDP is now the stronger, 600 N against 506 N for both parts of FDS.
2. **`grasp.rs::the_arm_curls_two_kilograms_held_by_friction`.** The welded hand's flexors (38.6 N) now carry more than the grip law's least with the forearm raised (34.5 N). The test expects the law to carry more. This is a property of the model, not a measurement. It is left failing with a comment for the grasp lane to judge.

**The causes, like-for-like first.**

- **The band in item 1.** R18e section 7.3 derives it.
  - Its upper edge, 3.9, is `kursa2005`'s fingertip press (FDP 2.4 + FDS 1.5 N per newton, 15 patients, load at the distal phalanx). That is the condition that needs the most tendon force per newton.
  - Its lower edge, 1.5, is an assumption: a hook grip with the load near the joints.
  - A handle held across the palm and fingers should need no more than a fingertip press. So the comparison is not unlike in a way that excuses the model: a handle needing 4.00 is a real excess. It is not loosened.
- **What moved it.** The squeeze (29.8 N) and the knuckle moment (1.01 N·m) are set by the grip law and do not change. Only the sharing does.
  - Least squared activation loads each closer in proportion to its strength squared times its lever.
  - FDP is now 1.49 times its atlas size, and FDS 1.01. So the moment moves off the lumped interossei (19.8 → 13.2 N) onto the long flexors (73.5 → 78.4 N).
  - If the interossei took nothing, the long flexors would carry M / (W r̄) ≈ 1.01 / (19.6 × 0.012) ≈ 4.3 N per newton. The band's edge is therefore within the sharing's reach whatever the volumes.
  - So the failure is the lumped grasp's sharing rule meeting the measured FDP. It is not a wrong volume: FDS and FDP are at their measured proportion (section 4.6).
  - H2's digits, where each tendon is set by its own joint's equilibrium, are the like-for-like model for Kursa's press. There FDP is too *low* (1.64 against 2.4).
- **The welded hand in item 2.** In the welded run FDP's force is constant through the curl: 13.3 N before and 19.9 N after, ×1.50, which is FDP's factor of 1.49. So it is a fixed fraction of FDP's strength (inferred from the constancy and the ratio; not traced in the code). The welded fingers do not move, so that tension changes only with FDP's size. The law's least, 34.5 N, is set by the squeeze and does not change (34.5 before). The assertion therefore compares a strength-proportional tension with a load-set one. Neither is a measurement.

Re-pinned model quotes, each with its earlier value in a comment:
- `atlas_shoulder` held-kilogram runs: stray 0.37 → 0.42° and 0.30°; 8.92 → 8.87 J and 9.38 → 9.32 J. The wrist's deviation strays most.
- `real_elbow` curl:
  - 8.637/8.723 → 8.575/8.669 J; 881/2018 → 889/2121 steps;
  - overlap 19.6 → 17.3 %; peak 490 → 476 N (ulna 443 → 419, radius 61 → 67 N); hold 263 → 261 N;
  - 25.0 → 24.3 and 13.4 → 13.3 times the weight.
- `tissue_muscles`: total body volume 686.7 → 694.3 cm³.
- `arm_catchup`: the grasp and grip quotes of section 4.3.

### 4.5 Elbow strength and the line-model curl

- **Frey-Law** (`strength_refit`, `atlas_arm`): flexion at 15° −1.81 → −1.79 SD, at 40° −1.02 → −1.00 SD. Extension changes within 0.03 SD. Both pass.
- **Holzbaur's five men, elbow:** flexion M1 60.7 → 61.2 N·m, similar for the others. ECRL (×1.30), FCR and PL cross the elbow.
- **The line-model curl** (`atlas_lift`): fibre work 8.637 → 8.575 J (rigid), 8.790 → 8.746 J (stretchy). Passes.

### 4.6 FDS against FDP (the lead's question from H2, item 7)

H2 found the long flexors' totals FDS 501 > FDP 403 N, against `holzbaur2005`'s 227 < 294 N. That was the base, at the atlas volumes. Under the share rule:

| | FDS (both parts) | FDP | FDP / FDS |
|---|---|---|---|
| Model volume, cm³ | 65.12 | 80.39 | **1.234** |
| `holzbaur2007vol` mean volume, cm³ (MRI, n 10, 5 F and 5 M, 28.6 y) | 74.2 (27.4) | 91.6 (39.3) | **1.234** |
| Model peak force, N | 506.3 | 600.4 | 1.186 |
| `holzbaur2005` compartment totals, N (the published model's table; its cadaver basis is Lieber et al. 1992, n not read here) | 226.6 | 293.8 | 1.297 |
| `holzbaur2007vol` PCSA, cm² (volume over a normalised fibre length) | 6.0 (1.9) | 8.4 (3.2) | 1.40 |

- **The share rule puts the two volumes exactly at their measured proportion**, so this round fixes the inversion H2 found: FDP now exceeds FDS.
- The remaining gap between the force ratio (1.19) and the published 1.30–1.40 comes from the fibre lengths. The model keeps the published table's lengths, FDS 7.5 cm and FDP 7.9 cm, so FDP's longer fibres give it less PCSA per cm³. Changing fibre lengths is outside the share rule.
- **The absolute totals.**
  - The model's 506 and 600 N are 2.2 and 2.0 times `holzbaur2005`'s table. That table is a published model's force set from cadaver PCSAs, not a measurement of living strength.
  - The share rule's measured basis is living young adults' volumes. The model's volumes are 0.88 of their means (FDS 65.1 against 74.2 cm³, FDP 80.4 against 91.6), because the set keeps the atlas man's elbow-set size.
  - The force then follows the model's fibre lengths (`holzbaur2005` Table 1, weighted: 7.5 and 7.9 cm) and its fitted specific tension, 58.7 N/cm².
  - **One measured disagreement in force, not volume:** `holzbaur2007vol` also prints in-vivo PCSAs. The model's FDS PCSA, 8.68 cm², is +1.4 SD above their 6.0 (1.9). FDP's, 10.18 cm², is +0.6 SD above 8.4 (3.2). Their PCSA ratio FDP/FDS is 1.40, against the model's 1.17.
  - Their PCSAs divide the same volumes by longer fibres: 74.2 / 6.0 implies 12.4 cm for FDS, and 91.6 / 8.4 implies 10.9 cm for FDP (our arithmetic; their scaling of fibre length to each subject's muscle length is in their Methods, not re-read here).
  - So the long flexors' extra strength comes from fibre length, which the share rule does not set. Taking `holzbaur2007vol`'s PCSA fractions as the share basis instead of volume would cut FDS most. That is a choice of rule for the owner, and it would differ from the elbow and shoulder sets.
- **Kursa's press (T-F1, `hand_h2.rs`), on the merge before H2c, did not change**: FDP 1.64 N per N (−1.1 SD of 2.4 (0.7)), FDS 2.13 (+0.6 SD of 1.5 (1.0)), FDP:FDS 0.77. It fails before and after on FDP. The press is statically determinate: each tendon's force is set by the equilibrium of the joint it alone crosses (FDP by the DIP, FDS by the PIP), so the totals do not enter. H2's report already says FDP follows 1/r_DIP.
- **H2's other tests.** H2's other two failures (Franko's curves; the index fingertip's largest forces) fail before and after.
  - The fingertip forces change in the last digit: palmar 12.6 N (27.9 (4.1) measured), medial 0.7 → 0.8 N, lateral 1.9 → 1.6 N, dorsal 1.0 → 0.9 N.
  - The resting curl as the wrist extends (passing) moves 0.7–3.8°: the DIP slope is 0.25 → 0.28 per degree (`su2005` 0.16).
- **On the final merge (H2c, these totals: FDS 506.3, FDP 600.4 N):**
  - **T-F1 Kursa's press passes:** FDP 1.98 N per N (−0.6 SD of 2.4 (0.7)), FDS 1.57 (+0.1 SD of 1.5 (1.0)), FDP:FDS 1.26 (`kursa2005`'s ratio of means 1.60). H2c's measured moment arms moved it. It is still independent of the totals.
  - **T-F2, `valerocuevas1998`'s index fingertip forces, fails:**
    - palmar 42.8 N against 27.9 (4.1), +3.6 SD, with the slips FDP index 114 N and FDS index 97 + 35 N;
    - medial 2.2 N against 22.9 (7.8); lateral 7.9 against 14.7 (4.8); dorsal 4.1 against 7.5 (1.5).
  - Palmar is the one result the long flexors' totals set. H2c computed 19.2 N with the slips at `holzbaur2005`'s compartment forces.
  - The measured value lies between the two. That is consistent with the PCSA excess above (FDS +1.4 SD of `holzbaur2007vol`'s in-vivo PCSA).
  - `hand_h2_grip.rs`: `pinch_between_the_thumb_and_the_index_against_the_norms` fails (H2c's, on the base too); the grip on the phalanges passes.

## 5. Files

- `crates/arm_builder/src/size_shares.rs`: adds `FOREARM_SET`, `Basis`, `ForearmSet`, `forearm()` and the test.
- `models/arm/spec.toml`: 21 `size` entries, each with a locator giving atlas volume, share, target, factor and the rule. FCU's is replaced.
- `models/arm/register/arm.toml` and `gaps.toml`: the 21 parameters. FCU's pooled sources are kept as unused candidates, and the other 19 are a one-source gap (rank 22).
- Generated by the builder: `arm.json`, `build-report.md`, `tissue.json`, `tissue-report.md`.
- Tests:
  - `atlas_forearm.rs`: the peak-force test recomputes the forearm set instead of FCU's pooled volume;
  - `grasp.rs`: the re-pin and the FAILING notes;
  - `atlas_shoulder.rs`, `real_elbow.rs`, `tissue_muscles.rs`: re-pinned model quotes;
  - `biomech_labs/tests/arm_catchup.rs`: the grasp and grip quotes.
- Book: `arm/anatomy.md` (21 forces in the path tables; FCU's volume); `muscle/whole-arm-1d.md` (the forearm step); `arm/grasp.md` (the re-measured worked example, strength, curl and FDP/FDS paragraph).

## 6. Tests and checks

**The model on this branch is identical to the baseline's** (`git diff feature/accurate-arm-baseline` touches no model, spec or source file). The baseline already carries the rule through tissue round 19. This branch adds only test re-pins, the grasp chapter's numbers and these documents.

**Workspace**, `cargo test --workspace` (debug), on the merge with af85a62f: **1,395 passed, 30 failed.**
- None of the 30 is new on top of the baseline: the baseline holds the same model. They are:
  - `atlas_forearm` 4: wrist strength ×3, fibre range;
  - `atlas_shoulder` 1: supraspinatus fibre range;
  - `grasp` 2 (section 4.4);
  - `hand_h2` 1 (T-F2);
  - `hand_h2_grip` 2 on that merge;
  - `biomech_labs` chapter numbers: `arm_catchup` 3 (`beside_the_bodies`, `bone_bending`, `held_tendons`), `arm_part` 9, `arm` 1 (`weight_curl`), `joints` 6, `interfaces_remesh` 1.
- On the final merge (61fa1595: joint round 16, H2c), the affected files were re-run in release:
  - `hand_h2` 8 of 9 (T-F2 fails), `hand_h2_grip` 3 of 4 (the pinch fails);
  - `grasp` 7 of 9; `atlas_forearm` 8 of 12; `arm_catchup` 10 of 13 after re-pinning the grip (337 N) and margin (4.87) quotes;
  - `carpus_round2`, `strength_refit`, `atlas_lift`, `atlas_arm` and `size_shares` all pass.
- The whole workspace was not re-run after that last merge: one debug run takes about three hours on the shared machine, and the branch's difference from the baseline is test quotes only.

- `size_shares` tests (elbow, shoulder, forearm): pass.
- `arm_builder --check`: passes.
- `arm_builder --volume --check`: **fails, on the base too**. `tissue-volume.json` differs from a fresh build with the baseline's own `spec.toml` and `arm.json` as well, so it was stale after joint round 15. It does not depend on this round's factors (`build_volume` passes empty sizes). It is left to the volume's owner (forearm F0): `crates/arm_volume` is not touched.
- `cargo clippy -p arm_builder -p biomech_arm -p biomech_labs --all-targets`: clean. rustfmt is applied to the changed files.
- `python3 tools/book/sources.py check`: passes (2139 sources, final merge).
- `./book/build.sh`: builds.
- `node tools/labcheck/labcheck.mjs`: 109 laboratories, 0 failed.
- Not run: the 2 kg tissue curl. ECRL's body grew, so it is the lead's to re-run.

## 7. For the lead and the owner

1. **Basis** (section 2): mean volumes, as R22b and the owner's ≈1.09. If fractions were meant, `Basis::Fraction` gives ×1.1224 and FCU 0.7268.
2. **FDP:FDS in the lumped grasp.** It is 2.12, against 1.6 in vivo. The held 2 kg asks 4.00 N per newton, just above R18e's band. The cause is the least-squared-activation sharing, not the volumes (section 4.6). Should the lumped grasp keep that sharing now that H2's digits exist?
3. **The welded hand against the grip law** (the second `grasp.rs` failure): a property of the model, for the grasp lane.
4. **Wrist flexion** is further above `delp1996` (+2.1 SD). The flexors' operating range, not their size, was already the known cause (`atlas_forearm` comments; R19c). The share rule makes the excess larger.
5. **FCU's heads** keep the atlas split. `liu2014`'s 34 : 66 is for when FCU gets bodies (R22b section 5.2).
6. **The long flexors' force against `holzbaur2007vol`'s in-vivo PCSA** (section 4.6): FDS is +1.4 SD, through the model's shorter fibres. Should the forearm set share PCSA (force) rather than volume? It would likely lower T-F2's palmar force, 42.8 N against 27.9 (4.1) (judged, not run).

## Sources

| Id | Used for |
|---|---|
| `holzbaur2007vol` | Table 2 mean volumes and fractions (10 young adults, 5 F and 5 M, 28.6 y, MRI) |
| `smeulders2010`, `greybe2013` | FCU's earlier pooled volume, now unused candidates |
| `delp1996`, `holzbaur2007mom`, `yoshii2015`, `seo2008`, `ikeda2025`, `ladelfa2015`, `plewa2016`, `decostre2015`, `freylaw2012`, `mcfarland2023`, `garland2018`, `kursa2005` | the comparisons of section 4 (unchanged registry entries) |

No new sources.
