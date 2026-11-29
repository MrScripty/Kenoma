# Where the model and the measurements disagree

**The question.** Which of the model's comparisons with measurement fail today, by how much, and does anyone know why?

[What the model leaves out](../arm/limits.md) lists what is not in the model yet: tissues not built, parts staged, values calibrated. This page covers the other half: what is in the model and still disagrees with a measurement. Each disagreement is kept as a failing test. None is loosened to make it pass, for the reasons in [Where the numbers come from](evidence.md).

Each entry gives:

- the measurement: its source, and how many people or specimens it rests on;
- the model's value, with its SD score (how many standard deviations it lies from the measured mean) where the reports give one;
- the cause, in the reports' own words where they have one;
- what is planned.

Everything here is as the reports of 28 November 2026 give it, and the count below is that of the last run of every test on the merged model that evening. By the end you will be able to say, for each region of the arm, which comparisons fail, which part of the model each points to, and which failures belong to parts that are staged rather than on by default.

## How many tests fail

**The latest count** (tissue round 20, 28 November 2026, on the merged model at commit `4f2c6b0f`, after passive round M1, neurovascular round 3 and the re-recorded tissue curl; every test that is not ignored, in one run): **1,468 passed and 32 failed.** Neurovascular round 3 counted the same, 1,468 and 32 with 123 ignored, on its own merge of the same rounds. These tests are run on a local machine, not by the project's automatic checks on GitHub ([Building the book and the simulator](../appendix/build.md#how-the-pieces-are-checked)). Of the 32:

- **19 compare the model with a measurement.** They are left failing:
  - at the wrist, 5: ulnar deviation strength, strength across the studies of men, strength against Holzbaur's men, two flexors' fibre ranges (one test), and extensor carpi ulnaris as the forearm turns;
  - the wrist's bones against CT, 2: the carpal spaces and the space of the distal radio-ulnar joint, against their bias-corrected windows (joint round 20);
  - at the elbow, 1: bending strength at 15° against Frey-Law's men (new in passive round M1);
  - at the shoulder, 1: supraspinatus with the blade fixed;
  - in the hand, 8: the default hand's squeeze and its tenodesis (new in passive round M1), and six tests of the staged hand, H2: the index fingertip's forces, the pinches, the thumb tip's forces, the thumb's force envelope, the share a median-nerve block takes, and the thumb base's laxity;
  - in the nerves, 2: the ulnar nerve in Mihata's arms as the elbow bends, and as the wrist bends back (neurovascular round 3).
- **12 are chapter-number tests.** None compares with a measurement. Each pins a number a chapter quotes, and a merged round moved it: mostly passive round M1's softer curve and measured operating lengths (the grip strength, the joint levers' worked example, the weight curl's work, the real elbow's holding force), and the tissue built from them (the remeshed biceps' triangle count). A **chapter-number test** pins a number the model gives, or reads a number from a chapter, rather than comparing with a measurement.
- **1 is a check of the desktop application**, that every laboratory renders as a whole window. It reads no measurement, and no report names its cause.

**Since that count** (the quote lane Q1, 29 November 2026): the laboratories' chapter-number tests were re-measured on the merged model and their chapters rewritten to match. One of them had hidden a comparison with measurement: the grip test checked the chapter's quote before it checked the grip with the wrist bent, and the quote's failure stopped it there. With the quotes moved to a test of their own, the bent-wrist grip fails against measurement (below). The full count was not run again.

So **20 tests are known to fail against measurement on the merged model**: the 19 of that count and the bent-wrist grip. None fails against another form of the model itself. The relaxed elbow's stiffness, which failed before, now passes (below). Every test the run ignores (long measurements, and options such as the seated elbow) was left out of the count; the ignored ones below are as their rounds report them.

**Earlier counts.** The reports of 28 November 2026 give different counts. They counted different things, at different points in the day.

- **Integration lane I1**, on the merged model at commit `26fc146d` earlier that day: 1,466 passed, 24 failed and 122 ignored. Of the 24, 11 were against measurement, 2 against the model itself and 11 chapter-number tests, which I1 re-pinned.
- **The book pass**, run on the merged model at commit `32d4e8f1`: 1,420 tests passed, 12 failed and 117 were ignored. By then every chapter-number test had been re-pinned to the merged model.
- **The modelling lanes**, earlier the same day, each on their own branch: joint round 19 counted 34 failures, hand round H2g 32, carpus round 4 37 (34 after its own re-pins), R26b 33 after its re-pins, and the soft-tissue round ST1 34. Their counts include about twenty chapter-number tests that the book pass later re-pinned.
- **Between I1's count and the latest**, joint round 20 made the bias-corrected joint spaces a test (2 failures), hand round H2h added four tests of the staged thumb (all fail), passive round M1 added the strength at 15° and the tenodesis and made four that its report names pass, and neurovascular round 3 asserted Mihata's wrist series (1 failure).

Some comparisons are **ignored** in the ordinary test run: they are long, or they test a part that is an option, such as the seated elbow. Several of them fail too, in the same places as their rounds report. They are listed below with the rest, marked as ignored.

## The wrist's muscles (the default line model)

**Tilting the wrist towards the little finger** (`atlas_forearm`, `wrist_strength_compared_with_measurements`).

- *Measured:* 9.5 (SD 2.2) N·m at 20° of ulnar deviation, in 10 men ([Delp et al. 1996](../appendix/sources.md#delp1996)). The test asks for the model within one standard deviation.
- *Model:* 7.0 N·m. R26b and the book pass give −1.16 SD. Carpus round 4, after placing extensor carpi ulnaris in its groove, gives −1.13 SD.
- *Cause:* the reports disagree. R26b put it on extensor carpi ulnaris's leverage: "17–18 mm in the model against 23–29 mm in every measurement". Carpus round 4 then read a third series, about 17.5 to 19.5 mm in eight arms ([Nichols et al. 2015](../appendix/sources.md#nichols2015), read off its figures), so the measurements span 17.5 to 29.3 mm, and "the brief's '23–29 mm in every measurement' does not hold". With the tendon in its groove, its leverage rose from 18.1 to 20.2 mm, yet the strength moved by only 0.05 N·m. Carpus round 4 concludes that "ECU's lever is not the whole shortfall". The rest lies with flexor carpi ulnaris: its leverage, 14.0 mm at 20°, falls to −5 mm at 28°, and its fibres sit short, at 0.77 of optimal under load.
- *Planned:* flexor carpi ulnaris's fibres measured during surgery sit longer, but placing them there would raise the wrist's passive moment beyond its measurement (R26b). No round is assigned; carpus round 4 names flexor carpi ulnaris's leverage and fibre lengths as the remaining candidates.

**Bending the wrist, against every study of men** (`wrist_strength_compared_with_every_isometric_study_of_men`).

- *Measured:* the isometric studies of men in the registry, of 6 to 27 men each, each compared in its own posture. The register's finding `wrist-strength-across-studies` lists them, with their subjects.
- *Model:* weighted across the studies, extension −1.87 SD and flexion +1.14 SD (R26b, the book pass), or −1.79 and +1.13 (carpus round 4).
- *Cause:* not separated. The register's finding records that the studies themselves differ by about a factor of two in extension.
- *Planned:* no round is assigned.

**Bending the wrist, against each of Holzbaur's men** (`wrist_strength_compared_with_each_man_of_holzbaur_2007`).

- *Measured:* the wrist moments of five men ([Holzbaur et al. 2007](../appendix/sources.md#holzbaur2007mom)), the model scaled to each.
- *Model:* 0.83 of their flexion (the book pass; carpus round 4).
- *Cause and plan:* no report separates a cause.

**Fibres too short at the end of the range** (`atlas_forearm`, `fibre_lengths_stay_within_reach_over_the_ranges_of_motion`).

- *Measured:* the test asks every muscle's fibres to stay between 0.40 and 1.70 of their optimal length over every joint's range. The limits are the extremes of 90 measured operating ranges ([Burkholder & Lieber 2001](../appendix/sources.md#burkholder2001)): 0.37 and 1.63 of the model's standard sarcomere.
- *Model:* flexor carpi radialis reaches 0.381 and palmaris longus 0.372, with the elbow and wrist bent as far as they go.
- *Cause* (R26b): "the middle-of-range rule, which has no forearm measurement behind it, combined with FCR's path travelling 1.24 of its measured fibre length". The rule centres each muscle's range on its optimal length, from evidence in the leg ([Ward et al. 2009](../appendix/sources.md#ward2009)).
- *Planned:* carpus round 4 read the one in vivo study of FCR's force and length ([Hauraix et al. 2018](../appendix/sources.md#hauraix2018), 11 men). It does not state how the forearm was turned, and the answer depends on that: supinated, the model already agrees (1.134 against about 1.14); neutral, the range would move. It was not applied. The forearm's posture has been asked of the authors (a data request).

**Extensor carpi ulnaris as the forearm turns** (`carpus_round4`, `ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996`; new in carpus round 4).

- *Measured:* the tendon's leverage for tilting the wrist, in 5 fresh cadaver arms ([Loren et al. 1996](../appendix/sources.md#loren1996), read in full): 21 mm supinated, 28 mm neutral, 28.2 mm pronated. The standard deviation, 4.0 mm, is derived from the paper's standard error.
- *Model:* 20.3 mm supinated 60° (−0.2 SD), 19.6 mm neutral (−2.1 SD), 17.1 mm pronated 60° (−2.8 SD). From supination to pronation the model's leverage falls 2.9 mm, where the measurement rises 7.2 mm. A second study also rises ([Horii et al. 1993](../appendix/sources.md#horii1993), abstract).
- *Cause* (carpus round 4): "The held point is fixed to the ulna. As the radius and the carpus turn round it in pronation, the point swings towards the palm against the carpus, and the span to the triquetrum leans across the wrist." Not in the model, as possible causes: the radius's glide on the ulna's head in pronation, the distal part of the tendon's sheath, and the tendon riding out of its groove in supination. No source gives any of them in millimetres.
- *Planned:* a measured position of the tendon at each forearm rotation (a data request), or the radius's glide in the line model. [The forearm turns](../joints/forearm-rotation.md) describes the groove.

**Delp's Table 1 at full tilt toward the little finger** (`atlas_forearm`, `wrist_deviation_moments_at_delp_1996_s_three_positions_lie_in_the_ten_men_s_ranges`; carpus rounds 5 and 7).

- *Measured:* at each man's limit, 35° on average, the ulnar deviators gave 2.8 N·m (2.3 to 7.3 over the ten men) and the radial deviators 6.9 (1.4 to 12.4), palm down ([Delp et al. 1996](../appendix/sources.md#delp1996), Table 1). The test asks each of the six Table 1 values to lie in the men's range; Table 1 prints no SD.
- *Model:* 7.94 N·m and −1.85 N·m: both outside. Two of the six values are inside (4 of 6 fail).
- *Cause:* the two full-tilt values passed until carpus round 7 (4.27 and 4.61 N·m), and only through a modelling fault. The pisiform rode on the proximal row, so flexor carpi ulnaris's last span collapsed from 10 mm to 1 mm by 28° and its lever flipped, and FCU turned from an ulnar to a radial deviator. A pass that rests on a fault does not count (the owner's rule of 29 November 2026). With the pisiform turned as 60 living wrists measured and seated where they put it ([Akhbari et al. 2019](../appendix/sources.md#akhbari2019)), FCU keeps its lever and both values fail. They are honest failures and the test is not loosened.
- *Planned:* no measured mechanism that weakens the ulnar deviators at full tilt is in the model. The pisohamate and pisometacarpal ligaments going slack was built as an option and tried: it rests on a judged slack length, steps FCU's lever at the neutral wrist, and in living wrists the span it would need to shorten keeps its length. It is not adopted.

**FCU's lever at 20° toward the little finger** (`carpus_round5`, `fcu_deviation_lever_compared_with_loren_1996_in_the_neutral_forearm`; failing since carpus round 7).

- *Measured:* 5.4 mm from Loren's fitted curve in 5 cadaver arms ([Loren et al. 1996](../appendix/sources.md#loren1996)), SD 4.7 mm (judged from his standard error); window two SD.
- *Model:* 15.4 mm, +2.12 SD. On the atlas's seat of the pisiform it was 14.6 mm, +1.96 SD, and passed.
- *Cause:* carpus round 7 moved the pisiform to the Brown database's mean place on the triquetrum, 1.9 mm towards the little finger, which lengthens FCU's tilting lever by about 1 mm at every angle. The atlas's seat contradicted the measurement, so its pass did not count. The model's lever stays near 15 mm where Loren's falls: neither the turns nor the seat reproduce his fall.

**Where FCU's lever crosses zero** (`carpus_round6`, `fcu_deviation_lever_changes_sign_where_loren_1996_measured`).

- *Measured:* Loren's neutral fit crosses zero at 21.4° (window 18.7° to 23.2°, derived from where the fit lies within two SD of zero). No other series read shows a crossing.
- *Model:* no crossing up to 40°; at 40° the lever is 0.8 mm.
- *Cause:* unknown. Loren's fall comes from a fifth-power term in a fit to five arms. With the ligaments allowed to go slack, FCU pulls on the pisiform alone, which still tilts the hand toward the little finger by about 4 mm, so even that cannot cross.

**The pisohamate span as the hand tilts** (`carpus_round6`, `the_pisohamate_span_keeps_its_length_as_in_the_brown_database`).

- *Measured:* the change in the distance from the pisiform's far end to the hook of the hamate, by bins of wrist angle, in the Brown database's 60 wrists.
- *Model:* 4 of 12 bins beyond two SD, all in tilting: the span shortens by 4 to 6 mm at 22° to 34° toward the little finger where it holds within 2 mm, and lengthens towards the thumb. Every bending bin passes.
- *Cause:* the measured pisiform also slides on the triquetrum, 0.16 mm per degree of tilt, which no single centre of turning gives; the model's has none.

## The shoulder

**Supraspinatus with the shoulder blade fixed** (`atlas_shoulder`, `shoulder_fibre_lengths_over_the_ranges_of_motion`).

- *Measured:* the same 0.40 limit as at the wrist. The fibre length itself is the mean of three measured series (the register's finding `supraspinatus-shortest-with-fixed-blade`).
- *Model:* 0.38 of optimal (the book pass; 0.377 in the register's finding), with the arm raised far forward and out to the side.
- *Cause:* the fixed blade. With the blade fixed, all of that raise happens at the ball joint, which in living shoulders supplies only about two thirds of it. The moving blade is built and keeps the fibres inside the limits ([The moving shoulder girdle](../arm/shoulder-girdle.md)).
- *Planned:* the failure goes when the moving blade becomes the default.

## The elbow

**Bending strength near the straight arm** (`atlas_arm`, `elbow_strength_compared_with_frey_law_2012`; new in passive round M1).

- *Measured:* the greatest bending torque of 30 men at five elbow angles ([Frey-Law et al. 2012](../appendix/sources.md#freylaw2012)), the model scaled to their size. The test asks for the model within 2 SD at every angle.
- *Model:* 29.0 N·m at 15° against 56.4 (13.5): −2.03 SD. It was −1.84 before the round. The other four angles pass ([Stage 3](../muscle/whole-arm-1d.md)).
- *Cause* (passive round M1): the biceps' measured operating length, 1.307 at 25° from eight living arms, replaced a calibrated value that "had been fitted to this test". Research lane R29b foresaw it.
- *Planned:* none decided. Whether the calibrated value that remains, for brachialis, pronator teres's humeral head and extensor carpi radialis longus, should be re-fitted by its own criterion now that biceps is measured, or kept until brachialis is measured, is the owner's question.

**One that now passes: the relaxed elbow's stiffness** (`real_elbow_round19`, `the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest`). It failed at +4.3 SD, with the relaxed muscles' passive pull an option. Passive round M1 gave the line muscles a passive curve measured on a whole human muscle and gave three muscles measured operating lengths, and made the pull the default. The model is now 0.515 N·m per radian stiff against the pooled 1.06 ± 0.34 of 32 adults (−1.60 SD), and rests at 57.3° against 73 ± 10° (−1.57 SD). Both pass, low; one standard error on the triceps' cadaver sarcomere length fails one or the other ([Why a relaxed elbow resists](../joints/passive-elbow.md)). Printed beside the test, the slope over Howell's own window is 0.395 against 1.20 ± 0.17, −4.7 SD; it is not a test, because the window differs.

**The seated elbow in the cadaver rigs** (ignored tests; the seated elbow is an option). Joint rounds 17 and 18 give these readings:

- *The forearm left free to tip towards valgus:* 75.3 % of the load reaches the radius, against the 88 to 93 % band ([Markolf et al. 1998](../appendix/sources.md#markolf1998), abstract).
- *Valgus with the anterior bundle released:* a secant stiffness of 0.68 N·m per degree, just outside 0.38 to 0.66, the means of two groups ([Roth et al. 2021](../appendix/sources.md#roth2021)).
- *Solitro's rig:* its neutral zone is 1.67° against the measured 3.69 (1.65)° ([Solitro et al. 2021](../appendix/sources.md#solitro2021)), and its secant measure is just over its limit.
- *The hand-loaded film areas:* 10 of 12 cases lie inside 44 to 110 mm² ([Smithson et al. 2021](../appendix/sources.md#smithson2021)). The two outside are at 0° of flexion with the forearm 45° turned.
- *Cause:* no report names one cause for all of them. Joint round 19 tried the relaxed muscles' passive pull in the rigs as a check, and it made them worse (misfit 44.31 to 207.33). The rigs' specimens had their muscles removed, so the rigs stay muscle-free, like for like, now that the pull is the default elsewhere. With the pooled capsule of passive round M1 the misfit is 44.21 and every verdict is the same. [Stage 4: the real elbow](../joints/real-elbow.md) describes each rig.

**The seated elbow's axes and carrying angle** (ignored tests; joint round 17).

- *The forearm's axis against the elbow's:* they pass 1.7 mm apart, against about 4 mm ([Veeger et al. 1997](../appendix/sources.md#veeger1997), abstract).
- *The carrying angle:* −0.5°, against 11.6 ± 3.2° in men ([Van Roy et al. 2005](../appendix/sources.md#vanroy2005), abstract). The test's own note puts this on the atlas bones' shapes.
- *Planned:* none in the reports.

## The wrist's bones against CT

The first is a relation of the weighted fit; since joint round 20 the joint spaces are also tests ([Fitting bones to CT scans](../joints/fitting-to-ct.md)).

- *The ulna's head, side to side:* after the fit it still sits 2.8 SD towards the little finger of the three scanned wrists ([Andreassen et al. 2026, data](../appendix/sources.md#andreassen2026data)). Seating it further would close the joint between radius and ulna.
- *The joint spaces corrected for CT's bias* (joint round 19): only 3 of the built model's 18 spaces lie inside the corrected windows, and its misfit against the corrected targets is 318.5. Re-seating the carpus reaches 10 of 18 at a misfit of 84.6, but moves its bones up to 4.5 mm and leaves the space between radius and lunate 0.9 mm short. Not adopted; the owner's decision.
- *As tests* (`joint_round20`, joint round 20): the carpal spaces fail on the committed model, 3 of 17 inside, and the distal radio-ulnar joint's space reads 0.02 mm against its window of 1.10 to 1.42 mm. A re-seated carpus, staged as a variant, puts 14 of 17 inside, but makes a measured wrist-strength check that passes start failing (flexion at 40°, +0.95 to +1.27 SD), so it stays staged. The radio-ulnar space fails on every seat tried and waits for bones reshaped from CT.

## The hand

The default hand, H1, closes four lumped fingers on a handle. The hand with every digit's joints, H2, is **staged**: built and checked, not on by default ([The fingers](../arm/fingers.md), [The thumb](../arm/thumb.md)).

**The default hand's tenodesis** (`grasp`, `the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest`; new in passive round M1).

- *Measured:* with every muscle at rest, bending the wrist back closes the fingers and bending it forward opens them ([Knutson et al. 2000](../appendix/sources.md#knutson2000), abstract).
- *Model:* with the wrist flexed 60°, extensor indicis finds no balance below 5 times its greatest active force, the search's limit.
- *Cause* (passive round M1): the measured passive curve is extrapolated beyond the 1.34 times optimal length to which it was measured, and there it is steep: about 7 times the greatest active force at 1.6.
- *Planned:* a whole-muscle passive measurement at longer lengths (a data request). Raising the limit or capping the curve would be choices not made from data, so neither was made.

**The default hand's grip with the wrist bent** (`arm_catchup`, `grip_strength_against_measurement_and_the_flexed_wrist`; uncovered in Q1).

- *Measured:* men squeezed about 27 % less with the wrist bent toward the palm (O'Driscoll et al. 1992, as quoted by [McFarland et al. 2023](../appendix/sources.md#mcfarland2023)); the test asks for 20 to 30 %.
- *Model:* 406 N at its strongest, with the wrist bent back 80°, and 332 N with the wrist bent 40° toward the palm: 18 % less. Before passive round M1 the two were 412 and 328 N, 20 % less, on the window's edge.
- *Cause:* not traced. The strongest squeeze is within one standard deviation of the men's 402 N, and that part of the test passes.
- *Planned:* none yet; the window is kept.

**The default hand's squeeze** (`grasp`, `a_held_weight_needs_a_squeeze_the_finger_flexors_make`).

- *Measured:* a band of 1.5 to 3.9 N of finger-flexor tendon force per newton held, derived in research round R18e. Its top is a fingertip press measured in 15 patients ([Kursa et al. 2005](../appendix/sources.md#kursa2005), abstract); its bottom is an assumption.
- *Model:* 3.94 N per newton (R26a), just above the band. Its two long finger flexors share the load 2.30 to 1 (R26a), where 1.6 to 1 was measured.
- *Cause* (the forearm share round): "the lumped grasp's sharing rule meeting the measured FDP. It is not a wrong volume." The sharing rule loads each muscle as the square of its strength, and the deep flexor is now the stronger.
- *Planned:* the staged hand, where each tendon is set by its own joint's balance.

**The staged hand's fingertip** (`hand_h2`, `the_index_fingertips_largest_forces_lie_within_the_measured_spread`, test T-F2).

- *Measured:* the index fingertip's greatest force in five directions, in 8 subjects ([Valero-Cuevas et al. 1998](../appendix/sources.md#valerocuevas1998)).
- *Model* (H2g): palmar 38.8 N against 27.9 (4.1) N, +2.7 SD; medial 2.2 N against 22.9 (7.8), −2.7 SD; dorsal 4.1 N against 7.5 (1.5), −2.3 SD. The distal and lateral directions pass.
- *Cause* (R28a): for medial and dorsal, "the fixed-share extensor network"; in the cadaver fingers the shares change with posture and load. For palmar, the long flexors' slips are stronger than measured; that belongs to the forearm lane.
- *Planned:* a load-dependent extensor network, checked against cadaver fingers loaded at known ratios ([Valero-Cuevas et al. 2007](../appendix/sources.md#valerocuevas2007)).

**The staged hand's pinches** (`hand_h2_grip`, `pinch_between_the_thumb_and_the_index_against_the_norms`).

- *Measured:* the pooled norms of men and women aged 18 to 25 ([Massy-Westropp et al. 2023](../appendix/sources.md#massywestropp2023)): tip 5.80 (2.16) kg, palmar 7.50 (2.29) kg, key 8.45 (2.35) kg.
- *Model* (H2g): tip 0.27 kg (−2.57 SD), palmar 0.47 kg (−3.07 SD), key 0.00 kg (−3.60 SD). Hand round H2h reads 0.00 kg for every pinch with no restraint at the thumb base; with the restraint's posture held fixed, no pinch is feasible.
- *Cause* (H2g): "The thumb's base cannot balance a load." Pushed at its middle joint, the model's thumb holds 1 to 17 N where 8 adults held 26 to 105 N ([Li et al. 2003](../appendix/sources.md#li2003thumbmotor), abstract). The long thumb flexor is not the limit: it carries 22 to 27 N of a 126 to 162 N ceiling. The joints' own passive moments are left out of the hand's balance.
- *Planned:* the thumb base's measured passive restraint ([Kalshoven et al. 2024](../appendix/sources.md#kalshoven2024)), built in H2h and found too compliant (below), and a tip-pinch posture from one study instead of three.

**The staged thumb's forces and laxity** (`hand_h2_grip`, four tests added in hand round H2h, all failing).

- *The thumb tip's force in five directions* (T-P3): 9 of 10 cells fail, 0.8 to 3.2 SD low.
- *The thumb's force envelope at its first phalanx* (T-P4): 5,403 N² against 20,628 (7,747), −1.97 SD; and *the share a median-nerve block takes* (T-P5): 2,265 N² after the block, −1.89 SD.
- *The thumb base's laxity in living thumbs* (`valerio2024`): the cadaver restraint laws let the base turn 0.37 to 0.62 rad under the loads at which living thumbs turned 0.10 to 0.24 rad (+2.5 to +10 SD).
- *Cause* (H2h): the cadaver laws of the thumb base are 2 to 6 times more compliant than a living, relaxed thumb; with the restraint free, the base swings out of the pinch posture.

**The staged hand in the 8.5 kg curl** (`hand_h2_curl`, ignored): it stops at the start, with nine muscles of the hand at their ceiling. What binds is still the little and ring fingers' slips of the superficial flexor, which belong to the fibre-length rounds (R26a, R26b).

**One that now passes.** The index finger's sideways push failed until H2g compared it like for like: the model's 22.3 N lies 0.32 SD below the two studies that held the hand fixed ([Where the numbers come from](evidence.md)).

## The nerves

**The ulnar nerve in Mihata's dissected arms** (`nerves`, `ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion` and `ulnar_strain_with_wrist_extension_at_90_degrees_in_mihata_s_specimens`).

- *Measured:* the ulnar nerve between the arcade of Struthers and the cubital tunnel stretches 9.3 ± 2.6 % as the elbow bends from straight to 90°, in 7 fresh-frozen arms (2 women, 5 men, 66.4 years), with the forearm fully turned palm up and the wrist fully bent back ([Mihata et al. 2025](../appendix/sources.md#mihata2025)). The test's band is 6.7 to 11.9 %. In the same arms, bending the wrist back at 90° stretched it 2.8 ± 1.9 %, and turning the forearm changed it by −0.1 ± 0.5 %.
- *Model* (neurovascular round 3, at the paper's posture, with the nerve's bed opened as the dissection left it): **6.39 %** with the elbow, a failure; **0.12 %** with the wrist, a failure; 0.01 % with the forearm, a pass. With the bed intact the elbow series would give 7.03 % and pass.
- *Cause* (neurovascular round 3, derived from its diagnostics): both ends of the measured stretch are carried by the humerus in the model, so the bed between them does not lengthen at all as the elbow bends; all of the 6.39 % is nerve drawn out past the tunnel, uniformly along the stretch, where the specimens' strain rose towards the tunnel (6.4 to 14.1 %). So the shortfall lies in the nerve's path behind the medial epicondyle, not in the bed. The earlier reading, that opening the bed let the nerve take up slack, is superseded.
- *Planned:* a path behind the medial epicondyle that lengthens with flexion, taken from a measured course, for the anatomy or nerves lane. It is not to be tuned to Mihata. Both assertions stay failing until then.

## The soft tissues

Soft-tissue round ST1 printed these readings beside its tests. They are not asserted as tests.

- *The bursa under the triceps tendon* (T-B1): on the curl re-recorded by tissue round 20, the triceps bodies lie up to 4.47 mm off the olecranon's tip as the atlas marks it, and 5.29 mm off the tip as built, in near extension, where the target, derived in an earlier round, is under 0.2 mm. The long head now lies on the bone from about 85° of bend. The cause is the atlas's geometry: it draws the tendon 3 to 9 mm above the bone over the tip's first 5 mm. It waits for gap-free surfaces, the fat pads and the bursa.
- *The pressure under the fascia:* in the round's first runs the sleeve over biceps read 30.7 to 33.8 mmHg at the end of the curl, inside the round's band of 30 to 49 mmHg, taken from pressures measured inside biceps ([Vedsted et al. 2006](../appendix/sources.md#vedsted2006), abstract, and a second study). On the merged model the short head reads 22.7 mmHg.
- *The space between the muscles:* the atlas bodies leave 0.13 of the section empty, against 0.048 in nine donated arms (+4.3 SD). The volume surfaces, not yet the default, give 0.052 and pass.

## Comparisons with the model itself

The two tests of this kind that failed on I1's count now pass.

- **A muscle held at both ends** (`tissue_muscles`): the long head of triceps's tissue body pulled 1.008 times as hard as its line muscle, just above the test's window, which ends at 1.0. Tissue round 20 found the cause: its insertion's footprint had been measured from the olecranon's tip as the atlas drew it, which joint round 16 had moved 3.56 mm. Bound on its measured footprint, from the tip as built, it pulls 0.860 and 0.963 of its line and passes.
- **The welded hand against the grip law** (`grasp`, `the_arm_curls_two_kilograms_held_by_friction`): it passes since passive round M1. Its report did not trace why.

**A mismatch printed, not tested.** In the tissue arm's curl the relaxed lateral head of triceps pulls 177.5 N as a body at the end, where its line muscle in the same state pulls 8.8 N (tissue round 20). The bodies' fibres keep the published passive curve, while the lines, and the controller that reckons with them, take the softer measured one. Which curve the tissue should take is for the next tissue round.

## Disagreements recorded in their chapters

Other disagreements are printed, not asserted as tests. The tissue arm's controller reckons the model's error at −23.1 N·m late in the curl. The shoulder has moment arms of the wrong sign. The elbow opens too far with its front bundle cut. These and others are listed in [What the model leaves out](../arm/limits.md), with the chapters that measure them.

## What this page leaves out

- **The ignored tests.** The latest run counted every test that is not ignored. The ignored ones, 123 of them, take minutes to hours each or test an option; they were not re-run, and their failures here are as their rounds last reported them.
- **The other comparisons in the ignored suites.** Joint round 17 lists further failing functions in the seated elbow's older rig suites, by name only. Only the readings the reports print are given here.
- **Causes that are guesses.** Where a report marks its cause as a judgement, so does this page. Where no report gives a cause, none is given.

## Summary

- The last run on the merged model, on 28 November 2026, counts 32 failing tests: 19 against measurement, 12 chapter-number tests and one check of the desktop application. None compares the model with another form of itself any longer. Since then the laboratories' chapter-number tests have been re-pinned, and that uncovered a twentieth failure against measurement: the grip with the wrist bent.
- At the wrist: ulnar deviation strength, strength across studies and against Holzbaur's men, two flexors' fibre ranges, extensor carpi ulnaris's leverage as the forearm turns, and the carpal and radio-ulnar spaces against bias-corrected CT.
- At the elbow: bending strength at 15° (new, from the measured biceps). The relaxed elbow's stiffness now passes, low. At the shoulder: supraspinatus with the blade fixed. The seated elbow's rigs, axes and carrying angle fail in ignored tests.
- In the hand: the default grasp's squeeze, its grip with the wrist bent (found in Q1) and its tenodesis (new, where the passive curve is extrapolated), and the staged hand's fingertip forces, pinches, thumb forces and laxity, and curl. In the nerves: Mihata's elbow and wrist series, whose cause lies in the nerve's path.
- Each failure is kept failing. The causes known point mostly at parts chosen without measurement, or measured only in part: the middle-of-range rule, the passive curve beyond its measured range, the fixed extensor shares, the thumb base's cadaver laws, the nerve's path behind the elbow.

**Next:** the part on shapes built from numbers: [A muscle from a few numbers](../shapes/swept-sections.md).
