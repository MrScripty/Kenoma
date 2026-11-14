# Energy and work

**The question.** A weight swinging on a rod speeds up, slows down, stops and turns back, over and over. Is there anything about it that stays the same?

There is: its energy. That matters to a simulator because a simulator makes a great many small calculations, and a mistake in any one of them is hard to see in the motion. Energy is a single number that has to obey a strict rule, so a model that breaks the rule has given itself away. Every later model in this book, from a muscle doing work to a tendon storing it, is checked by keeping account of its energy.

By the end you will be able to work out work, kinetic energy and potential energy, predict the speed of a swinging weight without following its motion, and use an energy account to test a model.

## Work

Push a box across a floor. The effort it takes grows with how hard you push and with how far the box goes. **Work** is the product of the two:

$$ W = F\,d $$

In words: **work equals force times the distance moved along the direction of the force.** $F$ is in newtons and $d$ in metres, so work is in newton metres. One newton metre of work is called a **joule** (J).

Only motion along the force counts. A force that points the way the object moves does positive work. A force that points against the motion does negative work. A force at a right angle to the motion does none. With vectors, work is the [dot product](../math/vectors.md) of the force with the displacement $\mathbf{d}$, the vector from where the object started to where it ended: $W = \mathbf{F} \cdot \mathbf{d}$ ([Dourmashkin, sections 13.4 and 13.8.2](../appendix/sources.md#dourmashkin-energy-work)).

A torque does work in the same way. A force $F$ with lever arm $r$ that turns a body through an angle $\theta$, in radians, moves its point of application a distance $r\,\theta$ along a circle. Its work is $F\,r\,\theta$, and $F\,r$ is the torque:

$$ W = \tau\,\theta $$

In words: work equals torque times the angle turned ([Dourmashkin, section 17.5.1](../appendix/sources.md#dourmashkin-rotational-dynamics)).

## What work becomes

The [chapter on force](force.md) ended with an observation: the work done on the sliding object always equalled the quantity $\tfrac{1}{2} m v^2$. Here is why.

Let a steady net force $F$ act on a mass $m$ that already moves with velocity $v_0$. Its acceleration is $a = F/m$. After a time $t$ it has velocity $v$ and has moved a distance $x$:

$$ v = v_0 + a\,t \qquad x = v_0\,t + \tfrac{1}{2}\,a\,t^2 $$

The first is the starting velocity plus the velocity gained. The second is the average velocity, $v_0 + \tfrac{1}{2}\,a\,t$, multiplied by the time, as in the force chapter. Now square the first:

$$ v^2 = v_0^2 + 2\,a\,v_0\,t + a^2 t^2 = v_0^2 + 2\,a\left(v_0\,t + \tfrac{1}{2}\,a\,t^2\right) = v_0^2 + 2\,a\,x $$

Multiply through by $\tfrac{1}{2} m$ and replace $m\,a$ by $F$:

$$ \tfrac{1}{2} m v^2 - \tfrac{1}{2} m v_0^2 = F\,x $$

The right-hand side is the work done by the force. The quantity on the left has a name. The **kinetic energy** of a moving mass is

$$ K = \tfrac{1}{2}\,m\,v^2 $$

and the result reads: **the work done on an object equals the kinetic energy it gains.** This is the **work–energy relation**. In the force chapter's example, 4 N acting through 4 m did 16 J of work, and the 2 kg object ended at 4 m/s with $\tfrac{1}{2} \times 2 \times 4^2 = 16$ J.

The force need not be steady. Cut the motion into intervals so short that the force hardly changes within each one. The relation holds in every interval. Add the intervals up: the kinetic energy at the end of one is the kinetic energy at the start of the next, so the middle terms cancel in pairs, and the total work equals the kinetic energy at the very end minus the kinetic energy at the very start. That total is the [sum of force times distance over small pieces](../math/integrals.md), $W = \int F\,dx$ ([Dourmashkin, sections 13.3 and 13.6](../appendix/sources.md#dourmashkin-energy-work)).

A spinning body has kinetic energy too. A piece of mass $m_i$ at distance $r_i$ from the axis moves at speed $r_i\,\omega$. Adding $\tfrac{1}{2} m_i (r_i\,\omega)^2$ over all the pieces gives

$$ K = \tfrac{1}{2}\,I\,\omega^2 $$

In words: the kinetic energy of a spinning body is half its rotational inertia times its angular velocity squared ([Dourmashkin, section 16.3.1 for an axis through the centre of mass and example 16.3 for an axis through a pivot](../appendix/sources.md#dourmashkin-rotational-kinematics)). The work done by a torque equals the gain in this energy. Those are the two readouts that stayed equal in the last laboratory of the [torque chapter](torque.md).

## Work stored as height

Lift a mass $m$ slowly through a height $h$. You push up with a force equal to its weight, $m\,g$, through a distance $h$, and do work $m\,g\,h$. Let go, and gravity does that same work on the mass as it falls, turning it into kinetic energy. Your work was stored, and what stored it was the height. **Gravitational potential energy** is

$$ U = m\,g\,h $$

In words: potential energy equals weight times height. The height $h$ is measured up from any level you choose, because only changes in $U$ matter.

Now follow a mass that moves with gravity as the only force doing work. When it drops, gravity does positive work equal to the potential energy lost, and by the work–energy relation the kinetic energy rises by the same amount. When it climbs, the exchange runs the other way. The sum never changes:

$$ K + U = \text{constant} $$

The sum $K + U$ is the **mechanical energy**, and this statement is **conservation of energy** in its simplest form ([Dourmashkin, sections 14.4.1 and 14.5](../appendix/sources.md#dourmashkin-potential-energy)).

## A worked example

A 2 kg weight on a light rod 0.35 m long is held 60° from hanging straight down and let go. The rod pulls on the weight along its own length while the weight moves across it, so the rod does no work. Gravity is the only force that does. At the lowest point all the potential energy has become kinetic, $\tfrac{1}{2} m v^2 = m\,g\,h$, so $v = \sqrt{2\,g\,h}$.

| Quantity | Calculation | Result |
|---|---|---|
| Height at the start, above the lowest point | $0.35 \times (1 - \cos 60°)$ | 0.175 m |
| Potential energy at the start | $2 \times 9.81 \times 0.175$ | 3.43 J |
| Kinetic energy at the lowest point | all of it | 3.43 J |
| Speed at the lowest point | $\sqrt{2 \times 9.81 \times 0.175}$ | 1.853 m/s |

No formula for the motion was needed, only the heights at its two ends. The spinning form agrees: the rotational inertia is $2 \times 0.35^2 = 0.245$ kg·m², the angular velocity at the bottom is $1.853 \div 0.35 = 5.294$ rad/s, and $\tfrac{1}{2} \times 0.245 \times 5.294^2 = 3.43$ J.

## Try it

Each press of **Step** moves time forward 20 ms.

<kenoma-lab name="energy"></kenoma-lab>

1. **Check the worked example.** Before you press anything, the height reads 0.175 m and the potential energy 3.43 J. Step forward to 0.32 s, when the weight is passing the bottom: the speed reads 1.853 m/s, and all but a trace of the energy is kinetic.
2. **Watch the exchange.** Press **Play**. The potential and kinetic bars trade places twice in every swing, and the bar that lays them end to end never changes length. On the first plot, kinetic plus potential lies on the dashed line.
3. **Predict, then check.** Start from 120°. The starting height is three times as great, 0.525 m. Is the speed at the bottom three times as great? No: kinetic energy goes as speed squared, so the speed is only $\sqrt{3}$ times as great, about 3.21 m/s. Step to 0.40 s to see it.
4. **Add damping.** Return to 60°, set the damping to 0.05 N·m·s and play. The swings shrink. Kinetic plus potential falls away from the dashed line, the heat grows, and the readout that adds all three stays at 3.43 J.
5. **Read the second plot.** With no damping the dot runs back and forth along the dashed curve, the speed that energy conservation demands at each height. With damping it falls inside the curve.

## Power, and where energy goes

**Power** is the rate at which work is done, in joules per second, called **watts** (W). A force $F$ on something that moves at velocity $v$ along it works at the rate $P = F\,v$ ([Dourmashkin, section 13.7](../appendix/sources.md#dourmashkin-energy-work)). A torque on something that turns at angular velocity $\omega$ works at the rate $P = \tau\,\omega$ ([section 17.5.3](../appendix/sources.md#dourmashkin-rotational-dynamics)).

Real swings die away. **Damping** is a force or torque that always opposes motion. The laboratory uses the simplest kind, a torque at the pivot in proportion to the angular velocity, $\tau = -c\,\omega$. The constant $c$ sets how strong the damping is and is measured in N·m·s. Its power is $-c\,\omega^2$, which is never positive: damping only ever takes energy out. At 5 rad/s with $c = 0.05$ N·m·s it removes $0.05 \times 5^2 = 1.25$ W.

The energy removed is not destroyed. It becomes **heat**, the energy of the disordered motion of molecules ([Dourmashkin, section 14.8](../appendix/sources.md#dourmashkin-potential-energy), where it is called thermal energy). The account then has three entries, and it still closes:

$$ K + U + \text{heat} = \text{energy at the start} $$

## Energy as a test of a model

A model's motion comes from forces and torques. Its energy comes from positions and speeds. The two are worked out separately, and they agree only if both are right. That makes the energy account an independent check, and this book applies it to every model.

- If nothing adds or removes energy, kinetic plus potential energy must stay constant.
- If something removes energy, mechanical energy must never rise, and the amount removed must equal the amount that has gone missing.
- If something adds energy, as a muscle will, the amount added must equal the amount that has appeared.

A model whose account does not close has an error, either in its equations or in the way it steps them through time.

## What this model leaves out

- **Other stores of energy.** A stretched tendon stores energy as a spring does, and a muscle turns chemical energy into work. Each gets its own entry in the account in the part on muscle, tendon and ligament.
- **Air resistance and the friction of a real joint.** The damping here is the simplest kind that removes energy. The part on real joints replaces it.
- **Error from stepping through time.** The laboratory advances in steps small enough for its account to close to within a millionth of a joule. With larger steps it would not, which is the subject of [the next chapter](time-stepping.md).

## Summary

- Work is force times distance moved along the force, or torque times angle turned.
- Work done on a body equals the kinetic energy it gains: $\tfrac{1}{2} m v^2$ for a moving mass, $\tfrac{1}{2} I \omega^2$ for a spinning body.
- Height stores work as potential energy, $m\,g\,h$. When gravity is the only force doing work, kinetic plus potential energy stays constant.
- Damping removes energy at the rate $c\,\omega^2$ and turns it into heat. Counting the heat, the account still closes.
- A model whose energy account does not close has an error.

**Next:** the swinging weight has no formula for its motion, so a computer has to advance it in small steps, and the energy account will show which ways of stepping can be trusted: [stepping through time](time-stepping.md).
