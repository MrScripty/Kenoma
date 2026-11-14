# Stage 3: the whole arm in one dimension

**The question.** Can an arm be modelled from the shapes of one person's bones and muscles, with no number moved by hand to make it behave, and how close does such a model come to measured arms?

The arms of stages 1 and 2 were outlines: a hinge, a forearm, and muscles whose attachment points were chosen to give sensible leverage. A simulator of a body cannot be made that way, because every chosen number is a place where the result can be steered towards the answer that is wanted. This chapter builds the arm from one source of anatomy by fixed rules, puts on it the muscle and tendon models of this part of the book, and sets the result beside published measurements of leverage, fibre travel and strength.

By the end you will be able to say where each number in the arm model comes from, read any muscle's length and leverage from it in any pose, and judge from the comparisons what the model can be trusted for.

## One person's anatomy

An **anatomy atlas** is a set of labelled three-dimensional shapes of the parts of a body. The arm is built on the atlas BodyParts3D, which describes one adult man. It was made from magnetic resonance images of a male volunteer, taken as slices 2 mm apart; medical illustrators then supplied missing details and sharpened blurred outlines, working from textbooks and other atlases ([Mitsuhashi et al. 2009, Construction process of BodyParts3D](../appendix/sources.md#bodyparts3d-2009)). It is therefore one man's anatomy, tidied by hand.

The atlas may be copied, changed and passed on under the Creative Commons Attribution 4.0 licence, with the credit "BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International" ([licence of the database](../appendix/sources.md#bodyparts3d-licence)).

For the arm, the atlas supplies the surface of every bone from the shoulder blade to the fingertips and the surface of every muscle used here. It leaves a good deal out:

- **The person.** The publication gives no age, stature or body mass. Stature measured on the atlas itself is 1.72 m. The body model on which the atlas was built is listed with a height of 172.8 cm and a mass of 65.0 kg ([NICT voxel models, comparison of average and model physique](../appendix/sources.md#nict-voxel-models)), and 65 kg is the body mass used.
- **Everything inside a muscle.** There are no fibre directions, no fibre lengths and no forces.
- **Tendons as parts of their own.** A tendon appears only as the thin end of its muscle's surface.
- **Ligaments, joint cartilage and joint capsules.** None is drawn.
- **Mass.** A surface has a shape and no weight.
- **Movement.** The body is shown in one pose, with the arm beside the trunk and a little away from it, the elbow slightly bent and the palm facing forward.

Each gap is filled from somewhere else, and the rest of this chapter says from where.

## Seven joint coordinates

The model has five rigid parts: the shoulder blade and collar bone, which are fixed in space; the humerus; the ulna; the radius; and the hand. Four joints connect them, with seven [joint coordinates](../skeleton/joints.md) between them. Anatomy has its own words for the directions of joint motion, and the coordinates are named with them: **flexion** bends a joint and **extension** straightens it; **abduction** carries a limb sideways, away from the body; **pronation** turns the forearm so that the palm faces down, and **supination** turns it so that the palm faces up.

| Joint coordinate | What moves, and about what | Range |
|---|---|---|
| Shoulder flexion | The humerus is raised forward, about an axis through the centre of its head that points to the person's right | −66° to 169° |
| Shoulder abduction | The humerus is raised sideways, about a front-to-back axis through the same centre, carried round by the first turn | 0° to 180° |
| Shoulder rotation | The humerus turns inward about its own long axis | −92° to 58° |
| Elbow flexion | The ulna, and the radius and hand with it, turns about the line through the centres of the two rounded surfaces at the lower end of the humerus | −1° to 145° |
| Forearm pronation | The radius, and the hand with it, turns about the line from the centre of the head of the ulna at the wrist to the centre of the head of the radius at the elbow | −85° to 77° |
| Wrist flexion | The hand bends toward the palm, about an axis across the wrist through the head of the central wrist bone | −79° to 87° |
| Wrist deviation | The hand tilts toward the little finger, about an axis through the same point, at right angles to the last one and to the length of the hand | −19° to 28° |

With every coordinate at zero the arm hangs straight down with the thumb forward.

**Centres and axes come from the bone surfaces.** The shoulder's centre is the centre of the sphere that best fits the head of the humerus; the fitted sphere has a radius of 22.9 mm. The elbow's axis runs through the centres of the two surfaces the forearm bones turn on, and the elbow's centre is midway between them. That axis is not square to the forearm: it makes 89.1° with the long axis of the humerus and 79.2° with the forearm, so a straightened forearm slants outward from the line of the upper arm, as real ones do. The slant follows from where the bone surfaces are.

**The joints themselves are ideal.** The shoulder is a ball and socket and the elbow and the forearm joint are hinges, as in the standard description of the arm's joints ([Wu et al. 2005, section 3.1](../appendix/sources.md#wu-isb-upper-limb-2005)). The same source notes that the real axes do not coincide exactly with these ideal ones ([Wu et al. 2005, section 3.4](../appendix/sources.md#wu-isb-upper-limb-2005)).

**Ranges come from measurements of people.** The limits in the table are ranges through which an examiner could move the joints of healthy young men, read from a protractor laid along the limb: shoulder flexion, elbow flexion and forearm turning in 114 men aged 20 to 44 ([CDC joint range of motion study, reference values](../appendix/sources.md#cdc-normal-rom)); shoulder extension, abduction and rotation and wrist flexion in 42 men aged 20 to 29 ([Moromizato et al. 2016, Table 1](../appendix/sources.md#moromizato2016)). The wrist's sideways tilt is the range that 120 adults reached by their own effort ([Chung et al. 1986, abstract](../appendix/sources.md#chung1986)). These ranges set the limits of the sliders in the laboratory below.

**The pose of the atlas is one point in this space.** A model's geometry has to be written down in some pose, called its **reference pose**; here it is the pose of the atlas. Expressed in the seven coordinates, the atlas arm is abducted 11.0°, its elbow is flexed 11.9° and its forearm is supinated 77.4°. Setting the coordinates to those values puts every bone back exactly where the atlas has it.

**Masses come from proportions of body mass.** The upper arm is 2.71 % of body mass, the forearm 1.62 % and the hand 0.61 % ([de Leva 1996, Table 4](../appendix/sources.md#deleva1996)), which for 65 kg is 1.76 kg, 1.05 kg and 0.40 kg. [Scaling a skeleton to a person](../skeleton/scaling.md) explains the method and how far to trust it.

## A muscle's path, measured

[Leverage: moment arms and wrapping paths](moment-arms.md) showed that a muscle's leverage follows from its path alone: the points it is fixed to, and the surface it bends round. In stages 1 and 2 those were chosen. Here each one is measured on the muscle's own surface in the atlas, by three rules that are the same for every muscle.

The model has nine muscles, and all of them cross the elbow. Six pass in front of it and bend it. Three of those lie in the upper arm: the long and short heads of biceps, which start on the shoulder blade, and brachialis beneath them, which starts on the humerus. The other three start on the humerus just above the elbow and run down the forearm: brachioradialis to the wrist end of the radius, pronator teres to the middle of the radius, and extensor carpi radialis longus to the hand. Three pass behind the elbow and straighten it: the long, lateral and medial heads of triceps.

**Where the muscle is fixed.** An **attachment area** is the part of a muscle's surface that lies on the bone it attaches to; in the atlas, that is every part of the surface within 2 mm of the bone. Where a muscle grows straight out of a bone over a broad patch, the path starts at the centre of the whole patch. Where it ends in a tendon, the path ends at the centre of the last 15 mm of the patch, the tendon's far end. Brachialis lies on 63.9 cm² of the humerus and on 6.7 cm² of the ulna. The long head of biceps touches the shoulder blade over 1.2 cm² and the radius over 1.4 cm².

**Where the muscle runs.** The **centreline** of a muscle is the line through the middle of its surface from one end to the other. It is found by cutting the surface into bands 10 mm wide, each band holding the points at one distance from the origin measured along the surface, and joining the centres of the bands.

**How far from the joint it passes.** A muscle that crosses the elbow gets a wrapping surface there: a cylinder about the elbow's axis, in front for a muscle that bends the elbow and behind for one that straightens it. Its radius is the largest that does not touch the centreline in the pose of the atlas, less 2 %. So the path clears the joint by the distance at which the muscle itself passes it. The radii come out between 4.9 mm, for extensor carpi radialis longus, which lies close to the bone, and 21.8 mm, for the long head of triceps.

Every coordinate of every path comes out of these three rules and stays where the rules put it. What is stated for each muscle is anatomy that any textbook gives: which two bones it joins, whether it ends in a tendon, and whether it passes in front of the elbow or behind it. That is the point of the exercise. A path can be made to reproduce any measured leverage curve by moving its points, and a model adjusted in that way agrees with the measurement it was adjusted to and says nothing new. When a path made by rule disagrees with measurement, the disagreement is information: about the rule, about the atlas, or about how much people differ.

One muscle borrows from another. The atlas surface of the short head of biceps stops where it joins the long head, so the short head uses the long head's attachment on the radius and its wrapping radius.

## Fibres and tendon

The muscle model of this part of the book needs four numbers for each muscle: the [maximum isometric force](force-length.md), the [optimal fibre length](force-length.md), the [pennation angle](pennation.md) and the [slack length of the tendon](tendon.md). All four have to come from outside the atlas's shapes or be worked out from them.

**Optimal fibre length and pennation angle** are copied from the table of a published model of the arm, which took them from published studies of dissected arms ([Holzbaur et al. 2005, Table 1 and its footnotes](../appendix/sources.md#holzbaur2005)). They are other people's fibres on this man's bones.

**Maximum isometric force** is worked out from this man's own muscles, in two steps. [The fibre as a force generator](hill-model.md) gave the rule: force is specific tension times physiological cross-sectional area, and that area is the muscle's volume divided by its optimal fibre length. The volume is the volume enclosed by the muscle's surface in the atlas. The specific tension is one value for every muscle, 50.8 N/cm², the value that best turned the muscle volumes of five young men, measured by magnetic resonance imaging, into the joint strengths measured in the same men ([Saul et al. 2015, Methods 2.1.3](../appendix/sources.md#saul2015)):

$$ F_0 = 50.8\ \text{N/cm}^2 \times \frac{V}{l_0} $$

In words: **a muscle's maximum isometric force is its volume divided by its optimal fibre length, multiplied by the same specific tension for every muscle.** $V$ is the muscle's volume in cm³ and $l_0$ its optimal fibre length in cm.

**Tendon slack length** cannot be measured on the atlas, which does not show where muscle ends and tendon begins. It is fixed instead by stating how long the fibres are in one pose. The path length in that pose is known, the fibres take up their stated length along it, and the tendon is what remains. Where the statement comes from differs from muscle to muscle, and the three cases deserve three different degrees of trust.

- A **measured value** was observed in people. In eight patients, during surgery, the sarcomeres of brachioradialis were 3.90 µm long with the elbow fully extended and the forearm midway between palm up and palm down ([Lieber et al. 2005, abstract](../appendix/sources.md#lieber2005br)). Divided by an optimal sarcomere length of 2.80 µm ([Lieber et al. 1994, abstract](../appendix/sources.md#lieber1994)), that puts the fibres at 1.39 times their optimal length in that pose.
- An **assumed value** is taken from a published study that assumed it and did not measure it. For triceps, a study of the elbow muscles assumed sarcomeres 2.1 µm long in the long and lateral heads at 10° of elbow flexion, with an optimal length of 2.8 µm ([Murray et al. 2000, Methods, pp. 944 and 946](../appendix/sources.md#murray2000)): 0.75 times optimal. The model uses that for all three heads.
- A **calibrated value** is set so that the model reproduces a named measurement. The same study assumed 2.9 µm for the muscles that bend the elbow, which is 1.04 times optimal. With that value the greatest bending torque of the model, at its own size, fell more than two standard deviations below the mean measured in 30 men at 110°. So one number, used for both heads of biceps, brachialis and the two forearm muscles that have no measurement of their own, was set to 1.15, the value at which that torque stays within two standard deviations of the measured mean at all five measured angles ([Frey-Law et al. 2012, Table 4](../appendix/sources.md#freylaw2012)).

A calibrated value has used up the measurement it was set against. The bending strength of this model cannot be offered as evidence that the model is right, because one of its inputs was chosen to make it so. The comparisons of leverage, of fibre travel and of straightening strength below owe nothing to that choice.

## One dimension

The arm now moves in three dimensions, but each muscle is still the model of stage 2: one line with one length, one force along it, and one tendon in series with one bundle of fibres. Everything a muscle does is a number along that line. That is what "one dimension" means in the title of this part.

## A worked example

How hard can the long head of biceps bend the elbow when the elbow is at 90°, the upper arm hangs, and the thumb points forward? Hold the tendon at its slack length, as in the [rigid-tendon simplification](tendon.md), make the muscle fully active, and keep it still.

| Quantity | Calculation | Result |
|---|---|---|
| Path length in this pose | read from the model | 295.6 mm |
| Tendon slack length | from the model file | 203.7 mm |
| Fibre length | $295.6 - 203.7$ | 91.9 mm |
| Normalised fibre length | $91.9 \div 116.0$ | $\widetilde l = 0.792$ |
| Length factor | from the curve of [How a fibre makes force: length](force-length.md) | $f_l = 0.828$ |
| Passive factor | from the curve | $f_p = 0.005$ |
| Force | $624.3 \times (0.828 + 0.005)$ | 520 N |
| Moment arm about the elbow | read from the model | 45.3 mm |
| Torque about the elbow | $520 \times 0.0453$ | 23.5 N·m |

The fibres are shorter than their optimal length, so the muscle gives 83 % of its maximum isometric force of 624.3 N. This muscle's fibres lie along its tendon, so no pennation angle enters.

## Try it: the arm in any pose

The laboratory shows the bones of the atlas, moved by the seven coordinates, and every muscle of the model along its path. One muscle is picked out, and its numbers are read out.

<kenoma-lab name="whole-arm"></kenoma-lab>

1. **Check the worked example.** With the default settings the long head of biceps reads a path length of 295.6 mm, a tendon slack length of 203.7 mm, a fibre length of 0.792 times optimal, a force of 519.8 N when fully active and a torque of 23.53 N·m about the elbow, on a moment arm of 45.26 mm.
2. **Predict, then check.** Straighten the elbow to 30°. The path lengthens, so the fibres lengthen: will the muscle bend the elbow harder or less hard? The fibres are now at 1.102 times optimal and give 616.0 N, more than before. The moment arm has fallen to 18.61 mm, so the torque is 11.46 N·m, less than half. Leverage matters more than fibre length here.
3. **Find the wrapping surface.** The plot is flat at 15.4 mm below about 25°. There the path lies on its wrapping cylinder, drawn as a wire outline at the elbow, and the moment arm is all but the cylinder's radius of 15.5 mm. Above 25° the path lifts off and runs straight.
4. **Turn the palm up.** Put the elbow back to 90° and set the forearm to −75°. Biceps attaches to the radius, and the radius has turned: the path shortens to 286.2 mm and the moment arm rises to 47.98 mm.
5. **A muscle of two joints.** Set the forearm to 0° again and raise the shoulder forward to 60°. The elbow has not moved, yet the path is 290.3 mm and the fibres are at 0.746 times optimal, because this muscle starts on the shoulder blade. Its moment arm about shoulder flexion reads 11.31 mm.
6. **A muscle on the other side.** Return the shoulder to 0° and choose triceps long. Its moment arm about the elbow is negative, −21.79 mm: it straightens the elbow. The curve is almost flat, because the path lies on its cylinder at every angle.
7. **Read the measurements.** For a muscle that has been measured, the plot marks the mean of the largest moment arm found in a group of arms from donors, and the four corners of the range of its size and of the angle at which it occurred. Choose brachioradialis: the model's curve peaks at 52.0 mm, below every corner.

## Check against measurement: leverage

Murray and co-authors measured the elbow moment arms of six muscles in ten arms from donors, with the forearm midway between palm up and palm down, and report the largest moment arm of each muscle between 20° and 120°, the angle at which it occurred, and the range of both across the arms ([Murray et al. 2002, Table 3](../appendix/sources.md#murray2002)). The study treats the heads of biceps and of triceps as one muscle each. The model's values are for the same range of angles and the same forearm position, with every other coordinate at zero.

| Muscle | Model: largest, at angle | Measured: mean (smallest to largest) | Measured: angle of the largest |
|---|---|---|---|
| Biceps, long head | 46.2 mm at 102° | 47 mm (42 to 54) | 80° to 93° |
| Biceps, short head | 46.2 mm at 96° | 47 mm (42 to 54) | 80° to 93° |
| Brachialis | 28.2 mm at 109° | 26 mm (21 to 30) | 76° to 102° |
| Extensor carpi radialis longus | 30.9 mm at 109° | 32 mm (26 to 45) | 99° to 115° |
| Triceps, long head | −21.8 mm | −23 mm (−18 to −28) | 31° to 62° |
| Triceps, lateral head | −21.2 mm | −23 mm (−18 to −28) | 31° to 62° |
| Triceps, medial head | −18.1 mm | −23 mm (−18 to −28) | 31° to 62° |
| Brachioradialis | 52.0 mm at 99° | 77 mm (70 to 90) | 100° to 118° |
| Pronator teres | 10.5 mm at 55° | 17 mm (13 to 20) | 94° to 113° |

**Seven of the nine are inside the range of the measured arms in size.** Their timing is less good. Both heads of biceps and brachialis reach their largest moment arm later than any measured arm did, by 9°, 3° and 7°. The three heads of triceps lie on their cylinders throughout, so their moment arms are nearly constant and have no peak to compare.

**Two are outside it, both too small.** Brachioradialis reaches 52.0 mm where the smallest measured arm reached 70 mm, and pronator teres reaches 10.5 mm against 13 mm. The reason can be read off the atlas. The same study found that the largest moment arm of a muscle is set by the shorter of the two distances from the elbow's axis to its attachments: largest moment arm = 0.957 × shorter distance + 0.16 cm ([Murray et al. 2002, Results and Fig. 2](../appendix/sources.md#murray2002)). In the atlas, brachioradialis attaches 53.1 mm from the axis at its nearer end and pronator teres 10.7 mm. The measured rule then predicts 52.4 mm and 11.8 mm, and the model gives 52.0 mm and 10.5 mm. The paths obey the measured law. What differs is where the atlas puts the attachments. By the same rule, the smallest measured moment arm of brachioradialis, 70 mm, goes with an attachment about 71 mm from the axis, and the atlas has 53.1 mm. Whether that is this one man's anatomy or the hand of an illustrator cannot be told from the atlas. The attachments are left where the atlas has them.

### Fibre travel

The same group reported how far the fibre bundles of four of these muscles change in length as the elbow moves through 100° (90° for triceps), as a fraction of their optimal length ([Murray et al. 2000, Results, p. 949](../appendix/sources.md#murray2000)). The **fibre excursion** of a muscle is this change of fibre length over a stated range of joint motion. In the model, with the tendon held at slack length, it is the change in path length divided by the optimal fibre length.

| Muscle | Model, 20° to 120° | Measured |
|---|---|---|
| Biceps, long head | 54 % | 56 % |
| Biceps, short head | 50 % | 48 % |
| Triceps, long head (20° to 110°) | 26 % | 28 % |
| Brachioradialis | 42 % | 55 % |

Three agree to within 2 % of optimal length. Brachioradialis travels less than measured, for the reason already given: a smaller moment arm means less change of length for the same turn of the joint.

## How strong is the model?

The strength of a joint at one angle is the greatest torque its muscles can hold there. In the model it is found as a person's is, with nothing moving: the muscles that turn the elbow one way are made fully active, the muscles that turn it the other way are left at rest, each tendon stretches until it [balances its fibres](fibre-tendon-balance.md), and each muscle's tension is multiplied by its moment arm. The resting muscles are not quite idle. Where they are stretched they pull passively against the active ones, and that is taken off.

Frey-Law and co-authors measured this in 30 men, seated, with the upper arm raised forward about 25° and the palm up, at elbow angles of 15°, 40°, 65°, 90° and 110°, and took off the torque that gravity alone put on the measuring arm ([Frey-Law et al. 2012, Tables 4 and 5](../appendix/sources.md#freylaw2012)). Those men were larger than the man of the atlas: on average 1.801 m tall and 81.5 kg ([Frey-Law et al. 2012, Table 1](../appendix/sources.md#freylaw2012)), against 1.72 m and 65 kg. A larger person is expected to be stronger, so before the model is compared with them it is made their size.

**Proportional scaling** changes a model to another person's size by multiplying every length by one number and every mass by another, as [Scaling a skeleton to a person](../skeleton/scaling.md) did for the bones. For this comparison:

| Quantity | Rule | Factor |
|---|---|---|
| Every length: bones, muscle paths, wrapping radii, fibre and tendon lengths | stature ratio, $1.801 \div 1.72$ | 1.047 |
| Every mass, and every muscle's volume | body mass ratio, $81.5 \div 65$ | 1.254 |
| Maximum isometric force, which is volume over fibre length | $1.254 \div 1.047$ | 1.197 |
| Moment arm | a length | 1.047 |
| Joint torque, force times moment arm | $1.197 \times 1.047$ | 1.254 |

Fibres and paths grow together, so every muscle works at the same normalised fibre length at the same joint angle as before. The result is simple: **scaled in proportion, a joint's strength grows with body mass and does not depend on stature.**

The rule for muscle is an assumption, and a weak one. Among ten adults, each muscle kept a nearly constant share of the arm's total muscle volume. But in the five men among them, height accounted for 77 % of the differences in that total and body weight for only 40 % ([Holzbaur et al. 2007, Results, p. 745 and Discussion, p. 748](../appendix/sources.md#holzbaur2007vol)).

## Try it: strength at each angle

The laboratory holds the arm in the measured posture and shows the greatest bending and straightening torque, what each active muscle supplies, and the measured means with one standard deviation (SD) either side. The sliders start at the size of the measured men.

<kenoma-lab name="elbow-strength"></kenoma-lab>

1. **Read the comparison at 90°.** The model at the measured men's size bends with 87.96 N·m, where the men's mean was 60.3 N·m with a standard deviation of 12.6 N·m: the model is 2.20 standard deviations above the mean. It straightens with 49.90 N·m against 50.7 N·m, 0.07 standard deviations below.
2. **Predict, then check.** Set the body mass to 65 kg and the stature to 1.72 m, the model's own size. By what factor does the bending torque fall? By $65 \div 81.5 = 0.798$, to 70.15 N·m, and the two model curves in each plot become one.
3. **Stature alone.** Now move only the stature slider. The small figure of the arm grows and shrinks, and no torque changes.
4. **Who supplies the torque?** Return to 81.5 kg and set the elbow to 15°. The long head of biceps supplies 28 % of the bending torque, brachialis 27 % and the short head of biceps 23 %. At 110° brachialis supplies 43 % and brachioradialis 29 %, and the two heads of biceps have fallen into the smaller muscles at the foot of the list: their fibres are by then too short to give much force.
5. **Let it run.** Press **Play**. The elbow sweeps through the measured range and the bars follow.

### Check against measurement: strength

All torques are in N·m. The last column of each table is the difference between the model at the measured men's size and their mean, in standard deviations of the men.

| Bending, elbow angle | Model, own size | Model at 1.801 m, 81.5 kg | Measured mean (SD) | Difference |
|---|---|---|---|---|
| 15° | 40.4 | 50.6 | 56.4 (13.5) | −0.43 SD |
| 40° | 62.1 | 77.9 | 62.9 (14.8) | +1.01 SD |
| 65° | 80.0 | 100.3 | 63.0 (12.9) | +2.89 SD |
| 90° | 70.2 | 88.0 | 60.3 (12.6) | +2.20 SD |
| 110° | 47.5 | 59.5 | 56.4 (14.0) | +0.22 SD |

| Straightening, elbow angle | Model, own size | Model at 1.801 m, 81.5 kg | Measured mean (SD) | Difference |
|---|---|---|---|---|
| 15° | 30.0 | 37.6 | 40.2 (11.3) | −0.23 SD |
| 40° | 32.9 | 41.2 | 50.5 (14.7) | −0.63 SD |
| 65° | 36.4 | 45.7 | 52.8 (13.6) | −0.52 SD |
| 90° | 39.8 | 49.9 | 50.7 (11.6) | −0.07 SD |
| 110° | 41.1 | 51.5 | 45.4 (10.8) | +0.57 SD |

**Bending.** At the measured men's size the model is within about one standard deviation of the mean at the two ends of the range and at 40°, and too strong in the middle: 2.89 standard deviations above the mean at 65° and 2.20 above at 90°. Its curve is also more sharply peaked than the measured one. The men's mean changes by 12 % across the range; the model's changes by a factor of two. Bending is also the direction in which one input was calibrated, so even where it agrees the agreement was partly arranged.

**Straightening.** Every input to this direction is measured, assumed or worked out from the atlas. At its own size the model is 0.4 to 1.2 standard deviations below the men's mean at every angle; at their size it is within 0.63 standard deviations at every angle. Its shape is wrong in a different way. The measured torque is greatest at 65° and falls on both sides, while the model's rises steadily to 110°, because the moment arms of its three triceps paths hardly change while their fibres lengthen to about their optimal length.

## Moving a weight

The last test is of the whole model working together: bones with mass, muscles with paths, fibres, tendons and activation, and the controller of [Many muscles, one joint](load-sharing.md), which turns a target motion into excitations by computed muscle control ([Thelen et al. 2003, section 2.2](../appendix/sources.md#thelen-cmc-2003)). Every joint but the elbow is held where the atlas has it, with the upper arm hanging and the palm forward. A weight is fixed in the hand. The target is the minimum-jerk move from one elbow angle to another ([Flash and Hogan 1985, p. 1689](../appendix/sources.md#flash-hogan-1985)), followed by half a second of holding still. Nothing moves the arm except the tension of its muscles.

**Worked example.** A 2 kg weight is raised by bending the elbow from 20° to 110° in 1 s. The model's grip point rises 0.3826 m.

| Quantity | Calculation | Result |
|---|---|---|
| Energy of height gained by the weight | $2 \times 9.807 \times 0.3826$ | 7.50 J |
| Energy of height gained by the forearm and hand | from the model | 3.04 J |
| Energy of height gained in all | $7.50 + 3.04$ | 10.54 J |

The active fibres must supply that energy, less whatever is given back by tissue that was stretched at the start and is slack at the end, plus whatever the damping at the joint removes.

## Try it: raising a weight

<kenoma-lab name="weight-curl"></kenoma-lab>

1. **Check the worked example.** Press **Play** and let the run finish. The weight has risen 0.383 m. The elbow ends at 110.0° and was never more than 0.17° from its target. The energy gained as height reads 10.54 J.
2. **Read the energy account.** The active fibres did 8.73 J of work, less than the 10.54 J of height gained. The difference is in the line for stretch, −2.51 J. At 20° the fibres of the muscles that bend the elbow are stretched past their optimal length and hold energy as stretched springs do; as the elbow bends they shorten and hand that energy to the lift. The arm and weight gained 8.03 J in all, the joint took 0.71 J, and the line "Work − energy gained − energy lost" reads zero.
3. **Read the activations.** The four most active muscles are named beside the arm, and their lines thicken as they work. Holding the weight at 20° takes activations of about 0.03, because the stretched fibres carry much of it passively. During the lift brachialis reaches 0.19 and the long head of biceps 0.14. Holding at 110° takes 0.18 from brachialis and 0.09 from each head of biceps, whose fibres are short there.
4. **Predict, then check.** Remove the weight. How much work will the fibres do? Only 1.23 J: the forearm and hand still rise, but the stretched fibres supply most of that, and 0.70 J goes to the joint.
5. **Lift faster.** Put the weight back and allow 0.5 s. The fibres do 9.48 J, the joint takes 1.46 J, and the arm strays 0.90° from its target.
6. **Let the tendons stretch.** Allow 1 s again and choose stretching tendons. The arm still follows its target, to within 0.28°. The fibres do 8.87 J and the arm and weight gain 8.16 J, a little more than before, because a loaded tendon stores energy too.

With rigid tendons the laboratory steps time in fixed steps of 1/120 s. With stretching tendons the equations are stiff, as [Stage 2](muscle-tendon-bone.md) found, and it uses an implicit rule with steps that adapt.

### Check: the energy account

This check sets the model against a law of mechanics, the conservation of energy. It is a test that the parts of the model fit together. Through the whole run of the worked example, the work done by the active fibres equals the energy gained plus the energy lost to damping to within 0.00001 J in 8.73 J. Solved again with steps that adapt to keep the error below one part in a hundred million, the same run ends within a millionth of a degree of the same angle and within 0.00001 J of the same work.

## What this model leaves out

- **Most of the arm's muscles.** The model has nine: the long and short heads of biceps, brachialis, brachioradialis, pronator teres, extensor carpi radialis longus, and the long, lateral and medial heads of triceps. All of them cross the elbow. It has none of the muscles whose main work is to move the shoulder, the wrist or the fingers, so those joints can be posed but cannot be driven.
- **The moving shoulder blade.** In a living shoulder the shoulder blade and collar bone move on the trunk ([Wu et al. 2005, section 2](../appendix/sources.md#wu-isb-upper-limb-2005)). Here they are fixed, and the whole motion of the shoulder is given to the ball joint.
- **A real elbow.** The elbow is one ideal hinge and the forearm one ideal hinge, with no cartilage and no ligaments, and nothing but the sliders' limits stops a joint at the end of its range. The part on [real joints](../joints/what-a-joint-is.md) replaces the hinge, ending with [Stage 4: the real elbow](../joints/real-elbow.md).
- **Fingers.** The 27 bones of the wrist and hand move as one rigid piece, and a held weight is fixed to it.
- **Bends in a path between its fixed points.** A path is straight except on its one wrapping surface at the elbow. The tendon of the long head of biceps really runs over the head of the humerus; the centreline of its atlas surface is 428.0 mm long, and the model's path in the same pose is 340.2 mm. The forearm muscle that ends on the hand runs straight from the elbow to the hand without being held at the wrist. Leverage about the shoulder and the wrist read from these paths should not be trusted.
- **Width.** Each muscle is one line through one point at each end. Brachialis attaches over 63.9 cm² of the humerus, and fibres from different parts of that area have different leverage.
- **A believable tendon for the medial head of triceps.** Its tendon slack length comes out at 3.8 mm. The table gives this head the fibre length of the lateral head, 114 mm, and its path in the pose of the atlas is only 88.0 mm, which leaves almost nothing for a tendon. A tendon that short does not stretch to any purpose, and when tendons are allowed to stretch it makes the equations much stiffer.
- **Different specific tensions.** One value is used for every muscle. A study that worked backwards from measured elbow strength found 99 to 148 N/cm² for the muscles that bend the elbow and 43 to 91 N/cm² for those that straighten it, the first higher than the second with every one of the five sets of anatomical data it tried ([Buchanan 1995, Results, p. 532](../appendix/sources.md#buchanan1995)).
- **More than one person.** The bones and muscle shapes are one man's, redrawn in places by illustrators; they are neither an average of many people nor a measurement of a living arm to the millimetre. The fibre lengths are from other bodies, and scaling to another size assumes the same shape. [Fitting the arm to a person](../arm/scaling.md) takes this further.
- **Shape.** A muscle as a body that bulges, presses on its neighbours and slides over bone belongs to [Stage 5: a muscle in three dimensions](../tissue/muscle-3d.md).
- **A nervous system.** The controller is a calculation that follows a target. As [Many muscles, one joint](load-sharing.md) explained, the pattern of activation it chooses is a reasoned choice and has not been checked against any person.

## Summary

- The arm is built from one man's anatomy atlas by fixed rules: joint centres and axes from the bone surfaces, and each muscle's attachments, centreline and wrapping radius from its own surface. No path point is typed in or adjusted.
- The atlas has no fibres, tendons or masses. Fibre lengths come from a published table, maximum force from the muscle's own volume and one specific tension, and tendon slack length from the fibre length in one pose, which is measured for one muscle, assumed for three and calibrated for five.
- Seven of nine muscles have a largest elbow moment arm inside the range of ten measured arms. Brachioradialis and pronator teres are too small, because the atlas attaches them nearer the elbow; they still obey the measured rule that links leverage to attachment distance.
- Scaled to the size of the men who were measured, the model straightens the elbow with a torque within 0.63 standard deviations of their mean at five angles, and bends it up to 2.89 standard deviations too strongly in the middle of the range. One input to bending strength was calibrated.
- The model raises a 2 kg weight along a target to within 0.17° using its muscles alone, and the work of its fibres equals the energy gained plus the energy lost.

**Next:** the elbow in this arm is a perfect hinge that nothing holds together. The next part asks what a joint really is: [What holds a joint together](../joints/what-a-joint-is.md).
