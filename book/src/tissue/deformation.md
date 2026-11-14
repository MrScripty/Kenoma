# Measuring a change of shape

**The question.** How do you say, in numbers, how a piece of soft tissue has been stretched, squeezed and turned?

Up to now every muscle in this book was a line with a length, and a tendon was a spring. A real muscle is a lump of soft material. It thickens when it shortens, it presses on its neighbours, and one part of it can stretch while another part does not. Before a simulator can work out any force in such a lump, it needs a way to measure how each small piece of it has changed shape.

By the end you will be able to read a deformation gradient, use it to find how much any line drawn in the material has been stretched, and tell from it whether the material has kept its volume.

## Two shapes of one body

Draw two ink marks 10 cm apart on a rubber band and pull the band until the marks are 13 cm apart. To describe what happened you need two shapes of the same band: the one it had before and the one it has now.

The **reference shape** of a body is the shape all changes are measured from. For the rubber band it is the band lying slack on the table. The **deformed shape** is the shape the body has now. A **deformation** is the rule that says where every point of the reference shape has gone.

The ink marks matter. They stay on the same bits of rubber, so they let us follow the material itself. Everything in this chapter is about lines drawn in the material and what becomes of them.

## One number for a rubber band

For the band, one number says it all. The **stretch ratio** of a line drawn in the material is its length now divided by its length in the reference shape:

$$ \lambda = \frac{l}{l_\text{ref}} $$

In words: **stretch ratio equals new length divided by old length.** It has no unit. For the band, $\lambda = 13 \div 10 = 1.3$. A stretch ratio of 1 means no change, more than 1 means longer, and less than 1 means shorter.

The chapter on [tendon](../muscle/tendon.md) used strain, the stretch as a fraction of the unstretched length. The two say the same thing: strain is $\lambda - 1$, here 0.3 or 30 %.

## A block needs a matrix

A block of tissue can do more than a band. It can lengthen along one direction while it thins along another, its layers can slide over one another, and the whole of it can turn. One number cannot hold all that. A matrix can.

Take a block and suppose, to begin with, that every part of it is deformed alike. Pin one point of it at the origin. Draw a small arrow $\mathbf{a}$ in the material, from one bit of tissue to another. After the deformation the same two bits of tissue are joined by a new arrow $\mathbf{a}'$. The chapter on [matrices](../math/matrices.md) showed that a move which treats the whole block alike is described by a matrix, and that the matrix carries any arrow to its new place:

$$ \mathbf{a}' = F\,\mathbf{a} $$

In words: **the new arrow is the matrix $F$ applied to the old arrow.** The matrix $F$ is called the **deformation gradient**. Its entries have no unit, because they turn lengths into lengths.

From the matrices chapter we also know how to read $F$: its columns are where the three axes go. The first column is what becomes of an arrow one unit long drawn in the material along $x$, the second of one along $y$, the third of one along $z$.

The word "gradient" comes from another way of saying the same thing. Write $\mathbf{X}$ for the place of a bit of material in the reference shape and $\mathbf{x}$ for its place now. Move a little way $\mathbf{a}$ through the material and the new position changes by $F\,\mathbf{a}$. So each entry of $F$ is a [rate of change](../math/derivatives.md): the entry in row $i$ and column $j$ is how fast the $i$-th coordinate of the new position changes as you move through the material along the $j$-th axis,

$$ F_{ij} = \frac{\partial x_i}{\partial X_j} $$

In a real muscle the deformation differs from place to place, and then $F$ is a different matrix at every point. Nothing else changes, as long as the arrow is short. A line drawn in the material may be bent into a curve, but a short enough piece of it is still straight, and it is carried by the $F$ of the place where it lies. However complicated the deformation, a small arrow is only stretched and turned ([Bower 2025, section 2.2.4](../appendix/sources.md#bower-solids)).

## Stretch along a direction

The stretch ratio of the arrow follows at once. Its old length is $|\mathbf{a}|$ and its new length is $|F\,\mathbf{a}|$, so

$$ \lambda = \frac{|F\,\mathbf{a}|}{|\mathbf{a}|} $$

In words: apply $F$ to the arrow, then divide the length of the result by the length you started with. The answer depends on the direction of the arrow. A block pulled along its length has a stretch ratio above 1 for an arrow along its length, below 1 for an arrow across it, and something in between for a slanting arrow.

## The volume ratio

The matrices chapter gave one more tool. The determinant of a matrix is the factor by which the move multiplies volume. For a deformation gradient this number gets its own name and letter. The **volume ratio** is

$$ J = \det F $$

In words: **the volume ratio is the volume of a small piece of material now, divided by its volume in the reference shape.** A value of 1 means the piece has kept its volume, 1.05 means it has grown by 5 %, and 0.9 means it has lost a tenth.

For a stretch along the axes, with stretch ratios $\lambda_x$, $\lambda_y$ and $\lambda_z$, the columns of $F$ are $(\lambda_x,\ 0,\ 0)$, $(0,\ \lambda_y,\ 0)$ and $(0,\ 0,\ \lambda_z)$, and the determinant is their product:

$$ J = \lambda_x\,\lambda_y\,\lambda_z $$

A piece of real material cannot be squashed to nothing or turned inside out, so $J$ is always greater than zero. A material that keeps its volume has $J = 1$ everywhere ([Bower 2025, section 2.2.6](../appendix/sources.md#bower-solids)). Two chapters from now that single condition will explain why a muscle bulges.

## Turning changes nothing that matters

Stretch a block, then turn the whole of it by some angle, as a muscle is carried round when the elbow bends. Two moves in a row are one matrix multiplied by another, with the first move on the right ([Bower 2025, section 2.2.5](../appendix/sources.md#bower-solids)). If the stretch is $U$ and the turn is the rotation $R$, the deformation gradient of the two together is

$$ F = R\,U $$

Its entries are different from those of $U$. A block that was stretched along $x$ and then turned upright has its stretch in the second row of $F$, not the first.

Yet the tissue cannot tell that it has been turned. Two facts from the matrices chapter show that the measures above cannot tell either.

- **A rotation never changes a length.** So $|R\,U\,\mathbf{a}| = |U\,\mathbf{a}|$, and the stretch ratio of every arrow is the same with the turn as without it.
- **The determinant of a product is the product of the determinants, and a rotation has determinant 1.** So $\det(R\,U) = 1 \times \det U$, and the volume ratio is the same with the turn as without it.

This is why stretch ratios and the volume ratio, and not the bare entries of $F$, are what the next chapters build on. A law for tissue that depended on the entries themselves would make a muscle pull differently when the arm merely pointed another way.

## A worked example

A block of tissue is 40 mm long and 20 mm square. Lay it along the $x$ axis. It is pulled until it is 52 mm long, and its sides draw in from 20 mm to 18 mm.

The stretch ratios along the axes are $52 \div 40 = 1.3$ and $18 \div 20 = 0.9$, so

$$ F = \begin{pmatrix} 1.3 & 0 & 0 \\ 0 & 0.9 & 0 \\ 0 & 0 & 0.9 \end{pmatrix} $$

On the side of the block, an arrow is drawn in the material from one point to another 20 mm further along and 15 mm further up: $\mathbf{a} = (20,\ 15,\ 0)$ mm.

| Quantity | Calculation | Result |
|---|---|---|
| Arrow after the deformation | $(1.3 \times 20,\ \ 0.9 \times 15,\ \ 0.9 \times 0)$ | $(26,\ 13.5,\ 0)$ mm |
| Length of the arrow before | $\sqrt{20^2 + 15^2}$ | 25 mm |
| Length of the arrow after | $\sqrt{26^2 + 13.5^2} = \sqrt{858.25}$ | 29.30 mm |
| Stretch ratio along the arrow | $29.30 \div 25$ | 1.172 |
| Volume ratio | $1.3 \times 0.9 \times 0.9$ | 1.053 |
| Volume before | $4 \times 2 \times 2$ cm | 16 cm³ |
| Volume after | $1.053 \times 16$ | 16.85 cm³ |

The slanting arrow has been stretched by less than the 1.3 of the block's length, because part of it lies across the block, where the material has shortened. And this block has gained 5.3 % in volume: its sides did not draw in far enough to make up for its extra length.

Now turn the stretched block by 30° about the $z$ axis. The rotation has columns $(\cos 30°,\ \sin 30°,\ 0) = (0.866,\ 0.5,\ 0)$, $(-0.5,\ 0.866,\ 0)$ and $(0,\ 0,\ 1)$, and multiplying it into the stretch gives

$$ F = \begin{pmatrix} 0.866 \times 1.3 & -0.5 \times 0.9 & 0 \\ 0.5 \times 1.3 & 0.866 \times 0.9 & 0 \\ 0 & 0 & 0.9 \end{pmatrix} = \begin{pmatrix} 1.126 & -0.45 & 0 \\ 0.65 & 0.779 & 0 \\ 0 & 0 & 0.9 \end{pmatrix} $$

Four entries have changed. The arrow is now $(1.126 \times 20 - 0.45 \times 15,\ \ 0.65 \times 20 + 0.779 \times 15,\ \ 0) = (15.77,\ 24.69,\ 0)$ mm. Its length is $\sqrt{15.77^2 + 24.69^2} = 29.30$ mm, as before, and the determinant is $(1.126 \times 0.779 + 0.45 \times 0.65) \times 0.9 = 1.053$, as before.

## Try it

The block is cut into small bricks so that you can see how its material moves; the chapter on [bricks](elements.md) explains them. Here they only carry the shape.

<kenoma-lab name="deformation-gradient"></kenoma-lab>

1. **Check the worked example.** With the settings as they are, the entries of $F$ read 1.3, 0, 0, 0.9 and 0.9, the volume ratio 1.053 and the volume 16.85 cm³. The arrow reads $(26,\ 13.5)$ mm, 29.30 mm long, with a stretch ratio of 1.172. The volume ratio measured on the bricks agrees with the determinant.
2. **Predict, then check.** Set the arrow's part across to 0, so that it lies along the block. What is its stretch ratio now? Exactly 1.3: an arrow along the length is stretched as the length is.
3. **Turn the block.** Put the arrow back to 15 mm across and set the turn to 30°. The entries of $F$ become 1.126, −0.45, 0.65 and 0.779. The volume ratio and the stretch ratio along the arrow do not move.
4. **Shear it.** Set the turn back to 0 and the shear to 0.5. The top of the block slides along by half a millimetre for each millimetre of its height, which has already been thinned to 0.9, so the entry in row 1, column 2 reads $0.5 \times 0.9 = 0.45$. The arrow is stretched much more, to 1.417, yet the volume ratio is still 1.053: sliding layers over one another changes no volume.
5. **Try to keep the volume.** Set the shear to 0, the stretch along the length to 1.55 and the stretch across to 0.8. The volume ratio reads 0.992. To keep the volume exactly, the three stretch ratios must multiply to 1, so the stretch across would have to be $1 \div \sqrt{1.55} = 0.803$.
6. **Watch it happen.** Press **Play**. The block moves from its reference shape to the shape you set, and the readouts follow.

## What this model leaves out

- **Force.** A deformation gradient says how the material has moved and nothing about what it took to move it. [Stored energy and stress](stored-energy.md) adds that.
- **A deformation that differs from place to place.** The block here is deformed alike everywhere, so one matrix serves all of it. [Cutting a body into bricks](elements.md) gives each small region its own.
- **Speed.** The measures here compare two shapes and do not say how fast one became the other. [Fibres that feel their own speed](fibre-speed.md) brings the rate of stretching in.

## Summary

- A deformation is measured from a reference shape. The deformation gradient $F$ carries a small arrow drawn in the material to its new place: $\mathbf{a}' = F\,\mathbf{a}$.
- The stretch ratio along an arrow is $|F\,\mathbf{a}| \div |\mathbf{a}|$: new length over old length.
- The volume ratio is $J = \det F$: new volume over old volume. It is always above zero, and it is 1 for a material that keeps its volume.
- Turning a deformed body changes the entries of $F$ but leaves every stretch ratio and the volume ratio as they were.

**Next:** a deformed material pulls back, and how hard it pulls is set by the energy it has stored: [Stored energy and stress](stored-energy.md).
