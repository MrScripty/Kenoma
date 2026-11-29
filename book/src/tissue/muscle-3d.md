# Stage 5: a muscle in three dimensions

**The question.** When a muscle is a body of tissue instead of a line, does it still turn the elbow as its line does, and what can it report that a line cannot?

A stage puts the pieces of a part together and holds the result against measurement. The pieces here are this part's chapters: a change of shape and its stored energy ([Measuring a change of shape](deformation.md), [Stored energy and stress](stored-energy.md)), a volume that is kept ([Tissue keeps its volume](volume.md)), fibres that pull ([Fibres in three dimensions](fibres.md)), bricks ([Cutting a body into bricks](elements.md)), the search for balance ([Finding the shape that balances](equilibrium.md)), a body made from its surface ([A muscle from its surface](bodies-from-surfaces.md)), speed ([Fibres that feel their own speed](fibre-speed.md)), contact ([Tissues that touch](contact.md)), attachments ([Tissue pulling on bone](attachment.md)) and weight ([Tissue that has weight](weight.md)). Assembled, they make the muscles of the elbow into bodies on the skeleton of [Stage 3](../muscle/whole-arm-1d.md).

By the end you will be able to say what the arm's muscle bodies are made of, work out from where a body is held how it turns the elbow, and read the comparisons of the bodies with their lines and with measurement for what each tests.

## What was assembled

- **Nine bodies.** The two heads of biceps, brachialis, brachioradialis, the humeral head of pronator teres, extensor carpi radialis longus and the three heads of triceps. Each is cut from its surface in the anatomy atlas, resized to its measured share of the elbow's muscles ([The whole arm in three dimensions](../arm/whole-arm-3d.md)), and filled with a lattice of 8 mm cubes: 6,413 nodes and 3,420 cubes in all, under surfaces with 9,578 corners.
- **Fibres and tendon.** In each body the fibres follow the muscle's shape, found from the shape alone, and the thin parts the atlas draws are tendon. Biceps, brachialis, brachioradialis and extensor carpi radialis longus have tendon inside the belly too, onto which their fibres run.
- **Held where they attach.** A body is bonded to bone at its fleshy origins and at its entheses, and only there; a tendon is held at its enthesis, the footprint itself ([Tissue pulling on bone](attachment.md)). Everywhere else a body lying on bone is in frictionless contact with it.
- **Kept apart.** Every one of the 36 pairs of bodies is kept from passing into the other by contact, and each body is kept out of the bones ([Tissues that touch](contact.md)).
- **In a sleeve.** Round the arm's bodies runs the deep fascia, a membrane 0.60 mm thick in front and 0.80 mm behind, tied to the humerus by its two septa; the bodies slide in it without friction and it may lift off them where they fall away ([Sheets that only pull](../interfaces/membranes.md)).
- **Weight, inertia and loss.** The tissue has its own mass, moves in time and loses energy as muscle and tendon do ([When tissue's own inertia matters](../solving/inertia.md), [Tissue that loses energy](../solving/damping.md)).
- **Lines beside them.** The other 22 muscles of the forearm and hand pull on the bones as the line muscles of Stage 3 ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)).

## A worked example: where a body is held sets how it turns the joint

A line muscle turns a joint by its tension times its moment arm. A body turns it by what its bound nodes pull on the bone, and where they are. Take brachialis, fully active, at 90° of elbow bend.

- **The line.** Its path passes 26.8 mm from the elbow's axis.
- **The body, held at its enthesis.** Its insertion tendon carries 453.6 N to the ulna, and the pull acts 26.1 mm from the axis: $453.6 \times 0.0261 = 11.84$ N·m.
- **The body, held by whole cubes.** Bound at every corner of every cube that holds a part of the footprint, the same tendon is also held over the coronoid and the joint capsule. It carries 596.5 N, but 16.6 mm from the axis: $596.5 \times 0.0166 = 9.90$ N·m.

So binding a little too much gives the body more pull and less moment: the bone takes part of the pull above the joint, where it turns nothing. Brachialis's largest moment arm measured in nine arms from donors is 26 ± 3 mm ([Murray et al. 2002, Table 3](../appendix/sources.md#murray2002)). Held at its enthesis the body lies inside that spread; held by whole cubes it lies three standard deviations below it.

## Try it

The tissue arm is solved on a desktop computer, not in a browser: one 2 kg curl takes hours. Its run is recorded, and the desktop application replays the recording, every body's surface in every frame ([Building the book and the simulator](../appendix/build.md)):

```sh
cargo run --release -p kenoma_desktop -- --replay models/arm/recordings/elbow-curl.kenrun
```

1. **The curl.** Play the recording. The forearm rises from 20° of bend to 110° in a second, carrying 2 kg in the closed fingers, and holds it. Watch brachialis and the two heads of biceps thicken in front of the humerus as they shorten.
2. **The sleeve.** The bodies of the front of the arm slide upward under the fascia as the elbow bends, each by its own amount: a line muscle cannot show that.
3. **Predict, then check.** Which body changes shape most? The ones that shorten most: the heads of biceps and brachialis in front, and, stretched, the heads of triceps behind.

## Check against measurement

**The curl.** The arm's standard experiment raises 2 kg, held in the closed fingers, from 20° to 110° of elbow bend in a second and holds it. It meets its aim: the elbow peaks at 110.1° and ends 0.09° from 110°, never more than 1.13° from the wanted path once the move has begun. No body goes more than 0.45 mm into a bone or 0.40 mm into another. The muscles in front of the humerus slide up to 7 cm in their sleeve, and at the end the sleeve presses on biceps and brachialis with 23 to 44 mmHg on average, the order of the 30 to 42 mmHg measured inside biceps holding a tenth to a fifth of its greatest effort ([Vedsted et al. 2006, abstract](../appendix/sources.md#vedsted2006)), though not the same quantity. At the end the bodies give the elbow 5.65 N·m, where their line stand-ins in the same state would give 21.93 N·m: a body turns the elbow with about a quarter of its line's moment in motion, and the controller makes up the difference ([The whole arm in three dimensions](../arm/whole-arm-3d.md)). That gap, not yet explained, is the stage's main disagreement with its own lines. No measurement of a living arm curling 2 kg exists against which the bodies' moments or stresses can be held.

**Not yet re-measured (28 November 2026).** The curl's numbers in this paragraph, and those in the summary below, were measured before pronator teres was given its pooled fibre length of 6.0 cm ([Stage 3](../muscle/whole-arm-1d.md)). That change made the muscle's body and its line stand-in about a fifth weaker, so these numbers await a new run of the curl on the present model. They are kept here as they were measured.

**The bodies against their lines.** A body that is the same muscle as its line, with the same size and fibres, should pull alike. Held at both ends and half active, the long head of triceps on 5 mm cubes, fine enough that its pull no longer depends on the cubes, pulls 0.872 of its line muscle with the elbow as the atlas draws it and 1.008 at 60°, where its moment about the elbow is 0.91 of the line's. This is a comparison with the line model, not with measurement: it says how far the body's mechanics change what the line would give, and by a tenth or less.

**Leverage.** Brachialis held at its enthesis turns the elbow with 26.1 mm of leverage at 90°, inside the measured 26 ± 3 mm (above).

**Sizes.** The bodies have their measured shares of the elbow's muscles because they were made to: that comparison checks the arithmetic, not the model ([The whole arm in three dimensions](../arm/whole-arm-3d.md)).

## What this model leaves out

- **Bodies for every muscle.** Nine of the arm's muscles are bodies. The other forearm muscles are lines that press on nothing; extensor carpi radialis brevis is built as a body and is not the default ([What the model leaves out](../arm/limits.md)).
- **The filler, the fat and the skin.** Between the bodies and the sleeve there is nothing but contact; the loose tissue that fills the space and lets muscles slide is not built.
- **Thin bodies.** A body under two cubes thick bends as no muscle does ([How fine is fine enough?](../accuracy/convergence.md)); the thin muscles of the forearm need finer cubes than the arm's.
- **Joints that give.** In the tissue arm the elbow is a hinge, not the [real elbow](../joints/real-elbow.md).
- **A nervous system.** The activations come from a controller that follows a wanted path with a line model of the arm ([Many muscles, one joint](../muscle/load-sharing.md)).

## Summary

- The arm's nine elbow muscles are bodies of tissue on 8 mm cubes: fibres and tendon from their shapes, measured sizes, held at their entheses and fleshy origins, kept apart from each other and from bone, inside a sleeve of fascia, with weight, inertia and loss.
- Where a body is held decides how it turns the joint: brachialis held at its enthesis acts 26.1 mm from the elbow's axis, as measured; held by whole cubes, 16.6 mm.
- In the 2 kg curl the arm follows its path within 1.13°, but its bodies give the elbow about a quarter of their lines' moment, and the controller makes up the rest.
- A body pulls within about a tenth of its line, and the shares of the elbow set agree with measurement by construction.

**Next:** solving a body of tissue in time is a matter of stiff equations: [Stiff equations and implicit steps](../solving/stiff-steps.md).
