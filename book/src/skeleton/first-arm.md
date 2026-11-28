# A first arm: a forearm on a hinge

**The question.** What must the elbow supply to hold a weight in the hand, and to lift it?

This chapter puts the part together into the smallest arm that does something useful. Everything in it is rigid bone and ideal joint, so it cannot make force of its own. A torque at the elbow, set by hand, stands in for the muscles. Working out how large that torque must be tells us exactly what muscles will be asked to provide.

By the end you will be able to compute the elbow torque that holds or lifts a load, predict how the forearm falls when the torque is removed, and account for every joule of energy in the motion.

## The model

- The **upper arm** hangs straight down and is held still.
- The **forearm and hand** are one rigid body on a [hinge](joints.md) at the elbow. For a person 1.75 m tall with a mass of 70 kg, [Scaling a skeleton to a person](scaling.md) gave it a mass of 1.561 kg, centred 0.1825 m from the elbow, with a rotational inertia of 0.0730 kg·m² about the elbow.
- A **weight** of 2 kg sits in the palm, 0.3387 m from the elbow, and is small enough to count as a point.
- The **elbow angle** $\theta$ is zero when the arm is straight and 90° when the forearm is level.
- A **torque** $\tau$ acts at the elbow. Positive torque bends the elbow.

There is one [joint coordinate](joints.md), so the [equation of the chain](chain-dynamics.md) has one row:

$$ I\,\ddot\theta + G(\theta) = \tau $$

with no velocity term, because a single hinge has nothing to couple to.

**The inertia.** The weight adds $m d^2$ to the forearm's inertia: $I = 0.0730 + 2 \times 0.3387^2 = 0.3024$ kg·m². Three quarters of it is the weight.

**The gravity torque.** Each weight pulls straight down, and its lever arm is its horizontal distance from the elbow, which is its distance along the forearm times $\sin\theta$:

$$ G(\theta) = (1.561 \times 0.1825 + 2 \times 0.3387) \times 9.81 \times \sin\theta = 9.440\,\sin\theta \ \text{N}{\cdot}\text{m} $$

## Holding

To hold still, $\ddot\theta = 0$, so $\tau = G(\theta)$. With the forearm level the elbow must supply 9.44 N·m: 2.79 N·m for the forearm and hand themselves, 6.65 N·m for the weight. That is the hardest angle. At 30° the lever arms are half as long and the torque is 4.72 N·m; hanging straight down it is zero.

## Lifting at a steady rate

Raise the forearm at a constant angular velocity $\omega$. The acceleration is still zero, so the torque is still $G(\theta)$, the same as for holding at each angle passed through. What is new is that the torque now does [work](../rigid/energy.md). **Power** is the rate of doing work, in watts (W); one watt is one joule per second. For a torque it is torque times angular velocity:

$$ P = \tau\,\omega $$

At 30° per second, which is 0.5236 rad/s, the power at the start is $9.440 \times 0.5236 = 4.94$ W. The work done between two angles is the torque added up over the angle turned:

$$ W = \int_{90°}^{150°} 9.440\,\sin\theta\,d\theta = 9.440\,(\cos 90° - \cos 150°) = 8.18 \text{ J} $$

That is exactly the height gained by the two weights times their weight. A steady lift turns all of the elbow's work into potential energy.

## Letting go

Set $\tau = 0$ with the forearm level. Then $\ddot\theta = -G/I = -9.440 \div 0.3024 = -31.2$ rad/s²: the forearm starts to fall as a pendulum.

Energy gives its speed at the bottom without solving anything. Level, the weights are $9.440$ J of potential energy above where they will be when the arm is straight. At the bottom all of it is [kinetic energy](../rigid/energy.md), $\tfrac12 I\omega^2$:

$$ \omega = \sqrt{\frac{2 \times 9.440}{0.3024}} = 7.90 \text{ rad/s} $$

The palm is then moving at $7.90 \times 0.3387 = 2.68$ m/s.

## A constant torque

Apply a steady 12 N·m from the level position. It exceeds the 9.44 N·m needed to hold, so the forearm rises: $\ddot\theta = (12 - 9.440) \div 0.3024 = 8.46$ rad/s² at first, and faster as the lever arms shorten.

By the time the elbow has bent to 150°, the torque has turned through 60°, which is 1.047 rad, and done $12 \times 1.047 = 12.57$ J of work. The weights have gained 8.18 J of height. The rest, 4.39 J, is kinetic energy: the forearm arrives turning at $\sqrt{2 \times 4.39 \div 0.3024} = 5.39$ rad/s, with nothing to stop it.

## The energy account

In every case the same balance holds, and the lab reports how far it is from holding:

$$ \text{kinetic} + \text{potential} = \text{what it started with} + \text{work done by the elbow torque} $$

| Case | Work in (J) | Potential gained (J) | Kinetic gained (J) |
|---|---|---|---|
| Hold | 0 | 0 | 0 |
| Steady lift, 90° to 150° | 8.18 | 8.18 | 0 |
| Let go, 90° to 0° | 0 | −9.44 | 9.44 |
| Constant 12 N·m, 90° to 150° | 12.57 | 8.18 | 4.39 |

Holding costs this model nothing: a torque that does not move does no work. A real arm tires while holding a weight still. That difference belongs to muscle, not to bone.

## Try it

<kenoma-lab name="first-arm"></kenoma-lab>

1. **Check the worked example.** The lab starts holding 2 kg with the forearm level. The elbow torque reads 9.440 N·m. The right-hand plot shows the torque needed at every angle, with its peak at 90°.
2. **Predict, then check.** What torque holds the forearm at 30°? Set the starting angle to 30°: 4.720 N·m, half as much.
3. **Lift steadily.** Return to 90° and choose **Lift at a steady rate**. The power starts at 4.94 W and falls as the forearm rises. When the lab stops at 150°, the work done and the potential energy gained are both 8.18 J more than at the start.
4. **Let go.** Choose **Constant torque** and set the torque to 0. The acceleration reads −31.21 rad/s². Press **Play**. The lab pauses as the elbow straightens: the angular velocity is −452.7°/s, which is 7.90 rad/s, and the palm is moving at 2.68 m/s. Press Play again and the forearm swings on past straight, as no real elbow can.
5. **Push with 12 N·m.** The forearm rises and reaches 150° after 0.47 s, where the lab stops it. Work done 12.57 J; kinetic energy 4.39 J.
6. **Predict, then check.** Set the torque to 9 N·m, a little less than holding needs. Does the forearm fall all the way? It sinks, then swings about the angle where gravity's torque is 9 N·m, near 72°.
7. **Load it.** Set the weight to 8 kg and hold. The torque is 29.4 N·m.

The torques come from `Multibody::inverse_dynamics` and the motion from `Multibody::forward_dynamics` in `crates/biomech/src/multibody.rs`.

## What this model leaves out

- **Something to make the torque.** This is the large one. The elbow torque here is a number chosen by hand. In a body it comes from muscles pulling on tendons. How much force a muscle can make, and how that force becomes torque at a joint, is the subject of the next part.
- **Joint stops.** The hinge lets the forearm swing straight through full extension and stops only where the lab says so. Part 5 adds the tissues that stop a real elbow.
- **The rest of the arm.** The upper arm is held still, so nothing has to hold it. [The equations of a moving chain](chain-dynamics.md) showed what happens when it is free.
- **Friction and the wrist.** The hinge turns without loss and the hand stays in line with the forearm.

## Summary

- The forearm on a hinge obeys $I\ddot\theta + G(\theta) = \tau$, with $G = 9.44\sin\theta$ N·m for a 2 kg weight in the hand of a 1.75 m, 70 kg person.
- Holding the forearm level takes 9.44 N·m. Lifting steadily takes the same torque and delivers power $\tau\omega$.
- With no torque the forearm falls as a pendulum and reaches the bottom at 7.90 rad/s.
- Kinetic plus potential energy always equals the starting energy plus the work done by the elbow torque.
- The skeleton is complete and correct, and cannot lift anything by itself.

**Next:** the next part replaces the stand-in torque with muscle, beginning with [what a muscle is](../muscle/anatomy.md).
