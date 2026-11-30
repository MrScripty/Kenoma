# Ligaments between real bones

**The question.** On the bones of a real elbow, where does each ligament attach, and does bending the elbow tighten it or let it go slack?

[Ligaments: passive ties](../muscle/ligaments.md) gave the law that turns a ligament's length into a tension, and found that a millimetre of length decides almost everything. On a hinge with made-up attachments that length was easy. On real bones it comes from where the two ends are fastened and from how the joint moves, and neither is known to a millimetre. A simulator needs both to say which ligament holds the joint at which angle.

By the end you will be able to place a ligament bundle on two bones, predict from the place of its origin whether bending tightens it, and judge its strain against the strain at which a ligament has been seen to fail.

## Bundles and bands

A collateral ligament is a sheet or a fan of fibres. Fibres at the front of the sheet and fibres at the back are fastened at different places, so they change length differently as the joint moves. The simulator stands for a sheet by a few lines. Each line is a **bundle**: a group of fibres treated as one straight tie with one length and one tension. Where anatomists divide a bundle into a front part and a back part, each part is a **band**. The patch of bone that a bundle is fastened to is its **attachment**. As for a muscle, the attachment nearer the trunk is the origin and the other is the insertion.

The elbow of this book has five lines.

| Side | Line | From | To |
|---|---|---|---|
| Medial | anterior band of the anterior bundle | medial epicondyle of the humerus | ulna |
| Medial | posterior band of the anterior bundle | medial epicondyle | ulna |
| Medial | posterior bundle | medial epicondyle, further back | ulna, further back |
| Lateral | radial collateral ligament | lateral side of the humerus | the ring round the head of the radius |
| Lateral | lateral ulnar collateral ligament | lateral side of the humerus | ulna, passing round the head of the radius |

The anterior bundle is drawn as two bands because its front and back fibres are reported to tighten in turn: the front ones as the elbow straightens, the back ones as it bends ([Callaway et al. 1997](../appendix/sources.md#callaway1997); only the abstract was read). Each line follows the law of the earlier chapter: no tension below its slack length, a toe, then a straight part.

## What decides whether bending tightens a ligament

A bundle's length is the distance between its two attachments. One attachment is on the humerus and stays put. The other is on the forearm and swings round the bending axis as the elbow bends. Everything follows from where the origin lies relative to that axis.

Look along the axis, so that it appears as a point. Let the origin be a distance $e$ from the axis and the insertion a distance $b$ from it, and let $\varphi$ be the angle at the axis between them. The origin, the insertion and the axis form a triangle with two sides $e$ and $b$ and the angle $\varphi$ between them. The third side is the bundle, and the law of cosines of [the chapter on leverage](../muscle/moment-arms.md) gives its length:

$$ L^2 = e^2 + b^2 - 2\,e\,b\cos\varphi $$

Bending the elbow changes $\varphi$ and nothing else.

**An origin on the axis.** If $e = 0$, the formula gives $L = b$ whatever the angle. The insertion moves on a circle about the origin and the bundle neither lengthens nor shortens. Such a bundle is **isometric**: its length does not change as the joint moves. It is never slackened by bending and never tightened by it.

**An origin off the axis.** Then $L$ changes with $\varphi$. Its rate of change is found as in the chapter on leverage: the derivative of $L^2$ is $2L$ times the derivative of $L$, and the derivative of $-\cos\varphi$ is $\sin\varphi$, so

$$ \frac{dL}{d\varphi} = \frac{e\,b\sin\varphi}{L} $$

The same chapter showed that $e\,b\sin\varphi / L$ is the distance at which the line of the bundle passes the axis: its lever. In words: **a bundle lengthens, for each radian the joint turns, by the distance at which its line passes the bending axis.** A bundle whose line passes 1 mm from the axis lengthens by 1 mm for each radian, which is 0.017 mm for each degree.

That sounds like nothing. Over 90° it is 1.6 mm, and for a bundle 20 mm long 1.6 mm is a strain of 8%, about the strain at which a ligament fails. A bundle that is to stay taut through the whole bend without tearing must pass within about a millimetre of the bending axis all the way. This is why the places of the attachments matter so much, and why they are so hard to get right.

## Where the bundles attach

The atlas behind the arm model has bones and no ligaments. Each attachment is placed on the atlas bones from published measurements. How that was done differs from bundle to bundle, and the differences decide how far each one can be trusted.

**The anterior bundle.** Its origin was measured in two series of ten elbows from donors: the middle of the attachment lies on the front of the underside of the medial epicondyle, the bump on the inner side of the elbow, 11.7 ± 1.4 mm from the tip of the bump in one ([Camp et al. 2018, Results](../appendix/sources.md#camp2018)) and 12.9 mm (95 % confidence interval 11.4 to 14.5 mm) in the other, ten men's elbows ([Frangiamore et al. 2018, Table 3](../appendix/sources.md#frangiamore2018)). **Pooled** (each study weighted by its number of elbows, with the spread between the studies kept in the standard deviation), they give 12.3 ± 1.9 mm. Its insertion begins on a small bump on the medial side of the ulna just below the notch, the **sublime tubercle**. The same study measured the distance between the two at four angles: 20.3, 21.3, 22.3 and 22.6 mm at 0°, 30°, 60° and 90° ([Camp et al. 2018, Table 3](../appendix/sources.md#camp2018)).

A distance from one landmark fixes a ring on the bone, not a point. The model builder takes every point of the atlas humerus that lies on the underside of the epicondyle within one standard deviation of 12.3 mm from its tip, and the most medial point of the ulna's upper end as the tubercle. For each candidate origin it turns the forearm about the axis of the joint surfaces to the four measured angles and compares the four distances with the measured ones. It keeps the candidate that matches best. That origin reproduces the measured distances to 0.17 mm root-mean-square. It lies 11.2 mm from the tip of the epicondyle: 9.9 mm below it and 4.2 mm to its lateral side. (With Camp's 11.7 ± 1.4 mm alone the builder chose the same point.) The second study puts the middle of the origin 8.5 mm below the epicondyle and 7.8 mm to its lateral side ([Frangiamore et al. 2018, Table 3](../appendix/sources.md#frangiamore2018)). The two differ by 1.4 mm and 3.6 mm in those two directions. The lateral difference is two of that study's standard deviations, the one attachment of the medial side that far out; the study measured in its own frame of the humerus, so the model reports it and does not move the origin to it.

**Its two bands.** The origin is not a point. Three studies measured its area by tracing it with a digitising pen: 32.3 ± 6.8 mm² in ten elbows ([Camp et al. 2018, Table 1](../appendix/sources.md#camp2018)), 24.8 ± 8.5 mm² in 44 ([Ikezu et al. 2020, Table 3](../appendix/sources.md#ikezu2020)) and 17.0 mm² in ten men's elbows ([Frangiamore et al. 2018, Table 2](../appendix/sources.md#frangiamore2018)). The model uses their pool, 25.0 ± 8.7 mm², with **the sexes weighted equally**: where a study says how many of its elbows were men's and women's, men and women count half each, however many of each it had (the 44 are 24 men's and 20 women's; Camp did not report sex and keeps its share by number). Until this round it used Camp's 32.3 mm² alone. 25.0 mm² is the area of a disc of radius 2.8 mm. The two bands start from the middles of the front half and the back half of that disc, which on the atlas bone are 2.1 mm apart (2.4 mm on the larger disc), and both end at the tubercle.

**The posterior bundle.** The middle of its origin is 5.4 ± 0.9 mm from the middle of the anterior bundle's origin ([Camp et al. 2018, Results](../appendix/sources.md#camp2018)), on the back of the epicondyle ([Fuss 1991](../appendix/sources.md#fuss1991); only the abstract was read). No description in words of where it ends on the ulna was read: the study that measured it shows the place only in pictures. Its length is known, though: 16.4, 15.5, 15.0 and 16.0 mm at the four angles ([Camp et al. 2018, Table 3](../appendix/sources.md#camp2018)). The builder therefore chooses the origin, behind the anterior bundle's at the measured distance, and the insertion, somewhere on the medial face of the ulna's upper end, together, as the pair that reproduces the four lengths best. The pair it finds does so to 0.13 mm. The insertion of the posterior bundle is thus a place that fits, and not a place that was observed.

**The lateral bundles.** The lateral ligament is described as starting where the bending axis leaves the lateral side of the humerus, so that bending does not change its length ([Morrey and An 1985](../appendix/sources.md#morrey1985); only the abstract was read). The builder takes exactly that point for both lateral bundles: where the axis of the fitted joint surfaces comes out of the bone. The radial collateral ligament is reported to blend into the ring of tissue that holds the head of the radius against the ulna ([Hackl et al. 2016](../appendix/sources.md#hackl2016); abstract only), so it ends on the lateral side of that ring. The lateral ulnar collateral ligament is reported to end 3.3 mm beyond the highest point of a crest on the lateral side of the ulna ([Camp et al. 2019](../appendix/sources.md#camp2019); abstract only). On its way there it passes round the head of the radius, as a muscle path passes round a wrapping surface. For the lateral side only abstracts were read. These three attachments are the least certain in the model.

## Slack lengths

The law needs one more number for each bundle: its slack length. No measurement of the slack length of an elbow ligament was read for this book. What has been reported is the range of bending in which each bundle is taut, and the model works backwards from that.

A published elbow model lists, as targets taken from a study of ligaments from donors, the arcs in which each medial bundle carries load when nothing else loads the joint: the anterior band from 0° to 50°, the posterior band from 85° to 140°, and the front part of the posterior bundle from 80° to 140° ([Terzini et al. 2017, Table I](../appendix/sources.md#terzini2017)). The study they come from reports that the anterior part of the ligament was taut through most of the bend and the posterior part only when the elbow was bent ([Regan et al. 1991](../appendix/sources.md#regan1991); only the abstract was read).

The rule is this.

- A bundle reported **taut** over an arc gets, as its slack length, its shortest length within that arc. It is then just taut at that one angle and stretched everywhere else in the arc.
- A bundle reported **slack** over an arc gets its longest length within that arc. It is then nowhere stretched there.
- A bundle with neither gets its length in the pose of the atlas.

| Bundle | Reported | Slack length |
|---|---|---|
| Anterior band | taut from 0° to 50° | 20.40 mm, its length at 0° |
| Posterior band | taut from 85° to 140° | 23.36 mm, its length at 85° |
| Posterior bundle | slack from 0° to 80° | 16.50 mm, its length at 0° |
| Radial collateral | constant length | 19.86 mm, its length in the atlas pose |
| Lateral ulnar collateral | no arc read | 35.02 mm, its length in the atlas pose |

These slack lengths rest on reported arcs and on the model's own geometry. The worked example shows how much rides on them.

## Stiffness and failure

**Stiffness.** One study measured the anterior bundle's stiffness in place. Eleven arms of male donors, 46 ± 11 years old, were pulled apart at the elbow in half-millimetre steps up to 100 N, with three columns of markers on the bundle; the stress in the bundle over its strain was 98.9 ± 57.6 MPa, averaged over 30°, 60° and 90° ([Reynolds et al. 2024, Table 1](../appendix/sources.md#reynolds2024)). That is a property of the tissue. For a bundle it becomes a stiffness through the bundle's section and length: $98.9 \times 9.12 \div 21.1 = 42.7$ N/mm, with the section of the ligament body of [Stage 4](real-elbow.md) (1.9 mm by 4.8 mm, measured in place) and the length the earlier value was quoted with. This is a **derived** value: the study did not print its specimens' sections, and the calculation assumes theirs. The two bands carry half each, 21.35 N/mm.

Until this round each band had 36.15 N/mm, 72.3 N/mm together ([Terzini et al. 2017, Table I](../appendix/sources.md#terzini2017)). That value, like the posterior bundle's 52.2 N/mm, the radial collateral ligament's 15.5 N/mm and the lateral ulnar collateral ligament's 57.0 N/mm ([Miguel-Andres et al. 2017, Methods](../appendix/sources.md#miguel2017)), is one that two published models use. Both name the study of [Regan et al. 1991](../appendix/sources.md#regan1991) as their origin, and only its abstract was read for this book, so they are second-hand here. 72.3 N/mm lies 1.2 standard deviations above the measured mean, inside its wide spread; the project's rule is that a value starts at the measured mean, so the anterior bundle now does. The other bundles keep the published values, for no measurement of them in place has been found. The two models disagree about the radial collateral ligament by a factor of three; the lower value is used. The toe strain is 0.03 for every bundle, as in the earlier chapter.

Two numbers argue that 42.7 N/mm is low, and they are reported rather than used to change it. On the bundle's 9.12 mm², 100 N would stretch tissue of 98.9 MPa by 11.1 %, beyond the strain at which the bundle tears (below); 100 N at 5 % would need a section of 20 mm². And the bundle's measured failure load over its failure strain gives a secant of 263 N/mm to failure. The unprinted section is the likeliest reason. How much the joint's opening depends on the stiffness is measured, not tuned: [Stage 4](real-elbow.md) gives the line elbow's valgus opening with the bundle at 17.9, 42.7, 67.6 and 72.3 N/mm.

**Failure.** The strain at which a ligament tears is its **failure strain**. In ten elbows loaded in valgus until the ligament gave way, the strain of the anterior bundle at the greatest torque was 8.7 ± 4.2%. The figure was read in a review ([Looney et al. 2026, Table 3](../appendix/sources.md#looney2026)); of the study it comes from only the abstract was read, which describes the measurement, made by tracking markers on either side of the ligament at 30° of bending ([Paletta et al. 2006](../appendix/sources.md#paletta2006)). In eleven bundles pulled to failure the stretch at failure was 1.077 ± 0.019, a strain of 7.7% ([Jordan 2021](../appendix/sources.md#jordan2021thesis); only the abstract was read). Pooled, the two give **8.2 ± 3.2%** over 21 bundles; neither reports its donors' sex. A third study with a strain gauge on the bundle found 12.0 ± 6.5% in five elbows ([Andrews et al. 2001](../appendix/sources.md#andrews2001); only the abstract was read); a gauge reads the gauge, not the markers' span, so it is not pooled. No failure strain was read for the posterior bundle or for the lateral ligaments. The model holds all three medial lines to 8.2% (8.7% until this round).

The law itself has no breaking point. The failure strain is a mark on the scale, and it is for the reader of a result to compare against.

## A worked example

The anterior band at 90° of bending is 21.761 mm long between its attachments. Its slack length is 20.403 mm, its stiffness 21.35 N/mm and its toe strain 0.03.

| Quantity | Calculation | Result |
|---|---|---|
| Strain | $(21.761 - 20.403) \div 20.403$ | 6.66% |
| End of the toe | $2 \times 0.03$ | 6%, so the bundle is on the straight part |
| Stiffness per unit of strain | $21.35 \times 20.403$ | 435.6 N |
| Tension | $435.6 \times (0.0666 - 0.03)$ | 15.9 N |
| Share of the failure strain | $6.66 \div 8.2$ | 81% |
| Lengthening from 0° to 90° | $21.761 - 20.403$ | 1.36 mm |
| Mean lever over that quarter turn | $1.36 \div 1.571$ rad | 0.86 mm |

Now move the slack length by half a millimetre.

| Slack length | Strain at 90° | Tension | Share of failure strain |
|---|---|---|---|
| 19.903 mm | $1.858 \div 19.903 = 9.34\%$ | 26.9 N | 114% |
| 20.403 mm | 6.66% | 15.9 N | 81% |
| 20.903 mm | $0.858 \div 20.903 = 4.11\%$ | 6.3 N | 50% |

The last two tensions come from the law's two pieces: $21.35 \times 19.903 \times (0.0934 - 0.03) = 26.9$ N on the straight part, and $21.35 \times 20.903 \times 0.0411^2 \div (4 \times 0.03) = 6.3$ N in the toe. A whole millimetre of slack length is the difference between a bundle at half its failure strain and one beyond it.

## Try it

The lab shows the five bundles on the bones, seen from the inner side of the elbow. The forearm turns about one fixed line, the axis of the joint surfaces found in [Joint surfaces](surfaces.md), and nothing loads the joint.

<kenoma-lab name="ligament-bundles"></kenoma-lab>

1. **Check the worked example.** The anterior band reads 21.76 mm between its attachments, a slack length of 20.40 mm, a strain of 6.66% and a tension of 15.9 N. With the slack length 0.5 mm shorter the strain would be 9.34%, and 0.5 mm longer 4.11%.
2. **Read its lever.** The lever about the bending axis reads −0.16 mm. Straighten the elbow to 0°: it reads −1.24 mm. The sign says that the band's tension resists bending. Its line passes barely a millimetre from the axis and yet the band gains 6.7% of strain over the first 100°.
3. **Predict, then check.** Choose the posterior band. Its origin is 2.1 mm behind the anterior band's. Which way will its strain go as the elbow bends? At 0° it is slack by 15%. It comes taut at 85° and reaches 1.7% at 118°. The first plot shows both bands: the posterior band is the shorter of the two with the elbow straight and the longer from about 18° on, and the measured lengths of the whole bundle lie between them.
4. **The posterior bundle.** Choose it and bend from 0° to 140°. It slackens to −8.1% near 52°, comes taut again at 106° and then stretches fast: 6.5% at 128° and 10.2% at 140°, beyond the mark of 8.2%. From about 133° the bundle is drawn in orange.
5. **Lengthen it.** Keep 140° and make the posterior bundle's slack length 0.5 mm longer. The strain falls to 7.1%. Half a millimetre of slack length is all that separates this bundle from the failure mark at full bend.
6. **The lateral bundles.** Choose the radial collateral ligament and drag the picture round to the outer side of the elbow. Press **Play**. Its length does not change at all: its origin is on the axis.

## Check against measurement

**Lengths.** The measured lengths of the anterior bundle are taken between the middles of its attachments. The model's two bands start either side of the middle of the origin, 2.1 mm apart, so their mean is the fair comparison.

| Bend | Anterior bundle: bands, mean | Measured | Posterior bundle | Measured |
|---|---|---|---|---|
| 0° | 20.40 and 19.96, mean 20.18 mm | 20.3 mm | 16.50 mm | 16.4 mm |
| 30° | 21.03 and 21.33, mean 21.18 mm | 21.3 mm | 15.45 mm | 15.5 mm |
| 60° | 21.53 and 22.61, mean 22.07 mm | 22.3 mm | 15.20 mm | 15.0 mm |
| 90° | 21.76 and 23.47, mean 22.62 mm | 22.6 mm | 15.86 mm | 16.0 mm |

Measured values are means of ten elbows ([Camp et al. 2018, Table 3](../appendix/sources.md#camp2018)), whose standard deviations are 1.8 to 2.7 mm. The model is within 0.23 mm of every one. This agreement was built in: the attachments were chosen to give it. It shows that places exist on the atlas bones that reproduce the measured lengths, and it is not evidence that those are the places where this man's ligaments were.

**Which bundle tightens when.** Here the model can be compared with reports that were not used to place it.

- The anterior band is stretched at every angle beyond 0° and changes length by 1.4 mm over the whole bend. The posterior band changes by 3.8 mm. In six elbows the strain of the posterior band rose steadily with bending and that of the anterior band changed little ([Jackson et al. 2016](../appendix/sources.md#jackson2016); only the abstract was read, and it gives no numbers). The model agrees in kind.
- The posterior bundle is slack through the middle of the bend and taut in deep bending, as reported ([Regan et al. 1991](../appendix/sources.md#regan1991); [Fuss 1991](../appendix/sources.md#fuss1991); abstracts only). In the model it comes taut at 106°, where the published model that supplied the arcs takes it to carry load from 80°. An older study with callipers found that the posterior part of the ligament lengthens by about 9 mm between 60° and 120° ([Morrey and An 1985](../appendix/sources.md#morrey1985); abstract only). The model's posterior bundle lengthens by 2.0 mm over that range. It follows the newer measurements it was fitted to, in which the bundle is 1.0 mm longer at 90° than at 60°, and it cannot agree with both.
- The radial collateral ligament keeps its length, as reported ([Morrey and An 1985](../appendix/sources.md#morrey1985); abstract only). So does the lateral ulnar collateral ligament, and that is a disagreement: it is reported to be slack with the elbow straight and to tighten as it bends ([Camp et al. 2019](../appendix/sources.md#camp2019); [Moritomo et al. 2007](../appendix/sources.md#moritomo2007); abstracts only). A full-text cadaver study puts amounts on this: the ligament lengthens by 4.4 mm from straight to 90° and shortens again by 1.7 mm toward 130°, so it is longest near a right angle ([Noriego et al. 2023](../appendix/sources.md#noriego2023)). In the model both lateral lines start from the same point on the axis.

**Strain at full bend.** With the forearm turning about a fixed axis, the posterior bundle passes the failure mark at about 133° and reaches 10.2% at 140°. A healthy elbow bends fully without harm, so a strain beyond the failure mark there is a fault of the model. Three things contribute, and the lab shows the second: the bundle is one line where the anatomy has a fan whose fibres share the stretch; its slack length rests on a reported arc; and a real ulna does not turn about a fixed line. [Stage 4](real-elbow.md) lets the joint shift, and reports how much that relieves the bundle and when it does not.

## What this model leaves out

- **Width.** Each bundle is a line. The posterior bundle is a fan ([Terzini et al. 2017, introduction](../appendix/sources.md#terzini2017)), and the anterior bundle ends along a strip of the ulna about 30 mm long, not at a point ([Camp et al. 2018, Results](../appendix/sources.md#camp2018)).
- **Other ties.** A third part of the medial ligament runs from the ulna to the ulna and does not cross the joint ([Camp et al. 2018, Results](../appendix/sources.md#camp2018)). The ring round the head of the radius is not a part of the model either: the radius is kept on the ulna by an ideal pivot. The capsule is absent.
- **Measured slack lengths and measured stiffness.** Slack lengths come from reported arcs. Only the anterior bundle's stiffness rests on a measurement in place, and that through a section the study did not print; the other bundles' come from other models, as described above.
- **Speed.** The simulator can add to each bundle a resistance in proportion to how fast it is stretched, 0.5 N·s/mm ([Rahman et al. 2018, text after equation 5](../appendix/sources.md#rahman2018mcl)). It matters only when the joint moves: [Stage 4](real-elbow.md).
- **A joint that shifts.** In this chapter's lab the forearm turns about a fixed line. Ligament tensions pull the bones together and the joint surfaces push back, and the forearm settles where they balance. Finding that pose is the subject of [the next chapter](balance.md).
- **Tearing.** A bundle beyond its failure strain goes on pulling.

## Summary

- A ligament is modelled as a few straight bundles, each with its own attachments, slack length and stiffness. The elbow has three medial lines and two lateral ones.
- A bundle lengthens, for each radian of bending, by the distance at which its line passes the bending axis. A bundle whose origin is on the axis is isometric.
- The medial attachments were placed so that the bundles reproduce lengths measured at four angles, to 0.2 mm. The lateral attachments rest on abstracts and are provisional.
- Slack lengths are set from the arcs in which each bundle is reported taut or slack. Half a millimetre of slack length changes the anterior band's strain at 90° from 6.7% to 9.3% or 4.1%.
- The anterior bundle's stiffness is the measured mean, 42.7 N/mm, derived from a tissue modulus measured in place; its footprint and origin are the pooled measurements of three and two studies.
- The model's posterior bundle is strained beyond the pooled failure strain of 8.2% in the last seven degrees of a bend about a fixed axis.

**Next:** contact pushes and ligaments pull, both depend on the pose, and the pose is no longer given. It has to be found: [Finding the pose where every force balances](balance.md).
