# The moving shoulder girdle

**The question.** When the arm is raised, the shoulder blade and the collar bone move too. How far, from what resting position, and what holds the shoulder joint together at the ends of its range?

The arm model of [Stage 3](../muscle/whole-arm-1d.md) fixed the shoulder blade and the collar bone to the trunk, as the atlas draws them, and let only the humerus turn. Put your hand on the top of your other shoulder and raise that arm: the shoulder blade turns under your hand, and the collar bone rises. Raising the arm overhead is shared between the shoulder joint and the **shoulder girdle**, the collar bone and shoulder blade that carry the arm on the trunk. Leaving that out changes which muscles can raise the arm and how long they are. This chapter builds the moving girdle the model has. Since 23 December 2026 it is the arm the line model uses unless it is told otherwise; what still disagrees with measurement is set out below.

By the end you will be able to work out the shoulder blade's angles for a raised arm, say what frame those angles are read in, and say what the capsule of the shoulder does.

## The idea, in small steps

**Angles of a bone against the trunk.** The International Society of Biomechanics (ISB) defines each girdle bone's attitude by three turns against a frame fixed in the **thorax**, the chest ([Wu et al. 2005](../appendix/sources.md#wu-isb-upper-limb-2005)). For the shoulder blade:

- **protraction**: the blade turning forward round the chest, about a vertical axis;
- **upward rotation**: the blade turning so that the socket faces up, as it does when the arm is raised;
- **posterior tilt**: the top of the blade tipping back, negative when it tips forward.

The collar bone has **retraction**, its outer end swinging back, and **elevation**, its outer end rising. Each set of three angles is taken in a fixed order (Y, then X, then Z), because turns in three dimensions do not commute ([Turning in three dimensions](../skeleton/rotation.md)).

**The frame matters.** The shoulder blade's frame needs a line across the blade. ISB draws it from the root of the blade's spine to the **acromial angle**, the back corner of the acromion. Some studies draw it instead to the acromioclavicular joint, or to the centre of the socket. In 51 shoulder blades, frames ending at the acromioclavicular joint or the socket read 15 to 17° more protraction than the ISB frame ([Kolz et al. 2020](../appendix/sources.md#kolz2020)). Measured angles can be put together only in one frame.

**The resting posture.** The model's frame is the ISB one. In it, a composite of the studies that stood people up or re-expressed their data in that frame gives, as mean (standard deviation) in degrees:

| | Protraction | Upward rotation | Posterior tilt | Clavicle retraction | Clavicle elevation |
|---|---|---|---|---|---|
| Measured composite | 28.7 (7.0) | 9.9 (5.4) | −8.3 (5.7) | 22.6 (5.2) | 6.9 (3.9) |
| Atlas, as drawn | 15.5 | 17.1 | −14.4 | 21.2 | 16.6 |
| Model at rest | 22.9 | 9.4 | −12.8 | 15.1 | 9.7 |

The composite weights by number of people 100 standing volunteers scanned by CT ([Matsumura et al. 2020](../appendix/sources.md#matsumura2020)), 20 people whose static scans were re-expressed in the ISB frame ([Kolz et al. 2021, data](../appendix/sources.md#kolz2021data)), and, for the collar bone, 11 people measured with pins in their bones ([Ludewig et al. 2009](../appendix/sources.md#ludewig2009)).

**Why the model does not rest at the composite.** A shoulder blade lies on the ribs. In the atlas, its inferior angle and the root of its spine lie 8.8 and 12.7 mm from the ribs. Turned to the composite's angles about the joint with the collar bone, they would stand 14.2 and 25.3 mm off: the blade would stick out from the back. The model's resting posture is the one nearest the composite, in standard deviations, that keeps the blade's two corners at their atlas distances. Every angle is within 1.5 standard deviations of the composite; the largest miss is the collar bone's retraction, 1.44 standard deviations short.

**The rhythm.** As the arm rises, each angle changes by a fixed number of degrees per degree of the arm's **elevation** $e$, its angle from the trunk's vertical. From the arm's flexion $f$ and abduction $a$,

$$e = \arccos(\cos f \cos a).$$

The model's coefficients, a composite of measured rhythms, are 0.32 for the blade's upward rotation, 0.02 for protraction, 0.20 for posterior tilt, 0.15 for the collar bone's retraction, 0.07 for its elevation and 0.25 for its turn about its own length. The tilt is the top of the measured range, 0.03 to 0.20, where the composite has 0.10. It is chosen to keep the blade on the ribs, below. Each angle starts from the resting posture at the atlas arm's own elevation, $e_0 = 11.06°$:

$$\text{angle}(e) = \text{angle at rest} + k\,(e - e_0).$$

In words: the girdle follows the arm, by its own fixed share of each degree. Close to the trunk the rhythm is made to start smoothly, so that the bones do not jerk when the arm passes the vertical.

**The gliding surface.** The shoulder blade slides over the ribs on a layer of loose tissue. The model stands for the ribs' outer surface with an **ellipsoid**, a sphere stretched by different amounts along three axes, fitted to the outer points of the atlas's right ribs 1 to 9 and enlarged until 95 % of those points lie inside it, as other shoulder models fit one to each subject's ribs ([Seth et al. 2016](../appendix/sources.md#seth2016)). Its semi-axes are 110.2 mm forward, 234.1 mm up and 149.0 mm to the side. Two points of the blade, the lower corner (AI, the inferior angle) and the root of the spine (TS), are watched against it. With the composite's tilt of 0.10 the lower corner rose 34 mm off the surface by 150° of raise, the blade standing out from the back; with 0.20 it stays between 1.6 and 17.8 mm off over 0 to 150°, and the root of the spine between 6.4 and 8.0 mm. Serratus anterior, which runs from the ribs round the side of the chest to the blade's inner border, wraps the ellipse that is the surface's section at its own height. Its three lines now pass at most 3.0, 6.8 and 0.8 mm inside the ribs over the shoulder's ranges.

**Driven, not free.** The collar bone turns at the joint with the breastbone and the shoulder blade at the joint with the collar bone; the head of the humerus rides with the blade. None of these adds a coordinate: each is a **driven joint**, whose angles are set by the arm's coordinates. The humerus keeps its orientation against the trunk, so the shoulder's three coordinates mean what they meant.

**The shoulder blade's own muscles.** With the blade moving, the muscles that move it can act. The model has ten: the three parts of trapezius, the rhomboids major and minor, levator scapulae, three parts of serratus anterior and pectoralis minor, each built from the atlas surfaces like every other muscle. The upper and lower trapezius and the lower part of serratus anterior turn the blade up and so help raise the arm; the rhomboids, levator scapulae and pectoralis minor turn it down.

Serratus anterior is the one whose fibres were measured part by part. In one dissected shoulder, of a man of 56, the fibre bundles of each part were measured, and their sarcomere lengths with them ([Klein Breteler 1996](../appendix/sources.md#kleinbreteler1996), published with its data in [Veeger and van der Helm 2024](../appendix/sources.md#veeger2024-4tu)). The model takes that shoulder's optimal fibre lengths for its three parts, 8.47, 11.02 and 16.43 cm, and its places of attachment, carried onto the atlas by matching seven bony landmarks. The lower and middle parts then work where the dissected shoulder's did with the arm at the side: the lower at 0.96 of its optimal length, the middle at 1.09. The upper part cannot: in the dissected shoulder its straight span from rib to blade is shorter than its own fibres, which a straight line cannot hold, so it sits at 0.74 of its optimal length against the measured 0.89.

**The capsule.** The **joint capsule** of the shoulder is a sleeve of fibrous tissue round the joint, thickened into bands called the glenohumeral ligaments. It is slack through most of the range and pulls only near its ends. The model has six tension-only lines for it, each with its measured tissue law. One shoulder, its capsule alone, was turned outward to 52° by 3 N·m with the arm 60° from the side of the shoulder blade ([Moore et al. 2010](../appendix/sources.md#moore2010)); a second reached 57° ([Drury et al. 2011](../appendix/sources.md#drury2011)). Each line's end on the humerus is placed as the measurements place it, from the edge of the head's cartilage: at the band's measured clock position round the head (12 at the top, 3 at the front; [Dekker et al. 2020, abstract](../appendix/sources.md#dekker2020)) and half its measured attachment width beyond that edge ([Momma et al. 2018](../appendix/sources.md#momma2018)). With their measured tissue laws the lines hold only about 0.25 N·m there. Moore and co-authors found that a model of the capsule as one continuous sheet matched its measured strains and a model of separate bands did not ([Moore et al. 2010](../appendix/sources.md#moore2010)). The cross-sections of the four lines with a tissue law are therefore multiplied by 12.10, so that they hold 3.0 N·m at 54.7°: a calibration, standing in for the sheet between the bands, kept until the capsule is built as a sheet. It is a large one. At that angle only the middle ligament and the front band of the inferior ligament pull, and 12.10 times their cross-sections is more than the whole sleeve's cross-section where it meets the humerus, about 135 mm round and 2.2 mm thick ([Ciccone et al. 2000, abstract](../appendix/sources.md#ciccone2000)), could carry even at the stiffness measured specimen by specimen, about twice the averaged curve's ([Rainis et al. 2012](../appendix/sources.md#rainis2012)). Until the ends were placed from the cartilage's edge the factor was 5.02; the lines then sat farther from the axis the arm turns about, and pulled less for the same moment. Held against a measured range of motion since capsule round C1, the lines fail: they are too stiff away from the one posture the factor was set at ([below](#the-capsule-against-its-measured-range-1-december-2026)).

## A worked example

Raise the arm 90° to the side, from the atlas's resting pose.

- **Elevation:** with the arm's flexion at $-1.3°$, $e = \arccos(\cos 1.3° \times \cos 90°) = 90.0°$.
- **Upward rotation:** $9.4 + 0.32 \times (90.0 - 11.06) = 9.4 + 25.3 = 34.7°$.
- **Clavicle retraction:** $15.1 + 0.15 \times 78.9 = 26.9°$.
- **Share of the shoulder joint:** of the 78.9° the arm rose, the blade turned upward 25.3°; the rest, about two thirds, happened between the humerus and the blade.

## Try it

The laboratory raises the arm to the side with the girdle moving. **Shoulder: turn inward** turns the arm about its own length, against the capsule.

<kenoma-lab name="shoulder-girdle"></kenoma-lab>

1. **Check the worked example.** The lab opens with the arm raised 90°. The blade's upward rotation reads 34.7° and the collar bone's retraction 26.9°; the head of the humerus has moved 25.0 mm from rest.
2. **The resting posture.** Lower the arm to 11.0°, the atlas's own pose. The five angles read the model's resting posture: 22.9, 9.4, −12.8, 15.1 and 9.7°.
3. **Predict, then check: overhead.** Before raising the arm to 150°, predict the upward rotation. It is 53.9°, and the head of the humerus has moved 50.4 mm. The plot sets the model's rhythm beside the measured ratio: 2.2° at the shoulder joint for each degree the blade turns upward ([Ludewig et al. 2009](../appendix/sources.md#ludewig2009)).
4. **The capsule at the ends.** At 45° of raise, turn the arm inward 30°: the capsule pulls nothing. Turn it outward, to −80°: the capsule's lines tighten and hold it back. The plot shows the capsule silent across the middle of the range and stiffening at its ends.

## Check against measurement

**What a held arm measures.** A strength test holds the arm still against a measuring arm and records the moment the person's muscles put on it. The moment that holds the humerus is the moment about the **glenohumeral joint**, the ball and socket between the head of the humerus and the shoulder blade. Under the rhythm the shoulder's three coordinates measure the humerus against the trunk, and every degree of the arm's elevation turns the blade by a fixed share. A muscle that turns the blade up, such as the lower trapezius, then raises the arm's coordinate through that gearing, though it does not pull on the humerus at all. Reckoned about the coordinate, the model's own size raises the arm sideways at 60° with 38.0 N·m; reckoned about the glenohumeral joint, with the blade held where the rhythm puts it, with 29.6 N·m, and the blade's own muscles carry nothing. The second is the one a strength test measures, so it is the one compared.

**Strength.** Driven as the men drove their muscles (0.96 of full activation, [Stage 3](../muscle/whole-arm-1d.md)), with the girdle fixed, the model raises the arm sideways with 0.70 of the strength of five men measured with the arm 60° from the side, and pulls it down with 1.08 times theirs ([Holzbaur et al. 2007](../appendix/sources.md#holzbaur2007mom)). With the girdle moving and its own muscles, the ratios are 0.73 and 1.08 about the coordinate, and 0.57 and 1.11 about the glenohumeral joint. Against the strength of young men in six directions and several postures (Hughes et al. 1999, read second-hand through a later review; [Hughes et al. 1999](../appendix/sources.md#hughes1999)), the moving girdle averages 1.09 of theirs, from 0.61 in turning the arm inward at 90° of raise to 1.52 in pulling it down at 30°. Holzbaur's men were stronger than Hughes's at 60° of raise, and pooled over four studies of 30 men in all, each man counted once ([Stage 3](../muscle/whole-arm-1d.md)), the moving girdle holds 0.75 of their strength in raising the arm sideways and 1.17 in pulling it down, about the glenohumeral joint. The 0.75 lies 0.08 inside one pooled standard deviation of the men, and it rests on the deltoid's part shares measured in three elderly donors. These are the numbers since issue I54 led the long head of biceps over the head of the humerus (23 December 2026; before it 0.69 and 1.08 fixed, 0.72 and 1.09 and 0.55 and 1.12 moving, and 0.72 and 1.18 pooled), since own-mesh stage 11 put the origins of the biceps and the long head of triceps at their measured sites on the shoulder blade (2 December 2026; before it 0.70 and 1.05 fixed, 0.73 and 1.06 and 0.57 and 1.08 moving, Hughes's men 1.10, from 0.61 to 1.52, and 0.75 and 1.15 pooled: the long head of triceps pulls a raised arm down with more leverage from its measured origin), and since own-mesh stage 10 drew pectoralis major from its measured origins on the trunk (before it, pulling down: 1.10 fixed, 1.13 and 1.13 moving, 1.20 pooled; Hughes's men 1.11, from 0.62 to 1.57), and since own-mesh stage 9 put the shoulder's muscles at their measured attachment sites; on the atlas's sites the model printed 0.65 and 1.02 fixed, 0.70 and 1.07 and 0.55 and 1.03 moving, 1.07 against Hughes's men and 0.72 and 1.09 pooled (the figures this paragraph quoted before, 0.62 and 1.04 and so on, were older than that model).

**The capsule.** It is silent at rest and in the middle of the range, and holds 3.0 N·m of outward turn at 54.7°, against the 52 and 57° of the two shoulders measured; the factor of 12.10 was set to make it so. The two bands of the inferior ligament, placed by their attachments and not by their lengths, measure 39.2 and 49.1 mm where they tighten, against 47 (SD 6) and 54 (SD 7) mm measured in twelve shoulders ([Nourissat et al. 2024](../appendix/sources.md#nourissat2024)): 1.3 and 0.7 standard deviations short, inside the two the check allows. Against capsule-only shoulders turned through their whole range the lines fail, 8 of 12 readings beyond two standard deviations ([below](#the-capsule-against-its-measured-range-1-december-2026)); beyond the fitted point they are stiff too, 14.8 N·m at 50° of outward turn and −8.26 N·m at 60° of inward turn at 90° of abduction (−0.34 N·m before the ends were placed from the cartilage), which no check covers (defaults round D1).

## The default, and what still disagrees

Since 23 December 2026 the girdle moves by default. Two things decided it. Living shoulder blades move, and a part of the body that is real belongs in the model. And an independent measurement, not used to build the girdle, moved toward the model: in the posture the studies used, the relaxed elbow's stiffness is 0.819 N·m per radian against the measured 1.06 ± 0.34, where with the blade still it was 2.61 ([The relaxed elbow](../joints/passive-elbow.md)).

The girdle is still held as the atlas draws it in two places: where the work is on the atlas's own shapes, and in every arm whose shoulder is held still, such as the arm with solid muscles ([The whole arm in three dimensions](whole-arm-3d.md)). The comparison with Ackland's moment arms also holds it, because those were measured against the blade.

The worked examples of the other chapters are computed with the blade moving. Two comparisons keep it still because the specimens' blades were: Ackland's moment arms, and the ulnar nerve in Mihata's arms, whose shoulder blades were screwed to a plate ([The nerves of the arm](nerves.md)).

### What disagrees

The moving girdle is part of the model. Compared like for like, about the glenohumeral joint, its shoulder holds 0.57 and 1.11 of Holzbaur's men's strength, on average 1.09 of Hughes's young men's and 0.75 and 1.17 of the four studies pooled (issue I54; 0.55 and 1.12, 1.09, 0.72 and 1.18 in own-mesh stage 11; 0.57 and 1.08, 1.10, 0.75 and 1.15 in own-mesh stage 10; on the atlas's attachment sites 0.55 and 1.03, 1.07 and 0.72 and 1.09; this paragraph quoted 0.52 and 1.05, 0.85 and 1.08, and 0.68 and 1.12 from an older model still), and supraspinatus's fibres stay within their working range, 0.42 to 1.47 of optimal, where with the girdle fixed they shorten to 0.38. Since own-mesh stage 9 put the shoulder's muscles on their measured sites, one other fibre leaves that range with the girdle moving: the upper part of subscapularis reaches 0.39 at one corner of the range (the arm raised 122° forward and 144° sideways and turned 92° outward), so that check fails; the range of 0.4 to 1.7 is the force–length law's working range, not a measurement, and it is not loosened. For a long time these findings kept it from being the default. They are still open:

- **Five moment arms have the wrong sign.** Against cadaver measurements of 34 moment arms of the shoulder's muscles ([Ackland et al. 2008](../appendix/sources.md#ackland2008)), with the girdle moving, the lower part of infraspinatus raising the arm sideways, and the three parts of subscapularis and teres minor at the start of raising it forward, turn the arm the wrong way; with the girdle fixed, four do (own-mesh stages 9 and 10; three and two on the atlas's sites, where subscapularis's upper part and teres minor agreed only through misplaced attachments). With the girdle moving, twelve differ from the measurement by more than 20 mm. Own-mesh stage 10 read Ackland in full and found the moving-girdle comparison not like for like: Ackland's angles are glenohumeral and the parts that join humerus and blade rode with the blade, so the like-for-like model is the humerus turned against a still blade, the fixed girdle. Since own-mesh stage 11 the moving-girdle comparison is no longer a test: it prints its lists for the record, and the checks are the fixed girdle's, the aggregate and the 34 one by one. The upper part of infraspinatus raises the arm sideways at 28° with 2.7 mm of leverage about the arm's elevation, against 13.4 mm measured, because the blade turns with the arm; whether the measured shoulders' blades were still at that angle has not been read.
- **Strength against Holzbaur's men.** About the glenohumeral joint the moving girdle raises their arms sideways with 0.57 of their strength (0.55 before issue I54, 0.57 before own-mesh stage 11; 0.55 on the atlas's sites).
- **Serratus anterior.** Its lower part runs from 0.50 to 0.98 of its optimal length over the shoulder's ranges, 0.96 at the side as measured, and in the whole-arm movement of [Stage 3](../muscle/whole-arm-1d.md) the passively stretched fibres give up 3.68 J. The upper part sits at 0.74 of optimal at the side, against 0.89 measured.
- **The capsule rests on a calibration**, the factor of 12.10, which asks more of its lines than the sleeve they stand for could carry, and which fails the measured range of capsule-only shoulders (capsule round C1). Two sheets built instead, one alike in every direction and one with fibres, fail too and are staged ([below](#the-capsule-against-its-measured-range-1-december-2026)).
- **The resting posture is a fit**, with the collar bone 1.44 standard deviations short of its measured retraction, and the rhythm's 0.20 of posterior tilt is interim, kept until the resting posture and the rhythm are fitted together.

## What this model leaves out

- **One rhythm for every direction.** The girdle moves the same way whether the arm is raised forward or to the side; people differ by plane of raise, and from person to person by 6 to 21° ([Xu et al. 2016, abstract](../appendix/sources.md#xu2016)).
- **Load.** Holding a weight does not change the rhythm.
- **The shoulder blade held on the ribs.** The blade follows its rhythm, which keeps it near the gliding surface but does not hold it there; serratus anterior wraps the surface's section, while the lower trapezius and rhomboid major still pass up to 8.2 and 10.7 mm inside the rib cage.
- **The capsule as a sheet.** By default it is six lines with a calibrated cross-section. The sheets built in capsule rounds C1 and C2 are staged: neither meets the measured range, and the fibre sheet's across-fibre stiffness rests on two abstracts that disagree.
- **The humerus's head rising in its socket.** The shoulder joint is a ball joint.

## The shoulder's ligaments, as bodies to look at

The simulation holds the shoulder with six lines and leaves the collar bone's joints to the rhythm. The dissection view shows more: twelve bodies laid between the atlas's bones from published attachments and sizes, namely six ligaments, the capsule, the four bands that thicken it, and the labrum, the lip of the socket. They are **drawn, not simulated**, and carry no force.

**How one is placed.** Take the coracoid, the hook of bone that five of these attachments share. [Chahla et al. 2018](../appendix/sources.md#chahla2018) measured the distances between them on cadavers. The places on the atlas's coracoid are the ones that fit those distances best together, and all sixteen come out inside the measured intervals. The strands then run the shortest way from bone to bone without passing through either.

**What was kept back.** Some measured numbers were not used in the drawing, so they can test it.

| Reading | Measured (mm) | Drawn (mm) | Away by |
| --- | --- | --- | --- |
| Coracoacromial ligament, outer border | 34.9 ± 4.6 | 33.6 | 0.3 SD |
| Coracoacromial ligament, inner border | 33.4 ± 5.3 | 25.9 | 1.4 SD |
| Coracoacromial ligament, width at the coracoid | 29.8 ± 9.5 | 21.5 | 0.9 SD |
| Conoid, length | 11.2 ± 4.1 | 16.2 | 1.2 SD |
| Trapezoid, length | 9.6 ± 4.4 | 18.2 | **2.0 SD** |
| Superior transverse scapular ligament to the collar bone's joint | 45 ± 6 | 38.9 | 1.0 SD |
| Lower glenohumeral ligament, front band, taut | 47 ± 6 | 45.6, arm 90° sideways | 0.2 SD |
| The same, arm 90° sideways and turned 45° outwards | 47 ± 6 | 55.3 | 1.4 SD |
| Lower glenohumeral ligament, back band, taut | 54 ± 7 | 45.6, arm 90° forwards and turned 45° inwards | 1.2 SD |

The coracoacromial readings are from [Demir and Güneri 2019](../appendix/sources.md#demir2019), whose abstract prints the two widths the wrong way round. The others are named in the panel of the view and in `models/arm/ligaments/shoulder-spec.toml`.

- **The trapezoid and conoid are too long** because the atlas's collar bone stands high over the coracoid. The bones were not moved to hide it. They are also too thin: kept out of the bone, 78 and 55 mm² are left of the measured cross-sections of 103 and 69.
- **The lower bands are slack with the arm down.** There they are drawn 21 mm long, against the 47 and 54 mm measured taut. [Urayama et al. 2001](../appendix/sources.md#urayama2001) (abstract, 17 shoulders) found where each tightens: the front band with the arm raised sideways and turned outwards, the back band with it raised forwards and turned inwards. In those postures the drawn bands come near their measured lengths, which nothing in the drawing was told to do.
- **The match is of length, not of behaviour.** The view lets a band stretch as far as the bones go. Turned outwards with the arm sideways, the front band passes its mean measured length by 8 mm, and further with the arm forwards as well. And the back band comes out longer sideways and turned inwards (52.6 mm) than forwards and turned inwards, though the study found no strain in it sideways.
- **Not drawn:** the ligaments at the breastbone's end of the collar bone, where the atlas's bones overlap or stand too close for them; the transverse humeral and inferior transverse scapular ligaments; the lower capsule of the collar bone's outer joint; and the shoulder's cartilage.

## Summary

- The shoulder blade's angles are measured against the thorax in the ISB frame; frames drawn to other landmarks read 15 to 17° more protraction, so studies must be put in one frame before they are combined.
- The model's girdle rests in the posture nearest the measured composite that keeps the blade on the ribs, and turns by fixed coefficients per degree of the arm's elevation: 0.32 of upward rotation, 0.20 of posterior tilt, an interim value, to keep the blade near the ribs' gliding surface, 0.15 of the collar bone's retraction.
- Ten muscles of the shoulder blade act once it moves; the capsule's six lines pull only near the ends of the range, and are too stiff there: against capsule-only shoulders 8 of 12 range readings fail (capsule round C1), and the two sheets built to replace them, staged, fail as well.
- A strength test measures the moment about the glenohumeral joint, and the model compares that. With the girdle moving the shoulder's strength averages 1.09 of young men's in sixteen directions and 0.72 and 1.18 of four studies' men pooled (own-mesh stage 11); five moment arms with the wrong sign, its strength against Holzbaur's men and a calibrated capsule are still open, though the moving girdle has been the default since 23 December 2026.

**Next:** [Fitting the arm to a person](scaling.md) asks how the model is made someone else's size.

## The capsule against its measured range (1 December 2026)

Since capsule round C1 the capsule has two more checks, and a second model.

**The checks.** [Southgate et al. 2009](../appendix/sources.md#southgate2009) turned eight shoulders with every muscle removed, so that only the capsule held them. They applied ±1 N·m about the humerus's long axis at 0, 30, 60 and 90° of abduction. The capsule let the joint turn through a wide range before it held 1 N·m: 118 ± 22° in all with the arm down, 93 ± 50° at 90°.

**The lines fail them.** The lines' factor of 12.10 buys the 3 N·m of [Moore et al. 2010](../appendix/sources.md#moore2010) at one posture and makes the capsule too stiff almost everywhere else.
- With the arm down, the lines' range is 53.9° (two standard deviations would allow 74°).
- At 90° the range is 13.5°, and it lies wholly on the outward side: the factor also scales the posterior lines.
- Eight of the twelve readings are more than two standard deviations away. The factor asks the lines for more cross-section than the whole sleeve has, so the failure is no surprise ([The model's limits](limits.md)).

**A membrane, staged.** The capsule was built as one sheet of 2,592 triangles between the lines' measured ends. Each region has the measured law and the pooled measured thickness (1.3 to 2.0 mm; [Itoi et al. 1993](../appendix/sources.md#itoi1993caps), [Ciccone et al. 2000, abstract](../appendix/sources.md#ciccone2000), [Nourissat et al. 2024](../appendix/sources.md#nourissat2024)), with no factor.
- The sheet wrinkles rather than carrying compression, and slides on the head.
- It is built in Moore's strain-free posture. Each meridian has the slack the lines' measured taut postures give it, and the sheet is bowed out until the joint holds the 23.15 mL measured by MR arthrography in 21 people ([Güçlü et al. 2024](../appendix/sources.md#guclu2024)).

It meets Moore's point without a fit: 3 N·m at 49° against 52 to 57°. But it fails everywhere else, too stiff in the other way:
- With the arm at the side it holds 26 N·m against turning;
- it has no slack range with the arm down;
- its range at 30° is 37° against 140 ± 31°.

A sheet with the same stiffness in every direction resists the twist the capsule goes through between postures. The real capsule is folded where it is slack, and its fibres run in set directions. Neither is in this sheet. So the membrane stays off (`[girdle.capsule_membrane]`), and the lines stay, flagged, until the capsule's fibre directions and its inflated shape are measured.

- **Predict, then check.** Will a sheet built to be just slack at one posture be slack at another? Here it is not: at 30° of abduction it stores 0.04 J, at rest 12 J.

## The capsule with fibres (2 December 2026)

Capsule round C2 gave the membrane fibres, to see whether that is what the isotropic sheet lacked.

**What changed.** The capsule's bands run between their measured attachments on the glenoid and the humerus. Tissue cut along the bands' axes is stiffer than tissue cut across them: 3.3 times in the pouch below the joint and 4.8 times behind it ([Moore et al. 2004, abstract](../appendix/sources.md#moore2004); [Moore et al. 2005, abstract](../appendix/sources.md#moore2005)). The new sheet keeps each region's measured law along the bands and divides it by that ratio across them.
- It is built where the capsule has fewest folds: 30° of abduction, neutral rotation ([Kim et al. 2025](../appendix/sources.md#kim2025capsule)).
- Each band's line from the glenoid to the humerus there takes the lines' measured rest length. Nothing is fitted.
- The joint's volume then comes out at 26.5 mL. The measured volume, 23.15 ± 3.48 mL, is no longer an input: it is a check, and it passes.

**What it does.**
- It meets Moore's point: 3 N·m at 47°.
- It holds a fifth of the isotropic sheet's moment with the arm at the side, 5.4 N·m. The lines hold nothing there, and the check asks for less than 0.05.
- With the arm down it now has a slack range, but one a third as wide as measured: 37° in all against 118 ± 22°.
- Eight of Southgate's twelve readings still fail, as many as the lines'.

These numbers are read on the committed sheet of 72 × 18 cells (2,592 triangles). Refined three times, the sheet converges at second order, and the limit estimated from the four meshes is 5.02 N·m at 54.7° (5.80 on the committed mesh) and 4.53 N·m at rest (5.40); the 3 N·m point moves outward by about 1.3° (derived). No verdict changes.

**Why.** Taken apart, the sheet's fibres carry almost nothing in the middle of the range. They are slack at the bands' measured rest lengths, as a capsule should be. What holds the arm at rest is the tissue across the fibres, resisting the shear that twisting the sleeve imposes. How stiff that tissue is in shear is exactly where the measurements disagree:
- Moore found it a third to a fifth as stiff across the fibres;
- [Rainis et al. 2009, abstract](../appendix/sources.md#rainis2009) found the pouch the same in both directions, and its shear unlike its tension.

Neither abstract gives what the model needs. So the sheet with fibres stays off as well (`[girdle.capsule_membrane.fibre]`), and the lines stay, flagged.

- **Predict, then check.** If the fibres were the whole capsule, would the arm be silent at rest? Here, yes: the fibres alone hold 0.003 N·m at 30° of outward turning with the arm down. The sheet as built holds 3.6 N·m.
