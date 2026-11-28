# Line muscles beside tissue bodies

**The question.** The tissue arm has bodies of tissue for nine muscles. The forearm has many more. How can muscles of two kinds, bodies and lines, move one skeleton together without counting any muscle twice, and how much do the lines carry?

[Tissue and skeleton together](coupling.md) coupled bodies of tissue to a skeleton. Building a body for every muscle at once is a large piece of work, and the arm's bodies have been built a group at a time, starting with the nine that matter most for the elbow. The other muscles of the forearm and hand still pull on the bones, and some of them cross the elbow. Leaving them out would ask the nine bodies to do work that is not theirs. Putting them in as the line muscles of [Stage 3](../muscle/whole-arm-1d.md) keeps the arm whole while the bodies are being built.

By the end you will be able to say how the two kinds of muscle add their pulls on a joint, which muscles the arm takes as lines, and how large a share of the elbow's work they do.

## The idea, in small steps

**Forces on a skeleton add.** Whatever pulls on a bone, the skeleton feels only the total force and moment on each body. A body of tissue pulls through the nodes bound to the bone ([Tissue pulling on bone](../tissue/attachment.md)). A line muscle pulls along its path, and its effect on a joint coordinate is its tension $T$ (in newtons) times its moment arm $r$ (in metres) about it ([Leverage: moment arms and wrapping paths](../muscle/moment-arms.md)). The elbow's total muscle moment is the sum:

$$M_{\text{elbow}} = M_{\text{tissue}} + \sum_{k} T_k\, r_k.$$

In words: the tissue's moment and each line muscle's moment are simply added; neither needs to know about the other.

**Which muscles are lines.** The arm takes as line muscles every muscle that has no body and has a point of its path on a bone that the elbow moves, the ulna or anything beyond it. With the hand holding its weight in the [grasp](../arm/grasp.md), that is 22 muscles: the wrist's flexors and extensors, the fingers' and thumb's long muscles, the pronators and supinator, anconeus, and the grasp's lumped interossei. The nine with bodies are the two heads of biceps, brachialis, brachioradialis, pronator teres, extensor carpi radialis longus and the three heads of triceps.

**No muscle twice.** The rule leaves out any muscle that has a body. When a group of the forearm's muscles is given bodies, the same rule drops it from the lines by itself, so a muscle is never both a body and a line.

**In the step.** The line muscles' joint force depends on the pose and, through their fibres' speed, on how fast the elbow turns. The simulator evaluates it wherever its time step evaluates the skeleton's acceleration: once with the speed the step predicts, and again with the speed it finds, as it does with the joints' damping. Their work goes into the [energy ledger](energy-ledger.md) beside the tissue's.

**The controller.** The controller that steers the elbow plans with a line model of all 31 muscles: the nine bodies' line stand-ins and the 22 lines. In that model the grasp is free and held on its handle, so the finger flexors are asked to carry the squeeze. At 20° with 2 kg in the hand they carry 118.5 N; with the weight welded to the hand they would sit at their resting pull, 27.6 N.

**What a line does not do.** A line has no volume. It presses on no body and no bone, and nothing presses on it; it does not wrap round the bodies beside it.

## A worked example

At 110° of elbow bend, with every other joint as the atlas draws it:

- **Strength.** Fully active, the nine muscles with bodies can bend the elbow with 52.0 N·m, the 22 lines with 12.5 N·m: 19 % of the total.
- **The load.** Holding the forearm, the hand and 2 kg still at 110° takes 7.15 N·m.
- **What the run did.** In the simulator's 2 kg curl, at the end, the tissue gave 4.62 N·m and the line muscles 1.43 N·m, together 6.05 N·m. The lines carried $1.43 / 6.05 = 0.24$, about a quarter: close to their 22 % share of the strength. The two together are less than the 7.15 N·m that holds the arm still, because at the end the elbow is still moving, 1.1° past 110° and turning back.

## Try it

The laboratory draws the nine muscles that have bodies in one colour and the 22 lines in another, on the arm at its tissue curl's posture, and plots how hard each group can bend the elbow when fully active against the moment that holds the forearm, the hand and 2 kg still.

<kenoma-lab name="beside-the-bodies"></kenoma-lab>

1. **Check the worked example.** The lab opens at 110°: 52.0 N·m for the bodies, 12.5 N·m for the lines, 7.15 N·m to hold.
2. **Predict, then check: a straight elbow.** Before you set 20°, predict whether the lines' share will rise or fall. It falls to 7 %: 2.4 N·m against 31.7. The forearm's muscles arise round the elbow's epicondyles, close to its axis, and their leverage about it grows as it bends.
3. **Who among the lines.** Read the three line muscles with the largest moment arms. At 110° they are extensor carpi radialis brevis (17.8 mm), flexor carpi radialis (11.1 mm) and extensor digitorum (9.7 mm): muscles of the wrist, from the epicondyles. The finger flexors that hold the handle have almost no leverage about the elbow.

## Check against the run

The simulator's 2 kg curl, with the line muscles beside the bodies and the bodies at the line muscles' measured sizes, met its aim: the elbow peaked at 111.1° and ended 1.06° from 110°, never more than 1.71° from the wanted path once the move had begun ([When tissue's own inertia matters](inertia.md)).

- **The wrist.** The wrist is held in the curl, but the controller does not lean on the hold. It keeps the wrist balanced with the muscles that cross it, as a living arm must, and may use the wrist's muscles for the elbow only within that balance. A held wrist then carries little: at most 0.58 N·m of flexion and 0.19 N·m of tilt over the move.
- **The lines' moment.** Together the 22 gave the elbow between −0.49 and +1.70 N·m over the move, and turned the held forearm toward pronation by 0.33 to 0.61 N·m.
- **Who gave it.** Most came from the muscles of the epicondyles: extensor carpi radialis brevis up to 0.56 N·m, flexor carpi radialis up to 0.48 N·m. Flexor digitorum superficialis, the one finger flexor that crosses the elbow, gave at most 0.18 N·m, while it and flexor digitorum profundus together carried 110 N halfway through the move to hold the handle.
- **The energy.** The fibres of the bodies did 12.47 J of work; on the skeleton, the tissue did 10.01 J and the line muscles 1.25 J.

## What this model leaves out

- **Volume.** The line muscles press on nothing and are not pressed; the bodies do not wrap round them. Giving the forearm's muscles bodies, a group at a time, removes this.
- **Stretching tendons.** The 22 have rigid tendons, as in the controller's line model.
- **Their strength from their bodies.** Their peak forces are the line model's, not the bodies' rule of volume.
- **Their own joints.** In the tissue curl only the elbow moves; the lines' moments about the forearm's turn, the wrist and the grasp are carried by held joints.

## Summary

- A skeleton feels only the total force on each bone, so the tissue's moment and the line muscles' moments, tension times moment arm, simply add.
- The tissue arm takes as lines the 22 muscles without bodies that touch the ulna or beyond; a muscle with a body is never a line.
- The lines' joint force is evaluated wherever the step evaluates the acceleration, and their work is in the energy ledger.
- At 110° the lines hold 19 % of the elbow's bending strength; at the end of the 2 kg curl they carried about a quarter of the elbow's moment.

**Next:** [When tissue's own inertia matters](inertia.md) gives the tissue a mass of its own.
