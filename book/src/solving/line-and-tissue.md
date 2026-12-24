# Line muscles beside tissue bodies

**The question.** The tissue arm has bodies of tissue for ten muscles. The forearm has many more. How can muscles of two kinds, bodies and lines, move one skeleton together without counting any muscle twice, and how much do the lines carry?

[Tissue and skeleton together](coupling.md) coupled bodies of tissue to a skeleton. Building a body for every muscle at once is a large piece of work, and the arm's bodies have been built a group at a time, starting with the nine that matter most for the elbow, then the first of the forearm, extensor carpi radialis brevis. The other muscles of the forearm and hand still pull on the bones, and some of them cross the elbow. Leaving them out would ask the bodies to do work that is not theirs. Putting them in as the line muscles of [Stage 3](../muscle/whole-arm-1d.md) keeps the arm whole while the bodies are being built.

By the end you will be able to say how the two kinds of muscle add their pulls on a joint, which muscles the arm takes as lines, and how large a share of the elbow's work they do.

## The idea, in small steps

**Forces on a skeleton add.** Whatever pulls on a bone, the skeleton feels only the total force and moment on each body. A body of tissue pulls through the nodes bound to the bone ([Tissue pulling on bone](../tissue/attachment.md)). A line muscle pulls along its path, and its effect on a joint coordinate is its tension $T$ (in newtons) times its moment arm $r$ (in metres) about it ([Leverage: moment arms and wrapping paths](../muscle/moment-arms.md)). The elbow's total muscle moment is the sum:

$$M_{\text{elbow}} = M_{\text{tissue}} + \sum_{k} T_k\, r_k.$$

In words: the tissue's moment and each line muscle's moment are simply added; neither needs to know about the other.

**Which muscles are lines.** The arm takes as line muscles every muscle that has no body and has a point of its path on a bone that the elbow moves, the ulna or anything beyond it. With the hand holding its weight in the [grasp](../arm/grasp.md), that is 21 muscles: the wrist's other flexors and extensors, the fingers' and thumb's long muscles, the pronators and supinator, anconeus, and the grasp's lumped interossei. The ten with bodies are the two heads of biceps, brachialis, brachioradialis, pronator teres, extensor carpi radialis longus, the three heads of triceps and, since 1 December 2026, extensor carpi radialis brevis (22 lines before it).

**No muscle twice.** The rule leaves out any muscle that has a body. When a group of the forearm's muscles is given bodies, the same rule drops it from the lines by itself, so a muscle is never both a body and a line.

**In the step.** The line muscles' joint force depends on the pose and, through their fibres' speed, on how fast the elbow turns. The simulator evaluates it wherever its time step evaluates the skeleton's acceleration: once with the speed the step predicts, and again with the speed it finds, as it does with the joints' damping. Their work goes into the [energy ledger](energy-ledger.md) beside the tissue's.

**The controller.** The controller that steers the elbow plans with a line model of all 31 muscles: the ten bodies' line stand-ins and the 21 lines. In that model the grasp is free and held on its handle, so the finger flexors are asked to carry the squeeze. At 20° with 2 kg in the hand they carry 118.5 N; with the weight welded to the hand they would sit at their resting pull, 27.6 N.

**What a line does not do.** A line has no volume. It presses on no body and no bone, and nothing presses on it; it does not wrap round the bodies beside it.

## A worked example

At 110° of elbow bend, with every other joint as the atlas draws it:

- **Strength.** Fully active, the ten muscles with bodies can bend the elbow with 57.4 N·m, the 21 lines with 6.4 N·m: about a tenth of the total, $6.4 / (57.4 + 6.4) = 10.0$ % (54.7 N·m and 10.5 % before issue I54 led the long head of biceps over the head of the humerus; 58.1 N·m and 9.9 % before own-mesh stage 11 put the biceps's origins at their measured sites on the shoulder blade, which leaves its long head's fibres shorter at 110°). Before extensor carpi radialis brevis became a body (1 December 2026) it was one of the lines, and the nine bodies gave 57.2 N·m against the 22 lines' 7.3 N·m, 11.3 %; its 0.9 N·m moved from one group to the other. Until own-mesh stage 4b the lines gave 12.6 N·m against the bodies' 54.8, 18.7 %. Since it, two of the strongest lines, extensor carpi radialis brevis and extensor digitorum, start where they were measured on the humerus ([Bernholt et al. 2020](../appendix/sources.md#bernholt2020)). Extensor digitorum straightens the elbow at this bend, so it takes from the lines' total. Extensor carpi radialis brevis straightened it too until elbow round E2, from the middle of its footprint (6.4 N·m for the lines); since E2 it starts at the footprint's first point and bends the elbow a little, as in every cadaver arm measured ([Ettema et al. 1998](../appendix/sources.md#ettema1998)).
- **The load.** Holding the forearm, the hand and 2 kg still at 110° takes 7.15 N·m.
- **What the run did.** In the simulator's 2 kg curl as recorded on 1 December 2026, at the end, the tissue gave 6.73 N·m and the 21 line muscles 0.26 N·m (the sum of their printed moments), together 6.99 N·m. The lines carried $0.26 / 6.99 = 0.04$, far less than their tenth of the strength: at the end the controller asks the wrist's and fingers' muscles for little more than their resting activation and the handle's grip, and the strongest of the lines that bend the elbow, flexor carpi radialis, gives 0.17 N·m. The two together are a little less than the 7.15 N·m that holds the arm still: at the end the elbow is 0.1° past 110° and turning back at 0.001 rad/s. An earlier run, before own-mesh stage 4b and with extensor carpi radialis brevis among the lines, had the lines carrying about a fifth at the end (1.31 of 6.96 N·m).

## Try it

The laboratory draws the ten muscles that have bodies in one colour and the 21 lines in another, on the arm at its tissue curl's posture, and plots how hard each group can bend the elbow when fully active against the moment that holds the forearm, the hand and 2 kg still.

<kenoma-lab name="beside-the-bodies"></kenoma-lab>

1. **Check the worked example.** The lab opens at 110°: 57.4 N·m for the bodies, 6.4 N·m for the lines, 7.15 N·m to hold.
2. **Predict, then check: a straight elbow.** Before you set 20°, predict whether the lines' share will rise or fall. It hardly moves: 2.3 N·m against 25.5, 8 % (26.4 N·m for the bodies before issue I54; 25.9 N·m for the bodies before own-mesh stage 11; 2.6 N·m against 25.6 while extensor carpi radialis brevis was a line; 2.9 N·m before elbow round E2). The forearm's muscles arise round the elbow's epicondyles, close to its axis, and the leverage of those that bend the elbow grows as it bends; but since own-mesh stage 4b some of the extensors straighten the elbow when it is bent and bend it a little when it is straight. Before stage 4b the share fell from 19 % at 110° to 7 % here (2.3 N·m against 28.5).
3. **Who among the lines.** Read the three line muscles that bend the elbow hardest, and their moment arms. At 110° they are flexor carpi radialis (11.1 mm), flexor carpi ulnaris (8.4 mm) and flexor digitorum superficialis (3.9 mm): muscles of the wrist and fingers, from the medial epicondyle. Before own-mesh stage 4b the list was extensor carpi radialis brevis (17.7 mm), flexor carpi radialis and extensor digitorum (9.7 mm); with its measured origin extensor digitorum now straightens the elbow here, and extensor carpi radialis brevis, which bends it again since elbow round E2 with 4 to 5 mm, has been a body, not a line, since 1 December 2026. The finger flexors that hold the handle have little leverage about the elbow.

## Check against the run

The simulator's 2 kg curl, with the line muscles beside the bodies and the bodies at the line muscles' measured sizes, meets its aim. As recorded on 13 December 2026 (tissue round T27: the forearm free to turn, the bodies on remeshed surfaces, every tendon cube on the law measured in human tendon), the elbow ends 0.03° from 110° and is never more than 1.53° from the wanted path once the move has begun ([The whole arm in three dimensions](../arm/whole-arm-3d.md); `reports/t27-tendon-modulus.md`, section 9).

- **The energy.** The active fibres of the bodies delivered 14.816 J. On the skeleton the tissue did 10.392 J and the line muscles 0.730 J, and the joint's damping took 0.728 J, which leaves the 10.394 J the skeleton gained to 0.0001 J (T27, section 9).

The readings below are older: those of the recording of 1 December 2026 (tissue round 24, the forearm held by the skeleton), which no later round has read again. Since tissue round 23 freed the forearm, the line muscles' moment about the forearm's rotation (−0.14 to +0.51 N·m in that round's recording) is part of its balance instead of a support's load.

- **The wrist.** The wrist is held in the curl, but the controller does not lean on the hold. It keeps the wrist balanced with the muscles that cross it, as a living arm must, and may use the wrist's muscles for the elbow only within that balance. A held wrist then carries little: at most 0.74 N·m of flexion and 0.35 N·m of tilt from the move's start on.
- **The lines' moment.** Together the 21 gave the elbow between −0.12 and +0.70 N·m from the move's start on, and turned the held forearm by −0.17 to +0.48 N·m (positive toward pronation).
- **Who gave it.** Most came from flexor carpi radialis, of the medial epicondyle, up to 0.54 N·m. Flexor digitorum superficialis, the one finger flexor that crosses the elbow, gave at most 0.13 N·m, while its two parts and flexor digitorum profundus together carried 95 N halfway through the move to hold the handle. Supinator took up the forearm's turn, up to 0.40 N·m.
- **The energy, then.** The active fibres of the bodies delivered 14.30 J; on the skeleton, the tissue did 10.45 J and the line muscles 0.65 J, and the joint's damping took 0.70 J, which leaves the 10.40 J the skeleton gained to 0.0001 J.

An earlier run, before pronator teres was given its pooled fibre length of 6.0 cm ([Stage 3](../muscle/whole-arm-1d.md)) and before the passive round, with extensor carpi radialis brevis still a line, gave the lines −0.48 to +1.41 N·m, with that muscle up to 0.41 N·m of it.

## Where a muscle becomes a line

A muscle of the forearm is a short belly and a long tendon. The tendon of extensor carpi radialis brevis runs free of its belly for 114.4 mm before it reaches the third metacarpal, through the band that holds the wrist's tendons down. That length is measured in donated arms ([Blaker et al. 2026](../appendix/sources.md#blaker2026): 8 fresh-frozen donors, 5 men and 3 women, 49 to 65 years, measured with a ruler). A body of tissue for such a tendon would be a few millimetres thick and over a hand's width long, and it would have to bend round the wrist.

So the model gives the belly a body and lets the tendon go on as a line. The place where a muscle's fibres end and its tendon begins is its **musculotendinous junction**. The part of the tendon beyond the belly is its **free tendon**. The builder cuts the atlas surface square to the muscle's line at the measured length of free tendon short of the insertion, and closes the cut with a flat cap. For extensor carpi radialis brevis the cap is 78.3 mm², and the body keeps 18.35 of the surface's 19.77 cm³ (as built since elbow round E2 and tissue round 21's push out of its neighbours; 79.3 mm² and 18.83 cm³ when first built).

**The tendon line.** From the cap, a **tendon line** runs straight to the next point of the line muscle's path, and then along that path, with its wraps, to the insertion. Its length is

$$L = |\mathbf{x}_e - \mathbf{a}| + L_d(\mathbf q).$$

Here $\mathbf{x}_e$ is the cut end of the body (its points averaged, each weighted by its share of the cap's area), $\mathbf a$ is the first point of the path beyond, and $L_d(\mathbf q)$ is the length of the rest of the path, which depends on the joint angles $\mathbf q$. In words: the straight piece from the cut end to the first path point, plus the path the line muscle already has from there.

The tendon's tension $T$ is the tendon curve of [Tendon: a stiff spring in series](../muscle/tendon.md), scaled to this tendon: zero below its slack length, then rising. Its stored energy $W(L)$ is the area under that curve up to $L$. Each point of the cut end is pulled by its area share of $T$, towards $\mathbf a$. The skeleton is pulled along the path, as any line muscle pulls.

**Action equals reaction, exactly.** Both pulls are slopes of the one energy $W$: one with the body's points, the other with the joint angles. So whatever the body receives, the skeleton receives the opposite. In a test case, a 12 mm block hung from a fixed bone with its tendon line running past a hinge, the body's and the skeleton's forces add to $3.1 \times 10^{-11}$ N. The joint's moment, 0.385033 N·m, equals minus the slope of the energy with the hinge's angle to every printed figure. That is a tension of 12.834 N acting 30.0 mm from the hinge ($0.385033 \div 12.834$).

**The tendon is counted once.** The line muscle's tendon has one slack length. The tendon line takes the part of it beyond the cut, and the body's own tendon cubes take the rest. Together they stretch as the line muscle's tendon would.

In the arm, with extensor carpi radialis brevis alone and no bones, half active, the pull at its origin and the pull of its tendon line agree to within two millionths of the tension, 90 to 93 N, once balanced. In the relaxed start they differ by 0.024 N, which is the size of the force the solver leaves unbalanced.

## The first forearm body

Extensor carpi radialis brevis is the first muscle of the forearm built as a body. It is the thickest of the extensors, and brachioradialis and extensor carpi radialis longus, which already have bodies, lie on it, so its interface with a built body can be tested ([Stuck, sliding, or free to part](../interfaces/interface-laws.md)).

- **Its body.** The atlas surface, cut at its junction as above, on cubes 3 mm across: 2,049 nodes and 1,280 cubes. On the arm's 8 mm cubes a body this thin pulls only about three quarters of its line muscle; on 3 mm it pulls within a twentieth ([How fine is fine enough?](../accuracy/convergence.md)).
- **Held and joined.** Its tendon line runs on round the held wrap at the wrist to the third metacarpal. It slides under extensor carpi radialis longus, over 18.2 cm² of shared surface, with loose tissue's bounded shear; it is kept apart from its other neighbours by contact.
- **It first turned the elbow the wrong way.** As first built, the body was held at its origin over 31 mm of the humerus, where the atlas shows it touching bone. Alone, half active, at 60° of elbow bend, its line muscle bends the elbow, but its body straightened it, −0.96 N·m with 10.7 mm of leverage behind the axis, on every cube size tried. A long bound origin works as a **clamp**: it can carry a twisting load, so the line of the body's pull need not pass through the origin, as a tendon's must, and here it ran 10 to 12 mm behind the elbow's axis. The atlas also binds it in the wrong place: that patch, behind and above the lateral epicondyle, is where extensor carpi radialis longus arises in 10 male arms measured, and the shorter muscle's own footprint starts at the epicondyle and runs down and forward ([Bernholt et al. 2020](../appendix/sources.md#bernholt2020)).
- **Held by a tendon of origin.** Tissue round 20 cut the body through the first point of that measured footprint and held it there by a **tendon of origin**, a tendon by which a muscle arises from bone, built as a tendon line 12.6 to 12.9 mm long on a 1 mm stub on the humerus. Now it bends the elbow, with +4.2, +4.9 and +4.7 mm of leverage at 60°, 85° and 110°, inside the range of three measured arms ([Leverage](../muscle/moment-arms.md#research-update-where-a-muscle-is-held-decides-which-way-it-turns)). The test `the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do` passes.
- **Its curl, run to the end.** On 28 November 2026, before the passive round, the 2 kg curl was run with this body added (tissue round 20, section 9.5). The motion met its aim: it ended 0.12° from 110° and strayed at most 1.21° from the path once the move had begun. The contact did not: a pair of bodies meant to be kept apart went 1.06 mm into each other, beyond the 1 mm the curl allows, and the surfaces of extensor carpi radialis longus and this body overlapped by 1.83 mm at 1.00 s. It took 16,000 Newton iterations against the default's 12,340 on the same model, 1.30 times as many, and 3.3 times as many in the last 0.3 s of the hold.

A part becomes the default only once its check passes. That curl failed its contact check, so the body stayed **staged**: built, kept, and off by default. Tissue round 21 found why: the atlas drew the two extensors 1.23 mm into each other, and the sliding interface kept that gap; the builder now pushes the staged body out of the committed ones. Tissue round 22 then cleared a fault of the builder's that had left the long head of triceps 2.89 mm inside the lateral head.

- **Its curl, passed.** On tissue round 22's model the curl with this body met every check, twice, with the same counts: it ended 0.12° from 110°, strayed at most 1.23° once the move had begun, and no body went more than 0.40 mm into a bone, no kept pair more than 0.69 mm into each other, no surfaces overlapped more than 0.72 mm (extensor carpi radialis longus into brevis). It took 18,905 Newton iterations, 0.96 times the default's on the same model.
- **The default since 1 December 2026.** So the body is on by default: the tenth body of the tissue arm. Recorded with it (tissue round 24, with the controller's fibres now reckoned at the wanted path's speed), the curl ends 0.09° from 110°, strays at most 1.20°, and its contact readings are 0.40, 0.68 and 0.70 mm, the last two again the two extensors; 18,166 iterations. At the end the body works at an activation of 0.034 and pulls 6.0 N, as its line would in the same state (5.7 N). Re-recorded on 2 December 2026 on remeshed surfaces with the forearm free (tissue round 23; its surface rebuilt at 1.5 mm after its cuts), it ends at 0.046 and pulls 8.9 N, its line 7.6 N, and the deepest overlap is again the two extensors, 0.65 mm.

## What this model leaves out

- **Volume.** The line muscles press on nothing and are not pressed; the bodies do not wrap round them. Giving the forearm's muscles bodies, a group at a time, removes this. The first, extensor carpi radialis brevis, is a body by default.
- **The forearm's body on the volume's surfaces.** The bodies built on the labelled volume's shared surfaces (an option) are still the elbow's nine: the forearm body is pushed out of the atlas's bodies, not the volume's.
- **Stretching tendons.** The 21 have rigid tendons, as in the controller's line model.
- **Their strength from their bodies.** Their peak forces are the line model's, not the bodies' rule of volume.
- **Their own joints.** In the tissue curl the elbow moves, and since tissue round 23 the forearm's turn is free as well; the lines' moments about the wrist and the grasp are carried by held joints. Since tissue round 22 the controller balances the forearm's turn: the muscles that turn the forearm must supply its moment, as Naito's people's did, where before a support did ([Many muscles, one joint](../muscle/load-sharing.md)).

## Summary

- A skeleton feels only the total force on each bone, so the tissue's moment and the line muscles' moments, tension times moment arm, simply add.
- The tissue arm takes as lines the 21 muscles without bodies that touch the ulna or beyond; a muscle with a body is never a line.
- The lines' joint force is evaluated wherever the step evaluates the acceleration, and their work is in the energy ledger.
- At 110° the lines hold 10 % of the elbow's bending strength (11 % while extensor carpi radialis brevis was a line; 19 % before own-mesh stage 4b); at the end of the 2 kg curl recorded on 1 December 2026 they carried 4 % of the elbow's moment.
- A forearm body can stop at its musculotendinous junction and pull on through a tendon line: one energy gives the body's pull and the skeleton's, so the two are equal and opposite exactly.
- Extensor carpi radialis brevis is the first forearm body, on 3 mm cubes, held by a tendon of origin from its measured footprint. It turns the elbow as three measured arms do and its 2 kg curl meets every check, so since 1 December 2026 it is part of the default arm.

**Next:** [When tissue's own inertia matters](inertia.md) gives the tissue a mass of its own.
