# Cutting a body into bricks

**The question.** How do you describe the shape of a whole muscle with a list of numbers short enough for a computer to hold?

The blocks of the last chapters were deformed alike everywhere, so one deformation gradient described all of them. A real muscle is not so obliging: in the model of the biceps quoted in the [last chapter](fibres.md), one part of the tissue changed its length by 5 % and another by 35 %. The deformation is a different matrix at every point, and there are endlessly many points. The simulator needs a description with a finite number of unknowns, from which the deformation anywhere can still be worked out.

By the end you will be able to find the position of any point inside a brick from its eight corners, say how the energy of a body and the forces on its corners are built up, and explain why a brick that must keep its volume refuses to bend, and what cures it.

## Corners are the unknowns

The idea is the one used for [adding up small pieces](../math/integrals.md): cut the thing into parts small enough that something simple is true inside each.

Cut the body into small box-shaped pieces. Each piece is an **element**, and this book's elements are **bricks**, with six faces and eight corners. The corners are called **nodes**. Neighbouring bricks share the nodes where they meet, so the body cannot come apart. The simulator stores the position of every node and nothing else about the shape. This way of working is the **finite element method**, and the brick with eight nodes is one of its standard elements ([Bower 2025, sections 8.1.10 and 8.1.12](../appendix/sources.md#bower-solids)); the biceps model of the last chapter was made of about 20,000 of them ([Blemker et al. 2005, section 2.2](../appendix/sources.md#blemker2005)).

The block used in the laboratories so far, 40 mm by 20 mm by 20 mm, is cut into $4 \times 2 \times 2 = 16$ bricks. They have $5 \times 3 \times 3 = 45$ nodes between them, and each node has three coordinates. The whole shape of the block is 135 numbers.

## Position inside a brick

The material between the nodes has to go somewhere too. The rule for where is called **interpolation**: the position of a point inside a brick is a weighted average of the positions of its corners.

**Along one edge.** Take an edge with corners $a$ and $b$, and measure position along it with a number $\xi$ that runs from −1 at $a$ to +1 at $b$. A bit of material at $\xi$ is given the position

$$ \mathbf{x} = \tfrac12(1 - \xi)\,\mathbf{x}_a + \tfrac12(1 + \xi)\,\mathbf{x}_b $$

In words: each corner's position, weighted by how near the point is to that corner. At $\xi = -1$ the weights are 1 and 0, and the point is at $a$. At $\xi = 0$ they are ½ and ½, the midpoint. The weights always add up to 1. An edge stays a straight line between its two corners, and marks spaced evenly along it stay evenly spaced.

**Inside the brick.** Give the brick three such numbers, $\xi$, $\eta$ and $\zeta$, one for each of its directions, each running from −1 to +1. Corner $a$ sits at $(\xi_a,\ \eta_a,\ \zeta_a)$, where each of the three is −1 or +1. Its weight at the point $(\xi,\ \eta,\ \zeta)$ is the product of three edge weights:

$$ N_a = \tfrac18\,(1 + \xi_a\,\xi)\,(1 + \eta_a\,\eta)\,(1 + \zeta_a\,\zeta) $$

and the position of the point is the sum over the eight corners

$$ \mathbf{x} = \sum_{a=1}^{8} N_a\,\mathbf{x}_a $$

In words: **every point of a brick is carried along by its eight corners, each in proportion to its weight there.** At a corner, that corner's weight is $\tfrac18 \times 2 \times 2 \times 2 = 1$ and every other weight has a factor of zero. At the centre all eight weights are ⅛. The same weights, applied to the corner positions of the reference shape, give the point's place in the reference shape, so the rule says where each bit of material was and where it is now ([Bower 2025, section 8.1.11](../appendix/sources.md#bower-solids)).

## The deformation gradient inside a brick

With the position of every bit of material known, the [deformation gradient](deformation.md) follows. It is the rate at which the new position changes as you move through the material, and the new position changes only because the weights do:

$$ F = \sum_{a=1}^{8} \mathbf{x}_a\,(\nabla N_a)^{\mathsf T} $$

In words: the deformation gradient at a point is built from the eight corner positions, each multiplied by the [gradient](../math/derivatives.md) of its weight there, which is how fast that weight changes as you move through the reference shape. The entry in row $i$ and column $j$ is the sum over the corners of the $i$-th coordinate of the corner times the $j$-th part of that gradient.

For one edge the formula is the stretch ratio of the first chapter. The weights of its two corners change at the rates $-1/h$ and $+1/h$ along an edge of reference length $h$, so $F = (x_b - x_a)/h$: new length over old length.

In a brick whose opposite faces are no longer parallel, $F$ changes from point to point, which is what was wanted.

## The energy of a brick, and of the body

The stored energy of a brick is the stored energy density $W$ added up over its volume. The simulator does that sum with eight pieces. It works out $F$ at eight **sample points** inside the brick, two along each direction at $\xi,\ \eta,\ \zeta = \pm 1/\sqrt3 = \pm 0.577$, evaluates $W$ there, and multiplies each value by the share of the brick's reference volume that belongs to that point:

$$ E_\text{brick} = \sum_{g=1}^{8} W(F_g)\,V_g $$

In words: energy density at each sample point, times the volume it stands for, added up. Two points along each direction is the standard choice for this brick, and engineers call them integration points ([Bower 2025, section 8.1.12](../appendix/sources.md#bower-solids)).

The energy of the body is the sum over its bricks:

$$ E = \sum_\text{bricks} E_\text{brick} $$

It is one number that depends on the positions of all the nodes: for the block, a function of 135 coordinates.

## Forces on the corners

The chapter on [rates of change](../math/derivatives.md) ended by saying that a body pushes its ends downhill in stored energy. That is all the simulator needs in order to get forces. The force the tissue exerts on a node is minus the gradient of the energy with respect to that node's position:

$$ \mathbf{f}_n = -\,\frac{\partial E}{\partial \mathbf{x}_n} $$

In words: **move a node a little and see how the stored energy changes; the tissue pushes the node in the direction that lowers the energy, with a force equal to the rate of that change.** Each brick contributes to the forces on its own eight corners, and a node in the middle of a body collects contributions from the eight bricks that meet there.

The block of [two chapters ago](stored-energy.md) shows it at work. Its energy depends on how far its end plate has been moved, and the slope of that energy with the plate's position was the pull on the plate, 1.42 N. The forces on the nodes of the end face add up to exactly that.

## A brick that must keep its volume locks

So far the recipe is simple, and for a material that changes volume easily it works. For tissue it fails, in a way that is easy to miss, because the answer it gives looks reasonable and is badly wrong.

Bend a bar. The material on the outside of the bend is stretched along the bar and the material on the inside is squeezed. To keep its volume, each bit on the outside must thin and each bit on the inside must thicken, by amounts that change steadily across the bar.

A brick cannot follow that. Its shape is fixed by eight corners, and between them everything is the weighted average above. When it is bent, the best its corners can do leaves the sample points on the outer side with a little too much volume and those on the inner side with a little too little. Over the whole brick the two cancel.

Now recall the size of the [bulk modulus](volume.md): thousands of times the shear modulus. If the volume energy $U(J)$ is charged at each sample point, every one of those small gains and losses is punished at that rate. The cheapest thing the bar can do is hardly bend at all. This is called **locking**: an element responds far too stiffly because its corners cannot produce a deformation that keeps the volume at every sample point ([Bower 2025, sections 8.6 and 8.6.2](../appendix/sources.md#bower-solids)).

Counting shows how little room there is. The bar in the laboratory below has 48 bricks and 117 nodes, of which 9 are clamped, leaving $108 \times 3 = 324$ coordinates free to move. Keeping the volume at eight sample points in every brick is $48 \times 8 = 384$ conditions. There are more conditions than there are numbers to adjust. Making the bricks smaller helps only a little, because the count of conditions grows as fast as the count of coordinates, and for a body clamped on one face it even rises towards a limit as the bricks across it multiply, a count that is among the [proved properties](../appendix/proofs.md) and is taken further in [Bricks that can curve](../accuracy/higher-order.md): with bricks half the size in each direction, the bar of the worked example below reaches 44 % of the correct deflection in place of 26 %. The same source notes that this kind of locking cannot be avoided by refining the mesh.

## One volume ratio for each brick

The cure is to ask for less. Instead of the volume ratio at each sample point, use one number for the whole brick, its volume now divided by its volume in the reference shape:

$$ \theta = \frac{\text{volume of the brick now}}{\text{volume of the brick in the reference shape}} = \frac{\sum_g J_g\,V_g}{\sum_g V_g} $$

In words: the **mean volume ratio** $\theta$ is the average of the volume ratios at the eight sample points, each weighted by the volume it stands for. The volume energy is then charged once:

$$ E_\text{brick} = \sum_{g=1}^{8} W_\text{shape}(F_g)\,V_g \;+\; U(\theta)\,\sum_{g=1}^{8} V_g $$

In words: the shape energy is still added up over the eight sample points, and the volume energy is the brick's reference volume times $U$ of its mean volume ratio.

A bent brick, with a little too much volume on one side and a little too little on the other, has a mean volume ratio as good as 1 and pays next to nothing. A brick that really has grown or shrunk pays in full. For the bar, the 384 conditions become 48, against the same 324 free coordinates. The simulator's bricks all work this way. Textbooks describe the method as replacing the volume ratio by its average over the element ([Bower 2025, section 8.6.3](../appendix/sources.md#bower-solids)). One consequence shows in pictures of the stress: the pressure, which comes from $U(\theta)$, is one number for each whole brick, so a picture that colours the corners must average it from the bricks around each corner. At the surface of a body built from its outline, where the surface cuts the bricks, the simulator goes one step further (lane S1): each cut brick's outer corners are tied to a brick wholly inside, and that **aggregate** of bricks keeps one volume ratio between them, which stops the small cut bricks from locking the body near its surface ([Stress at a body's surface](../accuracy/stress.md#stress-at-a-bodys-surface)).

## A yardstick for bending

To see whether a bar of bricks bends correctly, an answer is needed that does not come from bricks. For a slender bar, held fixed at one end and loaded sideways by a force $F$ at the other, there is one. The free end moves by

$$ \delta = \frac{F\,L^3}{3\,E\,I} $$

In words: **the deflection is the load times the cube of the length, divided by three times Young's modulus times the area moment of inertia of the cross-section.** $L$ is the length of the bar and $E$ its Young's modulus. $I$ is the **area moment of inertia**, a measure of how far the area of the cross-section is spread from its centre line; for a rectangle of width $w$ and height $h$ it is $w\,h^3/12$, in m⁴ ([Dourmashkin 2022, sections 26.5 and 26.7](../appendix/sources.md#dourmashkin-elastic-properties)). The formula holds for deflections that are small beside the length. It comes from **beam theory**, the description of a slender bar by the bending of its centre line alone.

Young's modulus has to be worked out from the two constants of our solid. Both are tied to $E$ and to a second constant $\nu$, which will be eliminated ([Bower 2025, section 3.2.5](../appendix/sources.md#bower-solids)):

$$ \mu = \frac{E}{2\,(1 + \nu)} \qquad \kappa = \frac{E}{3\,(1 - 2\nu)} $$

From the first, $1 + \nu = E/2\mu$, so $\nu = E/2\mu - 1$ and $1 - 2\nu = 3 - E/\mu$. Put that in the second:

$$ \kappa = \frac{E}{3\,(3 - E/\mu)} \quad\Longrightarrow\quad 9\kappa - \frac{3\kappa}{\mu}\,E = E \quad\Longrightarrow\quad E = \frac{9\,\kappa\,\mu}{3\kappa + \mu} $$

In words: Young's modulus is nine times the product of the bulk and shear moduli, divided by three times the bulk modulus plus the shear modulus. When $\kappa$ is very much larger than $\mu$ the $\mu$ in the denominator hardly counts and $E$ is $3\mu$, the value found for a solid that keeps its volume in the chapter on [stored energy](stored-energy.md).

## A worked example

A rubber bar 60 mm long and 10 mm square is clamped at one end and loaded with 0.05 N, the weight of about 5 grams, at the other. Its shear modulus is 0.4 MPa, a fit to stretching tests on vulcanised rubber ([Bower 2025, section 3.5.7](../appendix/sources.md#bower-solids)), and its bulk modulus is a thousand times that, 400 MPa. Working in newtons, millimetres and megapascals:

| Quantity | Calculation | Result |
|---|---|---|
| Young's modulus | $9 \times 400 \times 0.4 \div (3 \times 400 + 0.4)$ | 1.1996 MPa |
| Area moment of inertia | $10 \times 10^3 \div 12$ | 833.3 mm⁴ |
| Deflection by beam theory | $0.05 \times 60^3 \div (3 \times 1.1996 \times 833.3)$ | 3.60 mm |

Cut into 48 bricks and given to the simulator, the same bar deflects by 3.40 mm with one volume ratio for each brick, which is 94.5 % of beam theory. With the volume ratio taken at every sample point it deflects by 0.94 mm, 26 %.

## Try it

The bar is clamped to the wall on the left and loaded downwards at its free end. The purple curve is the centre line that beam theory predicts.

<kenoma-lab name="brick-bending"></kenoma-lab>

1. **Check the worked example.** With one average volume ratio for each brick, the bricks give 3.402 mm against beam theory's 3.601 mm, a ratio of 0.945.
2. **Predict, then check.** Choose the volume ratio at each of the eight sample points. Nothing about the bar or the load has changed. The free end now moves 0.945 mm, a ratio of 0.262. The bar looks nearly straight, and nothing in the picture says that it is wrong.
3. **Take away the cause.** Keep that brick and lower the bulk modulus to once the shear modulus, a material that changes volume as easily as shape. The ratio rises to 0.902. Switch back to the average: 0.987. With nothing forcing the volume to stay, the two kinds of brick nearly agree.
4. **Bring it back, step by step.** With the volume ratio at each sample point, raise the bulk modulus to 10, 100 and 1000 times the shear modulus. The ratio falls to 0.743, 0.506 and 0.262. Do the same with the average: 0.959, 0.946 and 0.945. The plot under the laboratory shows both lines.
5. **Push harder.** Before trying: does locking go away under a larger load? Set the bulk modulus to 1000 and the load to 0.1 N. The averaged bricks give 6.74 mm against 7.20 mm; the others give 1.89 mm. Twice the load, twice the deflection, and the same wrong ratio.
6. **Watch the load come on.** Press **Play** with each kind of brick in turn.

## What this model leaves out

- **The last few percent.** Even with the cure, the bar bends 5.5 % less than beam theory says. A brick's edges are straight lines between its corners, and a row of straight pieces is a little stiffer than a smooth curve. Smaller bricks follow the curve better: with bricks half the size in each direction the same bar reaches 97 % of beam theory. [How fine is fine enough?](../accuracy/convergence.md) measures how fast the answer approaches the true one as the bricks shrink, and [Bricks that can curve](../accuracy/higher-order.md) gives bricks curved edges. A brick one through the thickness of a thin sheet shows the same straight-edge stiffness much more strongly, as [Bending a sheet, and why thin bricks refuse to](../interfaces/thin-bending.md) shows.
- **Bodies that are not blocks.** A block cuts neatly into bricks. A muscle does not. [A muscle from its surface](bodies-from-surfaces.md) deals with real shapes.
- **Finding the shape.** This chapter said how the energy and the forces follow from the positions of the nodes. It did not say how to find the positions at which the forces balance. That is the subject of [Finding the shape that balances](equilibrium.md).
- **The cost.** A body of 20,000 bricks has tens of thousands of unknown coordinates. [Solving many equations at once](../solving/linear-systems.md) is about handling that many.

Longer treatments of the averaged volume ratio are listed among the sources as leads: [Nagtegaal, Parks & Rice 1974](../appendix/sources.md#nagtegaal1974), [Simo, Taylor & Pister 1985](../appendix/sources.md#simo1985) and [Bonet & Wood 2008](../appendix/sources.md#bonet-wood-2008), with [Holzapfel 2000](../appendix/sources.md#holzapfel2000) for the split of the energy in [the chapter on volume](volume.md). Only their bibliographic records were checked for this book, and nothing in it is taken from them.

## Summary

- A body is cut into bricks. The positions of the bricks' corners, the nodes, are the only unknowns.
- Inside a brick, position is a weighted average of the eight corner positions, and the deformation gradient follows from the corner positions and the rates of change of the weights.
- The energy of a brick is its energy density added up over eight sample points; the energy of the body is the sum over bricks; the force on a node is minus the gradient of that energy with respect to the node's position.
- A brick that must keep its volume at every sample point locks: a bar of them bent to 26 % of the correct deflection.
- Charging the volume energy once for each brick, on its mean volume ratio, cures it: the same bar bent to 94.5 %.

**Next:** the forces on the nodes are known for any shape. What remains is to find the shape in which they all balance: [Finding the shape that balances](equilibrium.md).
