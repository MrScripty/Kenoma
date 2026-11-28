# Carpus round 4: extensor carpi ulnaris over the distal ulna and the carpus

Written 2026-11-28 by the carpus/line-model lane on `worktree-agent-a4a15aecedd1337c4`. The branch starts from `feature/accurate-arm-baseline` at 4ccca0cb (R26b merged). It was merged forward to a379fbce (R28a, documents only) and then to 969ffc55 (joint round 19), which did not re-seat the carpus (its re-seat was not adopted; section 6.3).

The brief had two tasks:
1. give extensor carpi ulnaris (ECU) its measured path over the distal ulna and the carpus, check it through forearm rotation, and re-run ulnar deviation strength, Garland's moment arms, wrist strength, grip and the hand tests;
2. apply a measured operating range of flexor carpi radialis (FCR) or palmaris longus (PL) if one exists, and otherwise report.

**Help and timing.** One research helper read the literature and was told not to fork; it did not. Its readings are marked "(helper)". Every run was made with the CPU at the 45 W limit, under machine loads of 16–31 from other lanes. No solver cost is quoted.

**Labels.**
- **Measured** marks a source's number.
- **Computed here** marks a number from this round's code or a scratch probe.
- **Derived** marks a value built from sourced values by a stated rule.
- **(judgement)** marks a reading that no source states.

## Summary

| Task | Outcome |
|---|---|
| 1a. ECU in its groove | **Done.** The held point on the ulna is moved into the measured groove on the back of the ulnar head: 40° from the styloid towards the radius (`nemeth2015`), over the subsheath's span (`shoap2024`). Deviation moment arm at the neutral forearm: **18.1 → 20.2 mm** (`garland2018` 23.7 (3.3): −1.7 → **−1.1 SD**). At 20° of ulnar deviation: 20.5 → 22.7 mm. |
| 1b. The carpal part | **Not changed.** No measured position of the tendon over the triquetrum, and no footprint on the fifth metacarpal, was found. The hold over the triquetrum already sits at `garland2018`'s MRI distance (section 2.3). |
| 1c. Through forearm rotation | **Fails, a new measured test.** The model's lever falls 2.9 mm from supination to pronation. `loren1996` (read in full) has it rise 7.2 mm, and `horii1993` (abstract) also rises (section 3). |
| 1d. Ulnar deviation strength | **Still fails**, barely moved: −1.16 → **−1.13 SD** (7.0 N·m at 20° against 9.5 (2.2)). Across studies the ulnar direction improves (−0.90 → −0.72). R26b's diagnosis overstated the lever's share (section 4). |
| 1e. The measured series | **Not one value.** `nichols2015` (8 arms, forearm neutral, read off its figures by the helper) gives about 17.5–19.5 mm. The measurements span 17.5–29.3 mm, so the brief's "23–29 mm in every measurement" does not hold (section 1). |
| 2. FCR and PL fibre range | **Not applied; reported.** `hauraix2018` (now read in full) gives FCR's in vivo optimal belly length, 0.955 (0.019) of its resting length with the wrist neutral. The forearm's rotation is not stated, and the model already agrees with it in supination (section 5). The check still fails on FCR (0.381) and PL (0.372). |

Commits: `e4ee4249` (builder, spec, model, register, sources, tests) and the merge of the base. The records follow in their own commit.

## 1. What is measured

### 1.1 Moment arms (mm; ulnar deviation and extension positive unless stated)

| Source | n, subjects | Forearm | Deviation | Flexion–extension | Read |
|---|---|---|---|---|---|
| `garland2018` Table 1, tendon excursion | 10 fresh-frozen, 8 F 2 M, 49.7 y | neutral | 23.7 (3.3) | −4.0 (0.9), extending | full |
| `garland2018` Table 1, MRI | the same | supinated | 23.0 (3.1) | −10.2 (3.2), extending | full |
| `loren1996` appendix, tendon excursion | 5 fresh cadaver arms, elbow 90° | pronated | 28.0 + 0.082x | 0.94 extending (as printed) | full (helper; page image checked) |
| | | neutral | 28 | 7.2 − 2.2e-3x² − 4.1e-9x⁵ extending | |
| | | supinated | 21 | 7.8 − 2.8e-3x² extending | |
| `loren1996` Table 2 | the same | neutral | peak 29.3 (SE 1.8) at 1° radial | peak 8.51 (1.00) at 7° extension | full |
| `nichols2015` Figs 3 and 7 | 8 fresh-frozen, 4 M 4 F, 62.3 y | neutral | about 19.5 at the neutral wrist; 17.5 (about 5.5) averaged | about 6.5–7.5 extending | read off figures (helper); a lead |
| `horii1993` | 7 fresh-frozen | | excursion 14 mm supinated → 17 pronated | excursion 10 mm neutral → 4 pronated | abstract |
| `tang1998` | 8 fresh-frozen | not stated | | 4.8 (1.9) mm excursion over 60° of extension; about 4.6 mm lever (helper's arithmetic) | abstract |
| `brand1993` via `gonzalez1997` Fig. 3 | | | 25 | 5.5 | figure read |

**Reading (judgement):**
- Pooled by number over the three tendon-excursion series with numbers (`garland2018`, `loren1996`, `nichols2015`), the neutral deviation lever is about 22.8 mm.
- Every source that turned the forearm has the deviation lever larger in pronation than in supination: `loren1996` by 7 mm, and `horii1993` by excursion.
- Every source has the extension lever larger in supination.

### 1.2 The path's anatomy

| Quantity | Value | Source | Read |
|---|---|---|---|
| Groove's place on the ulnar head | the styloid at 12 o'clock: 1 o'clock in 4 wrists, 2 o'clock in 2 (right wrists) | `nemeth2015`, 6 fresh-frozen forearms | full (helper) |
| The groove's side | on the back of the head, between the head and the styloid | `gray1918` | registered |
| Subsheath | ends 0.5 (0.8) mm proximal to the styloid's tip; reaches 10.2 (2.7) mm proximally; 8.9–9.0 mm wide | `shoap2024`, 12 fresh-frozen, 71 y | full |
| Groove depth | 1.34 mm (MicroScribe) | `shoap2024` | full |
| | 1.4 (SEM 0.1) mm, radius of curvature 7.0 mm (MRI, 60) | `iorio2014` | abstract |
| | 1.6 mm (MRI, 38) | `petchprapa2016` | abstract |
| | 2.2 mm (CT, 200) | `kohyama2017` | abstract |
| Tendon in its groove | about 51 per cent of its depth out of the groove | `toprak2018` (MRI, 100) | abstract |
| | centred in neutral and pronation, subluxed in supination | `petchprapa2016`; `boutin2013` (real-time MRI, 10 volunteers; full) | |
| Distal anchoring (zone III) | the retinaculum and its septa attach to the triquetrum on both sides of the tendon; the ulnar septum in 84 per cent | `omokawa2021` (50 wrists) | abstract |

**Not found:**
- any distance in millimetres from the ECU tendon to the capitate or the radioulnar midpoint, by forearm rotation;
- the tendon's position over the triquetrum;
- the size or position of its footprint on the fifth metacarpal.

## 2. The path, and what was built

### 2.1 Where the model's path was wrong

The probe numbers in this section are computed here, with a scratch probe that was not committed.

**The atlas draws the tendon over the styloid itself.** On the ulna, ECU is held where its subsheath ends (carpus round 3).
- At that level the atlas centreline lies 5.5° (humeral head) and 9.7° (ulnar head) round the forearm's axis from the styloid's tip, 13.1 and 9.1 mm from the axis.
- The groove lies 30–60° radial of the styloid (`nemeth2015`).
- The model ulna's own section shows it, as a dip of the surface to 5.6 mm from the axis between the styloid ridge (10 mm) and the head (7 mm).

**Where the lever was lost.** The probe split the path's deviation moment arm at the neutral forearm into its spans:

| Variant (probe; the real coupling unless stated) | Neutral deviation lever, mm |
|---|---|
| As built in carpus round 3 | 18.1 |
| Row fixed in deviation (the midcarpal span alone: triquetrum to fifth metacarpal) | 18.9 |
| Row turning with the whole deviation and no extension coupling (the span from the ulna to the triquetrum alone) | 15.5 |
| No row extension in deviation (`fe_per_rud` 0) | 18.9 |
| Hold over the triquetrum moved onto the hand, no wrap | 14.6 (7.8 at 20°) |
| Hold over the triquetrum removed | 24.1, but the flexion lever flexes (+2.8 against −4.0 measured) |
| Hold over the triquetrum as a tunnel along the bone (two held points 4–8 mm apart) | 15.2–18.1 |

**Reading (judgement):**
- Each span is a short chord across one joint, and the levers are smaller than the points' 22–23 mm distance from the axis.
- The ulnar span leans 12 mm from the palm side to the back over 15 mm of length, because the held point on the ulna sat over the styloid.
- The midcarpal span leans 8 mm towards the palm, to the insertion on the ulnar side of the fifth metacarpal's base.
- The measured coupling (the row extends 0.70° per degree of ulnar deviation) costs only 0.8 mm.
- The hold over the triquetrum is what keeps ECU an extensor at the neutral forearm. Without it the tendon flexes the wrist.

### 2.2 The groove placement (built; `crates/arm_builder/src/muscles.rs`, `in_ulnar_groove`)

A new spec option, `ulnar_groove`, places the held point in four steps:
1. It keeps the point's level along the forearm's axis: where the subsheath ends.
2. It turns the direction from the axis to the styloid's tip by `degrees_from_styloid`, towards the radius over the back of the head.
3. It reads the groove's floor as the outermost crossing of the model ulna's surface along that ray. This is averaged over the levels of the subsheath's span that the ray meets (5 of 11).
4. It places the tendon's centre `centre_above_floor_mm` beyond the floor.

| Setting | Value | Kind |
|---|---|---|
| `degrees_from_styloid` | 40.0 | measured, pooled by number: (4 × 30 + 2 × 60)/6 (`nemeth2015`) |
| `span_from_tip_mm` | [0.5, 10.7] | measured (`shoap2024`) |
| `centre_above_floor_mm` | 1.9 | derived: about half the tendon lies out of the groove (`toprak2018`), so its centre lies one groove depth above the floor; the depth is pooled by number from 1.34, 1.4, 1.6 and 2.2 mm (310 wrists). Three of the four depths come from abstracts (`gaps.toml`, rank 24). |

**Result** (from `build-report.md`):
- The floor is 5.55 mm from the axis, and both heads are held 7.5 mm from it.
- The humeral head's point turned 34.5°, and the ulnar head's 30.3°.
- The same placement could hold any tendon in a groove of the ulnar head. Without the option, every path is unchanged, bit for bit.

### 2.3 The carpal part: not changed

The hold over the triquetrum (carpus round 3) is kept on the proximal row, for two reasons:
- `omokawa2021` attaches the retinaculum's septa to the triquetrum on both sides of the tendon;
- the hold already sits 22.8 mm ulnar of the deviation axis at the plane through the capitate's head, where `garland2018` measured 23.0 (3.1) mm by MRI. The helper read that paper's MRI method in full: its distal point is taken in the transverse plane through the capitate's head.

The insertion is the atlas contact's centre, on the ulnar side of the fifth metacarpal's base, as `gray1918` describes it. No measurement contradicts either point, so neither was moved.

## 3. Through forearm rotation (new test, failing)

`crates/biomech_arm/tests/carpus_round4.rs`:
- `the_held_point_on_the_ulna_lies_in_the_groove_beside_the_styloid` passes: 40.0° from the styloid on the radial side, 7.5 mm from the axis.
- `ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996` **fails**. Each value is the mean over `loren1996`'s span of 10° radial to 15° ulnar deviation, with the elbow at 90° and the heads weighted by peak force. The SD of 4.0 mm is derived: SE 1.8 × √5.

| Forearm | Model before (probe) | **Model now** | `loren1996` | Now, SDs |
|---|---|---|---|---|
| Supinated, the model's limit (−85°) | – | 19.4 | 21 | −0.4 |
| Supinated 60° | 20.5 | 20.3 | 21 | −0.2 |
| Neutral | 18.1 | 19.6 | 28 | −2.1 |
| Pronated 60° | 15.8 | 17.1 | 28.2 | −2.8 |
| Pronated, the model's limit (+77°) | – | 16.5 | 28.2 | −2.9 |
| **Pronated less supinated** | −4.7 | **−2.9** | **+7.2** | |

`loren1996` does not state how far its forearms were turned.

**Why it fails (computed here; judgement on the anatomy).**
- The held point is fixed to the ulna. As the radius and the carpus turn round it in pronation, the point swings towards the palm against the carpus, and the span to the triquetrum leans across the wrist.
- The groove placement halves the point's distance from the axis (13.1 → 7.5 mm), which halves that swing, but it does not reverse the trend.
- **Not in the model, as possible causes:**
  - the radius's palmar glide on the ulnar head in pronation (the head lies dorsal in the notch in pronation: `matsuki2010`, joint round 17). The line model turns the radius rigidly about its axis;
  - the subsheath's distal part, which `omokawa2021` reports changes with pronation;
  - the tendon's angulation out of its groove in supination (`petchprapa2016`, `boutin2013`).
  
  No source gives any of these in millimetres.

**Flexion lever.** At the neutral forearm it is −5.3 mm (extending). That is `garland2018`'s −4.0 (0.9) at −1.4 SD; `loren1996` gives 7.2 and `nichols2015` about 6.5–7.5. The model's extension lever falls from supination to pronation, as measured.

## 4. Strength and the other tests (release; base 4ccca0cb against this round)

**Garland's 12 moment arms** (`atlas_forearm`): all within 2 SD, as before.
- ECU deviation is now −1.1 SD (was −1.7).
- ECU flexion–extension is −1.4 SD.

**Wrist strength** (`atlas_forearm`, `wrist_strength_compared_with_measurements`; fails, as on the base):

| | Base (R26b) | Now | `delp1996` |
|---|---|---|---|
| Ulnar deviation at 20° | 7.0 N·m, −1.16 SD | **7.0 N·m, −1.13 SD (FAIL, within 1 SD required)** | 9.5 (2.2) |
| Radial deviation peak | 9.4, −0.8 | 9.4, −0.8 | 11 (2) |
| Extension peak | 6.4, −0.3 | 6.4, −0.3 | 7.1 (2.1) |
| Flexion peak | 19.3 at −35°, +1.9 | 19.3 at −35°, +1.9 | 12.2 (3.7) at 40° |
| Weighted across studies (extension / flexion / ulnar / radial) | −1.87 / +1.14 / −0.90 / −0.51 | −1.79 / +1.13 / **−0.72** / −0.51 | |
| `ladelfa2015` ulnar, pronation / supination | −1.6 / −0.8 | **−0.6 / −0.9** | |
| `plewa2016` ulnar | −0.8 | −0.7 | |

**Where the ulnar moment at 20° comes from** (`carpus_round2`, all muscles fully active):
- ECU's two heads: 2.24 + 1.29 N·m at levers of 22.7 and 20.8 mm;
- FCU: 1.94 + 1.44 N·m at 14.0 mm;
- the finger and other muscles: 9.66 N·m of the 16.08.

**Why strength barely moved (computed here, judgement).**
- ECU gains about 0.3 N·m at full activation.
- Under the strength rule the result moves by 0.05 N·m. Raising both heads to `garland2018`'s 23.7 mm would add about 0.3 N·m more; even then the test would sit near −1.0 SD.
- So ECU's lever is not the whole shortfall, against what R26b concluded.
- The rest lies with FCU (14.0 mm at 20°, falling to −5 mm at 28°) and its short fibres (0.77 of optimal under load). R26b recorded that their intraoperative lengths are blocked by the passive wrist moment.

**The other suites** (release):

| Suite | Result |
|---|---|
| `carpus`, `carpus_round2`, `carpus_round3` | pass |
| `atlas_forearm` | `three_forearm_extensors_bend_the_elbow_at_a_right_angle` re-pinned: ECU's elbow lever at 90° 3.9 → 4.2 mm, a quote of the model, with a comment. The same four base failures remain: the three wrist-strength tests and the fibre range. Holzbaur's men's flexion 0.83. |
| Workspace, grip, grasp, hand | section 6 |

## 5. FCR and PL: a measured operating length?

**`hauraix2018` is now read in full** (helper; the authors' manuscript on HAL, so a lawful full text).
- Eleven men, 25.5 (2.1) y.
- In vivo ultrasound of FCR's myotendinous junction during isometric ramps at five wrist angles.
- Elbow at 120° (180° straight, so 60° of flexion), forearm horizontal; its rotation is not stated.
- FCR's optimal belly length is 18.6 (2.0) cm, **0.955 (0.019) of its resting length with the wrist neutral** (Table 1). The value moves from 0.99 to 0.95 as activation rises.

**The model in that posture** (computed here; FCR fibres over optimal at elbow 60°, wrist neutral):

| Forearm | Model |
|---|---|
| Supinated (−85°) | 1.134 |
| Neutral | 1.063 |

**Converting the measurement** (derived; judgement that the belly's excess length is all fibre):
- At rest with the wrist neutral, the belly is 19.4 − 18.6 = 0.8 cm longer than optimal.
- On FCR's 5.74 cm fibres that is a ratio of about 1.14.
- At the lower activations the ratio is 1.03.

**What applying it would do.**
- If the forearm was supinated, the model already agrees (1.134 against 1.14), and nothing would move.
- If it was neutral, FCR's whole range would shift +0.077. Its least length would then be 0.458, but its greatest 1.698, just inside the 1.70 limit. The passive wrist moment at full extension would also rise; it is already 1.7 N·m against 1.2 measured, inside its 0.8–2.0 window.

**Decision.** Not applied **(judgement)**:
- the result turns on a posture the paper does not state;
- the conversion from belly to fibre length is judged.

The fibre-range check still fails on FCR (0.381) and PL (0.372). No measured operating range of PL was found (`fleeter1985`'s 2.4–2.7 µm is second-hand, posture not read).

**Data request:** `hauraix2018`'s forearm rotation (from the authors), or FCR fascicle lengths across wrist angles.

## 6. Tests and checks

### 6.1 The workspace

`cargo test --workspace --release --no-fail-fast`, after merging a379fbce: **1,423 passed, 37 failed, 116 ignored.**

**33 fail on the base**, each for the reason R26b gives (`r26b-pronator-fibre-range.md` section 6; the messages were checked):
- wrist strength ×3 (now ulnar −1.13 SD, extension −1.79 across studies, Holzbaur's flexion 0.83);
- the fibre ranges ×2 (FCR 0.381 and PL 0.372; supraspinatus 0.38);
- stature; fit-to-person ×3; joint levers ×4;
- the anatomy chapter's tables ×2 (the deltoid's row; the medial triceps's tendon);
- beside-the-bodies, held tendons (ECRB's 10.8 mm), bone bending, the laboratory's chapter, six freedoms, ligament bundles;
- the real elbow ×3, valgus stiffness, opening under a moment, the weight curl;
- a muscle held at both ends;
- `grasp.rs` ×2 (3.94 N per newton; the welded hand now loads the finger flexors 34.5–38.7 N, was 34.6–39.2);
- T-F2, the index's abduction and the pinch (unchanged from H2f).

None is loosened.

**Four are this round's:**
- **Three are quotes of the model** (`atlas_shoulder.rs`). They are re-pinned, with the earlier values in comments, and pass on re-running:
  - the held kilogram with rigid tendons: 0.41 → 0.39°, 0.05 → 0.06°, 8.88 → 8.85 J and 8.01 → 7.99 J;
  - the held kilogram with stretching tendons: 9.32 → 9.31 J and 8.45 → 8.44 J;
  - the slack-length reckoning's regression window: it now ends 11.6° off, where it ended 12.5° off and strayed 15.0°.
- **One is the new measured test**, `ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996` (section 3). It is left failing.

The workspace therefore stands at **34 failures**: the base's 33 and the new measured one. The whole workspace was not run again after the re-pins.

### 6.2 Other checks

- `cargo clippy --release -p arm_builder -p biomech_arm --all-targets -D warnings`: clean. rustfmt was run on the changed files.
- `arm_builder --check` and `arm_builder --volume --check`: pass. `tissue.json` and `tissue-volume.json` are unchanged.
- `python3 tools/book/sources.py check`: 2,233 sources ok.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- Proofs not touched.
- **Scratch, not committed** (under `target/scratch`, deleted at the end):
  - three probe tests: the path's spans, the variants of section 2.1, and FCR in Hauraix's posture;
  - Python sections of the model ulna.

The committed builder function and spec reproduce the geometry; the probes only explored it.

### 6.3 After merging joint round 19 (969ffc55)

Joint round 19 changed the real elbow and its tests and did not change the arm definition. Its re-seat of the carpus against the bias-corrected CT spaces was not adopted (an owner item), so this round's geometry is unchanged. Re-run after the merge:
- `arm_builder --check`: passes;
- `atlas_forearm`, `carpus_round2`, `carpus_round4`: every number quoted here is unchanged. `atlas_forearm` now fails only its four base tests, as the ECU re-pin passes;
- `sources.py check`: 2,244 ok.

If the carpus is re-seated later, the groove placement needs no change (it is read on the ulna), but the hold over the triquetrum moves with the row, and Garland's, Loren's and the strength comparisons should be re-run.

## 7. Sources

**New** (`reference/sources/carpus-round4.toml`):

| Id | Used for | Read |
|---|---|---|
| `nemeth2015` | the groove's clock position on the ulnar head (model input) | full (helper) |
| `iorio2014` | groove depth 1.4 mm (pooled input) | abstract |
| `toprak2018` | about half the tendon out of the groove (input rule) | abstract |
| `omokawa2021` | zone III: the retinaculum and septa on the triquetrum | abstract |
| `boutin2013` | ECU out of its groove by rotation, in vivo | full (helper) |
| `tang1998` | ECU extension excursion, intact and with the TFCC released (proposed in carpus round 3) | abstract |

**Registered and used:** `shoap2024`, `petchprapa2016`, `kohyama2017`, `garland2018`, `loren1996`, `nichols2015` (now read off its figures, a lead), `horii1993`, `gray1918`, `hauraix2018` (now read in full; registry upgraded), `delp1996`, `burkholder2001`, `fleeter1985`, `matsuki2010`.

**Not reached:**
- Horii 1993, Tang 1998, Brand 1974/1993, Gonzalez 1997, Fleeter 1985, Iorio, Kohyama, Toprak and Omokawa (closed full texts);
- Spinner & Kaplan 1970 on ECU (no abstract);
- the `nichols2015` appendix (a bot check);
- Fridén & Lieber's 2024 review, which has ECU's moment arms in three rotations (paywalled).

## 8. For the lead

1. **ECU's groove placement is built and on by default.** Garland's ECU deviation is now −1.1 SD. The ulnar deviation strength test still fails at −1.13 SD: ECU's lever is a smaller part of it than R26b thought (section 4). The remaining candidates are FCU's lever and its fibre lengths.
2. **New failing test:** ECU's lever falls from supination to pronation where every measurement rises. A fix needs either the radius's glide on the ulnar head in the line model, or a measured position of the tendon by rotation. That is a data request (`gaps.toml` rank 24).
3. **The register finding `ecu-deviation-moment-arm-low` is updated.** `nichols2015` places the model's neutral value inside the measured spread, so the finding now rests on the rotation trend and on the pooled mean.
4. **FCR/PL:** `hauraix2018` does not settle the check without its forearm rotation (section 5).
5. **Book pass:** several chapters quote ECU numbers that were already stale before this round (`book-pass-numbers.md`, "From carpus round 4").
