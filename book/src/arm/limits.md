# What the model leaves out

**The question.** Which parts of a real arm does the model not have yet, which of its comparisons with measurement fail, and how far can each of its answers be trusted?

Every chapter of this book ends with what its model leaves out. This one gathers those lists for the whole arm and adds what no single chapter owns: the comparisons the model fails, the numbers that were set to make it agree rather than measured, and the one person it is built from. A number from the simulator is worth what the weakest piece under it is worth, so a reader who wants to use one needs this list as much as the chapters.

This chapter changes as the model does. Each statement carries the date on which it was last true. By the end you will be able to say, for any part of the arm, whether it is simulated, simplified or absent, and which of the model's answers rest on a calibration.

## How to read the status

A part of the arm passes through the same steps: research into the anatomy and the measurements; a model of its shape and material with every value sourced; a simulation, first as an option and then on by default once it is checked; comparisons with measurement, kept even when they fail; and a chapter of this book. "Simulated" below means on by default in the arm the book's chapters run. "Built" means it exists as an option and is not yet the default.

## Tissues missing or not yet simulated (19 November 2026)

| Tissue | In the model | What is missing |
|---|---|---|
| Bones of the arm | rigid bodies ([Bones as rigid bodies](../skeleton/rigid-body.md)) | bone as an elastic material; bending is worked out afterwards only ([How much does a bone bend?](bone-bending.md)) |
| Shoulder blade and collar bone | fixed to the trunk | moving with the arm is built, with their own ten muscles, and is not the default ([The moving shoulder girdle](shoulder-girdle.md)) |
| Wrist bones | the first row turns by the measured coupling ([The wrist as two rows of bones](carpus.md)) | the eight bones with their own ligaments and cartilage |
| Muscles as bodies | 9 of about 45, the muscles of the elbow ([The whole arm in three dimensions](whole-arm-3d.md)) | bodies for the other muscles: the forearm's 22 pull as lines beside the bodies, pressing on nothing; the shoulder's are lines only |
| Hand | one lumped joint for the four fingers, closed on a handle ([Holding a weight with the fingers](grasp.md)) | the finger joints, the thumb's motion, the small muscles of the hand, the extensor hood; flexor digitorum profundus and superficialis share the grip as 0.98 to 1 where 1.6 to 1 is measured; flexor pollicis longus takes no part in the grip |
| Tendon sheaths, retinacula, pulleys | the wrist's retinacula as held wraps ([Holding tendons down: retinacula](../muscle/retinacula.md)) | friction in the sheaths is an option, off, because the controller does not yet reckon with it |
| Elbow ligaments, capsule and cartilage | simulated in the real elbow ([Stage 4: the real elbow](../joints/real-elbow.md)) | the tissue arm moves on a hinge |
| Shoulder joint | six lines for the capsule and a surface for the arch over the joint, with the moving girdle | the labrum, the cartilage, the ligaments of the two joints of the collar bone |
| Forearm joints | — | the joint between the lower ends of the radius and ulna, its cartilage disc, the ligaments of the wrist, the sheet between the radius and ulna |
| Deep fascia, septa, aponeuroses | some sheets as options ([Sheets that only pull](../interfaces/membranes.md)) | a sliding sleeve of fascia round the arm's muscles |
| Filler between muscles | — | the loose tissue that fills the space between muscles and lets them slide |
| Bursae | — | every one |
| Fat | — | the fat under the skin, in the armpit and in the elbow's pads; segment masses include it only as part of each segment's whole mass |
| Skin | — | all of it |
| Nerves | — | all of them |
| Arteries and veins | the shapes of 15 vessels, repaired from the atlas, not simulated | their simulation, the blood's mass |

For each, the research is done and recorded with its sources; the model is what is behind.

## Comparisons that fail (19 November 2026)

Four of the model's comparisons with measurement fail. They are kept failing, because a comparison loosened until it passes tells nothing.

**1. Wrist strength, tilting toward the little finger.** Fully active, the model tilts the wrist toward the little finger with 17.9 N·m at its strongest. Ten men reached 9.5 N·m (SD 2.2) ([Delp et al. 1996](../appendix/sources.md#delp1996)), so the model is 3.8 standard deviations too strong. What is known of the cause ([Stage 3](../muscle/whole-arm-1d.md)):

- The comparison makes every muscle that pulls that way fully active, the muscles of the fingers among them. They give 4.6 N·m of the 16.8 N·m with the wrist straight. Whether the men's finger muscles pulled as hard is not known.
- Flexor carpi ulnaris is large in the atlas, 46.4 cm³ where ten young adults averaged 37.1 cm³ ([Holzbaur et al. 2007](../appendix/sources.md#holzbaur2007vol)), and its leverage of 18.6 mm about the tilting axis is above the 11.7 mm (SD 4.2 mm) measured by tendon travel in ten wrists ([Garland et al. 2018](../appendix/sources.md#garland2018)). Set to the pooled measurements of its volume, fibre length and leverage together, it would bring the peak only to 15.4 N·m, still 2.7 standard deviations too strong.
- The model's hand is one rigid piece with most of the wrist's small bones, which in a living wrist take part in the tilt. A rigid hand is expected to overstate the leverage a little.

The same comparison also checks where the strength of bending the hand toward the palm peaks. The men were strongest at 40° of flexion; the model's flexing moment keeps rising as the wrist bends back, to 19.2 N·m at 50° of extension, because its flexors are near their optimal length with the wrist straight and their leverage hardly changes with angle.

**2. Supraspinatus's fibres with the shoulder blade fixed.** Over the shoulder's ranges, every muscle's fibres should stay between 0.4 and 1.7 times their optimal length. With the shoulder blade fixed, raising the arm sideways to 144° is 144° at the ball joint; that brings the top of the humerus up under supraspinatus's origin, and its fibres shorten to 0.38. With the shoulder blade moving by the measured rhythm, about a third of the raise is the blade's, and the fibres stay between 0.47 and 1.47 ([The moving shoulder girdle](shoulder-girdle.md)). The failure belongs to the fixed blade, which is still the default.

**3. A twitch of biceps.** In young adults with the elbow at a right angle, a pair of electrical pulses to biceps raised the elbow's torque to 0.228 of its greatest ([Arney et al. 2025](../appendix/sources.md#arney2025)). The model's time to switch a muscle off, 85 ms, is fitted to a twitch of that size ([Switching a muscle on and off](../muscle/activation.md)). A twitch of the model's biceps alone now reaches at most 0.176 of the flexors' greatest torque, with the longest pulse that still makes a twitch, 50 ms. Since the elbow muscles took their measured shares, the model's biceps is smaller and brachialis larger. Whether the stimulus in the study reached brachialis as well is the open question.

**4. The heaviest weight in the curl.** The weight-curl laboratory of [Stage 3](../muscle/whole-arm-1d.md) offers up to 9 kg. With the measured shares the arm is weaker near the straight elbow, where a curl needs the most torque to set the weight going, and at 9 kg the run stops at 0.20 s, 0.2 N·m short of the torque the move asks for. The heaviest weight it raises in a second is 8.7 kg.

**Other disagreements, recorded with their chapters.**

- With the front bundle of its inner ligament cut, the real elbow opens 10.5° further under a sideways bending load at 60° of bend, where 28 elbows from donors opened 2.8° further ([Finding the pose where every force balances](../joints/balance.md)).
- At the shoulder, two of thirty measured moment arms have the opposite sign and eight differ by more than 20 mm; with the blade fixed, the arm raises itself sideways with 0.42 of the strength of five measured men and pulls down with 1.27 times theirs; with the blade moving, 0.53 and 1.43 times ([Stage 3](../muscle/whole-arm-1d.md), [The moving shoulder girdle](shoulder-girdle.md)).
- The tissue arm's bodies keep the atlas's sizes: biceps is 3.8 standard deviations above its measured share of the elbow's muscles and brachialis 3.3 below ([The whole arm in three dimensions](whole-arm-3d.md)).
- In the tissue arm's curl the bodies give less than half the moment their line stand-ins would in the same state, and the controller makes up the rest.

## Values set to make the model agree (19 November 2026)

A **calibrated value** is set so that the model reproduces a named measurement; that measurement can no longer test the model. These are the arm's:

| Value | Set to reproduce | Where |
|---|---|---|
| Factor 5.34 on the cross-section of the shoulder capsule's six lines | 3 N·m of outward turn at about 52 to 57°, measured on two shoulders ([Moore et al. 2010](../appendix/sources.md#moore2010)) | [The moving shoulder girdle](shoulder-girdle.md) |
| Operating length 1.23 times optimal for five paths of the elbow's flexors (both heads of biceps, brachialis, pronator teres's humeral head, extensor carpi radialis longus), which sets their tendons' slack lengths | bending strength within two standard deviations of 30 men's at five angles; every value from 1.02 to 1.24 passes, the best fit is 1.09 to 1.15 | [Stage 3](../muscle/whole-arm-1d.md) |
| The gap between the real elbow's joint surfaces | its opening under 2 N·m of sideways bending, within the measured spread from 30° to 120° | [Stage 4: the real elbow](../joints/real-elbow.md) |
| 85 ms to switch a muscle off | the measured fall of an evoked twitch of the elbow flexors | [Switching a muscle on and off](../muscle/activation.md) |
| The shoulder blade's resting pose | the measured resting angles, fitted within 1.3 standard deviations, since the atlas's ribs do not allow all of them at once | [The moving shoulder girdle](shoulder-girdle.md) |
| One specific tension, 50.8 N/cm², for every muscle | fitted by its authors to the strength of five young men ([Saul et al. 2015](../appendix/sources.md#saul2015)) | [Stage 3](../muscle/whole-arm-1d.md) |

The last is a published fit, not the model's own, but the same men's strength cannot then test the model's strength independently.

## One person (19 November 2026)

Every bone and muscle shape in the model comes from one anatomy atlas, BodyParts3D ([Mitsuhashi et al. 2009](../appendix/sources.md#bodyparts3d-2009)). It was built on a voxel model made from MRI of one Japanese man, 22 years old, 172.8 cm tall and 65.0 kg ([Nagaoka et al. 2002](../appendix/sources.md#nagaoka2002)), with details then supplied and blurred outlines sharpened by medical illustrators. So the model is one young man, partly redrawn; it is neither an average of many people nor a measurement of any living arm to the millimetre.

What follows from that:

- **His proportions are the model's.** Where his muscles are out of proportion to measured groups, so is the model: his biceps is 2.2 times his brachialis, where ten young adults had them equal. The line model corrects the elbow's muscles to measured shares; the tissue bodies do not yet.
- **Other people are scaled from him** ([Fitting the arm to a person](scaling.md)): lengths with height, volumes with body mass, the shape kept. [One muscle, many people](shape-variation.md) shows how far real people spread round any one shape.
- **The measurements come from other people.** Fibre lengths, tendon properties and strengths are from cadavers and living groups of other ages, sexes and sizes. Every value records whom it was measured in, so that the model can later be fitted to a person, but it is not yet.

Segmenting the arm afresh from open imaging of many people, with a pipeline anyone can rerun, is the way to replace the single atlas.

## Checking against imaging: begun (19 November 2026)

The aim is to hold the whole arm against measured images: CT and MRI of bone and muscle shapes, volumes, lengths and cross-sections, and four-dimensional CT of joints in motion. Two comparisons have been made.

- **The wrist bones.** Four-dimensional CT of living wrists ([Andreassen et al. 2026](../appendix/sources.md#andreassen2026)) gave the measured coupling of the first row of wrist bones and the gaps between them; the atlas's wrist bones were seated on the radius again so that every gap lies within the measured range ([The wrist as two rows of bones](carpus.md)).
- **The muscles.** The atlas's elbow muscles were compared with MRI and cadaver measurements of volume, largest cross-section and length. Volumes lie within the wide spread of a mixed group of men and women; the shares of the elbow's set are sharper and show biceps too large and brachialis too small; biceps's largest cross-section is 2.7 standard deviations above [Kobayashi et al. 2026](../appendix/sources.md#kobayashi2026)'s mean ([The whole arm in three dimensions](whole-arm-3d.md)).

Not yet compared: the bones' shapes and lengths against CT of many people, the cross-sections of the forearm's muscles, the joints' motion other than the wrist's first row, and the shoulder.

## Try it

The weight-curl laboratory of Stage 3 shows the fourth failing comparison as it happens.

<kenoma-lab name="weight-curl"></kenoma-lab>

1. **Find the limit.** Set the weight to 9 kg, keep a move of 1 s and rigid tendons, and run. The run stops at 0.20 s: the muscles that bend the elbow are almost fully active and fall 0.2 N·m short.
2. **Predict, then check.** Will 8.8 kg go? It stops at 0.25 s. At 8.7 kg the arm raises the weight in one second.
3. **Where the torque runs out.** Watch the activations at the start: the stop comes early in the lift, near the straight elbow, where the flexors' leverage is least and the move needs the most torque to set the weight going.

## What this chapter leaves out

- **How uncertain the inputs are.** The comparisons above take each measured input as exact. How the spread of the inputs passes into the answers is in [How the simulator is checked](../solving/trust.md).
- **The solver's own error.** The tissue's answers depend on the size of the cubes as well as on the anatomy; [How fine is fine enough?](../accuracy/convergence.md) measures that.
- **A nervous system.** The controller is a calculation that follows a target, not a model of how people choose their activations ([Many muscles, one joint](../muscle/load-sharing.md)).

## Summary

- On 19 November 2026 the model simulates the bones as rigid bodies, nine elbow muscles as bodies of tissue, the others as lines, the elbow's ligaments and cartilage, a lumped grasp and the wrist's first row; fascia, filler, bursae, fat, skin, nerves and vessels are not simulated.
- Four comparisons fail and are kept failing: wrist strength toward the little finger (+3.8 standard deviations), supraspinatus's fibres with the shoulder blade fixed (0.38 of optimal), a twitch of biceps (0.176 against 0.228), and the heaviest weight of the curl (9 kg, 0.2 N·m short).
- Six values were set to make the model agree, the shoulder capsule's factor of 5.34 among them; the measurements they reproduce cannot test the model.
- Every shape comes from one man of 22, partly redrawn; checking the arm against imaging of many people has begun with the wrist bones and the elbow's muscles.

**Next:** the appendices list the [sources](../appendix/sources.md) behind every value, and the [proved properties](../appendix/proofs.md) of the equations.
