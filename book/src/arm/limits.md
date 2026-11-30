# What the model leaves out

**The question.** Which parts of a real arm does the model not have yet, which of its comparisons with measurement fail, and how far can each of its answers be trusted?

Every chapter of this book ends with what its model leaves out. This one gathers those lists for the whole arm and adds what no single chapter owns: the comparisons the model fails, the numbers that were set to make it agree rather than measured, and the one person it is built from. A number from the simulator is worth what the weakest piece under it is worth, so a reader who wants to use one needs this list as much as the chapters.

This chapter changes as the model does. Each statement carries the date on which it was last true. By the end you will be able to say, for any part of the arm, whether it is simulated, simplified or absent, and which of the model's answers rest on a calibration.

## How to read the status

A part of the arm passes through the same steps: research into the anatomy and the measurements; a model of its shape and material with every value sourced; a simulation, first as an option and then on by default once it is checked; comparisons with measurement, kept even when they fail; and a chapter of this book. "Simulated" below means on by default in the arm the book's chapters run. "Built" means it exists as an option and is not yet the default.

## Tissues missing or not yet simulated (28 November 2026)

| Tissue | In the model | What is missing |
|---|---|---|
| Bones of the arm | rigid bodies ([Bones as rigid bodies](../skeleton/rigid-body.md)) | bone as an elastic material; bending is worked out afterwards only ([How much does a bone bend?](bone-bending.md)) |
| Shoulder blade and collar bone | fixed to the trunk | moving with the arm is built, with their own ten muscles, and is not the default ([The moving shoulder girdle](shoulder-girdle.md)) |
| Wrist bones | the first row turns by the measured coupling, seated with a shortened ulna on four-dimensional CT ([The wrist as two rows of bones](carpus.md)) | the eight bones with their own ligaments and cartilage |
| Muscles as bodies | 9 of about 45, the muscles of the elbow ([The whole arm in three dimensions](whole-arm-3d.md)); extensor carpi radialis brevis is built as a body, held at the elbow by a tendon of origin from its measured footprint, and staged: its curl meets its motion but not its contact check (1.06 mm between bodies kept apart, against a 1 mm limit) | bodies for the other muscles: the forearm's 22 pull as lines beside the bodies, pressing on nothing; the shoulder's are lines only |
| Hand | one lumped joint for the four fingers, closed on a handle ([Holding a weight with the fingers](grasp.md)); a hand with the joints of every digit, its long tendons, its small muscles and a minimal extensor hood is built and staged ([The fingers](fingers.md), [The thumb](thumb.md)) | in the default hand, the finger joints, the thumb's motion, the small muscles of the hand and the hood; flexor digitorum profundus and superficialis share the grip as 2.3 to 1 where 1.6 to 1 is measured; flexor pollicis longus takes no part in the grip. The staged hand fails its fingertip test in three directions, its three pinches and its thumb's forces and laxity, and cannot start a held curl |
| Tendon sheaths, retinacula, pulleys | the wrist's retinacula as held wraps ([Holding tendons down: retinacula](../muscle/retinacula.md)) | friction in the sheaths is an option, off, because the controller does not yet reckon with it |
| Elbow ligaments, capsule and cartilage | simulated in the real elbow ([Stage 4: the real elbow](../joints/real-elbow.md)) | the tissue arm moves on a hinge |
| Shoulder joint | six lines for the capsule and a surface for the arch over the joint, with the moving girdle | the labrum, the cartilage, the ligaments of the two joints of the collar bone |
| Forearm joints | in the seated elbow, an option: the radius riding on the ulna, held at the wrist's radio-ulnar joint by measured springs, with the interosseous membrane's central band and the oblique fibres as rods and the wrist's share to the ulna set ([Stage 4: the real elbow](../joints/real-elbow.md)) | the cartilage of the lower radio-ulnar joint, its disc as a body, the ligaments of the wrist; in the default arm the forearm is one rigid body |
| Deep fascia, septa, aponeuroses | the arm's sleeve of deep fascia and its two septa, as membranes the muscles slide in ([Sheets that only pull](../interfaces/membranes.md)); the forearm's fascia and the bicipital aponeurosis as an option | the forearm's fascia by default, the aponeuroses inside the muscles |
| Filler between muscles | — | the loose tissue that fills the space between muscles and lets them slide |
| Bursae | — | every one; without the bursa and the fat pad behind the elbow, the triceps tendon stands 4.47 to 5.29 mm off the olecranon's tip in near extension, where under 0.2 mm is the target (T-B1, failing) |
| Fat | — | the fat under the skin, in the armpit and in the elbow's pads; segment masses include it only as part of each segment's whole mass |
| Skin | — | all of it |
| Nerves | eight nerves as lines sliding in a bed, from their roots to their ends, reporting strain and excursion; they pull on nothing ([Nerves that slide](nerves.md)) | their volume and wavy course, the pressure on them in their tunnels, the tethers of their branches, a bed for the plexus in the neck and armpit; two of the lines have no cross-section; the excursions measured in exposed nerves match only a frictionless line, not the cadaver bed; the ulnar nerve's strain in fresh dissected arms fails for the wrist's bend, as a strain and segment by segment, because the wrist's pull dies in the forearm's cadaver bed; over the elbow's bend it passes, near its band's edge, on a turn radius not measured ([Nerves that slide](nerves.md#check-against-measurement)) |
| Arteries and veins | the shapes of 18 vessels at measured sizes, the paired veins beside each deep artery added, the deep veins in channels of their own; a law for the artery as a tube and for the veins as channels that collapse, built and off ([Arteries and veins](vessels.md)) | the artery joined to the moving arm, the arteries' tone and pulse, the veins' walls and valves and their push on the tissue (staged), the veins' channels beyond 60° of bend (measured only to 60°: the solver found no balance turning the tissue on to 110°), several vessels (the posterior interosseous artery, the deep brachial veins, the hand's, the lymph vessels), the blood's mass |

For each, the research is done and recorded with its sources; the model is what is behind.

## Comparisons that fail (28 November 2026)

Seven groups of the model's comparisons with measurement fail. They are kept failing, because a comparison loosened until it passes tells nothing. [Where the model and the measurements disagree](../accuracy/disagreements.md) lists every failing comparison test by test, the staged parts' among them, with its source and cause; how the comparisons are made like for like is in [Where the numbers come from](../accuracy/evidence.md). Each strength comparison drives the model's muscles as its study's subjects drove theirs: the muscles that make the moment at the voluntary activation of 0.96 that men reach in a maximal effort, the finger muscles as the hand's task asks, and the opposing muscles as far as they were measured to work ([Stage 3](../muscle/whole-arm-1d.md)).

**1. Wrist strength.** Ten men were strongest bending the wrist toward the palm with it already bent 40° that way, 12.2 N·m (SD 3.7) ([Delp et al. 1996](../appendix/sources.md#delp1996)). The model's strength is nearly flat instead, 18.5 to 19.4 N·m with the wrist bent back, and 15.7 N·m at 40° of bending forward, 0.95 standard deviations above the men there, inside one; its greatest, 19.4 N·m, is 1.9 above their peak. The model's flexors lie near their optimal length with the wrist straight and their leverage hardly changes with angle; the drive of the flexors falls toward the end of their range only as the study measured it. Three wrist comparisons fail. Tilting the wrist toward the little finger, the model gives 7.0 N·m against the same men's 9.5 (SD 2.2), 1.16 standard deviations below. Against other studies of men it bends the wrist back too weakly, on average 1.87 standard deviations below them, and toward the palm too strongly, 1.14 above. Scaled to each of five men of another study it reaches 0.83 of their flexion and 0.45 of their extension.

**2. Supraspinatus's fibres with the shoulder blade fixed.** Over the shoulder's ranges, every muscle's fibres should stay between 0.4 and 1.7 times their optimal length. With the shoulder blade fixed, raising the arm sideways to 144° is 144° at the ball joint; that brings the top of the humerus up under supraspinatus's origin, and its fibres shorten to 0.38. With the shoulder blade moving by the measured rhythm, about a third of the raise is the blade's, and the fibres stay between 0.42 and 1.47 ([The moving shoulder girdle](shoulder-girdle.md)). The failure belongs to the fixed blade, which is still the default.

**3. Palmaris longus's and flexor carpi radialis's fibres.** By the same test, palmaris longus shortens to 0.372 and flexor carpi radialis to 0.381 of their optimal lengths with the elbow and the wrist both bent as far as they go, past the 0.4 the test allows; flexor carpi radialis since its fibres were given the length measured in cadaver series scaled to one sarcomere length, palmaris longus since the hand was seated on its measured place among the wrist bones ([The wrist as two rows of bones](carpus.md)). Whether the limit or the muscle's slack length should give way is the owner's decision.

**4. The seated elbow left free to tip.** In the seated elbow, an option, a load through the hand with the forearm free to tip towards valgus sends 75.3% of it through the radius, where 88% was measured; and with the anterior band released in Roth's rig its valgus stiffness is 0.68 N·m per degree, just above the 0.38 to 0.66 measured ([Stage 4: the real elbow](../joints/real-elbow.md)). In the other rigs it agrees.

**5. The posterior bundle at the end of the bend.** In the last degrees of bending, above about 138° under a varus torque and 143° under a valgus one, the elbow's posterior bundle is stretched past the strain at which the anterior bundle was measured to fail, reaching 10.0% ([Stage 4: the real elbow](../joints/real-elbow.md)). It is one line where the anatomy has a fan, and nothing else in the model shares its load there.

**6. Bending strength near the straight elbow, and the fingers' tenodesis** (since passive round M1, 28 November 2026). Against 30 men, the model bends the elbow at 15° with 29.0 N·m against 56.4 (SD 13.5), 2.03 standard deviations below: the biceps' measured operating length replaced a value that had been calibrated to this test ([Stage 3](../muscle/whole-arm-1d.md)). With every muscle at rest and the wrist flexed 60°, extensor indicis finds no balance, because its fibres are stretched past the 1.34 times optimal length to which the passive curve was measured ([Holding a weight with the fingers](grasp.md)). And with the wrist bent 40° toward the palm the grip is 18 % weaker than at its strongest, where men lost 27 %; this failure was hidden behind a chapter quote until the quotes were re-measured on 29 November 2026.

**7. The ulnar nerve in Mihata's arms** (neurovascular rounds 3 and 4). With the wrist bent back the model's ulnar nerve stretches 0.10 % against 2.8 ± 1.9 %, and its six segments glide 0.13 to 0.17 mm towards the tunnel against 1.9 to 5.4 mm: the wrist's pull dies in the forearm's cadaver bed, derived from embalmed arms. Over the elbow's bend it now passes, 6.85 % against 9.3 ± 2.6 %, since round 4 starts its turn on the groove above the tunnel; its segments stay uniform where Mihata's rise towards the tunnel ([Nerves that slide](nerves.md)).

Two comparisons that failed until 19 November 2026 pass. **A twitch of the elbow flexors** relaxes as measured since the twitch is compared like for like with the study and the time to switch a muscle off was fitted again ([Switching a muscle on and off](../muscle/activation.md)). **The heaviest weight in the curl** is now set from measurement, 8.5 kg, below what the mean of 30 young men could move in the same curl, and the model raises it ([Stage 3](../muscle/whole-arm-1d.md)).

**Other disagreements, recorded with their chapters.**

- With the front bundle of its inner ligament cut, the real elbow opens 10.5° further under a sideways bending load at 60° of bend, where 28 elbows from donors opened 2.8° further ([Finding the pose where every force balances](../joints/balance.md)).
- At the shoulder, two of 34 measured moment arms have the opposite sign and ten differ by more than 20 mm. With the blade fixed, the arm raises itself sideways with 0.62 of the strength of five measured men and pulls down with 1.04 times theirs; pooled over 30 men of four studies, 0.80 and 1.10. With the blade moving, compared about the ball joint as a dynamometer measures, 0.52 and 1.05 of the five men's, and 0.68 and 1.12 of the pooled men's; against the men of [Hughes et al. 1999](../appendix/sources.md#hughes1999) (read second-hand through a later review) in every direction, the moving blade gives on average 1.07 times their strength ([Stage 3](../muscle/whole-arm-1d.md), [The moving shoulder girdle](shoulder-girdle.md)).
- **The relaxed elbow** (since passive round M1, 28 November 2026). The seated elbow's bones, capsule and ligaments alone resist being taken 5, 10 and 15° beyond straight with 0.00, 0.12 and 0.76 N·m, where ten relaxed men needed 3.7, 7.1 and 12.2 N·m ([Chen 1986](../appendix/sources.md#chen1986)). With the relaxed muscles' passive pull, now the default, it resists with 0.73, 1.03 and 2.24 N·m, rests at 57.3° against 73 ± 10°, and is 0.515 N·m per radian stiff against 1.06 ± 0.34. All pass, but every one is low by 1.0 to 1.6 standard deviations, and one standard error on the triceps' cadaver sarcomere length fails the rest or the stiffness. Pushed past 22° beyond straight with more than 6 N·m, the joint gives way ([Why a relaxed elbow resists](../joints/passive-elbow.md)).
- **Two passive curves.** The line muscles take a passive curve measured on one human whole muscle, the gracilis of the thigh, which was measured only to 1.34 times optimal length; 31 of 48 tabulated muscles go beyond that somewhere in their joints' ranges. The tissue's fibres keep the published curve, so in the tissue arm's curl a relaxed body pulls far harder than its line: the lateral head of triceps 177.5 N against 8.8 N at the end ([How a fibre makes force: length](../muscle/force-length.md#research-update-which-passive-curve)).
- **The bones fitted to CT** ([Fitting bones to CT scans](../joints/fitting-to-ct.md)): after the one weighted fit, the head of the ulna still sits 2.8 standard deviations to the little-finger side of the scanned wrists; the styloid keeps the atlas's shape; where the head of the radius sits against the coronoid is read differently by the nine donated arms and by the published references; the fit weighs the distal radio-ulnar joint in the one pose of the scans; and the nine arms are 39 to 65 years old.
- **The veins under a contraction** ([Arteries and veins](vessels.md)): with the elbow's flexors at three tenths of their greatest activation the channel walls close on only a few cross-sections of the brachial veins, and only a little, because the filler round them does not press; the 30 to 42 mmHg measured inside biceps at a tenth to a fifth of its greatest effort is not reproduced.
- **The nerves' plexus** ([Nerves that slide](nerves.md)): the lines run straight through the neck and armpit, tied at the roots, so the strain that raising the arm puts on them is checked by no measurement.
- In the tissue arm's curl, re-recorded on 28 November 2026 on the passive round's model, the curl meets its aim, ending 0.10° from its target and straying up to 2.14° from its path, but the bodies and their line stand-ins do not agree: the controller reckons the model's error at −23.1 N·m late in the hold, against −16.2 N·m before the passive round ([The whole arm in three dimensions](whole-arm-3d.md)).

## Values set to make the model agree (28 November 2026)

A **calibrated value** is set so that the model reproduces a named measurement; that measurement can no longer test the model. These are the arm's:

| Value | Set to reproduce | Where |
|---|---|---|
| Factor 5.02 on the cross-section of the shoulder capsule's six lines | 3 N·m of outward turn at about 52 to 57°, measured on two shoulders ([Moore et al. 2010](../appendix/sources.md#moore2010)) | [The moving shoulder girdle](shoulder-girdle.md) |
| Operating length 1.23 times optimal for three paths of the elbow's flexors (brachialis, pronator teres's humeral head, extensor carpi radialis longus), which sets their tendons' slack lengths | bending strength within two standard deviations of 30 men's at five angles, fitted while it also set both heads of biceps; since passive round M1 gave biceps a measured value, the same test fails at 15° (−2.03 SD) | [Stage 3](../muscle/whole-arm-1d.md) |
| The gap between the real elbow's joint surfaces | its opening under 2 N·m of sideways bending, within the measured spread from 30° to 120° | [Stage 4: the real elbow](../joints/real-elbow.md) |
| 63 ms to switch a muscle off (68 ms before passive round M1) | the measured fall of an evoked twitch of the elbow flexors in fourteen young men | [Switching a muscle on and off](../muscle/activation.md) |
| The shoulder blade's resting pose | the measured resting angles, fitted within 1.3 standard deviations, since the atlas's ribs do not allow all of them at once | [The moving shoulder girdle](shoulder-girdle.md) |
| One specific tension, 58.7 N/cm², for every muscle | the strength of men in the strength studies of Stage 3, each study counted once; fitted again on the present model it would be 3.6 % higher, inside its standard error of about 11 %, so it is kept; it started from the 50.8 N/cm² of [Saul et al. 2015](../appendix/sources.md#saul2015) | [Stage 3](../muscle/whole-arm-1d.md) |
| The seated elbow's ring round the head of the radius, and where the head's centre sits | the head's travel under 40 N in three directions, and the readings of the cadaver rigs, each weighted by its spread | [Stage 4: the real elbow](../joints/real-elbow.md) |
| 0.96 as the most a muscle is driven in a maximal effort | the voluntary activation measured in young men's elbow flexors ([Arney et al. 2025](../appendix/sources.md#arney2025)), applied to every muscle | [Stage 3](../muscle/whole-arm-1d.md) |

The specific tension is fitted to the same strength studies the model is compared with, so those studies cannot test the model's overall strength independently; they still test how its strength is shared among joints and angles.

## One person (28 November 2026)

Every bone and muscle shape in the model comes from one anatomy atlas, BodyParts3D ([Mitsuhashi et al. 2009](../appendix/sources.md#bodyparts3d-2009)). It was built on a voxel model made from MRI of one Japanese man, 22 years old, 172.8 cm tall and 65.0 kg ([Nagaoka et al. 2002](../appendix/sources.md#nagaoka2002)), with details then supplied and blurred outlines sharpened by medical illustrators. So the model is one young man, partly redrawn; it is neither an average of many people nor a measurement of any living arm to the millimetre.

What follows from that:

- **His proportions are the model's.** Where his muscles are out of proportion to measured groups, so is the model, unless it corrects them: his biceps is 2.2 times his brachialis, where ten young adults had them equal. The line model and the tissue bodies both correct the elbow's muscles to measured shares.
- **Other people are scaled from him** ([Fitting the arm to a person](scaling.md)): lengths with height, volumes with body mass, the shape kept. [One muscle, many people](shape-variation.md) shows how far real people spread round any one shape.
- **The measurements come from other people.** Fibre lengths, tendon properties and strengths are from cadavers and living groups of other ages, sexes and sizes. Every value records whom it was measured in, so that the model can later be fitted to a person, but it is not yet.

Segmenting the arm afresh from open imaging of many people, with a pipeline anyone can rerun, is the way to replace the single atlas.

## Checking against imaging: begun (28 November 2026)

The aim is to hold the whole arm against measured images: CT and MRI of bone and muscle shapes, volumes, lengths and cross-sections, and four-dimensional CT of joints in motion. Four comparisons have been made.

- **The wrist bones.** Four-dimensional CT of living wrists ([Andreassen et al. 2026](../appendix/sources.md#andreassen2026)) gave the measured coupling of the first row of wrist bones and the gaps between them; the atlas's wrist bones were seated on the radius again, together with an ulna shortened and seated by one weighted fit of every measured relation, and 15 of the 17 gaps lie within the measured range ([The wrist as two rows of bones](carpus.md)).
- **The muscles.** The atlas's elbow muscles were compared with MRI and cadaver measurements of volume, largest cross-section and length. Volumes lie within the wide spread of a mixed group of men and women; the shares of the elbow's set are sharper and showed the atlas's biceps too large and brachialis too small, so both arms now take the measured shares; the atlas biceps's largest cross-section is 2.7 standard deviations above [Kobayashi et al. 2026](../appendix/sources.md#kobayashi2026)'s mean ([The whole arm in three dimensions](whole-arm-3d.md)).
- **The long bones.** Their cortical walls, sections and lengths were compared with CT of nine donated arms ([MULTIS](../appendix/sources.md#multis-simtk)): the atlas's forearm bones are 17 to 22 % smaller in section at mid-length than the donors' mean, at about their mean length, and the model's bone walls are the donors' measured ones ([How much does a bone bend?](bone-bending.md)).
- **The long bones' shapes.** A mean humerus, ulna and radius, with their main modes of variation, were built from the same nine arms' CT; the atlas bones are 4.4 to 4.7 % shorter than the mean bones. The model still uses the atlas bones: the swap is staged, not made ([Bones from CT scans](bone-shapes.md)).

Not yet compared: the cross-sections of the forearm's muscles, the joints' motion other than the wrist's first row, and the shoulder.

## Try it

The weight-curl laboratory of Stage 3 shows where the model's strength in a curl runs out.

<kenoma-lab name="weight-curl"></kenoma-lab>

1. **The heaviest weight.** Set the weight to 8.5 kg, the heaviest the laboratory offers, keep a move of 1 s and rigid tendons, and run. The arm raises it: brachialis reaches the ceiling of 0.96 for 0.25 s of the lift, the long head of biceps comes close and never reaches it, and no muscle is at the ceiling in the hold.
2. **Predict, then check.** Will the arm raise the same weight in half the time? It stops at 0.02 s, 2.1 N·m short of the torque the move asks for.
3. **Where the torque runs out.** Watch the activations at the start: near the straight elbow the flexors' leverage is least, and that is where the move needs the most torque to set the weight going.

## What this chapter leaves out

- **How uncertain the inputs are.** The comparisons above take each measured input as exact. How the spread of the inputs passes into the answers is in [How the simulator is checked](../solving/trust.md).
- **The solver's own error.** The tissue's answers depend on the size of the cubes as well as on the anatomy; [How fine is fine enough?](../accuracy/convergence.md) measures that.
- **A nervous system.** The controller is a calculation that follows a target, not a model of how people choose their activations ([Many muscles, one joint](../muscle/load-sharing.md)).

## Summary

- On 28 November 2026 the model simulates the bones as rigid bodies, nine elbow muscles as bodies of tissue at their measured sizes inside a sleeve of fascia, the others as lines, the elbow's ligaments and cartilage, a lumped grasp and the wrist's first row; filler, bursae, fat and skin are not built, and the nerves and vessels are built but take no part in the motion.
- Seven groups of comparisons fail and are kept failing: three of the wrist's strength (tilting toward the little finger, bending back across studies, and five men's flexion), supraspinatus's fibres with the shoulder blade fixed (0.38 of optimal), palmaris longus's and flexor carpi radialis's fibres (0.372 and 0.381 of optimal), the seated elbow left free to tip, the posterior bundle at the end of the bend, the elbow's strength at 15°, the fingers' tenodesis and the grip with the wrist bent, and the ulnar nerve in Mihata's arms.
- The relaxed muscles' passive pull is the default since passive round M1, on a measured curve; the relaxed elbow passes all three of its checks, low and fragile.
- Eight values were set to make the model agree, the shoulder capsule's factor of 5.02 and the one specific tension of 58.7 N/cm² among them; the measurements they reproduce cannot test the model.
- Every shape comes from one man of 22, partly redrawn; checking the arm against imaging of many people has begun with the wrist bones and the elbow's muscles.

**Next:** the appendices list the [sources](../appendix/sources.md) behind every value, and the [proved properties](../appendix/proofs.md) of the equations.
