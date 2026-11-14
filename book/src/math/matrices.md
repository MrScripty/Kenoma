# Matrices: machines that move points

**The question.** How do you describe, in numbers, a bone that has turned or a muscle that has changed shape?

A vector places one point, but a bone is made of countless points, and when the elbow bends they all move together by one rule. The same is true of a small piece of muscle as it shortens and thickens. A simulator stores each such rule as a small grid of numbers called a matrix, and then asks it questions. Where did this point go? Did this piece of tissue keep its volume? How is the move undone?

By the end you will be able to apply a matrix to a point, read what it does from its columns, combine two matrices in the right order, and tell from one number whether a move changes volume.

## A rule that moves points

Picture a block of soft rubber with one corner pinned at the origin. Turn it, stretch it, or push its top sideways. Every point of the block goes to a new place. Suppose the move treats the whole block alike, so that straight lines stay straight and evenly spaced marks stay evenly spaced. Such a move is called **linear**, and three arrows describe it completely: the places where the points one metre along $x$, one metre along $y$ and one metre along $z$ end up. Call them $\mathbf{c}_1$, $\mathbf{c}_2$ and $\mathbf{c}_3$.

A point that started at $\mathbf{p} = (x,\ y,\ z)$ was reached by going $x$ along the first axis, $y$ along the second and $z$ along the third. After the move the same recipe works with the moved arrows:

$$ M\mathbf{p} = x\,\mathbf{c}_1 + y\,\mathbf{c}_2 + z\,\mathbf{c}_3 $$

In words: go $x$ along where the first axis went, $y$ along where the second went, and $z$ along where the third went.

A **matrix** is the grid of nine numbers made by writing those three arrows side by side as columns:

$$ M = \begin{pmatrix} c_{1x} & c_{2x} & c_{3x} \\ c_{1y} & c_{2y} & c_{3y} \\ c_{1z} & c_{2z} & c_{3z} \end{pmatrix} $$

**The columns of a matrix are where the axes go.** That one fact lets you read any matrix, and write down the matrix for any linear move. The description follows [Margalit, Rabinoff and Williams 2025, section 4.1](../appendix/sources.md#margalit-rabinoff-ila).

Three kinds of move appear throughout this book.

- A **rotation** turns the block without changing its shape. A turn by the angle $\theta$ about the $z$ axis sends the $x$ axis to $(\cos\theta,\ \sin\theta,\ 0)$ and the $y$ axis to $(-\sin\theta,\ \cos\theta,\ 0)$, and leaves the $z$ axis where it was. The turned $x$ axis is the long side, of length 1, of a right-angled triangle whose other sides are $\cos\theta$ and $\sin\theta$; the $y$ axis is the same arrow a quarter turn further on. For a quarter turn, $\theta = 90°$, the columns are $(0,\ 1,\ 0)$, $(-1,\ 0,\ 0)$ and $(0,\ 0,\ 1)$.
- A **stretch** makes the block longer or shorter along the axes. Its columns are $(s_x,\ 0,\ 0)$, $(0,\ s_y,\ 0)$ and $(0,\ 0,\ s_z)$, where each $s$ is the factor along one axis.
- A **shear** slides layers of the block over one another, as when you push the top of a deck of cards sideways. The columns $(1,\ 0,\ 0)$, $(k,\ 1,\ 0)$ and $(0,\ 0,\ 1)$ slide each layer along $x$ by $k$ times its height.

The matrix that moves nothing has the axes themselves as its columns. It is the **identity matrix**, written $I$.

## Does the move change volume?

A later part of this book models muscle as a material that keeps its volume: where it shortens, it must thicken. To impose that, the simulator needs a number that says how much a move changes volume.

Take a unit cube: a cube with sides of 1 m, one corner at the origin and edges along the axes. Its volume is 1 m³. After the move its edges are $\mathbf{c}_1$, $\mathbf{c}_2$ and $\mathbf{c}_3$, and it has become a slanted box. The volume of a slanted box is the area of its base multiplied by its height.

- The base is the parallelogram with sides $\mathbf{c}_1$ and $\mathbf{c}_2$. From [the last chapter](vectors.md), its area is the length of $\mathbf{c}_1\times\mathbf{c}_2$, and that cross product stands perpendicular to the base.
- The height is the part of $\mathbf{c}_3$ that lies along that perpendicular, which the dot product with a unit vector gives: $\mathbf{c}_3\cdot(\mathbf{c}_1\times\mathbf{c}_2)\,/\,|\mathbf{c}_1\times\mathbf{c}_2|$.

Multiplying base by height, the length $|\mathbf{c}_1\times\mathbf{c}_2|$ cancels:

$$ \det M = (\mathbf{c}_1\times\mathbf{c}_2)\cdot\mathbf{c}_3 $$

This number is the **determinant** of the matrix. In words: **the determinant is the factor by which the move multiplies volume.** The factor is the same for every shape, because any shape can be cut into small cubes and each is scaled alike ([Margalit, Rabinoff and Williams 2025, section 5.3](../appendix/sources.md#margalit-rabinoff-ila)).

- A rotation and a shear both have determinant 1. Turning a thing, or pushing a deck of cards sideways, does not change its volume.
- A stretch has determinant $s_x\,s_y\,s_z$. The factors 2, 1 and ½ multiply to 1: twice as long, half as deep, the same volume. This is the kind of change a muscle that keeps its volume can make.
- A determinant of 0 means the block has been squashed flat.
- A negative determinant means the block has been turned inside out, as a left glove is the mirror of a right one. The volume then changes by the size of the determinant, ignoring its sign. Living tissue cannot make such a move.

## A worked example

Take the matrix with columns $(2,\ 0,\ 0)$, $(1,\ 1,\ 0)$ and $(0,\ 0,\ 1)$. It doubles the block's length along $x$ and leans it over:

$$ M = \begin{pmatrix} 2 & 1 & 0 \\ 0 & 1 & 0 \\ 0 & 0 & 1 \end{pmatrix} $$

| Quantity | Calculation | Result |
|---|---|---|
| Where the corner $(1,\ 1,\ 1)$ goes | $1\,(2,\ 0,\ 0) + 1\,(1,\ 1,\ 0) + 1\,(0,\ 0,\ 1)$ | $(3,\ 1,\ 1)$ |
| $\mathbf{c}_1\times\mathbf{c}_2$ | $(0 \times 0 - 0 \times 1,\ \ 0 \times 1 - 2 \times 0,\ \ 2 \times 1 - 0 \times 1)$ | $(0,\ 0,\ 2)$ |
| Determinant | $(0,\ 0,\ 2)\cdot(0,\ 0,\ 1)$ | 2 |
| Volume of the unit cube after the move | $2 \times 1$ | 2 m³ |

## Try it: a matrix moves a block

The five sliders are the entries of the matrix. The third column is kept on the $z$ axis so that the picture stays easy to read.

<kenoma-lab name="matrix-transform"></kenoma-lab>

1. **Check the worked example.** The determinant reads 2, the volume goes from 1 m³ to 2 m³, and the far corner goes to (3, 1, 1). Press **Play** to watch every point slide to its new place.
2. **See that columns are where the axes go.** Set column 2 to (0, 1): the lean disappears and a plain stretch is left. Now set column 1 to (1, 0). This is the identity matrix, and the block sits exactly in its outline.
3. **Predict, then check.** Make a quarter turn: column 1 to (0, 1) and column 2 to (−1, 0). Where does the corner (1, 1, 1) go? To $1\,(0,\ 1,\ 0) + 1\,(-1,\ 0,\ 0) + 1\,(0,\ 0,\ 1) = (-1,\ 1,\ 1)$, and the determinant is 1.
4. **Keep the volume.** Set column 1 to (2, 0) and column 2 to (0, 1), then predict what the third column must be for the volume to stay at 1 m³. Its $z$ part must be 0.5: the block is twice as long and half as deep.
5. **Shear it.** Slide the $x$ part of column 2 from −1 to 1. The block leans one way and then the other, and the determinant does not move.
6. **Flatten it.** With column 1 at (2, 0), set column 2 to (1, 0). Both arrows now lie along $x$, the determinant is 0, and the lab reports that the block is flat.
7. **Turn it inside out.** Set column 1 to (−1, 0) and column 2 to (0, 1). The determinant is −1.
8. **Change the shape.** Return to the worked example and choose the forearm-shaped block. Its volume goes from 0.09 m³ to 0.18 m³: the same factor of 2.

## One move after another

Apply a move $A$, then apply a move $B$ to the result. The two together are again a linear move, so they have a matrix of their own, called the **product** $BA$. Its columns are found by taking each column of $A$, which is where $A$ sends an axis, and applying $B$ to it. Written out, the entry in row $i$ and column $j$ of $BA$ is the dot product of row $i$ of $B$ with column $j$ of $A$.

Mind the order: $BA$ means $A$ first. The matrix nearest the point acts first, $BA\,\mathbf{p} = B(A\,\mathbf{p})$, so a product is read from right to left.

**The order matters** ([Margalit, Rabinoff and Williams 2025, section 4.4](../appendix/sources.md#margalit-rabinoff-ila)). Let $R$ be the quarter turn about $z$ and $S$ the stretch by 2 along $x$:

$$ R = \begin{pmatrix} 0 & -1 & 0 \\ 1 & 0 & 0 \\ 0 & 0 & 1 \end{pmatrix} \qquad S = \begin{pmatrix} 2 & 0 & 0 \\ 0 & 1 & 0 \\ 0 & 0 & 1 \end{pmatrix} $$

Follow the point $\mathbf{p} = (1,\ 0,\ 0)$, the far end of a forearm-shaped block lying along $x$.

| Order | First move | Second move |
|---|---|---|
| Turn, then stretch: $SR$ | $R\,\mathbf{p} = (0,\ 1,\ 0)$ | $S\,(0,\ 1,\ 0) = (0,\ 1,\ 0)$ |
| Stretch, then turn: $RS$ | $S\,\mathbf{p} = (2,\ 0,\ 0)$ | $R\,(2,\ 0,\ 0) = (0,\ 2,\ 0)$ |

Turned first, the block stands upright and the stretch along $x$ only makes it fatter. Stretched first, it becomes twice as long and then stands upright. The two products are different matrices:

$$ SR = \begin{pmatrix} 0 & -2 & 0 \\ 1 & 0 & 0 \\ 0 & 0 & 1 \end{pmatrix} \qquad RS = \begin{pmatrix} 0 & -1 & 0 \\ 2 & 0 & 0 \\ 0 & 0 & 1 \end{pmatrix} $$

One thing does not depend on the order. Each move multiplies volume by its own determinant, so the pair multiplies it by both: $\det(BA) = \det B \times \det A$. Here that is $2 \times 1 = 2$ either way.

## Try it: the order of two moves

<kenoma-lab name="matrix-order"></kenoma-lab>

1. **Check the worked example.** With a turn of 90° and a stretch of 2, the far ends are at (0, 1, 0) m and (0, 2, 0) m, 1 m apart. Press **Play** to watch each block make its two moves in turn.
2. **Predict, then check.** Set the turn to 0°. Now both orders are the same stretch, and both far ends are at (2, 0, 0) m.
3. **Predict, then check.** Set the turn to 45°. Turning first gives $(2\cos 45°,\ \sin 45°) \approx (1.41,\ 0.71)$. Stretching first gives $(2\cos 45°,\ 2\sin 45°) \approx (1.41,\ 1.41)$.
4. **Remove the stretch.** Set the stretch to 1. A stretch by 1 is the identity matrix, and the order no longer matters at any angle.
5. **Compare the determinants.** They agree for every setting, even when the shapes do not.

## Undoing a move

The **inverse** of a matrix $M$, written $M^{-1}$, is the matrix that sends every point back where it came from: $M^{-1}M = I$. A turn by $\theta$ is undone by a turn by $-\theta$, a stretch by 2 by a stretch by ½, and a shear by $k$ by a shear by $-k$. For the worked example,

$$ M^{-1} = \begin{pmatrix} 0.5 & -0.5 & 0 \\ 0 & 1 & 0 \\ 0 & 0 & 1 \end{pmatrix} $$

and it does send the moved corner back: $M^{-1}(3,\ 1,\ 1) = (0.5 \times 3 - 0.5 \times 1,\ 1,\ 1) = (1,\ 1,\ 1)$.

A matrix with determinant 0 has no inverse. Once a block is flat, many different points have landed on the same spot, and no rule can send one spot back to many places ([Margalit, Rabinoff and Williams 2025, section 5.1, "Invertibility Property"](../appendix/sources.md#margalit-rabinoff-ila)).

## Turns keep lengths

The **transpose** of a matrix, written $M^{\mathsf{T}}$, is the same grid with rows and columns swapped: its rows are the columns of $M$.

The columns of a rotation $R$ are the three axes after turning. They are still 1 long and still perpendicular to one another, so $\mathbf{c}_i\cdot\mathbf{c}_i = 1$ and $\mathbf{c}_i\cdot\mathbf{c}_j = 0$ for two different columns. Two things follow.

**The transpose of a rotation is its inverse.** The entry in row $i$ and column $j$ of $R^{\mathsf{T}}R$ is row $i$ of $R^{\mathsf{T}}$, which is $\mathbf{c}_i$, dotted with $\mathbf{c}_j$. That is 1 when $i = j$ and 0 otherwise, which is the identity matrix: $R^{\mathsf{T}}R = I$. Undoing a turn costs no more than swapping rows and columns.

**A rotation never changes a length.** The squared length of the moved point is

$$ |R\,\mathbf{p}|^2 = (x\,\mathbf{c}_1 + y\,\mathbf{c}_2 + z\,\mathbf{c}_3)\cdot(x\,\mathbf{c}_1 + y\,\mathbf{c}_2 + z\,\mathbf{c}_3) = x^2 + y^2 + z^2 = |\mathbf{p}|^2 $$

because every product of two different columns is 0 and every product of a column with itself is 1. A forearm that turns about the elbow stays the same length.

## What this model leaves out

- **Shifting the whole block.** A matrix leaves the origin where it is. A bone also changes place, which adds a vector to the result. [Bones as rigid bodies](../skeleton/rigid-body.md) combines the two.
- **Turning about any axis.** The rotations here turn about $z$ only. [Turning in three dimensions](../skeleton/rotation.md) treats turns about any line.
- **Moves that differ from place to place.** A real muscle shortens more in one region than another, so one matrix describes only the neighbourhood of one point. The part on deformable tissue uses a matrix at every point.

## Summary

- A matrix is a rule that moves points: $M\mathbf{p} = x\,\mathbf{c}_1 + y\,\mathbf{c}_2 + z\,\mathbf{c}_3$. Its columns are where the axes go.
- Rotation, stretch and shear are the building blocks. Applying $A$ and then $B$ is the product $BA$, and the order matters.
- The determinant $(\mathbf{c}_1\times\mathbf{c}_2)\cdot\mathbf{c}_3$ is the factor by which volume changes: 1 keeps volume, 0 flattens, a negative value turns the shape inside out.
- The inverse undoes a move and exists unless the determinant is 0. For a rotation it is the transpose, and a rotation never changes a length.

**Next:** bones and muscles move as time passes, so we need a way to say how fast a quantity is changing: [rates of change](derivatives.md).
