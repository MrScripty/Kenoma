# Stage 5: a muscle in three dimensions

**The question.** When a muscle is a body of tissue instead of a line, does it still turn the elbow as its line does, and what can it report that a line cannot?

A stage puts the pieces of a part together and holds the result against measurement. The pieces here are this part's chapters: a change of shape and its stored energy ([Measuring a change of shape](deformation.md), [Stored energy and stress](stored-energy.md)), a volume that is kept ([Tissue keeps its volume](volume.md)), fibres that pull ([Fibres in three dimensions](fibres.md)), bricks ([Cutting a body into bricks](elements.md)), the search for balance ([Finding the shape that balances](equilibrium.md)), a body made from its surface ([A muscle from its surface](bodies-from-surfaces.md)), speed ([Fibres that feel their own speed](fibre-speed.md)), contact ([Tissues that touch](contact.md)), attachments ([Tissue pulling on bone](attachment.md)) and weight ([Tissue that has weight](weight.md)). Assembled, they make the muscles of the elbow into bodies on the skeleton of [Stage 3](../muscle/whole-arm-1d.md).

By the end you will be able to say what the arm's muscle bodies are made of, work out from where a body is held how it turns the elbow, and read the comparisons of the bodies with their lines and with measurement for what each tests.

## What was assembled

- **Ten bodies.** The two heads of biceps, brachialis, brachioradialis, the humeral head of pronator teres, extensor carpi radialis longus and the three heads of triceps, and since 1 December 2026 the first body of the forearm, extensor carpi radialis brevis. Each of the nine is cut from its surface in the anatomy atlas, rebuilt with even triangles of at most half a cube ([Even triangles](../interfaces/remeshing.md)), resized to its measured share of the elbow's muscles ([The whole arm in three dimensions](../arm/whole-arm-3d.md)), and filled with a lattice of 8 mm cubes. Extensor carpi radialis brevis is cut at the junction of its muscle and tendon, its tendon runs on as a line to the hand, it is held at the humerus by a short tendon of origin, and it is filled with 3 mm cubes, since it is too thin for 8 mm ones ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)). In all: 8,331 nodes and 4,641 cubes, under surfaces with 15,230 corners.
- **Fibres and tendon.** In each body the fibres follow the muscle's shape, found from the shape alone, and the thin parts the atlas draws are tendon. Biceps, brachialis, brachioradialis and extensor carpi radialis longus have tendon inside the belly too, onto which their fibres run.
- **Held where they attach.** A body is bonded to bone at its fleshy origins and at its entheses, and only there; a tendon is held at its enthesis, the footprint itself ([Tissue pulling on bone](attachment.md)). Everywhere else a body lying on bone is in frictionless contact with it.
- **Kept apart.** Every one of the 45 pairs of bodies is kept from passing into the other by contact, and each body is kept out of the bones ([Tissues that touch](contact.md)). Extensor carpi radialis brevis slides under extensor carpi radialis longus with loose tissue's shear between them ([Stuck, sliding, or free to part](../interfaces/interface-laws.md)).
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

**The curl.** The arm's standard experiment raises 2 kg, held in the closed fingers, from 20° to 110° of elbow bend in a second and holds it. The recorded curl meets its aim and its checks: the elbow ends 0.03° from 110° and is never more than 1.53° from the wanted path once the move has begun. The forearm is free to turn; it stays within 3.0° of where the controller holds it in the lead-in and within 2.1° during the move. No body goes more than 0.40 mm into a bone, no two bodies kept apart more than 0.81 mm into each other, and no two surfaces overlap by more than 0.62 mm (extensor carpi radialis longus into brevis). All are within the 1 mm the curl allows. The muscles in front of the humerus slide in their sleeve of fascia as the elbow bends.

The bodies turn the elbow with much less moment than their line stand-ins would in the same state, and the controller makes up the difference ([The whole arm in three dimensions](../arm/whole-arm-3d.md)). Its estimate of that shortfall reaches −19.0 N·m in the hold, and about the forearm's rotation −0.53 N·m at the end: the bodies pronate less than their lines. Round T26's recording gave −29.3 and −0.51 N·m, round GPU7's −20.6 and −0.48 N·m, and tissue round 23's −19.5 and −0.44 N·m. The shortfall grew in round T26, when the internal tendons began to carry only the force of the fibres that have ended on them, and their stiffness, which followed that force, fell where few fibres had ended. It shrank again in round T27, which gave every tendon cube the stiffness measured in human tendon whatever it carries ([Tendons as bodies](../interfaces/tendon-volumes.md#the-tendons-inside-the-tissue-arms-muscles); the default since 13 December 2026). That gap is the stage's main disagreement with its own lines. It is not the bodies' strength. Held still at 90°, they give 7.2 N·m with brachialis at 0.39–0.40, under T26's rule, the one before it, or the measured law. Naito et al. measured 0.36 ± 0.14 ([Naito et al. 1998](../appendix/sources.md#naito1998)).

About the forearm, tissue round 25 read each body's lever on its own: its moment about the turn per newton of pull, with the body pulling alone.
- **At Ettema's three forearm angles** (30° either way of mid-turn, the elbow at 85°), the bodies of biceps, brachioradialis and pronator teres lie inside, or within 2.5 mm of, the three measured arms, as their lines do ([Ettema et al. 1998](../appendix/sources.md#ettema1998)).
- **Extensor carpi radialis longus** is the exception. Its body turns the palm up by 3 to 4 mm, where its line and Ettema's two significant strings turn it down by about 1.6 mm.
- **At the curl's own 78° of turn**, the brachioradialis body has 6.7 mm of lever where its line has 10.2 mm. Nobody has measured that muscle there. That difference made up the whole −0.44 N·m of tissue round 23's curl. The present recording (tissue round T27) ends with −0.53 N·m about the turn; it was not broken down by body again.

No measurement of a living arm curling 2 kg exists against which the bodies' moments or stresses can be held.

**Re-recorded (13 December 2026).** Tissue round T27 recorded the curl again after one change: every tendon cube takes the law measured in human tendon tissue, a toe and then a line of slope 785.6 MPa, in place of a stiffness set by its station's force over its area (`TISSUE_TENDON_LAW=force` switches back). Before it, tissue round T26 (12 December) had made each station of an internal tendon carry the force of the fibres that have ended on it, over the tendon's whole cross-section there ([Tendons as bodies](../interfaces/tendon-volumes.md#the-tendons-inside-the-tissue-arms-muscles)). Before that, round GPU7 (9 December) recorded the curl with biceps and the long head of triceps on their measured origins on the shoulder blade and the solver's later defaults ([How fast, and why](../solving/efficiency.md)). These are otherwise the numbers of the recording made by tissue round 23, the first with the forearm's rotation free in the skeleton the tissue moves and with every body built from a surface rebuilt with even triangles; the tissue round 22 shapes' two faults (the long head of triceps inside the lateral head, and brachialis read 1.14 mm inside pronator teres by one measure and 0.31 mm by another) are gone with the long triangles. Before it, tissue round 24's recording was the first with extensor carpi radialis brevis as a body by default and with the controller reckoning each fibre at the speed the wanted path gives it ([Many muscles, one joint](../muscle/load-sharing.md)). Since tissue round 22 the bodies' fibres take their lines' measured passive curve, each cube keeps one volume rule with its neighbours (lane S1), the builder checks that the bodies' starting shapes are free of each other (it had left the long head of triceps 2.89 mm inside the lateral head), and the controller must hold the forearm's rotation with the muscles, as nothing else holds it in a hand-held curl. The elbow's attachments are also on measured sites now (own-mesh stage 4b). At the end the relaxed lateral head of triceps pulls 19.3 N as a body, where its line pulls 9.5 N (19.3 to 46.9 N over ten runs of nearly the same model). Its fibres carry about 12 N of that (7 N from its resting activation, 6 N passive, 2 N of it on the passive curve beyond its measured range); the rest is its ground substance and tendon, which a line does not have. Every body whose fibres reach beyond the measured range is flagged in the run's printout ([How a fibre makes force: length](../muscle/force-length.md)). The earlier run's sleeve pressures and end moments were not re-printed for this recording, so they are left out.

**The bodies against their lines.** A body that is the same muscle as its line, with the same size and fibres, should pull alike. Held at both ends and half active, the long head of triceps on 5 mm cubes, fine enough that its pull no longer depends on the cubes, pulls 0.860 of its line muscle at 11.9° of bend and 0.963 at 60°, bound over its measured insertion ([Tissue pulling on bone](attachment.md#the-arms-attachments)). Alone at 60° its lever is 16.5 mm, against its line's 21.8 mm: the freed tendon lies on the olecranon. These readings used one volume rule for each brick. Lane S1 gave each aggregate of cubes one rule (the brick wholly inside the body with the cut bricks tied to it), and fully active on 8 mm cubes the bodies then pull 1 to 6 % less: the long head of biceps 0.968 and 0.711 of its line at 11.9° and 90°, brachialis 1.096 and 0.548, the long head of triceps 0.783 and 0.835. The half-active 5 mm cases were not measured again, and since tissue round T22 the held long head reads 0.848, just under the test's 0.85. This is a comparison with the line model, not with measurement: it says how far the body's mechanics change what the line would give, and by a tenth or less.

**Leverage.** Brachialis held at its enthesis turns the elbow with 26.1 mm of leverage at 90°, inside the measured 26 ± 3 mm (above).

**Sizes.** The bodies have their measured shares of the elbow's muscles because they were made to: that comparison checks the arithmetic, not the model ([The whole arm in three dimensions](../arm/whole-arm-3d.md)).

## What this model leaves out

- **Bodies for every muscle.** Ten of the arm's muscles are bodies. The other 21 forearm muscles are lines that press on nothing ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)).
- **The filler, the fat and the skin.** Between the bodies and the sleeve there is nothing but contact; the loose tissue that fills the space and lets muscles slide is not built.
- **Thin bodies.** A body under two cubes thick bends as no muscle does ([How fine is fine enough?](../accuracy/convergence.md)); the thin muscles of the forearm need finer cubes than the arm's.
- **Joints that give.** In the tissue arm the elbow is a hinge, not the [real elbow](../joints/real-elbow.md).
- **A nervous system.** The activations come from a controller that follows a wanted path with a line model of the arm ([Many muscles, one joint](../muscle/load-sharing.md)).

## Summary

- The arm's nine elbow muscles are bodies of tissue on 8 mm cubes, and extensor carpi radialis brevis on 3 mm cubes: fibres and tendon from their shapes, measured sizes, held at their entheses and fleshy origins, kept apart from each other and from bone, inside a sleeve of fascia, with weight, inertia and loss.
- Where a body is held decides how it turns the joint: brachialis held at its enthesis acts 26.1 mm from the elbow's axis, as measured; held by whole cubes, 16.6 mm.
- In the 2 kg curl, as recorded on 1 December 2026, the arm follows its path within 1.20° and meets its contact checks, but its bodies give the elbow much less than their lines' moment, and the controller makes up the rest.
- A body pulls within about a tenth of its line, and the shares of the elbow set agree with measurement by construction.

**Next:** solving a body of tissue in time is a matter of stiff equations: [Stiff equations and implicit steps](../solving/stiff-steps.md).
