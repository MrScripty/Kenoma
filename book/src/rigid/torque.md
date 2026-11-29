# Torque: the turning effect of a force

**The question.** Why does the same push turn a forearm easily when it lands on the wrist and hardly at all when it lands near the elbow?

Bones do not slide along a line. They turn about joints. A muscle pulls on a bone a few centimetres from a joint, and what that pull achieves depends on where it acts and which way it points as much as on its strength. Every muscle in this book acts on the skeleton through the quantity defined here.

By the end you will be able to work out how strongly any force turns a body about a pivot, find the torque needed to hold a weight still, and predict how quickly a torque spins a body up.

## The lever arm

Rest your elbow on a table with the forearm level. Ask a friend to press down on your wrist with one finger, then to press just as hard close to the elbow. At the wrist you have to work to resist. Near the elbow you barely notice. The force is the same; its turning effect is not.

Three terms make this exact.

- The **pivot** is the fixed point a body turns about. Here it is the elbow.
- The **line of action** of a force is the straight line through the point where the force is applied, running along the direction of the force.
- The **lever arm** is the distance from the pivot to the line of action, measured at a right angle to that line. It is also called the moment arm.

The turning effect of a force about a pivot is called its **torque**, written $\tau$ (the Greek letter tau):

$$ \tau = r_\perp F $$

In words: **torque equals lever arm times force.** Here $r_\perp$ is the lever arm in metres and $F$ is the size of the force in newtons, so torque is measured in newton metres (N·m).

The lever arm is not simply the distance from the pivot to the place you push. Push along the forearm, straight at the elbow, and nothing turns however hard you push: the line of action passes through the pivot, and the lever arm is zero.

Suppose the force is applied at a distance $r$ from the pivot and makes an angle $\varphi$ (phi) with the line from the pivot to that point. The pivot, the point of application and the point where the lever arm meets the line of action form a right-angled triangle whose longest side is $r$, so the lever arm is $r \sin\varphi$ and

$$ \tau = r\,F \sin\varphi $$

In words: torque is the distance to the push, times the force, times the sine of the angle between them. A push at a right angle uses the whole distance as its lever arm, and a push along the bone uses none of it.

These definitions follow [Dourmashkin's mechanics notes, section 17.3.1](../appendix/sources.md#dourmashkin-rotational-dynamics).

## Which way it turns

A torque also has a sense: one push turns the forearm counter-clockwise, another clockwise. In a flat picture a sign is enough, and this book counts counter-clockwise as positive. In three dimensions we must also say which axis the body turns about. The cross product from [the vectors chapter](../math/vectors.md) gives the size and the axis in one step. Let $\mathbf{r}$ be the vector from the pivot to the point where the force is applied, and $\mathbf{F}$ the force. Then

$$ \boldsymbol{\tau} = \mathbf{r} \times \mathbf{F} $$

In words: the torque vector is the cross product of the position of the push, measured from the pivot, with the force. Its length is $r\,F \sin\varphi$, the same number as before. It lies at right angles to both $\mathbf{r}$ and $\mathbf{F}$, along the axis the force turns the body about. Curl the fingers of your right hand the way the force turns the body, and your thumb points along the torque. A counter-clockwise torque in a picture therefore points out of the picture, toward you ([Dourmashkin, sections 17.2 and 17.3.2](../appendix/sources.md#dourmashkin-rotational-dynamics)).

### A worked example

A rod 0.35 m long turns about a pivot at one end. A 4 N force is applied 0.30 m from the pivot.

| Direction of the force | Lever arm | Torque |
|---|---|---|
| At a right angle to the rod | 0.30 m | $0.30 \times 4 = 1.2$ N·m |
| At 30° to the rod | $0.30 \times \sin 30° = 0.15$ m | $0.15 \times 4 = 0.6$ N·m |
| Along the rod | 0 m | 0 N·m |

The cross product agrees. Put the rod along $x$ and the force in the $x$–$y$ plane at 30° to the rod, so that $\mathbf{r} = (0.30,\ 0,\ 0)$ m and $\mathbf{F} = (3.46,\ 2,\ 0)$ N. Then $\mathbf{r} \times \mathbf{F} = (0,\ 0,\ 0.30 \times 2 - 0 \times 3.46) = (0,\ 0,\ 0.6)$ N·m: a torque of 0.6 N·m about the $z$ axis, the axis through the pivot at right angles to the plane of the rod and the force.

### Try it

The rod lies on a table, so the axis it can turn about stands straight up.

<kenoma-lab name="torque"></kenoma-lab>

1. **Check the worked example.** With the push 0.30 m from the pivot, at 30°, and 4 N, the lever arm reads 0.150 m and the torque 0.600 N·m. Set the direction to 90°: they become 0.300 m and 1.200 N·m.
2. **Predict, then check.** Keep 90° and move the push in to 0.15 m. What is the torque now? Half the lever arm gives half the torque, 0.6 N·m.
3. **Aim at the pivot.** Set the direction to 180°. The line of action runs through the pivot, the lever arm is zero, and no size of force produces any torque.
4. **Reverse it.** Put the push back at 0.30 m and set the direction to 270°. The torque is −1.2 N·m and its arrow points down: this push would turn the rod clockwise, seen from above.
5. **Watch the whole turn.** Set the direction to 0° and press **Play**. The lever arm grows and shrinks as the force swings round, and the plot traces a sine curve with its peaks where the force is at a right angle to the rod.
6. **Look from above.** Set the direction back to 30° and drag the picture until you look straight down on the table. The rod and the force lie flat, and the torque arrow points at you.

## Holding a weight still

**Weight** is the force of gravity on an object. It points straight down and its size is the object's mass times $g = 9.81$ m/s², the acceleration of anything falling freely near the Earth's surface (the [standard value](../appendix/sources.md#nist-standard-gravity) is 9.806 65 m/s²). A 2 kg mass weighs $2 \times 9.81 = 19.62$ N.

Hold that mass in your hand with your upper arm hanging at your side. The weight's line of action is the vertical line through your hand, so its lever arm about the elbow is the horizontal distance from the elbow to that line. Measure the **elbow angle** $\theta$ (theta) from the forearm hanging straight down, so that 90° is a level forearm. A forearm of length $L$ then puts the hand $L \sin\theta$ to the side of the elbow, and the weight's torque about the elbow has size $m\,g\,L \sin\theta$.

A body stays still only if the torques on it add up to zero, just as it keeps a steady velocity only if the forces on it add up to zero. Such a body is **in balance**. To hold the forearm still, the elbow must supply a torque equal in size to the weight's and opposite in sense:

$$ \tau_\text{elbow} = m\,g\,L \sin\theta $$

In words: the holding torque is the weight times its lever arm. It is largest with the forearm level, where $\sin\theta = 1$, and falls to zero with the forearm hanging straight down.

### A worked example

A 2 kg mass is held 0.35 m from the elbow.

| Quantity | Calculation | Result |
|---|---|---|
| Weight | $2 \times 9.81$ | 19.62 N |
| Holding torque, forearm level | $0.35 \times 19.62$ | 6.867 N·m |
| Lever arm at 30° | $0.35 \times \sin 30°$ | 0.175 m |
| Holding torque at 30° | $0.175 \times 19.62$ | 3.43 N·m |

### Try it

<kenoma-lab name="holding"></kenoma-lab>

1. **Check the worked example.** At 90° with 2 kg the weight reads 19.62 N, the lever arm 0.350 m and the elbow torque 6.867 N·m. Set the angle to 30°: the lever arm is 0.175 m and the torque 3.43 N·m.
2. **Predict, then check.** Which needs more torque, 60° or 120°? Neither: the hand is equally far to the side of the elbow in both, and both need 5.947 N·m.
3. **Double the mass.** At 4 kg every torque doubles, at every angle.
4. **Sweep the range.** Set the angle to 0° and press **Play**. The forearm rises slowly, and the dot climbs the curve to its peak at 90° and comes down the other side. The two curved arrows always sweep equal angles, because the two torques always balance.

## Torque changes rotation

When the torques do not balance, the rotation changes. Three quantities describe rotation, mirroring position, velocity and acceleration.

- The **angle** $\theta$ says how far the body has turned. The natural unit is the **radian** (rad): the angle at which a point on the body has travelled along its circle a distance equal to its distance from the pivot. A full turn is $2\pi \approx 6.283$ rad, and 1 rad is about 57.3°.
- The **angular velocity** $\omega$ (omega) is how fast the angle is changing, in radians per second (rad/s).
- The **angular acceleration** $\alpha$ (alpha) is how fast the angular velocity is changing, in rad/s².

Radians make one thing simple. A point at distance $r$ from the pivot travels a distance $r\,\theta$ along its circle, so its speed is $r\,\omega$ and its acceleration along the circle is $r\,\alpha$ ([Dourmashkin, sections 16.2.2–16.2.4](../appendix/sources.md#dourmashkin-rotational-kinematics)).

Now take a mass $m$ on the end of a light rod of length $r$, and push it with a force $F$ at a right angle to the rod. The rod pulls on the mass only along its own length, so along the circle the push is the only force, and Newton's second law gives the mass an acceleration $F/m$ there. That acceleration is also $r\,\alpha$, so $F = m\,r\,\alpha$. The torque of the push is $\tau = r\,F = m\,r^2\,\alpha$. Rearranged:

$$ \alpha = \frac{\tau}{I} \qquad\text{with}\qquad I = m\,r^2 $$

In words: **angular acceleration equals torque divided by rotational inertia.** The **rotational inertia** $I$, also called the moment of inertia, measures how hard a body is to spin up about a given axis, in kg·m². It plays the part of mass in $a = F/m$, but it depends on where the mass is: the distance is squared, so the same mass held twice as far out is four times as hard to spin up ([Dourmashkin, section 17.4.1](../appendix/sources.md#dourmashkin-rotational-dynamics)).

A real body is many small pieces at different distances. As long as the body keeps its shape, all its pieces turn together and share one angular acceleration, so their contributions add:

$$ I = \sum_i m_i\,r_i^2 $$

In words: the rotational inertia of a body is the sum, over all its pieces, of mass times distance from the axis squared. For a uniform rod of mass $M$ and length $L$ turning about one end, a short piece of length $dr$ has mass $(M/L)\,dr$, and [adding up the pieces](../math/integrals.md) gives $I = \int_0^L (M/L)\,r^2\,dr = \tfrac{1}{3} M L^2$ ([Dourmashkin, section 16.3](../appendix/sources.md#dourmashkin-rotational-kinematics)).

Under a steady torque from rest, the reasoning of [the last chapter](force.md) carries over unchanged: $\omega = \alpha\,t$ and $\theta = \tfrac{1}{2}\,\alpha\,t^2$.

### A worked example

A light rod carries a 2 kg weight 0.35 m from its pivot. A steady torque of 0.6 N·m acts on it, the torque of the 4 N push at 30° above.

| Quantity | Calculation | Result |
|---|---|---|
| Rotational inertia | $2 \times 0.35^2$ | 0.245 kg·m² |
| Angular acceleration | $0.6 \div 0.245$ | 2.449 rad/s² |
| Angular velocity after 2 s | $2.449 \times 2$ | 4.898 rad/s |
| Angle after 2 s | $\tfrac{1}{2} \times 2.449 \times 2^2$ | 4.898 rad (about 281°) |
| Rotational inertia with the weight at 0.175 m | $2 \times 0.175^2$ | 0.061 kg·m² |
| Angular acceleration with the weight at 0.175 m | $0.6 \div 0.061\,25$ | 9.796 rad/s² |

### Try it

<kenoma-lab name="rotational-inertia"></kenoma-lab>

1. **Check the worked example.** The rotational inertia reads 0.245 kg·m² and the angular acceleration 2.449 rad/s². Step forward to 2 s: the angular velocity is 4.898 rad/s and the angle 4.898 rad.
2. **Predict, then check.** Slide the weight in to 0.175 m, half as far out. How much quicker does the rod spin up? Four times: the angular acceleration is 9.796 rad/s².
3. **Give the rod its own mass.** Put the weight back at 0.35 m and set the rod's mass to 1.2 kg. The rod adds $\tfrac{1}{3} \times 1.2 \times 0.35^2 = 0.049$ kg·m², the total is 0.294 kg·m², and the angular acceleration falls to 2.041 rad/s².
4. **A second way to check.** The last two readouts, the work done by the torque and the kinetic energy, stay equal as the rod turns. The [next chapter](energy.md) explains why.

## What this model leaves out

- **The forearm's own weight.** A real forearm has mass along its whole length, which adds to the holding torque and to the rotational inertia. [Bones as rigid bodies](../skeleton/rigid-body.md) puts it in.
- **Turning about more than one axis.** Here the axis never changes. A shoulder turns about many, and its rotational inertia depends on the axis: see [Turning in three dimensions](../skeleton/rotation.md).
- **Where the elbow torque comes from.** Muscles supply it, pulling on the forearm with small lever arms. [A first arm](../skeleton/first-arm.md) begins that picture.
- **Torques that change as the body moves.** The weight's torque depends on the elbow angle, so a falling forearm has no steady angular acceleration. [Stepping through time](time-stepping.md) deals with that.

## Summary

- Torque is the turning effect of a force: lever arm times force, $\tau = r\,F \sin\varphi$.
- The lever arm is the distance from the pivot to the force's line of action, measured at a right angle to that line.
- As a vector, $\boldsymbol{\tau} = \mathbf{r} \times \mathbf{F}$, pointing along the axis of turning.
- A body is in balance when the torques on it add up to zero. Holding a weight takes the most elbow torque with the forearm level.
- Torque sets angular acceleration: $\alpha = \tau / I$, with rotational inertia $I = \sum m\,r^2$.

**Next:** the work done by a force or a torque is never lost track of, and that gives us a way to test a model: [energy and work](energy.md).
