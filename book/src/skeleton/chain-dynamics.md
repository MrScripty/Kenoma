# The equations of a moving chain

**The question.** If you know the torque at every joint of an arm, how do all the joints move?

Swing your upper arm forward with your elbow loose and the forearm lags behind, although nothing pushed it. Bones in a chain cannot be treated one at a time: a torque at one joint accelerates every joint. The simulator's central calculation is to untangle this, thousands of times a second. This chapter derives the equations for the smallest chain that shows the effect and then describes how the simulator does the same for any chain.

By the end you will be able to write the equations of motion of a two-link arm, compute its accelerations by hand, and say what each term means.

## The chain

Keep two of the arm's five [joint coordinates](joints.md), so that it moves in a vertical plane:

- $q_1$, the angle of the upper arm from hanging straight down;
- $q_2$, the bend of the elbow.

The forearm's angle in the room is then $q_1 + q_2$. Two rigid bodies make up the chain.

| | Mass | Centre of mass from its joint | Inertia about its centre of mass | Length |
|---|---|---|---|---|
| Upper arm | $m_1 = 1.897$ kg | $r_1 = 0.1634$ m | $I_1 = 0.01101$ kg·m² | $l_1 = 0.2832$ m |
| Forearm and hand | $m_2 = 1.561$ kg | $r_2 = 0.1825$ m | $I_2 = 0.02101$ kg·m² | |

These are for a person 1.75 m tall with a mass of 70 kg; [Scaling a skeleton to a person](scaling.md) shows where they come from. The torque applied at the shoulder is $\tau_1$ and at the elbow $\tau_2$. A dot over a symbol means its [rate of change](../math/derivatives.md), so $\dot q$ is an angular velocity and $\ddot q$ an angular acceleration.

## Step 1: what the joints must supply for a given acceleration

Begin with the arm at rest and no gravity, and pretend each body's mass sits at its centre of mass. Ask the question backwards: *to produce the accelerations $\ddot q_1$ and $\ddot q_2$, what torques are needed?*

**Accelerations.** The upper arm's mass moves on a circle of radius $r_1$, so it accelerates at $r_1\ddot q_1$, across the upper arm. The forearm's mass does two things at once. The elbow that carries it accelerates at $l_1\ddot q_1$, across the upper arm. And it swings about the elbow at $r_2(\ddot q_1 + \ddot q_2)$, across the forearm.

**Forces.** By [Newton's second law](../rigid/force.md) each mass needs a force equal to its mass times its acceleration: $m_1 r_1\ddot q_1$ on the first, and on the second $m_2 l_1\ddot q_1$ across the upper arm plus $m_2 r_2(\ddot q_1 + \ddot q_2)$ across the forearm.

**Torque at the elbow.** Only the forearm lies beyond the elbow. The [torque](../rigid/torque.md) is the lever arm $r_2$ times the part of the force that acts across the forearm. The second part of the force already does. The first is across the upper arm, which is tilted from the forearm by $q_2$, so only $\cos q_2$ of it counts:

$$ \tau_2 = m_2 r_2\,\big[\,l_1\cos q_2\;\ddot q_1 + r_2\,(\ddot q_1 + \ddot q_2)\,\big] $$

**Torque at the shoulder.** Both masses lie beyond the shoulder. The first contributes $r_1 \times m_1 r_1\ddot q_1$. The second is reached by going $l_1$ along the upper arm and then $r_2$ along the forearm, so each part of its force has two lever arms: the part across the upper arm has $l_1 + r_2\cos q_2$, and the part across the forearm has $l_1\cos q_2 + r_2$:

$$ \tau_1 = m_1 r_1^2\,\ddot q_1 + m_2 l_1 (l_1 + r_2\cos q_2)\,\ddot q_1 + m_2 r_2 (l_1\cos q_2 + r_2)(\ddot q_1 + \ddot q_2) $$

**Bodies that are not points.** Each body also resists turning about its own centre of mass, as in [Bones as rigid bodies](rigid-body.md). The upper arm turns at $\ddot q_1$ and needs $I_1\ddot q_1$ more at the shoulder. The forearm turns at $\ddot q_1 + \ddot q_2$ and needs $I_2(\ddot q_1 + \ddot q_2)$, which must pass through both joints.

## The mass matrix

Collect the multipliers of $\ddot q_1$ and $\ddot q_2$:

$$ \begin{pmatrix}\tau_1 \\ \tau_2\end{pmatrix} = \begin{pmatrix} M_{11} & M_{12} \\ M_{12} & M_{22}\end{pmatrix} \begin{pmatrix}\ddot q_1 \\ \ddot q_2\end{pmatrix} $$

$$ \begin{aligned} M_{11} &= I_1 + m_1 r_1^2 + I_2 + m_2\,(l_1^2 + r_2^2 + 2\,l_1 r_2\cos q_2) \\ M_{12} &= I_2 + m_2\,(r_2^2 + l_1 r_2\cos q_2) \\ M_{22} &= I_2 + m_2 r_2^2 \end{aligned} $$

This table is the **mass matrix**: entry $M_{ij}$ is the torque needed at joint $i$ for each unit of acceleration at joint $j$. It plays the part that mass plays in $F = ma$ and rotational inertia plays in $\tau = I\alpha$, but for the whole chain at once, and it changes with the pose through $\cos q_2$.

$M_{12}$ is the coupling. It answers the opening puzzle. With no torque at the elbow, $\tau_2 = 0$ gives $\ddot q_2 = -(M_{12}/M_{22})\,\ddot q_1$: accelerate the shoulder and the elbow accelerates the other way.

## Step 2: terms from velocity

A mass moving round a circle of radius $r$ at angular velocity $\omega$ is always being pulled off a straight path. Differentiate its position $(r\cos\omega t, r\sin\omega t)$ twice and you get $-\omega^2$ times the position: an acceleration of $\omega^2 r$ toward the centre, called **centripetal acceleration**. It needs a force even at steady speed.

When the arm is moving, the forearm's mass has two of these: $l_1\dot q_1^2$ toward the shoulder along the upper arm, and $r_2(\dot q_1 + \dot q_2)^2$ toward the elbow along the forearm. A force along the forearm has no lever arm about the elbow, but the one along the upper arm does, $r_2\sin q_2$. Working out the torque about each joint as before gives extra torques

$$ h_1 = -\,m_2 l_1 r_2\sin q_2\,(2\,\dot q_1\dot q_2 + \dot q_2^2), \qquad h_2 = m_2 l_1 r_2\sin q_2\;\dot q_1^2 $$

Terms with a squared rate are called *centrifugal* and the term with the product $\dot q_1\dot q_2$ *Coriolis*. They are not new forces. They are the price of the geometry changing while the masses are moving, and they vanish when the arm is straight ($\sin q_2 = 0$) or at rest.

## Step 3: gravity

To hold the arm still against gravity each joint must support the weight beyond it, [weight times horizontal lever arm](../rigid/torque.md):

$$ G_1 = (m_1 r_1 + m_2 l_1)\,g\sin q_1 + m_2 r_2\,g\sin(q_1 + q_2), \qquad G_2 = m_2 r_2\,g\sin(q_1 + q_2) $$

with $g = 9.81$ m/s².

## The standard form

Adding the three steps:

$$ M(q)\,\ddot q + h(q, \dot q) + G(q) = \tau $$

In words: joint torques go into accelerating the chain, into turning the moving masses, and into holding the chain up. The sum $h + G$ is what the joints must supply when nothing accelerates; the simulator calls it the **bias**. Every chain of rigid bodies, however long, obeys an equation of this form.

Used left to right, from motion to torque, it is **inverse dynamics**. A simulator needs the other direction, **forward dynamics**: solve the linear equations $M\ddot q = \tau - h - G$ for $\ddot q$, then [step](../rigid/time-stepping.md) $\dot q$ and $q$ forward in time.

## A worked example

Let the upper arm hang ($q_1 = 0$) with the elbow bent 60°, at rest, and let go: $\tau = 0$ and $h = 0$. With $\cos 60° = 0.5$:

| Quantity | Calculation | Result |
|---|---|---|
| $M_{11}$ | $0.01101 + 1.897 \times 0.1634^2 + 0.02101 + 1.561 \times (0.2832^2 + 0.1825^2 + 2 \times 0.2832 \times 0.1825 \times 0.5)$ | 0.3405 kg·m² |
| $M_{12}$ | $0.02101 + 1.561 \times (0.1825^2 + 0.2832 \times 0.1825 \times 0.5)$ | 0.1133 kg·m² |
| $M_{22}$ | $0.02101 + 1.561 \times 0.1825^2$ | 0.0730 kg·m² |
| $G_1 = G_2$ | $1.561 \times 0.1825 \times 9.81 \times \sin 60°$ | 2.420 N·m |

The equations are $0.3405\,\ddot q_1 + 0.1133\,\ddot q_2 = -2.420$ and $0.1133\,\ddot q_1 + 0.0730\,\ddot q_2 = -2.420$. Subtracting the second from the first gives $0.2272\,\ddot q_1 + 0.0403\,\ddot q_2 = 0$, so $\ddot q_2 = -5.64\,\ddot q_1$. Putting that into the second: $(0.1133 - 0.4116)\,\ddot q_1 = -2.420$, so

$$ \ddot q_1 \approx 8.1 \text{ rad/s}^2, \qquad \ddot q_2 \approx -46 \text{ rad/s}^2 $$

The forearm drops, and the upper arm, which was hanging where gravity has no grip on it, is kicked forward. Carrying more digits, the lab shows 8.125 and −45.77.

## Checking by energy

Nothing in this model removes energy, so [kinetic plus potential energy](../rigid/energy.md) must stay constant when no torque acts, and must rise by exactly the work done when one does. The kinetic energy of the chain is $\tfrac12(M_{11}\dot q_1^2 + 2M_{12}\dot q_1\dot q_2 + M_{22}\dot q_2^2)$, and the potential energy is each weight times the height of its centre of mass. A simulation that drifts from this balance has an error in its equations or its time step.

## How the simulator does it for any chain

For five joints, or fifty, nobody writes out formulas like those above. The simulator repeats the same reasoning link by link, in two sweeps ([Featherstone 2008, chapter 5](../appendix/sources.md#featherstone-2008)).

- **Outward, from the trunk to the hand.** Each link's velocity and acceleration are its parent's, carried across the joint, plus what its own joint adds. This is the "accelerations" paragraph of step 1, including the velocity terms of step 2.
- **Inward, from the hand to the trunk.** Each link works out the force and torque it needs for that acceleration, adds what the links beyond it have passed back, and passes the total to its parent. The part of the total that acts about a joint's axis is that joint's torque.

Gravity needs no special case: the trunk is given an upward acceleration of $g$, and every link then asks for the force that holds it up.

Run with the accelerations you want, the two sweeps are inverse dynamics. Run with zero accelerations, they return the bias. The mass matrix comes from a third sweep that treats everything beyond each joint as one combined rigid body ([Featherstone 2008, chapter 6](../appendix/sources.md#featherstone-2008)). The simulator then solves $M\ddot q = \tau - \text{bias}$. In three dimensions each link's velocity is a pair, an angular velocity and a linear one, but the sweeps are the same. The code is `crates/biomech/src/multibody.rs`.

## Try it

<kenoma-lab name="two-link-arm"></kenoma-lab>

1. **Check the worked example.** Before pressing anything, read the mass matrix, 0.340, 0.113 and 0.073 kg·m², and the accelerations, 8.125 and −45.77 rad/s².
2. **Let go.** Press **Play**. The forearm falls and the upper arm swings forward. The lab pauses when the elbow is straight, because a real elbow would stop there and this hinge will not; press Play again to go on. In the energy plot, kinetic and potential energy trade places and their sum stays on the dashed line.
3. **Isolate the coupling.** Choose **No gravity** and set the shoulder torque to 2 N·m. Nothing acts at the elbow, yet the elbow acceleration reads −18.9 rad/s². Press Play and watch the forearm lag.
4. **Predict, then check.** Still without gravity, start with the elbow at 90°. Now $\cos q_2 = 0$, so $M_{12} = M_{22}$. What does that make $\ddot q_2$? Exactly $-\ddot q_1$: the forearm at first keeps its direction in the room while the upper arm turns under it.
5. **Follow the energy with a torque.** In the last run the line "kinetic + potential − work put in" stays flat while the kinetic energy climbs.

## What this model leaves out

- **Something to make the torque.** The shoulder torque here is a number on a slider. Part 4 replaces it with muscle.
- **Joint stops and friction.** The hinges turn freely and without limit. Real joints are stopped by bone, ligament and muscle, which Part 5 adds.
- **The rest of the body.** The shoulder is fixed in space.

## Summary

- In a chain, a torque at one joint accelerates all the joints. The mass matrix $M(q)$ records how.
- Its off-diagonal entry is the coupling; for the arm it is $I_2 + m_2(r_2^2 + l_1 r_2\cos q_2)$.
- Moving masses add centrifugal and Coriolis torques, and gravity adds a holding torque. Together: $M\ddot q + h + G = \tau$.
- The simulator computes these for any chain with an outward sweep for motion and an inward sweep for force, then solves for the accelerations.

**Next:** the numbers in this chapter's table came from somewhere: [Scaling a skeleton to a person](scaling.md).
