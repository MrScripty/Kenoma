# The wrist as two rows of bones

**The question.** The wrist has eight small bones between the forearm and the hand. How do they move when the hand bends and tilts, and how much of that can a model with no new joint coordinates capture?

The arm model of [Stage 3](../muscle/whole-arm-1d.md) turned the hand on the forearm about two axes, as if the wrist were one universal joint. In a living wrist the hand's turn is shared between two layers of bones, and the bones of the first layer turn by less than the hand does. A model that is to carry the hand's loads through real bones has to place each of those bones correctly first. This chapter shows how measurements of living wrists were used to move the first layer, and why that is a step towards a wrist of eight bones rather than its end.

By the end you will be able to work out where the first row of wrist bones points for any pose of the hand, and say what the model of the wrist does and does not yet do.

## The idea, in small steps

**Two rows.** The **carpal bones** sit in two rows ([Gray 1918, p. 221](../appendix/sources.md#gray1918)). The **proximal carpal row**, next to the forearm, is the scaphoid, the lunate, the triquetrum and the small pisiform. The **distal carpal row**, next to the palm, is the trapezium, the trapezoid, the capitate and the hamate. The distal row is bound tightly to the metacarpals: the third metacarpal follows the capitate to within 1 to 4° ([Rainbow et al. 2012](../appendix/sources.md#rainbow2012)). So the distal row and the palm move almost as one body.

**Two joints.** The **radiocarpal joint** lies between the radius and the proximal row; the **midcarpal joint** lies between the two rows. When the hand turns on the forearm, part of the turn happens at each.

**A row with no muscle.** No muscle ends on the scaphoid, the lunate or the triquetrum. The proximal row is moved only by its neighbours, pressed between the radius and the distal row and tied to them by ligaments. A body that sits between two others and is moved only by them is called an **intercalated segment**.

**Measured from living wrists.** Andreassen and colleagues scanned the wrists of three people with **four-dimensional CT**: CT images taken many times a second while the wrist moves, so that each bone's position is known at each moment. Their data are open (CC BY 4.0), and the project keeps an unmodified copy ([Andreassen et al. 2026, data](../appendix/sources.md#andreassen2026data); [Andreassen et al. 2026](../appendix/sources.md#andreassen2026)). Fitting each bone's angles against the hand's over many frames gives a **coupling coefficient**: how many degrees a bone turns per degree the hand turns.

For the scaphoid and lunate of two of the wrists, this project's fit gave:

| Bone | Bend per degree the hand bends | Bend per degree the hand tilts toward the little finger | Tilt per degree the hand tilts |
|---|---|---|---|
| Scaphoid | 0.77 | −0.71 | 0.37 |
| Lunate | 0.45 | −0.68 | 0.27 |

The scaphoid follows the hand more closely than the lunate does. Both bend back (the minus sign) when the hand tilts toward the little finger: the row rolls as well as tilts.

**The row in the model.** The model's proximal row is one body carrying the atlas surfaces of the scaphoid, lunate and triquetrum. The **pisiform** is its own body: it is a **sesamoid**, a bone that lies inside a tendon, here the tendon of flexor carpi ulnaris, and it rides on the triquetrum with the row, by its own two driven turns with the row's coupling. Its angles are the pooled coupling of the two bones, written with $\theta_f$ for the hand's bend toward the palm and $\theta_d$ for its tilt toward the little finger (in degrees):

$$\text{row bend} = 0.61\,\theta_f - 0.70\,\theta_d, \qquad \text{row tilt} = 0.32\,\theta_d.$$

In words: the row bends six tenths as far as the hand, rolls back seven tenths of a degree for every degree of tilt, and tilts a third as far. The row turns about its own centre, 1.9 mm beyond the near end of the capitate, where the measured axes of the scaphoid and lunate pass ([Rainbow et al. 2012](../appendix/sources.md#rainbow2012)). The hand keeps turning about a point in the head of the capitate, where its measured axes cross.

**What the row changes and what it does not.** The row has no coordinate of its own: its angles are fixed by the hand's, as a **driven joint**, whose position is a set function of other coordinates ([Joints and degrees of freedom](../skeleton/joints.md)). It is given no mass of its own, because its bones' few cubic centimetres are under 2 % of the hand. What it changes:

- **The hand hangs from the row.** The wrist is two joints one after the other: the row turns on the radius, and the hand on the row. The tendons that cross the wrist bend round cylinders carried by the row, each as large as clears every point of its path in every pose of both joints, and no path passes inside one.
- **Flexor carpi ulnaris runs through the pisiform.** It ends on the pisiform, and its path goes on from the pisiform's far end along the **pisohamate and pisometacarpal ligaments**, which continue its tendon to the hook of the hamate and to the base of the fifth metacarpal, to the hand. Its leverage about the tilt toward the little finger is 11.0 mm, where the same arm with the wrist as one rigid joint gives 17.3 mm; ten wrists measured by tendon travel had 11.7 mm (SD 4.2 mm) ([Garland et al. 2018](../appendix/sources.md#garland2018)).
- **Where the bones are**, which is the first thing a model of their contacts and ligaments needs.

## A worked example

Bend the hand 40° toward the palm, with no tilt.

- **Row:** $0.61 \times 40 = 24.4°$ toward the palm.
- **Midcarpal joint:** the hand turns on the row by $40 - 24.4 = 15.6°$.

Now tilt the hand 20° toward the little finger, with no bend.

- **Row bend:** $-0.70 \times 20 = -14.0°$: the row bends 14° back.
- **Row tilt:** $0.32 \times 20 = 6.4°$.
- **Midcarpal joint:** the hand tilts on the row by $20 - 6.4 = 13.6°$, and bends on it by $0 - (-14.0) = 14.0°$ toward the palm.

So in a tilt, more than two thirds of the tilt happens between the two rows, and the row rolls back almost as far as the hand tilts.

## Try it

The laboratory bends and tilts the hand. The three bones of the proximal row and the pisiform turn by the measured shares; the hand carries the distal row and the metacarpals. **The proximal row** can be made to turn with the hand, as one rigid wrist.

<kenoma-lab name="two-row-wrist"></kenoma-lab>

1. **Check the worked example.** The lab opens with the hand bent 40° toward the palm: the row is bent 24.4° and the midcarpal joint 15.6°.
2. **Tilt.** Set the bend to 0° and the tilt to 20°. Before you look, predict the row's bend. It is 14.0° *back*, and the row tilts 6.4°.
3. **Compare with the bones.** In the plots the row's line lies between the scaphoid's and the lunate's. A mean of two bones must lie between them; the row stands for both.
4. **One rigid wrist.** Make the row turn with the hand. The midcarpal joint reads 0°: the wrist bones move as if glued to the hand, which is what the model's wrist was before it had two rows.

## Check against measurement

| Measure | Measured | Model |
|---|---|---|
| Row's share of the hand's bend, toward the palm and back | 0.46 to 0.70 and 0.37 to 0.75 ([Wolfe et al. 2000, abstract](../appendix/sources.md#wolfe2000); [Rainbow et al. 2012](../appendix/sources.md#rainbow2012); [Stoesser et al. 2016](../appendix/sources.md#stoesser2016)) | 0.61 both ways |
| Midcarpal joint's share of the tilt | 60 to 86 % ([Kaufmann et al. 2005, abstract](../appendix/sources.md#kaufmann2005)) | 68 % |
| Where the row's axes pass | 1.6 to 3.6 mm beyond the near end of the capitate | 1.9 mm |

The coupling is fitted to the data it is compared with, so the first row of the table is a check of the fit, not a prediction. Within one wrist, single bones scatter about such a fit by 2 to 3° in bending.

**Where the atlas put the carpus.** Set beside the three scanned wrists, each fitted to the atlas's radius, the atlas's carpal bones sit 6.1 mm too far toward the little-finger side and 2.8 mm too far toward the back of the hand, and the joint space between the radius and the lunate is 4.81 mm, where the three wrists have 0.78 to 1.55 mm. Moved onto the three wrists' mean, the radius–lunate space becomes 1.51 mm. The atlas hand itself sits 4.3 mm toward the little finger, 2.4 mm toward the back and 1.8 mm toward the elbow of where the three wrists place it, 5.25 mm in all. That was the first seat. The tendons that end in the hand move with it, by a share that grows from nothing at the joint between the radius and the row to the whole move at the joint between the two rows: a judgement, since no measurement says how the soft tissue over the carpus follows the hand.

**The ulna and the carpus seated together.** The same scans show two faults in the atlas's ulna. It reaches too far toward the hand, and its head stands 2.4 mm off the notch of the radius it turns in, where the scanned wrists have 0.12 to 0.28 mm. Correcting the ulna alone would push the lunate's joint space out of the scanned range with it. So the model corrects them together, by one fit of every measured relation of the forearm and wrist, each weighed by how much people vary in it.

- The ulna is shortened by 3.91 mm along its own line.
- Its head is moved 2.34 mm toward the radius and 0.81 mm toward the palm, into the notch, where it stands 0.02 mm from the radius.
- The carpus is seated again with them. The hand now sits 4.77 mm from where the atlas draws it.
- The same fit lengthens the ulna's other end: the tip of the olecranon is moved 3.56 mm further from the coronoid, to about the 27.5 mm measured on the CT of nine donated arms ([MULTIS](../appendix/sources.md#multis-simtk)).

When measurements of the same anatomy disagree with each other through the atlas, fitting them together, each weighed by its spread, is fairer than satisfying one at the others' expense. The cost is visible. 15 of the 17 neighbouring joint spaces lie inside the range of the three scanned wrists. The two between the lunate and the forearm bones lie just outside: the space to the radius is 0.61 mm against 0.78 to 1.55 mm, and the space to the ulna 5.59 mm against 2.04 to 4.71 mm.

## The little-finger side of the wrist

Two muscles tilt the hand towards the little finger, the movement called **ulnar deviation**. **Extensor carpi ulnaris** (ECU) crosses the back of the wrist, and **flexor carpi ulnaris** (FCU) its front, both on the side of the ulna. This side of the wrist is where the model disagrees most with measurement. This section sets out what is measured there, what the model gives, and what is planned. The numbers come from carpus round 4, joint round 19 and the research round R30a. R30a made no model run of its own; it quotes the model from earlier reports.

### Extensor carpi ulnaris in its groove

**Where it runs.** At the wrist, ECU's tendon lies in a groove on the back of the ulna's head, beside the styloid. It is held there by its own fibrous tunnel, the **subsheath**. [The forearm turns](../joints/forearm-rotation.md#a-tendon-in-a-groove-extensor-carpi-ulnaris) tells how the model's held point was moved into that groove. In brief:

- **The groove's place.** Six dissected forearms put it at one o'clock in four wrists and two o'clock in two, with the styloid at twelve ([Németh et al. 2015](../appendix/sources.md#nemeth2015)). The model's 40° from the styloid towards the radius is **derived** from those: $(4 \times 30° + 2 \times 60°) / 6$.
- **The groove's length.** Twelve forearms put the subsheath from 0.5 mm to 10.7 mm above the styloid's tip ([Shoap et al. 2024](../appendix/sources.md#shoap2024); measured).

**Its leverage for the tilt.** With the forearm neutral (thumb up), the model's ECU tilts the hand with 20.2 mm. The measured series do not agree with each other:

| Series | Arms | Method | Tilting lever |
|---|---|---|---|
| [Garland et al. 2018](../appendix/sources.md#garland2018) | 10 fresh-frozen; 8 women, 2 men; mean age 49.7 | tendon excursion, forearm neutral | 23.7 mm (SD 3.3) |
| [Nichols et al. 2015](../appendix/sources.md#nichols2015) | 8 fresh-frozen; 4 men, 4 women; mean age 62.3 | tendon excursion, forearm neutral, read off its figures | about 17.5 to 19.5 mm |
| [Loren et al. 1996](../appendix/sources.md#loren1996) | 5 fresh arms | tendon excursion, elbow at 90° | 28 mm neutral; peak 29.3 mm |

Against Garland's series the model is 1.1 SD short. Against Nichols's it lies inside the spread. Pooled by the number of arms in each series, the three give about 22.8 mm. That pooling is carpus round 4's **judgement**, because the series differ in method and in how they were read. So the model's ECU is short of the pooled mean but inside the measured range of 17.5 to 29.3 mm. It also straightens the wrist with 5.3 mm of leverage, against Garland's 4.0 mm (SD 0.9).

**As the forearm turns, it fails.** The model's tilting lever falls by 2.9 mm from supination to pronation. Loren's rises by 7.2 mm, so the two trends differ by 10.1 mm (R30a, **derived**). The test `ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996` fails, and it is left failing. [The forearm turns](../joints/forearm-rotation.md) gives the table, pose by pose.

**Why a point fixed to the ulna cannot give the trend** (R30a, **judged** from the model's geometry):

- The model holds ECU at a point on the ulna, 7.5 mm from the forearm's axis. As the forearm turns, the hand turns about 162° round that point.
- Seen from the hand, the point therefore sweeps half a circle. It lies towards the back of the hand when the forearm is supinated, on the little-finger side in neutral, and towards the palm in pronation.
- The tilting lever depends on how far the tendon lies to the little-finger side of the tilt's axis. A point that sweeps this way gives the lever its greatest value near neutral, not a rise into pronation.
- Loren's lever is the same in neutral and pronation (28 and 28.2 mm) and low only in supination (21 mm). In a real wrist, then, the tendon stays on the little-finger side of the carpus as the forearm pronates.

**Where the tendon sits, measured in living wrists.** Ultrasound of 40 wrists of 20 volunteers (13 women, 7 men, mean age 22.3) measured the tendon's edge against the lip of the groove on the little-finger side ([Lee et al. 2009](../appendix/sources.md#lee2009ecu)). Positive values are beyond the lip, the tendon partly out of its groove:

| Forearm | Tendon's edge from the lip |
|---|---|
| Pronated | −1.19 mm (SD 1.67) |
| Neutral | −0.57 mm (SD 1.72) |
| Supinated | +1.46 mm (SD 2.03) |

From pronation to supination the tendon moves 2.65 mm out of its groove (**derived**). It moves towards the palm and the little finger as the forearm supinates, the opposite way to the change in leverage. R30a therefore **judges** this slide a test that a sliding hold in the model should pass, not the cause of the trend.

**What could hold the tendon in place, and what is planned.** R30a proposes two changes for carpus round 5. Each rests on a measurement, though the rule that combines them was chosen by R30a, and neither has been built or run. Both are **planned**.

- **The ulna's head glides in the radius's notch** by 2.2 to 4.4 mm as the forearm turns, lying towards the back of the hand in pronation ([Li et al. 2026](../appendix/sources.md#li2026druj); [Matsuki et al. 2010](../appendix/sources.md#matsuki2010), abstract; [Wijffels et al. 2016](../appendix/sources.md#wijffels2016), whose 0.25 of the notch's width R30a converts to about 4.4 mm). The muscle-line model turns the radius about an axis through the head's centre, with no glide. R30a **judges** that the glide, which runs mostly from palm to back, cannot close a 10 mm gap on its own, but a like-for-like model needs it.
- **A hold on the wrist's cartilage disc.** The lower part of the subsheath runs from the styloid to the ligament on the back of the radio-ulnar joint, which is part of the TFCC, the disc that turns with the radius ([Omokawa et al. 2021](../appendix/sources.md#omokawa2021), abstract). Cutting it lets the tendon slip out of its groove in pronation ([Inoue et al. 2025](../appendix/sources.md#inoue2025ecu), 8 cadaver arms, abstract). A hold there would follow the radius, not the ulna. Its place in millimetres is not published in any text read so far, so the hold's position would be a judgement.

The plan is then to re-run the rotation test, Garland's twelve levers and Lee's tendon positions.

### Flexor carpi ulnaris through the pisiform

**Its levers pooled.** R30a pooled the series measured by tendon excursion with the forearm neutral, each weighted by its number of specimens (**derived**):

| Lever | Series pooled | Pooled | Model | Model, in SDs |
|---|---|---|---|---|
| Tilt, mean over the test's sweep (15° towards the thumb to 25° towards the little finger) | Garland 11.7 mm (10 arms); Loren 16.0 mm (5) | 13.15 mm (total SD 4.70) | 11.0 mm | −0.46 |
| Tilt, at the neutral wrist | Loren 23.0 mm (5); [Brand 1993](../appendix/sources.md#brand1993), read from a figure in [Gonzalez et al. 1997](../appendix/sources.md#gonzalez1997), 16.5 mm (11) | 18.5 mm | 13.9 mm | — |
| Bend towards the palm, mean over the range | Garland 11.3 mm (10); [Fridén et al. 2004](../appendix/sources.md#friden2004) 10.6 mm (10); Loren 14.0 mm (5) | 11.56 mm (total SD 2.51) | 14.1 mm | +1.0 |

The **total SD** counts both the spread within each series and the spread between the series' means. Averaged over the sweep, the model's FCU is near the pooled mean. It bends the wrist with a lever one SD longer than pooled.

**The shape of the curve.** An average can hide a curve of the wrong shape. Loren's series is the only one read so far that gives FCU's tilting lever at each wrist angle. In it the lever is largest with the hand tilted towards the thumb: its peak is 27.5 mm at 9° that way. It then falls through zero at 21.4° towards the little finger (**derived** from Loren's fitted curve). The model's lever is flatter. It is 13.9 mm at the neutral wrist, where Loren's is 23.0. At 20° towards the little finger it is 14.0 mm, where Loren's is 5.4. Then it collapses, later and more abruptly, to −5 mm at 28°.

**Why the pisiform matters.** FCU ends on the pisiform. The model carries its pull on from there along the ligaments to the hamate and the fifth metacarpal. R30a names three things that set the curve's shape (**judged**):

- the pisiform's height above the wrist's axes, which sets the bending lever;
- the direction of the last span, from the pisiform to the hamate and the metacarpal, which swings towards the axis as the hand tilts;
- the pisiform's own motion. In living wrists, CT shows it flexing against the triquetrum when the hand tilts towards the thumb ([Moojen et al. 2001](../appendix/sources.md#moojen2001), abstract), where the model has it ride rigidly with the row.

Cutting the pisiform out lets FCU's tendon draw back and raises the force FCU needs, in 9 cadaver wrists ([O'Keefe et al. 2013](../appendix/sources.md#okeefe2013), abstract). So the bone lengthens the muscle's lever. None of the three can be checked without running the model. R30a plans that check against Loren's curves for after the wrist bones are re-seated (below).

### The strength test, and why it is not yet like for like

**The test.** `wrist_strength_compared_with_measurements` compares the model's strongest tilt towards the little finger with ten men's ([Delp et al. 1996](../appendix/sources.md#delp1996)). It sweeps the wrist in 5° steps and takes the largest moment: 7.0 N·m at 20°. The men's peak is 9.5 N·m (SD 2.2), and the test asks for the model within one SD. The model is 1.13 SD short, and the test **fails**. Placing ECU in its groove moved the model's moment by only 0.05 N·m (carpus round 4).

**Delp's protocol differs from the test's in two ways** (R30a re-read Delp's Methods):

1. **The forearm.** Delp defined his neutral forearm as the palm parallel to the ground, and ran the tilting trials there. The model is tested thumb-up. Delp ran his bending trials at "90° of supination" from his neutral. Supinating 90° beyond palm-up is out of range, so R30a reads his neutral as **palm down** and his bending trials as thumb-up. That reading is **judged**: the paper does not say palm down, and the question has been listed for the authors as a data request.
2. **The wrist angles.** Delp measured at three wrist angles only: neutral, and each man's limit either way. His 9.5 N·m is the mean of each man's greatest of those three, not the peak of a sweep. At the neutral wrist his men averaged 9.1 N·m, and at their limit towards the little finger (35° on average) 2.8 N·m.

**The like-for-like replacement R30a proposes** (**planned**; not built or run):

- Run the model palm down, at the end of its pronation range (+76.9°). That is 13° short of a full 90°, a shortfall that is **judged** and will be reported. Palm up is run as a sensitivity case.
- Take Delp's three wrist angles: neutral, 29° towards the thumb and 35° towards the little finger, his men's mean limits.
- Compare the greatest of the three with 9.5 N·m (SD 2.2), and the moment at the neutral wrist with 9.1 N·m.

The window stays at one SD. The replacement is stricter, not looser. Thumb-up at the neutral wrist, the model gives 5.25 N·m, which is 1.75 SD below Delp's 9.1 (taking the peak's SD of 2.2, since Delp prints none at neutral; **derived**). Palm down has not been computed. It also makes ECU's rotation trend part of the strength result, because ECU's lever is at its lowest in pronation: 16.5 mm, against Loren's 28.2 mm.

### The wrist bones against CT, corrected

The seat described above was fitted to joint spaces read from CT. CT reads a narrow gap short, and joint round 19 corrected for that bias on the same CT surfaces. The correction and its sources are told in [Fitting bones to CT scans](../joints/fitting-to-ct.md). How it bears on the distal radio-ulnar joint is told in [The forearm turns](../joints/forearm-rotation.md).

**For the carpus** (joint round 19). Each pair of facing bones was read by its closest-surface gap, eighteen pairs in all, the distal radio-ulnar joint among them.

- **Against the scans as read,** 14 of the built model's 18 spaces lie inside the range of the three wrists. **Against the corrected range,** only 3 do.
- **Re-seating the carpus alone** against the corrected targets brings 10 of 18 inside. To do so the bones move by up to 4.5 mm (the pisiform), 3.2 mm (the trapezium) and 2.6 mm (the hamate).
- **Not adopted.** That re-seat would move FCU's pisiform and the hold that keeps ECU over the triquetrum, so every lever in this section would change. It is a decision for the project's owner.

**Planned** (joint round 20, in progress and not yet merged). The comparison windows are the scans' range, shifted by each joint's bias and widened by the bias's own uncertainty. They are combined in quadrature, as a square root of summed squares, and nothing else widens them. The re-seat is to be built as a staged variant. It would be adopted only if no measured test gets worse and more spaces fall inside their windows. Garland's moment arms, Loren's rotation test and the strength test are among the tests to be re-run. No number from that round is quoted here until it is merged.

## What this model leaves out

- **Eight bones.** The proximal row is one body; its three bones do not move against each other, although the scaphoid and lunate turn up to 16° relative to each other in life. The triquetrum, hamate and pisiform have no measured coupling in the open data used here.
- **The pisiform's own motion.** It rides on the row; the stretch of its ligaments is counted as part of the tendon of flexor carpi ulnaris.
- **How the soft tissue shares the hand's move.** The tendons over the carpus follow the seated hand by a linear rule, a judgement.
- **Loads through the row.** The hand's joint force passes straight to the radius, not through the row's bones. Cartilage contact between the bones ([Cartilage in contact](../joints/contact.md)) and ligaments between them ([Ligaments between real bones](../joints/ligaments-3d.md)) would supply it.
- **A person's own wrist.** The coupling is the pooled fit of two wrists.
- **ECU's course as the forearm turns.** The tendon is held at a point fixed to the ulna, the radius does not glide on the ulna's head in the muscle-line model, and nothing holds the tendon on the wrist's cartilage disc. The rotation test fails.
- **FCU's curve against the wrist's angle.** Its average lever is near the measured one, but its lever collapses later and more abruptly than Loren's.
- **A like-for-like strength test.** The ulnar-deviation test compares a thumb-up sweep with Delp's palm-down measurement at three wrist angles. It fails, and its replacement is planned.
- **The wrist bones' seat corrected for CT's bias.** Only 3 of 18 spaces are inside the corrected range. The re-seat is not adopted.

## Summary

- The wrist's carpal bones sit in two rows. The distal row moves with the palm; the proximal row, which no muscle moves, turns by part of the hand's turn.
- Four-dimensional CT of living wrists gives coupling coefficients: in the model the proximal row bends 0.61 of the hand's bend, rolls back 0.70° per degree of tilt toward the little finger, and tilts 0.32 of it.
- The row is driven by the hand's coordinates and adds no coordinate and no mass. The hand hangs from it, two joints in series, and flexor carpi ulnaris runs through the pisiform, its own body, with the measured leverage.
- Measured against the same data, the atlas's carpus and hand sat several millimetres off. Seated together with a shortened ulna by one weighted fit, the hand moved 4.77 mm, and 15 of 17 joint spaces fall inside the measured range.
- On the little-finger side, ECU sits in its measured groove, and its tilting lever lies inside the measured range. As the forearm turns, though, it falls where measurements rise, because the point that holds it turns with the ulna. That test fails.
- FCU's levers, pooled over three series, are near the model's on average. The shape of its curve against the wrist's angle is not.
- The ulnar-deviation strength test fails at −1.13 SD, and it is not like for like with Delp's protocol. The proposed replacement is stricter, not looser.
- Corrected for CT's bias, the wrist's joint spaces ask for the carpus to open about 1 mm at every narrow joint. That re-seat waits on a decision and on a staged test.

**Next:** [Holding a weight with the fingers](grasp.md) gives the fingers a joint of their own.
