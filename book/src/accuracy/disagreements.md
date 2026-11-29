# Where the model and the measurements disagree

**The question.** Which of the model's comparisons with measurement fail today, by how much, and does anyone know why?

[What the model leaves out](../arm/limits.md) lists what is not in the model yet: tissues not built, parts staged, values calibrated. This page covers the other half: what is in the model and still disagrees with a measurement. Each disagreement is kept as a failing test. None is loosened to make it pass, for the reasons in [Where the numbers come from](evidence.md).

Each entry gives:

- the measurement: its source, and how many people or specimens it rests on;
- the model's value, with its SD score (how many standard deviations it lies from the measured mean) where the reports give one;
- the cause, in the reports' own words where they have one;
- what is planned.

Everything here is as the reports of 28 November 2026 give it, and the count below is that of one run of every test on the merged model the same evening. By the end you will be able to say, for each region of the arm, which comparisons fail, which part of the model each points to, and which failures belong to parts that are staged rather than on by default.

## How many tests fail

**The count on the merged model** (integration lane I1, 28 November 2026, commit `26fc146d`, every test that is not ignored, in one run): 1,466 passed, 24 failed and 122 were ignored. Of the 24:

- **11 compare the model with a measurement.** They are left failing:
  - at the wrist, 5: ulnar deviation strength, strength across the studies of men, strength against Holzbaur's men, two flexors' fibre ranges (one test), and extensor carpi ulnaris as the forearm turns;
  - at the shoulder, 1: supraspinatus with the blade fixed;
  - at the elbow, 1: the relaxed elbow's stiffness, an option;
  - in the hand, 3: the default hand's squeeze, and the staged hand's fingertip forces and pinches;
  - in the nerves, 1: the ulnar nerve in Mihata's opened bed.
- **2 compare the model with another form of itself:** a muscle held at both ends against its line, and the welded hand against the grip law (below).
- **11 were chapter-number tests.** None compared with a measurement. Ten read numbers that two merged rounds had moved: carpus round 4, which held extensor carpi ulnaris in its groove and so changed the elbow's and the wrist's torques, and soft-tissue round ST1, which raised the loose tissue's shear stiffness from 10⁶ to 2 × 10⁶ Pa/m. The eleventh read a sentence a book lane had reworded. The lane re-measured each number, wrote it into its chapter and its test, and all eleven now pass.

So **13 tests fail on the merged model: 11 against measurement and 2 against the model itself.** Every test the run ignores (long measurements, and options such as the seated elbow) was left out of the count; the ignored ones below are as their rounds report them.

**Earlier counts.** The reports of 28 November 2026 give different counts. They counted different things, at different points in the day.

- **The book pass**, run on the merged model at commit `32d4e8f1`: 1,420 tests passed, 12 failed and 117 were ignored. By then every **chapter-number test** had been re-pinned to the merged model. A chapter-number test pins a number the model gives, or reads a number from a chapter, rather than comparing with a measurement. The book pass's 12 failures are all comparisons with measurement or with the line model.
- **The modelling lanes**, earlier the same day, each on their own branch: joint round 19 counted 34 failures, hand round H2g 32, carpus round 4 37 (34 after its own re-pins), R26b 33 after its re-pins, and the soft-tissue round ST1 34. Their counts include about twenty chapter-number tests that the book pass later re-pinned.
- **After the book pass's run**, three rounds merged. Hand round H2g made the index finger's sideways test pass. Carpus round 4 added a failing test of extensor carpi ulnaris as the forearm turns. The neurovascular round asserted Mihata's nerve comparison, which fails. The neurovascular round did not run the workspace tests, and ST1 did not re-run them after its last merge. The integration run above is the first count on the merged model since.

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

## The shoulder

**Supraspinatus with the shoulder blade fixed** (`atlas_shoulder`, `shoulder_fibre_lengths_over_the_ranges_of_motion`).

- *Measured:* the same 0.40 limit as at the wrist. The fibre length itself is the mean of three measured series (the register's finding `supraspinatus-shortest-with-fixed-blade`).
- *Model:* 0.38 of optimal (the book pass; 0.377 in the register's finding), with the arm raised far forward and out to the side.
- *Cause:* the fixed blade. With the blade fixed, all of that raise happens at the ball joint, which in living shoulders supplies only about two thirds of it. The moving blade is built and keeps the fibres inside the limits ([The moving shoulder girdle](../arm/shoulder-girdle.md)).
- *Planned:* the failure goes when the moving blade becomes the default.

## The elbow

**The relaxed elbow's stiffness** (`real_elbow_round19`, `the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest`; the relaxed muscles' passive pull is an option, not the default).

- *Measured:* 0.96 ± 0.40 N·m per radian about the elbow's rest, in 19 adults ([Wiegner & Watts 1986](../appendix/sources.md#wiegner1986)), and 1.20 ± 0.17 in 13 ([Howell et al. 1993](../appendix/sources.md#howell1993)). R29a proposes the two pooled, 1.06 ± 0.34 in 32 adults, as the test's target. On 28 November 2026 the test still compared with the first study alone.
- *Model:* 2.66 N·m per radian: +4.3 SD against the first study (joint round 19), +4.7 SD against the proposed pooled target (R29a). On the merged model, after carpus round 4, the integration run reads 2.69 N·m per radian about 72.9°, also +4.3 SD against the first study. The same option meets the other two measured checks: the rest angle, 72.8° against 73 ± 10°, and the moments beyond straight in ten men ([Chen 1986](../appendix/sources.md#chen1986)).
- *Cause* (joint round 19): "The line model's passive force–length rule (strain 0.6 at F0) is too stiff in mid-range." R29a adds that the triceps carries 62 % of that stiffness, on an operating length it called assumed. R29b corrected that: the 2.1 µm was measured in cadavers, and what remains unmeasured is the triceps' sarcomere length in a living arm ([Tendon](../muscle/tendon.md#research-update-the-models-tendon-slack-lengths)).
- *Planned* (R29a): pool the target; then adopt the one measured human passive curve, which predicts 0.29 N·m per radian (−2.2 SD) and would fail low, or wait for a measured triceps operating length. Choosing an unmeasured curve that would pass was ruled out ([Where the numbers come from](evidence.md)). The choice is the owner's. [Why a relaxed elbow resists](../joints/passive-elbow.md) explains the three checks.

**The seated elbow in the cadaver rigs** (ignored tests; the seated elbow is an option). Joint rounds 17 and 18 give these readings:

- *The forearm left free to tip towards valgus:* 75.3 % of the load reaches the radius, against the 88 to 93 % band ([Markolf et al. 1998](../appendix/sources.md#markolf1998), abstract).
- *Valgus with the anterior bundle released:* a secant stiffness of 0.68 N·m per degree, just outside 0.38 to 0.66, the means of two groups ([Roth et al. 2021](../appendix/sources.md#roth2021)).
- *Solitro's rig:* its neutral zone is 1.67° against the measured 3.69 (1.65)° ([Solitro et al. 2021](../appendix/sources.md#solitro2021)), and its secant measure is just over its limit.
- *The hand-loaded film areas:* 10 of 12 cases lie inside 44 to 110 mm² ([Smithson et al. 2021](../appendix/sources.md#smithson2021)). The two outside are at 0° of flexion with the forearm 45° turned.
- *Cause:* no report names one cause for all of them. Joint round 19 tried the relaxed muscles' passive pull in the rigs as a check, and it made them worse (misfit 44.31 to 207.33). The rigs' specimens had their muscles removed, so the rigs stay muscle-free, like for like. [Stage 4: the real elbow](../joints/real-elbow.md) describes each rig.

**The seated elbow's axes and carrying angle** (ignored tests; joint round 17).

- *The forearm's axis against the elbow's:* they pass 1.7 mm apart, against about 4 mm ([Veeger et al. 1997](../appendix/sources.md#veeger1997), abstract).
- *The carrying angle:* −0.5°, against 11.6 ± 3.2° in men ([Van Roy et al. 2005](../appendix/sources.md#vanroy2005), abstract). The test's own note puts this on the atlas bones' shapes.
- *Planned:* none in the reports.

## The wrist's bones against CT

These are relations of the weighted fit, not tests ([Fitting bones to CT scans](../joints/fitting-to-ct.md)).

- *The ulna's head, side to side:* after the fit it still sits 2.8 SD towards the little finger of the three scanned wrists ([Andreassen et al. 2026, data](../appendix/sources.md#andreassen2026data)). Seating it further would close the joint between radius and ulna.
- *The joint spaces corrected for CT's bias* (joint round 19): only 3 of the built model's 18 spaces lie inside the corrected windows, and its misfit against the corrected targets is 318.5. Re-seating the carpus reaches 10 of 18 at a misfit of 84.6, but moves its bones up to 4.5 mm and leaves the space between radius and lunate 0.9 mm short. Not adopted; the owner's decision.

## The hand

The default hand, H1, closes four lumped fingers on a handle. The hand with every digit's joints, H2, is **staged**: built and checked, not on by default ([The fingers](../arm/fingers.md), [The thumb](../arm/thumb.md)).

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
- *Model* (H2g): tip 0.27 kg (−2.57 SD), palmar 0.47 kg (−3.07 SD), key 0.00 kg (−3.60 SD).
- *Cause* (H2g): "The thumb's base cannot balance a load." Pushed at its middle joint, the model's thumb holds 1 to 17 N where 8 adults held 26 to 105 N ([Li et al. 2003](../appendix/sources.md#li2003thumbmotor), abstract). The long thumb flexor is not the limit: it carries 22 to 27 N of a 126 to 162 N ceiling. The joints' own passive moments are left out of the hand's balance.
- *Planned:* the thumb base's measured passive restraint ([Kalshoven et al. 2024](../appendix/sources.md#kalshoven2024)), and a tip-pinch posture from one study instead of three.

**The staged hand in the 8.5 kg curl** (`hand_h2_curl`, ignored): it stops at the start, with nine muscles of the hand at their ceiling. What binds is still the little and ring fingers' slips of the superficial flexor, which belong to the fibre-length rounds (R26a, R26b).

**One that now passes.** The index finger's sideways push failed until H2g compared it like for like: the model's 22.3 N lies 0.32 SD below the two studies that held the hand fixed ([Where the numbers come from](evidence.md)).

## The nerves

**The ulnar nerve in Mihata's dissected arms** (`nerves`, the `mihata2025` assertion).

- *Measured:* the ulnar nerve between the arcade of Struthers and the cubital tunnel stretches 9.3 ± 2.6 % as the elbow bends from straight to 90°, in 7 fresh-frozen arms (2 women, 5 men, 66.4 years) ([Mihata et al. 2025](../appendix/sources.md#mihata2025)). The test's band is 6.7 to 11.9 %.
- *Model:* 6.30 % with the nerve's bed opened along the septum, as the paper's dissection left it. With the bed intact it gives 7.03 % and would pass.
- *Cause* (neurovascular round 2, judgement): "opening the bed lets the ulnar line take up its slack along the exposed septal stretch". The fix would lie in the cadaver bed, which is calibrated on embalmed specimens ([Kleinrensink et al. 1995](../appendix/sources.md#kleinrensink1995)) where Mihata's were fresh-frozen.
- *The reports disagree:* the first neurovascular round wrote that the test "passes either way: 6.30 % against 7.03 %". On the band above, 6.30 % does not pass. The second round asserted it and found it fails.
- *Planned:* a bed calibrated on fresh-frozen specimens; whether to assert the wrist-extended, supinated variant (6.39 %) is an open question.

## The soft tissues

Soft-tissue round ST1 printed these readings beside its tests. They are not asserted as tests.

- *The bursa under the triceps tendon:* the tendon lies 4 to 7.5 mm off the olecranon's tip at 20 to 45° of bend, where the target, derived in an earlier round, is under 0.2 mm. The cause is the atlas's geometry; it waits for gap-free surfaces and the fat pads.
- *The pressure under the fascia:* in the round's first runs the sleeve over biceps read 30.7 to 33.8 mmHg at the end of the curl, inside the round's band of 30 to 49 mmHg, taken from pressures measured inside biceps ([Vedsted et al. 2006](../appendix/sources.md#vedsted2006), abstract, and a second study). On the merged model the short head reads 22.7 mmHg.
- *The space between the muscles:* the atlas bodies leave 0.13 of the section empty, against 0.048 in nine donated arms (+4.3 SD). The volume surfaces, not yet the default, give 0.052 and pass.

## Comparisons with the model itself

Two failing tests compare the model with another form of itself, not with a measurement.

- **A muscle held at both ends** (`tissue_muscles`): the triceps's tissue body pulls 1.008 times as hard as its line muscle, just above the test's window, which ends at 1.0. It moved with the merged model; the cause is not separated.
- **The welded hand against the grip law** (`grasp`, `the_arm_curls_two_kilograms_held_by_friction`): with the weight welded to the hand, the finger flexors carry more than the grip law's least. The forearm share round calls it "a property of the model, not a measurement".

## Disagreements recorded in their chapters

Other disagreements are printed, not asserted as tests. The tissue arm's curl gets about a quarter of its moment from the bodies. The shoulder has moment arms of the wrong sign. The elbow opens too far with its front bundle cut. These and others are listed in [What the model leaves out](../arm/limits.md), with the chapters that measure them.

## What this page leaves out

- **The ignored tests.** The integration run counted every test that is not ignored. The ignored ones, 122 of them, take minutes to hours each or test an option; they were not re-run, and their failures here are as their rounds last reported them.
- **The other comparisons in the ignored suites.** Joint round 17 lists further failing functions in the seated elbow's older rig suites, by name only. Only the readings the reports print are given here.
- **Causes that are guesses.** Where a report marks its cause as a judgement, so does this page. Where no report gives a cause, none is given.

## Summary

- One run on the merged model, on 28 November 2026, counts 13 failing tests: 11 against measurement (wrist 5, shoulder 1, elbow 1, hand 3, nerves 1) and 2 against the model itself. Its 11 failing chapter-number tests were re-measured and now pass. The book pass's earlier 12 differ by one test that came to pass and two that were added.
- At the wrist: ulnar deviation strength, strength across studies and against Holzbaur's men, two flexors' fibre ranges, and extensor carpi ulnaris's leverage as the forearm turns.
- At the shoulder: supraspinatus with the blade fixed. At the elbow: the relaxed elbow's stiffness (an option), and the seated elbow's rigs, axes and carrying angle (an option, ignored tests).
- In the hand: the default grasp's squeeze, and the staged hand's fingertip forces, pinches and curl. In the nerves: Mihata's opened bed.
- Each failure is kept failing. The causes known point mostly at parts chosen without measurement: the middle-of-range rule, the passive curve, the fixed extensor shares, the cadaver bed.

**Next:** the part on shapes built from numbers: [A muscle from a few numbers](../shapes/swept-sections.md).
