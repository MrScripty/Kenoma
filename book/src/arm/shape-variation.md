# One muscle, many people

**The question.** A muscle described by a few numbers can be changed one number at a time. Which numbers differ from person to person, how much, and what data say how to set them?

[Fitting the arm to a person](scaling.md) scaled the whole arm by two ratios, stature and body mass, and found that what it leaves out, each person's own muscles, is what matters most for strength. The swept shapes of [A muscle from a few numbers](../shapes/swept-sections.md) have handles that the atlas surfaces lack: a length, a mean radius at each place, the place of the widest section. This chapter asks what each handle should be set to for someone who is not the atlas man, and how far the published data can take it.

By the end you will be able to set a swept muscle to a measured volume by hand, say what a shape model is and what it would add, and say how close a muscle shaped without images of the person can be expected to come.

## Two ways to describe how people differ

**Named parameters.** Give the muscle a few numbers that mean something on their own: its length, its volume, where its attachments lie on the bones, how thick it is in front of the humerus. Each can be measured in a person, or predicted from their age, sex and size, and set directly. A swept shape has them built in: the length is the axis, the volume is Cavalieri's integral of the sections, and the sections' mean radii set the volume without changing anything else about their shape.

**Shape modes.** Collect the same muscle from many people, each described by the same list of numbers, for example the corners of one mesh fitted to every person's muscle. The **mean shape** is the average of the lists. Each person differs from it by a list of differences, and those differences are not independent: a muscle that is wide is usually also thick. **Principal component analysis** finds the few directions in which the lists differ most, the **shape modes**, in order: the first mode is the single pattern of change that accounts for the largest share of the differences between people, the second the largest share of what is left, and so on. A person's muscle is then the mean shape plus a few modes, each with its own weight. A **statistical shape model** is the mean shape and its modes.

## What the data give for each

**Volume.** Every elbow flexor's volume has been measured by MRI in young and older adults, the older adults by sex.

| Muscle | Atlas | Young adults, 5 women and 5 men ([Holzbaur et al. 2007](../appendix/sources.md#holzbaur2007vol)) | Older adults ([Vidt et al. 2012](../appendix/sources.md#vidt2012)): all 18; 10 men; 8 women |
|---|---|---|---|
| Biceps, both heads | 169.5 cm³ | 143.7 ± 68.7 cm³ | 142.8 ± 50.6; 178.7 ± 37.5; 97.9 ± 16.5 cm³ |
| Brachialis | 76.7 cm³ | 143.7 ± 63.7 cm³ | 96.7 ± 25.1; 111.0 ± 20.0; 78.9 ± 19.0 cm³ |
| Brachioradialis | 79.1 cm³ | 65.1 ± 36.0 cm³ | 41.7 ± 16.5; 54.2 ± 9.2; 26.1 ± 6.8 cm³ |

(Each entry is a mean ± a standard deviation. The atlas volumes include the tendons.)

The spread between people is large: in the young adults the standard deviation is nearly half the mean for each muscle. The **volume fraction**, a muscle's share of the volume of all the arm's muscles in the same person, varies much less. For the biceps it was 5.6 % with a standard deviation of 0.5 %, for brachialis 5.7 ± 0.7 % and for brachioradialis 2.5 ± 0.5 % ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)). People differ mostly in how much muscle they have, and less in how it is shared out.

The volume of the elbow flexors has also been predicted from simpler measurements: in 147 men and women aged 19 to 77, an equation from the muscle's thickness measured by ultrasound, the arm's length, age and sex was fitted to MRI volumes ([Akagi et al. 2010](../appendix/sources.md#akagi2010); only the abstract was read for this book).

**Length and attachments.** Lengths scale with the bones, as in [Fitting the arm to a person](scaling.md). Where the muscles attach has been measured in cadavers, and the arm model places its attachments from those studies ([Tissue pulling on bone](../tissue/attachment.md)).

**The shape of the sections.** Here the data run out. Profiles of the cross-sectional area along the biceps, brachialis and brachioradialis have been measured by MRI in 21 adults, but are published as graphs, without the outlines of the sections ([Kobayashi et al. 2026](../appendix/sources.md#kobayashi2026)). An open ultrasound data set has outlines of the biceps in eleven people at four elbow angles and five loads, predicted by a trained network; between scans of one person, the biceps' volume, which cannot change, scatters by 12 to 17 %, which is the precision of those outlines ([OpenArm 2.0](../appendix/sources.md#openarm_simtk)).

**Shape modes.** No statistical shape model of any arm muscle has been found. Models exist for the calf: for the three muscles of the calf in 36 adults, the first mode, mostly width and thickness, was reported to account for 27 to 42 % of the differences in shape, and the first ten modes for 69 to 79 %, with age and sex showing in the first two ([Lindemann et al. 2025](../appendix/sources.md#lindemann2025), read in a summary of its abstract); others model soleus in children with cerebral palsy ([Bin Ghouth et al. 2022](../appendix/sources.md#binghouth2022)) and the shape and fibre directions of the medial gastrocnemius together ([Bin Ghouth et al. 2025](../appendix/sources.md#binghouth2025)). The largest collection of segmented arm muscles found holds the upper arms of 88 young men, segmented from MRI into 22 bones and muscles ([Fukuda et al. 2024](../appendix/sources.md#fukuda2024)); its data are available only on request. A shape model of the arm's muscles would have to be built from a set like that.

## Setting a swept muscle to a measured volume

Multiply every coefficient of every section of a swept shape, $a_0$ and all the $a_k$ and $b_k$, by one factor $s$. Each section keeps its shape and grows by $s$ in every direction across the muscle, so its area grows by $s^2$:

$$ A' = \pi (s a_0)^2 + \frac{\pi}{2}\sum \bigl((s a_k)^2 + (s b_k)^2\bigr) = s^2 A $$

By Cavalieri's rule the volume grows by $s^2$ too, since the length is unchanged. To reach a target volume $V'$ from a volume $V$,

$$ s = \sqrt{V'/V} $$

In words: **to give a swept muscle a measured volume at its own length, scale its sections by the square root of the ratio of the volumes.**

### Worked by hand: the atlas brachialis

The atlas brachialis encloses 76.7 cm³.

| Target | Ratio of volumes | Scale of the sections, $s$ |
|---|---|---|
| Young adults' mean, 143.7 cm³ | $143.7 / 76.7 = 1.874$ | $\sqrt{1.874} = 1.369$ |
| Older men's mean, 111.0 cm³ | $111.0 / 76.7 = 1.447$ | $1.203$ |
| Older women's mean, 78.9 cm³ | $78.9 / 76.7 = 1.029$ | $1.014$ |

The young adults' mean asks for sections more than a third larger in every direction. Whether the real difference is in width, in thickness, in length or in all three is what a shape model would say, and none exists for this muscle; scaling every direction across the muscle alike is a choice, not a measurement.

The same scale changes the muscle's strength. A muscle's maximum isometric force is its volume times its specific tension divided by its optimal fibre length ([What a muscle is](../muscle/anatomy.md)). At the same fibre length, the brachialis set to the young adults' mean volume is $1.874$ times as strong as the atlas brachialis, and the share of the elbow flexors' strength that brachialis carries changes with it.

## Try it by hand

1. **Check the worked example.** Scale a section of the oval of [A muscle from a few numbers](../shapes/swept-sections.md), $12 + 3\cos 2\theta$ mm with an area of 466.53 mm², by $s = 1.369$. Its coefficients become $12 \times 1.369 = 16.43$ mm and $3 \times 1.369 = 4.11$ mm, and its area grows by $s^2 = 1.874$, to $1.874 \times 466.53 = 874.1$ mm².
2. **Predict, then check.** By what factor must the atlas brachioradialis, 79.1 cm³, be scaled to reach the older women's mean of 26.1 cm³? The ratio is 0.330 and $s = 0.574$: its sections must shrink to less than three fifths of their size in every direction.
3. **Fractions against volumes.** Take a person whose arm muscles total 2,000 cm³. With the young adults' mean fractions, the biceps, brachialis and brachioradialis would be 112, 114 and 50 cm³. Compare these with the spread of the volumes in the table: a fraction of an individual's total is a narrower guess than a population's mean volume, if the total is known.

## How close can a muscle come without images?

One study measured how far a generic muscle fitted to a person lands from that person's real muscle, step by step, in seven people's hips and thighs against outlines drawn by experts on their MRI ([Gilles & Magnenat-Thalmann 2010, Table 3](../appendix/sources.md#gilles2010)). The mean distances:

| What the generic muscles were fitted with | Mean distance |
|---|---|
| The attachments only | 24.7 mm |
| Also bent with the joints | 5.75 mm |
| Also the shape parameters of a generic model | 5.48 mm |
| Also kept from overlapping their neighbours | 3.79 mm |
| Also pulled onto the person's images | 1.58 mm |

Everything above the last row uses no picture of the person's muscles. So a muscle shaped from the attachments, a measured or predicted volume and its neighbours can be expected to sit some 4 to 6 mm from the real one on average, and only images bring it within 1 to 2 mm. That is a judgement from hip and thigh muscles; no such study of the arm was found.

## Whose shape is it?

A remeshed or smoothed copy of an atlas surface is an adaptation of the atlas and keeps its licence, Creative Commons Attribution ([BodyParts3D licence](../appendix/sources.md#bodyparts3d-licence)). A shape built from published measurements, with the atlas as one reference among other data, is the project's own. A swept muscle set to measured volumes and sections is of the second kind; one fitted only to the atlas surface is of the first. The project's data policy is to gather every measurement, record who was measured (age, sex, size, method) beside each, and build one best-informed shape from them; shaping the arm to a particular person is prepared for by those records and not built.

## What this model leaves out

- **Personalisation itself.** No model in this book is shaped to a person; the scaling of [Fitting the arm to a person](scaling.md) is the only fitting done.
- **Where the extra volume goes.** Scaling every section alike is a choice; it has not been compared with measured shapes.
- **Shape modes of any arm muscle.** None exists in the literature found.
- **Change with age, training and use.** Twelve weeks of training raised the biceps' largest section from about 7.2 to about 8.6 cm² without moving it along the muscle ([Kobayashi et al. 2026](../appendix/sources.md#kobayashi2026), read from a graph); nothing in the model changes with training.
- **Fat, fascia and skin**, which also differ from person to person, are not built; [What the model leaves out](limits.md) lists them.

## Summary

- People can be described by named parameters (length, volume, attachments) or by shape modes, the main patterns of difference found by principal component analysis.
- Volumes of the elbow flexors are measured, by age and by sex; their spread is nearly half the mean, while each muscle's share of the arm's muscle varies far less.
- A swept muscle is set to a volume $V'$ by scaling its sections by $\sqrt{V'/V}$: 1.369 to take the atlas brachialis to the young adults' mean.
- No shape model of an arm muscle exists; the section's shape cannot yet be personalised.
- Without images of the person, a fitted muscle can be expected to lie some 4 to 6 mm from the real one, judging by hip and thigh muscles.

**Next:** [Bones from CT scans: one bone, many people](bone-shapes.md) builds what this chapter could not find for muscles: a mean shape and its modes, for the arm's long bones.
