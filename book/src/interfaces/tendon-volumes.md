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

The tissue arm already gives five of its muscles an internal tendon (both heads of the biceps, the brachialis, brachioradialis and the long radial extensor of the wrist), made of the same 8 mm cubes as the rest of the body. Its cubes are chosen in two steps.

1. **Which cubes.** The cubes of the belly whose centres lie within a measured distance of the insertion, measured along the body, and that lie in a chosen part of each cross-section. For the long head of the biceps that distance is 126.7 mm, the free and internal tendons together ([Walton et al. 2015](../appendix/sources.md#walton2015)), and the part is a band 12.0 mm wide through the middle of each cross-section, the measured width of the internal tendon; that it runs through the middle is a choice. For brachioradialis and the long radial extensor of the wrist the band follows measured tendon sizes ([Blaker et al. 2026](../appendix/sources.md#blaker2026)). For the brachialis the part is the outer layer of the belly on the side away from the humerus, 1.5 cubes deep: the layer [Bending a sheet](thin-bending.md) found far too stiff to bend. No cube that touches the origin is chosen, so every fibre has room between the two.
2. **Where the fibres go.** The fibre field of [A muscle from its surface](../tissue/bodies-from-surfaces.md) is solved again, with the value 0 on the origin and 1 on the insertion and on every node of the internal tendon. Its field lines now run from where the belly begins to the first tendon they meet: each fibre leaves the origin and ends on the internal tendon, shorter than the belly and at an angle to it, as in a pennate muscle.

Every tendon cube, inside the belly or in the tendon regions at the body's ends, now takes the stiffness measured in human tendon (*How stiff the tendon is*, below; round T27, 13 December 2026). Until then the internal tendon's cubes took the tendon law of the one-dimensional model along the muscle, its stress scaled by the force the tendon carries in each **station** (a slice of the body square to its length; the body has 60) over the tendon's cross-section there. That scaling is why the force at each station mattered to the solver, and it is still how each station's stress is reported.

**How much force the tendon carries along its length.** In a **pennate** muscle, one whose fibres run at an angle onto a tendon sheet (an **aponeurosis**), the fibres end on the sheet one after another. Near its free tip few fibres have ended on it, so it carries little; where it leaves the belly every fibre has ended, so it carries the muscle's whole force. Herzog's review puts it so: an aponeurosis "will always have a force that varies along its length", greatest towards its tendon ([Herzog 2019](../appendix/sources.md#herzog2019-series)). Its thickness follows the same gradient. It is thinnest at the free end and thickest where it joins its tendon in the cat's soleus ([Scott & Loeb 1995](../appendix/sources.md#scott-loeb-1995), abstract), and the human soleus's sheet runs from 366 µm at its free end to 763 µm at the Achilles tendon in one cadaver ([Oda et al. 2015](../appendix/sources.md#oda2015-aponeurosis)). The tissue arm finds the force from its own fibres (tissue round T26):

1. Each muscle cube carries a share of the force: its share of its station's cross-section of the fibres.
2. That share is carried along the fibre field to the place where its fibres end, on the internal tendon or on the tendon of insertion.
3. The tendon in a station carries every fibre that has ended nearer the origin, averaged over the station's thickness.

Every fibre ends somewhere: none of the force is lost in any of the five muscles. On the brachialis's internal tendon the force rises from 0.38 of the peak force in its first station to 0.84 in its last.

**Over what cross-section.** The tendon's whole cross-section in the station is used: the internal tendon and the tendon of insertion together where they meet, measured over the station's thickness. Each cube is cut into 64 small cubes, each counted in the station it lies in, so a cube that reaches across two stations counts in both. Until round T26 the stress was the muscle's whole peak force over only those internal-tendon cubes whose centres fall in the station. Where such a station held only a sliver of a cube, that cross-section was nearly zero, and one cube of the brachialis got a reference stress of 315 GPa. The old rule is kept as a setting (`InternalTendonForce::Whole`).

| Internal tendon, largest reference stress | Before (whole force) | After (force of the fibres that have ended) |
|---|---|---|
| Long head of biceps | 85.2 MPa | 5.8 MPa |
| Short head of biceps | 16.6 MPa | 3.8 MPa |
| Brachialis | 315,080 MPa | 8.5 MPa |
| Brachioradialis | 49.5 MPa | 10.9 MPa |
| Long radial extensor of the wrist | 11.6 MPa | 5.2 MPa |

The tendons of five human wrist muscles carry 2.3–4.1 MPa at their muscles' peak force and fail at 51.6–74 MPa ([Loren & Lieber 1995](../appendix/sources.md#loren1995)). The new stresses lie within a factor of three of the first, and every one is well below the second. The solver no longer pays for the sliver: in the curl's setup and first 12 steps the card's Newton iterations fell from 767 to 499 and its line-search trials from 3,453 to 1,050 ([Making the solver efficient](../solving/efficiency.md#why-the-searches-creep)). No floor on the cross-section and no cap on the stress is used.

**With exact fills** (lane F1, 14 December 2026; not the default, [A muscle from its surface](../tissue/bodies-from-surfaces.md#the-arms-bodies-exact-fractions)), a few cubes would change region, because each region is decided by a threshold on summed fills: the long head of biceps's internal tendon would have 9 cubes instead of 14, brachioradialis's 2 instead of 4, and the long radial extensor's 5 instead of 3. The largest stresses by station would be 5.0, 28.7, 13.1, 7.1 and 19.1 MPa in the order of the table. Two stations would be crossed by a single thin cube again: in the short head of biceps one cube filled 0.29 gives 4.4 mm² of tendon and 28.7 MPa, and in the long radial extensor 19.1 MPa. Both are above the measured stress at peak force and below the failure stress. Under the measured tendon law below these stresses are reported, not used: no cube's stiffness depends on them.

**How stiff the tendon is.** The law by force makes every station reach the line tendon's strain at its own peak force, so a station's stiffness rises and falls with the force it carries and its area. Under T26's force by station, stations where few fibres had ended became 3 to 4.5 times as compliant, and the curl held its weight with more activation than before. Real tendon has the stiffness of its material, whatever force it carries. Tissue round T27 built that law from measurement, `ToeLinearTendon`, on both back ends. It is the default since 13 December 2026, on the owner's decision; `TISSUE_TENDON_LAW=force` switches back to the law by force, and `measured-internal` gives the measured law to the internal tendons only.
- **Its shape.** Above slack length the tendon's stress first rises along an exponential **toe** while its crimped fibres straighten, then along a straight line of slope E, the material's modulus.
- **Its numbers.** They come from five fresh human wrist tendons tested at their own muscles' peak force ([Loren & Lieber 1995](../appendix/sources.md#loren1995)). E is 785.6 MPa, their mean (541–1021 MPa), measured. The toe ends at 2.6 % strain, at a stress of 4.5 MPa, derived: for each tendon, the toe's end and shape are the two numbers that put the law through its measured stress, strain and slope at peak force, and the defaults are the five tendons' means. The donors' sex was not reported, so the sexes cannot be weighted; no source found a difference between them. The in vivo distal biceps's modulus, 811 MPa in men and 935 MPa in women ([Smart 2022](../appendix/sources.md#smart2022-thesis)), and the Achilles tendon's, 816–822 MPa ([Wren et al. 2001](../appendix/sources.md#wren2001)), are of the same size.
- **The aponeurosis.** It takes the same law. The only human aponeurosis measured was embalmed and old ([Shan et al. 2019](../appendix/sources.md#shan2019)), and in the living leg the aponeurosis strains as its tendon does ([Muramatsu et al. 2001](../appendix/sources.md#muramatsu2001)).
- **What changes.** At 6.4 MPa the brachialis's internal tendon stretched 4.9 % under the old law and stretches 2.9 % under the new one. At the same stress, one station stretched 1.6 % and another 5 % under the old law; under the new law every tendon cube stretches alike.
- **Where the force by station still counts.** It now serves to report each station's stress against the measured 2.3–4.1 MPa at peak force, and the law by force behind its switch; under the default it sets no stiffness.

Held still at 90°, the bodies give Naito's 7.2 N·m at a brachialis activation of 0.39 to 0.40 under either law, against 0.36 ± 0.14 measured ([Many muscles, one joint](../muscle/load-sharing.md)). In samples of the curl's stretch, for the same activations, the measured law moves the bodies' moment by −2.8 % at 88° and +3.8 % at 103°. The curl recorded with it (13 December 2026) strays at most 1.53° from its path, where T26's strayed 3.34°, and holds 110° with brachialis at 0.592 where T26's held at 0.831; the controller's estimate of the bodies' shortfall at the end falls from −29.1 to −19.0 N·m ([The whole arm in three dimensions](../arm/whole-arm-3d.md)). The hold is at 110°, not Naito's 90°, and still above Naito's brachialis by 1.7 standard deviations.

**Fibre angles.** Checked against ultrasound of 8 people, the brachialis built this way has its fibres at 7.4° to its tendon when relaxed with the elbow nearly straight and 7.8° at a right angle, against a measured 9.0 ± 2.0° over all elbow angles ([Herbert & Gandevia 1995](../appendix/sources.md#herbert1995)): within the spread. Fully active at a right angle it reaches 9.6° under the measured law (9.5° under the law by force) against 24.7 ± 2.4°, far too little. Every rule gives these angles to within 0.1°. They were 9.2°, 9.5° and 11.1° when the internal tendons were first built (tissue round 10); the arm has changed since.

Internal tendons were also tried in the three heads of the triceps, as the two thin sheets inside that muscle ([Gray 1918, pp. 444–445](../appendix/sources.md#gray1918)), and left out: their atlas bodies are thin and broad, so the fibres from the bone reached the sheets in a few centimetres, and the relaxed heads pulled hundreds of newtons where their one-dimensional muscles pull tens.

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
- **The internal tendon's measured thickness.** No measurement of how the cross-section of a human biceps or brachialis internal tendon changes along its length was found (round T26). The tendon's force is derived from the model's fibres, and its cross-section is the lattice's. Where the sheet is thinner than a cube the stress is an average over the cube, not the stress in the sheet.
- **A measured elbow flexor tendon.** No human biceps, brachialis or brachioradialis tendon has been tested in vitro, and no fresh human aponeurosis. The measured law is the wrist tendons' (round T27).
  - In the living distal biceps, ultrasound finds 7.6 % strain at 25 % of maximum effort ([Smart 2022](../appendix/sources.md#smart2022-thesis)), about twice what the law gives at the same stress.
  - Those studies do not correct for the joint's own movement. In the patellar tendon, the bone's movement made up 45 % of the measured displacement until it was corrected for ([Hansen et al. 2006](../appendix/sources.md#hansen2006)).
  - The gap is recorded, not fitted.
- **The graded enthesis.** A tendon bonded over its footprint is still a sharp join between tendon and bone.
- **What lies between the fascicles.** No friction or shear stiffness between a human tendon's subtendons has been measured; two bounding runs stand in for it.
- **Tendons that rub.** The bursa beside the distal biceps tendon and the fibrocartilage where tendons wrap bone are not modelled.

## Summary

- A tendon must be a body where its stress, its pressure on bone, its attachment over an area, its growth from a sheet or the sliding of its bundles matters: for the arm, the distal biceps and triceps tendons and the common origins of the forearm.
- The tissue arm gives five muscles internal tendons of lattice cubes: they set where the fibres end, and with them the brachialis's relaxed fibre angle lies within the measured 9.0 ± 2.0°, but they do not resolve the stress inside the tendon.
- Each station of an internal tendon carries the force of the fibres that have ended on it nearer the origin, over the tendon's whole cross-section there (round T26): its stresses are 2–11 MPa, where the whole force over a sliver of a cube once gave 315 GPa.
- Every tendon cube takes the law measured in human tendon, the same stiffness whatever it carries: a modulus of 785.6 MPa beyond a toe ending at 2.6 % strain, from five wrist tendons (round T27). It runs on both back ends and is the default since 13 December 2026; the stiffness that followed each station's force over its area is kept behind `TISSUE_TENDON_LAW=force`.
- A tendon body is tied to its muscle over the internal tendon, bonded to bone over its footprint, and may be split into subtendons that slide; unmeasured sliding is bracketed by a tied and a free run.
- The free distal biceps tendon as a body of 768 bricks has about 3,500 unknowns, 17 times a rod's; the rod's resultants remain the check on it.

**Next:** with sheets and tendons in place, how close is any of these answers to the truth? [How fine is fine enough?](../accuracy/convergence.md)
