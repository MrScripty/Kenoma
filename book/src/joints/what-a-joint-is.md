# What holds a joint together

**The question.** Nothing bolts your forearm to your upper arm. Why does the elbow stay together, and why does it bend in only one way?

So far the simulator has answered by decree: the elbow is a hinge, and a hinge allows one turn and nothing else. That decree hides three things a simulator of the body should be able to report: how hard the bones press on each other, how far the joint gives when it is pushed sideways, and what happens when a ligament is cut. To report them, the joint has to be held together the way a real one is, by parts that push and pull.

By the end you will be able to name the parts that hold the elbow together, describe any pose of the forearm on the upper arm with six numbers, and say which of those six a hinge keeps and what resists the other five.

## The elbow as a mechanism

Three bones meet at the elbow: the humerus of the upper arm, and the ulna and radius of the forearm ([Bones as rigid bodies](../skeleton/rigid-body.md)). A few words for directions are needed before the parts can be described. **Anterior** means towards the front of the body and **posterior** towards the back. **Proximal** means nearer the trunk along the limb, and **distal** farther from it. Medial and lateral, the sides nearest to and farthest from the body, were met in [Ligaments: passive ties](../muscle/ligaments.md). Bending the elbow is **flexion** and straightening it is **extension**.

**Joint surfaces.** The lower end of the humerus carries two smooth surfaces side by side. A **joint surface** is the part of a bone that bears on its neighbour in a joint.

- The **trochlea**, on the medial side, is shaped like a spool or pulley wheel: wide at both rims and narrow in a groove between them.
- The **capitellum**, on the lateral side, is shaped like part of a ball.

The upper end of the ulna is a hook that wraps round the trochlea from behind and below. The inner face of that hook is the **trochlear notch**. The upper end of the radius is a short drum, the **head of the radius**, whose top is a shallow dish that sits against the capitellum. The side of the drum bears on a small notch in the ulna, so that the radius can spin about its own long axis when the palm is turned. These names follow the anatomical description of the three bones by [Miyamura et al. 2019, Materials and Methods](../appendix/sources.md#miyamura2019).

**Cartilage.** Each joint surface is covered by a layer of **articular cartilage**, called cartilage from here on: a smooth, springy tissue. Its work is to absorb shock and to pass load to the bone beneath ([Miyamura et al. 2019, introduction](../appendix/sources.md#miyamura2019)). At the elbow the layer is about a millimetre thick: 0.96 mm on average on the trochlea and 1.08 mm on the capitellum, measured in 20 elbows of elderly donors ([Miyamura et al. 2019, Results](../appendix/sources.md#miyamura2019)). Where two bones of a joint bear on each other, it is cartilage that bears on cartilage.

**Ligaments.** The collateral ligaments tie the humerus to the forearm on each side, as [the chapter on ligaments](../muscle/ligaments.md) described. On the medial side there is an anterior bundle and a posterior bundle. On the lateral side one ligament runs to a ring of tissue round the head of the radius, and another runs to the ulna.

**Capsule.** The whole joint is wrapped in its capsule, the sleeve of tissue met in the earlier chapter, fastened to the bones round the joint surfaces ([Kamineni et al. 2015](../appendix/sources.md#kamineni2015) map its line on the humerus).

**Muscles.** The muscles that cross the elbow press its joint surfaces together whenever they pull ([de Haan et al. 2011, introduction](../appendix/sources.md#dehaan2011)).

A review of experiments on elbows from donors sorts these parts by what happens when each one is released. The fit of the ulna on the humerus, the anterior bundle of the medial ligament and the lateral ligaments are the first line: releasing one of them alone makes the joint loose. The contact of the radius with the humerus, the capsule and the tendons of the forearm muscles are the second line: releasing one of them matters only after the first line has gone ([de Haan et al. 2011, introduction](../appendix/sources.md#dehaan2011)).

## Why a hinge was a good first model

The trochlea is very nearly a **surface of revolution**: a shape made by turning a curve about a straight line, its axis, as a potter's wheel turns a profile into a vase. [The next chapter](surfaces.md) measures how nearly. The notch of the ulna fits round it. A body that fits round a surface of revolution can turn about that surface's axis and stay fitted, the way a wheel turns on its axle. So the easy motion of the ulna is a turn about one line through the humerus, and a hinge about that line describes it well.

How well was measured in seven elbows from donors, moved by hand through their range while the motion of the forearm was tracked. At each moment the forearm was turning about some line. Over the whole range the direction of that line changed by 2.6° seen from the front and 5.7° seen from above, and its position shifted by 1.4 to 2.0 mm ([Bottlang et al. 2000, Results and Table 1](../appendix/sources.md#bottlang2000)). A perfect hinge would give zero for all of these. A second study of elbows from donors sums the joint up as a loose hinge ([Duck et al. 2003](../appendix/sources.md#duck2003); only its abstract was read).

A few degrees and a couple of millimetres do not matter to a simulation that asks where the hand goes or how much torque the muscles make. That is why [Stage 3](../muscle/whole-arm-1d.md) could use a hinge.

## What a hinge cannot show

A hinge is a rule, and a rule has no size. Three questions fall outside it.

- **How hard do the bones press on each other?** The force that one bone exerts on the other through their joint surfaces is the **joint force**, in newtons. A hinge supplies whatever force keeps the bones together and reports none of it. Yet the force is large: the contact force between ulna and humerus may reach twenty times the load in the hand, according to a review that takes the figure from a study not read for this book ([Heijink et al. 2016](../appendix/sources.md#heijink2016)).
- **How far does the joint give sideways?** The movement a joint allows, under a stated load, in a direction it is meant to resist is its **laxity**. Twenty-eight elbows from donors tipped by 3.6° on average when a valgus torque of 2 N·m was applied ([Callaway et al. 1997](../appendix/sources.md#callaway1997); only the abstract was read). A hinge tips by nothing at all.
- **What happens when a ligament is cut?** A hinge has no ligaments to cut.

## Six freedoms

To let the joint give, the forearm must first be allowed to move in every way a rigid body can. [Joints and degrees of freedom](../skeleton/joints.md) counted those ways: a free rigid body has six degrees of freedom, three slides and three turns. For the ulna on the humerus the six are named as follows. This book calls them the six **freedoms** of the joint.

| Freedom | What moves | Measured in |
|---|---|---|
| Slide forward | the ulna shifts towards the front of the humerus (anterior) | millimetres |
| Slide towards the shoulder | the ulna shifts up the arm, into the humerus (proximal) | millimetres |
| Slide outward | the ulna shifts away from the body (lateral) | millimetres |
| Bend | the forearm turns about the hinge axis (flexion) | degrees |
| Tip | the forearm tips sideways: outward is valgus, inward is varus | degrees |
| Twist | the ulna turns about the long axis of the forearm | degrees |

Six numbers, one for each freedom, say exactly where the ulna is and which way it faces. Together they are the joint's **pose**. A hinge fixes five of the numbers at zero and leaves only the bend. The radius stays on the ulna throughout: in this part of the book it keeps the one turn it had, about the forearm's long axis, and that turn is held still.

## Removing five freedoms, softly

A real elbow removes the same five freedoms, but it removes them with forces.

Push the ulna towards the shoulder and its cartilage is squeezed against the cartilage of the trochlea. Squeezed cartilage pushes back, harder the more it is squeezed. Pull the forearm away and the ligaments come taut and pull back. Tip the forearm outward and the medial ligament is stretched while the lateral surfaces are pressed together. In every case the joint answers a movement with a force that opposes it and grows with it. Cartilage can only push and a ligament can only pull, so the two work as a pair: the surfaces stop the bones from closing and the ligaments stop them from parting.

This is what "softly" means. A hinge removes a freedom completely: no force, however large, moves it. Cartilage and ligament remove a freedom the way a spring does: a small force moves it a little, a large force moves it more, and the amount it moves is the laxity.

Energy gives the same picture in one sentence. Squeezed cartilage and stretched ligament store energy, as a spring does ([Energy and work](../rigid/energy.md)). Think of the stored energy as a landscape over the six freedoms. Along five of them the ground rises steeply on both sides, and along the sixth, the bend, it is nearly level. The joint is a ball in a narrow valley: free to run along the valley floor, and pushed back whenever it climbs a wall. The force that pushes it back is the steepness of the wall, a fact that [Cartilage in contact](contact.md) returns to.

## A worked example

**Counting.** A free ulna has 6 freedoms. A hinge leaves 1, so the joint surfaces and the ligaments between them have 5 to resist.

**What one degree means at the hand.** In the arm this book models, the wrist lies 25.4 cm from the centre of the elbow. A turn carries a point along an arc whose length is the distance from the axis multiplied by the angle in [radians](../math/derivatives.md).

| Quantity | Calculation | Result |
|---|---|---|
| 2° in radians | $2 \times \pi \div 180$ | 0.0349 rad |
| Wrist travel for 2° of tip | $254 \times 0.0349$ | 8.9 mm |
| Wrist travel for the measured 3.6° | $254 \times 0.0628$ | 16.0 mm |
| Wrist travel for a 0.5 mm slide | the slide itself | 0.5 mm |

A laxity of a few degrees is a movement of a centimetre or more at the hand. A slide of half a millimetre is invisible at the hand, and it is more than a quarter of the thickness of the cartilage between the ulna and the humerus.

## Try it

The lab shows the right elbow of the arm model with the hinge removed. For each bend it first puts the forearm in its **resting pose**, the pose in which the unloaded joint sits with every push and pull in balance. How that pose is found is the subject of [Finding the pose where every force balances](balance.md). The other five sliders move the forearm away from rest.

<kenoma-lab name="six-freedoms"></kenoma-lab>

1. **Check the worked example.** The lab opens bent to 90° and tipped 2° outward. The wrist reads 8.86 mm from its resting place. The joint pushes back along the tip with −1.56 N·m: a torque that tries to close the tip. Two of the five ligament bundles are under tension and 27.0 mJ is stored in them.
2. **Let it rest.** Set the tip to 0°. The wrist reads 0, and the push along the tip is 0: this is the resting pose. A little is still stored, 3.1 mJ in ligaments and 0.2 mJ in cartilage, because at rest three bundles are slightly stretched and hold the surfaces together with 12 N.
3. **Predict, then check.** Choose "slide towards the shoulder" as the moved freedom and slide the ulna 0.5 mm that way, into the humerus. Half a millimetre: how hard will the joint push back? The cartilage overlap rises to 0.38 mm and the push through cartilage to 628 N, the weight of a light adult. The energy stored in cartilage is 97.5 mJ.
4. **Slide the other way.** Set the same slider to −0.5 mm. The push along the slide is now 22 N in the other direction. Pulling the bones apart is resisted twenty-seven times less at this distance than pushing them together: the cartilage no longer stands in the way, and the ligaments that hold on are still in the soft first part of their stretch.
5. **Slide outward.** Put that slider back to 0, choose "slide outward" and set it to 0.5 mm. The push back is 7.8 N. The ridge of the notch has a little room in the groove of the trochlea, and within that room only the ligaments resist.
6. **Tip the other way.** Put the slides back to 0, choose "tip outward" and set the tip to −2°, towards varus. The push back is 14.7 N·m, more than nine times that of step 1, and the cartilage carries 837 N. The lab tips the forearm about a fixed line through the middle of the joint and holds the slides still, which drives the medial rim of the trochlea into the notch. A joint that is free to slide while it tips finds an easier way, as [Stage 4](real-elbow.md) will show.
7. **Bend.** Put the tip back to 0, choose "bend" and press **Play**. The forearm swings through 80° and the stored energy hardly changes. The plot shows it for every bend from 0° to 140°: it stays below 18 mJ, and most of that comes in the last 20°, where the posterior bundle is stretched. Compare the 98 mJ of half a millimetre in step 3.

## Check against measurement

**The hinge.** The lab's bend follows the joint's own resting poses, which do not lie exactly on a turn about one line. How far they stray, and how that compares with the 2.6° to 5.7° and 1.4 to 2.0 mm measured in elbows from donors, is reported in [Stage 4](real-elbow.md).

**Who resists what.** In four elbows from donors, parts were cut one at a time and the loss of resistance was measured. With the elbow at 90°, the medial collateral ligament supplied about 55% of the resistance to valgus. The joint surfaces supplied 75% of the resistance to varus, the capsule 13% and the lateral ligament 9%. Against pulling the forearm straight off the humerus, the capsule supplied 85% of the resistance with the elbow straight, and the medial ligament 78% at 90° ([Morrey and An 1983](../appendix/sources.md#morrey1983); only the abstract was read, and it calls the study preliminary). The lab agrees in kind: tipping outward stretches the medial bundles (step 1), tipping inward loads the cartilage (step 6), and pulling apart is left to the ligaments (step 4). It cannot agree in amount, because it has no capsule.

**Laxity.** Tipped 2° outward with the other freedoms held, the lab's joint pushes back with 1.56 N·m. Eight elbows from donors tipped 2.52 ± 0.80° at 90° under 2 N·m ([Liu et al. 2022, Table 2](../appendix/sources.md#liu2022mcl)). The two numbers are close, but they do not describe the same experiment: in the measurement the other freedoms were free. The comparison is made properly in [Stage 4](real-elbow.md).

## What this model leaves out

- **The capsule.** Nothing wraps the joint. For the capsule of the elbow, one modelling group reports finding no mechanical properties in the literature ([Rahman et al. 2018, Discussion](../appendix/sources.md#rahman2018msk)). [Stage 4](real-elbow.md) shows what its absence costs. The tissue arm, which comes later, wraps its elbow in a capsule of bricks with two families of fibres, described in [Fabrics: two families of fibres](../interfaces/fabrics.md); this joint model has none.
- **Bone meeting bone at the ends of the range.** Nothing in the model stops the joint when it is fully bent or fully straight.
- **Muscles and gravity.** The lab's joint is unloaded. [Stage 4](real-elbow.md) adds both.
- **The turning of the radius.** The radius is held in the palm-forward position on the ulna.
- **How the pose is found.** The lab starts from a resting pose and holds whatever the sliders say. A joint under load settles in all five freedoms at once: [Finding the pose where every force balances](balance.md).
- **Where the shapes and the numbers come from.** The joint surfaces are the subject of [the next chapter](surfaces.md), the cartilage of [Cartilage in contact](contact.md) and the ligaments of [Ligaments between real bones](ligaments-3d.md).

## Summary

- The elbow is held together by cartilage-covered joint surfaces that push, ligaments and a capsule that pull, and muscles that press the surfaces together.
- The trochlea is nearly a surface of revolution, so the ulna's easy motion is a turn about its axis. Measured elbows stray from a perfect hinge by 2.6° to 5.7° and 1.4 to 2.0 mm.
- A hinge reports no joint force, no laxity and nothing about a cut ligament.
- The pose of the ulna on the humerus is six numbers: three slides, the bend, the tip and the twist.
- A real joint resists five of the six with forces that grow with the movement. The stored energy is a narrow valley whose floor is the bend.

**Next:** the valley's walls are made by the shapes of the joint surfaces, so the first task is to describe those shapes: [Joint surfaces: fitting shapes to bone](surfaces.md).
