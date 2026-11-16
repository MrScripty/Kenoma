# Rates of change

**The question.** If you know where your hand is at every moment, how fast is it moving at one particular moment?

A simulator is always converting between where things are and how fast they are changing. Velocity is the rate at which position changes, and acceleration is the rate at which velocity changes. Later, the pull of a stretched tissue turns out to be the rate at which the energy stored in it changes with its length. All of these are the same idea, the rate of change, and this chapter builds it from nothing more than rise over run.

By the end you will be able to find the rate of change of a simple formula, read the slopes of a quantity that depends on several numbers at once, and estimate a rate on a computer, knowing what can go wrong.

## Speed over a shorter and shorter time

A hand moves along a straight line, speeding up as it goes. After $t$ seconds it has travelled $x = t^2$ metres. At 1 s it is at 1 m, and at 2 s it is at 4 m.

In that second it covers 3 m, so its average speed is 3 m/s. But it was speeding up throughout, so at the 1 s mark itself it was moving more slowly than that. To get closer to the speed at that moment, measure over a shorter time. Call the length of time the **step**, $h$. The distance covered during the step is the rise, the step itself is the run, and the estimate is rise over run:

$$ \frac{x(t + h) - x(t)}{h} $$

In words: the change in position divided by the time it took. Starting from $t = 1$ s:

| Step $h$ (s) | Position at $1 + h$ (m) | Rise (m) | Rise ÷ step (m/s) |
|---|---|---|---|
| 1 | 4 | 3 | 3 |
| 0.1 | 1.21 | 0.21 | 2.1 |
| 0.01 | 1.0201 | 0.0201 | 2.01 |
| 0.001 | 1.002001 | 0.002001 | 2.001 |

The estimates close in on 2 m/s. Algebra shows why. The rise is $(1 + h)^2 - 1 = 2h + h^2$, so rise over run is $2 + h$, and as $h$ shrinks toward zero only the 2 is left. Starting from any other moment $t$, the rise is $(t + h)^2 - t^2 = 2th + h^2$, and rise over run is $2t + h$, which closes in on $2t$.

The value that rise over run approaches as the step shrinks is the **derivative**, written

$$ \frac{dx}{dt} = 2t $$

In words: the rate of change of $x$ as $t$ changes. This definition follows [Hartman 2017, section 2.1](../appendix/sources.md#hartman-apex-calculus).

On a graph of position against time, rise over run is the slope of the straight line through two points of the curve. Such a line is a **secant**. As the step shrinks, the second point slides toward the first and the secant swings toward the line that just touches the curve at one point, the **tangent**. The derivative is the slope of the tangent.

## Velocity and acceleration

**Velocity** is the rate of change of position, $v = dx/dt$, in metres per second (m/s). For the hand, $v = 2t$: 2 m/s at the 1 s mark and 4 m/s a second later.

**Acceleration** is the rate of change of velocity, $a = dv/dt$, in metres per second per second (m/s²). For the hand, rise over run of $v = 2t$ is $\big(2(t + h) - 2t\big)/h = 2$ whatever the step, so the acceleration is a steady 2 m/s².

A position in space is a vector, and each of its components has a rate of change of its own. Together those three rates are the velocity vector.

## Five rules

Derivatives of formulas are found with a handful of rules instead of a table of shrinking steps. Each has a short reason. In the rules, $f$ and $g$ stand for quantities that change with $t$, and $f'$ and $g'$ for their derivatives. Angles are measured in **radians**: the angle in radians is the length of the arc it cuts from a circle of radius 1, so a half turn, 180°, is $\pi \approx 3.1416$ radians.

| Rule | In symbols | Why |
|---|---|---|
| Power | the derivative of $t^n$ is $n\,t^{n-1}$ | Multiplied out, $(t + h)^n$ is $t^n + n\,t^{n-1}h$ plus terms with $h^2$ or higher powers. Rise over run is $n\,t^{n-1}$ plus terms that still contain $h$ and vanish as it shrinks. |
| Scale and sum | $(c\,f)' = c\,f'$ and $(f + g)' = f' + g'$ | If a quantity is $c$ times as big, so is its rise. The rise of a sum is the sum of the rises. A fixed number does not rise at all, so its derivative is 0. |
| Product | $(f\,g)' = f'\,g + f\,g'$ | Think of $f$ and $g$ as the sides of a rectangle. When both grow a little, its area grows by two thin strips, one along each side. The small corner where the strips meet vanishes faster than they do. |
| Chain | if $y$ depends on $u$ and $u$ on $t$, then $\dfrac{dy}{dt} = \dfrac{dy}{du} \times \dfrac{du}{dt}$ | Rates multiply. If $u$ changes 3 times as fast as $t$, and $y$ changes 2 times as fast as $u$, then $y$ changes 6 times as fast as $t$. |
| Sine and cosine | the derivative of $\sin t$ is $\cos t$; the derivative of $\cos t$ is $-\sin t$ | A point that goes round a circle of radius 1 at one radian per second is at $(\cos t,\ \sin t)$. It covers one unit of arc each second, at right angles to the arrow from the centre, so its velocity is $(-\sin t,\ \cos t)$. |

The power rule is shown here for whole numbers $n$. The rules are stated in [Hartman 2017, sections 2.3, 2.4 and 2.5](../appendix/sources.md#hartman-apex-calculus).

The chain rule is at work in every moving joint. The length of a muscle depends on the angle of the elbow, and the angle depends on time, so the speed at which the muscle shortens is its change of length per unit of angle multiplied by the rate at which the elbow turns.

As an example of the rules together, $x = \tfrac{1}{2}t^3$ has $dx/dt = \tfrac{1}{2} \times 3t^2 = 1.5\,t^2$, which is 1.5 m/s at $t = 1$ s.

## Estimating a rate on a computer

Where no formula is to hand, a program falls back on rise over run with a small step. Two things then go wrong, at opposite ends.

**Too big a step.** The secant is not the tangent. For $x = t^2$ the estimate is $2t + h$, wrong by exactly $h$. For other smooth curves the error also shrinks in proportion to the step ([Driscoll and Braun 2022, section 5.5](../appendix/sources.md#driscoll-braun-fnc)).

**Too small a step.** A computer stores a number to about 16 digits ([Driscoll and Braun 2022, section 1.1](../appendix/sources.md#driscoll-braun-fnc)). The positions at $t$ and at $t + h$ agree in most of those digits, and subtracting one from the other cancels them, leaving only the few digits in which they differ. With $h = 10^{-12}$ s, a millionth of a millionth of a second, the estimate at $t = 1$ s comes out as 2.0002, right to only four digits. With $h = 10^{-16}$ s the computer can no longer tell $1 + h$ from 1. It measures a rise of zero and reports a speed of zero.

The best step lies between the two. For this estimate it is near $10^{-8}$, the square root of the $10^{-16}$ at which digits run out, and it gives about eight correct digits (the same section 5.5).

## Try it: a shrinking step

The step in this lab is $h = 10^{-n}$ seconds: $n = 0$ is a step of 1 s, $n = 2$ is 0.01 s, and each increase of $n$ by 1 divides the step by ten.

<kenoma-lab name="slope"></kenoma-lab>

1. **Check the worked example.** With $n = 0$ the step is 1 s, the rise 3 m and the estimate 3 m/s, against an exact slope of 2 m/s. Move $n$ to 1, 2 and 3: the estimate reads 2.1, 2.01 and 2.001 m/s while the secant swings onto the tangent.
2. **Predict with the power rule.** Choose $x = \tfrac{1}{2}t^3$. Before looking, work out the exact slope at $t = 1$ s and at $t = 0.5$ s. They are 1.5 m/s and $1.5 \times 0.25 = 0.375$ m/s.
3. **Predict with the sine rule.** Choose $x = 2\sin t$. The exact slope at $t = 1$ s is $2\cos 1 \approx 1.08$ m/s, and at $t = 0$ it is $2\cos 0 = 2$ m/s.
4. **Let the step shrink.** Return to $x = t^2$ at $t = 1$ s with $n = 0$ and press **Play**. In the first plot the estimate settles onto the exact slope and stays there until about $n = 14$, where it starts to wander.
5. **Find the best step.** The second plot shows how far the estimate is from the exact slope, as a power of ten. It falls in a straight line while the step is too big, turns near $n = 8$, and climbs raggedly once digits are being lost.
6. **Predict the end.** What does the estimate read at $n = 16$? Zero: the rise can no longer be measured.

## Slopes on a landscape

Many quantities depend on several numbers at once. The height of the ground depends on where you stand. Take a bowl-shaped valley whose height above its lowest point is

$$ h(x, z) = x^2 + \tfrac{1}{2}z^2 $$

with $x$ and $z$ the two level directions of the world frame, all in metres.

A **partial derivative** is the slope met when one of those numbers changes and the others are held fixed. Walking in the $x$ direction, $z$ does not change, so it is treated as a fixed number when the rules are applied:

$$ \frac{\partial h}{\partial x} = 2x \qquad \frac{\partial h}{\partial z} = z $$

In words: the curly $\partial$ marks a slope along one direction only. The **gradient** is the vector made of the partial derivatives, written $\nabla h = (\partial h/\partial x,\ \partial h/\partial z)$.

To see what the gradient means, take a small step $(\Delta x,\ \Delta z)$ across the ground. The climb is the slope along $x$ multiplied by the distance moved along $x$, plus the same along $z$:

$$ \text{climb} = \frac{\partial h}{\partial x}\,\Delta x + \frac{\partial h}{\partial z}\,\Delta z = \nabla h \cdot (\Delta x,\ \Delta z) $$

That is a dot product, and from [the vectors chapter](vectors.md) it equals the length of the gradient, multiplied by the length of the step, multiplied by the cosine of the angle between them. For a step of fixed length the climb is greatest when the step points along the gradient and most negative when it points the opposite way. It is zero when the step is perpendicular to the gradient: that is a step along a **contour**, a line of equal height. So **the gradient points straight uphill, and its length is the steepness**: the height gained for each metre walked in that direction. Partial derivatives and these properties of the gradient are set out in [Hartman 2017, sections 12.3 and 12.6](../appendix/sources.md#hartman-apex-calculus) and [Long and Keller 2026, sections 11.4 and 11.8](../appendix/sources.md#long-keller-active-calculus-multi).

**Worked example.** Stand at $x = 0.4$ m, $z = 0.6$ m.

| Quantity | Calculation | Result |
|---|---|---|
| Height | $0.4^2 + \tfrac{1}{2} \times 0.6^2$ | 0.34 m |
| Slope along $x$ | $2 \times 0.4$ | 0.8 |
| Slope along $z$ | $0.6$ | 0.6 |
| Steepness | $\sqrt{0.8^2 + 0.6^2}$ | 1 |

The gradient is $(0.8,\ 0.6)$. Uphill lies in that direction, where the ground rises 1 m for each metre walked, and downhill is $(-0.8,\ -0.6)$.

The simulator uses this idea with stored energy in the place of height. A stretched rubber band stores energy, and so does stretched tissue in the body; how much depends on the positions of its ends. The pull it exerts is minus the gradient of that energy: it pushes its ends downhill in energy, and harder where the slope is steeper. [Energy and work](../rigid/energy.md) takes this up.

## Try it: which way is uphill

<kenoma-lab name="gradient"></kenoma-lab>

1. **Check the worked example.** At the start the height reads 0.34 m, the slopes along $x$ and $z$ read 0.8 and 0.6, and the steepness reads 1. The arrow points uphill, across the contour rings at right angles.
2. **Predict, then check.** Move the start to $z = 0$, keeping $x = 0.4$ m. The slope along $z$ becomes 0 and the gradient $(0.8,\ 0)$ points straight along $x$.
3. **Cross to the other side.** Set $x = -0.4$ m. The slope along $x$ changes sign to −0.8: uphill is now toward $-x$.
4. **Find level ground.** Set both controls to 0. Both slopes are zero and so is the gradient. At the bottom of a valley no direction is uphill.
5. **Walk downhill.** Return to the worked example and press **Play**. The marker moves against the gradient, a quarter of a metre per second for each unit of steepness. Its path bends, because the bowl is steeper along $x$, and it slows to a stop at the bottom, where the gradient vanishes.

## What this model leaves out

- **Finding the motion from its rates.** Here the position was given and its rate found. A simulator faces the reverse: it knows the rates and must find the positions. That is the subject of [the next chapter](integrals.md).
- **Curves with corners and jumps.** At a sharp corner there is no single tangent, so no single slope. Contact between tissues produces such corners, and the part on solving deals with contact.

## Summary

- The derivative is the value that rise over run approaches as the step shrinks. On a graph it is the slope of the tangent.
- Velocity is the derivative of position, and acceleration is the derivative of velocity.
- Five rules give the derivative of a formula: power, scale and sum, product, chain, and sine and cosine.
- For a quantity that depends on several numbers, the partial derivatives form the gradient, which points uphill and whose length is the steepness.
- A computer estimate needs a step that is small but not too small: near $10^{-8}$ for rise over run with 16 digits.

**Next:** the reverse question, how to recover a total from its rate: [adding up small pieces](integrals.md).
