# Why a relaxed elbow resists: capsule, bony stop and passive muscle

**The question.** Let your arm go limp and have someone straighten your elbow, then push it a little past straight. It stops, and it pushes back harder the further it goes. Lift the hand into the middle of the bend and let go, with the arm supported and weightless, and the elbow drifts to a resting bend of its own. What does the pushing, and can the model do it for the right reasons?

Three things resist. Bone: at full extension the tip of the olecranon, the point of the elbow, swings into a hollow at the back of the humerus. The **capsule**: the sleeve round the joint, whose front is stretched as the elbow straightens. And the muscles: a relaxed muscle that is stretched pulls back with a **passive force**, with no signal from a nerve. This chapter takes them in that order, because that is the order in which the model gained them, and each one was added when a measurement showed the one before was not enough.

By the end you will be able to read a moment–angle curve, turn a curve's slope into a joint's passive stiffness, say which of the three tissues the model's resistance comes from at each angle, and say why the model's relaxed elbow passes two of three measured checks and why the third is not fixed by adjusting a number.

## The idea, in small steps

**Beyond straight.** **Hyperextension** is straightening past 0°. The model counts flexion from straight, so a hyperextended elbow has a negative flexion; this chapter writes the angle beyond straight as a positive number. Pushed by an examiner, healthy elbows go 3.85 ± 4.85° beyond straight, in 674 people aged 2 to 69 measured lying down by **goniometer**, a hinged protractor laid along the limb ([CDC normal joint range of motion](../appendix/sources.md#cdc-normal-rom)). The examiner stops at a **hard end feel**, where the joint stops giving.

**A moment–angle curve.** Hold the elbow at each angle and read the moment that holds it there. Ten relaxed men, forearm turned palm down, gave a curve fitted as

$$M(a) = 1.010 + 0.510\,a - 0.00187\,a^2 + 0.00116\,a^3\ \text{N}\cdot\text{m},$$

where $a$ is the angle beyond full extension in degrees ([Chen 1986](../appendix/sources.md#chen1986), the thesis behind [Engin and Chen 1987](../appendix/sources.md#engin1987); full text). The curve rises steeply: from 1.0 N·m at straight to 12.2 N·m at 15°.

**The rest angle.** A relaxed limb with no load on it settles where the passive pulls of the muscles on either side balance. Nineteen adults, seated with the upper arm on a table at shoulder height and the hand half turned, rested at 73 ± 10° of flexion ([Wiegner and Watts 1986](../appendix/sources.md#wiegner1986), full text; 11 men and 8 women, 20 to 78 years).

**Passive stiffness.** About its rest the relaxed elbow behaves like a spring. Its **passive stiffness** is the change of the resisting moment per radian of rotation, the slope of the moment–angle curve there. Wiegner's adults gave 0.96 ± 0.40 N·m per radian, linear within 30° either side of rest. Thirteen young adults, arm and forearm in the horizontal plane, gave 1.20 ± 0.17 over the first 50° of straightening ([Howell et al. 1993](../appendix/sources.md#howell1993), full text; 6 men and 7 women, 22 to 32 years). A radian is about 57.3°, so 1 N·m per radian is 0.017 N·m per degree.

**A muscle's passive curve.** The model's muscles follow a passive force–length curve: passive force, as a fraction of the muscle's greatest active force $F_0$, against fibre length over optimal fibre length $l$. The model's curve gives 1.8% of $F_0$ at $l = 1$ and reaches $F_0$ at $l = 1.6$, a **strain at $F_0$** of 0.6 ([How a fibre makes force: length](../muscle/force-length.md)). Where on that curve a muscle sits at a given elbow angle is set by its **tendon slack length**, the length at which its tendon begins to carry load: a longer tendon leaves less length for the fibres.

## A worked example: reading Chen's curve and the model against it

At 10° beyond straight:

$$M(10) = 1.010 + 0.510 \times 10 - 0.00187 \times 100 + 0.00116 \times 1000 = 1.010 + 5.100 - 0.187 + 1.160 = 7.08\ \text{N}\cdot\text{m}.$$

Chen's spread at 10°, derived from the spreads of the fitted coefficients, is 4.86 N·m (joint round 18; their covariances were not given). The model with its relaxed muscles' passive pull needs 3.77 N·m there (joint round 19). Its residual, in standard deviations, is

$$r = \frac{3.77 - 7.08}{4.86} = -0.68.$$

So the model is a little soft, but well inside the spread of ten men.

Now the stiffness. The model's relaxed elbow is 2.66 N·m per radian stiff about its rest. Against Wiegner's 0.96 ± 0.40 its residual is $(2.66 - 0.96)/0.40 = +4.3$; against the pooled target described below, 1.06 ± 0.34, it is $(2.66 - 1.06)/0.34 = +4.7$. A residual of ±2 is the edge of the ordinary; +4.3 is far outside it. The same model passes one measurement and fails the next by a wide margin, and the rest of this chapter is about why.

## The bony stop

**Built** (joint round 17). The olecranon's tip is a sphere of 3.20 mm fitted to the tip of the extended ulna (root-mean-square misfit 0.25 mm), covered by 0.78 mm of cartilage, the thickness of the olecranon part of the notch ([Miyamura et al. 2019](../appendix/sources.md#miyamura2019), full text, 20 elbows). Its hollow, the **olecranon fossa**, is the 181.6 mm² of the humerus's surface the tip can reach; the whole fossa of a dry humerus is 24.24 ± 2.52 mm wide and 16.86 ± 2.62 mm high ([Haque et al. 2024](../appendix/sources.md#haque2024), abstract, 100 humeri). The two press through the elbow's cartilage law. Before this the model had no such contact, and straightening stopped only at the end of the joint's range, 0.8° beyond straight.

**Where the stop is: four readings.** Three numbers have been quoted for "the stop", and they are different readings, not disagreements.

| Reading | How it is made | Build | Beyond straight | Where reported |
|---|---|---|---|---|
| Bone meets bone | the ulna turned rigidly on the hinge from 12° of flexion; the least space between the olecranon's bone and the humerus's bone | joint round 17's geometry (the extended olecranon); unchanged since | **4.65°** | `tools/research/jr17/out_olecranon_contact.txt` |
| The tip's cartilage meets bone | the same rigid turn, with the tip's 0.78 mm layer | the same | 1.58° | the same file |
| The stop first carries force | flexion held at each angle in steps of 0.2°, every other freedom free, muscles slack; the first angle at which the contact carries more than 0.01 N | joint round 17, no anterior capsule in the default elbow | **5.2°** (the book pass's re-run of the test on its base read 5.4°) | `joint-round17.md` section 3; `book-pass-numbers.md` |
| The same | the same test, with the anterior capsule in the default elbow and each angle started from the last balance | joint round 18 and since | **3.6°** | `joint-round18.md` section 2; test `the_olecranon_meets_its_fossa_a_few_degrees_beyond_straight` |

An earlier script, before the contact was built, read the least space on the extended bone at about 4.3° (joint round 16). The 4.65° and the 3.6° are both right; they answer different questions.

The geometric readings say where the shapes collide if the ulna turns on a perfect hinge. The force reading says where the model's joint, with its slides and tips loose and held by its ligaments, first loads the stop. Which of these is compared with the examiners' 3.85 ± 4.85°? Joint round 17 judged that the force reading is: the examiner stops where the joint first pushes back hard, and that is a force. So the test compares 3.6° with the measurement and passes, 0.05 SD from the mean. Joint round 18 found that the capsule and the change of the scan's start moved the reading from 5.2° to 3.6° together; the two were not separated. Why, with the other freedoms loose, the tip first loads at an angle beyond the one at which its layer would touch on a rigid hinge is not broken down in the reports.

**What it holds.** Very little. With relaxed muscles and before the anterior capsule, an extending moment of 0.5 N·m opened the elbow to 13.0° beyond straight, 1 N·m to 16.3° and 2 N·m to 19.9°, and at 5 N·m there was no balance at all (joint round 17). The tip's force acts only about 14 mm from the trochlea's axis. Pushed past straight, the ulna pivots on the tip and the joint opens in front, where only the collateral ligaments resisted it. Bone stops a joint only together with soft tissue.

## The anterior capsule

**Built** (joint round 18, now in the default seated elbow). The front of the capsule is three lines, just taut at full extension and slack in mid-range. Their geometry is measured: the humeral attachment 11.6 ± 3.2 and 13.5 ± 3.3 mm above the line between the epicondyles over the coronoid and radial fossae ([Kamineni et al. 2015](../appendix/sources.md#kamineni2015), 22 elbows), and the ulnar attachment about 6 mm below the coronoid's tip ([Cage et al. 1995](../appendix/sources.md#cage1995); [Shimura et al. 2016](../appendix/sources.md#shimura2016); abstracts). Their thickness is 1.3 ± 0.4 mm, measured by micro-CT in 20 elbows ([Fukai et al. 2022](../appendix/sources.md#fukai2022), full text).

Their stiffness is not measured. No tensile test of the human elbow capsule could be read, so the lines take the mean modulus of the shoulder's capsule, 2.97 MPa ([Moore et al. 2010](../appendix/sources.md#moore2010)), labelled as an **analogue**: a value borrowed from a similar tissue elsewhere. That gives 1.7 to 2.1 N/mm per line and 5.7 N/mm in all.

**Against Chen's men.** The model's bones, capsule and ligaments, with the muscles slack, need 0, 0.13 and 0.77 N·m to hold the elbow 5, 10 and 15° beyond straight, where the men needed 3.66, 7.08 and 12.16 N·m. With a stiffer capsule (17.7 MPa, from a snippet of a thesis that could not be read in full, [Stanescu 2004](../appendix/sources.md#stanescu2004)) they need 0, 0.23 and 1.16 N·m. The test `the_elbows_own_structures_resist_hyperextension_no_more_than_living_arms` passes, but only as an upper bound: the joint's own tissues must not resist more than living arms, which also have stretched muscles and skin. The shortfall, about ten times, is not the capsule's.

**Its thickness, pooled.** A second study measured the anterior capsule at 0.6 ± 0.2 mm, by light microscopy of 7 cadaver elbows ([Cohen et al. 2007](../appendix/sources.md#cohen2007), full text). Paraffin processing shrinks tissue, which would bias it low; 200 µm voxels across a 1.3 mm sheet may bias **micro-CT**, CT at very fine resolution on small specimens, either way; no shrinkage factor for capsule has been measured. Both measure the anterior capsule in fixed cadaver tissue, so research lane R29a, one of the project's numbered research rounds, proposed their mean weighted by the number of elbows: **1.12 ± 0.47 mm over 27 elbows**, 0.86 of today's value. It is a proposal: the model still uses 1.3 mm. The lines are slack in mid-range, so the change would not move the stiffness about rest; beyond straight the capsule would carry a little less.

## The relaxed muscles' passive pull

**Built, staged** (joint round 19). `RelaxedMuscles::Passive` is an option of the seated elbow. With it, a balance given no muscle tensions gives each muscle the passive tension of the line model at its path's length, with the line model's own fibre lengths, tendon slack lengths and passive curve. The default is `RelaxedMuscles::Slack`, in which relaxed muscles carry nothing. The cadaver rigs of [Stage 4](real-elbow.md) keep `Slack` on purpose: their specimens were stripped of muscle, so copying them like for like means no passive pull. (Forced on there, the rigs' combined misfit goes from 44.31 to 207.33.)

**Against the measurements.** In the measured postures as far as the model's shoulder can take them, the shoulder flexed 90°, the forearm turned 45° towards palm down (judged), no gravity and every loose freedom free:

| Check | Model with passive pull | Measured | Verdict |
|---|---|---|---|
| Moment at 5° beyond straight | 2.49 N·m | 3.66 ± 2.03 ([Chen 1986](../appendix/sources.md#chen1986)) | pass (−0.6 SD) |
| at 10° | 3.77 N·m | 7.08 ± 4.86 | pass (−0.7 SD) |
| at 15° | 6.07 N·m | 12.16 ± 9.65 | pass (−0.6 SD) |
| Rest angle, no moment | 72.8° of flexion | 73 ± 10° ([Wiegner and Watts 1986](../appendix/sources.md#wiegner1986)) | pass |
| Stiffness about rest (±30°) | 2.66 N·m/rad | 0.96 ± 0.40 | **fail** (+4.3 SD) |

The tests are `the_relaxed_elbow_resists_hyperextension_as_living_arms_do`, `the_relaxed_elbow_rests_where_living_elbows_do` and `the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest`, in `real_elbow_round19`. The third fails and is left failing. Because one of three measured properties fails, passive tension stays an option and is not the default.

**Who pulls.** At straight, on the hinge, the passive moment is 1.73 N·m: brachialis pulls 79 N, brachioradialis 43 N, the long head of biceps 18 N and pronator teres 13 N, against the long head of triceps with 13 N. At 15° beyond straight brachialis alone pulls 108 N. In mid-range, muscles on both sides of the joint carry 10 to 80 N each.

**Why the ends agree and the middle does not.** The agreement beyond straight comes from tension that is too high everywhere, not from tissue that stiffens near the end. Chen's curve rises five times from straight to 15°; the model's rises three times. Large, opposed passive tensions in mid-range make a stiff spring about the rest even when they balance. The joint's own late stiffening, which a real capsule may supply, is still soft.

## Which passive curve?

The model's curve was not measured on arm muscles. Research lane R29a searched for one that was, like for like: force over the muscle's cross-section, against length normalised the way the model normalises it, on a whole muscle.

**No arm muscle has one.** The only human whole muscle measured on those axes is the gracilis of the thigh, in 11 patients whose healthy gracilis was being transferred to the arm ([Persad et al. 2021](../appendix/sources.md#persad2021), full text; 10 men and 1 woman, 33 ± 12 years). Read against sarcomere length over 2.7 µm, its two points give

$$f(l) = \exp\left(-9.86 + 19.77\,(l - 1)\right),$$

which reaches $F_0$ at $l = 1.50$ (**derived**). It is far softer than the model's curve at moderate stretch, $5 \times 10^{-5}$ of $F_0$ at $l = 1$ against $1.8 \times 10^{-2}$, and steeper beyond. It was measured only up to $l = 1.34$. Fibre and fascicle curves exist for an arm muscle, flexor carpi ulnaris ([de Bruin et al. 2014](../appendix/sources.md#debruin2014)), but a whole muscle is several times stiffer than its fascicles ([Binder-Markey et al. 2021](../appendix/sources.md#bindermarkey2021)), so they are not like for like with a line muscle.

**A target, pooled.** Wiegner's and Howell's measurements are both relaxed, slow, checked by electromyography and taken in the horizontal plane with the upper arm at shoulder height. Pooled by subject they give **1.06 ± 0.34 N·m per radian over 32 adults** (R29a). The window of ±2 SD becomes narrower, 0.37 to 1.75, so pooling is not a loosening. A third study, with a different posture and a spread that may be a standard error, gives 0.97 ± 0.46 ([Wu et al. 2018](../appendix/sources.md#wu2018catch)) and is printed beside it. The test today still compares with Wiegner's 0.96 ± 0.40.

**Predictions.** R29a recomputed the rest and stiffness under each candidate curve, holding every other number of the model (a hinge reading scaled to the full balance, **derived**):

| Passive curve | Rest | Stiffness | Against 1.06 ± 0.34 |
|---|---|---|---|
| Today's (strain 0.6 at $F_0$) | 72.3° | 2.66 N·m/rad | +4.7 SD |
| Persad's gracilis | 60.6° | **0.29 N·m/rad** | **−2.2 SD** |
| Flexor carpi ulnaris fascicles | 75.8° | 4.35 N·m/rad | +9.6 SD |
| Strain 1.0 at $F_0$ (not measured) | 83.8° | 1.38 N·m/rad | +0.9 SD |

No measured curve brings the muscles to the target. The measured human curve makes them about a third as stiff as living elbows, today's curve two and a half times too stiff. Only a strain at $F_0$ near 1.0, which nobody has measured, would pass. Choosing it because it passes would be a **calibration**: the test would then show only that the model can be made to agree.

## The missing measurement: the triceps' slack length

Where a muscle sits on its curve matters as much as the curve. R29a split the model's stiffness about rest by muscle (on the hinge, upper arm forward, today's curve):

| Muscle | Length at rest, over optimal | Share of the stiffness | Its tendon slack length is set by |
|---|---|---|---|
| Triceps, long head | 1.24 | 41% | a sarcomere length measured in cadavers (R29a called it assumed; see below) |
| Brachioradialis | 1.13 | 27% | a measurement, read in an abstract and second-hand ([Lieber et al. 2005](../appendix/sources.md#lieber2005br)) |
| Triceps, lateral head | 0.97 | 15% | the same cadaver value |
| Brachialis | 1.00 | 11% | calibrated to strength |
| Triceps, medial head | 0.96 | 6% | the same value, by judgement |
| Biceps, long head | 0.92 | 5% | calibrated to strength |

The three heads of triceps carry 62% of it. Their slack lengths are set so that their sarcomeres are 2.1 µm long at 10° of flexion, taken from an earlier study ([Murray et al. 2000](../appendix/sources.md#murray2000)). R29a read that value as assumed. Research lane R29b corrected it: Murray **measured** 2.13 µm in five cadaver arms fixed in extension, and assumed only that "extended" meant 10° ([Tendon](../muscle/tendon.md#research-update-the-models-tendon-slack-lengths)). No sarcomere length of the triceps has been found measured in a living or operated arm. The long head is long at rest because the shoulder is flexed: it crosses both joints.

So the single number that most decides the relaxed elbow's stiffness has been measured only after death. R29b's cadaver value, 0.789 of optimal length, would pass the stiffness test under the gracilis curve, but only by 0.05 to 0.17 SD, too little to trust (**planned**, not built). It could be measured as the biceps was, by a fine probe through the skin that images sarcomeres: 3.53 µm at 25° of flexion in seven arms ([Adkins et al. 2021](../appendix/sources.md#adkins2021pnas)). A request for that measurement is on the data request list.

**Why the project will not set it to pass.** A slack length chosen so that the stiffness test passes would make the test a calibration, as the strain at $F_0$ would. It would also move every other passive force of the triceps: the curl's passive work, the shoulder's, the end of flexion. The owner's rule is that a default is the mean of a measured distribution and that a comparison with a measurement is never loosened. So the option stays staged, the stiffness test stays failing, and the failure is recorded as a like-for-like disagreement of the line model's passive curve until the triceps' operating length, or the passive share of skin and fascia in mid-range, is measured.

## Check against measurement

| Comparison | Model | Measured | Verdict |
|---|---|---|---|
| The stop first carries force | 3.6° beyond straight | 3.85 ± 4.85° ([CDC](../appendix/sources.md#cdc-normal-rom)) | pass |
| Bones, capsule and ligaments beyond straight, 5 / 10 / 15° | 0 / 0.13 / 0.77 N·m | below 3.66 / 7.08 / 12.16 N·m (+2 SD) | pass, as an upper bound |
| With the relaxed muscles' pull (option) | 2.49 / 3.77 / 6.07 N·m | 3.66 / 7.08 / 12.16 N·m | pass |
| Rest angle (option) | 72.8° | 73 ± 10° | pass |
| Stiffness about rest (option) | 2.66 N·m/rad | 0.96 ± 0.40 (pooled with Howell: 1.06 ± 0.34) | **fail** |

## What this model leaves out

- **A measured capsule stiffness.** The anterior capsule's modulus is the shoulder capsule's, an analogue; its thickness may change to the pooled 1.12 mm.
- **The relaxed muscles' pull by default.** It is an option, because the stiffness about rest fails.
- **A measured passive curve for arm muscles**, and the triceps' operating length, which carries most of the stiffness.
- **Skin, fascia and fat.** Living arms resist with them too; the joint model has none, and no measurement apportions their share at the elbow.
- **The coronoid's stop in deep flexion.** No data were found on whether the coronoid or the radial head meets its fossa at full flexion, so no contact was built.
- **Speed.** Every measurement here is slow and every model reading static.

## Summary

- Three tissues resist a relaxed elbow pushed straight: bone, the anterior capsule and the stretched muscles. In the model each was added in that order, when a measurement showed the last was not enough.
- The stop has several readings. Bone meets bone at 4.65° beyond straight on a rigid hinge; the stop first carries force at 3.6° in the model as built since joint round 18 (5.2° before the capsule). The force reading is the one compared with the examiners' 3.85 ± 4.85°.
- Bone and capsule give a tenth of the moment living arms need beyond straight. The relaxed muscles' passive pull, an option, brings the model to Chen's men and to the rest angle.
- About its rest the model's relaxed elbow is 2.66 N·m per radian stiff, against 0.96 ± 0.40, and the test fails. Today's curve is too stiff, and the one measured human curve would make it too soft, 0.29 against 1.06 ± 0.34.
- The triceps carries 62% of that stiffness on a slack length that was assumed. Setting it, or the curve, to pass would be calibration, so the failure stays until it is measured.

**Next:** [Fitting bones to CT scans](fitting-to-ct.md) shows how the bones these joints are built on were moved to fit scans of other arms.
