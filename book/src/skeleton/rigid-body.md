# Bones as rigid bodies

**The question.** What does a simulator need to know about a bone before it can work out how the bone will move?

Less than you might expect. The arm has three long bones: the **humerus** in the upper arm, and the **radius** and the **ulna** side by side in the forearm. A humerus has a complicated shape, but once we agree that it does not bend, its whole response to pushes and twists is fixed by ten numbers: one for its mass, three for where its balance point is, and six for how hard it is to turn. This chapter finds those numbers and explains what each one does.

By the end you will be able to work them out for a simple shape, move them from one reference point to another, and predict how fast a body spins up about any axis you choose.

## What "rigid" means

A **rigid body** is an object in which the distance between any two of its points never changes. It can move and it can turn, but it cannot stretch, bend or twist.

No real object is perfectly rigid. Bone comes close. Measurements on the dense outer bone of the human thigh show that it gives way permanently once it has been stretched by 0.67 % of its length ([Morgan et al. 2018, table 1](../appendix/sources.md#morgan-bone-2018)). An upper-arm bone 300 mm long therefore cannot change length by more than about 2 mm without being damaged, and in everyday use it changes far less. Meanwhile the elbow beside it turns through well over a right angle, as you can see on your own arm. For working out how an arm moves, treating its bones as rigid loses almost nothing.

## The first number: mass

**Mass**, in kilograms, was introduced in [Force changes motion](../rigid/force.md). It measures how hard the body is to speed up along a line.

## The next three: the centre of mass

Balance a ruler on one finger. The point where it balances is its **centre of mass**: the average position of all its matter, with each piece counted in proportion to its mass.

For pieces of mass $m_1, m_2, \dots$ at positions $\mathbf{p}_1, \mathbf{p}_2, \dots$ the centre of mass is

$$ \mathbf{c} = \frac{m_1 \mathbf{p}_1 + m_2 \mathbf{p}_2 + \cdots}{m_1 + m_2 + \cdots} $$

In words: multiply each position by its mass, add them up, and divide by the total mass. Because a position has three coordinates, so does $\mathbf{c}$.

Take a 1.2 kg forearm whose own centre is 0.125 m from the elbow, joined to a 0.4 kg hand whose centre is 0.33 m from the elbow. Together their centre of mass lies $(1.2 \times 0.125 + 0.4 \times 0.33) \div 1.6 = 0.176$ m from the elbow, nearer the heavier piece.

The centre of mass matters because gravity acts as if the whole weight were concentrated there, and because a force through it speeds the body up without turning it.

## The last six: rotational inertia

In [Torque](../rigid/torque.md) a single small mass $m$ at distance $d$ from an axis had **rotational inertia** $m d^2$, in kg·m², and a torque $\tau$ gave it the angular acceleration $\alpha = \tau / I$. A body is many small masses, so its rotational inertia about an axis is the sum over all of them:

$$ I = \int d^2 \, dm $$

In words: take each small piece of mass $dm$, multiply by the square of its distance $d$ from the axis, and [add up](../math/integrals.md) over the whole body.

Notice that $d$ is measured from the axis. Change the axis and every distance changes. Hold a broom by the middle and twirl it about its handle, then swing it end over end: the same broom, with the same mass, is easy to turn one way and hard the other. Rotational inertia belongs to a body *and an axis*.

### A uniform cylinder

Idealise a forearm as a solid cylinder of mass $m$, radius $r$ and length $L$, with its matter spread evenly.

**About its long axis.** Slice the cylinder into thin tubes. The tube between radius $\rho$ and $\rho + d\rho$ holds the fraction $2\pi\rho\,d\rho \div \pi r^2$ of the mass, all of it at distance $\rho$ from the axis. So

$$ I_\text{along} = \int_0^r \rho^2 \, \frac{2 m \rho}{r^2} \, d\rho = \frac{2m}{r^2} \cdot \frac{r^4}{4} = \tfrac{1}{2} m r^2 $$

**About an axis across it, through its centre.** Lay the long axis along $y$ and turn the cylinder about $z$. A piece at $(x, y, z)$ is at distance $\sqrt{x^2 + y^2}$ from the $z$ axis, so $I = \int y^2\,dm + \int x^2\,dm$.

- The first part depends only on how the mass is spread along the length, evenly from $-L/2$ to $L/2$: $\frac{m}{L}\int_{-L/2}^{L/2} y^2\,dy = \frac{1}{12} m L^2$.
- For the second, a round cross-section looks the same along $x$ as along $z$, so $\int x^2\,dm = \int z^2\,dm$. Their sum, $\int (x^2 + z^2)\,dm$, is the inertia about the long axis, $\frac{1}{2} m r^2$. Each is therefore $\frac{1}{4} m r^2$.

Adding the two parts:

$$ I_\text{across} = \tfrac{1}{12}\, m \,(3 r^2 + L^2) $$

A long thin body has $L$ much greater than $r$, which makes $I_\text{across}$ much greater than $I_\text{along}$.

### The inertia tensor

We do not need a new integral for every axis. Three inertias about the $x$, $y$ and $z$ axes, plus three numbers that record how lopsided the body is between each pair of axes, are enough. They are kept in a symmetric 3×3 [matrix](../math/matrices.md) called the **inertia tensor**, written $\mathsf{I}$. For any axis through the reference point, with unit direction $\mathbf{n}$, the inertia about that axis is

$$ I_\mathbf{n} = \mathbf{n} \cdot (\mathsf{I}\,\mathbf{n}) $$

In words: multiply the direction by the tensor, then take the [dot product](../math/vectors.md) with the direction again. A symmetric 3×3 matrix has six independent entries, which are the six numbers promised above.

For every body there are three perpendicular directions, its **principal axes**, along which the lopsidedness numbers vanish and the tensor has entries only on its diagonal. For the cylinder they are its long axis and any two axes across it:

$$ \mathsf{I} = \begin{pmatrix} I_\text{across} & 0 & 0 \\ 0 & I_\text{along} & 0 \\ 0 & 0 & I_\text{across} \end{pmatrix} $$

An axis tilted by an angle $\theta$ away from the long axis has $\mathbf{n} = (0, \cos\theta, \sin\theta)$, and the rule gives $I_\mathbf{n} = I_\text{along}\cos^2\theta + I_\text{across}\sin^2\theta$. The definitions here follow [Peraire and Widnall's notes on the inertia tensor](../appendix/sources.md#peraire-widnall-inertia-2009).

### Moving the reference point: the parallel-axis rule

The simplest tensor is the one about the centre of mass. But a forearm turns about the elbow, at one end. Suppose we know the inertia $I_\text{c}$ about an axis through the centre of mass and want it about a parallel axis a distance $d$ away. Put the centre of mass at the origin, the first axis along $z$, and the second through $(d, 0, 0)$. A piece at $(x, y)$ is at squared distance $(x - d)^2 + y^2 = x^2 + y^2 - 2 d x + d^2$ from the new axis. Add up over the body:

$$ I = \int (x^2 + y^2)\,dm \;-\; 2d\int x\,dm \;+\; d^2\int dm = I_\text{c} + m d^2 $$

The middle term is zero because $\int x\,dm$ is the total mass times the $x$ coordinate of the centre of mass, which we placed at zero. This is the **parallel-axis rule**: moving the axis away from the centre of mass by $d$ adds $m d^2$.

## A worked example

A forearm as a uniform cylinder: $m = 1.2$ kg, $L = 0.25$ m, $r = 0.04$ m. A torque of 0.1 N·m acts about each axis in turn, from rest.

| Axis | Inertia | Result (kg·m²) | $\alpha = 0.1 \div I$ (rad/s²) | Angle after 0.5 s |
|---|---|---|---|---|
| Along the length | $\frac{1}{2} \times 1.2 \times 0.04^2$ | 0.00096 | 104.2 | 746° |
| Across, through the centre | $\frac{1}{12} \times 1.2 \times (3 \times 0.04^2 + 0.25^2)$ | 0.00673 | 14.86 | 106° |
| Across, through one end | $0.00673 + 1.2 \times 0.125^2$ | 0.02548 | 3.92 | 28° |

The angle is $\frac{1}{2}\alpha t^2$, the turning version of the distance formula in [Force changes motion](../rigid/force.md). The same torque that spins the cylinder twice round its own length in half a second moves it 28° when it must swing about its end.

## Try it

The lab spins this cylinder on an axle. The forearm bones are drawn inside it so that you can see it turn. The orange arrow along the axle shows the torque: seen with the arrow pointing at you, the torque turns the body anticlockwise.

<kenoma-lab name="inertia-axes"></kenoma-lab>

1. **Check the worked example.** The lab starts with the axle across the cylinder at one end. The lab shows inertia in thousandths of a kg·m², so that small values keep their digits: it should read 25.48, which is 0.02548 kg·m². The angular acceleration is 3.92 rad/s². Step to 0.5 s: the angle is 28°.
2. **Move the axle to the centre of mass.** The inertia drops to 6.73, by exactly $m d^2 = 0.01875$ kg·m².
3. **Predict, then check.** Set the tilt to 0° so that the axle runs along the length. How many times larger will the angular acceleration be? The inertia falls to 0.96 and the acceleration rises sevenfold, to 104 rad/s².
4. **Tilt the axle halfway.** At 45° through the centre the inertia is 3.845, the average of the two principal values. The right-hand plot shows the whole curve.
5. **Lengthen the cylinder.** With the axle across one end, raise the length from 0.25 m to 0.35 m. Predict the change first. The inertia nearly doubles, from 25.48 to 49.48, for a body only 40 % longer.
6. **Follow the energy.** In every run the work done by the torque equals the kinetic energy, as in [Energy and work](../rigid/energy.md).

## Check against measurement

A real forearm is thicker near the elbow than near the wrist. Measurements of living young men ([de Leva 1996, table 4](../appendix/sources.md#deleva1996)) put the forearm's centre of mass 45.7 % of the way from elbow to wrist, where the uniform cylinder says 50 %. They give an inertia across the forearm equal to that of a point mass placed 26.5 % of the forearm's length from the centre of mass. The cylinder above gives 30.0 %, which makes its inertia 28 % too large. About the long axis the measured figure is 12.1 % and the cylinder's is 11.3 %. The cylinder shows how the three numbers behave; [Scaling a skeleton to a person](scaling.md) replaces it with the measured values.

## What this model leaves out

- **Real shape and uneven density.** Bone, muscle and fat are spread unevenly. Measured segment data take their place in [Scaling a skeleton to a person](scaling.md).
- **Soft tissue that moves.** Muscle bulges and shifts on the bone as a limb moves, so a limb segment is not quite rigid. Part 6 treats tissue as a deforming solid.
- **Bones that bend.** Bones bend and twist a little under load, and in a curl that moves the hand by millimetres; [How much does a bone bend?](../arm/bone-bending.md) works it out.
- **Turning about a line that itself moves.** Here the axle is fixed. A bone that turns about several axes at once is described in [Turning in three dimensions](rotation.md).

The functions used here are in `crates/biomech/src/inertia.rs`.

## Summary

- A rigid body is described for motion by its mass, its centre of mass and its inertia tensor: ten numbers.
- The centre of mass is the mass-weighted average position.
- Rotational inertia is the sum of mass times squared distance from an axis, so it depends on the axis. The inertia tensor gives it for every axis: $I_\mathbf{n} = \mathbf{n}\cdot(\mathsf{I}\,\mathbf{n})$.
- Moving the axis a distance $d$ from the centre of mass adds $m d^2$.

**Next:** to use the tensor we must know which way the bone is facing, which needs a way to describe [turning in three dimensions](rotation.md).
