# Scaling a skeleton to a person

**The question.** Given only a person's height and mass, what are the lengths, masses and rotational inertias of the parts of their arm?

The equations of the last chapter need a mass, a centre of mass and an inertia for every moving part. We cannot take a living arm apart to weigh it. What we can do is use measurements made on groups of people, expressed as proportions, and scale them. Every simulated arm in the rest of the book is built this way.

By the end you will be able to turn a height and a body mass into the numbers the simulator needs, and you will know how far to trust them.

## Segments

A **segment** is the part of a limb between two joints, treated as one rigid body: bone, muscle, fat and skin together. The arm has three: the upper arm from shoulder to elbow, the forearm from elbow to wrist, and the hand.

**Stature** is standing height.

## What was measured

The values used here come from a study of living young adults. Zatsiorsky and his colleagues measured 100 men and 15 women with a gamma-ray scanner, which finds the mass of each segment in a living person. Their subjects were Russian, with mean ages of 24 and 19 years, and most were students of physical education. De Leva later re-expressed the results relative to the centres of the joints, which is what a simulator needs ([de Leva 1996](../appendix/sources.md#deleva1996), page 1224 and table 4).

For each segment the table gives four kinds of number:

- its mean **length** in the group;
- its **mass** as a percentage of body mass;
- the position of its **centre of mass**, as a percentage of its length measured from its upper joint;
- three **radii of gyration**, as percentages of its length.

A **radius of gyration** is the distance from an axis at which a single point, holding all of a body's mass, would have the body's rotational inertia about that axis. If the radius is $k$, the inertia is $m k^2$. It packs an inertia into a length, which can then be scaled like any other length.

| | Men (100; 1.741 m, 73.0 kg) | | | Women (15; 1.735 m, 61.9 kg) | | |
|---|---|---|---|---|---|---|
| | Upper arm | Forearm | Hand | Upper arm | Forearm | Hand |
| Mean length (mm) | 281.7 | 268.9 | 86.2 | 275.1 | 264.3 | 78.0 |
| Mass (% of body mass) | 2.71 | 1.62 | 0.61 | 2.55 | 1.38 | 0.56 |
| Centre of mass (% of length from the upper joint) | 57.72 | 45.74 | 79.00 | 57.54 | 45.59 | 74.74 |
| Radius of gyration, side-to-side axis (% of length) | 26.9 | 26.5 | 51.3 | 26.0 | 25.7 | 45.4 |
| Radius of gyration, front-to-back axis (% of length) | 28.5 | 27.6 | 62.8 | 27.8 | 26.1 | 53.1 |
| Radius of gyration, long axis (% of length) | 15.8 | 12.1 | 40.1 | 14.8 | 9.4 | 33.5 |

The hand is measured from the wrist to the knuckle of the middle finger. Each radius is about an axis through the segment's own centre of mass; the side-to-side axis is the one the elbow bends about. The figures in brackets are each group's size, mean stature and mean body mass.

## The recipe

For a person of stature $H$ and body mass $M$:

1. **Length.** $L = H \times (\text{group's mean length} \div \text{group's mean stature})$. The source gives lengths, so the proportion is ours: for men, $281.7 \div 1741 = 0.1618$ for the upper arm, 0.1545 for the forearm and 0.0495 for the hand.
2. **Mass.** $m = M \times \text{mass percentage}$.
3. **Centre of mass.** Its distance from the upper joint is $L \times \text{percentage}$.
4. **Inertia.** About each axis through the centre of mass, $I = m\,(L \times \text{radius percentage})^2$ ([de Leva 1996](../appendix/sources.md#deleva1996), page 1229).

The recipe assumes that a taller person is the same shape, only larger, and that a heavier person carries the extra mass in the same proportions. Both are approximations.

## A worked example

A man 1.75 m tall with a mass of 70 kg. The inertia is about the side-to-side axis.

| Segment | Length (m) | Mass (kg) | Centre of mass from upper joint (m) | Inertia (kg·m²) |
|---|---|---|---|---|
| Upper arm | $1.75 \times 0.1618 = 0.2832$ | $0.0271 \times 70 = 1.897$ | $0.5772 \times 0.2832 = 0.1634$ | $1.897 \times (0.269 \times 0.2832)^2 = 0.01101$ |
| Forearm | $1.75 \times 0.1545 = 0.2703$ | $0.0162 \times 70 = 1.134$ | $0.4574 \times 0.2703 = 0.1236$ | $1.134 \times (0.265 \times 0.2703)^2 = 0.00582$ |
| Hand | $1.75 \times 0.0495 = 0.0866$ | $0.0061 \times 70 = 0.427$ | $0.7900 \times 0.0866 = 0.0685$ | $0.427 \times (0.513 \times 0.0866)^2 = 0.00084$ |

**Joining the forearm and hand.** With the wrist held straight they move as one body, and [Bones as rigid bodies](rigid-body.md) tells us how to combine them. The mass is $1.134 + 0.427 = 1.561$ kg. The hand's centre of mass is $0.2703 + 0.0685 = 0.3388$ m from the elbow (0.3387 m before rounding), so the joint centre of mass is at

$$ \frac{1.134 \times 0.1236 + 0.427 \times 0.3388}{1.561} = 0.1825 \text{ m} $$

from the elbow. The parallel-axis rule moves each inertia to the elbow:

$$ (0.00582 + 1.134 \times 0.1236^2) + (0.00084 + 0.427 \times 0.3388^2) = 0.0730 \ \text{kg}{\cdot}\text{m}^2 $$

and back to the joint centre of mass: $0.0730 - 1.561 \times 0.1825^2 = 0.0210$ kg·m². These are the numbers used in [The equations of a moving chain](chain-dynamics.md) and in the next chapter.

**A consequence you can time.** Hold the whole arm straight and let it swing from the shoulder. If its mass is $m$, its centre of mass is $d$ below the shoulder and its inertia about the shoulder is $I$, then for a small angle $\theta$ gravity's torque is close to $-m g d\,\theta$, so $I\ddot\theta = -m g d\,\theta$. The swing $\theta = A\sin(\sqrt{m g d / I}\;t)$ satisfies this, as differentiating it twice shows, and it repeats every

$$ T = 2\pi\sqrt{\frac{I}{m g d}} $$

For this arm $m = 3.458$ kg, $d = 0.2999$ m and $I = 0.4211$ kg·m², giving $T = 1.278$ s. Body mass multiplies $I$ and $m$ alike and cancels. Stature does not cancel: $I$ grows as length squared and $d$ as length, so the period grows as the square root of stature.

## Try it

<kenoma-lab name="segment-scaling"></kenoma-lab>

1. **Check the worked example.** At 1.75 m and 70 kg the readouts match the table, and the swing period reads 1.278 s. The lab shows three decimals, and inertias in thousandths of a kg·m²: 11.01, 5.818 and 0.844.
2. **Become the average.** Set 1.74 m and 73 kg. The solid arm is now almost exactly the pale one, which is the group's average man.
3. **Predict, then check.** Raise the body mass to 105 kg, half as much again. Which readouts change? Every mass and inertia grows by half; no length changes; the period does not change. Press **Play**: the arm swings exactly as before.
4. **Predict, then check.** Return to 70 kg and set the stature to 1.96 m. The upper arm lengthens to 0.317 m, each inertia grows by a quarter, and the period rises to 1.353 s. Press **Play** and watch the solid arm fall behind the pale one.
5. **Change the group.** Choose the women's proportions at the same height and mass. The forearm's mass falls from 1.134 kg to 0.966 kg.

## Check against measurement

A second study measured the same quantities in a different way on different people. Clauser, McConville and Young dissected the bodies of 13 men aged 28 to 74, mean 49, and weighed each segment ([Clauser et al. 1969](../appendix/sources.md#clauser1969), tables 8, 19, 21 and 22).

| Segment mass (% of body mass) | Living young men, mean | Male cadavers, mean | Cadavers, standard deviation | Cadavers, lowest to highest |
|---|---|---|---|---|
| Upper arm | 2.71 | 2.63 | 0.22 | 2.2 to 3.1 |
| Forearm | 1.62 | 1.61 | 0.15 | 1.4 to 1.9 |
| Hand | 0.61 | 0.65 | 0.08 | 0.5 to 0.8 |

The **standard deviation** is the typical distance of one individual's value from the group's mean. The two means agree to within the spread of the second study, which is reassuring about the averages. The spread itself is the important part. The standard deviation is 8 to 12 % of the mean, and among only thirteen men the lightest and heaviest segments differed from the mean by 13 to 23 %. So for any one person, a segment mass taken from these averages is likely to be wrong by something like a tenth, and occasionally by a fifth. Inertias, which also depend on the square of a length, are less certain still.

The choice of group matters too. De Leva reports that segment data from cadavers of older men, applied to young athletes, misplaced the whole body's centre of mass by 38 to 53 mm on average, where the living-subject data behind this chapter's table misplaced it by 16 mm or less ([de Leva 1996](../appendix/sources.md#deleva1996), page 1224).

Other studies place two of the centres of mass nearer the upper joint. In 41 living men of 65 to 86, imaged by **dual-energy X-ray absorptiometry** (DXA), a scan that passes X-rays of two energies through the body and, from how much of each is absorbed, tells bone, lean tissue and fat apart at each point, the upper arm's centre of mass lay 13 % of de Leva's distance nearer the shoulder than his figures predicted for the same men ([Chambers et al. 2011](../appendix/sources.md#chambers2011)). In 215 young Japanese athletes the forearm's lay 41.5 % of the way from elbow to wrist ([Ae et al. 1992](../appendix/sources.md#ae1992)). The arm model of the later parts uses 50.1 % for the upper arm, de Leva's 57.72 % moved by that 13 %, and 42.9 % for the forearm, the two young groups' figures weighted by their numbers. It keeps de Leva's masses and radii of gyration.

## What this model leaves out

- **The individual.** These are averages of fit young adults from one country. They are a poorer guide for children, the old, the very lean or the very heavy, and the women's figures rest on fifteen people.
- **Shape that changes with size.** People are not scaled copies of one another.
- **Segments that are not rigid.** Muscle moves on bone. Part 6 treats the soft tissue separately.

The scaling is `crates/biomech/src/anthropometry.rs`, and the table's values are stored with their page references in `models/anthropometry/segments.toml`.

## Summary

- Published body-segment data give each segment's length, mass fraction, centre of mass and radii of gyration for a measured group.
- Length scales with stature and mass with body mass; inertia is $m(kL)^2$ and scales with both.
- The forearm and hand of a 1.75 m, 70 kg man together have a mass of 1.561 kg, centred 0.1825 m from the elbow, with an inertia of 0.0730 kg·m² about it.
- Individuals differ from the averages by roughly a tenth in segment mass.

**Next:** with real numbers in hand we can build [a first arm](first-arm.md) and ask what it takes to lift something.
