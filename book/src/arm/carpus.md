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

**The row in the model.** The model's proximal row is one body carrying the atlas surfaces of the scaphoid, lunate and triquetrum. The **pisiform** is its own body: it is a **sesamoid**, a bone that lies inside a tendon, here the tendon of flexor carpi ulnaris. Since carpus round 7 it turns by its own two driven turns with the coupling measured in living wrists, and sits on the triquetrum where they put it ("The pisiform's own motion", below); until then it rode on the triquetrum with the row. The row's angles are the pooled coupling of the scaphoid and lunate, written with $\theta_f$ for the hand's bend toward the palm and $\theta_d$ for its tilt toward the little finger (in degrees):

$$\text{row bend} = 0.61\,\theta_f - 0.70\,\theta_d, \qquad \text{row tilt} = 0.32\,\theta_d.$$

In words: the row bends six tenths as far as the hand, rolls back seven tenths of a degree for every degree of tilt, and tilts a third as far. The row turns about its own centre, 1.9 mm beyond the near end of the capitate, where the measured axes of the scaphoid and lunate pass ([Rainbow et al. 2012](../appendix/sources.md#rainbow2012)). The hand keeps turning about a point in the head of the capitate, where its measured axes cross.

**What the row changes and what it does not.** The row has no coordinate of its own: its angles are fixed by the hand's, as a **driven joint**, whose position is a set function of other coordinates ([Joints and degrees of freedom](../skeleton/joints.md)). It is given no mass of its own, because its bones' few cubic centimetres are under 2 % of the hand. What it changes:

- **The hand hangs from the row.** The wrist is two joints one after the other: the row turns on the radius, and the hand on the row. The tendons that cross the wrist bend round cylinders carried by the row, each as large as clears every point of its path in every pose of both joints, and no path passes inside one.
- **Flexor carpi ulnaris runs through the pisiform.** It ends on the pisiform, and its path goes on from the pisiform's far end along the **pisohamate and pisometacarpal ligaments**, which continue its tendon to the hand: to the **hook of the hamate**, a hooked ridge that the hamate raises towards the palm, and to the base of the fifth metacarpal. When the row was first built, its leverage about the tilt toward the little finger fell to 11.0 mm, where the same arm with the wrist as one rigid joint gave 17.3 mm. With the pisiform as measured it is 16.1 mm, 1.1 SD above the 11.7 mm (SD 4.2 mm) that ten wrists measured by tendon travel had ([Garland et al. 2018](../appendix/sources.md#garland2018); carpus round 7); with the pisiform on the row it was 0.4 SD above.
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

Two muscles tilt the hand towards the little finger, the movement called **ulnar deviation**. **Extensor carpi ulnaris** (ECU) crosses the back of the wrist, and **flexor carpi ulnaris** (FCU) its front, both on the side of the ulna. This side of the wrist is where the model disagrees most with measurement. This section sets out what is measured there, what the model gives, and what is planned. The numbers come from carpus rounds 4 to 7, joint rounds 19 and 20, hand round H2k, the laboratories' lane L1 and the research round R30a. R30a made no model run of its own; it quotes the model from earlier reports.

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

**What could hold the tendon in place, and what is planned.** R30a proposed two changes. Each rests on a measurement, though the rule that combines them was chosen by R30a. Carpus rounds 5 and 6 worked on the strength tests and on flexor carpi ulnaris instead, so neither change has been built or run. Both are **planned**.

- **The ulna's head glides in the radius's notch** by 2.2 to 4.4 mm as the forearm turns, lying towards the back of the hand in pronation ([Li et al. 2026](../appendix/sources.md#li2026druj); [Matsuki et al. 2010](../appendix/sources.md#matsuki2010), abstract; [Wijffels et al. 2016](../appendix/sources.md#wijffels2016), whose 0.25 of the notch's width R30a converts to about 4.4 mm). The muscle-line model turns the radius about an axis through the head's centre, with no glide. R30a **judges** that the glide, which runs mostly from palm to back, cannot close a 10 mm gap on its own, but a like-for-like model needs it.
- **A hold on the wrist's cartilage disc.** The lower part of the subsheath runs from the styloid to the ligament on the back of the radio-ulnar joint, which is part of the TFCC, the disc that turns with the radius ([Omokawa et al. 2021](../appendix/sources.md#omokawa2021), abstract). Cutting it lets the tendon slip out of its groove in pronation ([Inoue et al. 2025](../appendix/sources.md#inoue2025ecu), 8 cadaver arms, abstract). A hold there would follow the radius, not the ulna. Its place in millimetres is not published in any text read so far, so the hold's position would be a judgement.

The plan is then to re-run the rotation test, Garland's twelve levers and Lee's tendon positions.

### Flexor carpi ulnaris through the pisiform

**Its levers pooled.** R30a pooled the series measured by tendon excursion with the forearm neutral, each weighted by its number of specimens (**derived**). The model's values are carpus round 7's, with the pisiform as measured (carpus rounds 5 and 6, on the row, in brackets):

| Lever | Series pooled | Pooled | Model | Model, in SDs |
|---|---|---|---|---|
| Tilt, mean over the test's sweep (15° towards the thumb to 25° towards the little finger) | Garland 11.7 mm (10 arms); Loren 16.0 mm (5) | 13.15 mm (total SD 4.70) | 16.1 mm (13.3) | +0.63 (+0.03) |
| Tilt, at the neutral wrist | Loren 23.0 mm (5); [Brand 1993](../appendix/sources.md#brand1993), read from a figure in [Gonzalez et al. 1997](../appendix/sources.md#gonzalez1997), 16.5 mm (11) | 18.5 mm | 16.7 mm (13.9) | −1.33 against Loren alone (SD 4.7 mm, judged; −1.94) |
| Bend towards the palm, mean over 60° either way | Garland 11.3 mm (10); [Fridén et al. 2004](../appendix/sources.md#friden2004) 10.6 mm (10); Loren 14.0 mm (5) | 11.56 mm (total SD 2.51) | 12.5 mm (12.8, **derived** from the SD score) | +0.37 (+0.50) |

The **total SD** counts both the spread within each series and the spread between the series' means. Averaged over the sweep, the model's FCU lies within one SD of the pooled mean, and it bends the wrist with a lever 0.37 SD longer than pooled. FCU's bending lever also follows Loren's curve angle by angle: within 0.3 SD of it at the neutral wrist and at 20° of flexion (`fcu_flexion_lever_compared_with_loren_1996_and_the_pooled_measurements`, carpus round 6; passes).

**The shape of the curve.** An average can hide a curve of the wrong shape. Loren's series is the only one read so far that gives FCU's tilting lever at each wrist angle. In it the lever is largest with the hand tilted towards the thumb: its peak is 27.5 mm at 9° that way. It then falls through zero at 21.4° towards the little finger (**derived** from Loren's fitted curve, in which a term in the fifth power of the angle does the falling). No other series read shows the fall: [Horii et al. 1993](../appendix/sources.md#horii1993) (abstract) found FCU's lever "consistent" through the range. The model's lever is flatter. With the pisiform as measured it is 16.7 mm at the neutral wrist, where Loren's is 23.0, and 15.4 mm at 20° towards the little finger, where Loren's is 5.4: 2.12 SD above, past the comparison's two, so `fcu_deviation_lever_compared_with_loren_1996_in_the_neutral_forearm` fails (carpus round 7; it passed at +1.96 SD with the pisiform on the atlas's seat, which the measurement contradicts). It does not cross zero up to 40°. With the pisiform on the row it crossed zero at 27.3° and was −17.3 mm at 30°.

Carpus round 6 made the crossing a test of its own. Its window is where Loren's fitted curve lies within 2 SD of zero, 18.7° to 23.2° (**derived**). The model's old 27.3° lay outside it, and with no crossing at all the test still fails (`fcu_deviation_lever_changes_sign_where_loren_1996_measured`).

**The old crossing was an artefact.** An **artefact** here is a result that comes from how the model is built, not from the anatomy it stands for. FCU's last span runs from the pisiform's far end, its distal pole, to a point midway between the hook of the hamate and the base of the fifth metacarpal. While the pisiform rode on the row, that span was 10.0 mm long at the neutral wrist but only 1.0 mm at 28° of tilt towards the little finger. There the hand's end of the span passes the pisiform's pole, and the span swings round: its share of FCU's lever goes from +19.4 mm at 20° to −12.0 mm at 30° (carpus round 6, **measured** on the model).

Living wrists do not do that. The **Brown carpal database** holds CT of both wrists of 30 volunteers, 15 women and 15 men (21 to 28 years old for the 20 whose age is recorded), in many held positions, with every carpal bone outlined and tracked, the pisiform among them ([Akhbari et al. 2019](../appendix/sources.md#akhbari2019); [Moore et al. 2007](../appendix/sources.md#moore2007)). It is open under the MIT licence; the project keeps its copy locally and commits only the tables derived from it. In its 60 wrists the distance from the pisiform's pole to the hook stays within 2 mm of its neutral 13.8 mm (SD 3.5) over the whole range.

### The pisiform's own motion

**Measured.** In the Brown database the pisiform does not move as the row does (carpus round 6, **derived** from 438 positions within 70° of bend and 40° of tilt). The women's and the men's fits were averaged, so that the sexes count equally:

| Per degree of the wrist's | Pisiform: women / men / model | The row in the same data |
|---|---|---|
| Bend towards the palm → the bone's bend | 0.744 / 0.714 / **0.729** | 0.694 |
| Tilt towards the little finger → the bone's bend | −0.080 / −0.000 / **−0.040** | −0.625 |
| Bend towards the palm → the bone's tilt | 0.026 / 0.109 / **0.067** | 0.025 |
| Tilt towards the little finger → the bone's tilt | 0.211 / 0.366 / **0.289** | 0.309 |

In words: the pisiform bends almost three quarters as far as the hand, as the row does, but it hardly rolls back when the hand tilts towards the little finger, where the row rolls back six tenths of a degree per degree. The row fitted the same way lies beside the model's row from Andreassen's wrists (0.61 and −0.70), so the two datasets' conventions agree.

**A second study agrees.** Moojen and colleagues scanned 11 living wrists (7 men and 4 women, mean age 32) by CT in steps of 5° ([Moojen et al. 2001](../appendix/sources.md#moojen2001), read in full through the first author's thesis, [Moojen 2003](../appendix/sources.md#moojen2003thesis)). Their abstract says that the pisiform flexes when the hand tilts towards the thumb, but their tables and results text have it extend, so the tables are used. In 32 comparisons with those tables (`pisiform_turns_compared_with_moojen_2001_in_living_wrists`, a window of 2 SD):

- **riding on the row**, the committed rule, 6 comparisons fail, by up to 4.9 SD. Tilted 20° towards the thumb, the row bends forward and carries the pisiform 15.8° with it, where Moojen's pisiform extends 5.6°;
- **with the measured turns**, none fails; the largest is +1.54 SD.

**Adopted.** Carpus round 6 built the measured turns as an option, turning the pisiform about the centre of the radiocarpal joint (a **judged** choice of centre). The owner ruled on 29 November 2026 that a check which passes only because of a modelling fault is not a pass: when measured anatomy removes the fault, it is adopted after a confirming run, and the checks the fault had passed are reported as the failures they are. Carpus round 7 made the measured pisiform the default after a full run of every test. Moving it changed the tendon that the model sets for FCU from its path over the wrist's range (226.8 to 222.3 mm), and FCU also crosses the elbow, so a dozen of the model's own quoted numbers about the elbow moved slightly; they were measured again.

**What it changes** (carpus rounds 6 and 7):

| FCU's tilting lever, at a tilt towards the little finger of | 0° | 20° | 30° | 40° |
|---|---|---|---|---|
| Until carpus round 7: the pisiform on the row | 13.9 mm | 14.0 mm | −17.3 mm | −25.4 mm |
| The measured pisiform on the atlas's seat | 15.6 mm | 14.6 mm | 11.6 mm | 3.4 mm |
| The model: measured, on the Brown database's seat | 16.7 mm | 15.4 mm | 11.1 mm | 0.8 mm |
| [Loren et al. 1996](../appendix/sources.md#loren1996), neutral forearm | 23.0 mm | 5.4 mm | | |

- **FCU's lever no longer flips,** and it does not cross zero before 40°. The crossing test therefore still fails, now honestly: the measured pisiform shows that FCU's path alone does not make the lever collapse where Loren measured it.
- **The pisohamate span keeps its length better.** Against the Brown database in 12 bins of wrist posture (`the_pisohamate_span_keeps_its_length_as_in_the_brown_database`), 6 bins failed with the pisiform on the row and 4 fail with it as measured, on either seat. Every bin of bend passes. Tilted towards the little finger the span still shortens by 4 to 6 mm where the living span keeps its length. Re-seating the pisiform (below) did not change that, so the cause is the slide: in the living wrists the pisiform also slides on the triquetrum, 0.16 mm towards the little finger per degree of tilt that way, and no single centre of turning gives a slide.
- **FCU's sarcomeres at full wrist flexion** lie nearer the 2.41 µm measured during surgery in 12 patients ([Lieber et al. 2002](../appendix/sources.md#lieber2002)): 1.95 µm against 1.70 µm with the pisiform on the row. Both pass, within one SD.

**Its seat.** In the Brown database's 60 wrists, each scaled to the atlas triquetrum's size and the sexes weighted equally, the pisiform's centre lies 6.7 (SD 2.7) mm distal of the triquetrum's, 2.1 (1.5) mm towards the little finger and 8.3 (2.1) mm towards the palm (carpus round 7, **derived**; `tools/research/cr7/carpal_relations.py`). The atlas's pisiform, as the carpal seat placed it, lay 2.5 mm too far towards the forearm and 1.5 mm towards the thumb. Carpus round 7 moved it, its attitude kept (**judged**), by the least-squares fit to five measured relations: its centre from the triquetrum's along the three axes, and its gaps to the triquetrum and to the hamate. It moved 1.4 mm towards the hand and 1.9 mm towards the little finger, and every relation is now within 1.5 SD of the measured mean. The gaps are 0.86 mm to the triquetrum (measured 0.91, SD 0.28) and 4.78 mm to the hamate (5.31, SD 1.35). It still sits 3.2 mm higher above the triquetrum than measured (1.5 SD); moving it down would push it into the triquetrum, whose shape differs from the scanned ones'. The re-seat lengthens FCU's tilting lever by about 1 mm at every angle, which takes its lever at 20° past two SD of Loren's (above).

**The ligaments.** Beyond the pisiform, FCU's tendon goes on as the pisohamate and pisometacarpal ligaments. No source read gives either one's stiffness, slack length or length in millimetres; one unchecked excerpt gives the pisohamate ligament as 5.9 by 6.1 by 4.8 mm, and it is not used ([Rayan et al. 2005](../appendix/sources.md#rayan2005), abstract). Cutting them shows what they hold: the pisometacarpal ligament resists a pull of the pisiform towards the forearm, the pisohamate ligament a pull towards the little finger. Their attachments are fibrocartilage, as a tendon's are where it is loaded ([Adamczyk et al. 2008](../appendix/sources.md#adamczyk2008), abstract). The model takes them as one span of FCU's tendon, to a point midway between the hook and the metacarpal's base (**judged**).

**Could they go slack?** Carpus round 6 asked whether the ligaments slacken at full tilt, so that FCU pulls on the pisiform alone. Carpus round 7 built that as an option, with the ligaments' length set to the span at the neutral wrist (**judged**): shorter than that, the span carries nothing. With it, FCU's lever steps from 16.7 mm with the hand tilted 5° towards the thumb to 4.2 mm at the neutral wrist, and stays between 4.2 and 4.4 mm to 30° towards the little finger. The pull on the pisiform alone still tilts the hand that way, so the lever never crosses zero. The option is not adopted: the step is an artefact of one judged length, it fails more of Delp's checks than it passes, and in living wrists the span does not shorten, so the ligaments have no slack to take up. Loren's crossing is not reproduced by any mechanism the model has.

**Cutting the pisiform out** lets FCU's tendon draw back and raises the force FCU needs, in 9 cadaver wrists ([O'Keefe et al. 2013](../appendix/sources.md#okeefe2013), abstract). So the bone lengthens the muscle's lever.

### The strength tests, made like for like

**What Delp measured, re-read** (carpus round 5, from the paper's page images). Ten healthy men aged 23 to 33 pushed against a cast at their knuckles, fixed to a six-axis load cell, with the shoulder abducted 90° and the elbow bent 90° ([Delp et al. 1996](../appendix/sources.md#delp1996)). Their height and mass are not recorded.

- **Bending the wrist.** The forearm was "held in 90° of supination" from Delp's zero, the palm parallel to the ground. From palm down that is thumb up, the model's zero, so this posture was already like for like. The finger joints were held flexed by stiff rubber bands, and the men were told to use their finger muscles too.
- **Tilting the wrist.** The forearm was at Delp's zero, palm down, and the fingers were free. Moments were measured at three wrist angles only: neutral, and each man's limit either way, on average 29° towards the thumb and 35° towards the little finger. Delp's Table 1 gives each mean with the ten men's range and no standard deviation.

**A mean of peaks is not a mean curve.** Delp's often-quoted 12.2 N·m (SD 3.7) is the mean of each man's own greatest bending moment, wherever along the range it fell, and the men peaked anywhere from 0° to 70° of flexion. The curve made by averaging the ten men's moments angle by angle, an **ensemble average**, is lower: its greatest value is 11.1 N·m, at 40° of flexion. The model is one average man, so it is compared with the mean curve.

**Worked example: a spread from a confidence interval.** Delp's figure shows the mean curve with its 95 % confidence interval, the band in which the true mean lies with 95 % confidence. Read off the page image at 40°, the band runs from 8.49 to 13.73 N·m, so its half-width is 2.62 N·m. For ten men the half-width is $t \times \text{SD} / \sqrt{10}$, where $t = 2.262$ is the factor that gives 95 % confidence from ten people. So

$$\text{SD} = \frac{2.62 \times \sqrt{10}}{2.262} = \frac{2.62 \times 3.162}{2.262} = 3.66 \text{ N}\cdot\text{m}.$$

**The three tests** (built in carpus round 5; the model's values are those of 25 December 2026, when the thumb's short extensor was led in front of the wrist's bending axis, where it was measured ([the hand's sheaths](fingers.md)); before that elbow round E2 had moved extensor carpi radialis brevis's origin to the first point of its measured footprint; own-mesh stage 4b had put the wrist extensors' origins where they were measured on the humerus; hand round H2r's, which gave the finger flexors their measured wrist levers and operating length, in brackets). They replace the two checks that compared a thumb-up sweep with Delp's figures. The windows are unchanged: one SD for bending and for tilting towards the little finger, 1.5 SD towards the thumb.

| Test | Delp | Model | Verdict |
|---|---|---|---|
| Bending at 40°, thumb up (`wrist_flexion_moment_at_40_degrees_compared_with_the_ten_men_s_mean`) | 11.1 N·m (SD 3.66, derived) | 19.8 N·m, +2.38 SD (19.8, +2.37) | **fails** |
| The greatest tilt towards the little finger of the three angles, palm down (`wrist_deviation_strength_compared_with_delp_1996_in_its_posture`) | 9.5 N·m (SD 2.2) | 8.34 N·m, −0.53 SD (8.65, −0.38) | passes |
| The same at the neutral wrist | 9.1 N·m (SD 2.2, judged: the peak's) | 6.80 N·m, −1.05 SD (6.80, −1.05) | **fails** |
| The greatest tilt towards the thumb | 11 N·m (SD 2) | 10.46 N·m, −0.27 SD (10.50, −0.25) | passes |
| Every value of Table 1 inside the ten men's range (`wrist_deviation_moments_at_delp_1996_s_three_positions_lie_in_the_ten_men_s_ranges`) | six ranges | 2 of 6 inside | **fails** |

**The posture.** Palm down is the end of the model's pronation range, 76.9°, which is 13° short of a full 90° (**judged**). The wrist goes to 24° towards the thumb, the model's limit, where Delp's men averaged 29°.

**The bending curve.** Beside Delp's mean curve, the model's shape is wrong, not just its size (N·m; negative angles bend the wrist back):

| Wrist angle | −80° | −60° | −40° | −20° | 0° | 20° | 40° | 60° | 80° |
|---|---|---|---|---|---|---|---|---|---|
| Model | 5.8 (at −79°) | 12.3 | 18.5 | 18.7 | 21.0 | 22.1 | 19.8 | 15.4 | 11.2 |
| Model before own-mesh stage 4b | 5.8 (at −79°) | 12.2 | 18.4 | 18.4 | 20.7 | 21.9 | 19.8 | 15.7 | 11.8 |
| Model before hand round H2r | 5.5 (at −79°) | 11.9 | 18.4 | 19.0 | 18.7 | 17.9 | 17.0 | 14.0 | 11.3 |
| Delp, mean | 4.4 | 5.0 | 6.5 | 8.1 | 9.6 | 10.4 | 11.1 | 10.4 | 8.8 |

Until hand round H2r the model's flexors were strongest with the wrist bent back, where the men's were weakest. With the finger flexors' measured levers, larger bent toward the palm than bent back ([Holding a weight with the fingers](grasp.md)), the model's curve now peaks at 10° toward the palm (23.3 N·m), nearer the men's 40°, but it is higher everywhere toward the palm: 19.8 N·m at 40°, 2.38 SD above the men's mean, where it was 1.60 before hand round H2r. Own-mesh stage 4b moved the curve by at most 0.4 N·m. The shape moved toward the measurement and the size away from it; both are reported, and nothing was tuned. One thing is still not matched: Delp's rubber-banded fingers. The model's hand is one rigid body, with the fingers as the atlas draws them. Flexed fingers would shorten the long finger flexors by an amount no source gives for this posture, so this is the largest unlike element left in the bending test (**judged**). The staged hand, H2, with its finger joints, could hold the fingers as Delp's were.

**Table 1, and two passes that came from a fault.** Each of Table 1's six values against the ten men's range, with the pisiform on the row until carpus round 7 and as measured since (N·m):

| Position, muscles | Delp's mean (least to greatest) | On the row | Model | Inside? |
|---|---|---|---|---|
| Full tilt towards the thumb (24°), the muscles that tilt towards the little finger | 6.1 (2.0 to 11.9) | 2.32 | 4.31 | yes |
| Full tilt towards the thumb, the muscles that tilt towards it | 7.6 (4.4 to 10.4) | 10.57 | 10.46 | no |
| Neutral, towards the little finger | 9.1 (5.9 to 11.9) | 5.48 | 6.80 | yes |
| Neutral, towards the thumb | 11.0 (7.9 to 15.3) | 5.88 | 5.79 | no |
| Full tilt towards the little finger (35°), the muscles that tilt towards it | 2.8 (2.3 to 7.3) | 4.27, from the fault | 8.34 | no |
| Full tilt towards the little finger, the muscles that tilt towards the thumb | 6.9 (1.4 to 12.4) | 4.61, from the fault | −2.29 | no |

(The model's column is that of 25 December 2026, with the thumb's short extensor on its measured side of the axis; own-mesh stage 4b and elbow round E2 read 4.20, 10.58, 6.78, 5.80, 8.40 and −2.35; hand round H2r's read 4.02, 10.50, 6.80, 5.74, 8.65 and −2.56; hand round H2k's read 4.04, 10.48, 6.71, 5.83, 7.89 and −1.80, and with the thumb's metacarpal on the capitate, as in carpus round 7, 3.98, 10.54, 6.66, 5.88, 7.94 and −1.85. The finger flexors' new levers act about the flexion axis; their cam's cylinder stays on the radius, so that the proximal row's turn with tilting does not feed it, and the tilting moments moved by less than 0.8 N·m.)

On the row, the last two rows were inside their ranges only because FCU's lever had flipped by 30°: FCU then pulled with the muscles that tilt towards the thumb, adding to their moment and taking from the other side's. By the owner's rule they were not passes. With the measured pisiform FCU stays a muscle of the little-finger side, and the honest result shows:

- the greatest tilt towards the little finger rises to 7.89 N·m, −0.73 SD, and the neutral wrist's 6.71 N·m enters its range;
- but the two full-tilt rows leave theirs: 7.89 N·m against 2.3 to 7.3, and −1.80 N·m against 1.4 to 12.4. They are recorded as failures ([Where the model and the measurements disagree](../accuracy/disagreements.md)), and the test is not loosened.

So with the measured pisiform the model is strongest at full tilt towards the little finger, where Delp's men were weakest, "70 % less than at neutral". Its greatest moment comes within one SD only by being in the wrong place, a pass of the wrong shape (**judged**, carpus round 6). Slackening ligaments, tried above, do not supply the weakness at full tilt; no measured mechanism in the model does.

#### Try it: Delp's tests

This laboratory repeats Delp's two tests on the model. A **moment** is a turning effect: a force times its distance from the joint, in newton metres (N·m). Each test asks for the largest moment the muscles can hold with nothing moving, the wrist set at one angle. The muscles are driven as Delp's men drove theirs. Those that turn the wrist the tested way are at 0.96 of their full drive, the most a person reaches by will. The muscles on the other side work a little at the same time, as was measured or, where nothing was measured, judged. **Delp's test and the forearm's posture** picks the test, and the forearm turns to Delp's posture for it:

- **Bend and straighten, thumb up.** The wrist bends toward the palm (**flexion**, positive angles) or back (**extension**, negative). The plot sets the model beside the ten men's mean curve, with its 95 % interval at 40°.
- **Tilt sideways, palm down.** The wrist tilts toward the little finger (**ulnar deviation**, positive) or toward the thumb (**radial deviation**, negative). The plot sets the model beside Table 1's mean at each of the three angles Delp measured, with the weakest and the strongest of the ten men above and below it. The model's forearm turns only to 76.9°, 13° short of a full palm down, so it is put there.

Each test has its own slider, and the readouts give both tests at once; the test chosen comes first. The model is the committed one, with the pisiform turning as measured (carpus round 7) and the thumb's metacarpal seated on the trapezium (hand round H2k), so its numbers are those of the tables above.

<kenoma-lab name="wrist-strength"></kenoma-lab>

1. **The test at 40°.** The lab opens thumb up, with the wrist bent 40° toward the palm. The model holds 19.83 N·m; the men's mean there was 11.1 N·m, with a standard deviation (SD) of 3.66 N·m worked out from the interval (the worked example above). The model is 2.38 SD too strong (1.60 SD before hand round H2r gave the finger flexors their measured levers). The test allows 1 SD, so **it fails**.
2. **The shape.** Set the wrist to −40°, bent back. The model holds 18.54 N·m; the men's mean was 6.5 N·m. The readouts also give each curve's greatest value. The model's bending moment is greatest, 23.26 N·m, with the wrist bent 10° toward the palm. Each man's own greatest lay between 5.2 and 18.7 N·m, and came with the wrist bent toward the palm, from 0° to 70°. So the model's strongest bend is now in the men's range of angles but stronger than any of the ten men's. Until hand round H2r it was 19.17 N·m with the wrist bent back 41°, where the men were weakest. The straightening moment's greatest, 6.15 N·m at 10° bent back, lies inside the men's range of 3.4 to 9.4 N·m; that is printed, not tested. (It was 6.89 N·m at 15° before own-mesh stage 4b moved the wrist extensors' origins to where they were measured on the humerus, 6.77 N·m at 30° from stage 4b to elbow round E2, and 6.78 N·m at 17° until the thumb's short extensor, whose lever had been on the wrong side of the axis, stopped helping.)
3. **Tilt, palm down.** Choose the second test. With the wrist straight, the model holds 6.80 N·m toward the little finger and 5.79 N·m toward the thumb. The men's means were 9.1 and 11.0 N·m. Toward the little finger the model is inside the men's range, 5.9 to 11.9, though below their mean (the table above scores it −1.05 SD, a failure). Toward the thumb it is weaker than every one of the ten men, the weakest of whom held 7.9 N·m.
4. **Full tilt toward the thumb.** Set the tilt to −24°, the end of the model's range (the men averaged 29°). Toward the little finger the model holds 4.31 N·m, inside the men's range of 2.0 to 11.9. Toward the thumb it holds 10.46 N·m, just above the strongest man's 10.4: outside.
5. **Full tilt toward the little finger.** Set the tilt to 35°. The model holds 8.34 N·m toward the little finger, above the strongest man's 7.3, where the men were at their weakest. Toward the thumb it reads −2.29 N·m: negative, so even with the muscles on the thumb side pulling as hard as the test drives them, the wrist would be pulled further toward the little finger. The men held 1.4 to 12.4 N·m. Both are outside, and the readout counts 2 of Table 1's 6 values inside the ten men's ranges: the test, which asks for all six, **fails**. These are honest failures. Before carpus round 7 the two values here were inside their ranges only because FCU's lever had flipped (the fault described above), and a pass that comes from a fault does not count.
6. **The greatest of the three.** The readouts also compare the model's greatest moment of the three positions each way with the mean of each man's own greatest. Toward the little finger it is the 8.34 N·m at full tilt, 0.53 SD below the men's mean of 9.5 N·m: inside the 1 SD the test allows, so that check passes, but only by being in the wrong place, a pass of the wrong shape (**judged**). Toward the thumb it is 10.46 N·m, 0.27 SD below 11 N·m: inside the 1.5 SD allowed.
7. **Watch it sweep.** Press **Play**. The chosen test's angle sweeps across the model's range, and the drawing follows. The muscles drawn in one colour turn the wrist the tested way, those in the other colour the opposite way; the labels name the muscle with the longest lever on each side.

**What the laboratory leaves out.** Delp's men held their finger joints bent with rubber bands; the model's hand is one rigid body with the fingers as the atlas draws them. The model's shoulder hangs, where the men's was raised 90° to the side; no muscle that crosses the wrist crosses the shoulder, so this changes no moment. Delp did not record the men's height or mass, so the model is not scaled. The bone surfaces drawn are from BodyParts3D, © The Database Center for Life Science, licensed under CC Attribution 4.0 International ([licence](../appendix/sources.md#bodyparts3d-licence)).

### The wrist bones against CT, corrected

The seat described above was fitted to joint spaces read from CT. CT reads a narrow gap short, and joint round 19 corrected for that bias on the same CT surfaces. The correction and its sources are told in [Fitting bones to CT scans](../joints/fitting-to-ct.md). How it bears on the distal radio-ulnar joint is told in [The forearm turns](../joints/forearm-rotation.md).

**For the carpus** (joint round 19). Each pair of facing bones was read by its closest-surface gap, eighteen pairs in all, the distal radio-ulnar joint among them.

- **Against the scans as read,** 14 of the built model's 18 spaces lie inside the range of the three wrists. **Against the corrected range,** only 3 do.
- **Re-seating the carpus alone** against the corrected targets brings 10 of 18 inside. To do so the bones move by up to 4.5 mm (the pisiform), 3.2 mm (the trapezium) and 2.6 mm (the hamate).

**As tests** (joint round 20). The comparison windows are the scans' range, shifted by each joint's bias and widened by the bias's own uncertainty, combined in quadrature, as a square root of summed squares; nothing else widens them. On the model 4 of the 17 carpal spaces lie inside their windows (3 until carpus round 7: re-seating the pisiform brought the pisiform–hamate space, 4.78 mm, inside its window of 4.41 to 6.76 mm), and the distal radio-ulnar joint's space reads 0.02 mm against 1.10 to 1.42 mm. Both tests fail.

**The re-seated carpus is staged.** Built as the variant `carpus-ct-bias`, it puts 14 of 17 spaces inside; the scaphoid–capitate space and the lunate's two stay outside. Its distal row ends 0.5 to 0.6 mm beyond the three CT wrists' range, because the atlas's smaller bones cannot open every joint and still sit where the persons' larger bones sit. The rule for adopting it is that it must fail no like-for-like measured test that the committed model passes.

- **Carpus round 5** found one: on the re-seat FCU stays a muscle of the little-finger side past 30°, so at full tilt towards the little finger the wrist loses its moment towards the thumb, −1.25 N·m against the ten men's 1.4 to 12.4.
- **Carpus round 6** showed that the committed model passed that claim only through the artefact above, and judged both seats again with the measured pisiform. The re-seat then failed FCU's lever at 20° of tilt towards the little finger, +2.14 SD against Loren's 5.4 mm, which the committed seat with the measured pisiform passed at +1.96 SD. So it stayed staged.
- **Since carpus round 7** the committed model, with the pisiform seated where the Brown database puts it, fails that check too, at +2.12 SD. So the check no longer separates the two seats. No round has yet judged the re-seat again against the present model, and it stays staged until one does. Its variant reads the default's thumb seat carried onto its own trapezium (hand round H2l).
- Adopting it would also rebuild the tissue bodies and need the 2 kg tissue curl recorded again. Bending at 40° is further off on it (+1.67 SD against +1.35).

**The thumb's base on the trapezium.** The trapezium was re-posed by the carpal seat, while the thumb's first metacarpal moved with the capitate until hand round H2k. At the posture the atlas draws, 20 of the 93 corners of the metacarpal's base lie inside the seated trapezium, up to 3.37 mm deep; on the re-seated carpus, 34 corners, up to 3.92 mm (hand round H2i; carpus round 6). The staged hand's thumb has no contact between the two, so no test reads this, but the metacarpal should be seated on the trapezium where the carpal seat puts it ([The thumb](thumb.md)). **Carpus round 7 found the cause in the seat, not the thumb's posture.** The atlas already draws the base 1.07 mm into its trapezium (by the closest-surface rule), and the seat's re-posing of the trapezium, with the metacarpal left on the capitate, deepens that to 2.54 mm. In the Brown database's 60 wrists the trapeziometacarpal space is 0.57 mm (SD 0.25), and the base lies 5.5 mm further towards the thumb and 3.1 mm further towards the back of the hand than in the model (3.7 and 1.5 SD). Moving the thumb's bones 7.4 mm, their attitude kept, brings the space to 0.54 mm (**derived**). **Hand round H2k built it.** The first metacarpal and its two phalanges are now carried by the trapezium, the bone they articulate with, not by the capitate: their place is the trapezium's seat followed by their place on it (`carpus_seating_h2k.json`), so a re-seat of the trapezium moves them too. A new test holds the space and the base's place to the Brown database within 2 SD (`the_first_metacarpal_sits_on_the_trapezium_as_in_the_brown_database`): 0.54 mm, and the base within 0.6 SD on each axis. The four long thumb tendons follow their bones, so the wrist's numbers above moved by a few hundredths of a newton-metre; abductor pollicis longus, which ends on the metacarpal's base, now bends the wrist with 5.0 mm (Garland 6.8, SD 1.9; it had 7.4) and tilts it with 19.3 mm (23.6, SD 2.5; 22.2). Both stay within their test's window ([The thumb](thumb.md)).

## The wrist's ligaments, as bodies to look at

The simulation turns the first row by a measured rule and holds it with no ligament. The dissection view shows the ligaments themselves: 57 bodies laid on the wrist's bones where the model has them. They are **drawn, not simulated**, and carry no force.

- **18 longer bands** from the forearm to the wrist and across it, in front, behind and on both sides. In front the radioscaphocapitate and the two radiolunate ligaments come from the radius and the ulnolunate, ulnotriquetral and ulnocapitate from the ulna. Behind, the dorsal radiocarpal and the dorsal intercarpal ligaments make a V lying on its side, its point on the triquetral. The pisohamate and pisometacarpal are among them.
- **12 short bands** between neighbours of the same row. The scapholunate and the lunotriquetral have three parts each: back, front and a thin near one.
- **19 bands** at the bases of the four fingers' metacarpals, and **7** round the thumb's saddle joint ([Ladd et al. 2012](../appendix/sources.md#ladd2012), abstract).
- **1 triangular disc** beside the ulna's head, the TFCC. Its thick edges stand for the two radioulnar ligaments.

**How a band is laid.** Seen from the palm, or from the back, it runs straight from one bone to the other. Seen from the side it is a string pulled tight: it touches the bones that stand highest and spans the hollows between them.

**What was measured, and what was chosen.** Eight wrists give where four of the bands sit on the radius, as a share of its width ([Zumstein et al. 2013](../appendix/sources.md#zumstein2013), abstract). The scapholunate's sizes are from [Le et al. 2025](../appendix/sources.md#le2025sl) and the disc's from 34 discs ([Tiburzi et al. 2025](../appendix/sources.md#tiburzi2025)). Everything else about size, and every place on a wrist bone, is a choice made from descriptions. Four studies did map those places in three dimensions, and we have read only their abstracts, which do not print them.

| Reading | Measured | Drawn |
| --- | --- | --- |
| Scapholunate, back part: length, width | 5.5, 6.7 mm ([Le et al. 2025](../appendix/sources.md#le2025sl)) | 6.8, 6.2 mm |
| The same, front part | 5.5, 6.5 mm | 7.3, 5.3 mm |
| The same, near part | 1.1, 10.5 mm | **4.2**, 8.9 mm |
| Disc, from front to back | 18.4 mm ([Tiburzi et al. 2025](../appendix/sources.md#tiburzi2025)) | 17.0 mm |
| Disc, from the radius to its tip | 9.8 mm | 12.8 mm |
| Disc's thickness in its middle | 2.0 mm (the same, embalmed); 0.6 mm ([Yi et al. 2026](../appendix/sources.md#yi2026), fresh) | 2.0 mm |

The near part of the scapholunate is four times too long because the model's scaphoid and lunate, seated after CT, stand 1.8 to 3.0 mm apart there from bone to bone.

**A test: do they lengthen when living ones do?** Two studies took CT scans of six living wrists each and laid the ligaments' fibres over the bones ([Tan et al. 2014](../appendix/sources.md#tan2014); [Xu & Tang 2009](../appendix/sources.md#xu2009)). Their abstracts say which grow longer and which shorter, not by how much. Neither was used in the drawing. We moved the model's wrist the same way and measured each ligament as a set of strings over its bones.

| Ligament | Wrist bent back 75° | Tilted to the little finger 40° | Tilted to the thumb 20° |
| --- | --- | --- | --- |
| Radioscaphocapitate | longer; **26.0 → 32.2 mm** | longer; 26.0 → 25.6 mm, **wrong** | |
| Long radiolunate | longer; **17.0 → 21.3** | longer; **17.0 → 18.1** | |
| Ulnolunate | longer; **11.6 → 18.3** | | |
| Ulnocapitate | | | longer; **28.2 → 29.3** |
| Dorsal radiocarpal | shorter; **20.4 → 18.9** | | longer; **20.4 → 22.1** |
| Dorsal intercarpal, to the trapezoid | shorter; 31.8 → 34.8, **wrong** | longer; 31.8 → 30.9, **wrong** | |

The first word is what the living ones did, and the numbers are the model's. Seven of ten agree. Two of the three that do not are the band that ties the two rows together behind, so the fault may lie in how the model shares motion between the rows, or in where we chose to fix the band. We cannot yet tell which. The test is kept, and fails.

Some of the changes are also too large. A ligament cannot stretch from 11.6 to 18.3 mm; the ulnolunate would have to be slack in the straight wrist, or be fixed elsewhere.

## What this model leaves out

- **Eight bones.** The proximal row is one body; its three bones do not move against each other, although the scaphoid and lunate turn up to 16° relative to each other in life. The Brown database also gives the triquetrum's and the hamate's own turns (carpus round 6); the model does not use them yet.
- **The pisiform's slide.** It turns as measured and sits where the Brown database puts it. Its slide along the triquetrum, 0.16 mm towards the little finger per degree of tilt that way (measured, Brown), needs a third driven motion and is not built.
- **Ligaments that go slack.** The pisohamate and pisometacarpal ligaments are one inextensible span of FCU's tendon; their stiffness and slack length are not measured. A form that goes slack is built as an option and not adopted.
- **How the soft tissue shares the hand's move.** The tendons over the carpus follow the seated hand by a linear rule, a judgement.
- **Loads through the row.** The hand's joint force passes straight to the radius, not through the row's bones. Cartilage contact between the bones ([Cartilage in contact](../joints/contact.md)) and ligaments between them ([Ligaments between real bones](../joints/ligaments-3d.md)) would supply it.
- **A person's own wrist.** The coupling is the pooled fit of two wrists. The row's seat, the shortened ulna and the pisiform's seat were fitted on the atlas bones and hold only for them; on the mean bones built from nine donors' CT they wait to be fitted again (own-mesh stage 4a re-ran the joint fit there, staged; [Bones from CT scans](bone-shapes.md)).
- **Ligaments that hold the row.** The drawn ones carry no force. Two of them change length the wrong way in one or two positions.
- **ECU's course as the forearm turns.** The tendon is held at a point fixed to the ulna, the radius does not glide on the ulna's head in the muscle-line model, and nothing holds the tendon on the wrist's cartilage disc. The rotation test fails.
- **Delp's fingers.** The bending test's men had their fingers held flexed; the default hand has no finger joints.
- **The wrist bones' seat corrected for CT's bias.** Only 4 of 17 carpal spaces are inside the corrected windows. The re-seat is staged.
- **The other metacarpals on the distal row.** The thumb's metacarpal is seated on the trapezium (hand round H2k); the other four still move with the capitate, and the seat file records overlaps of up to 1 mm at their joints with the hamate (the fifth: 0.96 mm). The variants `carpus-ct-bias` and `pisiform-atlas-seat` carry the default's thumb seat onto their own trapezia (hand round H2l), so their thumbs sit 0.54 mm from the trapezium as the default's does.

## Summary

- The wrist's carpal bones sit in two rows. The distal row moves with the palm; the proximal row, which no muscle moves, turns by part of the hand's turn.
- Four-dimensional CT of living wrists gives coupling coefficients: in the model the proximal row bends 0.61 of the hand's bend, rolls back 0.70° per degree of tilt toward the little finger, and tilts 0.32 of it.
- The row is driven by the hand's coordinates and adds no coordinate and no mass. The hand hangs from it, two joints in series, and flexor carpi ulnaris runs through the pisiform, its own body.
- Measured against the same data, the atlas's carpus and hand sat several millimetres off. Seated together with a shortened ulna by one weighted fit, the hand moved 4.77 mm, and 15 of 17 joint spaces fall inside the measured range.
- On the little-finger side, ECU sits in its measured groove, and its tilting lever lies inside the measured range. As the forearm turns, though, it falls where measurements rise, because the point that holds it turns with the ulna. That test fails.
- FCU's levers, pooled over three series, are near the model's on average. Its curve does not fall through zero as Loren's does; the crossing at 27° it had until carpus round 7 was an artefact of the pisiform riding on the row.
- In 60 living wrists the pisiform bends with the hand but hardly rolls back with the row, and Moojen's 11 wrists agree. Since carpus round 7 the model's pisiform turns as they measured and sits where they put it. Two of Delp's checks that passed only through the artefact now fail, as they should, and FCU's lever at 20° of tilt is 2.1 SD above Loren's.
- Delp's tests are now like for like: his mean curve, not the mean of his men's peaks, and his palm-down posture at his three wrist angles. Bending at 40° (+2.37 SD since hand round H2r, +1.60 before), the neutral wrist's tilt towards the little finger (−1.05 SD) and Table 1's ranges fail; the greatest tilts both ways pass.
- Corrected for CT's bias, the wrist's joint spaces ask for the carpus to open about 1 mm at every narrow joint. The re-seat that does so fits 14 of 17 spaces. It was kept staged by a measured check of FCU's lever that the committed model now fails as well, and it has not been judged again since.
- The thumb's metacarpal is carried by the trapezium, not the capitate, and sits on it where the Brown database's 60 wrists put it: 0.54 mm away, where it had lain 2.5 mm inside.

**Next:** [Holding a weight with the fingers](grasp.md) gives the fingers a joint of their own.
