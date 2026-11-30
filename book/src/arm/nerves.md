# Nerves that slide

**The question.** When you bend your elbow, the nerves that cross it have to follow a path that gets longer on one side of the joint and shorter on the other. Does a nerve stretch to follow it, or slide, and does the arm's model have to carry its nerves at all?

A nerve that is stretched too far stops carrying signals and loses its blood supply, so how far each nerve is stretched in a pose is something a body simulator can usefully report. To report it, the model has to place each nerve, follow it through every motion and decide how it shares a change of path between stretching and sliding. That share is set by the tissue that holds the nerve along its length, and it is very different in a living arm and in an arm from a donor. This chapter shows how the model's nerves are built and how the measurements of both kinds are used.

By the end you will be able to work out how far a nerve's path lengthens over a joint, how much of that it takes as stretch if it slides freely or if it is held, and read the model's nerve strains against measurements made on living and on donated arms.

## The idea, in small steps

**Nerves.** A **nerve** is a cord of fibres that carry signals between the spinal cord and the muscles and skin, wrapped in layers of tougher tissue that carry its tension. The arm's nerves leave the spinal cord in the neck as **spinal roots**, numbered C5 to C8 and T1 after the vertebrae they pass between. The roots join, divide and join again in the **brachial plexus**, a network in the neck and armpit, and leave it as the nerves of the arm.

**Eight lines.** The model has eight lines, each from its spinal root to where the nerve ends:

- the **median nerve**, down the front of the upper arm, in front of the elbow and through the middle of the forearm to the thumb, index and middle fingers, with its branch the **anterior interosseous nerve**, which runs deep in the forearm;
- the **ulnar nerve**, down the inner side of the upper arm, behind the inner knob of the elbow (the "funny bone") and along the little-finger side of the forearm to the ring and little fingers;
- the **radial nerve**, which winds round the back of the humerus to the outer side of the elbow and there divides into the **posterior interosseous nerve**, to the muscles on the back of the forearm, and the **superficial radial nerve**, to the skin on the back of the hand;
- the **musculocutaneous nerve**, to the muscles on the front of the upper arm;
- the **axillary nerve**, round the neck of the humerus to deltoid.

Which root each line follows through the plexus is a judgement: C7 for the median and radial nerves, C8 for the ulnar, C6 for the musculocutaneous and C5 for the axillary.

**Where the paths come from.** The atlas the model's bones come from has no nerves of the arm. The paths come from an open set of points placed by textbook anatomy on a three-dimensional whole body, two to eleven points per nerve, which give the courses described above ([AnatomicMaps 2024](../appendix/sources.md#anatomicmaps2024)). Where those points disagree with measurements of the places a nerve passes, the measurement wins. Each of these is measured in donated arms, and the model holds each point at the measured mean:

| Where | Measured | Source |
|---|---|---|
| Arcade of Struthers, a band over the ulnar nerve above the elbow | 48.2 mm from the medial epicondyle | [Patra et al. 2026](../appendix/sources.md#patra2026) |
| Arch of flexor digitorum superficialis, which the median nerve passes under | 75 mm from the medial epicondyle | [Caetano et al. 2018](../appendix/sources.md#caetano2018fds) |
| Origin of the anterior interosseous nerve | 47.1 mm below the line between the epicondyles, the mean of two series | [Ankolekar et al. 2021](../appendix/sources.md#ankolekar2021); [Caetano et al. 2018](../appendix/sources.md#caetano2018ain) |
| Origin of the median nerve's palmar branch | 48.6 mm above the wrist | [Conti Mica et al. 2016](../appendix/sources.md#contimica2016) |
| Origin of the ulnar nerve's dorsal branch | 51 mm above the wrist | [Root et al. 2013](../appendix/sources.md#root2013) |
| Arcade of Frohse, where the posterior interosseous nerve enters supinator | 22 mm below the joint between the radius and the humerus | [Qawasmi et al. 2025](../appendix/sources.md#qawasmi2025pin) |
| Where the superficial radial nerve comes up between two muscles | 85.9 mm above the tip of the radius, the mean of two series | [Samarakoon et al. 2011](../appendix/sources.md#samarakoon2011); [Folberg et al. 2009](../appendix/sources.md#folberg2009) |

Two places have no measured distance and are judged: the cubital tunnel is placed under its roof, midway between the medial epicondyle and the olecranon, and the passage between the two heads of flexor carpi ulnaris 30 mm below the line between the epicondyles. Above the tunnel the ulnar nerve enters the **retrocondylar groove**, the bony gutter on the back of the medial epicondyle, at the groove's top end ([Przyklenk et al. 2024](../appendix/sources.md#przyklenk2024)), found on the model's humerus 24 mm above the elbow's axis.

**Tunnels and rings.** On its way a nerve passes through **tunnels**: narrow passages walled by bone, ligament or muscle, such as the **cubital tunnel** behind the medial epicondyle, through which the ulnar nerve passes the elbow, the [carpal tunnel](../muscle/retinacula.md) at the wrist, and **Guyon's canal**, through which the ulnar nerve passes the wrist beside the pisiform. In the model each tunnel, and each other fixed place of the table, is a **ring**: a point carried by a bone, through which the line passes and along which it can slide. One is not carried by a single bone. The cubital tunnel's roof is a fibrous band, the **retinaculum**, from the medial epicondyle on the humerus to the olecranon on the ulna, 32.1 ± 4.8 mm long in 60 donated elbows ([Munro et al. 2024](../appendix/sources.md#munro2024)); the model's is 30.7 mm with the arm straight. As the elbow bends, the olecranon end turns with the ulna, so the place where the nerve passes under the roof's edge moves down along its course. The model's tunnel is that place, a **roof station**.

**The bed and the slide.** Between the rings a nerve lies in its **bed**: a channel of loose tissue that lets it glide. How far the nerve moves along its bed at one place during a motion is its **excursion**, or slide. Excursion is measured, in living people, by following the pattern of the nerve in ultrasound images, and in donated arms by marks on the nerve.

**How the bed lengthens at the elbow.** A nerve that passes a distance $r$ (in metres) from the axis the elbow turns about lies on the outside of the bend on one side of the joint. When the elbow turns by an angle $\Delta\theta$ (in radians), the nerve's path round the joint lengthens by

$$\Delta \ell = r\,\Delta\theta.$$

In words: the path round a joint grows like the rim of a wheel, by the radius times the angle. The ulnar nerve lies behind the elbow, so its path lengthens as the elbow bends; the median nerve lies in front, so its path lengthens as the elbow straightens. The model holds each on a cylinder about the elbow's axis of the nerve's own distance from it: 11.0 mm for the median nerve, 9.7 mm for the ulnar.

**Already stretched.** A nerve in the body is already stretched: cut, it shortens. Its **in situ strain** is its strain in the body in a neutral pose, measured from the length it shrinks to when cut. In rabbits it is 11 % ([Kwan et al. 1992](../appendix/sources.md#kwan1992)); rat nerves cut an hour after death retract less than half as far as fresh ones ([Georgeu et al. 2005, abstract](../appendix/sources.md#georgeu2005)), so nerves from donors understate it, and no direct human value exists. The model judges 8 %: every line carries a strain of 0.08 in the model's reference pose, and its slack length is set to give it.

**How hard a nerve pulls.** A nerve stretched a little pulls very little, because its wavy fibres straighten first; stretched further, it stiffens. The model's law has the same two parts as a tendon's ([Tendon: a stiff spring in series](../muscle/tendon.md)). With $\varepsilon$ the strain from slack and $\sigma$ the stress (in pascals), up to the end of the toe at $\varepsilon^* = 0.18$:

$$\sigma = A\left(e^{B\varepsilon} - 1\right),$$

and beyond it a straight line of slope 15 MPa, a judged value inside the 8.7 to 26 MPa measured in human nerves and plexus ([Kerns et al. 2019, abstract](../appendix/sources.md#kerns2019); [Perruisseau-Carrier et al. 2024, abstract](../appendix/sources.md#perruisseaucarrier2024)). In words: the stress grows faster and faster through the toe, then evenly. The two constants are fixed by two conditions: the curve passes through the stress of 0.05 MPa that rabbit nerves carry at their in situ strain of 0.11 ([Kwan et al. 1992](../appendix/sources.md#kwan1992)), and its slope at the end of the toe is 15 MPa. That gives $A$ = 1.583 kPa and $B$ = 31.67, and a stress of 0.47 MPa at the end of the toe. The law is derived: its shape comes from animal nerves, because no human nerve has a published curve of this kind. At the in situ strain the stress is 18.4 kPa. Times each nerve's cross-section, that is a tension of 0.15 N in the median nerve, 0.11 N in the ulnar and 0.070 N in the musculocutaneous, whose cross-section is the mean of 107 healthy adults' ([Bae & An 2021](../appendix/sources.md#bae2021)). Two lines, the anterior interosseous and the axillary, have no measured cross-section and report no tension.

**A cable through rings.** Each line is a cable that can pull but not push, like a muscle's path ([Leverage: moment arms and wrapping paths](../muscle/moment-arms.md)). If the rings and the bed held it not at all, its tension would be the same all along it, and so would its strain. Then a change in the length of the path anywhere is shared out over the whole nerve, from root to fingertip.

**A bed that grips.** A real bed holds the nerve. The model gives every line with a cross-section a grip along its whole length: the bed's pull on each metre of nerve grows in proportion to how far the nerve has slipped against it, up to a limit $f$ (in newtons per metre of nerve), reached at 5 mm of slip; beyond that the nerve slides and the bed pulls with $f$. The 5 mm is a judgement, by analogy with the tissue that holds the tendons in the carpal tunnel. The bed remembers how far it has slipped, so a motion is followed in steps of at most a degree. At each step the model finds the slide at every millimetre of every nerve for which the tension on either side of each piece balances the bed's pull on it.

**Living and dead.** The grip of the bed is not the same in a living arm and in a donated one.

- **The cadaver bed**, $f$ = 18.7 N/m, is derived from measurements in ten embalmed human arms ([Kleinrensink et al. 1995](../appendix/sources.md#kleinrensink1995)). The median nerve's tension was measured 2 cm above where it passes pronator teres, near the elbow, and 2 cm above the wrist; it fell between the two, and spread over the length of the model's median nerve between those places the fall is 16.5 N/m when the elbow was straightened and 21.0 N/m when the wrist was bent back. The bed is the mean of the two. A 10 mm piece of a rat's nerve, left in its bed and pulled along it, held 0.38 N, which is 38.1 N/m ([Smit et al. 2004](../appendix/sources.md#smit2004)).
- **The living bed**, $f$ = 0.05 N/m, is derived by fitting the model to two measurements of living people, the median nerve's slide in the forearm ([Tomažin et al. 2026](../appendix/sources.md#tomazin2026)) and its strain with the wrist bent back ([Dilley et al. 2003, abstract](../appendix/sources.md#dilley2003)), both by ultrasound. No living bed has been measured.

The living value is hundreds of times smaller for a reason that can be checked: the median nerve's tension in the body is only 0.15 N, so a bed holding the nerve with even a few tenths of a newton per metre would stop it sliding as far as living nerves are seen to slide. A living nerve does not need to slide far against its bed, because much of the change in its path is taken up by straightening a slightly wavy course ([Dilley et al. 2007, abstract](../appendix/sources.md#dilley2007)), which the model's straight lines do not have. The living bed is the model's default; the cadaver bed is used only to compare with measurements on donated arms, so that each comparison is like for like.

## A worked example

Bend the elbow from straight to a right angle, 90° or $\pi/2$ radians, and follow the ulnar nerve.

- **How far its path lengthens behind the elbow:** $9.7\ \text{mm} \times \pi/2$ = 15.3 mm. The whole line, measured in the model from root to fingertip, lengthens by 15.3 mm too.
- **If it slid freely:** the 15.3 mm is shared over the whole nerve, whose slack length is 738 mm. Its strain rises by $15.3 / 738$, about 2.1 %; the model gives 2.07 %, the same at every point.
- **If it were tied** at the arcade of Struthers and between the heads of flexor carpi ulnaris, 81 mm apart along the nerve, the 15.3 mm would all be taken by that piece: a strain of $15.3/81$, about 19 %.

In fresh donated arms the strain of the same piece over the same bend is 9.3 % on average ([Mihata et al. 2025](../appendix/sources.md#mihata2025)): between the two limits. The bed is what puts a real nerve between them.

## Try it

The laboratory lays the ulnar or the median nerve out straight, from its root to its finger, with its named rings, and follows it as the elbow bends from the start bend to the chosen bend. The arrows show how far the nerve has slid at each ring, magnified five times. The first plot shows the slide at every point of the nerve, the second how much each piece of nerve between neighbouring rings has stretched. **What holds the nerve in its bed** chooses frictionless rings, the living bed or the cadaver bed.

<kenoma-lab name="nerve-bed"></kenoma-lab>

1. **Check the worked example.** The lab opens with the ulnar nerve in frictionless rings, bent from 0° to 90°. The whole nerve lengthens 15.3 mm, and the piece from the arcade of Struthers to the cubital tunnel stretches by 2.07 %, as much as the whole: the strain plot is flat.
2. **Predict, then check: the cadaver bed.** Choose the cadaver bed and predict where the strain will go. The piece over the elbow now stretches 8.01 % and the strain plot rises to a peak at the elbow; the slide dies away along the nerve on either side.
3. **A measurement in donated arms.** Keep the cadaver bed and bend to 140°. The nerve slides 7.78 mm at 3 cm above the cubital tunnel and 1.37 mm at 14 cm, beside the markers of 7 ± 3 mm and 2 ± 2 mm measured in eleven fresh arms.
4. **The living bed.** Choose the living bed and bend to 90° again. The piece over the elbow stretches 2.19 %, hardly more than in frictionless rings: the living bed barely holds the nerve.
5. **The median nerve in a living arm.** Choose the median nerve, the living bed, a start of 90° and a bend of 0°. It slides 3.81 mm in the distal forearm, beside the 3.8 ± 1.2 mm measured by ultrasound in twenty living adults.
6. **Play.** Press **Play** to bend the elbow fully and bring it back. In frictionless rings the nerve returns to where it was; in the cadaver bed it does not quite, because the bed has slipped and remembers it.

## Check against measurement

Each comparison is made like for like: the paper's motion is set, the quantity it measured is computed the way it measured it, and the bed is the subjects' bed.

| Measured | Subjects | Measured value | Model |
|---|---|---|---|
| Median nerve's slide in the distal forearm, elbow 90° to straight | 20 living adults, ultrasound ([Tomažin et al. 2026](../appendix/sources.md#tomazin2026)) | 3.8 ± 1.2 mm | 3.81 mm (living bed) |
| Median nerve's slide in the upper arm, the same motion | living, ultrasound ([Dilley et al. 2003, abstract](../appendix/sources.md#dilley2003)) | up to 10.4 mm | 5.17 mm (living bed) |
| Median nerve's strain in the forearm for 40° of wrist extension | living, ultrasound ([Dilley et al. 2003, abstract](../appendix/sources.md#dilley2003)) | 1.1 %, SEM 0.2 % | 1.03 % (living bed) |
| Ulnar nerve's strain from the arcade of Struthers to the cubital tunnel, elbow straight to 90°, shoulder raised 60°, forearm fully turned palm up and wrist fully bent back | 7 fresh-frozen arms, 2 women and 5 men, 66.4 ± 1.6 years ([Mihata et al. 2025](../appendix/sources.md#mihata2025)) | 9.3 ± 2.6 % | 6.84 % (cadaver bed, cut at the plexus, the bared stretch opened) |
| The same piece, elbow at 90°, palm up, wrist from fully bent forward to fully bent back | the same 7 arms | 2.8 ± 1.9 % | 0.08 %: **fails** |
| How far each of the piece's six 1 cm segments glides towards the tunnel, the same wrist motion | the same 7 arms | 1.9 ± 1.1 to 5.4 ± 2.9 mm, rising towards the tunnel | 0.10 to 0.14 mm: **fails** |
| The same piece, elbow at 90°, wrist bent back, forearm from fully palm up to fully palm down | the same 7 arms | −0.1 ± 0.5 % | 0.00 % |
| Ulnar nerve's slide 3 cm and 14 cm above the medial epicondyle, straight to full bend | 11 fresh arms ([Novak et al. 2012, abstract](../appendix/sources.md#novak2012)) | 7 ± 3 and 2 ± 2 mm | 7.78 and 1.37 mm (cadaver bed) |

Every value but two is inside its measured spread. The two that are not are the ulnar nerve in Mihata's dissected arms as the wrist bends, as a strain and segment by segment, explained below. The living bed changes the median nerve's slide in the forearm little: in frictionless rings it is 3.98 mm. The ± values are standard deviations, except for the forearm strain, where the abstract gives only the **standard error of the mean** (SEM): how far the mean of a group is likely to be from the mean of everyone, the standard deviation divided by the square root of the number of subjects. It is narrower than the standard deviation, so holding the model to it is stricter.

**Why one comparison was replaced.** The model's first nerves were set beside the median nerve's strain of "1.0 to 1.1 % per joint" in living arms. The model's whole median nerve stretches 2.21 % as the elbow straightens from 90°, twice that. But the published figures are not strains over the elbow: they are the strains in the forearm added by bending the wrist back 40°, and by raising the arm sideways 80°; for the elbow the paper gives only a slide ([Dilley et al. 2003, abstract](../appendix/sources.md#dilley2003)). The group measures strain as the difference between the nerve's slides at two places in the forearm divided by their distance apart ([Julius et al. 2004](../appendix/sources.md#julius2004)). Measured the same way, between the arch of flexor digitorum superficialis and the origin of the palmar branch, 140.1 mm apart, for 40° of wrist extension, the model gives 1.03 %, inside the band; in frictionless rings it gives 0.96 %. The old comparison set a strain over the elbow beside a strain in the forearm for another joint's motion: unlike things. Its replacement measures the same quantity in the same way.

**Like for like with Mihata's arms.** The donated arms of the ulnar comparison ended at the shoulder blade, which was screwed to a plate with the arm raised 60° ([Mihata et al. 2025](../appendix/sources.md#mihata2025)): their nerves had no spinal root to pull against. The model's line is tied at its root, so raising its arm stretches the whole nerve before the elbow moves. To match the specimens, the model cuts the ulnar line where it leaves the plexus, lets the free end draw back in the cadaver bed, raises the shoulder 60° and then bends the elbow. The paper does not say where the plexus was cut, so that place is a judgement.

The paper's methods say one thing more. The nerve was reached through the septum 3 cm above the arcade of Struthers and laid bare along the septum down to the cubital tunnel, where beads were sewn under its sheath 1 cm apart to measure its strain. A nerve laid bare has no bed there. So the model opens its bed over that stretch too: no grip between the arcade and the tunnel.

The posture is the paper's own. Its table says the forearm was turned palm up and the wrist bent back, and its discussion says how far: "maximum forearm supination, and maximum wrist extension". The model takes the ends of its own ranges, 85° palm up and 79° back; those are ranges measured in living people, standing for the specimens' (a judgement).

Measured that way, the piece stretches 6.84 % over the bend, inside the band of one standard deviation the comparison uses (6.7 to 11.9 %) about the measured 9.3 ± 2.6 %, near its low edge. Until the nerve's turn was moved onto the groove (below) it stretched 6.39 % and failed. With the forearm and wrist as the model's resting arm has them it stretches 6.79 %; with the bed left intact, 7.80 %; with the line tied at its root and the shoulder at rest, as the laboratory does, 8.01 %. None of those is how the arms were tested.

**Where the nerve turns.** Every study that looked finds the ulnar nerve's path lengthening behind the medial epicondyle and just above it: the largest strain directly behind the epicondyle in 20 donated arms ([Toby & Hanesworth 1998, abstract](../appendix/sources.md#toby1998)), the largest slide 2 cm above it ([Nagashima et al. 2021, abstract](../appendix/sources.md#nagashima2021)), and a slack stretch just above it taken up as the elbow bends ([Novak et al. 2012, abstract](../appendix/sources.md#novak2012)). The model's nerve at first turned round the elbow only beyond its tunnel, and both ends of Mihata's piece were carried by the humerus. Now it enters its groove at the groove's top end, turns from there, and the tunnel is the roof's edge, which moves 9.5 mm down the course as the elbow bends to 90°. Four readings of the same run, none of them a test:

- **With no slide at all.** If the nerve could not slide through either end of the piece, its strain would change only as much as the bed between them lengthens: from 47.45 to 56.90 mm, 21.0 % of the piece's slack length. Before, the bed did not lengthen at all (48.86 mm straight and bent), so no grip could have brought the piece to Mihata's 9.3 %; now one could.
- **Along the piece.** Mihata's six 1 cm segments stretch more the nearer they are to the tunnel, from 6.4 % to 14.1 %. The model's stretch 6.84 % in every one, because its piece is laid bare and nothing grips it between the arcade and the tunnel. In the arms the nerve still lay on bone in its groove, and the stretch peaks where it turns; a grip of the groove on the nerve is not measured.
- **From slack.** Mihata's strains are taken from each segment's length after it was cut out, its slack length. The nerves were below it with the elbow straight, −4.6 ± 4.0 %, and +4.7 ± 3.2 % at 90°: half the change is slack being taken up as the nerve straightens. The model's piece is +7.95 % and +14.80 % from slack, because the model gives every nerve an 8 % stretch in its resting pose and has no waviness. A wavy stretch sized to make each segment's strain Mihata's with the elbow straight (a judgement, no source sizes it) raises the piece's change to 10.18 %, still the same in every segment; the model keeps it off.
- **The beads as laid.** The beads were sewn on with the elbow at 45° and the forearm and wrist level. Laid there in the model and carried with the nerve, they give the same 6.84 %.

How far the nerve lies behind the elbow's axis as it turns is not measured either. The model takes the tunnel's own offset, 9.7 mm; with 9.2 mm, the bone's surface behind the axis plus the nerve's radius, the piece stretches 6.54 %, and with 12.6 mm, enough to clear the bone just above the axis, 8.23 %. The comparison is not tuned to either.

**Bending the wrist and turning the forearm.** In the same seven arms, with the elbow at 90° and the forearm palm up, bending the wrist from fully forward to fully back added 2.8 ± 1.9 % to the piece, and turning the forearm from palm up to palm down changed it by −0.1 ± 0.5 % ([Mihata et al. 2025](../appendix/sources.md#mihata2025)). Set the same way on the same specimen, the model gives 0.08 % and 0.00 %. The forearm agrees. The wrist fails: the forearm's stretch of bed below the tunnel is intact and grips in the cadaver bed, so almost none of the wrist's pull reaches the elbow. The same paper measured how far each segment glides towards the tunnel as the wrist bends back, at 90°: 1.9 mm in the top segment rising to 5.4 mm at the tunnel. The model's segments glide 0.10 to 0.14 mm, and that comparison fails too. Before this, the model compared a wrist motion of ±60° with the line tied at its root, the shoulder at rest and the bed intact: unlike conditions, now replaced.

**Where the radial nerve divides.** Three series of donated arms, read in full, measured where the radial nerve divides: 6.7 mm below the elbow's axis in 29 fresh arms ([Qawasmi et al. 2025](../appendix/sources.md#qawasmi2025pin)), 20.9 mm above the medial epicondyle in 20 embalmed arms ([Theeuwes et al. 2017](../appendix/sources.md#theeuwes2017)) and 12 mm above the line between the epicondyles in 30 embalmed arms ([Caetano et al. 2020](../appendix/sources.md#caetano2020rb)). The model places the division at their **subject-weighted mean**: each series' mean, measured along the model's forearm, counted once for each arm in the series. That is 13.2 mm above the elbow's axis, so the two branches, not the trunk, cross the elbow. Weighting each series by its spread instead was rejected, because one series' printed spread cannot be true: its standard deviation, its 95 % interval and its range contradict each other.

**The radial nerve at its septum.** In 20 arms of 10 fresh-frozen bodies (8 men and 2 women, 74.1 ± 5.7 years), with triceps split to reach the nerve, the point where the radial nerve meets the lateral septum moved up the humerus as the elbow bent: its distance from the lateral epicondyle grew by 1.2 to 3.4 mm by 30° to 90° ([Suwannaphisit et al. 2021](../appendix/sources.md#suwannaphisit2021)). Set the same way, with the bed opened over the groove, the model's nerve at the septum moves up by 0.10 to 0.14 mm in the cadaver bed, and 3.6 to 10.6 mm in frictionless rings; the measurement lies between. It is printed, not tested: the means are of different arms at each angle, taken with calipers, and their spreads behave like standard errors although labelled standard deviations.

**What the model does not match.** In studies that exposed the nerves and marked them, the nerves slid as far as frictionless rings would let them, and further than the cadaver bed lets them: the median nerve 12.3 mm at the elbow over a full bend and 19.6 mm at the wrist over its range, the ulnar 5.1 mm at the elbow (the model's, in the cadaver bed, 5.09 mm where it enters its groove) and the radial 8.8 mm ([Wright et al. 1996, abstract](../appendix/sources.md#wright1996); [Wright et al. 2001, abstract](../appendix/sources.md#wright2001); [Wright et al. 2005, abstract](../appendix/sources.md#wright2005)). Opening a nerve to mark it frees it from its bed, but how much of the bed was left is not in the abstracts. In living people the ulnar nerve hardly slides at the heads of flexor carpi ulnaris as the elbow bends, 0.7 ± 0.2 mm ([Dilley et al. 2007, abstract](../appendix/sources.md#dilley2007)), because it straightens instead; the model's straight line slides several millimetres there.

**Does the arm feel its nerves?** A nerve's tension times its distance from a joint's axis is the moment it would exert on the joint. In the living bed the largest, in any line, about the elbow or the wrist, as the wrist bends from 40° back to 40° forward with the elbow at a right angle, is 0.16 % of the 2.29 N·m with which the weight of the forearm and hand turns the elbow when the forearm is level. Even in the cadaver bed at a full bend, where the ulnar nerve pulls 2.40 N, it is 0.97 %. So the model's nerves are **one-way coupled**: they follow the arm's pose and push nothing back on it.

**How far is too far?** The strain beyond the in situ length at which a nerve's function suffers has been measured in animals ([Kwan et al. 1992](../appendix/sources.md#kwan1992)): about 6 % slows the signals within an hour, reversibly; about 12 % nearly blocks them; about 15 % stops the blood flow; about 25 % tears the nerve's sheath. Blood flow is about halved near 8 % ([Clark et al. 1992, abstract](../appendix/sources.md#clark1992)). In the same wrist motion no line passes any of these: the largest strain beyond in situ anywhere is 2.8 %, in the ulnar nerve.

## The bed in the tissue arm (28 November 2026)

**What a bed grips against.** A bed holds a nerve against something: its **ground**. In every comparison above the motion is set on the bones alone, so the rings and the bed are carried by the bones. In the [tissue arm](whole-arm-3d.md) the muscles round a nerve change shape, and some of them slide centimetres along the humerus. Where a point of the nerve's bed is carried by tissue, the ground there moves with the tissue. How far it has moved along the nerve, measured from where the bones alone would carry it, is that point's **ground offset**.

**Not the muscle beside it.** A first rule bound each gripped point of a nerve to any muscle body within the nerve's radius plus 2.5 mm. On the recorded 2 kg curl the ground then moved by −68.8 to +32.1 mm. Most of that came from points bound to the short head of biceps, which slides 3 to 6 cm up the humerus as it shortens. But a nerve does not slide on the belly of a muscle beside it. In nine fresh-frozen arms, with the arm raised, tilting the neck to the other side moved and stretched the median nerve at the elbow while biceps, beside it, did not change ([Bueno-Gracia et al. 2022, abstract](../appendix/sources.md#buenogracia2022)).

**The tissue that wraps it.** So the ground is now the tissue each stretch of a nerve is embedded in, read stretch by stretch from the anatomy ([Gray 1918, pp. 934–944](../appendix/sources.md#gray1918)):

| Nerve | Stretch | Embedded in | Ground in the model |
|---|---|---|---|
| Median | the bicipital groove to above the elbow | the sheath of nerves and vessels along the front of the medial septum, held to it but not in it | the bones (below) |
| Median | above the elbow to pronator teres | under the bicipital aponeurosis | the bones (the aponeurosis is off by default) |
| Median | between the two heads of pronator teres | pronator teres | **the body of pronator teres** |
| Ulnar | the upper arm to the cubital tunnel | the medial septum, past the arcade of Struthers, on the medial head of triceps but not within it | the bones |
| Radial | the spiral groove | on the humerus, between the bony origins of the lateral and medial heads of triceps, under the lateral head | the bones (since 28 November; before, the bodies of triceps) |
| Radial | through the lateral septum to where it divides | the lateral septum where it pierces it, then the gap between brachialis and brachioradialis | the bones |
| All | the plexus and armpit; the forearm beyond these | no structure the model has as a body (supinator, flexor carpi ulnaris and coracobrachialis are lines), or a gap between two bellies | the bones |

The septa count as the bones, and this is derived from how the model is built, not measured. Each septum is bound to the humerus along its edge, and the sleeve of fascia slides on the bodies without friction, so the bodies cannot drag them along the arm.

**The spiral groove is bone.** The table first gave the radial nerve's groove to the heads of triceps, reading Gray's "a groove … between the medial and lateral heads" as "within". By the table's own rule a nerve between two bellies is not given either, and what lies under the nerve there is bone. In 27 of 27 donated arms it lay directly on the humerus's lining, the periosteum ([Carlan et al. 2007, abstract](../appendix/sources.md#carlan2007)); in 18 fresh-frozen arms it lay on the periosteum in 56 % and on a thin layer of the medial head's fibres beside their origin on the bone in 44 % ([Qawasmi et al. 2023, abstract](../appendix/sources.md#qawasmi2023rn)). Gray puts the groove between the two heads' origins on the bone (p. 444) and "between the Triceps and the humerus" (p. 943). The lateral head covers the nerve, tied to it only by loose tissue and, in 15 of 20 arms, a band near its origin ([Jenkins et al. 2021, abstract](../appendix/sources.md#jenkins2021)). So that stretch is now carried by the bones. The lateral head's drag, which had pulled the ground down the arm while the nerve itself slides up it there in the bent arm, is kept only as a printed comparison.

**What changed.** Only one nerve is now bound to a body: 8 points of the median nerve to pronator teres. On the recorded curl, as it was recorded again for the tissue arm's latest round, the ground moves by −10.54 to +1.66 mm, the median nerve's only. Grounded on triceps as before, the radial nerve's would move by −0.57 to +3.59 mm on this recording, and its slide at the septum would change by under 0.01 mm. In the living bed the slides differ from those on the bones alone by at most 0.003 mm, and no peak strain changes. The comparisons with measurement are all motions set on bones, so none of them moves.

**Still open.** The model's body of pronator teres is its humeral head alone, which lies in front of the nerve: only 8 of the 33 points of the median nerve's stretch between the two heads come within reach of it, and the ulnar head, the nerve's deep wall, is not a body.

## What this model leaves out

- **The wavy course** that lets a living nerve take up much of a change of path without sliding.
- **Branches as tethers.** A **tether** is anything that ties a sliding nerve to one place. A nerve's branches to muscles may hold it at their origins; their stiffness has not been measured, so the bed is the same everywhere.
- **The plexus's own bed.** The lines run straight through the neck and armpit, tied at the roots, so raising the arm stretches them in a way nothing measured checks.
- **Pressure in the tunnels.** The tunnels have no walls, so the pressure on a nerve, which also harms it, is not computed.
- **Push back on the arm.** The nerves are one-way coupled; at 0.16 % of the forearm's weight moment that is justified.
- **Two lines without a cross-section**, the anterior interosseous and axillary nerves, which slide without a bed.
- **The groove's shape and grip.** The model's humerus shows no groove behind its medial epicondyle, where CT scans of 400 elbows measure one deepening from 168° to 97° ([Przyklenk et al. 2024](../appendix/sources.md#przyklenk2024)); the turn's radius and any grip of the groove on the nerve are not measured. The fresh-frozen arms' wrist series fails (0.08 % against 2.8 ± 1.9 %, and the segments' glide), and the cadaver bed is derived from embalmed arms.
- **The fascia's own motion.** The septa and sleeve that hold most of a nerve's bed are taken as carried by the bones, because a recorded run keeps only the bodies' surfaces.

What the model still lacks, and which checks fail, is kept in [What the model leaves out](limits.md).

## Summary

- Over a joint a nerve's path lengthens by its distance from the axis times the angle: 15.3 mm for the ulnar nerve over a 90° bend.
- A nerve that slid freely would share that over its whole length, about 2 %; one tied either side of the joint would take it all there, about 19 %. A bed that grips puts a real nerve between.
- The model's eight lines run from the spinal roots to the fingers through rings at measured places, with a toe law derived from animal nerves and a bed with a living grip (0.05 N/m, fitted to living arms) and a cadaver grip (18.7 N/m, measured in embalmed arms).
- Compared like for like, every measured slide and strain but two is inside its spread; the comparison of a strain over the elbow with a forearm strain for wrist motion was replaced by the same quantity measured the same way. The ulnar nerve in fresh dissected arms with its septal stretch laid bare now passes for the elbow's bend, 6.84 % against 9.3 ± 2.6 %, since its turn starts on the groove above the tunnel; the wrist's still fails, 0.08 % against 2.8 ± 1.9 %, with its segments' glide.
- In the tissue arm a nerve's bed is carried by the tissue it is embedded in, not by a muscle beside it: pronator teres for the median nerve, the bones elsewhere, the radial nerve's spiral groove included, where it lies on the humerus. Its ground then moves by at most 10.5 mm on the recorded curl, and the slides by at most 0.003 mm.
- The nerves pull with at most 0.16 % of the forearm's weight moment, so they follow the arm and push nothing back.

**Next:** [Arteries and veins](vessels.md) follows the tubes that run beside the nerves.
