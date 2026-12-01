# Stage 4: the real elbow

**The question.** Take the hinge out of the arm and put in a joint held by cartilage and ligaments. Does the arm still work, and what can it report now that it could not before?

A stage puts the pieces of a part together and holds the result against measurement. Here the pieces are the six freedoms of [What holds a joint together](what-a-joint-is.md), the joint surfaces of [Joint surfaces](surfaces.md), the cartilage of [Cartilage in contact](contact.md), the bundles of [Ligaments between real bones](ligaments-3d.md) and the search of [Finding the pose where every force balances](balance.md). The assembled joint has to do two things at once: behave so like a hinge that nothing learned in the earlier stages is lost, and answer the three questions a hinge could not.

By the end you will be able to read the laxity, the ligament strains and the joint force of a simulated joint, and to say for each number whether it tests the model or was built into it.

## What was assembled

The arm is the arm of [Stage 3](../muscle/whole-arm-1d.md), with its bones, muscles and tendons unchanged. Only the elbow is different (`crates/biomech_arm/src/real_elbow.rs`).

- **Six freedoms.** The ulna has three slides and three turns on the humerus. One of the turns is the old bend, about the old hinge axis.
- **Two pairs of joint surfaces.** The trochlea, a profile of degree 6 turned about the fitted axis, bears on the notch of the ulna. (The seated elbow, an option, adds a lateral flank that varies with the angle about the axis; [Surfaces the model builds](surfaces.md).) The capitellum, a ball of radius 11.42 mm, bears on the dish of the radius. Each pair is separated by cartilage with a Young's modulus of 6 MPa and a Poisson's ratio of 0.4, 1.87 mm and 1.85 mm thick. The notch and the dish are built as mates of the humeral surfaces with gaps of 0.26 mm and 0.41 mm.
- **Five ligament bundles.** Three medial and two lateral, placed and given slack lengths as [the chapter on ligaments](ligaments-3d.md) described.

With the five new freedoms set to zero, the arm is exactly the arm of Stage 3: every muscle has the same length and the same moment arm at every elbow angle, and the hand is in the same place. Whatever is different in the results below comes from letting those five freedoms go.

## A worked example

The elbow is bent to 60° and a valgus torque of 2 N·m is applied to the forearm. No muscle acts and there is no gravity. The search of the last chapter finds the balance: the forearm has tipped 3.09° outward from where it rested, and the anterior band of the medial ligament is stretched to a strain of 11.75%. Three checks can be made by hand.

| Quantity | Calculation | Result |
|---|---|---|
| Movement of the wrist | $254\ \text{mm} \times 3.09 \times \pi \div 180$ | 13.7 mm |
| Tension of the anterior band | $21.35 \times 20.40 \times (0.1175 - 0.03)$ | 38.1 N |
| Torque of that tension about the capitellum | $38.1 \times 0.0477$ | 1.82 N·m |
| Share of the applied torque | $1.82 \div 2$ | 91% |
| Strain as a share of the failure strain | $11.75 \div 8.2$ | 143% |

The tension follows from the strain by the straight part of the ligament law. The distance of 47.7 mm between the band's origin and the centre of the capitellum is the one found in [the last chapter](balance.md). One band, pulling against the push of the radius on the capitellum, carries nine tenths of the torque; the bundle's posterior band, now taut at 2.1%, adds 1.8 N. And it does so at a strain well beyond the failure mark. With the bundle at its measured stiffness ([Ligaments as lines](ligaments-3d.md)), 2 N·m stretches it further than it has been measured to survive; until this round, at the stiffer 72.3 N/mm of two published models, the same torque took it to 8.45%, just short of the old mark of 8.7%. *Check against measurement* below says what that disagreement means.

## Try it

The lab shows the assembled joint. For each bend it finds the pose of balance under the chosen load and reports what the ligaments and the cartilage are doing there. The plots show the same quantities for every bend from 10° to 140°.

<kenoma-lab name="real-elbow"></kenoma-lab>

1. **Check the worked example.** The lab opens at 60° under a valgus torque of 2 N·m. The forearm has tipped 3.09° from rest. The anterior band reads 11.75%, the posterior band 2.08%, and the other three bundles are slack. The largest medial strain is 143% of the failure strain, and the lab says so. The radius pushes on the humerus with 47.7 N and the ulna with 17.1 N.
2. **Read the first plot.** The model's opening falls from 3.8° at 10° to 1.5° at 130°. The four markers are the openings measured in elbows from donors. The model is below them at 30° and 60°, close at 90° and above at 120°.
3. **Predict, then check.** Choose the varus torque. Which bundles will take over? The radial collateral ligament is stretched to 12.1% and the lateral ulnar collateral ligament to 3.6%; the forearm tips 3.68° inward, and the ulna now carries most of the push. The notice warns that the cartilage overlaps further than its pressure law is meant for (here a quarter of its thickness). Bend to 140°: the posterior bundle reaches 9.0%, turns orange, and the lab says that the model has left the range it is good for.
4. **Cut the anterior bundle.** Choose the valgus torque again, 60°, and "anterior bundle cut". The forearm tips 12.9°, and the notice reports both a bundle beyond its failure strain and cartilage overlapping further than its pressure law is meant for. At 30° it tips 29.6°. The first plot shows the intact joint beside the cut one.
5. **Let the forearm hang.** Choose "every ligament intact" and "forearm hanging relaxed", which acts under gravity. At 60° the joint surfaces carry 14.0 N; at 20° only 2.4 N. The joint is barely loaded and its pose is only loosely held.
6. **Push along the forearm.** Choose 134 N along the forearm. At 60° the radius carries 165.1 N and the ulna 14.8 N. The greatest pressure on the dish of the radius is 1.40 MPa, and 268 mm² of it is in contact. The forearm tips 2.9° towards valgus under the push, and the anterior band reads 10.3%: beyond its failure strain, and the lab says so.
7. **Hold a weight.** Choose "holding 2 kg in the hand". The muscles pull just hard enough to hold the bend. At 60° the joint surfaces carry 271 N, about fourteen times the weight in the hand. The third plot shows that force at every bend: it stays between 153 N and 292 N, the most at 40°. Press **Play** to bend the elbow further. At 140°, the last bend the lab shows, the posterior bundle reads 9.1%, beyond the pooled failure strain of 8.2%, and the lab warns (at 139° it reads 8.8%). Until this round the mark was 8.7% and the lab gave no warning here.

## Check against measurement

### Is it still a hinge?

The first chapter of this part quoted how far real elbows stray from a hinge: over one bend the line about which the forearm turns changes direction by up to 5.7° and shifts by up to 2.0 mm, in seven elbows from donors moved by hand ([Bottlang et al. 2000, Table 1](../appendix/sources.md#bottlang2000)). The model's elbow was bent from 10° to 140° in steps of 10° under three loads, settling at each step.

| Load | Whole bend: its axis, from the Stage 3 hinge axis | From step to step the axis wanders by | Slides reach | Tip and twist reach |
|---|---|---|---|---|
| Forearm hanging relaxed | 3.58° and 0.40 mm | 4.12° and 1.06 mm | 0.69 mm | 5.1° |
| 134 N along the forearm | 3.02° and 0.71 mm | 2.31° and 0.56 mm | 0.64 mm | 5.1° |
| Triceps 40 N, brachialis 20 N | 2.89° and 0.60 mm | 2.72° and 0.60 mm | 1.03 mm | 5.0° |

The axial load of 134 N is that of a study of how the forearm bones share load ([Markolf et al. 1998](../appendix/sources.md#markolf1998); only the abstract was read), and the two muscle tensions are those of a published model's test of passive bending ([Rahman et al. 2018](../appendix/sources.md#rahman2018mcl)). Under every load the wander of the model's axis is inside what was measured. The tip and the twist include the 2.67° between the axis of the joint surfaces and the Stage 3 hinge axis: the joint turns about its own axis, as it should.

One number is outside. With the forearm hanging relaxed, single steps of the bend turn about lines up to 6.7° from the Stage 3 hinge axis. The relaxed joint is barely loaded, and step 5 of the lab showed how little then holds it.

Most of the muscles notice almost nothing. A muscle's moment arm is the rate at which its path shortens as the joint turns ([Leverage](../muscle/moment-arms.md)). Eighteen of the arm's muscle paths cross the elbow. Their moment arms were taken along the real elbow's own settled path at every 20° from 20° to 120°. For thirteen of them the moment arm is within 2.0 mm of its value on the hinge at every one of those bends. Among them are the long and medial heads of triceps, which cross the back of the joint and stay within 1.7 mm.

The other five begin on or beside the medial epicondyle, the bump on the inner side of the elbow. Four bend the wrist and the fingers: flexor carpi radialis, palmaris longus, and the heads of flexor carpi ulnaris and flexor digitorum superficialis that begin on the humerus. The fifth is pronator teres, which joined them when own-mesh stage 4b moved its origin to the centre of its measured footprint, 9.4 mm above the epicondyle ([Frangiamore et al. 2018](../appendix/sources.md#frangiamore2018)). Up to 100° all five stay within 1.9 mm. At 120° their moment arms are 2.1 to 3.1 mm smaller on the real elbow than on the hinge, and the four wrist and finger muscles' are small to begin with: flexor carpi ulnaris has 9.4 mm on the hinge and 6.3 mm on the real elbow, and flexor digitorum superficialis has 3.8 mm and 1.1 mm. Pronator teres has 17.9 mm and 15.8 mm.

Where these five begin makes them the muscles most sensitive to the change of joint. Their origins lie 28 to 34 mm from the elbow's centre along the axis, further out than the origin of any other muscle that crosses the elbow. The axis of the joint surfaces and the Stage 3 hinge axis differ in direction by 2.67°. They pass within half a millimetre of each other in the middle of the joint and draw apart to either side, and at these origins they are 1.7 to 2.0 mm apart. Each of the five origins is 1.3 to 1.8 mm nearer to the axis of the joint surfaces than to the hinge axis. No wrapping surface holds the four wrist and finger muscles off the elbow, so their leverage follows the distance of the origin from the line the forearm turns about, and a millimetre or two is a large share of a moment arm of 4 to 10 mm. Pronator teres does wrap the humerus at the elbow, on a cylinder of 13.6 mm, and still loses 2.1 mm. For these five muscles the model's leverage at the elbow is uncertain by that much.

### Laxity, and what the comparison is worth

Eight elbows from donors, with skin and muscles in place, were loaded with a valgus torque of 2 N·m at four bends ([Liu et al. 2022, Table 2](../appendix/sources.md#liu2022mcl)). The model was loaded the same way, with the humerus fixed and no gravity.

| Bend | Model, valgus | Measured, valgus | Model, varus |
|---|---|---|---|
| 30° | 3.52° | 4.76 ± 1.86° | −3.82° |
| 60° | 3.09° | 3.70 ± 0.95° | −3.68° |
| 90° | 2.69° | 2.52 ± 0.80° | −3.33° |
| 120° | 1.99° | 1.17 ± 0.70° | −3.07° |

Every model value is within two standard deviations of the measured mean, and the model's opening falls with the bend as the measured one does. The mean over the four bends is 2.82°, where 28 elbows gave 3.6° ([Callaway et al. 1997](../appendix/sources.md#callaway1997); only the abstract was read). The model is on the tight side. One difference in the experiment may contribute: the measured forearms were held half-way between palm up and palm down, the model's is palm forward, and laxity is reported to be greatest half-way ([Safran et al. 2005](../appendix/sources.md#safran2005); abstract only).

This agreement is not a test of the model, and the reason has to be stated. The gap between the two cartilage surfaces of each pair is a number the atlas could not supply. The model was first built with no gap. It then opened 1.37° at 60°, a little over a third of the measured 3.70°. The gap was then set to the fit error of each humeral surface, 0.26 mm and 0.41 mm, and the opening became 2.45°. The gap was chosen after the first comparison had been seen. Since the anterior bundle was given its measured stiffness ([Ligaments as lines](ligaments-3d.md)), the same gaps give 3.09°; with no gap it is 1.99°, with 0.25 mm at both pairs 2.84° and with 0.5 mm 3.49° ([the lab of the last chapter](balance.md) shows all four). The comparison in the table is therefore a **calibration**: a setting of the model to match a measurement. A calibrated number shows that the model can be made to agree. It cannot show that the model is right. That needs a second measurement of laxity that the model has not been adjusted to.

One check is available that the gap did not decide: the joint's stiffness once its play has been taken up. At 90° the model opens 1.92°, 2.69°, 3.34° and 3.95° under 1, 2, 3 and 4 N·m. The first 2 N·m, which take up the joint's play and the toe of the ligament, give 0.74 N·m per degree. That soft slope is the laxity again, and it moves with the gap: from 1.29 N·m per degree with no gap to 0.65 with 0.5 mm. From 2 to 4 N·m the joint gives 1.59 N·m per degree (2.2 with the stiffer bundle before), and it gives the same, to within 0.03, for every one of the four gaps. In elbows from donors at 90° the first, soft part of the curve of valgus torque against rotation had a slope of 0.83 ± 0.38 and 0.81 ± 0.30 N·m per degree in two groups of eight ([Huffman et al. 2023, Table 1](../appendix/sources.md#huffman2023)), and elbows turned to and fro between 0° and 5° of valgus gave 2.29 ± 0.57 and 2.16 ± 0.88 N·m per degree in two groups of ten ([Roth et al. 2021, Table 1](../appendix/sources.md#roth2021)). The first slope is within one standard deviation of both groups. The second, which is the test, is within one of the second group (−0.65) but 1.23 standard deviations below the first, so the lab's test of it fails; with the bundle at 72.3 N/mm it passed. The one tie on a fixed pivot of [the earlier chapter on ligaments](../muscle/ligaments.md) gave 1.1 N·m per degree at best, and that chapter guessed the reason: a real elbow tips about its lateral contact, far from the medial ligament. The worked example above is that guess confirmed, with a lever of 47.7 mm.

### A cut ligament

| Bend | Model, intact | Model, anterior bundle cut | Further opening in the model | Further opening measured |
|---|---|---|---|---|
| 30° | 3.52° | 29.55° | 26.0° | 1.6° |
| 60° | 3.09° | 12.94° | 9.9° | 2.8° |
| 90° | 2.69° | 8.23° | 5.5° | 3.2° |
| 120° | 1.99° | 4.14° | 2.2° | 3.0° |

The measured values are from 28 elbows, as given in a review ([Labott et al. 2018, section on valgus instability](../appendix/sources.md#labott2018)); the abstract of the study itself prints only the value at 90° ([Callaway et al. 1997](../appendix/sources.md#callaway1997)). The same review quotes a second study that found 7.4° at 30°.

The model agrees that cutting the bundle opens the joint at every bend, and near 120° it is close in amount. With the elbow nearer straight it opens far too much: 26° where a few degrees were measured. With the whole medial ligament cut, or the whole lateral ligament under a varus torque, the model has no balance at all, where elbows from donors opened to about 20° ([Søjbjerg et al. 1987](../appendix/sources.md#sojbjerg1987); abstract only). The model's elbow has five lines of ligament and two cartilage contacts. A real elbow also has a capsule, the tendons and muscles that cross it, and bone that meets bone at the ends of its range. When a ligament is cut, those take over. In the model nothing does, and what the model then reports is its own lack.

The model also leans on the radius more than a real elbow does. Without the contact between radius and capitellum its intact opening is 9.2°, 7.4°, 6.1° and 5.2° at the four bends, about two and a half times as much. In elbows from donors, removing the head of the radius lowered the valgus stiffness by 30% ([Hotchkiss and Weiland 1987](../appendix/sources.md#hotchkiss1987); abstract only).

### Ligament strain

The strains of the five bundles were followed from 10° to 130° with the joint unloaded and under 2 N·m either way.

| Bundle | Unloaded | Valgus 2 N·m, largest | Varus 2 N·m, largest |
|---|---|---|---|
| Anterior band | 0 to 4.6% | 12.3% | 2.8% |
| Posterior band | slack below 120° | 4.6% | slack |
| Posterior bundle | slack below 110°, 4.2% at 130° | 5.6% | 7.3% |
| Radial collateral | up to 2.0% | slack | 12.1% |
| Lateral ulnar collateral | up to 1.4% | slack | 4.0% |

**The pattern.** The anterior band is stretched at every bend, the posterior band and the posterior bundle only in deep bending, and the radial collateral ligament changes little while unloaded: as reported ([Regan et al. 1991](../appendix/sources.md#regan1991); [Jackson et al. 2016](../appendix/sources.md#jackson2016); [Morrey and An 1985](../appendix/sources.md#morrey1985); abstracts only). The two posterior lines come taut later than the published model that supplied their arcs takes them to: at 120° and 110° where that model has 85° and 80° ([Terzini et al. 2017, Table I](../appendix/sources.md#terzini2017)). They also come taut later than in [the lab on bundles](ligaments-3d.md), where the forearm turned about a fixed line. A free ulna shifts by fractions of a millimetre towards whatever pulls it, and that is enough to let a bundle off.

**Against the failure strain: a failure.** The mark is now the pooled 8.2% of two series ([Ligaments as lines](ligaments-3d.md)). Under 2 N·m of valgus the anterior band reaches 12.3% with the elbow nearly straight, 150% of the mark, and stays above it from 10° to 130°; the test that asks for every medial bundle to stay below it fails. Until this round the band had the published 72.3 N/mm, reached 8.5% and passed, by 2%. For comparison, in sixteen elbows of donors aged 74 to 87, turned into valgus with the forearm's flexor muscles detached, the strain of the anterior bundle was 8.1 ± 5.7% and 6.4 ± 3.9% in two groups at 5 N·m ([Huffman et al. 2023, Results](../appendix/sources.md#huffman2023)). The model reaches at 2 N·m half as much again as was measured at 5 N·m. Two readings fit: the bundle is stiffer than the measured mean on this section (the section of the study that measured it was not printed, and its failure load and strain imply far more; see [Ligaments as lines](ligaments-3d.md)), or it carries load that in a real elbow is shared with tissues the model lacks. The opening itself is not too large: at 30° and 60° it is still below Liu's means. The project does not set the stiffness to make this pass; it reports the sensitivity instead. With the bundle at 17.9, 42.7, 67.6 and 72.3 N/mm (the measured mean less and plus one standard deviation, and the old value) the opening at 30° is 5.65°, 3.52°, 2.74° and 2.66°, and at 90° 4.04°, 2.69°, 2.31° and 2.27°.

**The end of the bend.** Beyond 130° the posterior bundle fails the check too. The arm's elbow bends to 144.6°. Under the varus torque the posterior bundle passes 8.2% at about 136° and reaches 10.0% at the end of the range. Under the valgus torque it passes the mark at about 140° and reaches 9.4%. Unloaded it reaches 8.3%, just beyond. With the muscles holding 2 kg in the hand it reads 8.6% at 140°, the last bend the lab shows, beyond the mark (short of the old 8.7%). No failure strain was read for the posterior bundle itself, and the mark is the anterior bundle's. The radial collateral ligament reaches 12.1% under the varus torque; no failure strain was read for any lateral ligament, so that number can only be reported.

### Cartilage

**Overlap.** The pressure law of [the contact chapter](contact.md) is for overlaps that are a small share of the layer's thickness, and the model is held to a quarter. Bending through the range, the deepest overlap is 6.6% of the thickness with the forearm hanging, 11.2% under 134 N along the forearm, 12.3% with the triceps and brachialis pulling, and 25.9% during the curl described below, past the quarter (where that comes from, and why the curl goes past it, is under *Why the curl presses past the quarter* below). Two cases in the lab pass the quarter: the cut ligament of step 4, and the varus torque of step 3, with 28.6% at 60°.

**Pressure and area.** Under 134 N along the forearm the radius carries 161 to 169 N between 30° and 90°. The greatest pressure on its dish is 1.37 to 1.42 MPa, and the area in contact is 268 to 275 mm². Loads of 50 to 200 N through the head of the radius in elbows from donors gave greatest pressures of 1.34 to 3.84 MPa over contact areas of 30 to 83 mm² ([Kim and Miller 2016](../appendix/sources.md#kimmiller2016); only the abstract was read). The model's pressure is just above the bottom of the measured range and its contact area is more than three times the largest measured. That is the mark of a constructed surface: the model's dish is a perfect mate of the capitellum and touches it everywhere at once, where a real dish touches over a part.

Between ulna and humerus, at 90° under 2 N·m of valgus, the model has a greatest pressure of 1.09 MPa over 35 mm². A pressure sensor in that joint, in elbows from donors turned 5° into valgus by 6 to 7 N·m, read 1.59 ± 1.11 and 1.54 ± 1.07 MPa over 68 ± 38 and 68 ± 29 mm² ([Roth et al. 2021, Table 1](../appendix/sources.md#roth2021)). The loads differ by a factor of three, so the comparison is loose; the numbers are of the same order.

**Who carries the load.** Under 134 N along the forearm, at 60°, the model's forearm settles 2.9° towards valgus and the radius carries 92% of what the two bones pass to the humerus. With the elbow straight, a review gives 57% through the radius and 43% through the ulna, from a study not read for this book ([de Haan et al. 2011](../appendix/sources.md#dehaan2011)). With the forearm tipped towards valgus the ulna's share fell to 12%, and tipped towards varus it rose to 93% ([Markolf et al. 1998](../appendix/sources.md#markolf1998); abstract only).

So the share is not a property of the joint alone. A forearm that is free to tip settles where its loads balance, and then statics decides the share by the **lever rule**: two supports under one load share it according to where the load's line falls between them. If the load's line crosses the joint at $x$, the ulna's contact is at $u$ and the radius's at $r$, all measured along one line across the joint, the radius takes the fraction $(x - u)/(r - u)$. Tipped towards valgus, the forearm moves the line towards the radius, and the radius's share rises. A share measured in one cadaver rig therefore belongs to that rig, and the model has to be put in a copy of the same rig before the two can be compared. That is the next section.

### The seated elbow in the rigs of cadaver studies

The seated elbow of [Surfaces the model builds](surfaces.md) is the option with the forearm bones moved onto the humerus as their cartilage would seat them. It has been put into the rigs of five cadaver studies. In it the forearm is not one rigid body: the radius rides on the ulna.

- **At the elbow** the head of the radius turns in a ring on the ulna.
- **At the wrist** the radius tilts on the **distal radio-ulnar joint** (DRUJ), the joint where a notch of the radius turns round the head of the ulna. The forearm's axis of turning passes through that joint, so a point of the radius moves in proportion to its distance from the wrist. The DRUJ is not a pin either: the radius can shift a few millimetres there, held by springs, across the joint at 17.7 N/mm, a value measured in cadaver forearms ([Lamas et al. 2023](../appendix/sources.md#lamas2023)), and more softly front to back.
- **Between the two bones** runs the **interosseous membrane**, the sheet of fibres that joins the radius to the ulna. It is built as tension-only rods along its central band, which runs from the radius down to the ulna ([Skahen et al. 1997](../appendix/sources.md#skahen1997), abstract). Fibres also run the other way: the **oblique cord**, a small band from the ulna near the coronoid down to the radius below its tuberosity, and two bundles in the membrane's lower part ([Noda et al. 2009](../appendix/sources.md#noda2009), abstract; [Carrillo et al. 2020](../appendix/sources.md#carrillo2020)).
- **At the wrist** the **TFCC** (triangular fibrocartilage complex), the disc and ligaments over the head of the ulna, passes part of the hand's load to the ulna. In the model that part is set, not computed.

A **pressure film** is a thin sensor laid between joint surfaces that records pressure above a threshold. The force it reports is the sum of pressure times area where it registered, so a film's share of the load can differ from the bones' own share, and the model reads its films the same way.

| Rig | Measured | Seated elbow |
|---|---|---|
| Bones potted together, 1,000 N along the forearm, 60° of pronation: share through the radius by film | 57.2 ± 18.2% in eight elbows ([Kahmann et al. 2023](../appendix/sources.md#kahmann2023)) | 63.2%; film area 341 mm² against 395 mm² (the area was read before the anterior capsule was added; awaiting re-measurement, 2026-11-28) |
| Loaded through the hand, 100 N, the forearm free: mean share through the radial head by film over twelve conditions | 57.8 ± 13.0% in eight arms ([Smithson et al. 2021](../appendix/sources.md#smithson2021)) | 69.3%, at the top of the measured spread |
| The same rig: area of the film between ulna and humerus | 77 ± 33 mm² | inside that spread in 10 of the 12 conditions |
| Forearm held in neutral alignment, 134 N through the hand: share reaching the proximal radius | 75 ± 2% in twelve forearms under 136 N ([Pfaeffle et al. 2005](../appendix/sources.md#pfaeffle2005), abstract) | 73.1%; the membrane carries 13.0% and the TFCC 7.6% |
| The forearm tipped towards varus, a 2 mm gap at the radial head: shares of the membrane and the lower ulna | 51.2% and 27.9% ([Shepard et al. 2001](../appendix/sources.md#shepard2001jbjs), abstract) | 46.2% and 20.6% |
| The forearm left free to tip towards valgus: share reaching the proximal radius | 88% ([Markolf et al. 1998](../appendix/sources.md#markolf1998), abstract) | 75.3%, a failure |
| Valgus at 90°, the slides free: secant stiffness to 5°, intact and with the anterior bundle released | 1.25 to 1.42 and 0.38 to 0.66 N·m per degree, the means of two groups ([Roth et al. 2021, Table 1](../appendix/sources.md#roth2021)) | 1.13, a failure (1.37 before the anterior bundle took its measured stiffness), and 0.68 just outside |
| Valgus at 90°, flexion held: slope intact and with the anterior bundle cut | 1.52 ± 0.51 and 1.26 N·m per degree in twelve elbows ([Solitro et al. 2021](../appendix/sources.md#solitro2021)) | 1.50 (1.81 before) and 1.00 |

Three lessons come out of the table. First, the forearm's own paths matter: with the forearm one rigid body, the hand-loaded rig sent only 34.9% through the radial head, and it is the radius riding on the ulna that brings the share up to what was measured. Second, the comparison has to be made rig by rig: the same model gives 63.2%, 69.3% and 73.1% in three rigs, because each rig holds the forearm differently. Third, a rig can mislead if it is not copied whole: in Solitro's rig the radius and the ulna were potted together, so the radius could not slide, and the model's copy holds it the same way.

**Counting a restraint once.** The ring that holds the head of the radius was first given the stiffness of the whole joint measured in cadavers: 40 N on the head moved it 1.5 mm forward, 0.7 mm sideways and 1.6 mm back ([Biewener et al. 2019](../appendix/sources.md#biewener2019)). But those specimens kept the membrane and the oblique fibres, and the model builds those as well. A structure measured as part of a whole must not be counted again when it is built on its own. The ring is therefore fitted to the same travels with the fibres in place, and comes out at 25.6, 24.0 and 55.6 N/mm forward, back and sideways. Its agreement with Biewener's travels is then a calibration, not a test.

**A fit can be flat.** The centre of the radial head stands 1.12 mm off the forearm's axis of turning, straight lateral of it at 25° of supination. Both numbers were fitted to all the rigs at once, each reading weighted by the spread measured in it. Moving the pose by 18° either way changes the weighted misfit by less than one unit, so the rigs fix that pose only to about ±18°, and a best value alone would claim more than the data can say.

**Cartilage at the wrist end.** The distal radio-ulnar joint has cartilage of its own in the seated elbow. The head of the ulna, a seat of radius 7.7 mm, bears on the radius's notch through 0.64 mm of cartilage on each side, with the elbow's cartilage law.

A joint space read from CT is not the space the cartilage fills. A scan blurs a thin gap, and its bones' surfaces stand a little proud of where the bone ends. On the CT of nine donated elbows ([MULTIS](../appendix/sources.md#multis-simtk)) the space between humerus and ulna reads 0.4 to 0.9 mm short of the cartilage in it. So the 0.12 to 0.28 mm read between radius and ulna in the scanned wrists cannot hold the joint's 1.28 mm of cartilage, and the model does not seat the joint to it.

Seated against its cartilage instead, the atlas's bones would need the forearm's axis of turning moved to the palm side of the head of the ulna, where every measurement puts it on the back. So the axis stays where the head's measured glide puts it, and a clearance between the cartilage surfaces stands for the mismatch of the bones' shapes. As the forearm turns from palm up to palm down, the head of the ulna glides 2.52 mm towards the back of the hand in its notch, against 3.9 ± 1.5 mm measured ([Matsuki et al. 2010](../appendix/sources.md#matsuki2010), abstract).

**Bone at the straight elbow.** At the other end of the ulna, the tip of the olecranon first carries force at 3.6° beyond straight, now that the seated elbow has the front of its capsule. Healthy elbows go 3.85 ± 4.85° beyond straight when pushed ([CDC normal joint range of motion](../appendix/sources.md#cdc-normal-rom)).

Bone stops a joint only together with soft tissue, and the seated elbow is still pushed beyond straight far too easily. Ten relaxed men needed 3.7, 7.1 and 12.2 N·m to take the elbow 5, 10 and 15° beyond straight ([Chen 1986](../appendix/sources.md#chen1986)); the model's bones, capsule and ligaments give 0.00, 0.12 and 0.76 N·m. What is missing is the passive pull of the stretched muscles.

Since passive round M1 (28 November 2026) that pull is in the seated elbow's balance by default, on a passive curve measured on a whole human muscle. The model then needs 0.73, 1.03 and 2.24 N·m for the same three angles. Weightless and relaxed, its elbow rests at 57.3° of bend, against 73 ± 10° in living elbows ([Wiegner and Watts 1986](../appendix/sources.md#wiegner1986)), and about that rest it is 0.515 N·m per radian stiff, against 1.06 ± 0.34 pooled over two studies. All three checks pass, but each is low by 1.0 to 1.6 standard deviations, and the pass depends on one cadaver measurement of the triceps ([Why a relaxed elbow resists](passive-elbow.md)). The cadaver rigs above keep the muscles slack, as their stripped specimens were.

The seated elbow fails in one rig: left free to tip towards valgus, its forearm sends 75.3% of the load through the radius, where 88% was measured. In the hand-loaded rig its share sits at the top of the measured spread. The membrane hands back to the ulna less than in a cadaver, and the radial head starts fully seated, where a cadaver's may start a millimetre or two short.

### The joint force in a curl

The arm is given a task on which it can be compared with the hinged arm of Stage 3: it holds a 2 kg weight with the elbow at 20°, gripped in the closed fingers and held there by friction ([Holding a weight with the fingers](../arm/grasp.md)), curls it to 110° in one second and holds it there for half a second. The muscles are driven to follow the same smooth path on both arms, and on the real elbow the five loose freedoms move in time with everything else.

| | Hinged arm | Real elbow |
|---|---|---|
| Largest departure from the wanted bend | 0.023° | 0.019° |
| Bend at the end | 110.00° | 110.00° |
| Work done by the muscle fibres | 10.848 J | 10.904 J |
| Time steps taken | 881 | 1,959 |

The curl succeeds as it did on the hinge. The fibres do under 1% more work. The slides stay within 1.14 mm and the tip and twist within 2.4°. But the deepest overlap of the cartilage is 25.9% of its thickness (26.2% from own-mesh stage 4b to elbow round E2), past the quarter beyond which the contact's simple pressure law, which ignores how the layers spread, is no longer good. That limit was chosen for the law, not measured, and it is not moved: since own-mesh stage 4b (below) the test `the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` fails on it. The real elbow needs more than twice as many time steps, because cartilage is a very stiff spring ([Stiff equations and implicit steps](../solving/stiff-steps.md)).

What the hinge could not report is this: the force of the forearm on the humerus through the two cartilage contacts peaks at 434 N, at 37° of bend, early in the lift. Of that, 411 N passes between ulna and humerus and 41 N between radius and humerus; the two do not point the same way, so they add to less than their sum. Holding at 110° at the end, the force is 168 N (169 N before elbow round E2). The weight in the hand is $2 \times 9.81 = 19.6$ N. The joint carries 22.1 times that at the peak and 8.6 times that while holding.

The peak rose with own-mesh stage 4b, from 412 N (hand round H2s's model). Taking stage 4b's moved muscles back one group at a time (joint round J21) shows where the rise comes from: with the biceps back on its old insertion the peak is 411 N, so nearly all of it is the biceps, whose measured insertion has less leverage early in the lift (18.3 against 23.5 mm at 20°), so the bending muscles must pull harder there. The forearm extensors, which now straighten the elbow from their measured origins, and pronator teres each add a third of a point of overlap and a few newtons; the triceps almost nothing.

These forces fell with passive round M1: 472 N at the peak and 262 N holding before it. On the softer measured curve the relaxed muscles on the far side of the joint pull far less, so the flexors need less force to overcome them, and the joint carries less.

The lab's last load fixes the weight to the hand and holds it still. Held at 110°, the joint carries 167 N, about the force at the end of the curl. At 60° it carries 271 N and at 25° 248 N; over the lab's bends it stays between 152 N, at 130°, and 293 N, at 40° (168, 153 and 292 N before elbow round E2): seven to fifteen times the weight (259 and 234 N, and 144 to 273 N, before own-mesh stage 4b). Before passive round M1 the same readings were 261, 323 and 317 N, and 247 to 364 N; on the softer passive curve the stretched muscles pull less, and the largest fall is near the straight elbow, where the force was greatest before and is now 154 N at 10°.

No measurement of the force inside a living elbow was read for this book. Other models give forces of the same size. A model used to test artificial elbows gives 450 N for bending and straightening with a 2.3 kg weight in the hand, 20 times the weight, according to a review ([Meijering et al. 2023](../appendix/sources.md#meijering2023), which notes that the studies it gathers do not say between which bones the force acts; the abstract of the study itself, [King et al. 2019](../appendix/sources.md#king2019), confirms the task and prints no force). A second gives a peak of 1,511 N between ulna and humerus for a 100 N weight, 15 times the weight, near 10° of bend ([Varadarajan and Kincaid 2019, Table 1](../appendix/sources.md#varadarajan2019)). The muscles that bend the elbow pull hard at short levers to hold a small weight at a long one, and the joint carries the difference.

No elbow has been fitted with an implant that measures its force (the instrumented implants of the OrthoLoad project are in hips, knees, shoulders and the spine), so a model is the only comparison, and the model's 22 times sits beside the 20 times of the first. The second is lower, but it holds the weight still where the curl accelerates it.

### Why the curl presses past the quarter

Joint round J21 printed a map of the overlap over the trochlear notch at the curl's deepest moment, at 45° of bend.

- **Where.** The overlap is deepest at the notch's edge nearest the body's midline (its medial edge), in the front half of the notch that the coronoid process carries: 0.49 mm, 26.2% of the 1.87 mm of cartilage (on the model before elbow round E2; 25.9% since). The middle of the groove bears little.
- **What presses it there.** With the weight welded to the hand, so that no finger muscle holds it, the same curl reaches 19.6% with 379 N on the ulna. In the grasp the finger flexors hold the handle, and one of them, flexor digitorum superficialis, starts on the humerus's medial epicondyle and crosses the elbow there. The force on the ulna tilts from 3.1° to 4.8° out of the plane of bending, towards the middle of the body, and presses the ulna onto the inner wall of the trochlear groove. The overlap rises to 26.2% while the force on the ulna rises only to 411 N. Stage 4b's biceps then adds about a point and a third (above).
- **The quarter is a pressure.** Under the large-strain law the share of the thickness at a point depends only on the pressure there, $d/h = 1 - e^{-p/S}$. With $S = 12.86$ MPa, a quarter is a pressure of 3.70 MPa. The curl's highest pressure is 3.91 MPa. A thinner or thicker layer barely moves it: with 1.65 mm of cartilage (the measured layers where the overlap is deepest, the thin medial edge of the coronoid part and the trochlea under it, [Miyamura et al. 2019](../appendix/sources.md#miyamura2019); a derived figure) the overlap is 27.2%, and with 2.2 mm (a generous young adult's) 25.0%.
- **Is the pressure too high?** No. In eight elbows from donors loaded with 1,000 N along the forearm, a pressure film read 10.1 ± 3.3 MPa at its highest point ([Kahmann et al. 2023](../appendix/sources.md#kahmann2023)), and scaled in proportion to the load (a derived figure, most of that peak was on the radius) 411 N would give about 4 MPa. So a healthy load takes the law past its quarter.
- **Is the quarter measured?** No. It was chosen when the elbow had the straight-line law, and kept when the law became the large-strain one. Measured cartilage goes further: living knee cartilage is pressed by 7 to 23% of its thickness within one step of walking, less than a second ([Liu et al. 2010](../appendix/sources.md#liu2010gait)). Cartilage pressed at 5% of its thickness a second, from the knees of twelve dogs (their sex is not given), stiffens about ten-fold between 10% and 30% of its thickness ([Li et al. 2021, Table 1](../appendix/sources.md#li2021cartilage)), where this law stiffens only 1.3-fold. A law shaped like that would hold the curl shallower. Human knee cartilage pressed at 20% of its thickness a second stiffens 6.4-fold over the same range ([Robinson et al. 2016](../appendix/sources.md#robinson2016cartilage)), and calves' and dogs' agree. The next section builds a law with that shape and tries it.

### A law that stiffens as cartilage does

Joint round J22 built the law research lane R51a proposed and ran the elbow on it. It is not yet the elbow's default.

- **The law.** $p = A\,(e^{Bx} - 1)$, with $x = d/h$ the overlap's share of the thickness. Its stiffness grows by $e^{B\,\Delta x}$ over a step $\Delta x$. $B = 9.0$ is fitted to the human knee curve over 0 to 30% (a derived figure, from Robinson's fitted constants; donors of both sexes, 1 man and 2 women among the cadavers and 4 men and 6 women among the patients, not given plug by plug). $A = S/B = 1.43$ MPa keeps the slope at zero overlap at Kahmann's $S = 12.86$ MPa, so the joint is as stiff as before under small loads. At 10, 20 and 30% of the thickness the pressure is 2.09, 7.21 and 19.83 MPa, against 1.36, 2.87 and 4.59 MPa for the large-strain law.
- **Its limit is measured.** The law is meant for the range over which its shape was measured, 30% of the thickness (19.8 MPa). The quarter of the large-strain law stays with that law.
- **The curl passes.** On the new law the deepest overlap is 17.9% of the thickness, at 5.75 MPa, inside its limit (20.3% with $B = 6$, 16.1% with $B = 12$). The peak force is 435 N, as before; the ulna takes 423 N of it and the radius 20 N.
- **But the seated elbow's rigs get worse.** In Kahmann's potted rig the radius's share at 1,000 N rises from 67.0%, inside the measured 57.2 ± 18.2%, to 93.2%, outside it ([Kahmann et al. 2023](../appendix/sources.md#kahmann2023)); in Markolf's rig tipped towards varus, the radius's share falls from 15.3% to 0.6%, below the measured 7 to 27% ([Markolf et al. 1998](../appendix/sources.md#markolf1998)). Making the law softer overall (a smaller $A$) does not bring the rig back: the joint's stiffness between 400 and 1,000 N rises 110% with the new law and still 83% with $A$ seven times smaller.
- **Joint round J23 asked why, and found the radial head's dish wrong.**
  - **The small patch was not like for like.** The 17 to 32 mm² under 100 N came from a test that holds the forearm turned palm-forward, the atlas's pose. In the rig Smithson used, turned up to 45° either way, the same head bore 91 mm² on average against the measured 76 ± 27 mm² ([Smithson et al. 2021](../appendix/sources.md#smithson2021)). In Kahmann's rig its whole dish bore by 1,000 N, at a peak of 12.35 MPa, about one standard deviation above the film's 10.1 ± 3.3 MPa.
  - **The dish's curvature had no source.** It was a ball of 12.3 mm radius, taken from an MRI study that compared the radial head's curvature with the capitellum's ([Griswold et al. 2023](../appendix/sources.md#griswold2023)). Read in full, that 12.3 mm is the curvature of the head's rounded outer rim, where it turns in the ring of the ulna, not of the hollow on top.
  - **The hollow's own measurements give 20.6 mm.** It is 2.03 mm deep at its cartilage ([Luenam et al. 2021](../appendix/sources.md#luenam2021); 4 men and 3 women) and 17.1 to 18.6 mm across ([Farr et al. 2023](../appendix/sources.md#farr2023); 4 women and 7 men; neither study gives values by sex). A ball cap that deep and that wide has a radius of 20.6 mm (a derived figure); the same study measured 21.1 and 18.7 mm directly.
  - **What the old dish did.** It was only 13.45 mm across and almost the capitellum's own size, so it fitted the capitellum only in the forearm turn it was aimed in. In every other turn its rim pressed into the capitellum.
  - **What the new dish does.** It is 17.7 mm across, and now bears 2° to 16° from its middle in every turn. It is the seated elbow's dish from this round.
- **Every rig now checks its law's limit.** Kahmann's, Markolf's and Roth's rigs count a reading only while every contact stays within its law's limit.
  - **Kahmann's 67.0% did not count.** It was read with the radial head pressed through 61.7% of its thickness against the large-strain law's quarter. It now fails.
  - **The large-strain law cannot pass that rig.** Under it, Kahmann's own measured 10.1 MPa is 54% of the thickness. Under the stiffening law it is 23%, inside that law's 30%.
- **On the corrected dish the new law still waits.** One measured check gets worse with it: the area the ulna bears in Smithson's rig, straight and turned 45° palm-down, falls from 47.0 to 40.7 mm², below the measured band of 44 to 110 mm². The rule is to adopt the law only if no measured check gets worse, so the large-strain law with its quarter stays the default, and the curl's test still fails on the quarter.
- **What still keeps Kahmann's rig out of range.** In that rig, turned 60° palm-down, the radial head already touches when unloaded, while the ulna stands clear. With the stiffening law the radius then takes all 1,000 N, at 45.7 MPa. Turned thumb-up the reverse holds. The radial head's height against the ulna changes as the forearm turns. A measured offset agrees that the radius sits wrongly through the turn: its neck axis is about 2 mm too far forward when the forearm is turned palm-down ([Geyer et al. 2025](../appendix/sources.md#geyer2025)). That seat is the next question.

### The energy account

[Energy and work](../rigid/energy.md) set the test that every stage must pass: the energy the model gains must equal the work put in less the energy turned to heat. The real elbow adds two stores and one loss to the account. Cartilage and ligaments store energy when squeezed and stretched, and the resistance to speed that each has, described in the two chapters on them, turns a little energy into heat.

| Over the curl | Energy |
|---|---|
| Work done by the muscle fibres | 10.901 J |
| Lost to the damping of the bend | −0.705 J |
| Turned to heat in ligaments and cartilage | −0.004 J |
| Left over | 10.191 J |
| Gained by the model, counted from its state at the end | 10.191 J |

The last two lines are computed separately and agree to better than a thousandth of a joule. At the end of the curl, 2.1 mJ is stored in the ligaments and 15.9 mJ in the cartilage, with a little more in the handle the fingers squeeze. Those are small beside 10 J, and the account would not close without them. With the resistance to speed switched off, a body held by ligaments and cartilage alone passes energy to and fro between its stores and loses none.

## What this model leaves out

Every shortcoming met in this part is gathered here.

- **The atlas has no cartilage and no ligaments.** The cartilage is a layer of one published mean thickness on each surface. The ligaments are lines placed from published measurements of other people's elbows.
- **The joint surfaces of the ulna and radius are constructed.** The forearm bones of the atlas are not seated on its humerus: the notch of its ulna stands 3.96 mm, and the head of its radius 7.95 mm, from the bone of the humerus, where published cartilage would fill 1.87 mm and 1.85 mm. The model keeps the atlas pose and builds the notch and the dish as mates of the fitted humeral surfaces. Its contact is therefore more even, and wider, than a real joint's.
- **The gap between the surfaces was chosen with the measured laxity in view.** The agreement of the intact valgus laxity with measurement is a calibration and not a test.
- **The anterior band is strained past the pooled failure strain** under 2 N·m of valgus at every bend from 10° to 130° (12.3% at most), with the bundle at its measured stiffness. **The posterior bundle is strained past it** in the last degrees of the bend: from about 136° under a varus torque of 2 N·m, reaching 10.0% at 144.6°. It is one line where the anatomy has a fan, its slack length rests on a reported arc, and nothing else in the model shares its load there.
- **The atlas elbow has no capsule and no bony end stop.** In the atlas elbow, which this chapter's lab builds, cutting the anterior bundle opens the joint by up to 26° where a few degrees were measured, and cutting a whole collateral ligament leaves no balance at all. The seated elbow has two of the missing parts: the olecranon meets its fossa as a bony stop, and the front of the capsule is built as three lines whose stiffness is borrowed from the shoulder's capsule, because no stiffness for the elbow's own capsule was found. [Why a relaxed elbow resists](passive-elbow.md) describes both. The rest of the capsule is not built in either elbow. The tissue arm, which comes later, wraps its elbow in a capsule of bricks with two families of fibres, described in [Fabrics: two families of fibres](../interfaces/fabrics.md).
- **Several ligament values were not read at their source.** The anterior bundle's stiffness is derived from a tissue modulus measured in place, through a section that study did not print. The other stiffnesses are those of two published models, which name a study of which only the abstract was read. The arcs that set the slack lengths are the targets of one of those models. The failure strain pools a figure read in a review with one read in a thesis's abstract. The lateral attachments, and the further opening after a cut, rest on abstracts and on a review. The stiffness of the cartilage is the value with which one study's models matched the stiffness of eight elbows from donors pressed along the forearm; it was not measured in the cartilage itself.
- **Each bundle is one line.** The lateral ulnar collateral ligament keeps its length through the bend, where it is reported to tighten. In the atlas elbow the ring that holds the head of the radius is an ideal pivot and the forearm is one rigid body; the seated elbow has the ring, the radius riding on the ulna and the membrane, as described above.
- **The forearm's turning is held** in the palm-forward position of the atlas.
- **Cartilage has no memory.** It does not creep under a load that is held, and its two layers have one thickness and one stiffness each.
- **Muscles do not respond to the joint.** They follow a wanted bend or pull with fixed tensions. In life they also steady a joint that a ligament has stopped holding.
- **One man.** The model is of the one constructed adult of the atlas. [What the model leaves out](../arm/limits.md) takes these up for the whole arm.

## Summary

- The real elbow replaces the hinge by six freedoms, two cartilage contacts and five ligament bundles. With the five new freedoms at zero it is the arm of Stage 3.
- It is still very nearly a hinge. Its turning axis wanders by 2.3° to 4.1° and 0.6 to 1.1 mm through a bend, inside the 5.7° and 2.0 mm measured. Of the eighteen muscle paths that cross it, thirteen keep their moment arms to within 2.0 mm. Five forearm muscles that begin far out on the inner side of the elbow lose up to 3.1 mm at 120°.
- Under 2 N·m of valgus it opens 3.5° to 2.0° from 30° to 120°, within two standard deviations of measurement at each bend. The gap between its surfaces was chosen to bring this about, so it is a calibration. Its stiffness beyond 2 N·m, 1.6 N·m per degree, does not depend on that choice; it lies within one of the two measured spreads and 1.2 standard deviations below the other.
- With the anterior bundle at its measured stiffness, its ligaments are strained past the pooled failure strain under 2 N·m of valgus and at the end of the bend, and a cut ligament opens the atlas elbow far more than was measured: it has no capsule and no bony stop. The seated elbow has the olecranon's stop and the front of its capsule.
- Curling 2 kg loads the joint with up to 434 N, about twenty-two times the weight in the hand, and the energy account closes with the energy of ligaments and cartilage included. The cartilage then overlaps by 25.9% of its thickness, past the quarter its contact law is held to: the grasp's finger flexors press the ulna onto the medial wall of the groove, the quarter is a pressure of 3.70 MPa under the law, and measured elbows reach higher pressures. The quarter was chosen, not measured, and is not moved. A law that stiffens as measured cartilage does holds the curl to 17.9%, inside its measured 30% limit, but it is not yet the default. The seated radial head's dish was rebuilt from its own measured depth and width (a ball of 20.6 mm in place of a misread 12.3 mm), and every rig now counts a reading only within its law's limit; on the corrected dish the new law makes one measured area worse, and in Kahmann's potted rig the radial head, touching first when the forearm is turned palm-down, still takes the whole load.

**Next:** [The forearm turns](forearm-rotation.md) follows the radius round the ulna, and how each part of the seated elbow's forearm was chosen.
