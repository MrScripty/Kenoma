# Why a relaxed elbow resists: capsule, bony stop and passive muscle

**The question.** Let your arm go limp and have someone straighten your elbow, then push it a little past straight. It stops, and it pushes back harder the further it goes. Lift the hand into the middle of the bend and let go, with the arm supported and weightless, and the elbow drifts to a resting bend of its own. What does the pushing, and can the model do it for the right reasons?

Three things resist. Bone: at full extension the tip of the olecranon, the point of the elbow, swings into a hollow at the back of the humerus. The **capsule**: the sleeve round the joint, whose front is stretched as the elbow straightens. And the muscles: a relaxed muscle that is stretched pulls back with a **passive force**, with no signal from a nerve. This chapter takes them in that order, because that is the order in which the model gained them, and each one was added when a measurement showed the one before was not enough.

By the end you will be able to read a moment–angle curve, turn a curve's slope into a joint's passive stiffness, say which of the three tissues the model's resistance comes from at each angle, and say why the model's relaxed elbow now passes all three measured checks and yet is not to be trusted far: every reading is low, and one measured length decides whether it passes.

## The idea, in small steps

**Beyond straight.** **Hyperextension** is straightening past 0°. The model counts flexion from straight, so a hyperextended elbow has a negative flexion; this chapter writes the angle beyond straight as a positive number. Pushed by an examiner, healthy elbows go 3.85 ± 4.85° beyond straight, in 674 people aged 2 to 69 measured lying down by **goniometer**, a hinged protractor laid along the limb ([CDC normal joint range of motion](../appendix/sources.md#cdc-normal-rom)). The examiner stops at a **hard end feel**, where the joint stops giving.

**A moment–angle curve.** Hold the elbow at each angle and read the moment that holds it there. Ten relaxed men, forearm turned palm down, gave a curve fitted as

$$M(a) = 1.010 + 0.510\,a - 0.00187\,a^2 + 0.00116\,a^3\ \text{N}\cdot\text{m},$$

where $a$ is the angle beyond full extension in degrees ([Chen 1986](../appendix/sources.md#chen1986), the thesis behind [Engin and Chen 1987](../appendix/sources.md#engin1987); full text). The curve rises steeply: from 1.0 N·m at straight to 12.2 N·m at 15°.

**The rest angle.** A relaxed limb with no load on it settles where the passive pulls of the muscles on either side balance. Nineteen adults, seated with the upper arm on a table at shoulder height and the hand half turned, rested at 73 ± 10° of flexion ([Wiegner and Watts 1986](../appendix/sources.md#wiegner1986), full text; 11 men and 8 women, 20 to 78 years).

**Passive stiffness.** About its rest the relaxed elbow behaves like a spring. Its **passive stiffness** is the change of the resisting moment per radian of rotation, the slope of the moment–angle curve there. Wiegner's adults gave 0.96 ± 0.40 N·m per radian, linear within 30° either side of rest. Thirteen young adults, arm and forearm in the horizontal plane, gave 1.20 ± 0.17 over the first 50° of straightening ([Howell et al. 1993](../appendix/sources.md#howell1993), full text; 6 men and 7 women, 22 to 32 years). A radian is about 57.3°, so 1 N·m per radian is 0.017 N·m per degree.

**A muscle's passive curve.** The model's muscles follow a passive force–length curve: passive force, as a fraction of the muscle's greatest active force $F_0$, against fibre length over optimal fibre length $l$. Since passive round M1 (28 November 2026) the model's line muscles use a curve measured on a whole human muscle, described below. It gives $5 \times 10^{-5}$ of $F_0$ at $l = 1$ and reaches $F_0$ at $l = 1.5$, a **strain at $F_0$** of 0.50. The published curve it replaced gave 1.8% of $F_0$ at $l = 1$ and reached $F_0$ at $l = 1.6$, a strain of 0.6 ([How a fibre makes force: length](../muscle/force-length.md)). Where on the curve a muscle sits at a given elbow angle is set by its **tendon slack length**, the length at which its tendon begins to carry load: a longer tendon leaves less length for the fibres.

## A worked example: reading Chen's curve and the model against it

At 10° beyond straight:

$$M(10) = 1.010 + 0.510 \times 10 - 0.00187 \times 100 + 0.00116 \times 1000 = 1.010 + 5.100 - 0.187 + 1.160 = 7.08\ \text{N}\cdot\text{m}.$$

Chen's spread at 10°, derived from the spreads of the fitted coefficients, is 4.86 N·m (joint round 18; their covariances were not given). The model with its relaxed muscles' passive pull needs 1.03 N·m there (passive round M1). Its residual, in standard deviations, is

$$r = \frac{1.03 - 7.08}{4.86} = -1.24.$$

So the model is soft: it carries a seventh of the men's mean moment, and passes only because ten men differed so widely.

Now the stiffness. The model's relaxed elbow is 0.515 N·m per radian stiff about its rest. Against the pooled target described below, 1.06 ± 0.34, its residual is $(0.515 - 1.06)/0.34 = -1.60$; against Wiegner's study alone, 0.96 ± 0.40, it would be $(0.515 - 0.96)/0.40 = -1.11$ (**derived**). A residual of ±2 is the edge of the ordinary. Before passive round M1 the model's elbow was 2.66 N·m per radian stiff, +4.7 SD against the pooled target, and failed. The rest of this chapter is about what changed, and why a pass at −1.6 SD is not yet a strong one.

## The bony stop

**Built** (joint round 17). The olecranon's tip is a sphere of 3.20 mm fitted to the tip of the extended ulna (root-mean-square misfit 0.25 mm), covered by 0.78 mm of cartilage, the thickness of the olecranon part of the notch ([Miyamura et al. 2019](../appendix/sources.md#miyamura2019), full text, 20 elbows). Its hollow, the **olecranon fossa**, is the 181.6 mm² of the humerus's surface the tip can reach; the whole fossa of a dry humerus is 24.24 ± 2.52 mm wide and 16.86 ± 2.62 mm high ([Haque et al. 2024](../appendix/sources.md#haque2024), abstract, 100 humeri). The two press through the elbow's cartilage law. Before this the model had no such contact, and straightening stopped only at the end of the joint's range, 0.8° beyond straight.

**Where the stop is: four readings.** Three numbers have been quoted for "the stop", and they are different readings, not disagreements.

| Reading | How it is made | Build | Beyond straight | Where reported |
|---|---|---|---|---|
| Bone meets bone | the ulna turned rigidly on the hinge from 12° of flexion; the least space between the olecranon's bone and the humerus's bone | joint round 17's geometry (the extended olecranon); unchanged since | **4.65°** | `tools/research/jr17/out_olecranon_contact.txt` |
| The tip's cartilage meets bone | the same rigid turn, with the tip's 0.78 mm layer | the same | 1.58° | the same file |
| The stop first carries force | flexion held at each angle in steps of 0.2°, every other freedom free, muscles slack; the first angle at which the contact carries more than 0.01 N | joint round 17, no anterior capsule in the default elbow | **5.2°** (the book pass's re-run of the test on its base read 5.4°) | `joint-round17.md` section 3; `book-pass-numbers.md` |
| The same | the same test, with the anterior capsule in the default elbow and each angle started from the last balance | joint round 18 | 3.6° (3.2° by joint round J24) | `joint-round18.md` section 2; test `the_olecranon_meets_its_fossa_a_few_degrees_beyond_straight` |
| The same | the same test, on the forearm seated where the capitellum's centre was measured against the forearm's axis | joint round J25 and since | **1.4°** | `joints-j25.md` section 4; the same test (`real_elbow_round17`) |

An earlier script, before the contact was built, read the least space on the extended bone at about 4.3° (joint round 16). The 4.65° and the 3.6° are both right; they answer different questions.

**Since joint round J25** the seated ulna sits a little differently on the trochlea ([Joint surfaces](surfaces.md)), and the stop's fit was re-run on the new seat by its committed script (`tools/research/jr17/olecranon_contact.py`): bone now meets bone at 2.19° beyond straight (4.65° before), and the tip's cartilage meets bone 1.23° short of straight (1.58° beyond before). The force reading moved with them, from 3.2° to 1.4° beyond straight. The two geometric readings in the table above are joint round 17's.

The geometric readings say where the shapes collide if the ulna turns on a perfect hinge. The force reading says where the model's joint, with its slides and tips loose and held by its ligaments, first loads the stop. Which of these is compared with the examiners' 3.85 ± 4.85°? Joint round 17 judged that the force reading is: the examiner stops where the joint first pushes back hard, and that is a force. So the test compares the force reading with the measurement and passes: 3.6° was 0.05 SD from the mean, and since joint round J25 1.4° is 0.51 SD below it (derived). Joint round 18 found that the capsule and the change of the scan's start moved the reading from 5.2° to 3.6° together; the two were not separated. Why, with the other freedoms loose, the tip first loads at an angle beyond the one at which its layer would touch on a rigid hinge is not broken down in the reports.

**What it holds.** Very little. With relaxed muscles and before the anterior capsule, an extending moment of 0.5 N·m opened the elbow to 13.0° beyond straight, 1 N·m to 16.3° and 2 N·m to 19.9°, and at 5 N·m there was no balance at all (joint round 17). The tip's force acts only about 14 mm from the trochlea's axis. Pushed past straight, the ulna pivots on the tip and the joint opens in front, where only the collateral ligaments resisted it. Bone stops a joint only together with soft tissue.

## The anterior capsule

**Built** (joint round 18, now in the default seated elbow). The front of the capsule is three lines, just taut at full extension and slack in mid-range. Their geometry is measured: the humeral attachment 11.6 ± 3.2 and 13.5 ± 3.3 mm above the line between the epicondyles over the coronoid and radial fossae ([Kamineni et al. 2015](../appendix/sources.md#kamineni2015), 22 elbows), and the ulnar attachment about 6 mm below the coronoid's tip ([Cage et al. 1995](../appendix/sources.md#cage1995); [Shimura et al. 2016](../appendix/sources.md#shimura2016); abstracts). Their thickness is 1.12 mm, the mean of two measurements pooled below; it was 1.3 ± 0.4 mm, measured by micro-CT in 20 elbows ([Fukai et al. 2022](../appendix/sources.md#fukai2022), full text), until passive round M1.

Their stiffness is not measured. No tensile test of the human elbow capsule could be read, so the lines take the mean modulus of the shoulder's capsule, 2.97 MPa ([Moore et al. 2010](../appendix/sources.md#moore2010)), labelled as an **analogue**: a value borrowed from a similar tissue elsewhere. That gives 1.7 to 2.1 N/mm per line and 5.7 N/mm in all.

**Against Chen's men.** The model's bones, capsule and ligaments, with the muscles slack, need 0.00, 0.12 and 0.76 N·m to hold the elbow 5, 10 and 15° beyond straight with the pooled 1.12 mm capsule (0, 0.13 and 0.77 N·m with 1.3 mm), where the men needed 3.66, 7.08 and 12.16 N·m. With a stiffer capsule (17.7 MPa, from a snippet of a thesis that could not be read in full, [Stanescu 2004](../appendix/sources.md#stanescu2004)) they need 0, 0.23 and 1.16 N·m. The test `the_elbows_own_structures_resist_hyperextension_no_more_than_living_arms` passes, but only as an upper bound: the joint's own tissues must not resist more than living arms, which also have stretched muscles and skin. The shortfall, about ten times, is not the capsule's.

**Its thickness, pooled.** A second study measured the anterior capsule at 0.6 ± 0.2 mm, by light microscopy of 7 cadaver elbows ([Cohen et al. 2007](../appendix/sources.md#cohen2007), full text). Paraffin processing shrinks tissue, which would bias it low; 200 µm voxels across a 1.3 mm sheet may bias **micro-CT**, CT at very fine resolution on small specimens, either way; no shrinkage factor for capsule has been measured. Both measure the anterior capsule in fixed cadaver tissue, so research lane R29a, one of the project's numbered research rounds, proposed their mean weighted by the number of elbows: **1.12 ± 0.47 mm over 27 elbows**, 0.86 of the earlier value. Passive round M1 adopted it, and the anterior lines' stiffness fell by the same 0.86. The lines are slack in mid-range, so the change does not move the stiffness about rest; beyond straight the capsule carries a little less, and no cadaver rig's verdict changed.

## The relaxed muscles' passive pull

**Built, and the default since passive round M1** (built in joint round 19). `RelaxedMuscles::Passive` gives each muscle, in a balance given no muscle tensions, the passive tension of the line model at its path's length, with the line model's own fibre lengths, tendon slack lengths and passive curve. In joint round 19 it was an option, because one of three measured checks failed; passive round M1 made it the default once all three passed. The other setting, `RelaxedMuscles::Slack`, in which relaxed muscles carry nothing, is kept for the cadaver rigs of [Stage 4](real-elbow.md) (`ElbowOptions::cadaver()`). Their specimens were stripped of muscle, so copying them like for like means no passive pull. On those rigs the combined misfit is 44.21, with the same verdicts as before (44.31 with the 1.3 mm capsule; forced to `Passive` there in joint round 19, it went to 207.33).

**What changed in passive round M1.** Three inputs, each from a measurement:

- **The curve.** Every line muscle takes the curve of a whole human muscle, described in the next section: shape 9.86, strain 0.50 at $F_0$ ([Persad et al. 2021](../appendix/sources.md#persad2021); **derived** from its two points; using a thigh muscle's curve in the arm is **judged**).
- **Where three muscles sit on it.** A muscle's **operating length** is its fibre length over optimal at a stated posture. For three muscles it now comes from sarcomeres measured in that muscle ([Tendon](../muscle/tendon.md#research-update-the-models-tendon-slack-lengths)):
  - triceps, 0.789 at 10° of flexion, measured in cadavers: 2.131 µm pooled over six arms ([Murray et al. 2000](../appendix/sources.md#murray2000), five arms; [Klein Breteler's report, through Veeger and van der Helm 2024](../appendix/sources.md#veeger2024-4tu), one man), over 2.7 µm;
  - biceps, 1.307 at 25° with the shoulder abducted 85°, measured in living arms: 3.53 µm pooled over eight arms, seven by a fine probe through the skin ([Adkins et al. 2021](../appendix/sources.md#adkins2021pnas)) and one during surgery ([Sanchez et al. 2015](../appendix/sources.md#sanchez2015));
  - brachioradialis, 1.42 at full extension, measured during surgery: 3.83 µm pooled over 19 limbs ([Murray et al. 2005](../appendix/sources.md#murray2005isb), 11; [Lieber et al. 2005](../appendix/sources.md#lieber2005br), 8).
  - Brachialis stays **calibrated** to strength: no measured sarcomere length was found.
- **The target.** The stiffness test now compares with Wiegner's and Howell's studies pooled, 1.06 ± 0.34 N·m per radian over 32 adults, described below.

**Against the measurements.** In the measured postures as far as the model's shoulder can take them, the shoulder flexed 90°, the forearm turned 45° towards palm down (judged), no gravity and every loose freedom free (passive round M1, measured on the model):

| Check | Joint round 19 (published curve) | Passive round M1 | **Own-mesh stage 4b** | Measured | Verdict |
|---|---|---|---|---|---|
| Moment at 5° beyond straight | 2.49 N·m | 0.73 N·m (−1.44 SD) | **0.69 N·m** (−1.46 SD) | 3.66 ± 2.03 ([Chen 1986](../appendix/sources.md#chen1986), 10 men) | pass |
| at 10° | 3.77 N·m | 1.03 N·m (−1.24 SD) | **1.04 N·m** (−1.24 SD) | 7.08 ± 4.86 | pass |
| at 15° | 6.07 N·m | 2.24 N·m (−1.03 SD) | **2.26 N·m** (−1.03 SD) | 12.16 ± 9.65 | pass |
| Rest angle, no moment | 72.8° of flexion | 57.3° (−1.57 SD) | **51.2°** (−2.18 SD; 51.4°, −2.16 SD, since elbow round E2; 50.2°, −2.28 SD, since elbow round E4; 49.9°, −2.31 SD, after joint round J24; **51.3°, −2.17 SD, since joint round J25**) | 73 ± 10° ([Wiegner and Watts 1986](../appendix/sources.md#wiegner1986), 19 adults) | **fail** |
| Stiffness about rest (±30°) | 2.66 N·m/rad (+4.7 SD against the pooled target: fail) | 0.515 N·m/rad (−1.60 SD) | **0.564 N·m/rad** (−1.46 SD; 0.589, −1.39 SD, since elbow round E4; 0.580, −1.41 SD, after joint round J24; **0.705, −1.04 SD, since joint round J25**) | 1.06 ± 0.34 (pooled, 32 adults) | pass |

The moments beyond straight in the stage 4b column were re-read by quotes lane Q2 and not since; their test passes on every later model.

The tests are `the_relaxed_elbow_resists_hyperextension_as_living_arms_do`, `the_relaxed_elbow_rests_where_living_elbows_do` and `the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest`, in `real_elbow_round19`. All three passed in passive round M1; since own-mesh stage 4b the rest fails.

**Since own-mesh stage 4b the rest fails.** Stage 4b put the muscles' attachments where they were measured on the bone. The forearm extensors now arise in front of and below the lateral epicondyle ([Bernholt et al. 2020](../appendix/sources.md#bernholt2020)), and the long and lateral heads of triceps insert 19.9 mm from the olecranon's tip. With these sites the relaxed elbow rests at **51.2°** of flexion, −2.18 SD from Wiegner's 73 ± 10°, and the test fails (51.4°, −2.16 SD, since elbow round E2). The atlas's sites had let it pass at 57.3°. The passive pulls are the same law on paths that now start and end where the bones say. Quotes lane Q2 re-read the table's other readings on these sites: the moments beyond straight and the stiffness barely moved and still pass. The surveys below (other postures, who pulls, and the triceps' fragility) are passive round M1's and were not re-run.

**What moved the rest (elbow round E1).** Take the muscles alone in the test's posture, the upper arm forward and the forearm half turned, with each muscle's relaxed pull on its own path. The angle where their moments cancel moved from 58.1° to 53.5°:
- About three quarters of the change is the long head of triceps. At 60° its relaxed pull now straightens the elbow with 0.168 N·m, against 0.107 before. It inserts on the measured footprint, so its cylinder at the elbow is larger (24.5 mm against 21.8). The larger moment arm both multiplies its pull and stretches its fibres faster as the elbow bends: at 60° they are 1.275 of their optimal length, against 1.259.
- About a quarter is extensor carpi radialis brevis. From its measured origin it now straightens the elbow beyond about 45°, where it used to bend it; at 60° its pull went from +0.016 to −0.003 N·m.
- Brachioradialis, whose relaxed pull bends the elbow most, is unchanged.

**Elbow round E2** moved the line of extensor carpi radialis brevis from the middle of its measured footprint to the footprint's first point, from which it bends the elbow at every angle, as in Ettema's three cadaver arms ([Leverage](../muscle/moment-arms.md)). Its relaxed pull at 50° to 60° is now +0.004 N·m: it bends the elbow again, but with about a quarter of the pull it had with the atlas's origin (+0.016 N·m), whose lever was three times as large and lay on the neighbouring muscle's footprint. The muscles' zero moves from 53.5° to 53.8°, and the test's rest from 51.2° to 51.4°. So the rest now waits on the triceps alone (computed with `elbow_parts relaxed`, `tools/research/e2/out_relaxed_e2.txt`).

The rest was fragile before. Passive round M1 found that one standard error on the triceps' measured operating length moved it by 4°. The same quantity, the triceps' moment arm as the elbow bends, is behind both this failure and the extension strength's (see [The whole arm](../muscle/whole-arm-1d.md)). Measured arms show that moment arm falling with the bend; the model's cylinder held it constant.

**Elbow round E4** gave the triceps that falling moment arm: each head now wraps a surface fixed to the olecranon, read off the bone, and lies within the ten measured arms' range at every angle from 30° to 120° ([Leverage](../muscle/moment-arms.md)). The rest did not come back. It moved to **50.2°** (−2.28 SD), and the stiffness to 0.589 N·m/rad (−1.39 SD, still passing); after joint round J24 moved the forearm's axis through the radial head's measured place, 49.9° (−2.31 SD) and 0.580 N·m/rad. On the hinge, in the test's posture, the muscles' relaxed moments alone now cancel at 54.4°, a little more bent than before (53.8°): the long head's relaxed pull at 60° fell from −0.168 to −0.151 N·m, and the medial and lateral heads, whose levers near the straight arm grew, pull a little more beyond 70° (computed with `elbow_parts relaxed`, `tools/research/e4/out_relaxed_e4.txt`). The test's elbow is the real one, whose ulna is free to slide and tip a little, and there the rest moved the other way, by 1.2°. Why is not traced (**judged**: the surface now turns with the ulna about an axis it is not centred on, so the ulna's small loose motions change the triceps' length, where the old cylinder about the axis was unchanged by them). So the failure is now not the triceps' lever shape; the operating length found fragile in passive round M1, and the real elbow's loose motions, are where it lies. Nothing was tuned.

**Joint round J25** seated the forearm where the capitellum's centre was measured against the forearm's axis. The rest moved back to **51.3°** (−2.17 SD), still failing, and the stiffness rose to **0.705 N·m/rad** (−1.04 SD), still passing (`real_elbow_round19`). The muscles were not changed: the bones' seat alone moved the rest by 1.4° and the stiffness by a fifth, a sign of how much the real elbow's loose motions weigh here (judged). Joint round J28 read the same rest, 51.3°, on the committed model.

**The posture was wrong, and with the blade still both checks failed (23 December 2026, issue I55).** Wiegner's and Howell's people sat with the upper arm level at shoulder height and the forearm swinging in the horizontal plane. The test had the model's upper arm level, but its forearm swung in an upright plane. No gravity acts in either, so it seemed not to matter. It does, because the shoulder's turn changes the length of the muscles that cross both joints. With the shoulder flexed 90°, abducted 60° and turned 90° (the plane is judged; other planes between straight ahead and straight out were tried and none passes both checks), the model rests at **16.5°** (−5.7 SD) and is **2.61 N·m/rad** stiff (+4.6 SD). Every rest and stiffness above was read in the other posture, so the stiffness's earlier passes were not like for like.

The cause is one muscle and one simplification. In that posture the long head of triceps, relaxed, is at 1.47 of its optimal length with the elbow at 73°, and straightens the elbow with 8.3 N·m; every other muscle's pull is under 0.4 N·m. It is stretched so far because the model's shoulder blade stands still while the arm is raised in front, and the muscle starts on the blade. With the blade moving ([The moving shoulder girdle](../arm/shoulder-girdle.md)) it is at 1.31 and pulls with 0.4 N·m, and the muscles' own moments, on a plain hinge, cancel near 53° with a slope of about 1.1 N·m/rad (**derived**, a survey, not a test): the measured stiffness, and a rest 2 SD straight. So the triceps's operating length is not the first thing to doubt. These two checks waited for the moving girdle to become the default.

**With the blade moving, the stiffness passes (23 December 2026).** The moving girdle is now the default. In the studies' posture the model is **0.819 N·m/rad** stiff, −0.7 SD from the pooled 1.06 ± 0.34, and rests at **50.0°**, −2.3 SD from 73 ± 10°. So the stiffness passes, like for like for the first time, and the rest still fails. Nothing was tuned for either.

**Every check is low.** The model's elbow rests 23° straighter than living elbows, and is about three quarters as stiff. Beyond straight it carries half to three quarters of Chen's moments. The stiffness and the moments are inside 2 SD only because the measured spreads are wide; the rest is not.

**One more reading, printed and not tested.** Over Howell's own window, the first 50° of straightening from rest, the model's slope is 0.544 N·m per radian, against 1.20 ± 0.17: −3.9 SD (0.427 in the earlier posture, 0.395 before own-mesh stage 4b). It is printed beside the test, not tested, because Howell's window differs from the test's. Two other studies are printed as references: 0.97 ± 0.46 ([Wu et al. 2018](../appendix/sources.md#wu2018catch)) and a median of 0.63 ([van der Velden et al. 2022](../appendix/sources.md#vandervelden2022)).

**Other postures** (printed by a survey, not tested; passive round M1's model, not re-run since own-mesh stage 4b):

| Posture | Rest | Stiffness |
|---|---|---|
| Upper arm forward (the test's) | 57.3° | 0.52 N·m/rad |
| The same, with stretchy tendons | 57.5° | 0.49 |
| Upper arm to the side | 61.7° | 0.69 |
| Arm hanging | 97.5° | 0.20 |
| The **weightless posture** (the shoulder flexed 36° and abducted 49°), the posture a body takes when floating in orbit | 72.9° | 0.36 |

In weightlessness, people's elbows rest at 58° ([Kim et al. 2019](../appendix/sources.md#kim2019nbp)) and about 69° ([Mount et al. 2003](../appendix/sources.md#mount2003nbp)).

**Who pulls** (passive round M1's model). On the hinge with the upper arm forward, the passive moment at straight is +0.47 N·m, and brachioradialis carries most of it: 25.4 N, giving +0.35 N·m. Brachialis pulls 5.3 N and the long head of biceps 2.4 N. At 30°, brachioradialis pulls 9.3 N, giving +0.25 of the +0.26 N·m. In mid-range the triceps pulls under 1 N. On the published curve, brachialis alone pulled 79 N at straight.

**Beyond straight, the joint gives way.** In Chen's posture the model's moment–angle curve reaches 22.6° beyond straight at 6 N·m (22.4° before own-mesh stage 4b). At 8 N·m it jumps to 64°, and at 20 N·m to 83°. That is past the 15° to which Chen measured, so no test reads it. With the arm hanging or the upper arm to the side it reaches 26° at 12 N·m without the jump. Passive round M1 judged that the joint's extension stop yields under a few newton-metres once the muscles no longer stiffen near full extension. It is left for the joint lane.

## Which passive curve?

A curve measured on arm muscles would be best. Research lane R29a searched for one, like for like: force over the muscle's cross-section, against length normalised the way the model normalises it, on a whole muscle.

**No arm muscle has one.** The only human whole muscle measured on those axes is the gracilis of the thigh, in 11 patients whose healthy gracilis was being transferred to the arm ([Persad et al. 2021](../appendix/sources.md#persad2021), full text; 10 men and 1 woman, 33 ± 12 years). Read against sarcomere length over 2.7 µm, its two points give

$$f(l) = \exp\left(-9.86 + 19.77\,(l - 1)\right),$$

which reaches $F_0$ at $l = 1.50$ (**derived**). The model writes it in the published curve's form, with shape 9.86 and a strain at $F_0$ of 0.50 (R29a's fit gives 0.499):

$$f(l) = \frac{e^{9.86\,(l-1)/0.50} - e^{9.86\,(0.2-1)/0.50}}{e^{9.86} - e^{9.86\,(0.2-1)/0.50}}.$$

It gives $5 \times 10^{-5}$ of $F_0$ at $l = 1$, 0.0027 at 1.2, 0.043 at 1.34, 1 at 1.5 and about 7 at 1.6. The published curve gives 0.018 at $l = 1$ and 0.62 at 1.5. So the measured curve is far softer at moderate stretch, and much steeper beyond.

Fibre and fascicle curves exist for an arm muscle, flexor carpi ulnaris ([de Bruin et al. 2014](../appendix/sources.md#debruin2014)). But a whole muscle is several times stiffer than its fascicles ([Binder-Markey et al. 2021](../appendix/sources.md#bindermarkey2021)), so they are not like for like with a line muscle.

**Where the curve stops being measured.** Persad measured up to $l = 1.34$; beyond it the exponential is an extrapolation. Over the joints' ranges, 31 of the 48 tabulated muscles go past 1.34 somewhere, 11 past 1.5 and 4 past 1.6: extensor carpi radialis brevis (1.61), flexor carpi radialis (1.62), palmaris longus (1.63) and the long head of triceps (1.70, with the shoulder abducted 150° and the elbow flexed 145°). There the curve gives passive pulls of several $F_0$ that no measurement supports.

**A flag where it stops.** Since passive round M2 the measured range, $l = 1.344$ (Persad's longest sarcomere length, 3.63 µm, over 2.7 µm), is recorded with the curve. Every strength comparison, the grasp's tenodesis test and a test over the committed 2 kg curl print a line for each muscle beyond it, naming the muscle, the pose and its length. In Frey-Law's posture brachioradialis is flagged at 15° ($l = 1.423$, pulling 52.8 N, 0.22 $F_0$), which agrees with its measured operating length of 1.42: the flag marks a force no measurement covers, not a modelling error. In the curl, brachioradialis is beyond the range in 12 of 35 frames, longest at 1.407 with the elbow at 19.4°.

The fingers' tenodesis test was first put down to this extrapolation. Passive round M2 traced its failure to a fault in the grasp's paths instead, and with that fixed (hand round H2j) the test passes ([Holding a weight with the fingers](../arm/grasp.md)).

**The tissue too, since tissue round 21.** At first only the line muscles took this curve, and the 3-D tissue's fibres kept the published one, because Persad's is a whole-muscle curve and a continuum's fibres seemed not like for like with it (judged). Tissue round 21 settled it the other way, by the lead's decision: Persad's curve is stress against sarcomere length, which is what a body's fibre sees too, so the bodies' fibres take their line muscle's curve (shape 9.86, strain 0.50 at $F_0$). One curve now serves both scales of model. A relaxed body can still pull harder than its line, through its ground substance and tendon and the spread of its fibres' stretch ([The whole arm in three dimensions](../arm/whole-arm-3d.md), [Where the model and the measurements disagree](../accuracy/disagreements.md)).

**A target, pooled.** Wiegner's and Howell's measurements are both relaxed, slow, checked by electromyography and taken in the horizontal plane with the upper arm at shoulder height. Pooled by subject they give **1.06 ± 0.34 N·m per radian over 32 adults** (R29a). The window of ±2 SD becomes narrower, 0.37 to 1.75 instead of Wiegner's 0.16 to 1.76, so pooling is not a loosening. Passive round M1 made it the test's target.

**R29a's predictions, before the round.** R29a recomputed the rest and stiffness under each candidate curve, holding every other number of the model as it then was (a hinge reading scaled to the full balance, **derived**):

| Passive curve | Rest | Stiffness | Against 1.06 ± 0.34 |
|---|---|---|---|
| The published curve (strain 0.6 at $F_0$), used until passive round M1 | 72.3° | 2.66 N·m/rad | +4.7 SD |
| Persad's gracilis | 60.6° | **0.29 N·m/rad** | **−2.2 SD** |
| Flexor carpi ulnaris fascicles | 75.8° | 4.35 N·m/rad | +9.6 SD |
| Strain 1.0 at $F_0$ (not measured) | 83.8° | 1.38 N·m/rad | +0.9 SD |

On the curve alone, the measured human curve would have made the elbow too soft to pass. Only a strain at $F_0$ near 1.0, which nobody has measured, would have passed. Choosing it because it passes would be a **calibration**: the test would then show only that the model can be made to agree. What brought the elbow inside the window was not a tuned curve but the measured operating lengths, which research lane R29b proposed (next section). R29b's estimate on the hinge was a rest of 55.1° and 0.44 N·m per radian; the full balance gives 57.3° and 0.515.

## The triceps' operating length decides it

Where a muscle sits on its curve matters as much as the curve. R29a split the model's stiffness about rest by muscle, on the published curve (on the hinge, upper arm forward):

| Muscle | Length at rest, over optimal | Share of the stiffness | Its tendon slack length was set by |
|---|---|---|---|
| Triceps, long head | 1.24 | 41% | a sarcomere length measured in cadavers |
| Brachioradialis | 1.13 | 27% | a measurement, read in an abstract and second-hand |
| Triceps, lateral head | 0.97 | 15% | the same cadaver value |
| Brachialis | 1.00 | 11% | calibrated to strength |
| Triceps, medial head | 0.96 | 6% | the same value, by judgement |
| Biceps, long head | 0.92 | 5% | calibrated to strength |

The three heads of triceps carried 62% of it. Their slack lengths are set from Murray's 2.13 µm, **measured** in five cadaver arms fixed in extension; only the reading of "extended" as 10° is assumed (R29b). No sarcomere length of the triceps has been found measured in a living or operated arm. The long head is long at rest because the shoulder is flexed: it crosses both joints.

**A fragile pass.** Passive round M1 kept the curve and the other lengths as built, and re-derived only the triceps' three tendon slack lengths for four other readings of that one measurement. The standard error is 0.33 µm / √6 / 2.7 = 0.050 (judged; the spread was read off Murray's figure).

| Triceps operating length | Rest (z) | Stiffness (z) | Verdict |
|---|---|---|---|
| **As built: 0.789 at 10°** | 57.3° (−1.57) | 0.515 (−1.60) | pass |
| "Extended" read as 0° | 53.1° (**−1.99**) | 0.662 (−1.17) | pass, by 0.01 SD |
| "Extended" read as 20° | 61.3° (−1.17) | 0.409 (**−1.91**) | pass, by 0.09 SD |
| One standard error shorter (0.739) | 64.5° (−0.85) | 0.342 (**−2.11**) | **fail** (stiffness) |
| One standard error longer (0.839) | 49.6° (**−2.34**) | 0.821 (−0.70) | **fail** (rest) |

The rest angle and the stiffness pull against each other: a longer triceps stiffens the elbow but pulls its rest straighter. One standard error on the cadaver mean fails one of them either way. The moments beyond straight do not depend on the triceps. So the pass was real on the measured inputs, but not robust; since own-mesh stage 4b gave the triceps's long head a larger moment arm, the rest fails as built (above). The deciding measurement is still a living triceps' sarcomere length. It could be made as the biceps' was, by a fine probe through the skin, and a request for it is on the data request list.

**The same study read the triceps twice.** This table was made on an earlier model, in the posture since corrected; on today's model the first row rests at 50.0° (−2.3) with 0.819 N·m per radian (−0.7). Murray also had three arms frozen at about 90° that could not be straightened, and read 2.40 µm in them, 0.889 of optimal length. The model, set by the straight arms, has those fibres at 1.05 to 1.14 there. One reason may be that a triceps is short when the elbow is straight, so its tendon can hang slack: the straight-arm reading would then say only that the tendon is *at least* so long (a judgement).

Set by the bent arms instead, the elbow rests at 67.7° (−0.5) but is only 0.250 N·m per radian stiff (−2.4). The straightening torque's shape in [Pinter et al. 2010](../appendix/sources.md#pinter2010) then fits, −1.4 SD at worst instead of +3.9. The strength near the straight arm in [Frey-Law et al. 2012](../appendix/sources.md#freylaw2012) no longer does, −2.4 SD instead of +0.4. Two checks mended, two broken. A length about 60% of the way from one reading to the other passes all four, the stiffness by a hair, but nobody has measured it, so the model does not use it (issue I59).

**Why the project will not set it to pass.** A slack length chosen so that both tests pass comfortably would make them a calibration. It would also move every other passive force of the triceps: the curl's passive work, the shoulder's, the end of flexion. The owner's rule is that a default is the mean of a measured distribution and that a comparison with a measurement is never loosened. So the triceps keeps its measured cadaver value.

## What the change moved elsewhere

The softer curve and the measured lengths reach every chapter that uses the line muscles. The largest effects (passive round M1, measured):

- **Strength at a nearly straight elbow fails.** Against Frey-Law's adults, the model's bending strength at 15° fell from −1.84 to −2.03 SD, and `elbow_strength_compared_with_frey_law_2012` fails. The biceps' measured operating length replaced a calibration that had been fitted to this very test. It is recorded as a disagreement, not loosened ([Where the model and the measurements disagree](../accuracy/disagreements.md)).
  - *Like for like* (passive round M2). Frey-Law subtracted each angle's relaxed torque from the men's peaks, so the test now subtracts the model's relaxed moment too. At 15° that moment is +1.10 N·m, mostly brachioradialis's passive pull, and the model's strength becomes 27.9 N·m, **−2.11 SD** (24.3 N·m, −2.38 SD, since own-mesh stage 4b). The softer curve is therefore not what the shortfall is made of.
  - *At the angle the men were probably at* (printed, judged). Frey-Law's 15° is the dynamometer's setting. In `pinter2010`, where each contraction's elbow angle was photographed, a set 15° was a measured 35°, and there the model is −1.09 SD (−1.34 since own-mesh stage 4b) ([Stage 3](../muscle/whole-arm-1d.md)).
- **The fingers' tenodesis test failed.** Passive round M1 put it down to the curve's extrapolation. Passive round M2 found the cause elsewhere: a wrap in the grasp's extensor paths that wound one full extra turn with the fingers open. With the wrap fixed (hand round H2j) the test passes, and the extrapolation with the fingers closed is only flagged ([Holding a weight with the fingers](../arm/grasp.md)).
- **The curl.** In the line model's 2 kg curl the fibres do more work, 10.84 J against 8.60 J, because the relaxed muscles store and give back far less passive energy. The joint carries less: 407 N at the peak against 472 N (passive round M1; 438 N on the present model, since own-mesh stage 4b and elbow round E4 moved the muscles, [Stage 4](real-elbow.md)).
- **The twitch.** The deactivation time was re-fitted by its own rule, 0.068 → 0.063 s (0.059 s since issue I54; [Switching a muscle on and off](../muscle/activation.md)).

## Check against measurement

| Comparison | Model | Measured | Verdict |
|---|---|---|---|
| The stop first carries force | 1.4° beyond straight (3.6° before joint round J25) | 3.85 ± 4.85° ([CDC](../appendix/sources.md#cdc-normal-rom)) | pass (−0.51 SD) |
| Bones, capsule and ligaments beyond straight, 5 / 10 / 15° | 0.00 / 0.12 / 0.76 N·m | below 3.66 / 7.08 / 12.16 N·m (+2 SD) | pass, as an upper bound |
| With the relaxed muscles' pull (the default) | 2.67 / 4.22 / 6.45 N·m (the shoulder blade moving; 2.13 / 3.55 / 5.43 with it still) | 3.66 / 7.08 / 12.16 N·m | pass (−0.49 / −0.59 / −0.59 SD) |
| Rest angle | 50.0° (the studies' own posture, the shoulder blade moving; 16.5° with it still) | 73 ± 10° | **fail** (−2.3 SD) |
| Stiffness about rest, ±30° | 0.819 N·m/rad (the studies' own posture, the shoulder blade moving; 2.61 with it still) | 1.06 ± 0.34 (Wiegner and Howell pooled) | pass (−0.7 SD) |
| Slope over Howell's window (printed) | 0.544 N·m/rad | 1.20 ± 0.17 | not a test (−3.9 SD) |

## What this model leaves out

- **A measured capsule stiffness.** The anterior capsule's modulus is the shoulder capsule's, an analogue.
- **A measured passive curve for arm muscles.** The line muscles and, since tissue round 21, the tissue's fibres use a thigh muscle's, measured only to $l = 1.34$.
- **A living triceps' operating length,** on which the rest and the stiffness depend, and **the triceps's moment arm at each angle**, which since elbow round E4 falls with the bend as measured arms show, from a surface read off the bone rather than a measured lever.
- **A firm extension stop.** Pushed with more than 6 N·m, past 22° beyond straight, the model's joint gives way.
- **Skin, fascia and fat.** Living arms resist with them too; the joint model has none, and no measurement apportions their share at the elbow. They, and the capsule's mid-range, are the likeliest reasons why every reading is low (R29a and R29b; judged).
- **The coronoid's stop in deep flexion.** No data were found on whether the coronoid or the radial head meets its fossa at full flexion, so no contact was built.
- **Speed.** Every measurement here is slow and every model reading static.

## Summary

- Three tissues resist a relaxed elbow pushed straight: bone, the anterior capsule and the stretched muscles. In the model each was added in that order, when a measurement showed the last was not enough.
- The stop has several readings. Bone meets bone at 4.65° beyond straight on a rigid hinge (2.19° on joint round J25's seat); the stop first carries force at 1.4° in the model as built since joint round J25 (3.6° from joint round 18, 5.2° before the capsule). The force reading is the one compared with the examiners' 3.85 ± 4.85°.
- Bone and capsule give a tenth of the moment living arms need beyond straight. Since passive round M1 the relaxed muscles' passive pull is the default, on a measured human curve and measured operating lengths.
- Since 23 December 2026 two of the three measured checks pass: the moments beyond straight, and the stiffness, 0.819 N·m per radian against 1.06 ± 0.34. The rest, 50.0° against 73 ± 10°, fails at −2.3 SD. Both are read in the posture the studies used, with the shoulder blade moving; with it still, the long head of triceps is over-stretched and they read 16.5° and 2.61 (issue I55). Read in another posture before that, two passed from own-mesh stage 4b on: the stiffness, 0.705 N·m per radian against the pooled 1.06 ± 0.34 since joint round J25 (0.564 under stage 4b), and the moments beyond straight. The rest, 51.3°, failed at −2.17 SD (joint round J25; 49.9° to 51.4° from stage 4b to joint round J24; 57.3° and a pass before, on the atlas's attachment sites). Those readings were all low, between −1.0 and −2.2 SD.
- The pass was fragile. One standard error on the triceps' cadaver sarcomere length failed the rest or the stiffness, and the measured attachment sites, which give the triceps's long head a larger moment arm, now fail the rest. A living triceps' operating length, and its moment arm at each angle, are what would settle it.
- The change cost one other test: bending strength at 15°, −2.11 SD once the model's relaxed moment is subtracted as Frey-Law subtracted the men's (−2.38 since own-mesh stage 4b, −2.42 since elbow round E4). The fingers' tenodesis test, which also failed after the change, failed from a fault in the grasp's paths, not from the curve, and passes since hand round H2j fixed them.

**Next:** [Fitting bones to CT scans](fitting-to-ct.md) shows how the bones these joints are built on were moved to fit scans of other arms.
