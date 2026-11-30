# Where the model and the measurements disagree

**The question.** Which of the model's comparisons with measurement fail today, by how much, and does anyone know why?

[What the model leaves out](../arm/limits.md) lists what is not in the model yet: tissues not built, parts staged, values calibrated. This page covers the other half: what is in the model and still disagrees with a measurement. Each disagreement is kept as a failing test. None is loosened to make it pass, for the reasons in [Where the numbers come from](evidence.md).

Each entry gives:

- the measurement: its source, and how many people or specimens it rests on;
- the model's value, with its SD score (how many standard deviations it lies from the measured mean) where the reports give one;
- the cause, in the reports' own words where they have one;
- what is planned.

Everything here is as the reports of 28 and 29 November 2026 give it. The full count below is the last run of every test on the merged model, on the evening of 28 November; the rounds of 29 November counted on their own branches, and their counts follow it. By the end you will be able to say, for each region of the arm, which comparisons fail, which part of the model each points to, and which failures belong to parts that are staged rather than on by default.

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

**The rounds of 29 November 2026** each ran every test on their own branch, merged with the rounds before them:

- **hand round H2i**, after merging carpus round 5 and Q1: 1,484 passed, 24 failed and 124 ignored. Carpus round 5's three like-for-like wrist tests were among the failures; Q1's re-pins had cleared 11 chapter-number failures;
- **carpus round 6**, after merging H2i: 1,485 passed, 27 failed and 124 ignored. Its three new tests of the pisiform and flexor carpi ulnaris are the difference;
- **passive round M2**, before merging carpus round 6: 1,488 passed, 26 failed and 125 ignored. Its two new tests against `pinter2010` are the difference. After the merge it re-ran only the suites the merge touched.

- **hand round H2j**, after merging passive round M2 and carpus round 6, and with its fix of the grasp's extensor paths (the tenodesis test passes): 1,490 passed, 29 failed and 125 ignored; its one chapter-number failure (the real elbow's curl, whose adaptive step count moved from 2,215 to 2,200) was then re-pinned.
- **carpus round 7**, after merging H2j, passive round M2 and book pass W7, with the measured pisiform adopted and re-seated: 1,491 passed, 29 failed and 125 ignored; its one chapter-number failure (the same curl's step counts, 894 and 2,224) was then re-pinned. The pisiform's turns now pass, and flexor carpi ulnaris's lever at 20° of tilt fails.
- **hand round H2k**, after merging carpus round 7, lane LS1 and the laboratories' lane L1, with the thumb's metacarpal seated on its trapezium: 1,499 passed, 33 failed and 126 ignored. The difference from carpus round 7 is LS1's four tests of the elbow flexors' load sharing (against measurement) and H2k's new test that every thumb muscle's path is continuous, which failed on flexor pollicis longus at the thumb's knuckle, a break older than the round; its five chapter-number failures were re-pinned.
- **hand round H2l**, with the flexors held at their sheaths' measured pulleys and the thumb's lever description centred at the joint: the path test passes, and a new one over every path of the staged hand passes too: 1,501 passed, 32 failed and 126 ignored, the 32 those of hand round H2k less its path test.
- **hand round H2m**, with the bent-wrist grip compared like for like (one new test against `mogk2003`, failing) and the thumb CMC's measured range in each direction: 1,501 passed, 33 failed and 127 ignored, the 32 of hand round H2l and the new held-wrist grip test.
- **hand round H2n**, with the thumb's short muscles' fibre lengths pooled over both dissection series: 1,501 passed, 33 failed and 128 ignored, the same 33 as hand round H2m; the thumb's tests still fail with new numbers.
- **hand round H2o**, with every small hand muscle on the 2.7 µm basis and the pulp pinch posed at one study's measured whole-hand posture: 1,501 passed, 33 failed and 128 ignored, the same 33 as hand round H2n; the pulp pinch now fails without leaning on the thumb base's stop.
- **hand round H2p**, with the palmar pinch a three-jaw chuck like for like, the default hand's lumped interossei on the staged hand's rule and the thumb knuckle's sideways range derived: 1,508 passed, 33 failed and 128 ignored on its base, and the same after its re-pins. The default hand's squeeze now passes; the staged hand's path check fails at the knuckle's new corner (below); six chapter-number tests that read the default hand were re-pinned. Merged with elbow ligament round LG1, whose measured anterior bundle makes three elbow checks fail (its report): 1,506 passed, 36 failed and 129 ignored; LG1's three are not yet in the list below.
- **hand round H2q**, with the thumb CMC's flexion and abduction restraint and the pinch postures in the angles they were measured in (a joint coordinate system on the trapezium, not the model's turns about Crisco's axes) and the short thumb flexor held at its insertion: 1,510 passed, 35 failed and 130 ignored. The 35 are hand round H2p's 36 after its merge with LG1, less the staged hand's path check, which passes again; the thumb's tests fail with new numbers (below).
- **hand round H2r**, with the long finger flexors' measured wrist levers (a cam on their held wrist cylinder, `rolecki1978`), FDS's operating length at maximal effort (`hauraix2018`; FDP and FPL by judgement) and the default hand's tendons given the staged hand's PIP and DIP excursion: 1,504 passed, 51 failed and 131 ignored before its re-pins. Of the 51, 3 are tissue tests that fail on the merged base too (two in `tissue_belly`, an untouched crate, and `tissue_muscles`'s drift, the same 0.0038 on the base model), 9 were chapter-number tests of the model's own values, re-pinned, and 1 was a scaling fault in the new cams, fixed. Against hand round H2q's 35: Holzbaur's men now pass in wrist flexion, and three tests fail anew, each because the finger flexors' measured levers are larger bent toward the palm than bent back: the held tendons' 10 % window (`horii1993`, measured on the wrist's own muscles) and two checks that a held tendon's lever is its pulley's radius (below).

So the merged model fails 40 tests (hand round H2r: 1,515 passed, 40 failed, 131 ignored): **34 against measurement**, two checks of the model's own construction that the finger flexors' measured levers contradict (below), three tissue tests that fail on the merged base before hand round H2r (lane S1's coarse-and-fine check, named in its report, and a held muscle's drift), and the check of the desktop application. The 34 are:

- at the wrist's muscles, 11: the wrist's strength in two tests (the passive moment at full extension, the studies of men; Holzbaur's men pass since hand round H2r), Delp's three like-for-like tests, two flexors' fibre ranges, the held tendons' window (FDS and FDP, since hand round H2r), extensor carpi ulnaris as the forearm turns, and the pisohamate span, flexor carpi ulnaris's change of sign and its lever at 20° of tilt;
- the wrist's bones against CT, 2;
- at the elbow, 10: bending strength at 15°, the bending and straightening curves against `pinter2010`, lane LS1's four tests of how the elbow's flexors share a load, and ligament round LG1's three tests of the measured anterior bundle;
- at the shoulder, 1;
- in the hand, 8: the default hand's grip with the wrist bent in two tests (braced and held, since hand round H2m; below), and the staged hand's six (its squeeze passes since hand round H2p);
- in the nerves, 2.

None fails against another form of the model itself. The relaxed elbow's stiffness, which failed before, now passes (below). Every test the run ignores (long measurements, and options such as the seated elbow) was left out of the count; the ignored ones below are as their rounds report them.

**Earlier counts.** The reports of 28 November 2026 give different counts. They counted different things, at different points in the day.

- **Integration lane I1**, on the merged model at commit `26fc146d` earlier that day: 1,466 passed, 24 failed and 122 ignored. Of the 24, 11 were against measurement, 2 against the model itself and 11 chapter-number tests, which I1 re-pinned.
- **The book pass**, run on the merged model at commit `32d4e8f1`: 1,420 tests passed, 12 failed and 117 were ignored. By then every chapter-number test had been re-pinned to the merged model.
- **The modelling lanes**, earlier the same day, each on their own branch: joint round 19 counted 34 failures, hand round H2g 32, carpus round 4 37 (34 after its own re-pins), R26b 33 after its re-pins, and the soft-tissue round ST1 34. Their counts include about twenty chapter-number tests that the book pass later re-pinned.
- **Between I1's count and the latest**, joint round 20 made the bias-corrected joint spaces a test (2 failures), hand round H2h added four tests of the staged thumb (all fail), passive round M1 added the strength at 15° and the tenodesis and made four that its report names pass, and neurovascular round 3 asserted Mihata's wrist series (1 failure).

Some comparisons are **ignored** in the ordinary test run: they are long, or they test a part that is an option, such as the seated elbow. Several of them fail too, in the same places as their rounds report. They are listed below with the rest, marked as ignored.

## The wrist's muscles (the default line model)

**Delp's ten men, like for like** (`atlas_forearm`; three tests new in carpus round 5).

- *Measured:* ten healthy men aged 23 to 33 ([Delp et al. 1996](../appendix/sources.md#delp1996), re-read from its page images). Bending: the mean curve's 11.1 N·m at 40° of flexion, with an SD of 3.66 N·m derived from the figure's 95 % interval. Tilting: palm down, at three wrist angles only, with Table 1's means and ranges.
- *Model* (carpus round 7, the pisiform as measured; hand round H2k, the thumb's tendons following its seated metacarpal; hand round H2r, the finger flexors' measured wrist levers): bending at 40°, 19.8 N·m, +2.37 SD (17.0, +1.60 before hand round H2r) (`wrist_flexion_moment_at_40_degrees_compared_with_the_ten_men_s_mean`); the greatest tilt towards the little finger, 8.65 N·m against 9.5 (2.2), −0.38 SD, passes, and the same at the neutral wrist, 6.80 N·m against 9.1, −1.05 SD, fails (`wrist_deviation_strength_compared_with_delp_1996_in_its_posture`); 2 of Table 1's 6 values inside the ten men's ranges (`wrist_deviation_moments_at_delp_1996_s_three_positions_lie_in_the_ten_men_s_ranges`; below). Tilting towards the thumb passes (−0.26 SD). All three tests fail. Carpus round 5, with the pisiform on the row: +1.35 SD, −1.83 and −1.65 SD, 3 of 6.
- *Cause:* bending, the shape: until hand round H2r the model's flexors were strongest with the wrist bent back, the men's with it bent forward; with the finger flexors' measured levers the model's curve peaks at 9° toward the palm, but higher than any of the men's, and the men's fingers were held flexed where the default hand has no finger joints. Tilting, flexor carpi ulnaris (below). Until carpus round 7 two of the three Table 1 values inside their ranges, both at full tilt towards the little finger, were inside only because of a fault in flexor carpi ulnaris's path; by the owner's rule of 29 November 2026 they were not passes, and they now fail (below).
- *Done* (carpus round 7): the measured pisiform, which removes the fault, is the default. [The wrist as two rows of bones](../arm/carpus.md#the-strength-tests-made-like-for-like) gives the tables.

**Flexor carpi ulnaris and the pisiform** (`carpus_round6`; three tests new in carpus round 6, two failing since carpus round 7).

- *The pisiform's turns* (`pisiform_turns_compared_with_moojen_2001_in_living_wrists`): against 11 living wrists ([Moojen et al. 2001](../appendix/sources.md#moojen2001)), 6 of 32 comparisons failed beyond 2 SD, by up to 4.9 SD, while the model carried the pisiform with the row. With its measured turns (carpus round 7) none fails: **passes**.
- *The pisohamate span* (`the_pisohamate_span_keeps_its_length_as_in_the_brown_database`): in 60 living wrists the pisiform's pole stays within 2 mm of its neutral distance from the hook of the hamate ([Akhbari et al. 2019](../appendix/sources.md#akhbari2019)); the model's span fails in 4 of 12 postures (6 on the row), every one a tilt: it shortens by 4 to 6 mm at 22° to 34° towards the little finger where the living span holds within 2 mm, and lengthens towards the thumb. Every bending bin passes.
- *The change of sign* (`fcu_deviation_lever_changes_sign_where_loren_1996_measured`): flexor carpi ulnaris's tilting lever does not cross zero up to 40° (0.8 mm there), against a window of 18.7° to 23.2° about Loren's 21.4° ([Loren et al. 1996](../appendix/sources.md#loren1996)); on the row it crossed at 27.3°. No other series read shows a crossing.
- *Cause:* the old crossing was an artefact of the path (carpus round 6): carried on the row, the pisiform let the muscle's last span shrink from 10 mm to 1 mm and flip. The span's remaining miss is the pisiform's slide on the triquetrum, 0.16 mm per degree of tilt (measured), which no single centre of turning gives; re-seating the pisiform (carpus round 7) did not change it. The missing crossing has no known cause: Loren's fall comes from a fifth-power term in a fit to five arms, and with the ligaments allowed to go slack (built in carpus round 7 as an option, its slack length judged) FCU pulls on the pisiform alone, which still tilts the hand toward the little finger by about 4 mm, so even that cannot cross.
- *Planned:* a driven slide of the pisiform for the span. Nothing measured is planned for the crossing.

**The wrist's passive moment** (`atlas_forearm`, `wrist_strength_compared_with_measurements`).

- *Measured:* the relaxed wrist's flexing moment at full extension, 1.2 N·m ([Delp et al. 1996](../appendix/sources.md#delp1996), as R30a reads it); the test asks for 0.8 to 2.0 N·m.
- *Model:* 0.3 N·m (carpus rounds 5 and 6). It has failed since passive round M1 gave the line muscles the softer measured passive curve. The two strength checks this test held until carpus round 5 moved to the like-for-like tests above.
- *Cause and plan:* not traced.

**Bending the wrist, against every study of men** (`wrist_strength_compared_with_every_isometric_study_of_men`).

- *Measured:* the isometric studies of men in the registry, of 6 to 27 men each, each compared in its own posture. The register's finding `wrist-strength-across-studies` lists them, with their subjects.
- *Model:* weighted across the studies, extension −1.56 SD and flexion +1.29 SD on the committed model (hand round H2k; −1.62 in carpus rounds 5 and 6, with the pisiform on the row). R26b gave −1.87 for extension and +1.14 for flexion, carpus round 4 −1.79 and +1.13.
- *Cause:* not separated. The register's finding records that the studies themselves differ by about a factor of two in extension.
- *Planned:* no round is assigned.

**Bending the wrist, against each of Holzbaur's men** (`wrist_strength_compared_with_each_man_of_holzbaur_2007`).

- *Measured:* the wrist moments of five men ([Holzbaur et al. 2007](../appendix/sources.md#holzbaur2007mom)), the model scaled to each.
- *Model:* 0.85 of their flexion (hand round H2k; 0.83 with the pisiform on the row).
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
- *Model:* 7.89 N·m and −1.80 N·m (7.94 and −1.85 before hand round H2k): both outside. Two of the six values are inside (4 of 6 fail).
- *Cause:* the two full-tilt values passed until carpus round 7 (4.27 and 4.61 N·m), and only through a modelling fault. The pisiform rode on the proximal row, so flexor carpi ulnaris's last span collapsed from 10 mm to 1 mm by 28° and its lever flipped, and FCU turned from an ulnar to a radial deviator. A pass that rests on a fault does not count (the owner's rule of 29 November 2026). With the pisiform turned as 60 living wrists measured and seated where they put it ([Akhbari et al. 2019](../appendix/sources.md#akhbari2019)), FCU keeps its lever and both values fail. They are honest failures and the test is not loosened.
- *Planned:* no measured mechanism that weakens the ulnar deviators at full tilt is in the model. The pisohamate and pisometacarpal ligaments going slack was built as an option and tried: it rests on a judged slack length, steps FCU's lever at the neutral wrist, and in living wrists the span it would need to shorten keeps its length. It is not adopted.

**FCU's lever at 20° toward the little finger** (`carpus_round5`, `fcu_deviation_lever_compared_with_loren_1996_in_the_neutral_forearm`; failing since carpus round 7).

- *Measured:* 5.4 mm from Loren's fitted curve in 5 cadaver arms ([Loren et al. 1996](../appendix/sources.md#loren1996)), SD 4.7 mm (judged from his standard error); window two SD.
- *Model:* 15.4 mm, +2.12 SD. On the atlas's seat of the pisiform it was 14.6 mm, +1.96 SD, and passed.
- *Cause:* carpus round 7 moved the pisiform to the Brown database's mean place on the triquetrum, 1.9 mm towards the little finger, which lengthens FCU's tilting lever by about 1 mm at every angle. The atlas's seat contradicted the measurement, so its pass did not count. The model's lever stays near 15 mm where Loren's falls: neither the turns nor the seat reproduce his fall.

## The shoulder

**Supraspinatus with the shoulder blade fixed** (`atlas_shoulder`, `shoulder_fibre_lengths_over_the_ranges_of_motion`).

- *Measured:* the same 0.40 limit as at the wrist. The fibre length itself is the mean of three measured series (the register's finding `supraspinatus-shortest-with-fixed-blade`).
- *Model:* 0.38 of optimal (the book pass; 0.377 in the register's finding), with the arm raised far forward and out to the side.
- *Cause:* the fixed blade. With the blade fixed, all of that raise happens at the ball joint, which in living shoulders supplies only about two thirds of it. The moving blade is built and keeps the fibres inside the limits ([The moving shoulder girdle](../arm/shoulder-girdle.md)).
- *Planned:* the failure goes when the moving blade becomes the default.

## The elbow

**Bending strength near the straight arm** (`atlas_arm`, `elbow_strength_compared_with_frey_law_2012`; new in passive round M1).

- *Measured:* the greatest bending torque of 30 men at five elbow angles ([Frey-Law et al. 2012](../appendix/sources.md#freylaw2012)), the model scaled to their size. Frey-Law subtracted each angle's relaxed torque from the peaks, and since passive round M2 the test subtracts the model's relaxed moment too. The test asks for the model within 2 SD at every angle.
- *Model:* 27.9 N·m at 15° against 56.4 (13.5): −2.11 SD like for like (29.0 N·m and −2.03 SD as built; −1.84 before passive round M1). The other four angles pass ([Stage 3](../muscle/whole-arm-1d.md)).
- *Cause* (passive round M1): the biceps' measured operating length, 1.307 at 25° from eight living arms, replaced a calibrated value that "had been fitted to this test". Research lane R29b foresaw it. The subtraction makes it slightly worse: the relaxed muscles' pull there is only 1.10 N·m, so passive force cannot explain a shortfall of about 28 N·m (passive round M2).
- *A likelier reading* (passive round M2, a judgement): Frey-Law's 15° is the dynamometer's set angle. In the one study that photographed the elbow during each contraction, a set 15° was a measured 35° ([Pinter et al. 2010](../appendix/sources.md#pinter2010)). Mapped to the measured angles, every Frey-Law point lies within 1.1 SD, 15° at −1.09 SD. That transfer between two postures is judged, so it is printed beside the test and does not replace it.
- *Planned:* none decided. Whether the calibrated value that remains, for brachialis, pronator teres's humeral head and extensor carpi radialis longus, should be re-fitted by its own criterion now that biceps is measured, or kept until brachialis is measured, is the owner's question.

**The elbow's torque against its measured angle** (`atlas_arm`, `elbow_flexion_torque_angle_shape_compared_with_pinter_2010` and `elbow_extension_torque_angle_shape_compared_with_pinter_2010`; new in passive round M2).

- *Measured:* 11 adults, 6 men and 5 women aged 22 to 44, the upper arm level at shoulder height and the elbow's angle photographed during every contraction ([Pinter et al. 2010](../appendix/sources.md#pinter2010)). Each person's torques are given as a share of their own average over the 20 contractions in that direction, so the curves compare shape, not size. The tests ask for every point within 2 SD.
- *Model* (passive round M2, in Pinter's posture, normalised as Pinter normalised): bending fails at −2.08 SD, at 104° with the upper arm brought 44° forward, and agrees near the straight arm (+0.64 SD at 32°). Straightening fails at +3.27 SD at 20°: the model's straightening torque falls only from 32.3 to 26.7 N·m between 20° and 116°, where living elbows rise to a peak near 50 to 60° and fall again.
- *Cause* (passive round M2, a judgement): for straightening, the triceps' operating lengths in this posture are the place to look; the triceps' operating length has been measured only in cadavers. Not the passive curve.
- *Planned:* a living triceps' operating length (a data request).

**How the elbow's flexors share a held load** (`flexor_sharing`, four tests new in lane LS1).

- *Measured:* each flexor's EMG as a share of its maximum, with fine wires in brachialis, in 9 people (6 men and 3 women, 22 to 34) holding 4.8 and 7.2 N·m at 90°, palm up and palm down ([Naito et al. 1998](../appendix/sources.md#naito1998)); and the order in which the flexors stiffen under shear-wave elastography, in 13 men ([Grinspan et al. 2023](../appendix/sources.md#grinspan2023)). The windows are research lane R35a's, from the measured spreads.
- *Model* (the line muscles' controller in each study's posture, the forearm's turn held by its own muscles as the people's was): palm up at 7.2 N·m, brachialis works 1.34 times as hard as the long head of biceps, against a window of 0.30 to 1.20 (`elbow_flexor_activation_ratios_in_supination_compared_with_naito_1998`); palm down, brachioradialis falls to the activation floor with both heads of biceps, where people used it at 22 % of maximum (`…_in_pronation_…`); 7 of 16 single activations fall outside Naito's mean ± SD (`elbow_flexor_activations_compared_with_naito_1998`); and every muscle's force rises in step, where living biceps stiffens last, 3.6 SD from the model at 10 % of maximum (`elbow_flexor_force_profiles_compared_with_grinspan_2023`). At 4.8 N·m palm up every ratio passes.
- *Cause* (lane LS1): least squared activation switches each muscle on in proportion to its capacity, and brachialis has 44 % of the four flexors' capacity, the short head of biceps, at 0.556 of its optimal length with the shoulder flexed, 3 %. Palm down, biceps and brachioradialis both turn the forearm palm up, so the cheapest answer is pronator teres. In the curl, which holds the forearm's turn with a support, that hold is the largest single cause of brachioradialis's high share (1.12 times the long head, against 0.62 with the forearm balanced). No other cost tried passes every window.
- *Planned:* the forearm balanced in the curl's controller (proposed to the tissue lane); a measured operating length for the short head (a data request); the sharing rule is kept ([Many muscles, one joint](../muscle/load-sharing.md#tested-like-for-like-lane-ls1)).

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
- *As tests* (`joint_round20`, joint round 20): the carpal spaces fail on the committed model, 4 of 17 inside (3 until carpus round 7 re-seated the pisiform), and the distal radio-ulnar joint's space reads 0.02 mm against its window of 1.10 to 1.42 mm. A re-seated carpus, staged as a variant, puts 14 of 17 inside. It was kept staged because it failed a like-for-like measured check that the committed model passed. Carpus round 5 found the moment towards the thumb at full tilt towards the little finger (−1.25 N·m against 1.4 to 12.4). Carpus round 6 then showed that the committed model passed that check only through a fault, and with the measured pisiform on both seats found another: flexor carpi ulnaris's lever at 20° of tilt (+2.14 SD on the re-seat, +1.96 on the committed seat). Since carpus round 7 the committed model fails that check too (+2.12), so it no longer separates the two seats; no round has yet judged the re-seat again against the present model. The radio-ulnar space fails on every seat tried and waits for bones reshaped from CT.

## The hand

The default hand, H1, closes four lumped fingers on a handle. The hand with every digit's joints, H2, is **staged**: built and checked, not on by default ([The fingers](../arm/fingers.md), [The thumb](../arm/thumb.md)).

**The default hand's tenodesis** (`grasp`, `the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest`; new in passive round M1).

- *Measured:* with every muscle at rest, bending the wrist back closes the fingers and bending it forward opens them ([Knutson et al. 2000](../appendix/sources.md#knutson2000), abstract).
- *Model:* with the wrist flexed 60°, extensor indicis found no balance below 5 times its greatest active force, the search's limit.
- *Cause* (found in passive round M2, fixed in hand round H2j): not the passive curve but the path. With the fingers fully open the extensors' knuckle pulleys wound one full turn more (extensor indicis 46 mm longer), because the pulley's turn window was centred on the hand's and the fingers' lines rather than on the tendon's end points. M1 had blamed the curve's extrapolation beyond 1.34 times the optimal length.
- *Now:* the test passes; the paths are tested for continuity over the grasp's range. Extensor indicis still goes past the curve's measured range with the fingers closed (l 1.39), flagged, in balance at 0.11 of its greatest active force.

**The default hand's grip with the wrist bent** (`arm_catchup`, `grip_strength_against_measurement_and_the_flexed_wrist`, uncovered in Q1; and `grasp`, `grip_with_the_wrist_held_by_its_own_muscles_against_mogk2003`, new in hand round H2m).

- *Measured, like for like since hand round H2m:* with the wrist held by a splint, 46 % weaker at 30° toward the palm than straight (100 adults, 60 men and 40 women, not split by sex; [Bhardwaj et al. 2011](../appendix/sources.md#bhardwaj2011)); with the wrist held by its owner, 46 % weaker in men and 41 % in women at 45° (44 % with the sexes weighted equally; [Mogk and Keir 2003](../appendix/sources.md#mogk2003)). The tests ask for each within 10 points (a judged window). The test before compared the strongest squeeze anywhere with "27 % weaker in flexion", which is O'Driscoll's wrist at 15° of extension against 35° ([McFarland et al. 2023](../appendix/sources.md#mcfarland2023)): no flexed wrist was measured there, and the 402 N are men's and women's together.
- *Model* (hand round H2r): the laboratory's curve (the wrist braced) loses 19 % at 30° (6 % before); with the wrist held by the model's own muscles it loses 23 % at 45° (12 % before). Both still fail. The strongest grip passes like for like: 382 N at the self-selected 35° of extension (−0.16 SD of 402 (131) N), and 281 N held straight (−0.39 SD of Mogk and Keir's men and women).
- *Cause* (hand round H2m): from 80° of extension to 40° of flexion the long finger flexors' fibres shorten from 0.98 to 0.72–0.78 of their optimal length, and that gives 99 % of the model's fall; the finger extensors' passive pull gives 1 %; the interossei, which do not cross the wrist, give the same at every angle. Passive round M1's 20 → 18 % was its passive curve: the one it replaced gave the flexors extra pull bent back and the extensors extra resistance bent forward. Research lane R45a found two measurable gaps and one unmeasured rule, and hand round H2r closed all three: the flexors' wrist levers, measured larger bent toward the palm (14.9 and 14.8 mm) than bent back (10.3 and 9.3 mm; [Rolecki 1978](../appendix/sources.md#rolecki1978)), where the model had one radius each (11.7 and 8.9 mm); the PIP and DIP's excursion, which the lumped hand left out (FDS 5.1, FDP 8.5 mm to the grip); and FDS at its optimal length at maximal effort with the wrist and fingers straight ([Hauraix et al. 2018](../appendix/sources.md#hauraix2018), 11 men; FDP and FPL by judgement). With them the two long flexors lose 27 % of their share of the braced grip at 30° and 45 % at 45°, about the measured loss; but the lumped interossei, which do not cross the wrist, give 97 N at every angle, 27 % of the straight-wrist grip, so the whole grip loses less. Whether all seven interossei work at full strength in a power grip is not measured.
- *Planned:* the interossei's share of a power grip (a lead); the finger extensors' passive resistance in a flexed fist ([Keir et al. 1996](../appendix/sources.md#keir1996passive)); the full curves of Popp et al. 2023 and Lee and Sechachalam 2016; a braced-and-free pair at 30° once [Di Domizio et al. 2008](../appendix/sources.md#didomizio2008) is digitised.

**The finger flexors' wrist levers against the held tendons' window** (`atlas_forearm`, `tendons_held_by_the_retinacula_keep_their_wrist_moment_arms`; and two checks of the model's own construction, `carpus_round3`, `beside_the_row_a_held_tendon_is_a_pulley_of_its_cylinders_radius`, and `arm_catchup`, `a_held_tendon_keeps_its_leverage_like_a_pulley_and_a_cut_one_bowstrings`; failing since hand round H2r).

- *Measured, two ways:* the wrist's own muscles keep their moment arms over the range ([Horii et al. 1993, abstract](../appendix/sources.md#horii1993)); the test holds every held tendon within 10 % over 45° toward its side. The finger flexors' own tendons, with the retinaculum in place, have a mean lever of 14.9 (FDS) and 14.8 mm (FDP) toward the palm and 10.3 and 9.3 mm back (four hands, [Rolecki 1978](../appendix/sources.md#rolecki1978); new test `finger_flexors::the_finger_flexors_wrist_levers_lie_within_the_four_hands`, passes).
- *Model:* FDS and FDP take their own measurement (a cam on the held cylinder), and their moment arms rise 14 % (FDS) and 18 % (FDP) over 45° toward the palm, outside the 10 % window; FPL, with no measured lever back, keeps one radius and passes. The two construction checks assert that a held tendon's lever is its cylinder's radius, which a cam is built to change; FDS is one of the held-tendons laboratory's five tendons.
- *Why it is not loosened:* before hand round H2r the finger flexors passed the window only because they were held on one radius both ways, a modelling fault by the owner's rule of 29 November 2026; their own measurement removed it. The window is the wrist muscles' and is kept for them. *For the lead:* should the window and the two construction checks be restated for tendons with a measured cam, or the cam be reverted until the levers are measured by sex?

**The default hand's squeeze** (`grasp`, `a_held_weight_needs_a_squeeze_the_finger_flexors_make`).

- *Measured:* a band of 1.5 to 3.9 N of finger-flexor tendon force per newton held, derived in research round R18e. Its top is a fingertip press measured in 15 patients ([Kursa et al. 2005](../appendix/sources.md#kursa2005), abstract); its bottom is an assumption.
- *Model:* **passes since hand round H2p**, 3.62 N per newton; 3.58 with FDP:FDS held at the measured 1.6 (hand round H2q, a sensitivity check), so the pass does not rest on the share. The lumped interossei now follow the staged hand's rule (9.20 cm² against the cadaver 6.71 cm²), so they take more of the moment. Before: 3.94 N per newton (R26a), just above the band. The two long finger flexors still share the load 2.30 to 1, where 1.6 to 1 was measured.
- *Why it counts:* a measured size replaced an undersized lump, so by the project's rule it is not a pass that rests on a fault. But the share is still set by least squared activation in one lumped joint, which loads each muscle as the square of its strength.
- *Planned:* the staged hand, where each tendon is set by its own joint's balance.

**The staged hand's fingertip** (`hand_h2`, `the_index_fingertips_largest_forces_lie_within_the_measured_spread`, test T-F2).

- *Measured:* the index fingertip's greatest force in five directions, in 8 subjects ([Valero-Cuevas et al. 1998](../appendix/sources.md#valerocuevas1998)).
- *Model* (hand round H2j; H2g's palmar was 38.8 N): palmar 37.7 N against 27.9 (4.1) N, +2.4 SD (**derived**); medial 2.2 N against 22.9 (7.8), −2.7 SD; dorsal 4.1 N against 7.5 (1.5), −2.3 SD. The distal and lateral directions pass.
- *Cause* (R28a): for medial and dorsal, "the fixed-share extensor network"; in the cadaver fingers the shares change with posture and load. For palmar, the long flexors' slips are stronger than measured; that belongs to the forearm lane.
- *Planned:* a load-dependent extensor network, checked against cadaver fingers loaded at known ratios ([Valero-Cuevas et al. 2007](../appendix/sources.md#valerocuevas2007)).

**The staged hand's pinches** (`hand_h2_grip`, `the_thumbs_pinches_against_the_norms`; `pinch_between_the_thumb_and_the_index_against_the_norms` until hand round H2p).

- *Measured:* the pooled norms of men and women aged 18 to 25 ([Massy-Westropp et al. 2023](../appendix/sources.md#massywestropp2023)): tip (its "2-point", pulp on pulp) 5.80 (2.16) kg, palmar (its "3-point", the thumb against the index and middle finger together) 7.50 (2.29) kg, key 8.45 (2.35) kg.
- *Model* (hand round H2q): the thumb base's measured angles are Euler angles on the trapezium, not the model's turns about Crisco's axes. The postures and the base's flexion and abduction restraint are now set in them. Before, Cooney's tip-pinch metacarpal stood 13.4° from where he measured it, and the base's flexion stop lay at a measured 31° instead of 35.5°. Tip 0.16 kg (−2.61 SD); chuck 0.88 kg (−2.89 SD), still meeting only at the base's measured flexion end; key 0.72 kg (−3.29 SD), meeting inside the range and holding 0.32 kg without the restraint. The gathered postures leave the pads 37 to 52 mm apart, which no measured spread of the links closes: the cause is gathering each joint from another study, not the hand's geometry.
- *Model* (hand round H2p): the palmar pinch is now a three-jaw chuck, like for like: the thumb against the index and the middle finger on jaws 10 mm apart, the load shared equally ([Baud-Bovy and Soechting 2001, abstract](../appendix/sources.md#baudbovy2001)). No study measured the whole chuck, so its posture is gathered from five studies' joints; the thumb's knuckle is the one maximal palmar pinch on a gauge in both sexes ([Gryson et al. 2023](../appendix/sources.md#gryson2023)). It reads 0.67 kg (−2.98 SD). It meets only at the base's flexion stop and holds nothing without the base's restraint, and it gives 0.64 to 1.42 kg over the judged gap, share and base angle. The tip pinch reads 0.21 kg (−2.59 SD) with the thumb knuckle's sideways range derived from measured arcs (−15.6 to +18.7°, a judged ±10° before), its measured 13.5° no longer held at the range's end. Key 0.71 kg (−3.29 SD).
- *Model* (hand round H2o): the tip pinch is posed at one study's measured whole-hand pulp pinch, ten men pinching as hard as they could between jaws 5.5 cm apart ([Goislard de Monsabert et al. 2014](../appendix/sources.md#goislard2014)), the pads meeting their jaws by at most 0.74 of that study's SD per joint: 0.24 kg (−2.58 SD), the thumb base inside its range and needing no restraint, the index's extensors giving out first and then the thumb knuckle's sideways balance (2.5 times short). Palmar 0.80 kg (−2.92 SD), key 0.71 kg (−3.29 SD), at mixed postures that meet only at the base's flexion stop. The palmar comparison is not like for like (a two-digit pinch against a three-digit norm) and stays failing until a measured three-jaw chuck replaces it. Before (hand round H2n, with the thumb base yielding under its cadaver restraint): tip 0.60 kg (−2.41 SD), palmar 1.07 kg (−2.80 SD, only with the base's abduction yielding 22.6°, 2.3 of Cooney's SD), key 0.71 kg (−3.29 SD), the base at the end of its flexion range. With no restraint at the thumb base the muscles hold a tip pinch of 0.35 kg and no other. Hand round H2l read 0.47, 0.48 and 0.71 kg on the halved ranges; hand round H2m, with each direction's measured range, 0.57, 0.85 and 0.71 kg. Hand round H2i read 0.96, 0.74 and 0.69 kg; hand round H2k, with the metacarpal seated on its trapezium, 0.63, 1.17 (only with the base yielding 31°) and 0.77 kg.
- *Cause* (H2i, H2k, H2l): the thumb base's two axes had been laid from the wrong bone (fixed in H2i); the metacarpal's base lay 2.5 mm inside the trapezium, and the better numbers of H2i and H2j rested on that (fixed in H2k: by the project's rule they were not passes); and the centre at which Smutz's levers are taken to act, which no source places, had been moved onto the metacarpal's long axis, 9.6 mm from Crisco's flexion axis (H2l: now the point nearest both axes, at the joint, derived). The short thumb muscles' fibre lengths came from one donor (H2n: now the mean of ten limbs). They still fail: the thumb knuckle's sideways balance is 4.3 times short in the tip pinch, mostly because the pads touch 65° off the thumb pad's centre at the ends of the ranges (H2m, H2n), not for want of a ligament (none could carry the 2.3 N·m missing); the base's flexion is 1.2 to 1.5 times short; in the tip and key pinches the index finger's extensors are at their full strength; and the cadaver restraint ([Kalshoven et al. 2024](../appendix/sources.md#kalshoven2024)) is softer than living thumbs.
- *Planned:* one study's whole three-jaw chuck and key pinch (data requests), the thumb knuckle's sideways axis, the base's living restraint, and the index's extensors (the forearm lane).

**The staged hand's paths** (`hand_h2k`, `every_hand_path_is_continuous_over_every_joint_it_crosses`; a check of the construction): **passes again since hand round H2q.** In hand round H2p both heads of the short flexor jumped 1.6 mm near the knuckle's full flexion when it was turned 17.8° sideways: their pulley's points, 4 mm either side of the knuckle, passed each other. The insertion is now on the first phalanx's base, 7.28 mm past the joint's centre, where the radial sesamoid and the dissected insertion put it; 1,492 sweeps, no break.

**The staged thumb's forces and laxity** (`hand_h2_grip`, four tests added in hand round H2h, all failing).

- *The thumb tip's force in five directions* (T-P3): 0 of 10 cells counted within one SD (hand round H2o: the key pinch's distal push, 52.4 N, −0.45 SD, is within, but its search stopped at the 30-round cap without settling, so it is not counted; hand round H2n 0 of 10; 1 of 10 in H2k, H2l and H2m, 3 of 10 in H2i); the two dorsal pushes overshoot, +2.0 and +1.5 SD.
- *The thumb's force envelope at its first phalanx* (T-P4): 7,218 N² against 20,628 (7,747), −1.73 SD (hand round H2o, every small muscle on the 2.7 µm basis; H2n −1.66, H2i −1.45, H2k −1.78, H2l −1.70, H2m −1.65); and *the share a median-nerve block takes* (T-P5): 3,274 N² after the block, −1.66 SD (H2n −1.61, H2i −1.58, H2k −1.84, H2m −1.68).
- *The thumb base's laxity in living thumbs* (`valerio2024`): the cadaver restraint law lets the base turn 0.44 to 0.78 rad under the loads at which living thumbs turned 0.10 to 0.24 rad (+3.0 to +13.3 SD, since hand round H2m). This test reads the cadaver law, not the axes; it moved away when the metacarpal was seated (H2k), because the same load at its head has a longer lever about the flexion axis.
- *Cause* (H2h, H2i): the cadaver laws of the thumb base are 2 to 6 times more compliant than a living, relaxed thumb. None of the four remaining reasons above is an axis placement.

**The staged hand in the 8.5 kg curl** (`hand_h2_curl`, ignored): it stops at the start, with nine muscles of the hand at their ceiling. What binds is still the little and ring fingers' slips of the superficial flexor, which belong to the fibre-length rounds (R26a, R26b).

**One that now passes.** The index finger's sideways push failed until H2g compared it like for like: the model's 21.7 N lies 0.37 SD below the two studies that held the hand fixed (hand round H2j; 22.3 N in H2g) ([Where the numbers come from](evidence.md)).

## The nerves

**The ulnar nerve in Mihata's dissected arms, as the wrist bends** (`nerves`, `ulnar_strain_with_wrist_extension_at_90_degrees_in_mihata_s_specimens` and `ulnar_gliding_by_segment_with_wrist_motion_in_mihata_s_specimens`).

- *Measured:* the ulnar nerve between the arcade of Struthers and the cubital tunnel stretches 9.3 ± 2.6 % as the elbow bends from straight to 90°, in 7 fresh-frozen arms (2 women, 5 men, 66.4 years), with the forearm fully turned palm up and the wrist fully bent back ([Mihata et al. 2025](../appendix/sources.md#mihata2025)). In the same arms, bending the wrist back at 90° stretched it 2.8 ± 1.9 %, its six 1 cm segments glided 1.9 to 5.4 mm towards the tunnel, rising towards it, and turning the forearm changed it by −0.1 ± 0.5 %.
- *Model* (neurovascular round 4, at the paper's posture, with the nerve's bed opened as the dissection left it): **6.84 %** with the elbow, a pass near the band's low edge (6.7 to 11.9 %; it was 6.39 %, a failure, until round 4); **0.08 %** with the wrist, a failure; the segments glide **0.10 to 0.14 mm**, a failure; 0.00 % with the forearm, a pass.
- *Cause* (derived): round 3 found the elbow's shortfall in the nerve's path: both ends of the stretch were carried by the humerus. Round 4 starts the nerve's turn on the groove behind the medial epicondyle and makes the tunnel its roof, from the epicondyle to the olecranon, so the bed between the stretch's ends now lengthens with flexion (21.0 % with no slide). The wrist's pull still dies in the forearm's bed below the tunnel, which grips at the cadaver value derived from embalmed arms; in the fresh arms it reached the elbow. The elbow's pass rests on the turn's radius, which is not measured (6.56 to 8.23 % over the radii the bone allows), and the segments stay uniform where Mihata's rise.
- *Planned:* a fresh-tissue bed for the forearm's first 6 cm, and a grip of the groove on the nerve, both waiting for measurements (`data-requests.md` 1.NV4). Not tuned to Mihata.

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

- **The ignored tests.** The latest run counted every test that is not ignored. The ignored ones, 126 of them in hand round H2l's run, take minutes to hours each or test an option; they were not re-run, and their failures here are as their rounds last reported them.
- **The other comparisons in the ignored suites.** Joint round 17 lists further failing functions in the seated elbow's older rig suites, by name only. Only the readings the reports print are given here.
- **Causes that are guesses.** Where a report marks its cause as a judgement, so does this page. Where no report gives a cause, none is given.

## Summary

- The last full run on the merged model, on 28 November 2026, counted 32 failing tests: 19 against measurement, 12 chapter-number tests and one check of the desktop application. The chapter-number tests have since been re-pinned. With the rounds of 29 November, through hand round H2l, the model fails 32: 31 against measurement, and the desktop check (hand round H2l's run of every test on its branch, merged with the rounds before it).
- At the wrist: Delp's three like-for-like tests, the passive moment at full extension, strength across studies and against Holzbaur's men, two flexors' fibre ranges, extensor carpi ulnaris's leverage as the forearm turns, the pisohamate span, flexor carpi ulnaris's change of sign and its lever at 20° of tilt, and the carpal and radio-ulnar spaces against bias-corrected CT. Two of Delp's values passed only through a fault in flexor carpi ulnaris's path; the measured pisiform that removes it was adopted in carpus round 7, and they now fail.
- At the elbow: bending strength at 15° (−2.11 SD like for like), the torque's shape against measured angles in `pinter2010`, bending and straightening, and how the flexors share a held load, against Naito's EMG and Grinspan's elastography (four tests). The relaxed elbow's stiffness now passes, low. At the shoulder: supraspinatus with the blade fixed. The seated elbow's rigs, axes and carrying angle fail in ignored tests.
- In the hand: the default grasp's grip with the wrist bent (its squeeze passes since hand round H2p sized its lumped interossei as the staged hand's; its tenodesis, which failed from a wrap that wound a full extra turn, passes since hand round H2j), and the staged hand's fingertip forces, pinches (0.16 to 0.88 kg; the palmar a three-jaw chuck since hand round H2p), thumb forces and laxity, and curl. Every path of the staged hand is continuous over every joint it crosses (hand rounds H2l to H2o, and again since H2q held the short flexor at its insertion). In the nerves: Mihata's elbow and wrist series, whose cause lies in the nerve's path.
- Each failure is kept failing. The causes known point mostly at parts chosen without measurement, or measured only in part: the middle-of-range rule, the pisiform carried on the row, the fixed extensor shares, the thumb base's cadaver laws, the triceps' operating length, the forearm's turn held by a support in the curl, the nerve's path behind the elbow.

**Next:** the part on shapes built from numbers: [A muscle from a few numbers](../shapes/swept-sections.md).
