# Holding tendons down: retinacula

**The question.** Why must the tendons that cross the wrist be held against the bones, and what happens to a tendon's leverage when nothing holds it?

[Leverage: moment arms and wrapping paths](moment-arms.md) let a muscle's path bend round a bone, and showed that a path that leaves its bone runs straight. At the wrist that is not what happens in life. Bend your wrist back hard and look at the back of your hand: the tendons stay close to the bones, and they do not lift up into a bridge across the bend. Bands of tough tissue hold them there. A simulator that lets them lift off gives the wrist's muscles leverage they do not have, and so strength they do not have.

By the end you will be able to work out the moment arm of a tendon held on a curve and of one left free to cut across it, and say why the held one behaves like a rope on a pulley.

## The idea, in small steps

**What holds the tendons.** A **retinaculum** is a band of dense connective tissue that runs across a group of tendons and fastens to the bones on either side, holding the tendons against the bones as they pass a joint. The wrist has two:

- The **extensor retinaculum** crosses the back of the wrist. It is about 30 mm wide from the radius toward the hand, reaching from about 24 mm above the tip of the radius to about 6 mm beyond it ([Azad et al. 2022, abstract](../appendix/sources.md#azad2022)), and about 1.7 mm thick ([Massaki et al. 2013, abstract](../appendix/sources.md#massaki2013)). Walls of tissue run from it down to the radius and divide the tendons beneath into separate channels ([Taleisnik et al. 1984, abstract](../appendix/sources.md#taleisnik1984)).
- The **flexor retinaculum** crosses the front of the wrist and closes the **carpal tunnel**, the channel between the carpal bones and the band through which the long finger flexors run.

The tendon of flexor carpi radialis, the wrist flexor on the thumb side, has a tunnel of its own, in a groove of the trapezium ([Prantil et al. 2012](../appendix/sources.md#prantil2012)).

**What happens without them.** When a surgeon cuts or removes a retinaculum, the tendons under it lift away from the bones as the wrist bends toward their side. This is called **bowstringing**: the tendon runs straight from where it was last held to where it is next held, like the string of a drawn bow. With the extensor retinaculum removed in cadaver arms, the tendon of extensor carpi radialis brevis bowstrung by 12 mm and the finger extensors by 9 to 61 mm ([Brody et al. 2015, abstract](../appendix/sources.md#brody2015)). With the flexor retinaculum cut, the finger flexors bowstrung 5.4 to 5.5 mm and slid 20 to 25 % further for the same movement ([Kline & Moore 1992, abstract](../appendix/sources.md#kline1992)).

**Why it matters for leverage.** The moment arm of a straight path is the distance from the joint's axis to the line of the path ([Leverage: moment arms and wrapping paths](moment-arms.md)). A tendon that bowstrings moves its line away from the axis, so its moment arm grows. A tendon held against a curved bone keeps the same distance from the axis: the curve's radius.

**A held path is a rope on a pulley.** Picture the tendon held on a circle of radius $r$ (in metres) whose centre is on the joint's axis. Its path has three parts: a straight piece from its first fixed point to where it meets the circle, an arc on the circle, and a straight piece from where it leaves the circle to its second fixed point. If each fixed point is a distance $d$ from the axis, each straight piece is a tangent to the circle, of length

$$t = \sqrt{d^2 - r^2}.$$

In words: the tangent, the radius and the line to the fixed point make a right-angled triangle. When the joint turns by an angle $\Delta\theta$ (in radians), the second point turns with its bone, the two tangents keep their lengths, and only the arc changes, by $r\,\Delta\theta$. The path's length $L$ (in metres) is

$$L = 2t + r\,\alpha,$$

where $\alpha$ is the angle the arc covers. Its rate of change with the joint angle is therefore $r$, and the moment arm, the length lost per radian turned, is the radius:

$$\text{moment arm} = r.$$

In words: a held tendon pulls on the joint as a rope pulls on a pulley wheel, with the same leverage at every angle.

**A free path that lifts off.** A free tendon on the same circle follows the same rule while it touches the circle. But as the joint bends toward the tendon's side, the arc shrinks to nothing, and from then on the path is a straight chord between the two fixed points. Its distance from the axis is then larger than $r$, and grows as the joint bends further. For two points each $d$ from the axis, an angle $\phi$ apart about it, the chord passes the axis at

$$h = d \cos\frac{\phi}{2}.$$

In words: the chord and the two lines to the fixed points make an isosceles triangle, and $h$ is its height. The chord first touches the circle when $h = r$.

A held tendon keeps its arc even when the turn would make it negative: the two tangent points have passed each other, and the arc's length counts backwards. The rule $L = 2t + r\,\alpha$ still holds, and so does a moment arm of $r$.

**Two joints in a row.** The wrist bends at two joints one after the other: the first row of wrist bones turns on the radius, and the hand turns on the row ([The wrist as two rows of bones](../arm/carpus.md)). The curve that holds a tendon is centred on the second joint and carried by the row. About its own axis the held tendon is still a rope on a pulley of radius $r$: both turns wind it on by $r$ per radian. But the row's turn also carries the curve sideways. If the row takes a share $a$ of the wrist's bend, and the centre the row turns about lies a distance $e$ (in metres) across the axis from the curve's centre, the curve moves sideways by $a\,e$ for each radian of bend, and that lengthens or shortens the straight piece from the radius by up to as much. The moment arm about the wrist's angle is then

$$\text{moment arm} = r + a\,e\cos\beta,$$

where $\beta$ is the angle between that sideways carry and the straight piece. In words: the held tendon has the pulley's leverage plus a share of the row's carry, never more than $r + a\,e$. In the model's wrist the row takes $a = 0.61$ of the bend, measured on four-dimensional CT scans of living wrists ([Andreassen et al. 2026, data](../appendix/sources.md#andreassen2026data)), and $e = 1.59$ mm, so the held moment arm never exceeds the radius by more than 0.97 mm. Beside the row, at one joint, $e = 0$ and the moment arm is exactly $r$.

## A worked example

Take a tendon held on a circle of radius $r = 10$ mm with both its fixed points $d = 25$ mm from the axis.

- **Each tangent:** $t = \sqrt{25^2 - 10^2} = \sqrt{525} = 22.9$ mm.
- **Held:** the moment arm is 10 mm at every angle.
- **Free, where it lifts off:** the chord just touches the circle when $25 \cos(\phi/2) = 10$, so $\cos(\phi/2) = 0.4$ and $\phi = 2 \times 66.4° = 132.8°$.
- **Free, bent 42.8° further toward the tendon's side:** now $\phi = 90°$ and $h = 25 \cos 45° = 17.7$ mm. The free tendon has 1.77 times the leverage of the held one.

So a joint that bends 43° past the point where its tendon would leave the bone gives that tendon three quarters more leverage than it has in life, if nothing holds it down.

## Try it

The laboratory shows the arm model's wrist with one tendon drawn. In the model the tendons of extensor carpi radialis longus and brevis, extensor digitorum, extensor indicis, extensor digiti minimi and extensor pollicis longus are held by the extensor retinaculum, flexor carpi radialis by its tunnel, and flexor digitorum superficialis, flexor digitorum profundus and flexor pollicis longus by the flexor retinaculum. Each is held on a cylinder fixed to the radius, whose radius is the tendon's closest approach to the wrist's axis in the atlas. **What holds it at the wrist** cuts the retinaculum: the same tendon on the same cylinder, free to lift off. The faint line is the other case. Negative angles bend the hand back.

<kenoma-lab name="held-tendons"></kenoma-lab>

1. **Check the worked example's idea.** The lab opens on extensor carpi radialis brevis with the hand bent back 45°. Held, its moment arm is 10.7 mm, 1.03 of its 10.4 mm with the wrist straight; the cylinder's radius is 10.8 mm. Cut, the tendon runs straight across the back of the wrist and its moment arm is 18.1 mm, 1.54 times what it was straight.
2. **Why not exactly the radius?** The held moment arm is close to the cylinder's radius but not equal to it, because the cylinder's axis lies a few degrees off the wrist's axis of bending, and the wrist bends at two joints in a row, so the row's turn carries the cylinder sideways. Sweep the wrist with **Play**: the held curve stays within about 3 % of its straight value over 45° either way, near the dashed line of a pulley, and with the hand bent back 60° it rises to 10.8 mm, just under the radius and far below the 0.97 mm the carry could add.
3. **Predict, then check: a flexor.** Choose flexor carpi radialis and bend the hand 40° toward the palm. Predict whether cutting its tunnel will matter. Held, it has 13.7 mm; cut, 18.0 mm.
4. **The other side of the bend.** With extensor carpi radialis brevis, bend the hand toward the palm. The extensor now lies on the outside of the bend, wound on its cylinder, and the cut and held tendons lie almost together. A retinaculum matters only on the inside of a bend.

## Check against measurement

**Constant leverage.** In cadaver wrists the moment arms of the wrist tendons were found consistent through the whole range of motion ([Horii et al. 1993, abstract](../appendix/sources.md#horii1993)). Over 45° of bend toward their own side, the held tendons of the model change their moment arms by 2 to 5 %; the two radial extensors, by 3 and 4 %, inside the 10 % that measured wrists and a published wrist model allow ([Horii et al. 1993, abstract](../appendix/sources.md#horii1993); [Gonzalez et al. 1997](../appendix/sources.md#gonzalez1997)).

**The finger flexors are not pulleys (hand round H2r).** For the long finger flexors under the flexor retinaculum, the measurement is their own tendons' excursion with the retinaculum in place. In four cadaver hands it gives a mean lever of 14.9 mm for flexor digitorum superficialis and 14.8 mm for profundus from the straight wrist to 40° toward the palm, but only 10.3 and 9.3 mm to 40° back ([Rolecki 1978](../appendix/sources.md#rolecki1978); [Armstrong and Chaffin 1978](../appendix/sources.md#armstrong1978) is very probably the same four hands, and the two disagree on which were men's). Bent toward the palm, the tendons ride on the retinaculum's roof, farther from the joint than the carpal floor they lie on when the hand is bent back. One cylinder cannot give two levers, so since hand round H2r the cylinder of these three tendons carries a **cam**: a radius that grows with the wrist's bend toward the palm, within 10° either side of straight (a judged blend), so that the mean lever each way is the measured one. The cam's cylinder stays on the radius, not on the proximal row, so that the row's turn with tilting does not feed it. Measured this way, their moment arms rise 14 to 18 % over 45° toward the palm, outside the 10 % window above. That window was drawn from the wrist's own muscles (Horii's cadavers), so since hand round H2s the finger flexors are held to their own measurement instead, like for like, and the window still holds every other tendon ([Where the model and the measurements disagree](../accuracy/disagreements.md)). The model's own check that a held tendon is a pulley of its cylinder's radius now uses the cam's radius at each angle; the laboratory above draws that radius, which for FDS grows toward the palm. Flexor pollicis longus keeps one radius: its lever has been measured only toward the palm.

**Strength.** With its extensors held, the model bends the hand back with 6.2 N·m at its strongest, with the wrist bent back 10°; ten men measured 7.1 N·m, with a standard deviation of 2.1 N·m ([Delp et al. 1996, Table 1](../appendix/sources.md#delp1996)). Bending toward the palm at 40°, the model gives 19.8 N·m (elbow round E2; 15.7 N·m in the line-model round, before hand round H2r gave the finger flexors their measured wrist levers) against the men's mean curve, 11.1 N·m there with an SD of 3.66 N·m: 2.36 standard deviations above, a failure. The often-quoted 12.2 (3.7) N·m is the mean of each man's own peak, not a value at 40° ([The wrist as two rows of bones](../arm/carpus.md#the-strength-tests-made-like-for-like)). The 6.2 N·m bending back is an earlier round's reading, not re-read since. [Stage 3](whole-arm-1d.md) gives the whole comparison.

**Tendons that stay free of a cylinder.** Three tendons that cross the wrist are not held on a cylinder in the model: extensor carpi ulnaris and the two tendons on the thumb side, abductor pollicis longus and extensor pollicis brevis. They act mostly to tilt the hand sideways. Held on their cylinders, their leverage about that tilt was about half what was measured in cadaver arms (extensor carpi ulnaris 12.2 mm against 23.7 ± 3.3 mm), so their paths bend freely round the side of the wrist. Two of them are instead held at single points where their sheaths hold them, so they are not free either. Extensor carpi ulnaris is held in its groove on the back of the head of the ulna, where its own sheath holds it ([Shoap et al. 2024](../appendix/sources.md#shoap2024); the groove's place from [Nemeth et al. 2015](../appendix/sources.md#nemeth2015)), and over the triquetrum by the retinaculum ([Omokawa et al. 2021](../appendix/sources.md#omokawa2021), abstract). Abductor pollicis longus is held at the styloid of the radius ([The arm, piece by piece](../arm/anatomy.md)). Extensor carpi ulnaris then tilts the hand with 20.2 mm, 1.1 standard deviations short of the measured 23.7 mm ([Garland et al. 2018](../appendix/sources.md#garland2018)). Palmaris longus runs over the flexor retinaculum, not under it, and flexor carpi ulnaris ends on the pisiform bone before the band; both are free too.

## Friction in the sheath

A tendon that slides under a retinaculum slides inside a **tendon sheath**, a sleeve of tissue lined with a slippery fluid. It still has a little friction. Where a rope is pulled round a post, friction makes the tension on one side larger than on the other by a factor that depends only on the friction coefficient and the angle the rope turns through. This is the **capstan relation**: the tension $T_2$ past a turn of $\theta$ radians, with friction coefficient $\mu$ (no unit), is

$$T_2 = T_1\, e^{-\mu\theta}$$

when the rope slides toward the $T_1$ side. In words: every radian of turn takes the same fraction of the tension, so turns add up, and two turns of $\theta_1$ and $\theta_2$ cost as much as one of $\theta_1 + \theta_2$.

The model can add this friction at each held wrap: a factor $e^{-\mu\theta s}$ on the tension past the wrap, with $s = +1$ when the tendon slides toward its muscle (the muscle shortening) and $-1$ when it slides away. The coefficients are 0.03 for a tendon in a lined sheath and 0.1 for the extensors, whose tendons slide in a looser tissue (a composite of [Moriya et al. 2010](../appendix/sources.md#moriya2010), [Amadio 2013](../appendix/sources.md#amadio2013), [Lin et al. 2019](../appendix/sources.md#lin2019) and [Sun et al. 2008](../appendix/sources.md#sun2008)).

**Worked example.** A flexor tendon turning 45°, 0.785 radians, in a sheath with $\mu = 0.03$: $e^{-0.03 \times 0.785} = 0.977$. While the muscle shortens, 2.3 % of its pull is lost in the sheath; while it is stretched, the joint feels 2.4 % more ($e^{+0.0236} = 1.024$).

In the model, with friction on, the wrist's strength changes by 0.2 % with the wrist straight and by up to 2.4 % with it bent 45°, and the grip's by 4.4 to 4.7 %. In motion the friction turns work into heat: bending the wrist from 40° back to 40° forward with 2 kg in the hand, the sheaths take 0.023 J, 1.2 % of the fibres' work. The controller that moves the arm does not know of the friction, so with it on the wrist strays 2.2° from its path instead of 0.75°. The friction is off unless asked for: at these sizes it is smaller than the uncertainty of the muscles' strength.

## When a held tendon's ends pass each other

*From hand round H2l (`hand-h2l.md`), 29 November 2026.*

The two fixed points of a held path need not lie at the same height along the joint's axis. A tendon that enters its sheath a little to one side and leaves it a little to the other also **rises** along the axis as it goes round. The model lays such a cord on the cylinder as if the cylinder were unrolled flat: one straight line, from the first point to the second. Call $F$ the distance the cord covers round the axis on the unrolled sheet, the two straight pieces and the arc together, and $h$ its rise along the axis (both in metres). The cord's length is then the long side of a right-angled triangle:

$$L = \sqrt{F^2 + h^2}.$$

On the inside of a bend the arc counts backwards (above), so $F$ shrinks as the joint bends. If the two points sit close to the joint, $F$ can reach zero inside the joint's range: the points have come level with each other about the axis. A held length must keep its sign, so the model's length is $L = \operatorname{sign}(F)\sqrt{F^2 + h^2}$. With no rise that is just $F$, and nothing happens. With a rise, the length jumps by $2h$ as $F$ passes through zero, and the leverage drops to nothing and back.

**Worked example: the thumb's long flexor at its knuckle.** In the staged thumb, flexor pollicis longus was held 4 mm either side of its knuckle on a pulley of 16.63 mm. Hand round H2l worked out $F = 8.19 - 16.63\,q$ mm, with $q$ the knuckle's flexion in radians (**derived**). It vanishes at $q = 8.19 / 16.63 = 0.4925$ rad, which is 28.2°. There the rise was 0.40 mm, from a small sideways offset and the knuckle's sideways turn, so the length jumped by $2 \times 0.40 = 0.80$ mm in a quarter of a degree.

**Fixed in the anatomy, not the rule.** A held cord's change of length must stay equal to the area under its leverage curve over the angle turned, its tendon excursion ([Leverage: moment arms and wrapping paths](moment-arms.md)), and for straight pulls leaving the cylinder at its tangent points that forces the unrolled line. Every smooth rule H2l tried broke that agreement somewhere else in the arm. The jump appears only where the model's points pass each other, which is a fault of where the points were put: in a real finger the sheath holds the tendon well beyond the joint. So the points were moved to the sheath's measured pulleys, the thumb's flexor from the edge of its A1 pulley 1.98 mm before the joint to the oblique pulley's far edge 20.40 mm beyond it ([The thumb](../arm/thumb.md#the-flexors-pulleys-at-the-knuckles)), and the fingers' flexors to the A2 pulley's far edge ([The fingers](../arm/fingers.md)). A test now steps every path in the staged hand a quarter of a degree at a time over every joint it crosses, 1,492 sweeps; it found 85 jumps before the change and finds none after.

## What this model leaves out

- **The retinaculum as a body.** It is a fixed cylinder that holds the tendon at one radius, not a band that stretches, presses and bears load ([Surfaces, sheets and tendons](../interfaces/membranes.md) has sheets that only pull).
- **The thickness of the tendon.** The tendon is a line on the cylinder.
- **The pulleys of the fingers in the default hand.** The finger flexors are also held by rings of tissue along each finger; the default hand has no finger joints ([Holding a weight with the fingers](../arm/grasp.md) has the fingers turning together at the knuckles). The staged hand holds each tendon at each joint on one held pulley, with its ends at the sheath's measured pulleys at the knuckles ([The fingers](../arm/fingers.md)).
- **Friction by default.** The capstan factor is an option, and the controller that moves the arm does not know of it.

## Summary

- A tendon held on a curve of radius $r$ about a joint's axis has a moment arm of $r$ at every angle, like a rope on a pulley; its length changes by $r$ per radian. Its two fixed points must not pass each other about the axis inside the joint's range: where they do and the ends sit at different heights, the length jumps by twice the rise.
- A free tendon on the inside of a bend lifts off and runs straight, and its moment arm, the chord's distance from the axis, grows as the joint bends: bowstringing.
- In the model the retinacula and the tunnel of flexor carpi radialis hold eleven tendons; held, extensor carpi radialis brevis keeps its leverage at 45° of extension to within 4 %, where cut it would have 1.54 times as much. With the wrist's two joints in a row, a held tendon's moment arm is the radius plus at most the row's sideways carry, $r + a\,e$.
- Friction in a sheath follows the capstan relation $e^{-\mu\theta}$; at the wrist it changes strength by a few per cent.

**Next:** [What holds a joint together](../joints/what-a-joint-is.md) turns from lines to the surfaces of real joints.
