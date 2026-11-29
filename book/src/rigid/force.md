# Force changes motion

**The question.** If you know every push and pull on an object, can you say where it will be one second from now?

You can, and the rule that lets you is the first thing a body simulator needs. A simulator never moves a bone directly. A muscle pulls, the pull is a force, and the force changes how the bone is moving. Every later chapter adds a new source of force. This chapter is about what a force does once you have it.

By the end you will be able to predict the motion of one object under a steady force, and check that prediction two ways.

## Three words for motion

We describe where something is and how that is changing with three quantities.

- **Position** is where the object is, measured in metres (m) from a starting mark. We write it $x$.
- **Velocity** is how fast the position is changing, in metres per second (m/s). We write it $v$. A velocity of 2 m/s means the object covers 2 metres every second.
- **Acceleration** is how fast the velocity is changing, in metres per second per second (m/s²). We write it $a$. An acceleration of 2 m/s² means the velocity grows by 2 m/s every second.

Each one is the rate of change of the one before it. That chain is the whole structure of motion: acceleration changes velocity, and velocity changes position.

## The rule

Push a shopping trolley and it speeds up. Push twice as hard and it speeds up twice as quickly. Load it with twice the weight and the same push speeds it up half as quickly.

That everyday experience is Newton's second law:

$$ a = \frac{F}{m} $$

In words: **acceleration equals force divided by mass.**

- $F$ is the **net force**: all the pushes and pulls on the object added together. It is measured in newtons (N). One newton is the force that makes one kilogram speed up by 1 m/s every second.
- $m$ is the **mass**: how much stuff the object is made of, in kilograms (kg). Mass measures how hard the object is to speed up.

Notice what the rule does not say. A force does not set the object's position, and it does not set its velocity. It sets the acceleration, the rate at which velocity changes. An object with no net force on it keeps whatever velocity it already has.

This statement of the law, for an object whose mass stays the same, follows [Dourmashkin's mechanics notes, sections 7.3–7.4](../appendix/sources.md#dourmashkin-newtons-laws).

## From a steady force to a position

Suppose the force never changes and the object starts at rest at the mark. Then the acceleration never changes either, and we can work out the motion in two steps.

**Step 1: velocity.** The velocity grows by $a$ every second. After $t$ seconds it has grown $t$ times:

$$ v = a\,t $$

**Step 2: position.** The velocity was 0 at the start and $a\,t$ at the end, and it grew steadily in between. So its average over the whole time was half the final value, $\tfrac{1}{2} a\,t$. Distance is average velocity multiplied by time:

$$ x = \tfrac{1}{2}\,a\,t \times t = \tfrac{1}{2}\,a\,t^2 $$

The $t^2$ matters. Doubling the time doubles the velocity but quadruples the distance, because the object spends the extra time moving faster.

## A worked example

A 2 kg object is pushed with a steady 4 N.

| Quantity | Calculation | Result |
|---|---|---|
| Acceleration | $4 \div 2$ | 2 m/s² |
| Velocity after 1 s | $2 \times 1$ | 2 m/s |
| Position after 1 s | $\tfrac{1}{2} \times 2 \times 1^2$ | 1 m |
| Velocity after 2 s | $2 \times 2$ | 4 m/s |
| Position after 2 s | $\tfrac{1}{2} \times 2 \times 2^2$ | 4 m |

## Try it

The lab below runs exactly this model. Press **Step** to move time forward a tenth of a second, or **Play** to let it run.

<kenoma-lab name="force"></kenoma-lab>

1. **Check the worked example.** Leave the force at 4 N and the mass at 2 kg. Step forward to 2 s. The position should read 4 m and the velocity 4 m/s.
2. **Predict, then check.** Before touching anything: if you double the mass to 4 kg, where will the object be at 2 s? Now try it. The acceleration halves, so the position is 2 m.
3. **Reverse the force.** Set the force to −4 N. The object accelerates the other way. A negative force is a push toward the negative side of the ruler.
4. **Remove the force.** Set the force to 0. The object stays where it is, because it started at rest and nothing is changing its velocity.
5. **Read the curves.** The velocity plot is a straight line and the position plot is a curve that gets steeper. The steepness of the position curve at any moment is the velocity at that moment.

## A second way to check

The lab also reports two numbers that we have not explained yet: the **work done by the force** and the **kinetic energy**. Watch them as time runs. They are always equal.

That is not a coincidence, and it gives us an independent check on any simulation. Work is force multiplied by the distance moved, $F\,x$. Kinetic energy is $\tfrac{1}{2} m v^2$. Substitute the formulas above and both come out as $\tfrac{1}{2} m a^2 t^2$. For the worked example at 2 s, both are 16 joules. The chapter on [energy](energy.md) explains why this must be so, and uses it to catch errors.

## What this model leaves out

- **Friction and air resistance.** Real objects on real surfaces slow down. Here nothing opposes the motion.
- **Changing forces.** A muscle's pull changes from moment to moment. When the force is not steady, the two-step shortcut above no longer works, and we have to step through time in small pieces. That is the subject of [Stepping through time](time-stepping.md).
- **Rotation.** This object slides without turning. Bones mostly turn, about joints. The next chapter adds that.

## Summary

- Force does not set position or velocity. It sets acceleration: $a = F/m$.
- Acceleration changes velocity, and velocity changes position.
- Under a steady force from rest, $v = a\,t$ and $x = \tfrac{1}{2} a\,t^2$.
- The work done by the force always equals the kinetic energy gained, which gives a second way to check a result.

**Next:** bones turn about joints, so we need the turning version of force: [torque](torque.md).
