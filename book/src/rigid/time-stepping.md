# Stepping through time

**The question.** The torque on a swinging weight changes at every instant. With no formula for the motion, how does a computer find where the weight will be?

It takes many small steps, and in each one it pretends that things change at a steady rate. Every model from here on is advanced this way, because in every one the forces depend on where the parts are and how fast they move. The rule used for a single step decides whether the result can be trusted.

By the end you will be able to step a model by hand with three different rules, say what each rule does to the model's energy, and choose a step size.

## The problem

Take the weight from the last chapter: 2 kg on a light rod of length $L = 0.35$ m, at an angle $\theta$ from hanging straight down. The [torque chapter](torque.md) supplies what we need. The weight's torque about the pivot is $-m\,g\,L \sin\theta$, turning the rod back toward the bottom, and the rotational inertia is $m\,L^2$. So the angular acceleration is

$$ \alpha = \frac{\tau}{I} = -\frac{g}{L} \sin\theta $$

In words: the angular acceleration is set by the angle, and it always points back toward the bottom. Here $g/L = 9.81 \div 0.35 = 28.03$ per second squared.

The acceleration depends on the angle, and the angle on all the acceleration so far, so the shortcut for a steady force no longer works.

The **state** of a model is the set of numbers that says everything about it at one instant. Here it is two numbers, the angle $\theta$ and the angular velocity $\omega$. A **time step** $h$ is a short interval of time. A stepping rule takes the state at one moment and produces the state a time $h$ later.

## Explicit Euler

The simplest rule pretends that, for one step, the velocity and the acceleration keep the values they have at its start:

$$ \theta_\text{new} = \theta + h\,\omega \qquad \omega_\text{new} = \omega + h\,\alpha(\theta) $$

In words: the angle moves on by the old angular velocity times the step, and the angular velocity by the old angular acceleration times the step. This is the **explicit Euler** rule ([Fjordholm, chapter 2](../appendix/sources.md#fjordholm-numerical-odes-2022)).

### Two steps by hand

Release the weight from rest at 60°, which is 1.0472 rad, with a step of 20 ms. The angular acceleration at 60° is $-28.03 \times \sin 60° = -24.27$ rad/s².

| | Angle | Angular velocity |
|---|---|---|
| Start | 1.0472 rad | 0 rad/s |
| After step 1 | $1.0472 + 0.02 \times 0 = 1.0472$ rad | $0 + 0.02 \times (-24.27) = -0.4855$ rad/s |
| After step 2 | $1.0472 + 0.02 \times (-0.4855) = 1.0375$ rad | $-0.4855 + 0.02 \times (-24.27) = -0.9709$ rad/s |

The second step uses $-24.27$ rad/s² again, because the angle did not change in the first. The angle after two steps is 59.44°.

### Why it gains energy

Look at the state after step 1. The weight has not moved, so its potential energy is what it was. Yet it now has angular velocity, and with it a kinetic energy of $\tfrac{1}{2} \times 0.245 \times 0.4855^2 = 0.029$ J. The rule has made energy out of nothing.

For a small swing this can be shown exactly. When $\theta$ is small and measured in radians, $\sin\theta$ is close to $\theta$ itself (at 0.1 rad it is 0.0998), so $\alpha = -k\,\theta$ with $k = g/L$. The height of the weight, $L\,(1 - \cos\theta)$, is then close to $\tfrac{1}{2} L\,\theta^2$, and the energy is $\tfrac{1}{2} m L^2$ times the quantity $\omega^2 + k\,\theta^2$, whose first term comes from the kinetic energy and whose second from the potential. Put the new values from one step into that quantity:

$$ (\omega - h\,k\,\theta)^2 + k\,(\theta + h\,\omega)^2 = (1 + h^2 k)\,(\omega^2 + k\,\theta^2) $$

Multiplied out, the two terms in $\theta\,\omega$ on the left cancel and the rest are all positive. Wherever the weight is in its swing, one step multiplies the energy by $1 + h^2 k$. With $h = 0.02$ s that factor is 1.0112: a gain of 1.1% in every step, fifty times a second. A computed example of explicit Euler adding energy to an oscillator is in [Fjordholm, example 2.2](../appendix/sources.md#fjordholm-numerical-odes-2022).

## Semi-implicit Euler

Swap the two lines, and let the second use the result of the first:

$$ \omega_\text{new} = \omega + h\,\alpha(\theta) \qquad \theta_\text{new} = \theta + h\,\omega_\text{new} $$

In words: update the angular velocity first, then move the angle on by the new angular velocity. This is the **semi-implicit Euler** rule; [Fjordholm, proposition 5.5](../appendix/sources.md#fjordholm-numerical-odes-2022) treats it under the name symplectic Euler. It costs exactly as much as explicit Euler.

Take the same small swing, and write $\omega' = \omega - h\,k\,\theta$ and $\theta' = \theta + h\,\omega'$ for the new values. Then

$$
\begin{aligned}
\omega'^2 + k\,\theta'^2 - h\,k\,\theta'\omega'
 &= \omega'^2 + k\,(\theta + h\,\omega')^2 - h\,k\,(\theta + h\,\omega')\,\omega' \\
 &= \omega'^2 + k\,\theta^2 + h\,k\,\theta\,\omega' \\
 &= \omega'\,(\omega' + h\,k\,\theta) + k\,\theta^2 \\
 &= \omega'\,\omega + k\,\theta^2 \\
 &= \omega^2 + k\,\theta^2 - h\,k\,\theta\,\omega
\end{aligned}
$$

The second line multiplies out the first, where the terms in $h^2$ cancel. The fourth uses $\omega' + h\,k\,\theta = \omega$, and the last uses $\omega' = \omega - h\,k\,\theta$.

In words: the quantity $\omega^2 + k\,\theta^2 - h\,k\,\theta\,\omega$ is exactly the same after the step as before it. It is the energy quantity plus one small term, and that term changes sign four times in every swing. So the energy wobbles about its true value and cannot drift away from it ([Fjordholm, section 5.2 and example 5.7](../appendix/sources.md#fjordholm-numerical-odes-2022)).

## Runge–Kutta 4

Both Euler rules read the rates of change once per step. The **Runge–Kutta 4** rule reads them four times. Write $y$ for the state, here the pair $(\theta,\ \omega)$, and $f(y)$ for its rates of change, the pair $(\omega,\ \alpha(\theta))$:

$$ k_1 = f(y) \qquad k_2 = f\!\left(y + \tfrac{1}{2} h\,k_1\right) \qquad k_3 = f\!\left(y + \tfrac{1}{2} h\,k_2\right) \qquad k_4 = f(y + h\,k_3) $$

$$ y_\text{new} = y + \tfrac{1}{6}\,h\,(k_1 + 2 k_2 + 2 k_3 + k_4) $$

In words: read the rates at the start; use them to reach the middle of the step and read the rates there; use those to reach the middle again and read them again; use those to reach the end and read them a fourth time; then take the whole step with a weighted average of the four readings ([Fjordholm, example 4.3](../appendix/sources.md#fjordholm-numerical-odes-2022)). Each step costs four times as much and is far more accurate.

## Step size and accuracy

A smaller step gives a smaller error. How much smaller depends on the rule. The table gives the size of the error in the angle 0.48 s after release from 60°, measured against a run with steps of a quarter of a millisecond.

| Step | Explicit Euler | Semi-implicit Euler | Runge–Kutta 4 |
|---|---|---|---|
| 20 ms | 4.62° | 2.06° | 0.000 084° |
| 10 ms | 2.36° | 1.03° | 0.000 005 0° |
| 5 ms | 1.19° | 0.51° | 0.000 000 30° |

Halving the step halves the error of both Euler rules. Their error is in proportion to the step, and they are called **first-order** rules. Halving the step divides the error of Runge–Kutta 4 by about 16, which is $2^4$. Its error goes as the fourth power of the step, and it is a **fourth-order** rule ([Fjordholm, lemma 2.5 for explicit Euler, proposition 5.5 for the semi-implicit rule and example 4.3 for Runge–Kutta 4](../appendix/sources.md#fjordholm-numerical-odes-2022)). In this sense semi-implicit Euler is no more accurate than explicit Euler. Its advantage is that its energy does not drift.

## When the step is too large

A rule is **stable** when its results stay within fixed limits however long it runs. Past a certain step size a rule stops being merely inaccurate and becomes unstable ([Fjordholm, chapter 3](../appendix/sources.md#fjordholm-numerical-odes-2022), shows this for explicit Euler on problems whose exact solution decays). For semi-implicit Euler on a small swing, the quantity that the rule keeps constant shows where the limit lies. Completing the square,

$$ \omega^2 + k\,\theta^2 - h\,k\,\theta\,\omega = \left(\omega - \tfrac{1}{2} h\,k\,\theta\right)^2 + k\,\theta^2 \left(1 - \tfrac{1}{4} h^2 k\right) $$

While $h^2 k$ is less than 4, both terms on the right are positive. Their sum is fixed, so neither can grow large, and the state is fenced in. Once $h^2 k$ exceeds 4 the second term is negative, and $\theta$ and $\omega$ can both grow without limit while the sum stays the same. The rule is stable only when

$$ h < \frac{2}{\sqrt{k}} $$

In words: the step must be shorter than 2 divided by the square root of $k$. For this pendulum $\sqrt{k} = 5.294$ per second, and the limit is 0.378 s.

The number $k$ measures how sharply the acceleration responds to a change in position. A stiff part, such as a tendon that pulls back hard when stretched a little, has a large $k$ and forces a small step on the whole model.

The other rules fail in their own ways. Explicit Euler has no safe step on a swing without friction, since $1 + h^2 k$ exceeds 1 for every $h$. Runge–Kutta 4, at a step too large to be accurate but too small to run away, drains energy until the swing dies.

## Try it

Each press of **Step** moves time forward 20 ms, which is one step at the starting settings.

<kenoma-lab name="time-stepping"></kenoma-lab>

1. **Check the hand-worked steps.** With explicit Euler, 20 ms and 60°, press **Step** once. The angle still reads 60°, the angular velocity is −0.485 rad/s, and the energy has risen from 3.433 J to 3.462 J. Press it again: 59.44° and −0.971 rad/s.
2. **Let it run.** Press **Play**. The energy climbs without pause, and on the third plot the state spirals outward where the reference goes round a closed loop. After 4.72 s the weight swings over the top and the run stops. It was let go at 60°, so nothing but the rule could have carried it there.
3. **Predict, then check.** Choose semi-implicit Euler. Will the energy now stay exactly right? Press **Play**. Not exactly: it wobbles, but it stays within about 5% of the true value for the whole run, and the spiral has become a closed loop.
4. **Read the rates four times.** Choose Runge–Kutta 4 and play. The energy plot is a flat line, and after 5 s the error is less than a thousandth of one per cent.
5. **Halve the step.** Go back to explicit Euler at 20 ms and read the last two readouts: the error after about half a second is −4.624°, and halving the step would divide it by 1.96. Switch to Runge–Kutta 4: the divisor is 16.85. The last plot shows the same thing as a shape, a straight line for the Euler rules and a steep curve for Runge–Kutta 4.
6. **Cross the limit.** Choose semi-implicit Euler and a starting angle of 10°, and play. With a step of 320 ms the motion is jagged but stays a small swing for the whole run. With 640 ms the weight is over the top on its second step.
7. **Drain the energy.** Choose Runge–Kutta 4 at 320 ms and play. Nothing in the model removes energy, yet the swing has all but stopped after six seconds.

## Choosing a step

1. Choose the rule for the job: semi-implicit Euler when a model must run long without its energy drifting, Runge–Kutta 4 when each step must be accurate.
2. Find the fastest motion in the model, and start with a step that is a small fraction of the time it takes.
3. Halve the step and run again. If the result you care about changes by less than you can accept, the step is small enough.
4. Keep the energy account. If it does not close, change the step or the rule.

## What this model leaves out

- **Steps that change size.** A rule can estimate its own error and adjust its step as it goes. The simulator has such a rule for runs that must meet a stated accuracy.
- **Rules for stiff parts.** Deformable tissue is so stiff that the rules here would need impractically small steps. The part on solving introduces rules that solve an equation in every step.
- **More than one coordinate.** A real arm has many angles that affect one another. [The equations of a moving chain](../skeleton/chain-dynamics.md) gives the accelerations that these rules then step.

## Summary

- When acceleration depends on position, the motion is found by taking small steps.
- Explicit Euler uses old values for everything, and gains energy at every step.
- Semi-implicit Euler updates velocity first and uses it to move the position. Its energy wobbles but does not drift.
- Runge–Kutta 4 reads the rates of change four times in a step. Halving its step divides its error by 16, against 2 for the Euler rules.
- A step that is too large makes a rule unstable. The stiffest part of a model sets the limit.

**Next:** with force, torque, energy and stepping in hand, we can describe the parts of a skeleton: [bones as rigid bodies](../skeleton/rigid-body.md).
