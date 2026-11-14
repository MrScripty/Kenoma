# Stage 1: a muscle straight onto bone

**The question.** If you switch one muscle on, how far and how fast does the forearm move?

Every chapter so far has built one part: a bone that turns about a joint, a fibre whose force depends on its length and its speed, an activation that follows an excitation. A body simulator has to join these parts into a loop, because each one feeds the next: the force turns the bone, the turning bone shortens the fibre, and the shorter, faster fibre makes a different force. This chapter closes that loop for the first time, with one muscle and one joint.

By the end you will be able to work out the torque one muscle gives at any elbow angle, find the activation that holds a load still, and follow a lift from excitation to motion with every joule accounted for.

## The arm

The arm of this chapter has two parts and one muscle.

The upper arm is fixed upright. The forearm and hand are one rigid body that turns about an ideal hinge at the elbow, as in [A first arm](../skeleton/first-arm.md). The **elbow angle** $\theta$ is the angle through which the elbow has bent: 0° with the arm straight and the forearm hanging down, 90° with the forearm level. This chapter covers angles from 0° to 130°.

The person is a man 1.741 m tall with a mass of 73.0 kg, the averages of the group measured in [de Leva 1996, table 4](../appendix/sources.md#deleva1996). That table gives each segment's mass as a share of body mass and the place of its centre of mass as a share of its length, and [Scaling a skeleton to a person](../skeleton/scaling.md) turns those shares into numbers:

| Quantity | Value |
|---|---|
| Forearm, elbow to wrist | 0.2689 m long, 1.183 kg |
| Hand, wrist to the knuckle of the middle finger | 0.0862 m long, 0.445 kg |
| Forearm and hand together | 1.628 kg |
| Their centre of mass | 0.1815 m from the elbow |
| Their rotational inertia about the elbow | 0.0753 kg·m² |
| Centre of mass of the hand, where a load is held | 0.337 m from the elbow |

The muscle is the long head of the biceps. The biceps is one of the muscles in the front of the upper arm that bend the elbow, and it has two heads ([Betts et al. 2022, section 11.5](../appendix/sources.md#openstax-anatomy-forearm-movers)). The numbers of its long head are those of [Holzbaur et al. 2005, table 1](../appendix/sources.md#holzbaur2005):

| Quantity | Symbol | Value |
|---|---|---|
| Maximum isometric force, the most the fibres give when held still at their best length | $F_0$ | 624.3 N |
| Optimal fibre length, the fibre length at which that happens | $l_0$ | 0.116 m |
| Tendon slack length, the length of the tendon when nothing pulls on it | $l_s$ | 0.272 m |
| Pennation angle, the angle between the fibres and the tendon | | 0° |

A muscle's **origin** is where it is fixed to the bone that stays still, and its **insertion** is where it is fixed to the bone it moves. In the body the biceps crosses the shoulder as well as the elbow ([Betts et al. 2022, section 11.5](../appendix/sources.md#openstax-anatomy-forearm-movers)), so the long head begins above the shoulder joint, beyond the top of the upper arm, and ends on the forearm. The model makes two simplifications.

**The path is one straight line.** The origin is placed on the line of the upper arm, a distance $d_O = 0.37$ m above the elbow, and the insertion on the forearm, a distance $d_I = 0.047$ m from the elbow. The second number is the greatest leverage measured for the biceps, 4.7 cm ([Murray et al. 2000, table 2](../appendix/sources.md#murray2000)); a later section shows why the insertion distance and the greatest leverage are the same thing for a straight muscle. The first number is chosen so that the straight line is as long as the muscle: it puts the fibres at their optimal length when the elbow is bent about 71°.

**The tendon is a cord that cannot stretch.** Its length stays at 0.272 m whatever the force. Then every millimetre the muscle shortens is a millimetre the fibres shorten, exactly as if the fibres were fixed straight onto the bone. That is the sense of this chapter's title, and [Stage 2](muscle-tendon-bone.md) takes the assumption away.

## The loop

Here is the whole model as a chain of causes. Each link is a chapter you have read.

1. The excitation $e$, the signal sent to the muscle, a number from 0 to 1, is the only thing you control.
2. The activation $a$, the fraction of the muscle that is switched on, follows the excitation with a short delay ([Switching a muscle on and off](activation.md)).
3. The fibre force depends on the activation, on the fibre's length and on how fast it is shortening ([The fibre as a force generator](hill-model.md)).
4. The force acts at a distance from the elbow and so makes a torque, a turning effect ([Torque](../rigid/torque.md)).
5. The torque of the muscle, less the torque of gravity, gives the forearm an angular acceleration, a rate at which its turning speeds up, and with it the elbow angle changes ([Force changes motion](../rigid/force.md), in its turning form).
6. The new elbow angle sets a new fibre length, and the speed of turning sets the fibre's speed. Go back to step 3.

Steps 4 and 6 are the new ones. Both are questions about the shape of a triangle.

## How long is the muscle?

The elbow, the origin and the insertion are the corners of a triangle. Two of its sides never change: the origin is $d_O$ from the elbow and the insertion is $d_I$ from it. The third side is the muscle, and its length $L$ changes as the elbow bends.

Measure positions from the elbow, with $x$ pointing forward and $y$ pointing up. The origin is at $(0,\ d_O)$. The forearm points along $(\sin\theta,\ -\cos\theta)$: straight down at 0° and straight forward at 90°. So the insertion is at $(d_I\sin\theta,\ -d_I\cos\theta)$.

The muscle is the arrow from the origin to the insertion, the difference of those two position vectors. [Vectors](../math/vectors.md) showed that the squared length of a difference is the two squared lengths, less twice the dot product. The dot product of the two positions is $0 \times d_I\sin\theta + d_O \times (-d_I\cos\theta) = -d_O\,d_I\cos\theta$, so

$$ L^2 = d_O^2 + d_I^2 + 2\,d_O\,d_I\cos\theta $$

In words: the squared length of the muscle is the sum of the squares of the two fixed sides, plus twice their product times the cosine of the elbow angle. This is the **law of cosines**, the rule that gives the third side of a triangle from the other two and the angle between them. With the arm straight the cosine is 1 and the muscle is as long as it can be, $d_O + d_I = 0.417$ m. As the elbow bends the cosine falls and the muscle shortens.

**Muscle length** in this book means this length $L$, from origin to insertion, tendon included. The fibres get what the tendon leaves:

$$ l_f = L - l_s $$

In words: fibre length is muscle length less the 0.272 m of tendon.

## How much leverage does it have?

A force turns a hinge more strongly the farther its line passes from the hinge. The **line of action** of a force is the straight line along which it pulls; for this muscle it is the line through origin and insertion. The **moment arm** $r$ of the muscle is the perpendicular distance from the elbow to that line, and the torque of a muscle force $F$ is

$$ \tau = F\,r $$

In words: torque is force times moment arm. There are two ways to find $r$, and they must agree.

**From the triangle's area.** The area of a triangle is half of any side times the height measured square to that side. Take the upper arm side, of length $d_O$: the height above it is how far forward the insertion lies, $d_I\sin\theta$. Take the muscle side, of length $L$: the height above it is the distance from the elbow square onto the muscle's line, which is the moment arm. Both give the same area:

$$ \tfrac{1}{2}\,d_O\,d_I\sin\theta = \tfrac{1}{2}\,L\,r \qquad\text{so}\qquad r = \frac{d_O\,d_I\sin\theta}{L} $$

In words: the moment arm is the product of the two fixed sides and the sine of the elbow angle, divided by the muscle length.

**From how fast the muscle shortens.** Take the rate of change of both sides of the length formula as the angle changes, using the chain rule and the rule for the cosine from [Rates of change](../math/derivatives.md):

$$ 2L\,\frac{dL}{d\theta} = -2\,d_O\,d_I\sin\theta \qquad\text{so}\qquad \frac{dL}{d\theta} = -\frac{d_O\,d_I\sin\theta}{L} = -r $$

In words: **the moment arm is the length by which the muscle shortens for each radian the elbow bends.**

The same is true of any muscle on any path, and the reason is work. Suppose the elbow bends by a small angle while the muscle pulls with force $F$. The muscle shortens by $r$ times that angle, and a force does work equal to itself times the distance moved ([Energy and work](../rigid/energy.md)), so the muscle does work $F\,r$ times the angle. A torque turning through an angle does work equal to torque times angle. The two are the same work, so the torque must be $F\,r$. A muscle with a large moment arm turns the joint strongly and, for the same reason, must shorten a long way to turn it.

Two special angles are worth knowing.

- **Arm straight.** At 0° the sine is zero, so the moment arm is zero. Origin, elbow and insertion lie on one line, and the muscle pulls straight through the hinge. However hard it pulls, it cannot bend the elbow.
- **Greatest leverage.** The moment arm cannot be longer than $d_I$, the distance from the elbow to the insertion itself. It reaches $d_I$ when the muscle meets the forearm at a right angle, which happens when $\cos\theta = -d_I/d_O$, at 97°. That is why the insertion was placed at the greatest moment arm measured.

## Why the same activation gives different torque at different angles

Held still, the muscle's force is

$$ F = F_0\,\big(a\,f_L + f_P\big) $$

In words: the maximum isometric force, times the sum of the activation scaled by the **active force–length factor** $f_L$ and the **passive force–length factor** $f_P$. Both factors are read from the curves of [How a fibre makes force: length](force-length.md) at the fibre's length divided by its optimal length. The simulator uses the curves of [De Groote et al. 2016, supplement](../appendix/sources.md#degroote2016-supplement), in the adjusted form of [OpenSim 4.6](../appendix/sources.md#opensim-degrootefregly2016muscle), in which the passive factor is small but not zero at the optimal length.

As the elbow bends, the muscle shortens, so the fibres slide along the force–length curve, and the moment arm changes too. The torque is the product of the two. At full activation:

| Elbow angle | Muscle length (cm) | Fibre length ÷ optimal | $f_L$ | $f_P$ | Force (N) | Moment arm (cm) | Torque (N·m) |
|---|---|---|---|---|---|---|---|
| 0° | 41.70 | 1.250 | 0.690 | 0.097 | 491.0 | 0 | 0 |
| 30° | 41.14 | 1.202 | 0.791 | 0.070 | 537.4 | 2.114 | 11.36 |
| 60° | 39.56 | 1.066 | 0.984 | 0.028 | 631.8 | 3.807 | 24.05 |
| 80° | 38.10 | 0.940 | 0.971 | 0.012 | 613.9 | 4.495 | 27.60 |
| 90° | 37.30 | 0.870 | 0.908 | 0.008 | 571.6 | 4.663 | 26.65 |
| 120° | 34.89 | 0.663 | 0.570 | 0.002 | 356.9 | 4.317 | 15.41 |
| 130° | 34.17 | 0.601 | 0.306 | 0.001 | 191.5 | 3.899 | 7.47 |

The force is greatest near 71°, where the fibres are at their optimal length. The moment arm is greatest at 97°. The torque peaks between the two, at 80°, and falls away on both sides: toward the straight arm because the leverage vanishes, toward the bent arm because the fibres have become too short to pull hard.

## A worked example

The elbow is at 90°, so $\cos\theta = 0$ and $\sin\theta = 1$. The muscle is fully active and 2 kg is held in the hand.

| Quantity | Calculation | Result |
|---|---|---|
| Muscle length | $\sqrt{0.37^2 + 0.047^2}$ | 0.3730 m |
| Moment arm | $0.37 \times 0.047 \div 0.3730$ | 0.04663 m |
| Fibre length | $0.3730 - 0.272$ | 0.1010 m |
| Fibre length ÷ optimal | $0.1010 \div 0.116$ | 0.870 |
| Factors read from the curves at 0.870 | | $f_L = 0.908$, $f_P = 0.0076$ |
| Muscle force | $624.3 \times (1 \times 0.908 + 0.0076)$ | 571.6 N |
| Muscle torque | $571.6 \times 0.04663$ | 26.65 N·m |

## Holding a load

Gravity pulls down on the forearm and hand at their centre of mass, and on the load at the hand. With the elbow at angle $\theta$ each of those points lies in front of the hinge by its distance from the elbow times $\sin\theta$, so the torque that would hold them is

$$ \tau_{hold} = (m\,d + M\,d_h)\,g\,\sin\theta $$

In words: the holding torque is the mass $m$ of forearm and hand times the distance $d$ of their centre of mass from the elbow, plus the load $M$ times its distance $d_h$, all multiplied by the acceleration of gravity $g = 9.81$ m/s² and by the sine of the elbow angle. It is zero with the arm hanging straight and greatest with the forearm level.

The arm is in **static balance** when it is at rest and the torques on it add to zero: the muscle torque equals the holding torque. Continuing the worked example:

| Quantity | Calculation | Result |
|---|---|---|
| Holding torque, forearm and hand | $1.628 \times 0.1815 \times 9.81$ | 2.899 N·m |
| Holding torque, 2 kg load | $2 \times 0.337 \times 9.81$ | 6.612 N·m |
| Holding torque, total | | 9.511 N·m |
| Muscle force needed | $9.511 \div 0.04663$ | 204.0 N |
| Activation needed | $(204.0 \div 624.3 - 0.0076) \div 0.908$ | 0.351 |

The last line is the force formula solved for the activation: divide the force by $F_0$, take away the passive factor, and divide by the active factor. About a third of this muscle's activation holds 2 kg level. Fully active, the 26.65 N·m it gives would hold $(26.65 - 2.899) \div (0.337 \times 9.81) = 7.2$ kg.

## Try it: one muscle, held still

The lab holds the arm still at whatever angle you choose. The ruler beside the muscle measures its length from the origin, and the short purple line at the elbow is the moment arm. The tendon is drawn half at each end of the fibres.

<kenoma-lab name="muscle-on-bone-geometry"></kenoma-lab>

1. **Check the worked example.** Leave the controls alone. The muscle length reads 37.30 cm, the fibre length 10.10 cm, the muscle force 571.6 N, both moment arms 4.663 cm, the muscle torque 26.65 N·m, the torque needed 9.511 N·m and the activation needed 0.351.
2. **Predict, then check.** Straighten the arm: set the elbow angle to 0°. What is the torque? The force is still 491.0 N, but the moment arm is zero and so is the torque.
3. **Find the greatest leverage.** Before looking, say at what angle the moment arm should be greatest and how long it should be. Set the angle to 97°: it reads 4.700 cm, the insertion distance, and in the picture the muscle meets the forearm at a right angle.
4. **Bend the elbow all the way.** Set the angle to 0° and press **Play**. In the first two plots the dashed curve, worked out from the triangle, lies on the curve the simulator computes from its own description of the muscle. The two moment arm readouts, perpendicular distance and shortening per radian, stay equal throughout. The torque peaks at 80°.
5. **Find the heaviest load.** With the elbow back at 90°, predict the largest load the fully active muscle can hold. Set the load to 7 kg: the activation needed reads 0.977. At 7.5 kg it reads 1.039, more than the muscle has.
6. **Read the torque plot.** Set the load to 2 kg and the activation to 0.35. The muscle's curve lies above the curve of the torque needed only between about 40° and 89°. Inside that range the muscle would lift the forearm; outside it the forearm would sink.

## From torque to motion

Let the forearm go, and the two torques no longer need to balance. Whatever is left over turns the forearm faster or slower:

$$ I\,\frac{d\omega}{dt} = \tau - \tau_{hold} $$

In words: the rotational inertia $I$ of everything that turns, times the rate of change of the angular velocity $\omega$ (how fast the elbow angle is changing, in radians per second), equals the muscle torque less the holding torque. This is the turning form of "force changes motion". The rotational inertia about the elbow is 0.0753 kg·m² for forearm and hand, plus the load times the square of its distance from the elbow.

Motion feeds back into the muscle in two ways, and that closes the loop.

- **Length.** The elbow angle sets the muscle length by the law of cosines, and so the fibre length and both force–length factors.
- **Speed.** The muscle shortens by $r$ for each radian, so when the elbow turns at $\omega$ radians per second the fibres shorten at $r\,\omega$ metres per second. A shortening fibre gives less force: the active part is multiplied by the **force–velocity factor** $f_V$ of [How a fibre makes force: speed](force-velocity.md), which is 1 at rest and falls to 0 at the maximum shortening speed. The simulator takes that speed as 10 optimal fibre lengths per second, 1.16 m/s for this muscle, the value of [Thelen 2003, table 1](../appendix/sources.md#thelen2003).

The force in motion is therefore

$$ F = F_0\,\big(a\,f_L\,f_V + f_P\big) $$

and the activation itself follows the excitation by the rule of [De Groote et al. 2016, equations 1–2](../appendix/sources.md#degroote2016-paper), rising with a time constant of 0.015 s and falling with one of 0.060 s. Those authors keep the activation at or above 0.01, and so does this model: a resting muscle here has an activation of 0.01. With every quantity depending on the others, the motion has to be found a little at a time. The simulator steps through time, as in [Stepping through time](../rigid/time-stepping.md), working round the loop at every step.

**Worked example: the first instant.** The forearm is let go at rest at 20° with 2 kg in the hand and the muscle at rest.

| Quantity | Calculation | Result |
|---|---|---|
| Muscle length at 20° | $\sqrt{0.37^2 + 0.047^2 + 2 \times 0.37 \times 0.047 \times \cos 20°}$ | 0.4145 m |
| Fibre length ÷ optimal | $(0.4145 - 0.272) \div 0.116$ | 1.228 |
| Factors read from the curves at 1.228 | | $f_L = 0.736$, $f_P = 0.0838$ |
| Muscle force at activation 0.01 | $624.3 \times (0.01 \times 0.736 + 0.0838)$ | 56.9 N |
| Moment arm | $0.37 \times 0.047 \times \sin 20° \div 0.4145$ | 0.01435 m |
| Muscle torque | $56.9 \times 0.01435$ | 0.817 N·m |
| Holding torque | $9.511 \times \sin 20°$ | 3.253 N·m |
| Rotational inertia | $0.0753 + 2 \times 0.337^2$ | 0.3025 kg·m² |
| Angular acceleration, the rate of change of $\omega$ | $(0.817 - 3.253) \div 0.3025$ | −8.05 rad/s² |

At the first instant the forearm starts to sink. Whether it then rises depends on how fast the activation climbs.

## Where the energy goes

A second way to follow a movement is to ask what each joule of work turned into. [Energy and work](../rigid/energy.md) showed that the work done on a body equals the energy it gains. Here the body gains energy of two kinds: kinetic energy, the energy of motion, $\tfrac{1}{2}I\omega^2$, and gravitational energy, weight times height gained.

The muscle delivers power, work per second, equal to its torque times the angular velocity. Since the torque is $F\,r$ and $r\,\omega$ is the speed at which the muscle shortens, that power is the muscle force times its shortening speed. The force has two parts, and they are different in kind.

- The **passive** part is a spring. When the fibres shorten, the spring gives up energy it was holding; when they are stretched, it stores energy again. It can only return what was put in.
- The **active** part is the only source. Its power is the active fibre force times the shortening speed, and adding that up over the movement ([Adding up small pieces](../math/integrals.md)) gives the **work done by the active fibres**.

Put together:

$$ \begin{aligned} \text{work done by the active fibres} = {} & \text{kinetic energy gained} + \text{gravitational energy gained} \\ & + \text{passive fibre energy gained} \end{aligned} $$

In words: every joule the active fibres deliver is found again as motion, as height, or as stretch of the passive spring. The last term is negative in a lift, because the fibres shorten and the spring hands energy over.

**Worked example: the whole lift.** With the excitation at 1 the forearm of the last example reaches 130° after 0.524 s, turning at 6.66 rad/s.

| Quantity | Calculation | Result |
|---|---|---|
| Gravitational energy gained | $9.511 \times (\cos 20° - \cos 130°)$ | 15.05 J |
| Kinetic energy gained | $\tfrac{1}{2} \times 0.3025 \times 6.66^2$ | 6.71 J |
| Passive fibre energy gained | from the passive curve, between fibre lengths 1.228 and 0.601 of optimal | −0.89 J |
| Total | $15.05 + 6.71 - 0.89$ | 20.87 J |

The first line needs a word. Each mass hangs below the elbow by its distance from the elbow times $\cos\theta$, so bending from 20° to 130° raises it by that distance times $\cos 20° - \cos 130°$. Weight times distance, added over forearm, hand and load, is the same 9.511 N·m that appeared as the holding torque at 90°. The simulator adds up the work of the active fibres separately, step by step, and arrives at the same 20.87 J.

## Try it: one muscle lifts the forearm

The lab lets the forearm go at 20° with the muscle at rest and then sends the muscle the excitation on the slider. It runs four times slower than life. You can move the excitation slider while it runs.

<kenoma-lab name="muscle-on-bone-lift"></kenoma-lab>

1. **Check the worked examples.** Before pressing anything, the angular acceleration reads −8.054 rad/s², the muscle force 56.91 N and the muscle torque 0.817 N·m against 3.253 N·m needed. Press **Play**. The run stops at 130° at $t = 0.52$ s with an angular velocity of 6.662 rad/s. The energy readouts show 6.713 J kinetic, 15.05 J gravitational and −0.893 J in the passive fibres, which add up to the 20.87 J of work done by the active fibres. The last readout, energy gained minus work done, stays at zero.
2. **Predict, then check.** Take the load away. Will the forearm arrive with more kinetic energy or more gravitational energy? Set the load to 0 and play: it arrives after 0.24 s at 14.49 rad/s, with 7.912 J kinetic against 4.588 J gravitational.
3. **Too little.** In the first lab, with 2 kg, the activation needed to hold still at 20° reads 0.380. Predict what an excitation of 0.36 will do, then set the load back to 2 kg and try it. The forearm sinks until the elbow is straight, and the lab stops there: with a moment arm of zero the muscle can do nothing more.
4. **Just enough.** Set the excitation to 0.45. The forearm rises slowly, swings past 120°, comes back and settles near 114.6°. In the first lab, with activation 0.45 and 2 kg, the muscle torque equals the torque needed at 114.5°. The kinetic energy has returned to zero, so all the work has gone into height, less what the passive fibres gave.
5. **Read the force plot.** Play the lift at excitation 1 again and watch the active fibre force. It peaks early and then falls, although the activation stays at 1. The force–velocity factor reads 0.508 at the end: the fibres are shortening at a quarter of a metre per second, and the fibre length has fallen to 0.601 of optimal.
6. **Be the controller.** Try to stop the forearm level, at 90°, by moving the excitation slider as it runs. Holding there needs an activation of 0.351, but nothing in this model senses the angle, so finding it is up to you.

## Check against measurement

**Leverage.** [Murray et al. 2000, table 2](../appendix/sources.md#murray2000) measured the moment arm of the biceps on ten arms from cadavers: a peak of 4.7 ± 0.4 cm and an average of 3.7 ± 0.3 cm between 20° and 120° (mean ± standard deviation). The model's peak is 4.7 cm because the insertion was placed there. Its average over the same range is the shortening divided by the angle turned, $6.56\ \text{cm} \div 1.745\ \text{rad} = 3.76$ cm, inside the measured spread. The same paper reports that the fibres of the long head change length by 56 % of their optimal length over those 100° ([Results, p. 949](../appendix/sources.md#murray2000)); in the model the change is $6.56 \div 11.6 = 56.5$ %. A straight line with the right insertion distance reproduces how far the real muscle shortens.

**Shape of the strength curve.** [Buchanan 1995](../appendix/sources.md#buchanan1995) measured the greatest torque with which men could bend the elbow, at angles from about 25° to 130°. For five subjects taken together the torque peaked at 97°, for a typical subject at 90°, and at 30° it had fallen to half its peak (Results, pp. 531–532). The model's single muscle peaks earlier, at 80°, and at 30° gives 41 % of its peak. The lab plots the two measured points beside the model's curve.

**Size.** [Holzbaur et al. 2007, table 1](../appendix/sources.md#holzbaur2007mom) measured the greatest torque bending the elbow at 90° in ten adults: 79.5 ± 8.1 N·m for the five men and 31.9 ± 5.5 N·m for the five women (mean ± standard deviation). The model gives 26.65 N·m at 90°, a third of the men's average. That is the size to expect of one muscle among several. The table of [Holzbaur et al. 2005](../appendix/sources.md#holzbaur2005) lists four muscles in its elbow group that bend the elbow: the two heads of the biceps, the brachialis and the brachioradialis. Multiplying each one's maximum isometric force by the average moment arm printed beside it gives 22.5, 15.7, 17.8 and 14.9 N·m, about 71 N·m together, of which the long head's part is 32 %.

So the model has the right leverage and about the right share of the strength, and its torque falls away too early as the elbow bends and too steeply as it straightens. The next section lists the reasons.

## What this model leaves out

- **Tendon stretch.** A real tendon lengthens under load, so the fibres are shorter than this chapter says whenever the muscle pulls hard, and that moves the whole torque curve. [Tendon: a stiff spring in series](tendon.md) and [Stage 2](muscle-tendon-bone.md) add it.
- **The bend in the path.** A real muscle does not run in one straight line from origin to insertion. Where it bends round bone its leverage changes, most of all near the straight arm, where this line has none. [Leverage: moment arms and wrapping paths](moment-arms.md) adds it.
- **The other muscles.** The brachialis and the brachioradialis bend the elbow too, each with its own leverage and its own best angle, and the triceps straightens it ([Betts et al. 2022, section 11.5](../appendix/sources.md#openstax-anatomy-forearm-movers)). [Many muscles, one joint](load-sharing.md) adds them.
- **The ends of the range.** The ideal hinge turns freely for ever, and a real elbow does not. [Ligaments: passive ties](ligaments.md) adds what holds a joint within its range.
- **The shoulder.** The biceps also bends the arm at the shoulder, which is held fixed here. [Stage 3](whole-arm-1d.md) frees it.
- **A controller.** Nothing here chooses the excitation to reach a target. [Stage 3](whole-arm-1d.md) adds that as well.

## Summary

- The length of a straight muscle across a hinge follows from the law of cosines: $L^2 = d_O^2 + d_I^2 + 2\,d_O\,d_I\cos\theta$.
- Its moment arm is the perpendicular distance from the joint to its line, $r = d_O\,d_I\sin\theta / L$, and that is also the length by which it shortens per radian of bending.
- Torque is force times moment arm. Both change with the angle, so one activation gives a different torque at every angle. An arm is held still when muscle torque equals the torque of gravity.
- In motion the loop closes: torque changes the angular velocity, the angle sets the fibre length, and the angular velocity sets the fibre speed through the same moment arm.
- The work done by the active fibres equals the kinetic energy, gravitational energy and passive fibre energy gained.

**Next:** the cord between fibre and bone is really a spring, and the next chapter measures how stiff it is: [Tendon: a stiff spring in series](tendon.md).
