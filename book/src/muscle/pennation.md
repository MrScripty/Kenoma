# Fibres at an angle

**The question.** In many muscles the fibres do not run along the line of pull but slant across it. What does the slant buy, and what does it cost?

So far a fibre's force has been the muscle's force. In a muscle with slanted fibres only part of each fibre's force pulls on the bone, the fibres are shorter than the muscle, and they move more slowly than it does. The simulator has to convert between what the fibres do and what the tendon feels, at every step.

By the end you will be able to find the angle of the fibres at any muscle length, and the share of their force that reaches the tendon.

## What pennation is

In the muscles we have drawn so far, the fibres run straight from one tendon to the other. In many muscles they do not. The tendon spreads into a broad sheet inside the muscle or on its surface, called an **aponeurosis**, and the fibres run obliquely from one sheet to another, side by side, like the barbs on one side of a feather. Such a muscle is **pennate**, and the angle between its fibres and the line of pull of its tendon is the **pennation angle**, $\alpha$ (the Greek letter alpha) ([Herbert & Gandevia 1995, Introduction](../appendix/sources.md#herbert1995); [Murray et al. 2000, Methods](../appendix/sources.md#murray2000)).

## Why slant the fibres?

Two facts from the earlier chapters pull in opposite directions.

- Force comes from fibres side by side. A muscle's maximum force goes with its **physiological cross-sectional area** (PCSA), its volume divided by its optimal fibre length.
- Range and speed come from sarcomeres end to end. The length over which a fibre can produce active force, and its greatest shortening speed, both go with its optimal fibre length ([Murray et al. 2000, Introduction](../appendix/sources.md#murray2000)).

For a fixed volume of muscle, PCSA is volume divided by fibre length. Halve the fibre length and there is room for twice as many fibres side by side: twice the force, half the range. Short fibres cannot reach from one end of a long muscle to the other, so they are laid at a slant between two sheets of tendon. Pennation is how a muscle is packed with many short fibres.

Two forearm muscles that cross the elbow show the trade ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)):

| Muscle | Optimal fibre length | PCSA | Pennation angle | Volume (length × PCSA) |
|---|---|---|---|---|
| Brachioradialis | 17.7 cm | 1.2 cm² | 0° | 21 cm³ |
| Pronator teres | 5.5 cm | 2.8 cm² | 13° | 15 cm³ |

The pronator teres is the smaller muscle, yet it has more than twice the cross-section, and so more than twice the force. Its fibres are a third as long, so its working range is a third as large.

### Two kinds of cross-section

Cut straight across a muscle, at right angles to its length, and measure the area of the cut: that is the **anatomical cross-sectional area**, the area seen in a scan. In an ideal muscle whose fibres all run straight from one end to the other, the cut passes through every fibre once; real muscles fall short of that even when their fibres are straight, because fibres begin and end along the muscle ([What a muscle is](anatomy.md)). In a pennate muscle it misses many fibres and passes through the rest at a slant. The physiological cross-sectional area is defined to count every fibre: it stands for the sum of the cross-sections of all the fibres, and it is almost never equal to an area seen in any single slice ([Lieber & Fridén 2000, p. 1650](../appendix/sources.md#lieber2000)). It is computed, not seen: volume, or mass divided by density, over fibre length.

Published definitions differ in one detail: some multiply by the cosine of the pennation angle and some do not. The values used in this book do not ([Murray et al. 2000, Methods](../appendix/sources.md#murray2000)). When taking a PCSA from a paper, check which was done.

## Only part of the force reaches the tendon

A fibre pulls along its own length. The tendon can only be pulled along its length. From [the chapter on vectors](../math/vectors.md), a force $F$ at an angle $\alpha$ to a line has a component $F\cos\alpha$ along the line and $F\sin\alpha$ across it. So

$$ F_T = F\cos\alpha $$

In words: **the force on the tendon is the fibre force times the cosine of the pennation angle.** $F_T$ is the force along the tendon and $F$ the force along the fibres, both in newtons. The other component, across the tendon, presses the two tendon sheets toward each other and is resisted inside the muscle. It does not pull on the bone.

For small angles the loss is small: $\cos 13° = 0.974$. At 30° it is 0.866.

## The angle changes as the muscle shortens

The pennation angle is not fixed. When a pennate muscle shortens, its fibres swing to a steeper angle. The simulator describes this with the simplest model that captures it, the **constant-thickness model** ([De Groote et al. 2016, equations 5–6](../appendix/sources.md#degroote2016)). It assumes that the fibres are straight and parallel, and that the two tendon sheets stay parallel and the same distance apart. That distance is the **thickness** of the belly, $w$.

**Step 1: thickness.** A fibre of length $l$ at angle $\alpha$ spans the gap between the sheets, so by the definition of the sine, $w = l\sin\alpha$. At the optimal fibre length $l_0$ the angle has a known value $\alpha_0$, so

$$ w = l_0 \sin\alpha_0 $$

**Step 2: the angle at any fibre length.** The thickness does not change, so $l\sin\alpha = l_0\sin\alpha_0$, and

$$ \sin\alpha = \frac{l_0\sin\alpha_0}{l} = \frac{\sin\alpha_0}{\widetilde l} $$

In words: the sine of the angle is inversely proportional to the fibre length. Shorter fibres, steeper angle.

**Step 3: the length of the belly along the tendon.** The fibre is the long side of a right-angled triangle whose other sides are the thickness $w$ and the length of the belly along the tendon, $l_B$. By Pythagoras,

$$ l_B = l\cos\alpha = \sqrt{l^2 - w^2} \qquad\text{and, the other way round,}\qquad l = \sqrt{l_B^{\,2} + w^2} $$

The simulator uses the second form: it knows how much room the skeleton leaves for the belly, and finds the fibre length and then $\cos\alpha = l_B / l$.

**Step 4: speeds.** Differentiate $l^2 = l_B^{\,2} + w^2$ with respect to time, remembering that $w$ is constant: $2\,l\,\dfrac{dl}{dt} = 2\,l_B\,\dfrac{dl_B}{dt}$, so

$$ \frac{dl}{dt} = \cos\alpha\;\frac{dl_B}{dt} $$

In words: the fibres change length more slowly than the belly does, by the same cosine. Slanted fibres lose a little force and gain a little by working at lower speed, where the speed factor is higher.

## A worked example

The pronator teres: $l_0 = 5.5$ cm, $\alpha_0 = 13°$, PCSA 2.8 cm². With 140 N/cm², $F_0 = 392$ N. The muscle is fully active and held still.

| Quantity | At optimal fibre length | Belly shortened by 2.3 cm |
|---|---|---|
| Thickness $w$ | $5.5 \times \sin 13° = 1.237$ cm | 1.237 cm |
| Belly length $l_B$ | $5.5 \times \cos 13° = 5.359$ cm | $5.359 - 2.3 = 3.059$ cm |
| Fibre length $l$ | 5.5 cm | $\sqrt{3.059^2 + 1.237^2} = 3.300$ cm |
| $\widetilde l$ | 1 | 0.600 |
| $\cos\alpha$, $\alpha$ | 0.974, 13.0° | $3.059 \div 3.300 = 0.927$, 22.0° |
| Fibre force | $392 \times (1 + 0.018) = 399.1$ N | $392 \times (0.302 + 0.001) = 118.8$ N |
| Force along the tendon | $399.1 \times 0.974 = 388.9$ N | $118.8 \times 0.927 = 110.1$ N |

Shortening the belly by 2.3 cm shortened the fibres by 2.2 cm and swung them from 13° to 22°. Most of the lost force is due to the length factor; the cosine took 2.6 % at first and 7.3 % at the end.

## Try it

The lab shows the belly of the pronator teres between its two tendon sheets. The lower sheet is fixed; the upper one runs on into the tendon. **Play** shortens the belly slowly.

<kenoma-lab name="pennation"></kenoma-lab>

1. **Check the worked example.** With the default settings the angle is 13.0°, the thickness 12.4 mm, the belly 53.6 mm, the fibre force 399.1 N and the force along the tendon 388.9 N.
2. **Predict, then check.** Set the belly shortening to 23 mm. What angle do you expect? The fibres are at 0.6 of their optimal length and 22.0°; the forces are 118.8 N and 110.1 N.
3. **Watch the fibres swing.** Set the shortening back to 0 and press **Play**. The thickness stays the same while the angle grows.
4. **Straight fibres.** Set the angle at optimal length to 0°. The two arrows become one: all the fibre force reaches the tendon, and the belly has no thickness in this model.
5. **A steep muscle.** Set 30°. At optimal length 86.6 % of the fibre force reaches the tendon. Predict whether the share rises or falls as the belly shortens, then press **Play**.
6. **Where arm muscles sit.** The markers on the angle plot are the angles measured in cadavers for the elbow muscles listed below, at their optimal lengths; four of them share the marker at 0°. None is above 13°.

## Check against measurement

**Angles in cadavers.** In ten cadaver arms the pennation angles at optimal length were: brachioradialis, both heads of the biceps and brachialis 0°; extensor carpi radialis longus 1 ± 2°; triceps lateral head 8 ± 2°; triceps long head 10 ± 3°; pronator teres 13 ± 6° ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)). With these values the cosine costs an elbow muscle under 3 % of its force at optimal length.

**Angles in living muscle.** Ultrasound in eight volunteers gave a different picture of the brachialis. Relaxed, its fibres lay at 9.0 ± 2.0°, not 0°. In a maximal effort with the elbow held at a right angle they swung to between 22° and 30°, mean 24.7 ± 2.4° ([Herbert & Gandevia 1995, Summary](../appendix/sources.md#herbert1995)). At 24.7° the cosine is 0.909, a loss of 9 %.

**The constant-thickness model against that measurement.** The same authors tested this very model. Starting from 9.1°, fibres that shorten by 30 % should, by Step 2, reach $\sin\alpha = \sin 9.1° / 0.7$, which is 13.1°: a gain of 4°. They measured a gain of 15°. To produce that on this model the fibres would have to shorten by 61 %, which the authors call impossibly large ([p. 530](../appendix/sources.md#herbert1995)). They also saw why the model fails: the muscle became thicker as it contracted. The constant-thickness model underestimates how far fibres rotate, in this muscle by a factor of about four.

## What this model leaves out

- **Thickening.** A real belly bulges when it shortens, and its tendon sheets move apart. A model in which muscle keeps its volume is built in the later part of the book on deformable tissue.
- **Curved and varied fibres.** Here every fibre is straight and at the same angle. Real muscles have fibres at several angles, and fibres that curve as the muscle contracts ([Lieber & Fridén 2000, p. 1648](../appendix/sources.md#lieber2000); [Herbert & Gandevia 1995, p. 530](../appendix/sources.md#herbert1995)).
- **Stretch of the tendon sheets.** The sheets are rigid here. The tendon outside the belly becomes a spring in [Tendon: a stiff spring in series](tendon.md); the sheets inside it never do.
- **The skeleton.** What sets the room available for the belly is the position of the bones, which enters in [Stage 1: a muscle straight onto bone](muscle-on-bone.md).

## Summary

- A pennate muscle packs many short fibres at a slant between sheets of tendon: more force for its volume, less range and speed.
- Physiological cross-sectional area, volume over fibre length, counts every fibre; a slice across the muscle does not.
- Only the component along the tendon pulls on the bone: $F_T = F\cos\alpha$.
- With constant thickness $w = l_0\sin\alpha_0$, the angle follows from $\sin\alpha = \sin\alpha_0/\widetilde l$, and fibre speed is belly speed times $\cos\alpha$.
- Arm muscles have small angles in cadavers, 0° to 13°, but living brachialis reached about 25° in a maximal effort, far more than the model predicts.

**Next:** the fibre model is attached to the forearm for the first time: [Stage 1: a muscle straight onto bone](muscle-on-bone.md).
