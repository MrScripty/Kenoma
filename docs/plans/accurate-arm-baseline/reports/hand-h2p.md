# Hand round H2p: the three-jaw chuck like for like; H1's interossei on H2's rule; the thumb MCP's sideways range

Lane H, round H2p, 2026-11-30. Base: `feature/accurate-arm-baseline` at `1bf7a6d8` (H2o merged), fast-forwarded. Inputs read: `hand-h2o.md`, `hand-h2n.md`, `data-requests.md` 1.H2m–1.H2o and the roadmap. The lead's three decisions on H2o's questions were carried out.

One research helper searched for a measured three-jaw-chuck posture and for the thumb MCP's sideways range of motion. Its downloads are in git-ignored `local/research-data/h2p-helper/`, and none is committed. H2p checked every new citation against its Crossref record; two of the helper's working titles were wrong and are corrected in `reference/sources/hand-h2p.toml`.

**Labels.**
- *Measured*: a source's number, or a number this round's runs printed (`cargo test --profile measure`, or the scripts named).
- *Derived*: computed from measured numbers by a stated rule.
- *Judged*: no source gives it.

**Timing.** The CPU limit was 45 W throughout. No solver cost or wall time is compared.

**Terms.**
- **Three-jaw chuck** (Massy-Westropp's "3-point" or palmar pinch): the thumb's pad against the index's and the middle finger's pads together.
- **Pulp pinch** (its "2-point", the model's "tip" pinch): the thumb's pad on the index's pad.
- **Collapse motion**: H2m's Farkas certificate. It is a virtual motion along which no muscle with capacity lengthens while the pinch's load does work.
- **Model-own pin**: a regression window that holds the model's own earlier output, not a measurement.

## Summary

| Task | Outcome |
|---|---|
| 1. The three-jaw chuck | **Built and adopted as the palmar test (like for like).** The thumb's pulp presses one flat jaw. The index's and middle finger's pulps press the other, side by side, 10 mm across. The load is shared equally between the two fingers (`baudbovy2001`, abstract). All fourteen coordinates of the three digits are balanced. The two-digit palmar assertion is replaced. |
| 1. Its posture | **Gathered joint by joint; no study measured the whole chuck.** Thumb MCP flexion is from `gryson2023`'s maximal palmar pinch on a pinch dynamometer (141 men, 159 women), with the sexes weighted equally. The IP is from `curran2019`'s tripod (5 M, 5 F, submaximal). The CMC is `cooney1981`'s tip pinch (9 M, 10 F; the model's frame). MCP abduction is `goislard2014`'s (10 men). The index and middle are `shimawaki2020`'s 10 mm tip pinch (10 men; the middle judged equal to the index). |
| 1. Result | **0.67 kg, −2.98 SD; fails.** At the gathered posture the pads are 56.9 mm from meeting. The SD-weighted least change meets them only with the CMC at its flexion stop (35.5°) and the MCP at its new abduction end (18.7°). It also needs the CMC's abduction 1.9 SD from Cooney's and the middle finger 1.6 SD radially. Unrestrained it holds nothing: the collapse motion is the CMC flexing while the MCP adducts. With the CMC free, the deflection loop stopped at its 30-round cap without settling. Varying the judged parts (gap 0 or 20 mm, a middle share of 0.3 or 0.7, `curran2019`'s CMC) gives 0.64–1.42 kg. Every variant fails, and every one leans on the CMC's flexion stop. |
| 2. H1's lumped interossei | **Adopted (derived; `tools/research/h2p/h1_interossei.py --check`).** The PCSA is the sum of H2's seven interossei, 6.71 → 9.20 cm² (394 → 540 N). The optimal fibre is their PCSA-weighted mean, 25 → 32.0 mm. Fibre and PCSA come from the same Jacobson data on the same rule. |
| 2. What moved | The default grip: strongest 406 → 434 N (+0.24 SD of 402 (131) N). At the self-selected 35° of extension 386 → 415 N (+0.10 SD). The held-wrist grip at neutral is 307 → 335 N. |
| 2. Squeeze test | **`a_held_weight_needs_a_squeeze_the_finger_flexors_make` now passes:** 3.94 → 3.62 N of FDS + FDP per newton, against R18e's derived band of 1.5–3.9. It passes because measured anatomy removed an undersized lump, so by the fault-pass rule it is not a fault pass. Caveat: the share is set by least squared activation on a lumped joint, and FDP:FDS is still 2.30 against the measured 1.6. |
| 2. Still failing | The like-for-like wrist-flexion tests: `mogk2003` 13.4 → 12.3 % (44 % measured) and `bhardwaj2011` 6.2 → 5.7 % (46 %). |
| 2. Re-pinned | Only model-own pins, with comments. In `arm_catchup`: the grasp worked example and the grip chapter quotes. In `real_elbow`: the grasped energy table. In `atlas_shoulder`: three whole-arm runs with the kilogram held in H1. |
| 3. New failure (construction) | `hand_h2k`'s path continuity check: FPB's two heads jump 1.6 mm near full MCP flexion at 17.8° of abduction, a corner only the wider range reaches. No pinch reaches it. Left failing. |
| 3. Thumb MCP sideways range | **Derived: −15.6° (adduction) to +18.7° (abduction).** It was a judged ±10°. No living adult study gives the two directions apart. The active arc is the subject-weighted mean of `hamann2014` (32°, 9 F, 9 M) and `tanaka2024` (39 (9)°, 18 hands), 34.3°. It is split as `engelhardt2016`'s passive child ranges split (radial 30, ulnar 25). The sexes cannot be weighted equally, because neither arc is split by sex. |
| 3. Pinches after it | **Tip 0.21 kg, −2.59 SD** (was 0.24, −2.58). The measured 13.5° of MCP abduction is no longer clamped: the pads meet with it at 17.3° (+0.31 SD). The contact is 52° round the thumb's pad (54° before), and the sideways demand falls from 40.3 to 35.8 mm/N (`goislard2014`'s is 25.7). The muscles' sideways capacity there is lower (+0.81 against +0.91 N·m). The CMC is at 12.2°, inside its range, with no collapse motion. **Key** is unchanged at 0.71 kg (−3.29). |
| Default | **H1 stays the default**, now with the lump on H2's rule. H2 stays staged. |

## 1. The three-jaw chuck

### 1.1 What was searched (helper; read depth in the sources table)

| Source | Read | Subjects (sex) | What it gives | Used |
|---|---|---|---|---|
| `gryson2023` | full (accepted manuscript) | 141 M, 159 F, 18–40 y | Maximal tip, palmar (tripod, by its trial registration) and key pinch on a pinch dynamometer. Thumb MCP flexion by goniometer during the press. Palmar, dominant hand: men 10 (19)°, women 0 (18)°. | thumb MCP flexion, 5.0 (19.2)° (sexes equal) |
| `curran2019` | full | 5 M, 5 F, 28 y | Submaximal tripod pick-up, motion capture, thumb only. At task achievement: IP −12 (7)°, MCP 14 (6)°, CMC flexion 36 (5)°, abduction 9 (5)°. The CMC is the metacarpal on the hand, not on the trapezium. | IP; CMC as a cross-check only |
| `baudbovy2001` | abstract | not read | In a tripod grasp the thumb's force points midway between index and middle, and their forces are mirror-symmetric. | equal shares |
| `arauz2017` | abstract | 5 | Maximal chuck on a pinch meter, motion capture of the index; numbers not in the abstract | lead (data request) |
| `lee2016jung` | abstract | 10 | Three-finger pinch of 2–8 cm objects, every joint | lead (data request) |
| Lin HT et al. 2011 (Clin Biomech 26:371) | abstract | 16 | Thumb in three planes during ADLs, a "palm pinch" | lead |
| Jarque-Bou 2019, Brackertz 2026, RGB-HJK dataset | helper | | synergies only; patients; MediaPipe | no |

No source measured the chuck's every joint. Already ruled out by H2o: `goislard2014` (a pulp pinch only), `vigouroux2011width`, `nataraj2013a`/`b`, `nataraj2015`, `shimawaki2020` (its index is used here), Domalain 2011, `halilaj2014`.

### 1.2 The posture and the contact (`crates/biomech_arm/tests/hand_h2_grip.rs`, `CHUCK`, `CHUCK_GRIP`)

| Coordinate | Value, mean (SD) | Source | Label |
|---|---|---|---|
| Thumb CMC flexion, abduction, pronation | 28.0 (13), −18.2 (10), 18.7 (9)° | `cooney1981` tip pinch (Cooney's frame, the model's) | measured; judged transfer (a tip pinch, not a chuck) |
| Thumb MCP flexion | 5.0 (19.2)° | `gryson2023` palmar pinch, men 10 (19), women 0 (18), the mixture with equal weights | measured, like for like (maximal, a gauge, both sexes) |
| Thumb MCP abduction | 13.5 (12.1)° | `goislard2014` maximal pulp pinch | measured; judged transfer |
| Thumb IP | −12 (7)° | `curran2019` tripod | measured; submaximal |
| Index MCP, PIP, DIP | 48.4 (7.6), 48.5 (12.6), 40.7 (11.1)° | `shimawaki2020` 10 mm cylinder (SE × √10) | measured; light tip pinch |
| Index MCP deviation | 0 (8.3)° | none (SD `goislard2014`'s) | judged |
| Middle finger, all four | as the index | none | judged |
| Jaws' gap | 10 mm | `shimawaki2020`'s cylinder (Massy-Westropp's gauge gap is not printed) | judged |
| Middle finger's share | 0.5 | `baudbovy2001` (abstract) | measured (direction of forces); the share is inferred |

**The geometry** (`chuck_across`). The index's and middle's pulp balls touch one flat jaw, so its normal is square to the line through their centres. The thumb's ball touches the parallel jaw, the gap away. A held object or a gauge balances only if the thumb's push meets the fingers' jaw where their two pushes' resultant does. With the middle taking `s` of the load, that point is `s` of the way from the index's contact to the middle's. The search then meets the thumb's centre at that point plus the gap and two pads' thicknesses along the normal.

**The LP.** `Contact` now holds any number of fingers with shares. In the chuck the index is pushed by 0.5 P and the middle by 0.5 P along the jaws' normal, and the thumb is pushed back by P. The muscles balance all fourteen coordinates. The tip and key pinches use the same code with one finger. The collapse export writes the fourteen coordinates.

### 1.3 Result (measured, measure profile)

- At the gathered posture the pads are 56.9 mm from meeting, and the contact's line is 39° from the thumb pulp's centre.
- **The search's change, in the gathered SDs:**
  - thumb: CMC flexion +0.57, abduction **+1.90**, rotation −0.19; MCP flexion **+1.04**, abduction +0.43; IP +0.30;
  - index: −0.71 / +0.06 / −0.34 / −0.02;
  - middle: +0.53 / **+1.60** (radial deviation, 13.3°) / +0.69 / +0.32.
- **Where it ends.** The CMC is at 35.5°, **its flexion stop**. The MCP abduction is at 18.7°, **the new range's end**.
- **The contact** is 40° from the thumb pulp's pole, 64° from the index's and 60° from the middle's.
- **The pinch:**
  - without the CMC's restraint, **0 N**;
  - with the CMC's moment posed, 5.5 N (0.56 kg);
  - with the CMC free, **6.5 N = 0.67 kg, −2.98 SD** of 7.50 (2.29) kg. That run stopped at the 30-round cap; the CMC's abduction yielded +22.6° (2.26 of Cooney's SD) and its flexion carried −0.30 N·m.
- **At the norm's 73.5 N** the thumb MCP sideways balance asks +2.41 N·m and the muscles give +0.41 (5.9× short). CMC flexion asks +5.49 and they give +3.92 (1.4× short).
- **Holding one coordinate** (a diagnosis): holding the MCP abduction lifts the pinch to 13.8 N, the CMC flexion to 5.5 N, the MCP flexion to 3.1 N. Every other coordinate gives 0.
- **Collapse analysis** (`pinch_collapse.py` on the exported balance): there is a collapse motion. In it the CMC flexes +0.38, abducts +0.17 and rotates +0.15, the MCP flexes −0.14 and adducts −1, and the IP flexes −0.18. The load does +9.66 mm/N of work along it. It is H2m's pattern, the same as the key pinch's.

**Sensitivity to the judged parts** (temporary edits, not committed; with the CMC free):

| Variant | Pinch | Where it meets |
|---|---|---|
| as built (gap 10 mm, share 0.5, Cooney's CMC) | 0.67 kg (30-round cap) | CMC flexion stop, MCP abduction end |
| gap 0 | 0.86 kg | same |
| gap 20 mm | 0.68 kg | same |
| middle share 0.3 | 0.83 kg (contact 99° off the thumb pad's pole after deflection: on the nail's side) | same |
| middle share 0.7 | 0.64 kg | same |
| `curran2019`'s CMC (36, 9°; another frame) | 1.42 kg | same |

Unrestrained, every variant holds 0 N. So the chuck's failure does not rest on the judged gap or share. It rests on the gathered posture: no one study holds the three digits together, so the pads meet only at the CMC's stop. The chuck stays an honest failure. The fix is a measured whole-hand chuck (`arauz2017`, `lee2016jung`; data requests).

### 1.4 Where the chuck still differs from the norm's protocol

- **Subjects:** the posture comes from five studies (n 10 to 300; only `gryson2023` has both sexes at maximal effort on a gauge). The norm is 250 men and 270 women aged 18–25, pooled with the sexes weighted equally.
- **Gauge:** Massy-Westropp's spring gauge has no printed jaw gap (the 10 mm is judged). Gryson used a "Jamar" pinch dynamometer.
- **Trials:** one per pinch in the norm, versus best of three (Goislard) and task achievement (Curran).
- **Shares:** equal, from the direction of the forces (`baudbovy2001`, abstract). No study printed the share on a gauge.

## 2. H1's lumped interossei on H2's rule

### 2.1 The rule (derived; `tools/research/h2p/h1_interossei.py`)

| H2 line | PCSA cm² | Optimal fibre mm |
|---|---|---|
| first dorsal interosseous (`nishikawa2024`, living) | 2.36 | 38.0 |
| first palmar interosseous | 0.95 | 30.2 |
| second dorsal | 1.74 | 29.7 |
| third dorsal | 1.27 | 30.2 |
| second palmar | 0.84 | 30.8 |
| fourth dorsal | 1.23 | 30.3 |
| third palmar | 0.81 | 27.8 |
| **H1's lump** | **9.20** (sum) | **32.0** (PCSA-weighted mean, keeping their summed volume) |

These are H2o's values: Jacobson × 2.2/2.7, pooled 9 : 1 with `mirakhorlo2016`, × 1.573, and the first dorsal interosseous at `nishikawa2024`'s living size. The lead's item named the PCSA. The fibre length (25 mm, Jacobson's interossei on 2.2 µm) follows the same rule because it is the same data. The two were changed together; their separate effects were not run. Sex cannot be weighted equally: Jacobson does not report it and Mirakhorlo's donor is a woman. The lever (6.6 mm), the path and the middle-of-range slack rule are unchanged. The builder's provenance no longer calls the sum "cadaver".

### 2.2 Every test that reads H1 (measure profile; base `1bf7a6d8`, run on this branch before the change)

| Test | Base | H2p | Verdict |
|---|---|---|---|
| `grasp::a_held_weight_needs_a_squeeze_the_finger_flexors_make` (R18e's band 1.5–3.9 N/N, `kursa2005` at the top) | 3.94 (fails) | **3.62 (passes)**. The interossei take 15.3 → 26.5 N, FDS 23.4 → 21.5, FDP 53.8 → 49.5 N; FDP:FDS 2.30 (pinned window 2.2–2.4) | passes; caveat above |
| `grasp::grip_with_the_wrist_held_by_its_own_muscles_against_mogk2003` | neutral 307 N (−0.14 SD), 45° loss 13.4 % | neutral **335 N (+0.14 SD)**, loss **12.3 %** (43.6) | fails (honest) |
| `grasp` grip curve (printed) | strongest 406 N at −80° (+0.03 SD), 332 N at 40° | **434 N (+0.24 SD), 360 N** | |
| `grasp` curls (2 kg, grip law; the heavier object; constant squeeze) | FDS + FDP 26.3–125.2 N, wrist up to 171.3 N, elbow 474.2 N; interossei 6.5–26.2 N; least margin 1.586 | 24.5–114.8 N, wrist 161.2 N, elbow 471.6 N; interossei 9.9–44.8 N; margin 1.586 | pass (unchanged outcomes) |
| `arm_catchup::grip_strength_against_measurement_and_the_flexed_wrist` (`odriscoll1992grip`; `bhardwaj2011`) | 386 N (−0.12 SD); 6.2 % | **415 N (+0.10 SD); 5.7 %** (46.3) | fails (the flexed wrist) |
| `arm_catchup::grasp_reproduces_the_worked_example` (model-own) | FDS 17.1, FDP 39.3, interossei 11.2 N, 2.88 N/N, strongest 363 N; 4.80 N/N with S 1.67 | FDS 15.7, FDP 36.1, interossei 19.4 N, 2.64, 392 N; 4.41 | **re-pinned** (comment) |
| `arm_catchup::grip_strength_as_the_grasp_chapter_quotes_it` (model-own) | 406 / 332 N | 434 / 360 N | **re-pinned** (comment) |
| `real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` (model-own, grasped) | 10.901 J, 896 / 2238 steps, overlap 22.8 %, peak 407 N (ulna 383, radius 37), 20.7×, 10.191 J, 2.4 / 16.2 mJ | 10.902 J, 897 / 2214, 22.3 %, 404 (381, 36) N, 20.6×, 10.192 J, 2.5 / 16.0 mJ | **re-pinned** (comment). FDS and FDP, which cross the wrist and (FDS) the elbow, carry less. |
| `strength_refit`, `tendon_friction`, `atlas_lift`, `proved_properties`, other `real_elbow` tests | pass | pass | |
| `hand_h2_curl` (ignored; H2's curl) | fails at t = 0 (FDS ring at its ceiling) | not affected (H2 does not read H1) | |

No measured test was loosened. The re-pins are model-own pins, each with a comment giving its old values.

## 3. The thumb MCP's sideways range

### 3.1 The sources (helper; read depth in the table at the end)

| Source | Subjects (sex) | Method | Number | Use |
|---|---|---|---|---|
| `hamann2014` | 18 controls, 9 F, 9 M | surface markers, active opposition–reposition | MCP abduction–adduction arc 32°; no sex effect | arc |
| `tanaka2024` | 9 volunteers, 18 hands (2 M, 16 F), 48.5 y | OptiTrack, active circumduction | arc 39 (9)° | arc |
| `engelhardt2016` | 27 control thumbs of children (8 girls, 19 boys) | passive stress | ulnar 25 (10–45)°, radial 30 (10–55)° | the split between directions |
| `cooney1981` | 19 (9 M, 10 F) | biplane radiographs, tasks | arc used 19 (8.8)° | not a range (a check) |
| `goislard2014` | 10 men | maximal pulp pinch | 13.5 (12.1)° of abduction | inside the new range |
| `shaftel2015`, `bean1999thumb` | cadavers | under load | 14–18° (direction for Shaftel not settled); 18° radial | checks |
| `malik2009` | 100 people | valgus stress | side-to-side differences only | lead |
| Li & Tang 2007; Tang 2008; Shaw & Morris 1992; Hirsch 1974 | | | closed, or flexion only | not read |

### 3.2 The derivation (derived; `models/arm/spec.toml [hand.thumb]` comment)

- **Arc** = (18 × 32 + 9 × 39) / 27 = 34.3°, weighting the two studies by subjects. Neither study splits by sex, so the sexes cannot be weighted equally. Hamann's own sample is balanced and found no sex effect.
- **Abduction** (radial deviation of the phalanx, the model's +) = 34.3 × 30/55 = **18.7°**.
- **Adduction** = 34.3 × 25/55 = **15.6°**.
- The split uses children's passive ranges for adults' active arc (a stated assumption).
- `goislard2014`'s 13.5° is now inside the range. The cadaver values, 14–18°, agree with the ends.
- The joint's passive law keeps its chosen walls beyond the range, and the pinch LPs leave the MCP's passive moment out. So only the postures move.

### 3.3 The pinches and the collapse analysis after it

| Pinch | H2o | H2p | Notes |
|---|---|---|---|
| Tip (pulp; `goislard2014` posture) | 0.24 kg (−2.58); MCP abduction held at +10°; contact 54° / 76°; 40.3 mm/N sideways | **0.21 kg (−2.59)**; MCP abduction 17.3° (+0.31 SD); every joint within 0.45 SD; contact 52° / 74°; 35.8 mm/N | No collapse motion; 2.02 N held unrestrained. CMC at 12.2°. The index's extensors bind first (ED 32/32, EI 35/35 N); holding an index coordinate lifts it to 3.4 N. At the norm's 56.9 N the MCP sideways balance asks +2.04 N·m and the muscles give +0.81, 2.5× short. |
| Palmar (chuck) | 0.80 kg, two digits (not like for like) | **0.67 kg (−2.98)**, three digits | section 1.3 |
| Key | 0.71 kg (−3.29) | **0.71 kg (−3.29)** | MCP abduction 0.6°, untouched by the range. Collapse motion as before; held only at the CMC's flexion stop (7.0 N posed). |

The wider range lets the tip pinch keep its measured abduction. This turns the thumb's pad towards the index: the contact moves 2° and the sideways demand falls 11 %. But the muscles' sideways capacity in the new posture is 11 % lower too (+0.81 against +0.91 N·m), and the index binds sooner (3.4 against 4.1 N with an index coordinate held). So the pinch falls 0.03 kg. It is still an honest failure, without a stop.

## 4. Tests and checks

All runs used the measure profile at 45 W.

**Workspace on the base** (`1bf7a6d8`, before any change): 1,508 passed, 33 failed, 128 ignored. The 33 are H2o's 33 by name.

**Workspace on this round's model** (commit `668f3662`): 1,505 passed, 36 failed, 128 ignored. Against the base:
- **No longer failing:**
  - `grasp::a_held_weight_needs_a_squeeze_the_finger_flexors_make` passes (section 2.2);
  - `hand_h2_grip::pinch_between_the_thumb_and_the_index_against_the_norms` is renamed `the_thumbs_pinches_against_the_norms`, and fails (tip 0.21, palmar chuck 0.67, key 0.71 kg).
- **New failures:**
  - `hand_h2k::every_hand_path_is_continuous_over_every_joint_it_crosses`: 2 breaks. FPB superficial and deep jump 1.611 mm between MCP flexion 59.40° and 59.65° at 17.8° of MCP abduction. The pulley's two points, 4 mm either side of the MCP, pass each other there, the corner the widened range opens. This is a construction check, not a measurement. No pinch reaches the corner (pinch MCP flexion 5.8–25°). Left failing; the fix is to hold FPB's tendon where its sesamoid and insertion hold it.
  - Three `atlas_shoulder` chapter-quote tests that hold the kilogram in H1. All model-own; **re-pinned** with comments:
    - held kilogram to a target pose: stray 0.40 → 0.35°, end 0.07 → 0.05°, ECRL / ECRB 0.19 / 0.12 → 0.16 / 0.10;
    - stretching tendons: 0.43 → 0.44°, 0.02 → 0.01°;
    - tendons at slack length: ended 1.23 → 0.48°, strayed 12.35 → 11.72°. The window moved with it; its floor stays at 0.2°, above the 0.11° the stretched reckoning reaches.
- **After the re-pins** (`arm_catchup` and `real_elbow` re-pinned before the run; the `atlas_shoulder` tests re-run): 1,508 passed, 33 failed, 128 ignored.
- **The 33 failures, by name and cause:**
  - H2o's 33, less the squeeze test, plus the path check.
  - `atlas_arm` ×3 (Frey-Law; Pinter ×2); `atlas_forearm` ×7; `atlas_shoulder` ×1 (`shoulder_fibre_lengths_over_the_ranges_of_motion`).
  - `carpus_round4` (ECU); `carpus_round5` (FCU at 20°); `carpus_round6` ×2; `flexor_sharing` ×4.
  - `grasp` ×1 (`mogk2003`, 12.3 %); `arm_catchup` ×1 (`bhardwaj2011`, 5.7 %).
  - `hand_h2` (T-F2); `hand_h2_grip` ×5 (pinches, T-P3, T-P4, T-P5, `valerio2024`); `hand_h2k` ×1 (the path check).
  - `joint_round20` ×2; `nerves` ×2; `kenoma_desktop::headless::every_lab_renders_as_a_whole_window` (environmental).

**Other checks** (before the hand-back merge):
- `cargo clippy --profile measure -p biomech_arm -p arm_builder -p biomech_labs --all-targets -- -D warnings`: clean.
- `cargo fmt --all --check`: this round's files are clean. Other lanes' files `crates/arm_builder/src/elbow/seating.rs` and `crates/biomech/src/tissue/coupled.rs` already differ on the base and were not touched.
- `arm_builder --check`: passes. `--volume --check`: not run; the volume does not read the hand.
- `python3 -I tools/research/h2p/h1_interossei.py --check models/arm/spec.toml`: 0 differences. `tools/research/h2o/intrinsic_architecture.py --check`: 0 differences.
- `pinch_collapse.py` on the exported balances (seg-env Python): section 3.3 and 1.3.
- `python3 tools/book/sources.py check`: 2,519 sources ok, after `models/arm/register/arm.toml`'s two `grasp.intrinsic` entries were updated.
- `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched. `Grasp.lean` proves the grip law's bounds, which do not read the intrinsic's size.

**After merging the base** (`9e3521ff`: elbow ligament round LG1):
- **Conflicts:** the append-only ledger, book-pass and data-request files (both sides kept), and `real_elbow.rs`'s grasped energy table. That table holds model-own values. It was re-run on the merged model and re-pinned with both rounds' comments: 2,205 steps, 169 N and 8.6× holding, 2.1 and 15.8 mJ; the rest as H2p alone.
- `arm_builder --check`: passes.
- **Workspace** (measure profile, 45 W): **1,506 passed, 36 failed, 129 ignored.** That is this round's 33 plus LG1's three measured elbow failures, as its report gives them: `joints::the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured` (the posterior bundle at 8.60 % against 8.2 %), `joints::valgus_stiffness_of_the_joint_lies_within_the_measured_spread` (1.59 N·m/°) and `real_elbow::ligament_strains_follow_the_published_pattern_and_stay_below_failure` (150 % of failure strain). No other test changed outcome.
- `sources.py check`: 2,519 ok. `./book/build.sh`: built. labcheck: 113 laboratories, 0 failed.

**After merging the base again** (`e54ce7e2`: own-mesh stage 3, a variant; no conflicts):
- `arm_builder --check`: passes.
- `grasp`, `hand_h2`, `hand_h2k` and `hand_h2_grip`: the same failures by name, with the same pinches (0.21 / 0.67 / 0.71 kg). `arm_catchup`'s grasp quotes pass.
- The full workspace was not re-run after this second merge.

## 5. For the owner and the lead

1. **The chuck rests on the CMC's flexion stop at every variant tried.** The gathered posture is 57 mm from meeting, so the least change ends at the stop, as H2m found for the old pinches. Is a whole-hand chuck posture worth a library request (`arauz2017`, `lee2016jung`, both closed)? Or should the chuck be measured (new data)?
2. **The squeeze test passes now.** It moved because measured anatomy replaced an undersized lump, so it is counted. But it rests on least squared activation in a lumped joint (FDP:FDS 2.30 against 1.6). Should it stay counted? (Counted here; flagged.)
3. **The MCP's sideways split** uses children's passive ranges. A living adult study measuring abduction and adduction apart is a data request.

## Sources

**New** (`reference/sources/hand-h2p.toml`, every citation checked against Crossref): `gryson2023`, `curran2019`, `baudbovy2001`, `tanaka2024` (CC BY 4.0), `hamann2014`, `engelhardt2016`, `shaftel2015`, `malik2009`, `arauz2017`, `lee2016jung`.

**Used, already registered:** `goislard2014`, `shimawaki2020`, `cooney1981`, `massywestropp2023`, `bean1999thumb`, `jacobson1992`, `mirakhorlo2016`, `nishikawa2024`, `kalshoven2024`, `kursa2005`, `mogk2003`, `bhardwaj2011`, `odriscoll1992grip`.

**Read by the helper, not registered:** Lin HT et al. 2011 (Clin Biomech 26:371); Saldana et al. 1987 (J Hand Surg Br 12:256, cited by Gryson); Li & Tang 2007; Tang 2008.
