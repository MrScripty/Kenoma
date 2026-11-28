# R26b: pronator teres's fibre length, the forearm fibre-range check and ulnar deviation strength

Written 2026-11-28 by research lane R26b on `worktree-agent-af68136653b40cd98`. The branch starts from `feature/accurate-arm-baseline` at c263d35b (R26a merged) and was merged forward to c353515e (no model file changed) and then to a9cbfb6f (joint round 18, hand H2f; section 6).

The brief (after R26a, `r26a-forearm-fibre-lengths.md` section 8) had four tasks:
1. apply R26a's pooling rule to pronator teres (PT) and report what its tissue body does;
2. find why the fibre-range check fails on FCR and PL, and fix it from measured data;
3. diagnose the ulnar-deviation weakness (−1.2 SD);
4. re-run the wrist, grip, grasp, Garland, hand and curl tests.

**The rule.** A fibre length moves only where a second series of five or more specimens joins Lieber's. The lead has confirmed this rule; it is labelled judged in the register.

**Help and timing.** One research helper read the literature; its readings are marked "(helper)". Every number from our own runs was measured with the CPU at the 45 W limit, under a machine load of 22–31 from other lanes' runs. Solver cost is compared by counts, not wall times.

**Labels.**
- **Computed here** marks numbers from `tools/research/r26b/r26b_pronator_teres.py`. Run it with `python3 -I`; it checks 18 of 18 values.
- **(judgement)** marks a reading of the evidence.

## Summary

| Task | Outcome |
|---|---|
| 1. Pronator teres | **Done.** 4.9 → **6.00 cm** for both heads, pooled over 39 specimens. Peak force ×0.817. Tendon slack lengths were re-derived by the unchanged rules. The elbow and forearm tests are unchanged apart from small moves. The tissue body's pull ratio and the curl's 12-step check moved slightly (section 1.3). |
| 2. Fibre range, FCR and PL | **Cause found, not fixed; the check is kept and made stricter.** The 0.40–1.70 limits are sourced: they sit at the extremes of measured human ranges (`burkholder2001`, now read in full). The cause is the middle-of-range rule, which has no forearm measurement behind it, combined with FCR's path travelling 1.24 of its measured fibre length. No measurement places the operating range of FCR or PL in numbers. The check now requires every muscle to stay inside, so it is no longer a pin on ECRL. It fails on FCR and PL. |
| 3. Ulnar deviation | **Diagnosed, not fixed.** The test's posture matches the measured one, and ECU's fibre length is measured. The cause is **ECU's deviation moment arm**: 17–18 mm in the model against 23–29 mm in every measurement. Two direct path changes were tried and did not reach it. FCU's moment arm collapses at large ulnar deviation, and that collapse is measured (`loren1996`). The test still fails (−1.16 SD). |
| 4. Re-runs | The hand tests (`hand_h2`, `hand_h2_grip`) are identical. Wrist strength and Garland's moment arms are unchanged. The grasp and curl moved in the third or fourth figure only (section 4). |

## 1. Pronator teres

### 1.1 The series (computed here; the Lieber values are the helper's reading)

| Series | n | Normalised to | Length at 2.7 µm, cm | Read |
|---|---|---|---|---|
| Lieber et al. 1992 (`lieber1992`) | 8 | 2.2 µm | **4.47** (36.4 mm, Table I and text p. 793) | full, scanned (helper). `murray2000` Table 3 quotes the same series as 4.6 cm at 2.8 µm, which agrees. |
| `murray2000` Table 2 | 9 | 2.8 µm | 5.30 (5.5, SD 1.2) | full |
| `abrams2005` Table 2, whole muscle | 10 | 2.7 µm | 7.02 (SE 0.49) | full |
| `liu2014` Table 1, two heads | 10 | 2.7 µm | 7.33 (humeral 7.65, ulnar 5.66; PCSA-weighted) | page summaries |
| `mirakhorlo2016` | 1 | 2.7 µm | 3.81 | full |
| `ruggiero2016` | 1 | 2.7 µm | 3.4 | full |
| **Pooled, 39 specimens** | | | **6.00** (+22.5 % on 4.9) | |

- The model's 4.9 cm is `holzbaur2005`'s value, which is one `murray2000` specimen.
- Three multi-specimen series join Lieber's, so the rule applies.
- **Sensitivities** (not used):
  - without the two single donors, 6.13 cm;
  - by head, using only the two series that dissected heads: humeral 7.42 cm, ulnar 5.09 cm.
- Both heads take the whole-muscle value, as R26a gave ECU's two heads one value **(judgement)**.
- Lieber 1992 was fixed with the forearm supinated; `abrams2005` in full elbow extension and supination.

### 1.2 The model change

- `spec.toml`: both PT `fibres` entries changed to 0.0600 m, with a locator listing every series.
- `register/arm.toml`: both parameters are now `pooled` from several sources; `abrams2005` and `liu2014` are new candidates, and Lieber 1992 is read in full. New finding `pronator-teres-fibre-length-series`. `gaps.toml` drops PT's ulnar head.
- `reference/measurements/b_lieber1992_table1_pt_pl_fibre_length.csv`, with its subject record.
- Regenerated: `arm.json`, `build-report.md`, `tissue.json`, `tissue-report.md`.

| | Humeral head | Ulnar head |
|---|---|---|
| Peak force, N | 287.1 → 234.4 | 116.7 → 95.3 |
| Tendon slack length, mm | 79.5 → 66.1 (`elbow_flexors`: 1.23 at 10°) | 44.3 → 33.5 (`middle`) |
| Fibre range over the joints | 0.50–1.42 → 0.63–1.38 | 0.89–1.11 → 0.91–1.09 |

### 1.3 What moved

**Elbow and forearm (release builds; `atlas_arm`, `atlas_forearm`, `strength_refit`):**
- Frey-Law flexion at 15°: 32.2 → 31.6 N·m, −1.79 → −1.84 SD (it passes; the limit is 2). Other angles moved by ≤ 0.1 SD.
- Holzbaur's five men: 0.88 → 0.87 of their flexion moment; extension unchanged at 0.72.
- `atlas_forearm`: identical except PT's fibre ranges. The same four tests fail.
- `strength_refit` passes: root-mean-square z is 1.80 at the present tension and 1.75 fitted, with a factor of 1.036 (SE 0.11).
- No forearm-rotation strength comparison exists, so pronation strength is not checked.

**The tissue body** (`measure_single_muscles_beside_their_line_muscles`, `TISSUE_MUSCLES=pronator_teres`, half active, base against R26b):

| Cubes | Elbow | Body ÷ line pull | Body / line elbow moment, N·m |
|---|---|---|---|
| 8 mm | 11.9° | 0.824 → 0.879 | +1.33 / +1.59 → +1.16 / +1.31 |
| 8 mm | 50° | 0.634 → 0.715 | +0.23 / +1.97 → +0.22 / +1.57 |
| 8 mm | 90° | 0.682 → 0.690 | −1.22 / +2.07 → −1.05 / +1.78 |
| 5 mm | 11.9° | 1.072 → 1.056 | +2.00 / +1.59 → +1.63 / +1.31 |
| 5 mm | 50° | 0.853 → 0.896 | +0.43 / +1.97 → +0.38 / +1.57 |
| 5 mm | 90° | 0.897 → 0.875 | −6.07 / +2.07 → −3.71 / +1.78 |

- On 5 mm cubes the body pulls 0.85–1.07 of its line, as before.
- At 90° the body still turns the elbow the wrong way, now less hard (−3.71 against −6.07 N·m). This is the open finding of tissue rounds 16–18.
- Volume change ≤ 0.17 %; deepest contact point 0.25 mm.

**The 12-step check** (`solver_cost.rs`, `measure_the_curl_setup_and_its_first_steps`, measure profile, 8 threads):

| | First balance / turning / 12 steps, iterations | Step 12 |
|---|---|---|
| Base | 292 / 814 / 258 | 19.215524°, 3.910129 N·m |
| R26b | 262 / 1,100 / 271 | 19.225933°, 3.912290 N·m |

- The turning to 20° took 35 % more iterations; the 12 steps' answer moved by 0.010° and 0.002 N·m.
- The whole 2 kg tissue curl was not run. That is the lead's to run, as for ECRL in R26a.

**For tissue round 20 (the ECRB body):** PT's body is on the other side of the forearm and does not pair with ECRB. It does take part in every default curl, and its force fell by 18 %. A curl with ECRB staged on the merged base will therefore differ from one on R26a's base **(judgement)**.

## 2. The fibre-range check (FCR 0.381, PL 0.372)

### 2.1 Are the limits like for like?

The check takes each forearm muscle's fibre length over a grid of every crossed joint's full range and requires it to stay within 0.40–1.70 of optimal. The limits had no source. `burkholder2001`, read in full (helper; Table 2, Fig. 1, p. 1531), now supplies one:
- it gathers 90 measured sarcomere operating ranges;
- the least length in a range averages 0.81 (SD 0.17) of optimal, and the greatest 1.17 (0.21);
- 90 % of minima lie in 0.50–1.10, and 90 % of maxima in 0.92–1.67;
- the human extremes are 0.38 (gastrocnemius) and 1.67 (gastrocnemius, semimembranosus) of its 2.64 µm, which is 0.37 and 1.63 of the model's 2.7 µm.

The check's limits lie at those measured extremes, so the comparison is like for like: a muscle outside them shortens or stretches further than any measured muscle. **The limits are not changed.**

The assertion used to pin which muscles were outside (`["extensor_carpi_radialis_longus"]`). ECRL is back inside since R26a, so it now asserts that **no** muscle is outside. That is stricter. The elbow-at-90° sub-check runs first; FCR and PL pass it.

### 2.2 The cause

- **The rule that centres the range.** Muscles without a measurement of their own get tendon slack lengths that put the middle of their range at 1.00 of optimal length. That rule rests on lower-limb, anatomical-position evidence (`ward2009`; spec `operating.middle`).
- **FCR's path travels 1.24 of its fibre length between the extremes** (probe run, computed here):
  - 23.8 mm over the elbow's range (peak elbow lever 12.6 mm at 80°);
  - 38.9 mm over wrist flexion (mean moment arm 13.4 mm, against `garland2018`'s 12.2, SD 2.1; `loren1996`'s peak 17.3 mm);
  - 6.6 mm over deviation and 5.0 mm over rotation.

  At the measured pooled 5.74 cm (R26a; it was 6.3) the half-width is 0.62, so the least length is 0.381.
- **PL** has travel of 0.83 of its 6.4 cm over the wrist alone. Its 6.4 cm is confirmed by Lieber 1992's full text: 52 mm at 2.2 µm, n 6, which is 6.38 cm at 2.7 µm.
- **Where they reach their least lengths:**
  - FCR at the elbow fully flexed, the wrist fully flexed and radially deviated (24°). With the wrist straight in deviation it reaches 0.418 and passes.
  - PL at the elbow and wrist fully flexed with ulnar deviation. With the wrist straight in deviation it reaches 0.394 and still fails.
- **The wrist's envelope.** Full flexion with full radial deviation is the corner of the wrist's range where the measured envelope is narrowest (`crisco2011`, abstract: the envelope is oblique and stiffest in radial flexion). The full 24-direction envelope is not read, so the grid is not changed.

### 2.3 What the measurements say, and why nothing was moved

**Measured forearm flexors sit longer than the rule places them:**
- FCU 2.84 µm with the wrist flexed and 4.16 µm extended, with the elbow at 20° and the forearm supinated (`lieber1997fcu`, intraoperative; `lieber1998` gives the posture). That is 1.05–1.54 of optimal.
- PL 2.4–2.7 µm (`fleeter1985`, as quoted in `burkholder2001`).
- FCR is strongest between the neutral and the flexed wrist in 16 living adults (`caumes2019`, full text, qualitative).

A longer placement would raise the least length.

**But no measurement gives FCR's or PL's operating range in numbers:**
- `burkholder2001`'s FCR row (0.45–0.91) is `loren1996`'s model, not a measurement.
- `lieber1998` measured no FCR in vivo.
- `hauraix2018`, the in vivo FCR force-length study (abstract only), was blocked by a bot check.

**And a placement long enough to lift FCR above 0.40 would fail elsewhere.** It would need its centre at 1.02 of optimal or more; at 1.08 the greatest length reaches the 1.70 limit. It would also raise the passive wrist moment at full extension. That is the reason the spec already gives for not using FCU's own intraoperative lengths: the passive wrist moment would be several times the 1.2 N·m measured in `delp1996`.

So the check fails on FCR and PL as a measured disagreement **(judgement)**. Register finding `forearm-flexor-fibre-range`. Data requests: `hauraix2018`'s full text and `crisco2011`'s envelope.

## 3. Ulnar deviation strength

Model 7.0 N·m at 20° against `delp1996`'s 9.5 (SD 2.2), −1.16 SD. At the neutral wrist the model gives 5.25 N·m against 9.1.

1. **The posture is like for like.** `delp1996`, re-read (helper, pp. 1371–1372), tested deviation with the forearm in neutral rotation, the wrist at 0° of flexion, the fingers unconstrained, the elbow at 90° and the shoulder abducted 90°. The model's test uses elbow 90°, forearm 0 (thumb up), wrist flexion 0, and `Protocol::Delp1996Deviation`'s fingers free.
2. **ECU's fibre length (4.57 cm, pooled) is not the cause.** ECU's fibres are at 0.98 of optimal at the neutral wrist and 0.85 at 20°.
3. **ECU's deviation moment arm is the cause.** The model's is 17.0 mm at the neutral wrist (18.1 mm averaged over the range), below every measurement:

   | Measurement | ECU deviation moment arm, mm |
   |---|---|
   | `garland2018`, tendon excursion, 10 wrists | 23.7 (3.3) |
   | `garland2018`, MRI, 10 wrists | 23.0 (3.1) |
   | `loren1996`, neutral forearm (appendix, read in full) | 28 |
   | `loren1996`, peak (Table 2) | 29.3 |
   | `brand1993`, via `gonzalez1997` | 25 |

   - ECU gives 3.15 N·m at the neutral wrist; at 23.7 mm it would give about 4.4 (computed here).
   - `garland2018`'s window is 2 SD, and the model sits at −1.7 SD, so that test passes.
   - **Two direct fixes were tried and reverted:**
     - The held point over the triquetrum moved to `garland2018`'s MRI distance (23.0 mm, with a new builder option). The point was already 21.4 and 22.9 mm ulnar of the axis, so the lever rose by only 0–1.5 mm.
     - The same point held on the hand instead of the proximal row gave 14.4 mm, which is worse (−2.8 SD against Garland).

     The lever is therefore set by the path's geometry over the two carpal joints in series, not by where that point sits. The roadmap already names "ECU's row hold".
4. **FCU's moment arm collapse is measured.** The model's FCU moment arm falls from 14 mm at 20° to −5 mm at 28° of ulnar deviation. `loren1996`'s neutral-forearm fit (23.0 − 0.24x − 4.0e-6x⁵ mm) also falls through zero near 23°. At the neutral wrist the model's FCU is 13.9 mm, against Loren's 23.0 and `garland2018`'s 11.7 (4.2).
5. **FCU's fibres sit short.** They are at 0.77 of optimal under load at the neutral wrist, while intraoperative FCU is longer (section 2.3). This adds to the weakness but is blocked by the same passive-moment problem.

**Not fixed.** Register finding `ecu-deviation-moment-arm-low`. It proposes carrying ECU round the ulnar side of the carpus on a surface that gives its measured excursion moment arm, checked against `loren1996`'s curves against deviation and rotation. The other ulnar comparisons are low too: `ladelfa2015` −1.6 and −0.8 SD, `plewa2016` −0.8 SD (`atlas_forearm` output).

## 4. What moved (base c263d35b against R26b; release)

**Wrist strength** (`atlas_forearm`) is identical apart from PT's ranges:
- flexion +1.9 SD;
- extension −0.4 SD;
- radial −0.8 SD;
- ulnar −1.2 SD;
- weighted across studies: extension −1.87, flexion +1.14, ulnar −0.90, radial −0.51.

The same four tests fail: the Delp comparison (ulnar), Holzbaur's men, every study of men, and the fibre range.

**Grip and grasp** (`grasp.rs`): the same two failures as the base.
- Curl flexor forces are unchanged (34.3–132.1 N).
- Tension across the elbow: 551.0 → 548.6 N.
- One quote's table entries: 34.5 → 34.6 and 39.1 → 39.2.

**Other tests:**
- **Garland moment arms** (`carpus_round3`): pass, unchanged.
- **Hand** (`hand_h2.rs`, `hand_h2_grip.rs`, with H2e merged): output identical. `hand_h2` fails 2 tests and `hand_h2_grip` 1, as on the base.
- **Line-model curl** (`atlas_lift`): passes. Rigid tendons: fibre work 8.555 → 8.593 J. Stretchy tendons: 8.730 → 8.758 J. The largest tracking error is unchanged (0.019° / 0.016 → 0.017°).

## 5. Sources

| Id | Used for | Read |
|---|---|---|
| `lieber1992` | PT 36.4 mm (n 8), PL 52 mm (n 6), fixation posture | full, scanned (helper; archived laboratory PDF), upgraded from not read |
| `lieber1990` | fixation posture; FCR 51.2 mm | full, scanned (helper), upgraded |
| `burkholder2001` | the fibre-range limits (90 operating ranges) | full (helper), upgraded from abstract |
| `loren1996` | ECU, FCU and FCR moment arms against deviation and rotation | full (helper), upgraded from abstract |
| `lieber1998` | no FCR in vivo; the FCU posture | full (helper), upgraded from abstract |
| `fleeter1985` (new) | PL 2.4–2.7 µm | abstract (helper) |
| `hauraix2018` (new) | in vivo FCR force-length (wanted) | abstract (helper) |
| `murray2000`, `abrams2005`, `liu2014`, `mirakhorlo2016`, `ruggiero2016` | the PT series | as registered |
| `garland2018`, `gonzalez1997`, `brand1993`, `caumes2019`, `crisco2011`, `delp1996`, `lieber1997fcu`, `ward2009` | comparisons | as registered (`delp1996`'s deviation posture re-read by the helper) |

## 6. Tests and checks

**Workspace** (`cargo test --workspace --release --no-fail-fast`, after merging c353515e): **1,421 passed, 35 failed, 115 ignored.** Every failure falls in one of two groups.

**33 fail on the base.** This is R26a's list (`r26a-forearm-fibre-lengths.md` section 7), every test failing for the same reason as there:
- wrist strength ×3; the fibre ranges ×2 (`atlas_forearm`, now on FCR and PL; `atlas_shoulder`'s supraspinatus);
- stature; fit-to-person ×3; joint levers ×4;
- the anatomy chapter's tables ×2 (the first still stops at the deltoid's row; this round's two pronator teres rows are updated in `arm/anatomy.md`);
- beside-the-bodies, held tendons, bone bending, the laboratory's chapter (`interfaces_remesh`), six freedoms, ligament bundles;
- the real elbow ×3, valgus stiffness, opening under a moment, the weight curl (`arm.rs`);
- a muscle held at both ends (triceps);
- `grasp.rs` ×2;
- T-F2, the index's abduction and the pinch.

None is loosened.

**Two were this round's, both quotes of the model** (`atlas_shoulder.rs`, the held-kilogram runs). They are re-pinned, with the earlier values in comments:
- rigid: 0.42° → 0.41°, 8.85 → 8.88 J, 7.99 → 8.01 J, and the clavicular deltoid's activation 0.50 → 0.51;
- stretching tendons: 0.30° → 0.29°, 0.03° → 0.02°, 9.31 → 9.32 J.

Both pass on re-running, so the workspace stands at 33 failures, all on the base. The whole workspace was not run again after the re-pins.

**Other checks:**
- `cargo clippy --release -p arm_builder -p biomech_arm -p biomech_labs --all-targets -D warnings`: clean. rustfmt was run on the changed test files.
- `arm_builder --check`: passes.
- **`arm_builder --volume --check` failed and is now fixed.** `tissue-volume.json` was stale for ECRL already on the base (R26a did not run it) and for PT. It has been regenerated (`--volume`): ECRL 241.4 → 219.0 N, PT 328.4 → 268.2 N on the volume's surfaces.
- `python3 -I tools/research/r26b/r26b_pronator_teres.py`: 18 of 18. `python3 -I tools/research/r26a/r26a_fibre_lengths.py`: unchanged (its rows do not include PT).
- `python3 tools/book/sources.py check`: 2,189 sources ok.
- `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- **After the second merge (a9cbfb6f):** `arm_builder --check` and `--volume --check` pass. `atlas_forearm`, `atlas_shoulder`, `atlas_arm`, `grasp`, `hand_h2`, `hand_h2_grip`, `carpus_round3` and `atlas_lift` were re-run (release), and every number quoted here is unchanged. The failing tests are the same, except that `hand_h2_grip` now passes 5 of 6 (H2f's). The r26b script gives 18 of 18 and `sources.py check` 2,207 ok.
- Proofs not touched.
- **Scratch work, not committed:**
  - a probe test (excursions and per-muscle ulnar moments; kept under `target/runs/`);
  - the two ECU path experiments of section 3 (reverted);
  - the builder option `ulnar_of_wrist_axis` (reverted with them).

## 7. For the lead

1. PT is now 6.00 cm (+22.5 %); its force is ×0.817. The tissue body's pull ratio and the 12-step check moved slightly. The whole 2 kg tissue curl is yours to run.
2. Tissue round 20: PT's body changed, but it is not ECRB's neighbour (section 1.3).
3. The fibre-range check: its limits are now sourced and kept. It fails on FCR and PL until a measured operating range of either is read (`hauraix2018`).
4. Ulnar deviation: the cause is ECU's lever over the carpus, a path change for the carpus or line-model lane. The posture and the fibre lengths are not the cause.
