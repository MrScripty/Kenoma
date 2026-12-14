# A muscle from its surface

**The question.** How do you turn the surface of a muscle into a body of bricks with fibres in them?

Every body in this part so far was a block, drawn by hand with its bricks already in it. The muscles of the arm come from an [anatomy atlas](../muscle/whole-arm-1d.md), the one made from images of a single man and tidied by illustrators ([Mitsuhashi et al. 2009, Construction process of BodyParts3D](../appendix/sources.md#bodyparts3d-2009)). Its files know nothing of bricks: each gives a muscle as a closed surface made of triangles, with nothing inside. The solver of the last two chapters needs bricks, a fibre direction in each, and to be told which bricks are muscle and which are tendon. This chapter makes all three from the surface alone.

By the end you will be able to lay a lattice of bricks over a shape and say how much of each brick counts, find the fibre directions of a simple shape by hand, and say which part of a muscle the simulator treats as tendon.

## A lattice laid over the shape

To find the area of a leaf, lay it on squared paper and count squares. The same idea serves in three dimensions. Fill the space round the shape with equal cubes, edge to edge, lined up with the axes. This is a **lattice**, and the edge of one cube is the **lattice spacing**, written $h$, in metres. Keep every cube that has some of the shape inside it and throw the rest away. The cubes that are kept are the bricks, and their corners are the nodes.

Nothing has to be fitted to the surface, which is why this works for any shape, however awkward. The method is a published one, made for the soft bodies of animated characters: its authors define "a cubic background lattice" whose cells are kept or dropped according to "any material overlap" with the body ([McAdams et al. 2011, section 4](../appendix/sources.md#mcadams2011-skinning); of that paper only the description of the lattice and the section on contact were read for this book).

## Which side is inside?

To keep or drop a cube the simulator must be able to say, of any point, whether it is inside the surface. A surface of triangles does not say so directly.

Start with a closed line drawn on the ground and a point near it. Stand on the point and watch a friend walk once round the line, turning to keep facing them. If you are inside the line you turn through one whole turn. If you are outside, you turn one way and then back, and end as you began. The number of whole turns is the **winding number** of the line about the point: 1 inside, 0 outside.

In three dimensions the turning becomes looking. From a point inside a closed surface, the surface fills your view in every direction. From a point outside, every line of sight that meets the surface goes in through one wall and out through another, and the two cancel if a wall seen from outside counts as minus and a wall seen from within as plus. The measure of how much of your view a patch of surface fills is its **solid angle**: the area the patch would cover on a ball of radius 1 drawn round your eye, where the whole ball has area $4\pi$. The winding number of a surface about a point is the sum over its triangles

$$ w = \frac{1}{4\pi}\sum_\text{triangles}\Omega_t $$

In words: add up the solid angle $\Omega_t$ that each triangle fills as seen from the point, counted plus when the triangle is seen from its inner side and minus from its outer side, and divide by the solid angle of the whole view. The result is 1 at a point inside a closed surface and 0 at a point outside ([Jacobson et al. 2013, section 4](../appendix/sources.md#jacobson2013-winding); only the abstract and that section were read for this book).

The same authors give the reason for preferring this to simpler tests. A surface drawn by hand may have a small hole, or a triangle too many. The sum can still be worked out, and it then stays near 1 well inside the body and near 0 well outside, drifting between the two only close to the fault. The simulator calls a point inside when its winding number is more than one half.

## Whole bricks make a staircase

Take a ball of radius 20 mm and bricks of 10 mm. The ball fits a box of $4 \times 4 \times 4$ bricks, and every one of the 64 has some of the ball in it. If each brick counts as a whole brick of tissue, the body the solver sees is the box:

| Quantity | Calculation | Result |
|---|---|---|
| Volume of the ball | $\tfrac43 \times \pi \times 2^3$ cm³ | 33.5 cm³ |
| Volume of 64 bricks | $64 \times 1$ cm³ | 64 cm³ |
| Bricks wholly inside the ball | the 8 round the centre, whose farthest corners are $\sqrt3 \times 10 = 17.3$ mm out | 8 cm³ |

Counted whole, the bricks hold nearly twice the ball. Counting only the bricks that are wholly inside is no better: it leaves a quarter of it.

Smaller bricks help slowly. The staircase stands out from the true surface by about half a brick all over, so the extra volume is roughly the area of the surface times half the spacing: for the ball, $4\pi \times 20^2\ \text{mm}^2 \times 5\ \text{mm} = 25$ cm³, near the 30 cm³ found. Halving the spacing only halves it. With bricks of 5 mm the ball's 408 bricks hold 51 cm³, still half as much again, and with bricks of 2 mm they hold 22 % too much.

Too much volume means too much strength as well. A bar pulls in proportion to its cross-section. A round bar of radius 12 mm on bricks of 4 mm has 36 bricks in each layer, a cross-section of $36 \times 16 = 576$ mm² where the circle has $\pi \times 12^2 = 452$ mm². Made of whole bricks, that bar is 27 % too stiff.

## Counting the part that is inside

The cure is to give each brick a number. The **filled fraction** of a brick, written $\phi$, is the share of its volume that lies inside the surface: 1 for a brick wholly inside, and between 0 and 1 for a brick that the surface cuts. The energy of the body, which the chapter on [bricks](elements.md) wrote as a plain sum over bricks, becomes a weighted one:

$$ E = \sum_\text{bricks} \phi_b\,E_b $$

In words: **each brick's stored energy counts in proportion to how much of the brick is tissue.** Because the forces on the nodes and the stiffness matrix are slopes of the energy, each brick's share of those is multiplied by its filled fraction too. The volume of the body, as the bricks see it, is the sum of the filled fractions times the volume of one brick, $\sum \phi_b\,h^3$.

The published method counts every kept cube as full. The filled fractions are this simulator's addition to it.

To measure a filled fraction, the simulator places 27 sample points in the brick, three along each edge, each standing for a small cube a third of the brick across. A small cube well away from the surface counts as 1 or 0, as the winding number of its centre says. A small cube that the surface may pass through counts for the part of it on the inner side of a flat plane, laid through the nearest point of the surface. For a flat face that is exact. A curved surface bulges a little beyond the plane that touches it, so a sliver too much is counted, and the sliver shrinks with the square of the spacing.

For the ball on bricks of 10 mm the bricks come in four kinds, which the symmetry of the ball makes alike within each kind:

| Kind of brick | How many | Filled fraction | Volume counted |
|---|---|---|---|
| Round the centre | 8 | 1 | 8.00 cm³ |
| Middle of a face of the box | 24 | 0.8242 | 19.78 cm³ |
| Middle of an edge of the box | 24 | 0.2376 | 5.70 cm³ |
| Corner of the box | 8 | 0.0157 | 0.13 cm³ |
| All | 64 | | 33.61 cm³ |

The surface used here is itself made of 3,968 flat triangles and holds 33.38 cm³, a little less than a true ball. Against that the filled fractions are 0.69 % out, where the whole bricks were 92 % out.

The table below gives the error in volume, in percent, for three shapes: the ball, a cylinder of radius 12 mm and length 60 mm, and a tube of the same radius bent through a right angle on an arc of radius 60 mm.

| Spacing | Ball, whole | Ball, filled | Cylinder, whole | Cylinder, filled | Bent tube, whole | Bent tube, filled |
|---|---|---|---|---|---|---|
| 12 mm | 180 | 1.13 | 27.5 | 0.80 | 103 | 0.90 |
| 8 mm | 79.5 | 0.50 | 36.0 | 0.58 | 72.1 | 0.42 |
| 6 mm | 76.0 | 0.23 | 27.5 | 0.18 | 56.4 | 0.22 |
| 4 mm | 38.1 | 0.14 | 27.5 | 0.12 | 41.4 | 0.10 |
| 3 mm | 36.1 | 0.059 | 19.5 | 0.090 | 31.4 | 0.071 |
| 2 mm | 22.5 | 0.025 | 16.9 | 0.022 | 21.7 | 0.024 |

Two things show. With whole bricks the error is large and falls slowly, and it jumps about, because it depends on how the bricks happen to line up with the shape: the cylinder is exactly five bricks of 12 mm long and two across, and does better there than on finer bricks that do not fit. With filled fractions the error is between thirty and a thousand times smaller, and it falls roughly fourfold each time the spacing is halved. In the simulator's own checks on these three shapes it stayed below $0.05\,(h/R)^2$, with $R$ the radius of the ball, the cylinder or the tube.

The stiffness comes right as well. The round bar of the last section, made from its surface on bricks of 4 mm with filled fractions, was pulled to 1.2 times its length. A neo-Hookean bar that keeps its volume carries $5 \times (1.2 - 1/1.44) = 2.53$ kPa at that stretch ([Stored energy and stress](stored-energy.md)), which on 452 mm² is 1.14 N. The bar of bricks pulled with 1.143 N, and every one of its nodes lay where an even stretch of the whole bar puts it, to within a hundred-millionth of a brick: the cut bricks round its rim do not disturb the full ones inside. With every brick counted whole, the same bar pulled 27 % harder.

## Bricks that are almost empty

Some cut bricks hold almost nothing. In the tube on bricks of 5 mm, one brick has a filled fraction of three billionths. Such a brick has next to no stiffness, yet it has corners, and a corner that belongs to no fuller brick is held in place by that stiffness alone. The equations $K\,\mathbf{d} = -\mathbf{g}$ of [the last chapter](equilibrium.md) then mix stiffnesses that differ hundreds of millions of times over, and the moves the solver finds for the weak corners are lost in the rounding of the strong ones.

The simulator's rule is to give no brick less than a small **minimum weight**: a brick counts for its filled fraction or for 0.02, whichever is larger.

$$ E = \sum_\text{bricks} \max(\phi_b,\ 0.02)\,E_b $$

In words: a brick less than one fiftieth full is treated as one fiftieth full. That adds a little tissue that is not there. In the ball above, only the eight corner bricks are below the minimum, and raising them from 0.0157 to 0.02 adds $8 \times 0.0043 = 0.035$ cm³, a thousandth of the ball.

What the rule buys was measured on a round bar of radius 13 mm on bricks of 5 mm whose cut bricks were deliberately made a billion times emptier than they are. With the rule, the stiffest and the weakest corner of the bar differed by a factor of at most 400, the search for the balanced shape took at most one step more than with honest bricks, and the bar still pulled with its stress times its weighted cross-section. Without the rule the factor was more than a million, and a search that stopped at an unbalanced force of a tenth of a millinewton left the weak corners more than 10 µm from where they belonged, where the rule's search placed them within 0.1 nm.

## The arm's bodies: exact fractions

This page's laboratory and tables use the 27 samples, and so, for now, do the arm's ten muscle bodies. Lane F1 (14 December 2026) built the exact way for them. Each brick's filled fraction is found by cutting the muscle's triangles along the faces of the bricks and adding up, with the divergence theorem, how much of each brick lies inside them ([Müller, Kummer & Oberlack 2013](../appendix/sources.md#muller-kummer-oberlack-2013) use the same idea). No sampling is involved, so the only error is rounding. The same is done for the eight parts of each brick that [the weight of the tissue](weight.md) shares out.

- **Why it matters.** Lane V1 compared the two on the arm's 4,641 bricks. The 27 samples put the bodies 0.79 % above the exact volume: 718.09 cm³ against 712.46 cm³. Every body was too large, from 0.26 % (extensor carpi radialis brevis, on 3 mm bricks) to 2.10 % (extensor carpi radialis longus). The muscles are mostly rounded, and on a rounded surface the flat plane through the nearest point counts a sliver too much, as the paragraph above says. Thin muscles curve most sharply, so they are the most overstated.
- **What would change.** The bodies would hold exactly the volume their surfaces enclose. Of the bricks the samples keep, 28 hold no tissue at all and would be left out, leaving 4,614 bricks; one brick the samples miss holds tissue and would be kept. The minimum weight above stays: with exact fractions 695 bricks fall below it and it adds 4.37 cm³ (0.61 % of the tissue), against 681 bricks and 4.24 cm³ with the samples.
- **Why not yet.** With exact fractions the three heads of triceps do not come to rest when held at 120° in the test against Murray's measured levers: the long head presses up to 8 mm into the medial head behind the elbow, where with the samples it stays within 1 mm, and the search stops with 25 N unbalanced. The bricks there, and where the pressing points sit in them, differ between the two ways by a few percent at most, so the likely fault is in how the heads are kept apart, not in the fractions (**judgement**; F1, section 8). That must be put right first.
- **The switch.** `TISSUE_FILL=exact` selects the exact fractions in the arm's tests.

## Carrying the smooth surface along

The bricks are the body the solver works on, but the staircase is not the muscle's skin. The true surface is kept, and it rides on the lattice.

Each corner of each triangle of the surface lies in some brick. The simulator records which brick, and where in it: three numbers between 0 and 1, one along each edge. The chapter on [bricks](elements.md) gave the rule that carries any point of a brick with its eight corners, each in proportion to its weight $N_a$ at that point:

$$ \mathbf{x} = \sum_{a=1}^{8} N_a\,\mathbf{x}_a $$

Applied to the recorded point, this says where that bit of the muscle's surface is, whatever shape the bricks have taken. A surface tied to a lattice in this way is said to be **embedded** in it ([McAdams et al. 2011, section 7](../appendix/sources.md#mcadams2011-skinning)). When every node of a lattice was moved by one and the same stretch, shear and turn, the embedded surface of the bent tube landed where that same move puts it to within a ten-millionth of a micrometre. The embedded surface is what the laboratories draw, and it is the surface that will touch other bodies in the chapter on [contact](contact.md).

## Try it: a shape on a lattice

The solid shape is the surface, and the pale boxes are its bricks. Nothing is solved here: the laboratory builds the lattice and measures it.

The last of its shapes is the atlas's surface of the long head of the right biceps, 1,416 triangles. The atlas file was tidied before use. Beside each corner it stores an arrow for shading a picture, called a normal, and it stores a corner twice wherever two such arrows meet. The arrows were not kept, and corners at one position were merged into one. Two specks were dropped: stray scraps of surface, ten triangles between them, that enclose no volume. No point of the surface was moved, and it encloses the same 95.46 cm³ as before.

<kenoma-lab name="lattice-from-surface"></kenoma-lab>

1. **Check the worked example.** The ball on bricks of 10 mm has 64 bricks, 8 whole and 56 cut. Counted whole they hold 64.00 cm³, 91.75 % more than the surface's 33.38 cm³. By filled fractions they hold 33.61 cm³, 0.692 % more.
2. **Predict, then check.** Halve the spacing to 5 mm. What becomes of each error? The whole bricks' error falls to 52.80 %, a little better than half. The filled fractions' falls to 0.207 %, nearer a quarter.
3. **See the staircase.** Choose "a whole brick". The picture is now the body the solver would be given.
4. **Find the almost empty bricks.** Go back to 10 mm. The smallest filled fraction is 0.016, in the eight corner bricks, and the minimum weight adds 34.55 mm³. At 4 mm the smallest reads 9.76e-4, a thousandth, and 24 bricks are below the minimum. Choose the bent tube at 5 mm: one of its bricks reads 2.96e-9, three billionths.
5. **Bricks that happen to fit.** Choose the cylinder. With whole bricks, which is worse, a spacing of 12 mm or of 10 mm? At 12 mm the error is 27.52 %; at 10 mm it is 99.25 %, because three bricks of 10 mm are needed to span 24 mm and the lattice then overhangs the cylinder all round. The filled fractions are 0.803 % and 0.637 % out.
6. **A muscle.** Choose the long head of the biceps at 6 mm. It has 886 bricks, and only 184 of them are whole: a long thin body is nearly all surface. Whole bricks hold 191.4 cm³ where the surface holds 95.46 cm³; filled fractions hold 95.88 cm³.
7. **Watch it refine.** Press **Play**. The spacing falls from 12 mm to 4 mm. The curves under the laboratory were recorded from the same construction down to 2 mm.

## Two pieces in one brick

Embedding has a price. A brick's eight corners carry everything that lies in the brick, so two pieces of tissue that share a brick move as one, however they are shaped inside it. Where the two heads of the biceps lie against each other, one curls round the other and leaves a groove narrower than a brick between them, and an embedded lattice glues the two sides of that groove together. Teran and his colleagues met this case, "the concavity between the two heads of the bicep", in their simulation of the arm's muscles ([Teran et al. 2005, section VI](../appendix/sources.md#teran2005)), and Nesme and his colleagues describe the general fault: on such a lattice, "topologically distant parts" are "mechanically connected" ([Nesme et al. 2009, section 4.3](../appendix/sources.md#nesme2009-composite)).

The cure both describe is to look inside each brick. Two bits of tissue in a brick belong to the same **connected piece** if one can be reached from the other without leaving the tissue or the brick. A brick that holds two pieces is given two copies of itself, one for each piece. Each copy has its own eight corners, at the same places as the brick's, and carries only its own piece. Copies of neighbouring bricks then share the four corners of the face between them only where the tissue runs on across that face. The same idea, with "virtual nodes" for the extra corners, was used to cut meshes during a simulation ([Molino et al. 2004, abstract](../appendix/sources.md#molino2004)).

To find the pieces, a brick is divided into small cubes, and two small cubes of tissue belong to the same piece when they share a face. The laboratory below uses 64 small cubes in each brick, four along each edge.

Two things stay as they were. **The tissue is the same:** the copies' filled fractions add up to the brick's, because each small cube of tissue is given to exactly one piece. **Motion is followed as before:** every copy has its corners at the brick's corners, so when every node, copies included, is moved by one stretch, shear and turn, every point of every piece moves with it, as it did in the brick. Both are proved in the appendix of [proved properties](../appendix/proofs.md). What changes is that the pieces are free to part.

The simulator builds such a lattice for the laboratory below. The lattices of the arm's muscles in this book are built without it, one brick to every place in the lattice.

### Worked example: a U on bricks of 8 mm

A U of soft tissue is 20 mm wide, with two prongs 8 mm wide and 4 mm apart, standing on a base, 76 mm tall from the foot of the base to the top of the prongs, and 24 mm deep. Its lattice has 3 bricks across, 10 up and 3 deep. The middle column of bricks spans 8 to 16 mm across: it holds the inner 2 mm of the left prong, the 4 mm slot and the inner 2 mm of the right prong.

| Quantity | Count | Result |
|---|---|---|
| Bricks that hold tissue | all $3 \times 10 \times 3$ | 90 |
| Bricks holding two pieces | the middle column above the base: 8 layers × 3 deep | 24 |
| Bricks after copying | $90 + 24$ | 114 |
| Nodes of the plain lattice | $4 \times 11 \times 4$ | 176 |
| New corners | two planes of corners, at 8 and 16 mm, each 8 heights × 4 deep | 64 |
| Nodes after copying | $176 + 64$ | 240 |

In the plain lattice the left prong's corners at 16 mm are the right prong's corners too. After copying, the middle column's left copies have their own corners at 16 mm and its right copies their own at 8 mm. The lowest layer of corners above the base stays shared, because both prongs run on into the base there.

The copies cost unknowns: here 36 % more nodes, because the slot runs through a whole column of a small body. For the arm's muscles the share has been estimated at 5 to 15 % of the nodes; it has not been measured.

### Try it: pulling the prongs apart

The foot of the U is held, and the top of the right prong is pulled to the right. The left prong is free.

<kenoma-lab name="split-brick"></kenoma-lab>

1. **Check the worked example.** With one brick shared by both pieces, the lab counts 90 bricks, none in two pieces, and 176 nodes. Choose one copy for each piece: 114 bricks, 24 of them holding two pieces, and 240 nodes.
2. **Predict, then check.** Go back to one shared brick and pull the right prong's top 4 mm. How far will the left prong's top follow? It moves 3.89 mm, and the slot at the top stays 4.01 mm wide: the two prongs move as one body.
3. **Give each piece its own copy.** With the same pull, the left prong's top now moves 0.12 mm, dragged only through the base, and the slot opens to 7.72 mm.
4. **Read the plot.** The two lines are the left prong's movement against the pull for the two lattices. With shared bricks it follows almost one for one; with copies it hardly moves.

## Fibre directions from the shape

The bricks now need fibres. The block of the chapter on [fibres](fibres.md) had one direction for all of its bricks. A muscle's fibres run from its [origin](../muscle/muscle-on-bone.md) to its insertion and follow its shape on the way, round a bend or through a narrowing. The simulator works the directions out from the shape and the two attachments, using an idea that has nothing to do with muscle.

Hold one end of a metal rod in ice and the other in boiling water, wrap its sides so that no heat can leave through them, and wait. The temperature settles into a smooth fall from the hot end to the cold. Heat flows down that fall, along lines that run from one end to the other, never cross the wrapped sides and never tangle. Bend the rod, or make it thicker in the middle, and the lines of flow bend and spread with it.

Replace temperature by a number with no physical meaning, called a **potential** and written $u$. Fix it at 0 on the nodes of the origin and at 1 on the nodes of the insertion. Everywhere between, let it be as smooth as the settled temperature: the value at a node is the weighted average of the values at the nodes around it, so that there is no bump or dip inside the body, and nothing flows through the surface. The condition that a quantity has no bumps or dips inside a region is **Laplace's equation**. The fibre direction is then the direction in which the potential rises fastest, which is the direction of its [gradient](../math/derivatives.md):

$$ \mathbf{a}_0 = \frac{\nabla u}{|\nabla u|} $$

In words: **the fibres run along the gradient of the potential, made one unit long.** They point from the origin to the insertion.

This way of finding fibre directions was proposed for whole muscles. Its authors treat the directions of the fibre bundles as a field with no sources and no swirls inside the muscle. Such a field is the gradient of a solution of Laplace's equation, with nothing flowing through the surface of the muscle's belly ([Choi & Blemker 2013, Theoretical foundation](../appendix/sources.md#choi2013-laplacian-fascicles); of that paper the abstract, the end of the introduction and that subsection were read for this book). Those authors fix the rate of flow through each attachment. The simulator fixes the potential there instead, which gives it something more: a number that runs from exactly 0 to exactly 1 along the muscle.

### Worked by hand: a straight bar

Take a straight bar of length $L$ along $x$, attached at its two flat ends. Try the simplest fall there could be:

$$ u = \frac{x}{L} $$

In words: the potential is the distance along the bar divided by its length. Check it against the three conditions. It is 0 at $x = 0$ and 1 at $x = L$. At any node its value is midway between the values at the two neighbours before and behind, and the same as at its neighbours to the sides, so it is the average of them all. And it does not change across the bar, so nothing flows through the sides. All three hold, so this is the potential.

Its gradient has one part, along $x$, of size $1/L$: for a bar 60 mm long, $1 \div 0.06 = 16.7$ per metre. Made one unit long, it is the direction of the bar itself. The fibres of a straight bar run straight along it.

### On the lattice

For a real shape the simulator finds the potential at the nodes by solving one equation for each node, with the machinery it uses for tissue. Each brick's part in those equations is weighted by its filled fraction, which is all it takes to keep the flow inside the surface: where there is no body there is nothing to carry it.

The gradient inside a brick comes from the eight values at its corners, in the way the deformation gradient came from the eight corner positions:

$$ \nabla u = \sum_{a=1}^{8} u_a\,\nabla N_a $$

In words: each corner's potential times the gradient of that corner's weight, added up. The simulator takes it at the centre of the brick.

In a brick that the surface cuts, some corners lie outside the body, where the potential means little, and the direction found from them is poor. A cut brick is therefore given the average direction of the 27 bricks around and including it, each counted by its filled fraction. On the bent tube, whose fibres should follow the circle round the bend, every brick's fibre then lay within 2.5° of that circle on lattices with three and with six bricks across the tube's radius.

## Cross-sections along the muscle

The potential does a second job. The surfaces on which it has one value cut the muscle across its fibres, like the slices of a loaf. Cut the body into **slices**: the bricks, or parts of bricks, between one value of the potential and the next, in equal steps $\Delta u$.

Go back to the rod. The same heat flows through every cross-section, since none leaves through the sides. Where the rod is thin, that flow is squeezed through a small area, and the temperature has to fall steeply to drive it. So the slope of the potential is in proportion to one over the cross-section. Thin parts of a muscle use up the potential quickly, and thick parts slowly.

That gives the cross-section of a slice. Let the slice have volume $V$ and thickness $t$ along the fibres, so that its cross-section is $A = V/t$. Across the slice the potential rises by $\Delta u$ in the distance $t$, so the size of its gradient there is $\Delta u/t$, and $t = \Delta u / |\nabla u|$. Put that in:

$$ A = \frac{V\,|\nabla u|}{\Delta u} \qquad\text{and}\qquad t = \frac{V}{A} $$

In words: **the cross-section of a slice is its volume times the steepness of the potential in it, divided by the step of potential; its thickness is its volume divided by its cross-section.** Both come from the bricks without any cutting of the surface. The thicknesses of all the slices add up to the length of the muscle along its fibres.

## Which part is tendon?

The atlas draws a muscle such as the long head of the biceps together with its tendons, as one surface, and the simulator must decide where one stops and the other begins. Its rule uses the shape alone: **a tendon is where the body is thin.** Working inwards from each end, the body is tendon for as long as its cross-section stays below a set fraction of the largest cross-section. Everything between the two tendons is muscle. The simulator's fraction is one quarter, which is where the body has narrowed to half the width of its belly. That figure is a choice and was not measured. The rule reports how long a tendon it has made, so that the fraction can be set to give a muscle the tendon length of its [one-dimensional model](../muscle/tendon.md).

### A worked example

A straight bar 120 mm long has thin ends and a thick middle. Each end has a radius of 5 mm for 20 mm. Then the radius grows steadily by 7 mm over the next 28 mm, a quarter of a millimetre for each millimetre, to a belly of radius 12 mm that is 24 mm long.

| Quantity | Calculation | Result |
|---|---|---|
| Largest cross-section | $\pi \times 12^2$ | 452.4 mm² |
| A quarter of it | $452.4 \div 4$ | 113.1 mm² |
| Radius with that cross-section | $12 \div 2$ | 6 mm |
| Distance up the taper to that radius | $(6 - 5) \div 0.25$ | 4 mm |
| Tendon at each end | $20 + 4$ | 24 mm |
| Muscle belly | $120 - 2 \times 24$ | 72 mm |

The potential in this bar can be worked out too, from the rule that its slope goes as one over the cross-section. Add up length divided by cross-section along the bar. A thin end gives $20 \div (\pi \times 5^2) = 0.2546$. Along a taper the radius $r$ grows by a quarter of a millimetre for each millimetre, so a small piece of length is four times the small gain in radius, and the [total](../math/integrals.md) of $1/r^2$ as $r$ goes from 5 to 12 is $\tfrac15 - \tfrac1{12}$, because $-1/r$ is the quantity whose slope is $1/r^2$. A taper therefore gives $\tfrac{4}{\pi}\left(\tfrac15 - \tfrac1{12}\right) = 0.1485$. The belly gives $24 \div (\pi \times 12^2) = 0.0531$. The whole bar comes to $2 \times (0.2546 + 0.1485) + 0.0531 = 0.8594$. The potential at the end of the first thin part is therefore $0.2546 \div 0.8594 = 0.296$: a sixth of the bar's length has used up three tenths of the potential, and the belly, a fifth of its length, uses only $0.0531 \div 0.8594 = 0.062$.

## Try it: fibres and tendon

Each short line is the fibre direction of one brick. Purple lines are in bricks counted as tendon, and red lines in bricks counted as muscle.

<kenoma-lab name="fibre-field"></kenoma-lab>

1. **Check the straight bar.** The potential plotted under the laboratory is a straight line from 0 to 1 over 60 mm. Every fibre lies along the bar: the greatest angle reads 0.000°. Every slice has a cross-section of 452.2 mm², against $\pi \times 12^2 = 452.4$ mm², and nothing is tendon.
2. **Check the worked example.** Choose the bar with thin ends. The tendons read 24.50 mm at each end and the belly 72.26 mm, against 24 and 72 by hand; the bricks here are 4 mm across. On the second plot the potential climbs steeply through each thin end and is nearly flat across the belly. It passes 0.3 about 20 mm from the origin.
3. **Predict, then check.** Raise the threshold to one half. The radius with half the largest cross-section is $12 \div \sqrt2 = 8.49$ mm, which is $3.49 \div 0.25 = 13.9$ mm up the taper, so each tendon should be 33.9 mm long. The laboratory reads 34.66 mm.
4. **Round a bend.** Choose the bent tube. The fibres follow the bend. The greatest angle between a brick's fibre and the circle it should follow is 1.896°, and the length along the fibres is 94.29 mm, against $\tfrac{\pi}{2} \times 60 = 94.25$ mm for the centre line. The tube is equally thick all along, so none of it is tendon at any threshold.
5. **A muscle.** Choose the long head of the biceps and set the threshold back to a quarter. Along its fibres it is 377.4 mm long, and its largest cross-section is 744.5 mm². The rule makes 123.9 mm of tendon at the shoulder end, a belly of 161.1 mm, and 92.4 mm of tendon at the elbow end. The first plot shows why: for 100 mm from the origin the cross-section is about 20 mm².
6. **Move the threshold.** Press **Play**, or try 0.1 and 0.5 by hand: the tendons at the two ends are 111.3 and 73.3 mm long at 0.1, and 142.0 and 111.6 mm at 0.5. The steeper the shoulder of the belly, the less the choice matters.

## Check against measurement

The long head of the biceps has been measured in cadavers: the part of the muscle–tendon unit that is not fibre was 22.9 cm long, and the fibres at their optimal length 12.8 cm ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)). The atlas muscle, with the threshold at a quarter, has $123.9 + 92.4 = 216$ mm of tendon, 13 mm less than that; with the threshold at 0.3 it has 225 mm.

The comparison is a loose one. The atlas is one man's anatomy, tidied by hand, and the measurement is from other people's arms. The belly that the rule leaves, 161 mm, is longer than the fibres, 128 mm; the two are different things, since a belly holds fibres that begin and end at different places along it. And no measured fibre directions were compared with the potential's for this book.

## What this model leaves out

- **Where the muscle really attaches.** The attachments here were the two ends of each shape. A muscle is attached to bone over an area, and for some muscles over a long strip. [Tissue pulling on bone](attachment.md) takes the attachments from the atlas.
- **Tendon inside the belly.** Many muscles have sheets of tendon running into them, with short fibres slanting between the sheets. A potential fixed only at the two ends sends every fibre from end to end, and the rule for tendon looks only at the two ends of the body. The tissue arm adds an internal tendon to four muscles, the biceps, brachialis, brachioradialis and extensor carpi radialis longus: bricks inside the belly, within a measured reach of the insertion, are made tendon, the potential is fixed at 1 on them as well, and the potential is made to spread more easily along the muscle than across it, by as much as it takes for the fibres' median path to be as long as the measured optimal fibre length. In the short head of biceps and in brachioradialis even the largest spread allowed leaves the paths shorter than the measured fibres. [Coordinates that live in the muscle](../shapes/muscle-coordinates.md) treats internal tendon as a sheet in coordinates of the muscle's own, and [Tendons as bodies](../interfaces/tendon-volumes.md) describes how the fibre field is solved again with the internal tendon held at 1.
- **Parts thinner than a brick.** The tendon of the atlas biceps is about 5 mm across, the size of the bricks it was laid on. Its volume is still counted well, but a body one brick thick can hardly bend or twist as the real one does.
- **Separate pieces in the arm's bricks.** The arm's lattices keep one brick in each place, so where two pieces of one muscle, or the two heads of the biceps, lie closer together than a brick, they are glued. Copies for each piece were built here for a small body only.
- **The shape of the tissue inside a cut brick.** A filled fraction says how much of a brick is tissue and not where in the brick it lies.
- **Neighbours.** Each body is built alone. [Tissues that touch](contact.md) is about what happens where two of them meet.

## Summary

- A body is laid over a lattice of equal bricks; a brick is kept if any of the body is inside it. Whether a point is inside is decided by the winding number of the surface about it.
- Counted whole, the kept bricks make a staircase with far too much volume and stiffness: 92 % too much volume for a ball four bricks across.
- Each brick is weighted by its filled fraction, the share of it inside the surface, and never by less than 0.02. The same ball is then 0.7 % out, and the error falls fourfold when the spacing is halved. Cutting the surface along the bricks finds the fraction exactly; the samples make the arm's muscles 0.79 % too large, but the exact fractions wait until the triceps' heads, held at 120°, come to rest with them.
- The smooth surface is embedded: each of its points is carried by the eight corners of the brick it lies in. Two pieces of tissue in one brick are glued together, unless the brick is given one copy, with its own corners, for each piece.
- Fibres run along the gradient of a potential that is 0 at the origin, 1 at the insertion and smooth between. Slices of equal steps of the potential give the cross-section along the muscle, and the body is tendon from each end for as long as its cross-section is below a quarter of the largest.

**Next:** the fibres now have directions, but the solver still treats them as standing still. A muscle that is working is moving: [Fibres that feel their own speed](fibre-speed.md).
