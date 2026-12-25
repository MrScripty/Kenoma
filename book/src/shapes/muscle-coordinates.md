# Coordinates that live in the muscle

**The question.** How can every point inside a muscle be given an address of its own, and how does that address say which way the fibres run?

A body of bricks needs a fibre direction in every brick. [A muscle from its surface](../tissue/bodies-from-surfaces.md) found one from the shape alone, with a potential that is 0 at one end and 1 at the other, and the fibres along its slope. Those fibres run from end to end, which suits a muscle like the biceps belly. Many muscles are built otherwise: short fibres slant between two sheets of tendon, and their slant, the pennation angle, sets how much of their pull reaches the tendon ([Fibres at an angle](../muscle/pennation.md)). This chapter gives a muscle coordinates of its own, draws the fibres in those coordinates, and carries them into the muscle.

By the end you will be able to say what a parametrisation of a muscle is and when it is valid, carry a fibre direction from a cube into a muscle by hand, and say what a potential solved on the muscle can and cannot do that a drawn template can.

## A cube that is bent into a muscle

Take a block of jelly with a grid printed through it, and squeeze, stretch and bend it into the shape of a muscle. Every point of the jelly keeps the grid numbers it started with. Those three numbers are an address inside the muscle, and they stay with the bit of muscle they belong to.

Write the block as the **unit cube**, the points $(u, v, w)$ with each number between 0 and 1. Let $u$ run along the muscle, from origin to insertion; $v$ across it; $w$ through its depth, from the face against the bone to the face under the skin. A rule $\phi$ that sends each point of the cube to a point $\mathbf{x} = \phi(u, v, w)$ of the muscle is a **parametrisation** of the muscle, and $(u, v, w)$ are its **muscle coordinates**.

The swept shapes of [the last chapter](swept-sections.md) are parametrisations of this kind: $u$ is the place along the axis, and the section at that place is reached by the two other numbers.

## The Jacobian: what the map does to a small arrow

Draw a short arrow in the cube, one step of size $\Delta u$ along $u$. The map carries its two ends to two points of the muscle, and the arrow between them is, for a short enough step, $\Delta u$ times a fixed arrow: the rate at which $\mathbf{x}$ moves as $u$ grows, written $\partial\phi/\partial u$. There are three such rates, one for each coordinate. Set side by side as the columns of a matrix, they make the **Jacobian** of the map,

$$ J = \begin{pmatrix} \dfrac{\partial\phi}{\partial u} & \dfrac{\partial\phi}{\partial v} & \dfrac{\partial\phi}{\partial w} \end{pmatrix} $$

In words: **column $i$ of the Jacobian is where a unit step along cube coordinate $i$ goes in the muscle.** Any small arrow $\mathbf{t}$ drawn in the cube becomes the arrow $J\mathbf{t}$ in the muscle. This is the same rule by which the deformation gradient carried arrows from a body's reference shape to its deformed shape ([Measuring a change of shape](../tissue/deformation.md)), and its determinant has the same meaning: $\det J$ is the volume of muscle that a unit of volume of the cube becomes. A parametrisation is **valid** where $\det J > 0$: no piece of the cube is squashed flat or turned inside out.

### A worked Jacobian: the spindle

The **spindle** of this chapter's laboratory is 120 mm long. Its section is a rectangle whose half-width swells from 5 mm at the ends to 15 mm in the middle, and whose half-depth swells from 4 mm to 10 mm, both as $\sin \pi u$:

$$ \phi(u, v, w) = \bigl(120\,(u - \tfrac12),\ (2v - 1)\,h_w(u),\ (2w - 1)\,h_d(u)\bigr)\ \text{mm} $$

At the middle of the belly, $u = \tfrac12$, the half-width and half-depth have stopped growing, so their rates of change are zero there. A step along $u$ then moves the point 120 mm per unit of $u$ straight along the muscle; a step along $v$ moves it $2 \times 15 = 30$ mm per unit across; a step along $w$ moves it $2 \times 10 = 20$ mm through the depth. The Jacobian is

$$ J = \begin{pmatrix} 120 & 0 & 0 \\ 0 & 30 & 0 \\ 0 & 0 & 20 \end{pmatrix}\ \text{mm}, \qquad \det J = 72\,000\ \text{mm}^3 $$

so each unit of the cube's volume is 72 cm³ of muscle there.

## Fibres drawn in the cube

Now draw the fibres in the cube, where drawing is easy, and let the map carry them. A field of directions drawn in the cube is a **fibre template**. One study of the hip muscles used four of them, drawn as curves in a unit cube and carried into each muscle by the same map that carried the cube onto the muscle's shape ([Blemker & Delp 2005, Methods](../appendix/sources.md#blemker-delp-2005)):

| Template | Fibres in the cube | A muscle built so |
|---|---|---|
| **parallel** | all along $u$ | fibres from end to end |
| **pennate** | slanted from one face to the opposite face, where sheets of tendon lie | short fibres between two sheets of tendon |
| **curved** | arching through the depth, both ends on one side | both attachments on the same side |
| **fanned** | spread over one face, converging on a narrow part of the other | a broad origin and a narrow tendon |

The fibre direction in the muscle is the template's direction $\mathbf{t}$ carried by the Jacobian and made one unit long:

$$ \mathbf{a} = \frac{J\,\mathbf{t}}{|J\,\mathbf{t}|} $$

In words: **draw the fibre in the cube, push it through the map, and keep only its direction.** Two facts make this safe, and both are among the [proved properties](../appendix/proofs.md#shapes-from-numbers). Where $\det J \ne 0$, an arrow $\mathbf{t}$ that is not zero cannot become the zero arrow, so the direction is always defined. And a template that runs along a face of the cube, with no part along $w$, is carried to a combination of the first two columns of $J$, which both lie along that face's image: fibres drawn along a face of the cube stay on the surface of the muscle, and none leaves through it.

### Worked by hand: a slant in the cube is not the slant in the muscle

Draw a **bipennate** template: fibres in the $u$–$v$ plane at 45° to the $u$ edge of the cube, slanting away from the sheet $v = \tfrac12$ on either side, as if a sheet of tendon ran down the middle of the muscle. At the middle of the spindle's belly, three quarters of the way across, $\mathbf{t} = (\cos 45°, \sin 45°, 0)$.

| Quantity | Calculation | Result |
|---|---|---|
| $J\mathbf{t}$ | $(120 \times 0.7071,\ 30 \times 0.7071,\ 0)$ | $(84.85,\ 21.21,\ 0)$ mm |
| Angle to the muscle's line | $\arctan(21.21 / 84.85) = \arctan(30/120)$ | 14.04° |

The cube is 120 mm long and only 30 mm wide in the muscle, so a slant of 45° in the cube becomes 14° in the muscle. A template's angles are in the cube's units; the muscle's pennation angle is what the Jacobian makes of them.

## A sheet of tendon is a face in the cube

Many muscles have a tendon running into them as a sheet: an **internal tendon**, or **aponeurosis**. In muscle coordinates such a sheet is simply a surface of the cube, a face or a plane through it, such as $v = \tfrac12$ over the half $u > \tfrac12$. A pennate template then starts or ends its fibres on that plane. Where a sheet lies and how long it is are measured numbers: the long head of the biceps, for instance, has an internal tendon 63.8 mm long and 12.0 mm wide ([Walton et al. 2015](../appendix/sources.md#walton2015)).

## The same muscle with a potential

The potential of [A muscle from its surface](../tissue/bodies-from-surfaces.md) solves Laplace's equation inside the body, 0 on the origin and 1 on the insertion, and its fibres run up its slope. Its field lines go from one attachment to the other and never cross, so on a spindle attached at its two ends it can only give fibres that run from end to end. The sheet $v = \tfrac12$ does not exist for it. Two changes let a potential make some pennation:

- **End the fibres on the sheet.** Set the potential to 1 on the sheet as well as on the insertion. Field lines from the origin then end on whichever of the two they meet first.
- **Conduct more along the muscle.** Solve $\nabla \cdot (D\,\nabla u) = 0$ with a conductivity $D$ that is $k$ times larger along the muscle's line than across it. Field lines then run $\sqrt{k}$ times further along the line for each step across, which keeps them from crossing straight over to a sheet or a broad attachment facing them.

The simulator's arm uses both for its broad muscles, with $k$ fitted to each body so that the median fibre is as long as the measured optimal fibre length: between about 31 and 94 for the long head of the biceps, brachialis and the long radial wrist extensor, and up to the limit of 1,000 for two muscles whose fibres stayed short of the measured length even there.

A potential has one property a template lacks, which is that its values cannot overshoot. On a lattice each node's equation makes its value a weighted mean of its neighbours' values. For the plain potential, each trilinear brick links a corner to the three corners diagonally across the faces that meet there and to the one corner diagonally across the brick, each with a quarter of the weight, and to its three neighbours along the edges with none; no weight is negative, and filling bricks only partly scales a brick's weights without changing their signs. A weighted mean with weights that are never negative cannot leave the range of the values it averages, so every potential lies between 0 and 1. This **discrete maximum principle** is one of the [proved properties](../appendix/proofs.md#shapes-from-numbers). It does not cover the potential that conducts more along a direction: with $k = 30$ along one edge of a brick, the corners joined by an edge across it are linked with a negative weight, and the proof says nothing about it.

## Try it: templates against the potential

The red lines are the template's fibres carried into the body. The grey lines are the fibres of a potential solved on the same body, on bricks of 4 mm.

<kenoma-lab name="fibre-template"></kenoma-lab>

1. **Check the worked example.** The spindle with the bipennate template at 45° reads 14.04° at $u = \tfrac12$, $v = \tfrac34$, $w = \tfrac12$. Over all the bricks the template's median angle to the line is 12.69°: away from the middle of the belly the spindle is narrower, and the same 45° becomes less.
2. **The potential has no sheet.** Read the potential's median angle to the line: 0.50°. Its fibres run from end to end, and they are 12.88° from the template's in the median brick.
3. **Predict, then check.** Choose the parallel template. How far apart do you expect the two fields to be? The median angle between them is 0.50°: for a muscle whose fibres do run from end to end, the potential and the template agree.
4. **End the potential on the sheet.** Go back to the bipennate template and choose "end to end and onto the sheet". The potential's median angle to the line rises to 9.63°, but one brick in ten is more than 65° from the template: near the sheet the field lines turn hard and run straight into it.
5. **Conduct along the muscle.** Choose "onto the sheet and conducting 30 times more along". The potential's median angle falls to 3.16°, and nine bricks in ten are now within 24.2° of the template: the field lines are kept along the muscle and meet the sheet at a slant. The template and the potential still disagree by 15.7° in the median brick; only the template says what the angle is.
6. **A muscle on a bone.** Choose the broad flat block, with the unipennate template, whose fibres slant from the bone face $w = 0$ to the surface $w = 1$. Its median angle is 8.25°. The end-to-end potential gives 0.53°.

## Check against measurement

The pennation angle of brachialis has been measured by ultrasound in eight living adults: 9.0° with a standard deviation of 2.0° relaxed, over all the elbow angles tried, and 22 to 30° (a mean of 24.7°, standard deviation 2.4°) fully active with the elbow at a right angle ([Herbert & Gandevia 1995](../appendix/sources.md#herbert1995)). The simulator's arm, whose brachialis fibres come from a potential ending on a sheet near its surface and conducting along it, gave 9.2° relaxed with the elbow nearly straight and 9.5° at a right angle, within the measured spread; fully active at a right angle it gave 11.1°, more than five standard deviations below the measurement. The fibres start at the right angle and do not turn enough when they work.

A template can be drawn to start at 9°, but it is a drawing; how the angle changes under load is not a property of the template but of the tissue's mechanics. Neither way of laying fibres has been compared here with fibre directions measured inside an arm muscle. Such directions can be traced in the calf by diffusion MRI, which follows the movement of water along the fibres; in six adults the fibres of soleus were reported, in the paper's abstract, to be 37 mm long and to slant at 31° ([Bolsterlee et al. 2018](../appendix/sources.md#bolsterlee2018)). Fibres laid from a muscle's outline alone, without such data, ran in directions that "do not match muscle architecture observed in real muscle" in an early study that built muscles from stacks of outlines ([Ng-Thow-Hing & Fiume 2002](../appendix/sources.md#ngthowhing2002)).

## What this model leaves out

- **Measured fibre directions.** The templates are drawn, and their angles are chosen. Where fibres have been digitised one by one in cadavers, the point clouds are not published; no fibre field of an arm muscle measured in a living person is used.
- **The change of angle under load.** That belongs to the tissue's mechanics and to the stiffness of the sheets of tendon, which [Tissue pulling on bone](../tissue/attachment.md) and the chapters on deformable tissue take up.
- **Muscles that branch.** A cube has one origin face and one insertion face. The two heads of the biceps need two cubes tied along a shared sheet.
- **A map for every muscle.** The bodies here are simple shapes of a muscle's size. Building the map for a real muscle means fitting the cube to its surface, as [A muscle from a few numbers](swept-sections.md) did for its outside.

## Summary

- A parametrisation maps the unit cube onto the muscle; $(u, v, w)$ are coordinates that stay with the tissue. It is valid where $\det J > 0$.
- Column $i$ of the Jacobian is where a unit step along coordinate $i$ goes; a template direction $\mathbf{t}$ in the cube becomes $J\mathbf{t}/|J\mathbf{t}|$ in the muscle, always defined where $\det J \ne 0$, and kept on a face when drawn along it.
- A slant in the cube is not the slant in the muscle: 45° in the cube is 14.04° in the middle of the spindle, where the muscle is four times as long as it is wide.
- An internal tendon is a face in the cube. A potential reaches it only if it is made part of its boundary, and conducting more along the muscle keeps the field lines from running straight into it.
- The plain potential's weights are never negative, so its values stay between 0 and 1; the potential that conducts along a direction is not covered by that rule.

**Next:** with coordinates inside the muscle, bricks can be cut along them instead of along a fixed lattice: [Meshes that follow the muscle](conforming-meshes.md).
