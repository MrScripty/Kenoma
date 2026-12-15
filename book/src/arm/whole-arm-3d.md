# The whole arm in three dimensions

**The question.** What is the arm of tissue bodies made of, how do its pieces move one skeleton together, and what does it show when it lifts a weight?

The earlier parts built each piece on its own: bones on joints, line muscles, a muscle as a body of bricks, contact, attachments, weight, inertia and damping. An arm is all of them at once, and the pieces have to agree. A body of tissue and the line muscle that stands for it should pull alike; a muscle's size should be the size measured in people; the weight in the hand has to be held by the fingers. This chapter puts the pieces together, says what each is in the model as it stands on 1 December 2026, and reads one experiment through: the arm curling 2 kg.

By the end you will be able to list what the tissue arm contains and what it borrows from the line model, work out a muscle's share of the elbow's set from its strength and compare it with a measurement, and read the 2 kg curl's numbers for what they say about the model.

## What the tissue arm is made of

The **tissue arm** is the arm in which some muscles are bodies of tissue; the **line model** is the arm of [Stage 3](../muscle/whole-arm-1d.md), in which every muscle is a line.

**The skeleton.** The bones are the rigid bodies of [Stage 3](../muscle/whole-arm-1d.md): the trunk with the shoulder blade and collar bone, the humerus, the ulna, the radius, the hand and the fingers. In the experiments of this chapter only the elbow moves. The shoulder, the turn of the forearm and the wrist are held where the atlas draws them, and the fingers are held closed on the handle of the weight.

**Ten bodies of tissue.** Ten muscles are bodies: the long and short heads of biceps, brachialis, brachioradialis, the humeral head of pronator teres, extensor carpi radialis longus, the long, lateral and medial heads of triceps, and, since 1 December 2026, extensor carpi radialis brevis, the first body of the forearm. Each of the first nine is made from its surface in the anatomy atlas, rebuilt with even triangles of at most half a cube ([Even triangles](../interfaces/remeshing.md)), resized to its measured share ([A muscle from its surface](../tissue/bodies-from-surfaces.md); below), on a lattice of 8 mm cubes, with fibres that follow the muscle's shape, tendon where the atlas draws it thin, and its own measured fibre length. Each is held to its bones at its attachments, a tendon at its enthesis ([Tissue pulling on bone](../tissue/attachment.md)), and kept out of the bones and out of every other body by contact ([Tissues that touch](../tissue/contact.md)). Extensor carpi radialis brevis is cut where its muscle meets its tendon, which runs on as a line to the hand; it is held at the humerus by a short tendon of origin, slides under extensor carpi radialis longus, and is built on 3 mm cubes because it is thin ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)). The ten surfaces have 15,230 corners together, and the bodies stand for 713 cm³ of muscle. Round them runs a sleeve of the arm's deep fascia with its two septa, a membrane they slide in ([Sheets that only pull](../interfaces/membranes.md)). How the pieces of the part come together in each body is [Stage 5: a muscle in three dimensions](../tissue/muscle-3d.md).

**The tissue's physics.** By default the tissue has its own weight and inertia ([Tissue that has weight](../tissue/weight.md), [When tissue's own inertia matters](../solving/inertia.md)); its muscle and tendon relax as [Tissue that loses energy](../solving/damping.md) describes; and each time step is one search for balance of the kind in [Steps near a saddle](../solving/saddles.md).

**Twenty-one line muscles.** Every other muscle with a point of its path on the ulna or beyond pulls on the bones as a line muscle of Stage 3, beside the bodies: the wrist's flexors and extensors, the long muscles of the fingers and thumb, the pronators and supinator, anconeus, and the lumped interossei of the grasp ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)). The muscles of the shoulder have no bodies and, with the shoulder held, take no part in these experiments.

**The grasp.** The weight hangs from a handle held in the fingers ([Holding a weight with the fingers](grasp.md)). In the tissue arm the fingers are held closed on it. The controller, which works out the activations, plans with a line model in which the fingers are free and held on the handle by the finger flexors, so it asks those muscles for the squeeze: 118.5 N at 20° of elbow bend with 2 kg in the hand.

**The controller.** It plans with a line model of 31 muscles: the 21 line muscles and a line stand-in for each of the ten bodies, with the body's own strength. Each step it compares the tissue's moment about the elbow with what the stand-ins would give in the same state, and corrects its aim by the difference ([Many muscles, one joint](../muscle/load-sharing.md)).

## One set of sizes

The tissue arm shares its bones, paths and fibre lengths with the line model, and since 19 November 2026 the sizes of its elbow muscles too.

**Strength from size.** A muscle's greatest isometric force is its **specific tension** $\sigma$, one value for every muscle, times its physiological cross-section, its volume $V$ over its optimal fibre length $L_0$:

$$ F_0 = \sigma\,\frac{V}{L_0}. $$

In words: for the same fibres, a muscle twice the volume is twice as strong. The model's $\sigma$ is 58.7 N/cm², the one value that brings its strength closest to that of men measured in nine studies ([Stage 3](../muscle/whole-arm-1d.md)); it started from the 50.8 N/cm² of [Saul et al. 2015](../appendix/sources.md#saul2015). So the volume a strength stands for is $V = F_0 L_0 / \sigma$, and a muscle's share of a set of muscles' volume is its share of their strength, fibre length for fibre length.

**The elbow set.** Take the muscles that cross the elbow and act on it most: biceps, brachialis, brachioradialis, pronator teres and triceps, each with all its heads. This is the **elbow set**. MRI of ten young adults measured each one's volume as a share of all the arm's muscles ([Holzbaur et al. 2007](../appendix/sources.md#holzbaur2007vol)): 5.6, 5.7, 2.5, 1.5 and 14.5 % of the arm, with standard deviations of 0.5, 0.7, 0.5, 0.2 and 0.7 percentage points. As shares of the set alone, which together make 29.8 %, they are 18.8, 19.1, 8.4, 5.0 and 48.7 %.

**The line model** gives the elbow muscles these measured shares, keeping the atlas man's total for the set ([Stage 3](../muscle/whole-arm-1d.md)).

**The tissue arm's bodies** are resized to the same volumes. Each atlas surface is scaled across the line from its origin to its insertion, the belly fully and the thin tendons not at all, until it holds the volume its line muscle's strength stands for: the long head of biceps from 95.5 to 70.9 cm³, the short head from 74.0 to 55.0 cm³, brachialis from 76.7 to 128.1 cm³, brachioradialis from 79.1 to 56.2 cm³ and the humeral head of pronator teres from 12.1 to 24.0 cm³; triceps is left as the atlas drew it. The atlas drew a biceps 2.2 times the volume of its brachialis, where the ten young adults had them equal; resized, they hold 125.8 and 128.1 cm³. The nine bodies hold 694 cm³ in all, extensor carpi radialis longus at its share of the forearm's muscles; extensor carpi radialis brevis, also at its forearm share, stands for 19.0 cm³ more, of which its belly, cut short of its tendon, holds 18.4 cm³. The atlas's own sizes are kept as an option. An earlier build of bodies at the measured sizes stalled in the 2 kg curl, at 81.5° in one run and 102.4° in another, with brachialis and pronator teres crowding the front of the elbow; the present one completes it (below). [Limits](limits.md) keeps the dated account.

## A worked example: biceps's share

**The line model.** Its two heads of biceps have peak forces of 358.7 N and 244.4 N and optimal fibre lengths of 116 mm and 132 mm. The volumes they stand for are

$$ V = \frac{358.7 \times 0.116}{587{,}000} + \frac{244.4 \times 0.132}{587{,}000} = 70.9 + 55.0 = 125.8\ \text{cm}^3, $$

since 58.7 N/cm² is 587,000 N/m². The whole set stands for 671.1 cm³, so biceps's share is $125.8 / 671.1 = 18.75\,\%$: the measured 18.8 %.

**The tissue arm.** Its two bodies of biceps hold the same 70.9 and 55.0 cm³, and their line stand-ins are 603 N strong together, as the line model's biceps is.

**Against the measurement.** As a share of the set the measured standard deviation is $0.5 / 29.8 = 1.68$ percentage points. Biceps is

$$ \frac{18.75 - 18.79}{1.68} = -0.02 $$

standard deviations from the young adults' mean. Brachialis is 128.1 cm³, 19.1 % of the set against 19.1 % measured, and 874 N strong. These agree because the sizes were set to them: the comparison checks the arithmetic, not the model.

## Try it

The laboratory draws the tissue arm's ten bodies and its three bones in the atlas's pose and highlights the muscle you choose. The plot sets each muscle's share of the elbow set in the tissue arm and in the line model against the measured share, with the measurement's spread of one standard deviation either way; a muscle on the dashed line has exactly the measured share.

<kenoma-lab name="elbow-set-sizes"></kenoma-lab>

1. **Check the worked example.** With biceps chosen: 125.8 cm³ and 18.8 % in both arms, 18.8 ± 1.7 % measured, 0.0 standard deviations away; 603 N.
2. **Predict, then check: brachioradialis.** It is a long, slim muscle of the forearm. Will the atlas have drawn it too large or too small? Too large: its atlas surface held 79.1 cm³, and the body was shrunk to 56.2 cm³, 8.4 % of the set, the measured share. Pronator teres was drawn too small and grown.
3. **The muscle that agrees.** Choose triceps. Its three heads hold 327.3 cm³ in both arms, 48.8 % of the set, against 48.7 % measured: the atlas drew it in proportion, and neither arm changed it.
4. **Read the plot.** Every point of both arms lies on the dashed line, the tissue arm's over the line model's: the two arms now share their bending among the elbow's muscles as a measured arm does, and alike.

## The 2 kg curl

The arm's standard experiment raises 2 kg, held in its closed fingers, from 20° of elbow bend to 110° in one second along a smooth path, and holds it there. The aim is to follow the path, peak within a degree of 110° and end there at rest.

**Re-recorded (13 December 2026).** The numbers below are those of the committed recording, made again by tissue round T27. That round changed one thing in the model: every tendon cube of every body now takes its stiffness from human tendon tissue as measured, a toe and then a straight line of slope 785.6 MPa, whatever force its station carries; this law is the default, and `TISSUE_TENDON_LAW=force` switches back to the law before it ([Tendons as bodies](../interfaces/tendon-volumes.md#the-tendons-inside-the-tissue-arms-muscles)). The recording before it, made by tissue round T26 on 12 December, changed one thing too: each station of a muscle's internal tendon now carries the force of the fibres that have ended on it, over the tendon's whole cross-section there, where it had carried the muscle's whole force over a sliver ([Tendons as bodies](../interfaces/tendon-volumes.md#the-tendons-inside-the-tissue-arms-muscles)). The one before that, made by round GPU7 on 9 December, is the arm's model as it stood after tissue round 23: since then the two heads of biceps and the long head of triceps start from their measured sites on the shoulder blade, and pectoralis major from its measured trunk origins ([The arm, piece by piece](anatomy.md)). The solver also changed: it predicts each step's start from the last ones and skips shifts that are proven too small (SOLVE1, SOLVE2, GPU7, [How fast, and why](../solving/efficiency.md)), which changes how each balance is reached but not the test it passes. Tissue round 23 had made two changes to the default: the skeleton the tissue moves now turns the forearm too, so nothing holds its rotation but the muscles, and every body is built from its surface rebuilt with even triangles ([Even triangles](../interfaces/remeshing.md)). Soft-tissue round ST8 had just made the forearm bodies stiffer across their fibres (a cross-fibre ratio of 0.61). Before them, tissue round 24 had made two changes to the default: extensor carpi radialis brevis is a body, and the controller reckons each fibre's force at the speed the wanted path gives it rather than the speed the joint moves with its error ([Many muscles, one joint](../muscle/load-sharing.md)). Before them, tissue round 22 had put the bodies' fibres on the lines' measured passive curve ([How a fibre makes force: length](../muscle/force-length.md)), one volume rule per group of cubes, starting shapes checked free of each other, the forearm's rotation held by the muscles in the controller's picture, the elbow's attachments on measured sites (own-mesh stage 4b) and the triceps' paths round the olecranon (elbow round E4).

**What it did.** The curl met its aim and its checks: the elbow ended 0.03° from 110°. It strayed at most 1.53° from the wanted path once the move had begun, at 1.13 s as the move slows into the hold, where T26's recording strayed 3.34° and GPU7's 1.71° (1.58° in the lead-in, 1.64° before). The forearm turned at most 3.0° from where the controller holds it in the lead-in while the muscles woke, at most 2.1° during the move (at 0.88 s), and ended 0.06° off.

- **Contact.** No muscle went more than 0.40 mm into a bone, no two muscles kept apart more than 0.81 mm into each other, and no two surfaces overlapped by more than 0.62 mm (extensor carpi radialis longus into brevis, at 0.90 s). All are within the 1 mm the curl allows.
- **Work.** The work done on the skeleton by the bodies (10.392 J) and the line muscles (0.730 J), less the joints' damping (0.728 J), is what the skeleton gained, 10.394 J, to 0.0001 J.
- **Energy.** Its [energy ledger](../solving/energy-ledger.md) closes. Of 13.69 J the muscles put in, what is not passed to the bones, stored, or lost to viscosity and the stepping rule is −0.37 J (−0.50 J in T26's recording): the work of the force the searches leave unbalanced.
- **Cost.** The searches took 8,401 Newton iterations and 15,655 factorisations, against T26's 10,436 and 18,161, GPU7's 14,984 and tissue round 23's 24,403. The steps took 3,666 s at the computer's 45 W setting, with less other work beside it than T26's 8,803 s had, so the counts are the comparison ([How fast, and why](../solving/efficiency.md)). The graphics card's time for GPU7's recording was 2,257 s, and round GPU8 ran the whole curl on the card once more on 10 December, on GPU7's path, in 2,972 s at a higher load; the card has not run it since GPU8, so not with either tendon change ([Two back ends](../solving/back-ends.md)).

**What it shows.**

- **The bodies pull less than their stand-ins.** The controller estimates how far the bodies fall short of their line stand-ins in the same state. At the end of the curl that estimate is −19.0 N·m (−29.1 N·m in T26's recording, −20.6 N·m in GPU7's), and the controller makes up the difference by its correction. So the arm follows its path with more activation than the line model asks for.
    - At the end brachialis is at an activation of 0.592 and pulls 165.9 N (0.831 and 363.6 N in T26's recording, 0.630 and 214.3 N in GPU7's).
    - The two heads of biceps are at 0.369 and 0.230, brachioradialis at 0.416, pronator teres at 0.124, and extensor carpi radialis longus at 0.175.
    - Extensor carpi radialis brevis is at 0.045 and pulls 9.4 N, about as its line would in the same state (7.5 N).
    - The line model holds the same weight with brachialis at 0.167.
    - The elbow moment the bodies give at the end is about the same as in the last two recordings (6.64 against 6.59 and 6.67 N·m), with about a third less activation than T26's and slightly less than GPU7's.
    - **The tendon law causes this.** T26's rule had made a tendon's stiffness scale with the force its station carries at peak, so its internal tendons were 3 to 4.5 times more compliant where few fibres had ended (3.3 times in brachialis, 4.5 times in brachioradialis). The two recordings agree to 0.2° until 0.85 s. Then, as the move slows past 87°, the measured law's bodies give 0.3 to 0.6 N·m more between 0.90 and 1.00 s, the arm lags less (up to 1.87° ahead of T26's curl, at 1.10 s), and the controller raises the flexors less: brachialis by up to 0.26 less. Against GPU7's recording, made before T26's rule, the new curl lies within the CPU's own spread in angle (0.30°), moment (0.37 N·m) and activation (0.043), though not in pull (49.9 N against 30.3 N, brachialis) or in the bodies' surfaces (25.4 mm against 12.4 mm).
    - Against the one like-for-like measurement, the curl still holds with more brachialis and brachioradialis activation than people use: 0.59 and 0.42, against 0.83 and 0.54 in T26's recording. Naito et al. measured 0.36 ± 0.14 and 0.15 ± 0.11 at 7.2 N·m and 90°; the curl holds at 110°, a different posture ([Many muscles, one joint](../muscle/load-sharing.md)). Held still at 90° instead, the bodies give Naito's 7.2 N·m with brachialis at 0.40 (round T27). Round T28 (14 December 2026) held them still at 110°, the curl's own posture, with the curl's own hold activations: after settling they give 6.35 N·m, against the curl's 6.64, and fall 19.3 N·m short of their lines, against the controller's estimate of 19.0. So the moving arm and its controller are not the cause. The bodies are weak at 110°: at the same activations their moment there is 0.55 of what it is at 90°, where their lines' is 0.92 and men's measured strength 0.935 ([Frey-Law et al. 2012](../appendix/sources.md#freylaw2012)). For 7.2 N·m they need brachialis at 0.36 at 90° but 0.63 at 110°; measured people need about the same at both angles ([Measured activation](../muscle/measured-activation.md)).
    - **Brachialis loses most of it.** Its body gives 0.40 of its line's moment at 90° and 0.18 at 110°, half of the whole shortfall there. Its lever, moment over pull, falls from 20.8 mm to 11.2 mm, where its line has 28.2 mm and cadavers about 26 mm ([Murray et al. 2000](../appendix/sources.md#murray2000)). Nearly relaxed at 110° it pushes on its attachments with 106 N and extends the elbow by 1.66 N·m: its belly is squeezed as the elbow closes, though its fibres are not stretched. All the relaxed bodies then give −2.08 N·m, more than the relaxed elbow measured allows there (about ±0.9 N·m; [Wiegner and Watts 1986](../appendix/sources.md#wiegner1986)). Alone, the same brachialis body keeps a lever of 24.8 mm at 110° and pushes nothing, so its neighbours make the loss: among the six flexors in front of the elbow, it is brachioradialis pressing on it (44 N), not biceps. Biceps loses most of the rest; its own lever is short even alone (29 mm at 110°, its line 47 mm). No change has been made for this yet: any change to how those bodies meet moves the whole curl, which would have to be recorded again.
    - **What presses on brachialis (round T29, 14 December 2026).** In the whole arm the same hold was split into every force on each body. Pronator teres presses on brachialis with 174 N at the curl's activations, while pulling on the radius with only 30 N, and with 111 N nearly relaxed: that is the relaxed push. Brachioradialis adds 59 + 21 N, biceps 25 N, the fascia 5 N and the filler's tethers under 0.5 N. Built without the pronator teres–brachialis contact, brachialis gets its lever back (24.8 mm), so that contact takes it. Pronator teres acts as a strut because of how its origin is bound. An origin was bound through every corner of every 8 mm cube that holds a piece of it. That holds pronator teres rigidly to a cube's depth below its surface, a tenth of its nodes. Brachialis's insertion had the same fault until tissue round 17. So T29 built a switch, off by default (`TISSUE_ORIGIN_REACH=fleshy`). The six muscles whose fibres arise from the bone over an area are then held only at their footprint's surface, by round 17's rule: brachialis, the lateral and medial heads of triceps, pronator teres, brachioradialis and extensor carpi radialis longus ([Gray 1918](../appendix/sources.md#gray1918)). The tendons of origin are bound as before. Holding every origin that way failed: biceps's short head was then held by one node and the arm did not balance.
    - **With the switch, held still (measured).**
      - Pronator teres presses on brachialis with 24 N at 110°, and 3 N nearly relaxed.
      - Brachialis's lever is 24.4 mm at 90° and 23.9 mm at 110°, inside the measured 26 ± 3 mm.
      - The nearly relaxed elbow gives +0.33 and −0.25 N·m at 90° and 110°, within the ±0.9 N·m measured.
      - Naito's 7.2 N·m at 90° takes brachialis 0.352, against the measured 0.36 ± 0.14.
      - **The fall from 90° to 110° is still too steep:** 0.648 of the 90° moment, against 0.935. Biceps still loses 44 %. Brachialis, held at its surface, pulls a third less at 110°, alone as well as in the arm. So 7.2 N·m at 110° takes brachialis 0.562.
    - The switch is not the default. Making it so moves the whole curl, which would have to be recorded again. Biceps's short lever has a cause of its own (T29, section 2): its tension enters the near side of the block of cubes that binds its insertion, 36 mm from the axis, though the insertion lies 46 mm out.
- **The forearm held by its muscles.** Nothing holds the forearm's rotation in a hand-held curl, so the controller must balance it with the muscles that turn it. Biceps turns the palm up and brachioradialis turns it down as they bend the elbow, and supinator takes up the rest: Since 2 December 2026 the skeleton the tissue moves turns the forearm too, so the bodies' own moments about the rotation must be balanced as well, and they are not their lines': at the end the bodies pronate 0.53 N·m less than their lines would in the same state, a difference a support used to carry. The controller makes it up with the pronating flexors, so at the end brachialis works at 1.60 times the long head of biceps and brachioradialis at 1.13 times (1.54 and 1.00 in T26's recording, 1.57 and 1.06 in GPU7's), where with the skeleton holding the rotation they worked at 1.31 and 0.76, and with the controller holding it too at 1.61 and 1.13 ([Many muscles, one joint](../muscle/load-sharing.md)). The skeleton still holds the wrist.
- **One passive curve, one arm, a stiffer body.** The relaxed lateral head of triceps pulls 19.3 N as a body at the end, where its line pulls 9.5 N (20.6 N in T26's recording, 21.2 N in GPU7's and tissue round 23's, 42.3 N in the one before; the relaxed body's end pull has moved between 19.3 and 47 N over the last ten recordings, whose models differ only a little). The two share one passive curve now; the fibres carry about 12 N of the body's pull, and the rest is its ground substance and tendon. The controller reckons with the lines, so it does not expect that resistance.
- **The forearm's other muscles matter.** The 21 line muscles beside the bodies, most of all those of the epicondyles, add to the elbow's moment ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)).
- **The sizes are the measured ones.** Biceps and brachialis are each about 19 % of the set, so the tissue arm shares its bending among the elbow's muscles as a measured arm does. Brachialis, the largest of them, works hardest.

The earlier run's fibre work, its split between tissue and lines and its sleeve pressures were not re-printed for this recording, so they are left out here.

**A recording.** The run writes every body's surface in every frame of the motion to a recording, which the desktop application replays ([Building the book and the simulator](../appendix/build.md)). It can also write the stress inside the tissue beside it: for every body, every frame and every corner of its surface, eleven quantities, among them the active and passive fibre stress, the pressure, the principal stresses, the contact pressures on bone and on neighbours, and the map of the recovery's error of [Reading stress out of a body](../accuracy/stress.md). For the curl it was a file of about 8.6 MB with nine bodies, and the tenth adds about a tenth to it (by its share of the corners; not yet written), made again whenever it is wanted. The replay colours each body by the quantity chosen.

## The default model, 1 December 2026

What the arm is when nothing is changed:

| Part | Default | Built, not the default |
|---|---|---|
| Muscle surfaces | the atlas's own | surfaces rebuilt from a labelled volume of the arm |
| Sizes of the bodies | the line muscles' measured shares (young adults; the forearm's two by their share of the forearm) | the atlas's |
| Attachments | binding by vertex; brachialis's tendon at its enthesis; biceps's long head by its tendon of origin; the lateral head of triceps above the radial groove; the long head of triceps on its measured insertion, 14.7 to 18.3 mm from the olecranon's tip as built | binding by area (the curl ends 8.5° short); the medial head below the groove (it overlaps biceps) |
| Fascia | the arm's sleeve and its two septa, as membranes the bodies slide in | the forearm's fascia with the bicipital aponeurosis |
| Contact between bodies | every pair of the ten kept apart; extensor carpi radialis brevis slides under longus with loose tissue's shear | only neighbours within a cube |
| The forearm's other muscles | extensor carpi radialis brevis as a body, held by a tendon of origin; 21 line muscles beside the bodies | each forearm muscle as a line |
| The hand | fingers held closed on the handle | the weight welded to the hand |
| The wrist in the controller | balanced by the muscles that cross it | carried by the held joint |
| Shoulder blade and collar bone | fixed to the trunk | moving with the arm by the measured rhythm ([The moving shoulder girdle](shoulder-girdle.md)) |
| Tissue physics | weight, inertia, relaxing muscle and tendon | without them |
| Line model's elbow muscles | measured shares (young adults) | the shares of older men |

## Check against measurement

The arm's parts have their own checks in their chapters. For the whole, two comparisons exist:

- **Shares of the elbow set**, above: every muscle of the set lies within 0.05 standard deviations of the young adults' mean, by construction. Before the bodies were resized, the atlas's biceps was 3.8 standard deviations above it, brachialis 3.3 below, brachioradialis 2.0 above and pronator teres 2.7 below.
- **The largest cross-section of biceps** in the atlas is 14.1 cm², twice the mean measured by [Kobayashi et al. 2026](../appendix/sources.md#kobayashi2026), 2.7 standard deviations above it in a group half of whom were women; brachialis's is 0.4 below. Resized, the two heads of biceps are at most 5.78 and 4.63 cm² across and brachialis 12.04 cm²; the resized muscles have not yet been compared with that measurement.

There is no measurement of a living arm curling 2 kg against which the curl's internal numbers, the bodies' moments or the stresses, can be held.

## What this model leaves out

- **The filler between the muscles.** The bodies have the measured sizes and a sleeve to slide in, but nothing fills the space between them. [One muscle, many people](shape-variation.md) shows how muscles vary between people.
- **Bodies for the other muscles.** The forearm's other 21 muscles are lines that press on nothing, and the shoulder's muscles have no bodies.
- **Everything else between the muscles.** The filler, fat and skin are absent, and the nerves and vessels take no part in the motion ([What the model leaves out](limits.md)).
- **Joints in motion.** Only the elbow moves; it is a hinge here, not the [real elbow](../joints/real-elbow.md) of cartilage and ligaments.
- **Bone that bends.** The bones are rigid; [How much does a bone bend?](bone-bending.md) works out how much they would bend.
- **A second person.** Everything is drawn from one man's atlas ([Fitting the arm to a person](scaling.md)).

## Summary

- The tissue arm is ten bodies of tissue on the line model's skeleton, the elbow's nine and the forearm's first, held to their bones at their attachments, kept out of bone and their paired neighbours by contact, with weight, inertia and relaxing materials, and 21 line muscles beside them.
- A muscle's strength is $\sigma V / L_0$, so its share of the elbow set's volume is its share of the set's strength.
- The line model gives the elbow muscles their measured shares, and the bodies are resized to the same volumes; the atlas had drawn biceps 2.2 times the size of brachialis, 3.8 standard deviations too large.
- The arm curls 2 kg to 110° within 1.53° of its path once the move has begun, ending 0.03° off and within its contact limits. Its forearm is free to turn and held within 3.0° by its muscles. Its bodies pull less than their line stand-ins would, and the controller makes up the difference (recorded 13 December 2026, with the tendons' measured law).

**Next:** the wrist that the curl holds still is itself two rows of small bones: [The wrist as two rows of bones](carpus.md).
