# Tendons as bodies

**The question.** When must a tendon be built as a body of its own, and how is such a body joined to its muscle and its bone?

A rod gives a tendon's force, moments and twist, and for many purposes that is all a simulator needs ([Rods: a line and a frame](rods.md)). It cannot give the stress inside the tendon near its ends, and the arm's tendons do several things a line cannot do at all: they press on the bones they wrap, attach over an area, grow out of a sheet inside the muscle, and are made of bundles that slide on each other. Where any of these matters, the tendon has to be a solid with its own bricks, its own fibres, and its own way of being joined to what it pulls.

By the end you will be able to list what a tendon body can show that a rod cannot, describe how the tissue arm builds the tendons inside its muscles today, and estimate what a tendon of its own would cost.

## What a line cannot carry

The distal tendon of the biceps is the arm's clearest case. Each item below is a reason to resolve the tendon's cross-section, not just its centre line.

- **It presses on bone.** In full pronation the tendon fills 85 % of the space between the radius and the ulna and squeezes the bursa beside it ([Seiler et al. 1995, abstract](../appendix/sources.md#seiler1995)). Tendons that wrap bone grow fibrocartilage, an adaptation to being pressed ([Benjamin & Ralphs 1998](../appendix/sources.md#benjamin-ralphs-1998), record only). A rod pressed on a bone gives a line force with an assumed round section, not a spread of pressure and not the flattening of the section.
- **It ends on an area.** A tendon's attachment to bone, its **enthesis**, is a patch of bone, its **footprint**, and the tissue there is graded from tendon through fibrocartilage to bone, which is thought to ease the concentration of stress ([Genin et al. 2009, abstract](../appendix/sources.md#genin2009)). A rod ends at a point or a rigid section.
- **It grows out of a sheet.** Inside the belly the tendon is an **internal tendon**, 63.8 ± 11.6 mm long and 12.0 ± 4.2 mm wide in 7 arms, which narrows into a free tendon 63.0 mm long, 6.0 mm wide and 3.0 mm thick; it was split in two in 4 of 10 arms ([Walton et al. 2015, Table 1](../appendix/sources.md#walton2015)). A sheet turning into a cord is a change of shape a line cannot follow.
- **It twists.** The tendon turns through 90° on its way down, so the short head's fibres end on the far part of the tuberosity and the long head's on the near part ([Walton et al. 2015](../appendix/sources.md#walton2015)). A Cosserat rod can twist, but it cannot say how the twist shares the strain between its fibres.
- **Its bundles slide.** A tendon is made of bundles of collagen, its fascicles, with a softer tissue between them; in horse tendons that store energy the bundles slide on each other before they stretch ([Thorpe et al. 2012, abstract](../appendix/sources.md#thorpe2012)). In a model of the Achilles tendon built from three **subtendons**, one for each muscle that feeds it, preventing them from sliding removed 96 % of the unevenness of their displacement ([Handsfield et al. 2017](../appendix/sources.md#handsfield2017)). In another, the free tendon's strain was 4.19 to 4.37 % with sliding allowed and 3.04 % with the subtendons tied, against 6.4 ± 3.1 % measured in living people ([Diniz et al. 2023](../appendix/sources.md#diniz2022)). How the bundles slide was not measured in either; both ran the model twice, tied and free, as two bounds.

The triceps' tendon, which grows from a sheet 15 cm long into a broad insertion over the olecranon ([Barco et al. 2017](../appendix/sources.md#barco2017)), and the shared tendinous sheets from which the forearm's flexors and extensors arise, are cases of the same kind. Long tendons running in sheaths in the hand, where only force, excursion and path matter, are not: a rod or a one-dimensional path serves them.

## The tendons inside the tissue arm's muscles

The tissue arm already gives four of its muscles an internal tendon, made of the same 8 mm cubes as the rest of the body. Its cubes are chosen in two steps.

1. **Which cubes.** The cubes of the belly whose centres lie within a measured distance of the insertion, measured along the body, and that lie in a chosen part of each cross-section. For the long head of the biceps that distance is 126.7 mm, the free and internal tendons together ([Walton et al. 2015](../appendix/sources.md#walton2015)), and the part is a band 12.0 mm wide through the middle of each cross-section, the measured width of the internal tendon; that it runs through the middle is a choice. For brachioradialis and the long radial extensor of the wrist the band follows measured tendon sizes ([Blaker et al. 2026](../appendix/sources.md#blaker2026)). For the brachialis the part is the outer layer of the belly on the side away from the humerus, 1.5 cubes deep: the layer [Bending a sheet](thin-bending.md) found far too stiff to bend. No cube that touches the origin is chosen, so every fibre has room between the two.
2. **Where the fibres go.** The fibre field of [A muscle from its surface](../tissue/bodies-from-surfaces.md) is solved again, with the value 0 on the origin and 1 on the insertion and on every node of the internal tendon. Its field lines now run from where the belly begins to the first tendon they meet: each fibre leaves the origin and ends on the internal tendon, shorter than the belly and at an angle to it, as in a pennate muscle.

The internal tendon's cubes are given the tendon law of the one-dimensional model along the muscle, its stress scaled by the muscle's peak force over the internal tendon's cross-section in each station along the body. Where a station holds only a sliver of a cube, that cross-section is nearly zero: one cube of the brachialis gets a reference stress of 315 GPa, where every other tendon cube of the arm has at most 96 MPa, and the solver pays for it in iterations ([Making the solver efficient](../solving/efficiency.md#why-the-searches-creep)). Bounding it is a change to the model, not yet made. Checked against ultrasound of 8 people, the brachialis built this way has its fibres at 9.2° to its tendon when relaxed with the elbow nearly straight and 9.5° at a right angle, against a measured 9.0 ± 2.0° at any angle ([Herbert & Gandevia 1995](../appendix/sources.md#herbert1995)): within the spread. Fully active at a right angle it reaches 11.1° against 24.7 ± 2.4°. Internal tendons were also tried in the three heads of the triceps, as the two thin sheets inside that muscle ([Gray 1918, pp. 444–445](../appendix/sources.md#gray1918)), and left out: their atlas bodies are thin and broad, so the fibres from the bone reached the sheets in a few centimetres, and the relaxed heads pulled hundreds of newtons where their one-dimensional muscles pull tens.

These internal tendons are bodies of a sort, but they are made of the lattice's cubes. A tendon 12 mm wide is about one and a half cubes across, and one 3 mm thick is less than one. They change where the fibres end; they do not resolve the stress inside the tendon. The tissue arm has no free distal tendon of the biceps as a body of its own.

## Or a line beyond the body

The opposite choice is open where a tendon's force and path are all that matter. The long tendons of the forearm's muscles run on past the wrist in sheaths, far from their bellies. A body for the belly can stop where its fibres end, and the tendon can go on as a line along the line muscle's path. Both are pulled by one stored energy of the tendon's length, so the tendon's pull on the body and on the skeleton are equal and opposite exactly. The first forearm body is built this way, with a free tendon 114.4 mm long as a line ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)). A tendon line gives no stress inside the tendon and no spread of pressure where it wraps a bone, so it is not the answer for the biceps tendon above.

## A tendon with its own bricks

A tendon body of its own is a solid with its own mesh, fine enough to have several bricks across its thickness, with its fibres along its length and turning with its twist. It is joined to its neighbours in three ways.

- **To its muscle, by a tie** over the internal tendon and the junction where the fibres end: each point of the tendon's surface is held to the point of the muscle it lay against, the bonded law of [Stuck, sliding, or free to part](interface-laws.md).
- **To its bone, over its footprint**: the nodes over the measured patch are bonded to the bone, not one point. The grading of the enthesis is a further step.
- **To itself, between subtendons**: the distal biceps would be two subtendons, one from each head, with a sliding interface between them, run once tied and once free, as the Achilles models were.

A rod remains useful beside it, as a check. Add up the tendon body's stress over a section and the force and moment it gives at each station should be the rod's resultants, which the one-dimensional model also computes; beam theory's stress integrates back to those same resultants ([Rods](rods.md)). Where the two disagree in their resultants, one of them has an error. Where they agree in resultants and differ in stress, the body is showing what the rod cannot.

## A worked example

What would the free part of the distal biceps tendon cost as a body? Its section is about 6.0 by 3.0 mm and it is 63.0 mm long ([Walton et al. 2015, Table 1](../appendix/sources.md#walton2015)); its cross-section in young men is 23 mm² ([Smart et al. 2021](../appendix/sources.md#smart2021)).

| Quantity | Calculation | Result |
|---|---|---|
| Volume | $23 \times 63.0$ | 1,450 mm³ |
| Bricks across the section, 1 mm by 0.75 mm | $6 \times 4$ | 24 |
| Bricks along it, 2 mm long | $63 \div 2$, rounded up | 32 |
| Bricks | $24 \times 32$ | 768 |
| Nodes | $7 \times 5 \times 33$ | 1,155 |
| Unknowns, three for each node | $3 \times 1{,}155$ | 3,465 |
| A Cosserat rod of 32 segments, six unknowns at each of its 33 nodes | $6 \times 33$ | 198 |

The body costs about 17 times the rod. Four bricks through its thickness keep it clear of the locking of a single brick, as long as it is pulled more than it is bent; each brick is still 2.7 times as long as it is thick, and where the tendon bends round the radius that is a choice to test. Adding the internal tendon, a sheet about a millimetre thick, needs bricks a third of a millimetre thick or a membrane bonded into the muscle.

## Try it

The strip of [Rods](rods.md) is pulled over half of one end, the way a footprint pulls a tendon. Read it now as a tendon body beside its rod.

<kenoma-lab name="saint-venant-tendon"></kenoma-lab>

1. **The footprint.** At $E/G = 64$, look at the section 1 mm from the pulled end. The upper half, over the footprint, carries most of the load and the lower half little. A rod there would put the stress on a straight line through both halves.
2. **The resultants agree.** Beam theory's line in the plot is built from the bricks' own force and moment at each section, so the two curves carry the same force and the same moment everywhere along the strip. They differ only in how the stress is spread.
3. **How far a tendon must be a body.** Read the distance to within 5 % of beam theory at each ratio. A real tendon's $E/G$ is in the hundreds to tens of thousands; the slice here stops at 256 and already needs four and a half widths.

Two subtendons sliding beside each other, the other effect a rod cannot show, are in the laboratory of [Stuck, sliding, or free to part](interface-laws.md).

## Check against measurement

The supination and flexion results the distal biceps tendon would be judged by are measured. In 7 fresh arms loaded through the biceps with 40 N, releasing the bicipital aponeurosis lowered the biceps' lever arm in flexion to 72 % of its intact value and its lever arm in supination at its greatest from 17 to 8 mm ([Snoeck et al. 2021](../appendix/sources.md#snoeck2021)). Those lever arms depend on where on the tuberosity each part of the tendon ends and on the sheet that leaves it, which is why the tendon and the aponeurosis are wanted as bodies. The tissue arm, with no tendon body and no aponeurosis, cannot yet be compared with them.

## What this model leaves out

- **The tendon body itself.** Not built. The tissue arm's tendons are its internal tendons of lattice cubes and the tendon regions at each body's ends.
- **The graded enthesis.** A tendon bonded over its footprint is still a sharp join between tendon and bone.
- **What lies between the fascicles.** No friction or shear stiffness between a human tendon's subtendons has been measured; two bounding runs stand in for it.
- **Tendons that rub.** The bursa beside the distal biceps tendon and the fibrocartilage where tendons wrap bone are not modelled.

## Summary

- A tendon must be a body where its stress, its pressure on bone, its attachment over an area, its growth from a sheet or the sliding of its bundles matters: for the arm, the distal biceps and triceps tendons and the common origins of the forearm.
- The tissue arm gives four muscles internal tendons of lattice cubes: they set where the fibres end, and with them the brachialis's relaxed fibre angle matches the measured 9°, but they do not resolve the tendon's stress.
- A tendon body is tied to its muscle over the internal tendon, bonded to bone over its footprint, and may be split into subtendons that slide; unmeasured sliding is bracketed by a tied and a free run.
- The free distal biceps tendon as a body of 768 bricks has about 3,500 unknowns, 17 times a rod's; the rod's resultants remain the check on it.

**Next:** with sheets and tendons in place, how close is any of these answers to the truth? [How fine is fine enough?](../accuracy/convergence.md)
