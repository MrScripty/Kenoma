# The whole arm in three dimensions

**The question.** What is the arm of tissue bodies made of, how do its pieces move one skeleton together, and what does it show when it lifts a weight?

The earlier parts built each piece on its own: bones on joints, line muscles, a muscle as a body of bricks, contact, attachments, weight, inertia and damping. An arm is all of them at once, and the pieces have to agree. A body of tissue and the line muscle that stands for it should pull alike; a muscle's size should be the size measured in people; the weight in the hand has to be held by the fingers. This chapter puts the pieces together, says what each is in the model as it stands on 19 November 2026, and reads one experiment through: the arm curling 2 kg.

By the end you will be able to list what the tissue arm contains and what it borrows from the line model, work out a muscle's share of the elbow's set from its strength and compare it with a measurement, and read the 2 kg curl's numbers for what they say about the model.

## What the tissue arm is made of

The **tissue arm** is the arm in which some muscles are bodies of tissue; the **line model** is the arm of [Stage 3](../muscle/whole-arm-1d.md), in which every muscle is a line.

**The skeleton.** The bones are the rigid bodies of [Stage 3](../muscle/whole-arm-1d.md): the trunk with the shoulder blade and collar bone, the humerus, the ulna, the radius, the hand and the fingers. In the experiments of this chapter only the elbow moves. The shoulder, the turn of the forearm and the wrist are held where the atlas draws them, and the fingers are held closed on the handle of the weight.

**Nine bodies of tissue.** Nine muscles are bodies: the long and short heads of biceps, brachialis, brachioradialis, the humeral head of pronator teres, extensor carpi radialis longus, and the long, lateral and medial heads of triceps. Each is made from its surface in the anatomy atlas ([A muscle from its surface](../tissue/bodies-from-surfaces.md)) on a lattice of 8 mm cubes, with fibres that follow the muscle's shape, tendon where the atlas draws it thin, and its own measured fibre length. Each is held to its bones at its attachments ([Tissue pulling on bone](../tissue/attachment.md)) and kept out of the bones and out of the neighbours it is paired with by contact ([Tissues that touch](../tissue/contact.md)). Their surfaces have 9,578 corners together, and they hold 690 cm³ of muscle.

**The tissue's physics.** By default the tissue has its own weight and inertia ([Tissue that has weight](../tissue/weight.md), [When tissue's own inertia matters](../solving/inertia.md)); its muscle and tendon relax as [Tissue that loses energy](../solving/damping.md) describes; and each time step is one search for balance of the kind in [Steps near a saddle](../solving/saddles.md).

**Twenty-two line muscles.** Every other muscle with a point of its path on the ulna or beyond pulls on the bones as a line muscle of Stage 3, beside the bodies: the wrist's flexors and extensors, the long muscles of the fingers and thumb, the pronators and supinator, anconeus, and the lumped interossei of the grasp ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)). The muscles of the shoulder have no bodies and, with the shoulder held, take no part in these experiments.

**The grasp.** The weight hangs from a handle held in the fingers ([Holding a weight with the fingers](grasp.md)). In the tissue arm the fingers are held closed on it. The controller, which works out the activations, plans with a line model in which the fingers are free and held on the handle by the finger flexors, so it asks those muscles for the squeeze: 118.5 N at 20° of elbow bend with 2 kg in the hand.

**The controller.** It plans with a line model of 31 muscles: the 22 line muscles and a line stand-in for each body, with the body's own strength. Each step it compares the tissue's moment about the elbow with what the stand-ins would give in the same state, and corrects its aim by the difference ([Many muscles, one joint](../muscle/load-sharing.md)).

## Two arms, two sets of sizes

The tissue arm shares its bones, paths and fibre lengths with the line model, but on 19 November 2026 not the sizes of its elbow muscles.

**Strength from size.** A muscle's greatest isometric force is its **specific tension** $\sigma$, one value for every muscle (50.8 N/cm², [Saul et al. 2015](../appendix/sources.md#saul2015)), times its physiological cross-section, its volume $V$ over its optimal fibre length $L_0$:

$$ F_0 = \sigma\,\frac{V}{L_0}. $$

In words: for the same fibres, a muscle twice the volume is twice as strong. So the volume a strength stands for is $V = F_0 L_0 / \sigma$, and a muscle's share of a set of muscles' volume is its share of their strength, fibre length for fibre length.

**The elbow set.** Take the muscles that cross the elbow and act on it most: biceps, brachialis, brachioradialis, pronator teres and triceps, each with all its heads. This is the **elbow set**. MRI of ten young adults measured each one's volume as a share of all the arm's muscles ([Holzbaur et al. 2007](../appendix/sources.md#holzbaur2007vol)): 5.6, 5.7, 2.5, 1.5 and 14.5 % of the arm, with standard deviations of 0.5, 0.7, 0.5, 0.2 and 0.7 percentage points. As shares of the set alone, which together make 29.8 %, they are 18.8, 19.1, 8.4, 5.0 and 48.7 %.

**The line model** gives the elbow muscles these measured shares, keeping the atlas man's total for the set ([Stage 3](../muscle/whole-arm-1d.md)).

**The tissue arm's bodies** keep the volumes the atlas draws, and their stand-ins take their strength from those volumes. The atlas draws a biceps 2.2 times the volume of its brachialis, where the ten young adults had them equal. Bodies grown and shrunk to the measured shares were built, and the 2 kg curl on them stalled, at 81.5° in one run and 102.4° in another, with the flexors fully active: brachialis, grown by 51 cm³, and pronator teres, by 12 cm³, crowd the front of the elbow, and the arm has no sliding fascia and no fat to make room for them. [Limits](limits.md) keeps the dated account of this difference.

## A worked example: biceps in the two arms

**The line model.** Its two heads of biceps have peak forces of 310.4 N and 211.5 N and optimal fibre lengths of 116 mm and 132 mm. The volumes they stand for are

$$ V = \frac{310.4 \times 0.116}{508{,}000} + \frac{211.5 \times 0.132}{508{,}000} = 70.9 + 55.0 = 125.8\ \text{cm}^3, $$

since 50.8 N/cm² is 508,000 N/m². The whole set stands for 671.1 cm³ in the line model, so biceps's share is $125.8 / 671.1 = 18.75\,\%$: the measured 18.8 %.

**The tissue arm.** Its two bodies of biceps hold 95.5 cm³ and 74.0 cm³ of the atlas's muscle, 169.5 cm³ together, and are 703 N strong where the line model's biceps is 522 N. The tissue arm's set holds 674.4 cm³ (with the ulnar head of pronator teres, a line muscle there, at the line model's size), so biceps's share is $169.5 / 674.4 = 25.1\,\%$.

**Against the measurement.** As a share of the set the measured standard deviation is $0.5 / 29.8 = 1.68$ percentage points. The tissue arm's biceps is

$$ \frac{25.1 - 18.8}{1.68} = 3.8 $$

standard deviations above the young adults' mean. Brachialis is the other way: 76.7 cm³, 11.4 % of the tissue arm's set against 19.1 % measured, 3.3 standard deviations below, and 453 N strong where the line model's brachialis is 757 N.

## Try it

The laboratory draws the tissue arm's nine bodies and its three bones as the atlas made them and highlights the muscle you choose. The plot sets each muscle's share of the elbow set in the tissue arm and in the line model against the measured share, with the measurement's spread of one standard deviation either way; a muscle on the dashed line has exactly the measured share.

<kenoma-lab name="elbow-set-sizes"></kenoma-lab>

1. **Check the worked example.** With biceps chosen: 169.5 cm³ and 25.1 % in the tissue arm, 125.8 cm³ and 18.8 % in the line model, 18.8 ± 1.7 % measured, 3.8 standard deviations; 703 N against 522 N.
2. **Predict, then check: brachioradialis.** It is a long, slim muscle of the forearm. Will the atlas have drawn it too large or too small? Too large: 11.7 % against 8.4 % measured, 2.0 standard deviations above. Pronator teres is too small, 3.2 % against 5.0 %, 2.7 below.
3. **The muscle that agrees.** Choose triceps. Its three heads hold 327.3 cm³ in both arms, 48.5 % of the tissue arm's set and 48.8 % of the line model's, against 48.7 % measured: the atlas drew it in proportion, and the line model left it as drawn.
4. **Read the plot.** The line model's points lie on the dashed line; the tissue arm's lie off it for the four muscles in front of the elbow. Every one of them bends the elbow, so the tissue arm shares its bending among them differently from a measured arm, and differently from the line model the controller is checked against elsewhere.

## The 2 kg curl

The arm's standard experiment raises 2 kg, held in its closed fingers, from 20° of elbow bend to 110° in one second along a smooth path, and holds it there. The aim is to follow the path, peak within a degree of 110° and end there at rest.

**What it did.** The curl met its aim: the elbow peaked at 110.2°, ended 0.15° from 110° and never strayed more than 1.48° from the wanted path. No muscle went more than 0.40 mm into a bone or more than 0.39 mm into a muscle it is paired with; the deepest overlap of any two surfaces was 2.02 mm, the long head of biceps in brachioradialis, a pair the contact does not keep apart. The fibres did 11.66 J of work; on the skeleton the tissue did 10.33 J and the line muscles 0.74 J, and the skeleton's account of energy closes to 0.0001 J.

**What it shows.**

- **The bodies pull less than their stand-ins.** At the end the bodies gave the elbow 5.78 N·m and the line muscles 1.15 N·m more, together 6.93 N·m, about what holding the forearm, the hand and the weight still at 110° takes, 7.13 N·m with the arm at rest ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)). The bodies' line stand-ins in the same state would have given 13.59 N·m. A body pulls with less than half of its stand-in's moment here, and the controller makes up the difference by its correction, so the arm follows its path with more activation than the line model asks for.
- **The forearm's other muscles matter.** The 22 line muscles carried about a sixth of the holding moment at the end, between −0.27 and +1.19 N·m over the move, most of it from the muscles of the epicondyles.
- **The sizes are the atlas's.** Biceps's share is 25 % of the set, not the measured 19 %, so the tissue arm leans on biceps more than a measured arm would.

**A recording.** The run writes every body's surface in every frame of the motion to a recording, which the desktop application replays ([Building the book and the simulator](../appendix/build.md)). It can also write the stress inside the tissue beside it: for every body, every frame and every corner of its surface, eleven quantities, among them the active and passive fibre stress, the pressure, the principal stresses, the contact pressures on bone and on neighbours, and the map of the recovery's error of [Reading stress out of a body](../accuracy/stress.md). For the curl it is a file of about 8.6 MB, made again whenever it is wanted. The replay colours each body by the quantity chosen.

## The default model, 19 November 2026

What the arm is when nothing is changed:

| Part | Default | Built, not the default |
|---|---|---|
| Muscle surfaces | the atlas's own | surfaces rebuilt from a labelled volume of the arm |
| Sizes of the nine bodies | the atlas's | the measured shares (the curl stalls) |
| Attachments | binding by vertex; biceps's long head by its tendon of origin; the lateral head of triceps above the radial groove | binding by area (the curl ends 8.5° short); the medial head below the groove (it overlaps biceps) |
| The forearm's other muscles | 22 line muscles beside the bodies | — |
| The hand | fingers held closed on the handle | the weight welded to the hand |
| Shoulder blade and collar bone | fixed to the trunk | moving with the arm by the measured rhythm ([The moving shoulder girdle](shoulder-girdle.md)) |
| Tissue physics | weight, inertia, relaxing muscle and tendon | without them |
| Line model's elbow muscles | measured shares (young adults) | the shares of older men |

## Check against measurement

The arm's parts have their own checks in their chapters. For the whole, two comparisons exist:

- **Shares of the elbow set**, above: the tissue arm's biceps is 3.8 standard deviations above the young adults' mean, brachialis 3.3 below, brachioradialis 2.0 above, pronator teres 2.7 below and triceps on the mean.
- **The largest cross-section of biceps** in the atlas is 14.1 cm², twice the mean measured by [Kobayashi et al. 2026](../appendix/sources.md#kobayashi2026), 2.7 standard deviations above it in a group half of whom were women; brachialis's is 0.4 below.

There is no measurement of a living arm curling 2 kg against which the curl's internal numbers, the bodies' moments or the stresses, can be held.

## What this model leaves out

- **Measured sizes in the bodies**: above. [One muscle, many people](shape-variation.md) shows how muscles vary between people.
- **Bodies for the other muscles.** The forearm's 22 muscles are lines that press on nothing, and the shoulder's muscles have no bodies.
- **Everything between the muscles.** Fascia, the filler between muscles, fat, skin, nerves and vessels are absent ([What the model leaves out](limits.md)).
- **Joints in motion.** Only the elbow moves; it is a hinge here, not the [real elbow](../joints/real-elbow.md) of cartilage and ligaments.
- **Bone that bends.** The bones are rigid; [How much does a bone bend?](bone-bending.md) works out how much they would bend.
- **A second person.** Everything is drawn from one man's atlas ([Fitting the arm to a person](scaling.md)).

## Summary

- The tissue arm is nine bodies of tissue on the line model's skeleton, held to their bones at their attachments, kept out of bone and their paired neighbours by contact, with weight, inertia and relaxing materials, and 22 line muscles beside them.
- A muscle's strength is $\sigma V / L_0$, so its share of the elbow set's volume is its share of the set's strength.
- The line model gives the elbow muscles their measured shares; the bodies keep the atlas's, with biceps 3.8 standard deviations too large and brachialis 3.3 too small. Bodies at the measured sizes crowd the front of the elbow.
- The arm curls 2 kg to 110° within 1.48° of its path, with its bodies pulling less than half of what their line stand-ins would, made up by the controller.

**Next:** the wrist that the curl holds still is itself two rows of small bones: [The wrist as two rows of bones](carpus.md).
