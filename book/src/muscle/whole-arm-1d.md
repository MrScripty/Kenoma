# Stage 3: the whole arm in one dimension

**The question.** Can an arm be modelled from the shapes of one person's bones and muscles, with no number moved by hand to make it behave, and how close does such a model come to measured arms?

The arms of stages 1 and 2 were outlines: a hinge, a forearm, and muscles whose attachment points were chosen to give sensible leverage. A simulator of a body cannot be made that way, because every chosen number is a place where the result can be steered towards the answer that is wanted. This chapter builds the arm from one source of anatomy by fixed rules, puts on it the muscle and tendon models of this part of the book, and sets the result beside published measurements of leverage, fibre travel and strength.

By the end you will be able to say where each number in the arm model comes from, read any muscle's length and leverage from it in any pose, and judge from the comparisons what the model can be trusted for.

## One person's anatomy

An **anatomy atlas** is a set of labelled three-dimensional shapes of the parts of a body. The arm is built on the atlas BodyParts3D, which describes one adult man. It was made from magnetic resonance images of a male volunteer, taken as slices 2 mm apart; medical illustrators then supplied missing details and sharpened blurred outlines, working from textbooks and other atlases ([Mitsuhashi et al. 2009, Construction process of BodyParts3D](../appendix/sources.md#bodyparts3d-2009)). It is therefore one man's anatomy, tidied by hand.

The atlas may be copied, changed and passed on under the Creative Commons Attribution 4.0 licence ([licence of the database](../appendix/sources.md#bodyparts3d-licence)).

For the arm, the atlas supplies the surface of every bone from the shoulder blade to the fingertips and the surface of every muscle used here but one. It leaves a good deal out:

- **The person.** The publication gives no age, stature or body mass. Stature measured on the atlas itself is 1.72 m. The body model on which the atlas was built is listed with a height of 172.8 cm and a mass of 65.0 kg ([NICT voxel models, comparison of average and model physique](../appendix/sources.md#nict-voxel-models)), and 65 kg is the body mass used.
- **Everything inside a muscle.** There are no fibre directions, no fibre lengths and no forces.
- **Tendons as parts of their own.** A tendon appears only as the thin end of its muscle's surface.
- **Ligaments, joint cartilage and joint capsules.** None is drawn.
- **Mass.** A surface has a shape and no weight.
- **Movement.** The body is shown in one pose, with the arm beside the trunk and a little away from it, the elbow slightly bent and the palm facing forward.

Each gap is filled from somewhere else, and the rest of this chapter says from where.

## Seven joint coordinates

The model has five rigid parts: the shoulder blade and collar bone, which are fixed in space; the humerus; the ulna; the radius; and the hand. Four joints connect them, with seven [joint coordinates](../skeleton/joints.md) between them. Four small bones of the wrist, those next to the forearm, form a sixth part that has no freedom of its own and turns with the hand ([The arm, piece by piece](../arm/anatomy.md)). Anatomy has its own words for the directions of joint motion, and the coordinates are named with them: **flexion** bends a joint and **extension** straightens it; **abduction** carries a limb sideways, away from the body; **pronation** turns the forearm so that the palm faces down, and **supination** turns it so that the palm faces up.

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

**The pose of the atlas is one point in this space.** A model's geometry has to be written down in some pose, called its **reference pose**; here it is the pose of the atlas. Expressed in the seven coordinates, the atlas arm is abducted 11.0° and turned outward 7.6°, its elbow is flexed 11.9° and its forearm is supinated 77.4°; the other three coordinates are within 2° of zero. Setting the coordinates to those values puts every bone back exactly where the atlas has it.

**Masses come from proportions of body mass.** The upper arm is 2.71 % of body mass, the forearm 1.62 % and the hand 0.61 % ([de Leva 1996, Table 4](../appendix/sources.md#deleva1996)), which for 65 kg is 1.76 kg, 1.05 kg and 0.40 kg. [Scaling a skeleton to a person](../skeleton/scaling.md) explains the method and how far to trust it.

## A muscle's path, measured

[Leverage: moment arms and wrapping paths](moment-arms.md) showed that a muscle's leverage follows from its path alone: the points it is fixed to, and the surfaces it bends round. In stages 1 and 2 those were chosen. Here each one is measured on the muscle's own surface in the atlas, by rules that are the same for every muscle.

**The muscles.** The model has 32 muscles of the shoulder, the upper arm and the forearm. A muscle with more than one [head](anatomy.md), or one broad enough to pull in more than one direction, gets a path for each head or part, so there are 45 paths in all. [The arm, piece by piece](../arm/anatomy.md) describes each muscle. This table only sorts them by their main work.

| Main work | Muscles | Paths |
|---|---|---|
| Moving the upper arm at the shoulder | deltoid (three parts), pectoralis major (three parts), latissimus dorsi (three bundles), supraspinatus, infraspinatus, teres minor, subscapularis, teres major, coracobrachialis | 15 |
| Bending and straightening the elbow | biceps (long and short heads), brachialis, brachioradialis, triceps (long, lateral and medial heads), anconeus | 8 |
| Turning the forearm | pronator teres (two heads), pronator quadratus, supinator | 4 |
| Moving the wrist | extensor carpi radialis longus and brevis, extensor carpi ulnaris (two heads), flexor carpi radialis, flexor carpi ulnaris (two heads), palmaris longus | 8 |
| Moving the fingers and thumb | flexor digitorum superficialis (two heads) and profundus, flexor pollicis longus, extensor digitorum, extensor digiti minimi, extensor indicis, extensor pollicis longus and brevis, abductor pollicis longus | 10 |

Many of them cross more than one joint: biceps crosses the shoulder, the elbow and the joint that turns the forearm. The hand is one rigid piece in this model, so the muscles of the last row act here only on the wrist and, for those that start on the humerus, on the elbow. When the arm holds a weight, the four fingers also turn together about the knuckles and those muscles close them on it ([Holding a weight with the fingers](../arm/grasp.md)).

**Where the muscle is fixed.** An **attachment area** is the part of a muscle's surface that lies on the bone it attaches to; in the atlas, that is every part of the surface within 2 mm of the bone. Where a muscle grows straight out of a bone over a broad patch, the path starts at the centre of the whole patch. Where it ends in a tendon, the path ends at the centre of the last 15 mm of the patch, the tendon's far end. Brachialis lies on 63.9 cm² of the humerus and on 6.7 cm² of the ulna. The long head of biceps touches the shoulder blade over 1.2 cm² and the radius over 1.4 cm².

**Where the muscle runs.** The **centreline** of a muscle is the line through the middle of its surface from one end to the other. It is found by cutting the surface into bands 10 mm wide, each band holding the points at one distance from the origin measured along the surface, and joining the centres of the bands.

**How far from a joint it passes.** Where a path crosses a joint it gets a wrapping surface placed on the joint's own centre or axis. The size of the surface is measured on the centreline in the pose of the atlas, so the path clears the joint by the distance at which the muscle itself passes it.

- **At the elbow** the surface is a cylinder about the elbow's axis, in front for a muscle that bends the elbow and behind for one that straightens it. Its radius is the largest that does not touch the centreline, less 2 %. The radii come out between 4.9 mm, for extensor carpi radialis longus, which lies close to the bone, and 21.8 mm, for the long head of triceps. Ten paths have such a cylinder. Eight more start on the bony knobs at the two sides of the elbow, close to its axis, and run straight past the joint.
- **At the shoulder** it is a ball about the centre of the head of the humerus. Its radius is that of the head, 22.9 mm, or, where the muscle lies further out, the distance at which the centreline passes that centre, less 2 %. It is a little smaller where a fixed point of the path lies closer in. The radii run from 21.3 mm, for infraspinatus, to 52.3 mm, for the rear part of the deltoid.
- **At the wrist** it is a cylinder about one of the wrist's two axes, on the side of that axis where the atlas draws the tendon, reaching as far towards the tendon as its centreline comes. The radii run from 8.2 mm to 22.6 mm.
- **Round a bone.** A tendon that winds round the shaft of a bone as the forearm or the upper arm turns gets a cylinder along that shaft, with the radius at which its attachment lies from the middle of the bone. The tendon of biceps winds round the radius on a cylinder of 8.0 mm.

**Where it is held.** Some tendons are held against the skeleton partway along. The tendon of the long head of biceps lies in a groove at the top of the humerus with a ligament across it, and the tendons of the wrist and fingers pass under bands of tissue at the wrist. At each such place the path gets a [via point](moment-arms.md): the point where the centreline crosses that level of the limb.

Every coordinate of every path comes out of these rules and stays where the rules put it. What is stated for each muscle is which bones it joins, whether it ends in a tendon, which side of each joint it passes and where it is held, which is anatomy of the kind a textbook gives. That is the point of the exercise. A path can be made to reproduce any measured leverage curve by moving its points, and a model adjusted in that way agrees with the measurement it was adjusted to and says nothing new. When a path made by rule disagrees with measurement, the disagreement is information: about the rule, about the atlas, or about how much people differ.

Four muscles depart from the rules.

- **The short head of biceps.** Its atlas surface stops where it joins the long head, so it uses the long head's attachment on the radius and the long head's cylinders at the elbow and on the radius.
- **Anconeus.** The rule would give this small muscle behind the elbow a cylinder as large as those of triceps, and the leverage of triceps with it. Its cylinder has instead the radius of the rounded surface of the humerus that the muscle lies on, 10.8 mm.
- **The deltoid.** Its middle and rear parts are held at the lower edge of the head of the humerus, where the muscle closes round the bone. Without those points the middle part is free to slide round the head, to the front or the back of the joint. The points keep each part to its own side of the joint, at a cost described below. The front part runs free over the head: held there too, its line would pass behind the joint once the arm is raised forward far enough.
- **Latissimus dorsi.** The release of the atlas used here does not draw this muscle. Its three bundles are copied from a published model of the shoulder, with their path points and fibre lengths ([Seth et al. 2019, Table 1 and the model file](../appendix/sources.md#seth2019)), and laid on the atlas by matching bony landmarks of the trunk and the humerus. Their maximum forces follow the rule below, from the volume of the whole muscle measured in ten living adults ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)), shared among the bundles in the proportions the published model implies. The first point of the lowest bundle is moved back along its line, so that its path has room for its fibres and for a tendon of 63 mm at the humerus, the mean of two dissection studies ([Kwon et al. 2026](../appendix/sources.md#kwon2026); [Lin et al. 2025, Table 1](../appendix/sources.md#lin2025)). The atlas chest is deeper from front to back than that model's, so the points the bundles have on the spine land 21 to 27 mm in front of the atlas spine.

## Fibres and tendon

The muscle model of this part of the book needs four numbers for each muscle: the [maximum isometric force](force-length.md), the [optimal fibre length](force-length.md), the [pennation angle](pennation.md) and the [slack length of the tendon](tendon.md). All four have to come from outside the atlas's shapes or be worked out from them.

**Optimal fibre length and pennation angle** are copied from the table of a published model of the arm, which took them from published studies of dissected arms ([Holzbaur et al. 2005, Table 1 and its footnotes](../appendix/sources.md#holzbaur2005)). They are other people's fibres on this man's bones. Nine muscles are exceptions. Anconeus is the first. With the table's fibre length of 27 mm its fibres would be stretched to twice their optimal length when the elbow is bent, so it takes the 44 mm and the pennation angle of 13° measured by ultrasound in ten living men with the elbow at 90° ([Stevens et al. 2014, Table 1](../appendix/sources.md#stevens2014)). For the other seven, later or larger measurements disagree with the table and replace it. Extensor carpi ulnaris, extensor pollicis brevis and abductor pollicis longus take the fibre lengths measured by ultrasound in eighteen living young adults, pooled with two dissected arms: 4.1, 3.7 and 3.8 cm, where the table has 6.2, 6.8 and 7.1 cm ([Benoit and Nichols 2025](../appendix/sources.md#benoit2025)). Supraspinatus and subscapularis take the means, weighted by number, of three studies of ten or more shoulders, 5.5 and 6.2 cm ([Ward et al. 2006, Table 1](../appendix/sources.md#ward2006cuff); [Mathewson et al. 2014](../appendix/sources.md#mathewson2014); [Zhang et al. 2024](../appendix/sources.md#zhang2024)). The lateral head of triceps takes the 9.3 cm measured by the study the table cites, rescaled to the sarcomere length of the other fibre lengths: 9.0 cm ([Murray et al. 2000](../appendix/sources.md#murray2000)). Teres major is given fibres no longer than the whole muscle measured by magnetic resonance imaging, 10.9 cm ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)). And the medial head of triceps, which the table gives the lateral head's 11.4 cm, takes 8.5 cm, worked out from the ratio of its fibres to the other heads' in studies that measured all three in the same arms ([Fridén and Lieber 2001](../appendix/sources.md#friden2001deltoid) among them): a derived length, not a measurement.

**Maximum isometric force** is worked out from this man's own muscles, in two steps. [What a muscle is](anatomy.md) gave the rule: force is specific tension times physiological cross-sectional area, and that area is the muscle's volume divided by its optimal fibre length. The volume is the volume enclosed by the muscle's surface in the atlas. The specific tension is one value for every muscle, 50.8 N/cm², the value that best turned the muscle volumes of five young men, measured by magnetic resonance imaging, into the joint strengths measured in the same men ([Saul et al. 2015, Methods 2.1.3](../appendix/sources.md#saul2015)):

$$ F_0 = 50.8\ \text{N/cm}^2 \times \frac{V}{l_0} $$

In words: **a muscle's maximum isometric force is its volume divided by its optimal fibre length, multiplied by the same specific tension for every muscle.** $V$ is the muscle's volume in cm³ and $l_0$ its optimal fibre length in cm.

The main muscles of the elbow take one step more. The atlas draws its biceps 2.2 times the size of its brachialis, where in ten young adults measured by magnetic resonance imaging the two were the same size on average ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)). So biceps, brachialis, brachioradialis, pronator teres and triceps together keep the atlas man's total volume, and each is given the share of that total those adults had. That multiplies the volume of biceps by 0.7426 and of brachialis by 1.67; triceps is at its share already.

The atlas surface of the long head of biceps encloses 95.5 cm³, which at the measured share becomes $95.5 \times 0.7426 = 70.9$ cm³. Its optimal fibre length is 11.6 cm. Its physiological cross-sectional area is therefore $70.9 \div 11.6 = 6.11$ cm², and its maximum isometric force is $50.8 \times 6.11 = 310$ N. The atlas draws a muscle and whatever it shows of the tendon as one surface, so the volume of a muscle with a long tendon, and its force with it, comes out somewhat too large.

The volumes of the same muscles were measured from magnetic resonance images of ten young adults, five of them women ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)). Each of the 31 muscles that the atlas draws has a volume within two standard deviations of the mean of those ten. The furthest are flexor pollicis longus, with 5.4 cm³ against a mean of 17.1 cm³ and a standard deviation of 6.3 cm³, and subscapularis, with 46.5 cm³ against 164.5 cm³ and 63.9 cm³. Both are small. The largest muscle of the model is pectoralis major, with 469 cm³ against a measured mean of 290 cm³ and a standard deviation of 169 cm³.

**Tendon slack length** cannot be measured on the atlas, which does not show where muscle ends and tendon begins. It is fixed instead by stating how long the fibres are in one pose. The path length in that pose is known, the fibres take up their stated length along it, and the tendon is what remains. Where the statement comes from differs from muscle to muscle, and the three cases deserve three different degrees of trust.

- A **measured value** was observed in people. Seven paths have one. During surgery with the elbow fully extended and the forearm midway between palm up and palm down, the sarcomeres of brachioradialis were 3.90 µm long in eight patients ([Lieber et al. 2005, abstract](../appendix/sources.md#lieber2005br)) and 3.7 µm in twelve others, as a later study reports ([Adkins et al. 2021](../appendix/sources.md#adkins2021fphys)): 3.78 µm, weighted by number. The fibre lengths of the table are scaled to sarcomeres of 2.7 µm, so the model divides by that: the fibres are at 1.40 times their optimal length in that pose. The fibres of anconeus have the length measured in living men at 90°, as above. The four short muscles that run from the shoulder blade to the head of the humerus have the sarcomere lengths measured in ten shoulders from donors with the arm at the side: 3.23 µm in supraspinatus, 3.18 µm in infraspinatus, 2.80 µm in teres minor and 2.52 µm in subscapularis ([Ward et al. 2006, Table 1](../appendix/sources.md#ward2006cuff)), each divided by the same 2.7 µm. The sarcomeres of extensor carpi radialis brevis were 3.49 µm long with the wrist straight, in thirteen patients during surgery ([Lieber et al. 1997](../appendix/sources.md#lieber1997acta)); in seven living adults, seen through a fine probe, they were 2.93 µm with the wrist bent back 45° and 3.58 µm with it bent forward 45° ([Cromie et al. 2013](../appendix/sources.md#cromie2013)). The model takes the middle of the second pair, 3.26 µm, for the straight wrist, and that step is its own; weighted by number with the first, 3.41 µm, or 1.26 times optimal.
- An **assumed value** is taken from a published study that assumed it and did not measure it. For triceps, a study of the elbow muscles assumed sarcomeres 2.1 µm long in the long and lateral heads at 10° of elbow flexion, with an optimal length of 2.8 µm ([Murray et al. 2000, Methods, pp. 944 and 946](../appendix/sources.md#murray2000)): 0.75 times optimal. The model uses that for all three heads. The 30 paths that have nothing better share one rule. In 21 legs from donors, fixed in the standing posture of anatomy, the sarcomeres of 27 muscles were on average 2.70 µm long, 1.00 times optimal ([Ward et al. 2009, Table 3](../appendix/sources.md#ward2009)). The model reads that as a statement about the middle of a muscle's range: when a path is midway between the shortest and the longest lengths its joints allow, its fibres are at 1.00 times their optimal length. That reading belongs to this model, it carries a measurement of the leg over to the arm, and for most muscles of the shoulder, the wrist and the fingers it is all that sets the tendon.
- A **calibrated value** is set so that the model reproduces a named measurement. The study of the elbow muscles assumed 2.9 µm for the muscles that bend the elbow, which is 1.036 times optimal. One number, used for both heads of biceps, brachialis, the head of pronator teres that starts on the humerus, and extensor carpi radialis longus, was set by this test instead: when the model is made the size of 30 men whose strength was measured, its greatest bending torque must stay within two standard deviations of their mean at all five measured angles ([Frey-Law et al. 2012, Table 4](../appendix/sources.md#freylaw2012)). Every value from 1.02 to 1.24 passes, and none outside that band from 1.00 to 1.30. At 15° the model is at best 1.92 standard deviations below the mean, for every value from 1.09 to 1.15, and the assumed 1.036 leaves it about 1.97 below. The model uses 1.23, which leaves it 1.98 below: inside the band, near its end nearest the sarcomere lengths measured in living biceps near the straight arm, about 3.5 µm or 1.31 times optimal ([Adkins et al. 2021](../appendix/sources.md#adkins2021pnas); [Sanchez et al. 2015](../appendix/sources.md#sanchez2015)).

A calibrated value has used up the measurement it was set against. The bending strength of this model at the elbow cannot be offered as evidence that the model is right, because one of its inputs was chosen to bring it as close to the measurement as it would come. The other comparisons below owe nothing to that choice.

## One dimension

The arm now moves in three dimensions, but each muscle is still the model of stage 2: one line with one length, one force along it, and one tendon in series with one bundle of fibres. Everything a muscle does is a number along that line. That is what "one dimension" means in the title of this part.

## A worked example

How hard can the long head of biceps bend the elbow when the elbow is at 90°, the upper arm hangs, and the thumb points forward? Hold the tendon at its slack length, as in the [rigid-tendon simplification](tendon.md), make the muscle fully active, and keep it still.

| Quantity | Calculation | Result |
|---|---|---|
| Path length in this pose | read from the model | 314.50 mm |
| Tendon slack length | from the model file | 215.03 mm |
| Fibre length | $314.50 - 215.03$ | 99.47 mm |
| Normalised fibre length | $99.47 \div 116.0$ | $\widetilde l = 0.8575$ |
| Length factor | from the curve of [How a fibre makes force: length](force-length.md) | $f_l = 0.8948$ |
| Passive factor | from the curve | $f_p = 0.0070$ |
| Force | $310.43 \times (0.8948 + 0.0070)$ | 279.95 N |
| Moment arm about the elbow | read from the model | 45.45 mm |
| Torque about the elbow | $279.95 \times 0.04545$ | 12.72 N·m |

The fibres are shorter than their optimal length, so the muscle gives 90 % of its maximum isometric force of 310.4 N. This muscle's fibres lie along its tendon, so no pennation angle enters.

## Try it: the arm in any pose

The laboratory shows the bones of the atlas, moved by the seven coordinates, and the muscles of the model along their paths. One muscle is picked out, and its numbers are read out.

<kenoma-lab name="whole-arm"></kenoma-lab>

1. **Check the worked example.** With the default settings the long head of biceps reads a path length of 314.5 mm, a tendon slack length of 215.0 mm, a fibre length of 0.857 times optimal, a force of 280.0 N when fully active and a torque of 12.72 N·m about the elbow, on a moment arm of 45.45 mm.
2. **Predict, then check.** Straighten the elbow to 30°. The path lengthens, so the fibres lengthen: will the muscle bend the elbow harder or less hard? The fibres are now at 1.180 times optimal, past the top of the curve, and give 277.3 N, about the same as before. The moment arm has fallen to 20.99 mm, so the torque is 5.820 N·m, less than half. Leverage matters more than fibre length here.
3. **Find the wrapping surface.** The plot is flat at 15.4 mm below about 20°. There the path lies on its wrapping cylinder at the elbow, and the moment arm is all but the cylinder's radius of 15.5 mm. Above 20° the path lifts off and runs straight.
4. **Turn the palm up.** Put the elbow back to 90°. The moment arm about forearm pronation reads −10.41 mm: this muscle also turns the palm up. Set the forearm to −75°. Biceps attaches to the radius, and the radius has turned: the path shortens to 304.0 mm and the moment arm about the elbow rises to 48.02 mm.
5. **A muscle of two joints.** Set the forearm to 0° again and raise the shoulder forward to 60°. The elbow has not moved, yet the path is 305.3 mm and the fibres are at 0.778 times optimal, because this muscle starts on the shoulder blade. Its moment arm about shoulder flexion reads 11.07 mm.
6. **A muscle on the other side.** Return the shoulder to 0° and choose triceps long. Its moment arm about the elbow is negative, −21.79 mm: it straightens the elbow. The curve is almost flat, because the path lies on its cylinder at every angle. Among all 45 paths the chosen one is easy to lose: set **Other muscles drawn** to *elbow* to keep only the muscles that cross the elbow beside it, or to *none* to see triceps alone.
7. **Read the measurements.** For a muscle that has been measured, the plot marks the mean of the largest moment arm found in a group of arms from donors, and the four corners of the range of its size and of the angle at which it occurred. Choose brachioradialis: the model's curve peaks at 52.0 mm, below every corner.
8. **A wrist muscle that agrees, and one that does not.** Choose flexor carpi radialis. Its moment arm about wrist flexion reads 12.95 mm; in ten wrists from donors it was 12.2 mm with a standard deviation of 2.1 mm ([Garland et al. 2018, Table 1](../appendix/sources.md#garland2018)). Now choose extensor carpi ulnaris. Its moment arm about wrist flexion reads 3.145 mm, so it bends the hand toward the palm, where the measured tendon bent it back with 4.0 mm. Set the forearm to −75° and the reading changes sign, to −4.684 mm. The reason is given below.
9. **A shoulder muscle that falls short, and one that fails.** Set the forearm to 0° and choose deltoid clavicular, the front part of the deltoid. Its moment arm about shoulder flexion reads 8.400 mm: it raises the arm forward. Raise the shoulder forward to 120°. The reading is now 21.32 mm. In eight measured shoulders this part of the muscle had its greatest leverage for raising the arm at that height, 40.0 mm ([Ackland et al. 2008, Table 1](../appendix/sources.md#ackland2008)): the model's acts the right way, with half the leverage. Now set the shoulder flexion back to 0°, choose infraspinatus and raise the shoulder sideways to 28°. Its moment arm about shoulder abduction reads −1.627 mm, so it lowers the arm, where the upper part of the measured muscle raised it with 13.4 mm at that height. The model's one line passes the joint's centre on the other side from that part.

## Check against measurement: leverage

Murray and co-authors measured the elbow moment arms of six muscles in ten arms from donors, with the forearm midway between palm up and palm down, and report the largest moment arm of each muscle between 20° and 120°, the angle at which it occurred, and the range of both across the arms ([Murray et al. 2002, Table 3](../appendix/sources.md#murray2002)). The study treats the heads of biceps and of triceps as one muscle each. The model's values are for the same range of angles and the same forearm position, with every other coordinate at zero.

| Muscle | Model: largest, at angle | Measured: mean (smallest to largest) | Measured: angle of the largest |
|---|---|---|---|
| Biceps, long head | 45.9 mm at 98° | 47 mm (42 to 54) | 80° to 93° |
| Biceps, short head | 46.1 mm at 96° | 47 mm (42 to 54) | 80° to 93° |
| Brachialis | 28.2 mm at 109° | 26 mm (21 to 30) | 76° to 102° |
| Extensor carpi radialis longus | 30.9 mm at 109° | 32 mm (26 to 45) | 99° to 115° |
| Triceps, long head | −21.8 mm | −23 mm (−18 to −28) | 31° to 62° |
| Triceps, lateral head | −21.2 mm | −23 mm (−18 to −28) | 31° to 62° |
| Triceps, medial head | −18.1 mm | −23 mm (−18 to −28) | 31° to 62° |
| Brachioradialis | 52.0 mm at 99° | 77 mm (70 to 90) | 100° to 118° |
| Pronator teres | 10.5 mm at 55° | 17 mm (13 to 20) | 94° to 113° |

**Seven of the nine are inside the range of the measured arms in size.** Their timing is less good. Both heads of biceps and brachialis reach their largest moment arm later than any measured arm did, by 5°, 3° and 7°. The three heads of triceps lie on their cylinders throughout, so their moment arms are nearly constant and have no peak to compare.

**Two are outside it, both too small.** Brachioradialis reaches 52.0 mm where the smallest measured arm reached 70 mm, and pronator teres reaches 10.5 mm against 13 mm. The reason can be read off the atlas. The same study found that the largest moment arm of a muscle is set by the shorter of the two distances from the elbow's axis to its attachments: largest moment arm = 0.957 × shorter distance + 0.16 cm ([Murray et al. 2002, Results and Fig. 2](../appendix/sources.md#murray2002)). In the atlas, brachioradialis attaches 53.1 mm from the axis at its nearer end and pronator teres 10.7 mm. The measured rule then predicts 52.4 mm and 11.8 mm, and the model gives 52.0 mm and 10.5 mm. The paths obey the measured law. What differs is where the atlas puts the attachments. By the same rule, the smallest measured moment arm of brachioradialis, 70 mm, goes with an attachment about 71 mm from the axis, and the atlas has 53.1 mm. Whether that is this one man's anatomy or the hand of an illustrator cannot be told from the atlas. The attachments are left where the atlas has them.

### Fibre travel

The same group reported how far the fibre bundles of four of these muscles change in length as the elbow moves through 100° (90° for triceps), as a fraction of their optimal length ([Murray et al. 2000, Results, p. 949](../appendix/sources.md#murray2000)). The **fibre excursion** of a muscle is this change of fibre length over a stated range of joint motion. In the model, with the tendon held at slack length, it is the change in path length divided by the optimal fibre length.

| Muscle | Model, 20° to 120° | Measured |
|---|---|---|
| Biceps, long head | 55 % | 56 % |
| Biceps, short head | 49 % | 48 % |
| Triceps, long head (20° to 110°) | 26 % | 28 % |
| Brachioradialis | 42 % | 55 % |

Three agree to within 2 % of optimal length. Brachioradialis travels less than measured, for the reason already given: a smaller moment arm means less change of length for the same turn of the joint.

## How strong is the model?

The strength of a joint at one angle is the greatest torque its muscles can hold there. In the model it is found as a person's is, with nothing moving: the muscles that turn the elbow one way are made fully active, the muscles that turn it the other way are left at rest, each tendon stretches until it [balances its fibres](fibre-tendon-balance.md), and each muscle's tension is multiplied by its moment arm. The resting muscles are not quite idle. Where they are stretched they pull passively against the active ones, and that is taken off.

Every maximum isometric force in the model but those of latissimus dorsi comes from the volume of one of this man's muscles, for the main elbow muscles at its measured share, so the model is as strong as a man of 1.72 m and 65 kg with these muscles. Strength has been measured in other people, of other sizes. Frey-Law and co-authors measured it in 30 men, seated, with the upper arm raised forward about 25° and the palm up, at elbow angles of 15°, 40°, 65°, 90° and 110°, and took off the torque that gravity alone put on the measuring arm ([Frey-Law et al. 2012, Tables 4 and 5](../appendix/sources.md#freylaw2012)). Those men were on average 1.801 m tall and 81.5 kg ([Frey-Law et al. 2012, Table 1](../appendix/sources.md#freylaw2012)). A larger person is expected to be stronger, so before the model is compared with them it is made their size.

**Proportional scaling** changes a model to another person's size by multiplying every length by one number and every mass by another, as [Scaling a skeleton to a person](../skeleton/scaling.md) did for the bones. The arm keeps one kind of length out of the rule: its muscles' optimal fibre lengths, which in measured legs and arms did not follow body size ([Fitting the arm to a person](../arm/scaling.md) gives the evidence). For this comparison:

| Quantity | Rule | Factor |
|---|---|---|
| Every length fixed to the bones: bones, muscle paths, wrapping radii | stature ratio, $1.801 \div 1.72$ | 1.047 |
| Optimal fibre length | kept | 1 |
| Tendon slack length | takes up the growth of the path | |
| Every mass, and every muscle's volume | body mass ratio, $81.5 \div 65$ | 1.254 |
| Maximum isometric force, which is volume over fibre length | $1.254 \div 1$ | 1.254 |
| Moment arm | a length | 1.047 |
| Joint torque, force times moment arm, near each muscle's optimal length | $1.254 \times 1.047$ | 1.313 |

Away from the angle at which a muscle's fibres are at their optimal length the torque grows by less, because the same fibres on a longer path travel further along their force–length curve. **Scaled this way, a joint's strength grows with body mass and, through leverage, with stature.**

The rule for muscle is an assumption, and a weak one. Among ten adults, each muscle kept a nearly constant share of the arm's total muscle volume. But in the five men among them, height accounted for 77 % of the differences in that total and body weight for only 40 % ([Holzbaur et al. 2007, Results, p. 745 and Discussion, p. 748](../appendix/sources.md#holzbaur2007vol)). [Fitting the arm to a person](../arm/scaling.md) looks at what the rule does for five men one at a time.

## Try it: strength at each angle

The laboratory holds the arm in the measured posture and shows the greatest bending and straightening torque, what each active muscle supplies, and the measured means with one standard deviation (SD) either side. The sliders start at the size of the measured men.

<kenoma-lab name="elbow-strength"></kenoma-lab>

1. **Read the comparison at 90°.** The model at the measured men's size bends with 68.15 N·m, where the men's mean was 60.3 N·m with a standard deviation of 12.6 N·m: the model is 0.62 standard deviations above the mean. It straightens with 42.53 N·m against 50.7 N·m, 0.70 standard deviations below.
2. **Predict, then check.** Set the body mass to 65 kg and the stature to 1.72 m, the model's own size. By what factor does the bending torque fall? To 53.43 N·m, $53.43 \div 68.15 = 0.784$ of it: body mass alone would give $65 \div 81.5 = 0.798$, and the shorter stature takes a little leverage away too, less than its full 0.955 because at 90° the bending muscles are not at their optimal length. The two model curves in each plot become one.
3. **Stature alone.** Return to 81.5 kg and move only the stature slider. The small figure of the arm grows and shrinks, and the torques change with it, but by less than the stature: at 1.6 m the model bends with 65.14 N·m at 90°, against 68.15 N·m at 1.801 m. A shorter arm has shorter levers, and its fibres, the same length on shorter paths, sit nearer their optimal length.
4. **Who supplies the torque?** Return to 81.5 kg and set the elbow to 15°. Brachialis supplies 31 % of the bending torque, the long head of biceps 27 % and the short head 20 %. At 110° brachialis supplies 38 % and brachioradialis 19 %, and the two heads of biceps have fallen into the smaller muscles at the foot of the list: their fibres are by then too short to give much force.
5. **Let it run.** Press **Play**. The elbow sweeps through the measured range and the bars follow.

### Check against measurement: strength

All torques are in N·m. The last column of each table is the difference between the model at the measured men's size and their mean, in standard deviations of the men.

| Bending, elbow angle | Model, own size | Model at 1.801 m, 81.5 kg | Measured mean (SD) | Difference |
|---|---|---|---|---|
| 15° | 22.8 | 29.6 | 56.4 (13.5) | −1.98 SD |
| 40° | 36.0 | 46.8 | 62.9 (14.8) | −1.09 SD |
| 65° | 51.2 | 66.3 | 63.0 (12.9) | +0.26 SD |
| 90° | 53.4 | 68.2 | 60.3 (12.6) | +0.62 SD |
| 110° | 46.1 | 59.1 | 56.4 (14.0) | +0.19 SD |

| Straightening, elbow angle | Model, own size | Model at 1.801 m, 81.5 kg | Measured mean (SD) | Difference |
|---|---|---|---|---|
| 15° | 29.4 | 36.9 | 40.2 (11.3) | −0.29 SD |
| 40° | 29.6 | 38.1 | 50.5 (14.7) | −0.84 SD |
| 65° | 30.2 | 39.1 | 52.8 (13.6) | −1.00 SD |
| 90° | 32.5 | 42.5 | 50.7 (11.6) | −0.70 SD |
| 110° | 33.0 | 43.4 | 45.4 (10.8) | −0.19 SD |

**Bending.** At the measured men's size the model is within a fifth of a standard deviation of their mean at 110°, and within about one standard deviation of it from 40° to 110°. Near the straight arm it is weak: 1.98 standard deviations below the mean at 15°, just inside the band the calibration asked for. The men held almost as much at 15° as at 90°; the model holds less than half as much, because the leverage of its bending muscles near the straight arm is small. Its curve is more sharply peaked than the measured one. The men's mean changes by 12 % across the range; the model's more than doubles. Bending is also the direction in which one input was calibrated, so even where it agrees the agreement was partly arranged.

**Straightening.** Every input to this direction is measured, assumed or worked out from the atlas. At the measured men's size the model is weaker than their mean at every angle, by 0.19 to 1.00 standard deviations. Its shape is wrong as well. The measured torque is greatest at 65° and falls on both sides, while the model's changes little and rises with the bend, from 36.9 to 43.4 N·m, because the moment arms of its three triceps paths hardly change.

**Five more men.** A second study measured the strength of five men at one elbow angle, 90°, with the upper arm hanging and the palm up ([Holzbaur et al. 2007, Methods and Table 1](../appendix/sources.md#holzbaur2007mom)). Scaled to each man in turn, the model bends the elbow with 0.92 of his measured torque on average and straightens it with 0.69, and for no man does it straighten with more than 0.88. Those five were stronger than the thirty, with a mean bending torque of 79.5 N·m against 60.3 N·m. Against both groups the model's triceps is weak. [Fitting the arm to a person](../arm/scaling.md) gives the comparison man by man.

## Check against measurement: the forearm, the wrist and the shoulder

The same comparisons can be made at the other joints wherever something has been measured. They are given here in brief. Several fail, and the failures show where the rules of this chapter are too simple.

**Turning the forearm.** In three arms from donors whose muscles had been replaced by elastic strings, the leverage of each muscle about the forearm's axis was measured at three positions of the forearm ([Ettema et al. 1998, Table 2](../appendix/sources.md#ettema1998)). The model's biceps, pronator teres, pronator quadratus, supinator and brachioradialis are within 3 mm of the range of those three arms. The largest leverage of biceps for turning the palm up, with the elbow at 85°, is 11.2 mm in the model and was 11.3 mm and 13.6 mm in two measured arms ([Murray et al. 1995, Table 3](../appendix/sources.md#murray1995)). Flexor carpi radialis fails. It was measured turning the palm down with 5.1 to 6.6 mm of leverage, and the model gives it 0.1 mm, because its path runs straight down the middle of the forearm, almost along the forearm's axis.

**Leverage at the wrist.** In ten wrists from donors, the moment arms of six tendons were measured about both of the wrist's axes ([Garland et al. 2018, Table 1](../appendix/sources.md#garland2018)). Ten of the model's twelve are within two standard deviations of the measured means. The two that are not are both about wrist flexion, and both belong to tendons that lie at the side of the wrist. Extensor carpi ulnaris bends the model's wrist toward the palm with 2.7 mm where the measured tendon bent it back with 4.0 mm (SD 0.9 mm). Abductor pollicis longus bends it back with 2.5 mm where the measured tendon bent it toward the palm with 6.8 mm (SD 1.9 mm). Each tendon of the model bends round one cylinder at the wrist, about one of the wrist's two axes. Nothing stops a tendon at the side of the wrist from crossing the other axis, and a few millimetres either way changes which way it pulls. The tendon of extensor carpi ulnaris is held on the head of the ulna, as its sheath holds it, so it lies behind the flexion axis with the palm up, where the atlas draws it, and in front of that axis with the thumb up, where it was measured.

**Strength at the wrist.** Ten men pushed as hard as they could with the wrist in each direction ([Delp et al. 1996, abstract](../appendix/sources.md#delp1996)). Their size is not recorded, so the model is compared at its own. Torques are in N·m.

| Direction | Model | Measured mean (SD) |
|---|---|---|
| Bending the hand back | 7.6 | 7.1 (2.1) |
| Tilting toward the thumb | 11.8 | 11.0 (2.0) |
| Tilting toward the little finger | 17.9 | 9.5 (2.2) |
| Bending toward the palm, at 40° of flexion | 15.7 | 12.2 (3.7) |

Bending the hand back and tilting toward the thumb agree. Bending the hand back is strongest in the model with the wrist bent back 45°, 0.3 standard deviations above the men's mean; with the wrist straight it is 7.0 N·m. The tendons that bend the hand back are held down to the bones at the wrist by bands of tissue, as they are in a living wrist, so their leverage hardly changes as the wrist bends ([Holding tendons down: retinacula](retinacula.md)). Tilting toward the little finger is stronger in the model than in the strongest man measured, who reached 11.9 N·m. With the wrist straight the model tilts it with 16.8 N·m: 12.0 N·m from flexor carpi ulnaris and extensor carpi ulnaris, and 4.6 N·m from the muscles of the fingers, which the comparison makes fully active with every other muscle that pulls that way. Whether the men's finger muscles pulled as hard is not known. The atlas flexor carpi ulnaris is also large, 46.4 cm³, where ten young adults averaged 37.1 cm³ with a standard deviation of 13.6 cm³ ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)). Bending toward the palm is 15.7 N·m at 40° of flexion, where the men were strongest, 0.95 standard deviations above their mean. And the model goes on getting stronger as the wrist is bent back, to 19.3 N·m at 50°. Its flexors are near their optimal length with the wrist straight and their leverage hardly changes, so they are strongest where they are longest.

**Fibre lengths in the forearm.** Over the full ranges of the joints that each muscle crosses, with the tendons at slack length, the fibres of the forearm muscles stay between 0.4 and 1.7 times their optimal length, with one exception. With the elbow fully bent, the fibres of extensor carpi radialis longus shorten to 0.33 when the wrist is bent fully back and toward the thumb. With the elbow at a right angle they stay in range.

**Anconeus.** Its fibres were given the length measured at 90°. From 45° to 135° of flexion they then stay within one standard deviation of the lengths measured in the same living men. With the elbow straight they are 26 mm long where 38 mm was measured, with a standard deviation of 7 mm ([Stevens et al. 2014, Table 1](../appendix/sources.md#stevens2014)). The atlas puts the muscle's origin 19 mm behind the elbow's axis, which gives it up to 17 mm of leverage near the straight arm and so more change of length than the living muscle showed.

**Leverage at the shoulder.** In eight shoulders from donors, the largest moment arms of fifteen parts of the shoulder muscles were measured as the arm was raised sideways and as it was raised forward ([Ackland et al. 2008, Table 1](../appendix/sources.md#ackland2008)). Set beside those thirty values, each at the angle where it was measured, two of the model's have the opposite sign and eight differ by more than 20 mm. Supraspinatus and subscapularis were measured raising the arm forward with 24 to 44 mm; in the model they have 12 mm and −2 mm. The lower part of pectoralis major and the two lower bundles of latissimus dorsi pull the raised arm back with 35 to 44 mm where 8 to 11 mm was measured.

Two things stand behind these failures. A broad muscle is one line here, and a line that passes 2 mm to one side of the joint's centre pulls the opposite way from one that passes 2 mm to the other. And in the measured shoulders the shoulder blade was turned as the arm rose, one degree for every two degrees at the joint once the arm was more than 30° from the side ([Ackland et al. 2008, Materials and methods](../appendix/sources.md#ackland2008)), as it turns in a living shoulder. The model's shoulder blade is fixed. The same angle of the arm is therefore a different posture of the joint, and the comparison is looser the higher the arm.

**The deltoid's turning leverage.** The points that hold the middle and rear parts of the deltoid to their own sides of the joint have a cost. The rear part of the atlas deltoid is thick, and its centreline passes 53 mm from the centre of the head of the humerus. The rear part therefore turns the arm outward with 43 mm of leverage when the arm is at the side. The front part, which runs free over the head, turns it inward with 4.2 mm. There is no measurement in this book to set beside those two values, and the first is likely to be too large.

**Strength at the shoulder.** Scaled to each of the same five men, whose strength was measured with the arm held 60° out to the side ([Holzbaur et al. 2007, Methods and Table 1](../appendix/sources.md#holzbaur2007mom)), the model raises the arm sideways with 0.42 of the measured torque on average, and pulls it down with 1.27. The atlas deltoid is smaller than the average of the ten measured adults, 318 cm³ against 380.5 cm³, and the atlas pectoralis major is larger ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)). The front part of the model's deltoid has 18 mm of leverage for raising the arm sideways at that height. The fixed shoulder blade also leaves the muscles that raise the arm shorter, and those that lower it longer, than they would be in a living shoulder.

**The short muscles of the shoulder.** The tendons of supraspinatus, infraspinatus, teres minor and subscapularis were set from sarcomere lengths measured with the arm at the side, so in that pose the model agrees because it was made to. Over 75° of abduction and of rotation either way, the model's sarcomeres range over 1.44 to 3.23 µm, 2.35 to 3.85 µm, 2.13 to 3.71 µm and 1.66 to 3.62 µm in those four muscles. The study that made the measurements worked out ranges of 1.95 to 3.39 µm, 1.95 to 4.17 µm, 1.86 to 3.85 µm and 1.23 to 3.75 µm from a model of its own ([Ward et al. 2006, Table 1 and Results, pp. 160–161](../appendix/sources.md#ward2006cuff)). Three of the model's ranges lie inside that study's. Supraspinatus shortens further.

## Moving a weight

The last test is of the whole model working together: bones with mass, muscles with paths, fibres, tendons and activation, and the controller of [Many muscles, one joint](load-sharing.md), which turns a target motion into excitations by computed muscle control ([Thelen et al. 2003, section 2.2](../appendix/sources.md#thelen-cmc-2003)). Every joint but the elbow is held where the atlas has it, with the upper arm hanging and the palm forward, so only the 18 paths that cross the elbow can do anything. A weight is fixed in the hand. The target is the minimum-jerk move from one elbow angle to another ([Flash and Hogan 1985, p. 1689](../appendix/sources.md#flash-hogan-1985)), followed by half a second of holding still. Nothing moves the arm except the tension of its muscles.

**Worked example.** A 2 kg weight is raised by bending the elbow from 20° to 110° in 1 s. The model's grip point rises 0.3826 m.

| Quantity | Calculation | Result |
|---|---|---|
| Energy of height gained by the weight | $2 \times 9.807 \times 0.3826$ | 7.50 J |
| Energy of height gained by the forearm and hand | from the model | 2.95 J |
| Energy of height gained in all | $7.50 + 2.95$ | 10.45 J |

The active fibres must supply that energy, less whatever is given back by tissue that was stretched at the start and is slack at the end, plus whatever the damping at the joint removes.

## Try it: raising a weight

<kenoma-lab name="weight-curl"></kenoma-lab>

1. **Check the worked example.** Press **Play** and let the run finish. The weight has risen 0.383 m. The elbow ends at 110.0° and was never more than 0.02° from its target. The energy gained as height reads 10.45 J.
2. **Read the energy account.** The active fibres did 8.95 J of work, less than the 10.45 J of height gained. The difference is in the line for stretch, −2.20 J. At 20° the fibres of the muscles that bend the elbow are stretched past their optimal length and hold energy as stretched springs do; as the elbow bends they shorten and hand that energy to the lift. The arm and weight gained 8.25 J in all, the joint took 0.71 J, and the line "Work − energy gained − energy lost" reads zero.
3. **Read the activations.** The four most active muscles are named beside the arm, and their lines thicken as they work. Holding the weight at 20° takes an activation of 0.09 from brachialis, 0.07 from the long head of biceps and less from the others. During the lift the long head of biceps reaches 0.30 and brachioradialis 0.12. Holding at 110° takes 0.25 from brachialis and 0.12 each from brachioradialis and the long head of biceps.
4. **Predict, then check.** Remove the weight. How much work will the fibres do? Only 1.45 J: the forearm and hand still rise, gaining 2.95 J of height, but the stretched fibres supply 2.20 J of that, and 0.70 J goes to the joint.
5. **Lift faster.** Put the weight back and allow 0.5 s. The fibres do 9.68 J, the joint takes 1.43 J, the arm strays 0.75° from its target, and the long head of biceps reaches an activation of 0.77.
6. **Let the tendons stretch.** Allow 1 s again and choose stretching tendons. The arm still follows its target, to within 0.03°. The fibres do 9.14 J and the arm and weight gain 8.44 J, a little more than before, because a loaded tendon stores energy too.
7. **Find the limit.** Choose rigid tendons again and make the weight 9 kg, the heaviest the laboratory offers. The run stops at 0.20 s, early in the lift: the muscles that bend the elbow are almost fully active and still fall 0.2 N·m short of the torque the move asks for. Near the straight arm their leverage is least, and that is where the move needs the most torque, to set the weight going. Lighten the weight a little at a time: the arm raises 8.7 kg in 1 s, and at 8.8 kg it stops at 0.25 s.

With rigid tendons the laboratory steps time in fixed steps of 1/120 s. With stretching tendons the equations are stiff, as [Stage 2](muscle-tendon-bone.md) found, and it uses an implicit rule with steps that adapt.

### Check: the energy account

This check sets the model against a law of mechanics, the conservation of energy. It is a test that the parts of the model fit together. Through the whole run of the worked example, the work done by the active fibres equals the energy gained plus the energy lost to damping to within 0.00001 J in 8.95 J. Solved again with steps that adapt to keep the error below one part in a hundred million, the same run ends within a millionth of a degree of the same angle and within 0.00001 J of the same work.

### All seven joints at once

The same controller can drive every joint of the arm together. With rigid tendons and a kilogram in the hand, gripped by the fingers and held there by friction ([Holding a weight with the fingers](../arm/grasp.md)), the arm is taken from hanging at the side to a pose with the shoulder flexed 50°, abducted 20° and turned inward 20°, the elbow bent 80°, the forearm pronated 30° and the wrist bent back 15° and tilted 5° toward the little finger, along a minimum-jerk move of 1.5 s, and held there for 0.5 s. Every joint ends within 0.01° of its target and at rest. The fibres do 10.10 J of work, the damping at the joints takes 0.87 J and the arm gains 9.23 J. The hardest-working muscles are the middle part of the deltoid, which reaches an activation of 0.73, and the front part of the deltoid and infraspinatus, which reach 0.60. The grip brings in the wrist as well. The finger flexors that close the fingers on the handle also bend the wrist, and the two radial extensors of the wrist hold it against them, at activations of about 0.16, where with the weight fixed to the hand they need about 0.11; flexor digitorum profundus works at 0.12 instead of 0.03.

On the way, no joint strays more than 0.38° from the target motion. Here it matters that the controller asks for the activations wanted one activation horizon ahead ([Many muscles, one joint](load-sharing.md#from-a-task-to-excitations)). Asked instead for the activations wanted at the present instant, the arm strays in the middle of the move, most at the two joints that turn least mass: the turn of the forearm falls 5.8° behind and the tilt of the wrist runs 4.3° ahead, while the other joints stray at most 2.7°. These are the light parts that a late torque at the shoulder or the elbow throws furthest. Every joint's stray grows in proportion to the 0.02 s of the horizon, and making activation itself a hundred times faster changes nothing: the lag is the controller's, not the muscles'.

**With tendons that stretch**, the same move runs to its end. Here it also matters that the controller reckons each tendon as stretched as its present tension makes it ([Many muscles, one joint](load-sharing.md#from-a-task-to-excitations)). With every tendon reckoned at its slack length instead, the run does not end. The long tendon of extensor carpi ulnaris, stretched, is counted as length of its short fibres, so the controller believes the relaxed muscle is pulling harder than it is and leaves the muscles that tilt the wrist toward the little finger off; the wrist turns further toward the thumb, and the error grows. By 1.3 s the wrist has left its range, and the run stops. Reckoned as stretched, and as going on stretching at its present rate, no joint strays more than 0.26° on the way, and every joint ends within 0.02° of its target and at rest. The fibres do 10.72 J, the damping takes 0.87 J and the arm gains 9.85 J. That is 0.62 J more work than with rigid tendons, and most of it, 0.49 J, is held at the end in the stretched tendons of the muscles that keep the arm up. In both runs the work done by the fibres equals the energy gained plus the energy lost to within 0.00001 J. The two very short tendons listed below did not stop the run.

## What this model leaves out

[What the model leaves out](../arm/limits.md) sorts everything below by how far each part of the model can be trusted. In brief:

- **The moving shoulder blade.** In a living shoulder the shoulder blade and collar bone move on the trunk ([Wu et al. 2005, section 2](../appendix/sources.md#wu-isb-upper-limb-2005)). Here they are fixed, the whole motion of the shoulder is given to the ball joint, and the muscles that move the shoulder blade are absent. The ranges of the shoulder coordinates are ranges of the whole arm, so they reach poses, such as the arm straight up, that the ball joint of a real shoulder does not reach by itself.
- **A real elbow.** The elbow is one ideal hinge and the forearm one ideal hinge, with no cartilage and no ligaments, and nothing but the sliders' limits stops a joint at the end of its range. The part on [real joints](../joints/what-a-joint-is.md) replaces the hinge, ending with [Stage 4: the real elbow](../joints/real-elbow.md).
- **Fingers.** The bones of the hand move as one rigid piece, but for the four fingers, which turn together about the knuckles to grip a held weight; the laboratories of this chapter fix the weight to the hand. The thumb does not move, the muscles whose tendons run to it act only on the wrist, and the small muscles inside the hand are absent but for one line that stands for those between the metacarpals.
- **Bends in a path between its surfaces.** A path is straight except at its via points and on its wrapping surfaces, and nothing else keeps it out of the bones. Over the full ranges of the joints, the paths of the forearm muscles pass up to 7.1 mm inside a bone, those of the shoulder muscles up to 11.4 mm, and the bundles of latissimus dorsi 16 to 18 mm inside the humerus at the ends of the shoulder's ranges. The centreline of the atlas surface of the long head of biceps is 428.0 mm long, and the model's path in the same pose is 360.6 mm.
- **Width.** Each muscle, head or part is one line through one point at each end. Brachialis attaches over 63.9 cm² of the humerus, and fibres from different parts of that area have different leverage. At the shoulder, one line for a broad muscle can pass on the wrong side of the joint's centre.
- **Believable tendons for two muscles.** Pronator quadratus and supinator have fibres as long as their whole paths and are given a tendon of 1 mm. The medial head of triceps, with the table's 114 mm of fibre, would have had a tendon of 3.8 mm; with its derived 85 mm it has 25.0 mm. A tendon that short does not stretch to any purpose, and when tendons are allowed to stretch it makes the equations much stiffer.
- **Poses in which a muscle has no answer.** With the arm straight up and the elbow fully bent, the path of the long head of biceps is shorter than its tendon. The muscle model has no state there, and a simulation that reaches that pose stops.
- **Different specific tensions.** One value is used for every muscle. A study that worked backwards from measured elbow strength found 99 to 148 N/cm² for the muscles that bend the elbow and 43 to 91 N/cm² for those that straighten it, the first higher than the second with every one of the five sets of anatomical data it tried ([Buchanan 1995, Results, p. 532](../appendix/sources.md#buchanan1995)).
- **More than one person.** The bones and muscle shapes are one man's, redrawn in places by illustrators; they are neither an average of many people nor a measurement of a living arm to the millimetre. The fibre lengths are from other bodies and are kept at every size, and scaling to another size assumes the same shape. [Fitting the arm to a person](../arm/scaling.md) takes this further.
- **Shape.** A muscle as a body that bulges, presses on its neighbours and slides over bone belongs to [Stage 5: a muscle in three dimensions](../tissue/muscle-3d.md).
- **A nervous system.** The controller is a calculation that follows a target. As [Many muscles, one joint](load-sharing.md) explained, the pattern of activation it chooses is a reasoned choice and has not been checked against any person.

## Summary

- The arm is built from one man's anatomy atlas by fixed rules: joint centres and axes from the bone surfaces, and each muscle's attachments, centreline, wrapping surfaces and via points from its own surface. It has 32 muscles on 45 paths. One muscle, latissimus dorsi, is borrowed from a published model.
- The atlas has no fibres, tendons or masses. Fibre lengths come from a published table, with nine muscles taken from later measurements or worked out from them, maximum force from the muscle's own volume and one specific tension, and tendon slack length from the fibre length in one pose, which is measured for 7 paths, assumed for 33 and calibrated for 5.
- At the elbow, seven of nine largest moment arms are inside the range of ten measured arms. Scaled to the size of 30 measured men, the model bends the elbow within two standard deviations of their mean at all five angles, with one calibrated input, and 1.98 below it near the straight arm; it straightens it 0.19 to 1.00 standard deviations below their mean.
- At the forearm and wrist most leverage agrees with measurement, and the exceptions are tendons that lie close to an axis. At the shoulder the model is least trustworthy: two of thirty moment arms have the wrong sign, and it raises the arm sideways with 0.42 of the strength of five measured men.
- The model raises a 2 kg weight along a target to within 0.02° using its muscles alone, and the work of its fibres equals the energy gained plus the energy lost.

**Next:** the wrist's tendons in this arm are held against the bones; [Holding tendons down: retinacula](retinacula.md) shows why that matters.
