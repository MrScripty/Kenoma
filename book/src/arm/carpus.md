# The wrist as two rows of bones

**The question.** The wrist has eight small bones between the forearm and the hand. How do they move when the hand bends and tilts, and how much of that can a model with no new joint coordinates capture?

The arm model of [Stage 3](../muscle/whole-arm-1d.md) turned the hand on the forearm about two axes, as if the wrist were one universal joint. In a living wrist the hand's turn is shared between two layers of bones, and the bones of the first layer turn by less than the hand does. A model that is to carry the hand's loads through real bones has to place each of those bones correctly first. This chapter shows how measurements of living wrists were used to move the first layer, and why that is a step towards a wrist of eight bones rather than its end.

By the end you will be able to work out where the first row of wrist bones points for any pose of the hand, and say what the model of the wrist does and does not yet do.

## The idea, in small steps

**Two rows.** The **carpal bones** sit in two rows ([Gray 1918, p. 221](../appendix/sources.md#gray1918)). The **proximal carpal row**, next to the forearm, is the scaphoid, the lunate, the triquetrum and the small pisiform. The **distal carpal row**, next to the palm, is the trapezium, the trapezoid, the capitate and the hamate. The distal row is bound tightly to the metacarpals: the third metacarpal follows the capitate to within 1 to 4° ([Rainbow et al. 2012](../appendix/sources.md#rainbow2012)). So the distal row and the palm move almost as one body.

**Two joints.** The **radiocarpal joint** lies between the radius and the proximal row; the **midcarpal joint** lies between the two rows. When the hand turns on the forearm, part of the turn happens at each.

**A row with no muscle.** No muscle ends on the scaphoid, the lunate or the triquetrum. The proximal row is moved only by its neighbours, pressed between the radius and the distal row and tied to them by ligaments. A body that sits between two others and is moved only by them is called an **intercalated segment**.

**Measured from living wrists.** Andreassen and colleagues scanned the wrists of three people with **four-dimensional CT**: CT images taken many times a second while the wrist moves, so that each bone's position is known at each moment. Their data are open (CC BY 4.0), and the project keeps an unmodified copy ([Andreassen et al. 2026, data](../appendix/sources.md#andreassen2026data); [Andreassen et al. 2026](../appendix/sources.md#andreassen2026)). Fitting each bone's angles against the hand's over many frames gives a **coupling coefficient**: how many degrees a bone turns per degree the hand turns.

For the scaphoid and lunate of two of the wrists, this project's fit gave:

| Bone | Bend per degree the hand bends | Bend per degree the hand tilts toward the little finger | Tilt per degree the hand tilts |
|---|---|---|---|
| Scaphoid | 0.77 | −0.71 | 0.37 |
| Lunate | 0.45 | −0.68 | 0.27 |

The scaphoid follows the hand more closely than the lunate does. Both bend back (the minus sign) when the hand tilts toward the little finger: the row rolls as well as tilts.

**The row in the model.** The model's proximal row is one body carrying the atlas surfaces of the scaphoid, lunate and triquetrum. The **pisiform** is its own body: it is a **sesamoid**, a bone that lies inside a tendon, here the tendon of flexor carpi ulnaris, and it rides on the triquetrum with the row, by its own two driven turns with the row's coupling. Its angles are the pooled coupling of the two bones, written with $\theta_f$ for the hand's bend toward the palm and $\theta_d$ for its tilt toward the little finger (in degrees):

$$\text{row bend} = 0.61\,\theta_f - 0.70\,\theta_d, \qquad \text{row tilt} = 0.32\,\theta_d.$$

In words: the row bends six tenths as far as the hand, rolls back seven tenths of a degree for every degree of tilt, and tilts a third as far. The row turns about its own centre, 1.9 mm beyond the near end of the capitate, where the measured axes of the scaphoid and lunate pass ([Rainbow et al. 2012](../appendix/sources.md#rainbow2012)). The hand keeps turning about a point in the head of the capitate, where its measured axes cross.

**What the row changes and what it does not.** The row has no coordinate of its own: its angles are fixed by the hand's, as a **driven joint**, whose position is a set function of other coordinates ([Joints and degrees of freedom](../skeleton/joints.md)). It is given no mass of its own, because its bones' few cubic centimetres are under 2 % of the hand. What it changes:

- **The hand hangs from the row.** The wrist is two joints one after the other: the row turns on the radius, and the hand on the row. The tendons that cross the wrist bend round cylinders carried by the row, each as large as clears every point of its path in every pose of both joints, and no path passes inside one.
- **Flexor carpi ulnaris runs through the pisiform.** It ends on the pisiform, and its path goes on from the pisiform's far end along the **pisohamate and pisometacarpal ligaments**, which continue its tendon to the hook of the hamate and to the base of the fifth metacarpal, to the hand. Its leverage about the tilt toward the little finger is 11.0 mm, where the same arm with the wrist as one rigid joint gives 17.3 mm; ten wrists measured by tendon travel had 11.7 mm (SD 4.2 mm) ([Garland et al. 2018](../appendix/sources.md#garland2018)).
- **Where the bones are**, which is the first thing a model of their contacts and ligaments needs.

## A worked example

Bend the hand 40° toward the palm, with no tilt.

- **Row:** $0.61 \times 40 = 24.4°$ toward the palm.
- **Midcarpal joint:** the hand turns on the row by $40 - 24.4 = 15.6°$.

Now tilt the hand 20° toward the little finger, with no bend.

- **Row bend:** $-0.70 \times 20 = -14.0°$: the row bends 14° back.
- **Row tilt:** $0.32 \times 20 = 6.4°$.
- **Midcarpal joint:** the hand tilts on the row by $20 - 6.4 = 13.6°$, and bends on it by $0 - (-14.0) = 14.0°$ toward the palm.

So in a tilt, more than two thirds of the tilt happens between the two rows, and the row rolls back almost as far as the hand tilts.

## Try it

The laboratory bends and tilts the hand. The three bones of the proximal row and the pisiform turn by the measured shares; the hand carries the distal row and the metacarpals. **The proximal row** can be made to turn with the hand, as one rigid wrist.

<kenoma-lab name="two-row-wrist"></kenoma-lab>

1. **Check the worked example.** The lab opens with the hand bent 40° toward the palm: the row is bent 24.4° and the midcarpal joint 15.6°.
2. **Tilt.** Set the bend to 0° and the tilt to 20°. Before you look, predict the row's bend. It is 14.0° *back*, and the row tilts 6.4°.
3. **Compare with the bones.** In the plots the row's line lies between the scaphoid's and the lunate's. A mean of two bones must lie between them; the row stands for both.
4. **One rigid wrist.** Make the row turn with the hand. The midcarpal joint reads 0°: the wrist bones move as if glued to the hand, which is what the model's wrist was before it had two rows.

## Check against measurement

| Measure | Measured | Model |
|---|---|---|
| Row's share of the hand's bend, toward the palm and back | 0.46 to 0.70 and 0.37 to 0.75 ([Wolfe et al. 2000, abstract](../appendix/sources.md#wolfe2000); [Rainbow et al. 2012](../appendix/sources.md#rainbow2012); [Stoesser et al. 2016](../appendix/sources.md#stoesser2016)) | 0.61 both ways |
| Midcarpal joint's share of the tilt | 60 to 86 % ([Kaufmann et al. 2005, abstract](../appendix/sources.md#kaufmann2005)) | 68 % |
| Where the row's axes pass | 1.6 to 3.6 mm beyond the near end of the capitate | 1.9 mm |

The coupling is fitted to the data it is compared with, so the first row of the table is a check of the fit, not a prediction. Within one wrist, single bones scatter about such a fit by 2 to 3° in bending.

**Where the atlas put the carpus.** Set beside the three scanned wrists, each fitted to the atlas's radius, the atlas's carpal bones sit 6.1 mm too far toward the little-finger side and 2.8 mm too far toward the back of the hand, and the joint space between the radius and the lunate is 4.81 mm, where the three wrists have 0.78 to 1.55 mm. Moved onto the three wrists' mean, the radius–lunate space becomes 1.51 mm. The atlas hand itself sits 4.3 mm toward the little finger, 2.4 mm toward the back and 1.8 mm toward the elbow of where the three wrists place it, 5.25 mm in all. That was the first seat. The tendons that end in the hand move with it, by a share that grows from nothing at the joint between the radius and the row to the whole move at the joint between the two rows: a judgement, since no measurement says how the soft tissue over the carpus follows the hand.

**The ulna and the carpus seated together.** The same scans show two faults in the atlas's ulna. It reaches too far toward the hand, and its head stands 2.4 mm off the notch of the radius it turns in, where the scanned wrists have 0.12 to 0.28 mm. Correcting the ulna alone would push the lunate's joint space out of the scanned range with it. So the model corrects them together, by one fit of every measured relation of the forearm and wrist, each weighed by how much people vary in it.

- The ulna is shortened by 3.91 mm along its own line.
- Its head is moved 2.34 mm toward the radius and 0.81 mm toward the palm, into the notch, where it stands 0.02 mm from the radius.
- The carpus is seated again with them. The hand now sits 4.77 mm from where the atlas draws it.
- The same fit lengthens the ulna's other end: the tip of the olecranon is moved 3.56 mm further from the coronoid, to about the 27.5 mm measured on the CT of nine donated arms ([MULTIS](../appendix/sources.md#multis-simtk)).

When measurements of the same anatomy disagree with each other through the atlas, fitting them together, each weighed by its spread, is fairer than satisfying one at the others' expense. The cost is visible. 15 of the 17 neighbouring joint spaces lie inside the range of the three scanned wrists. The two between the lunate and the forearm bones lie just outside: the space to the radius is 0.61 mm against 0.78 to 1.55 mm, and the space to the ulna 5.59 mm against 2.04 to 4.71 mm.

## What this model leaves out

- **Eight bones.** The proximal row is one body; its three bones do not move against each other, although the scaphoid and lunate turn up to 16° relative to each other in life. The triquetrum, hamate and pisiform have no measured coupling in the open data used here.
- **The pisiform's own motion.** It rides on the row; the stretch of its ligaments is counted as part of the tendon of flexor carpi ulnaris.
- **How the soft tissue shares the hand's move.** The tendons over the carpus follow the seated hand by a linear rule, a judgement.
- **Loads through the row.** The hand's joint force passes straight to the radius, not through the row's bones. Cartilage contact between the bones ([Cartilage in contact](../joints/contact.md)) and ligaments between them ([Ligaments between real bones](../joints/ligaments-3d.md)) would supply it.
- **A person's own wrist.** The coupling is the pooled fit of two wrists.

## Summary

- The wrist's carpal bones sit in two rows. The distal row moves with the palm; the proximal row, which no muscle moves, turns by part of the hand's turn.
- Four-dimensional CT of living wrists gives coupling coefficients: in the model the proximal row bends 0.61 of the hand's bend, rolls back 0.70° per degree of tilt toward the little finger, and tilts 0.32 of it.
- The row is driven by the hand's coordinates and adds no coordinate and no mass. The hand hangs from it, two joints in series, and flexor carpi ulnaris runs through the pisiform, its own body, with the measured leverage.
- Measured against the same data, the atlas's carpus and hand sat several millimetres off. Seated together with a shortened ulna by one weighted fit, the hand moved 4.77 mm, and 15 of 17 joint spaces fall inside the measured range.

**Next:** [Holding a weight with the fingers](grasp.md) gives the fingers a joint of their own.
