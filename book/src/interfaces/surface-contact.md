# Surfaces that touch everywhere

**The question.** Where must contact be read so that two surfaces pressed together carry the pressure evenly, whatever their triangles?

The chapter on [tissues that touch](../tissue/contact.md) kept two bodies apart by testing points: the corners and the middles of the triangles of one body's skin, each against the other body. Between the points nothing is tested, and where one body leans on another it hands its push to the other's corners through the points it happens to have. A muscle pressed on a bone, or on another muscle, all along its length needs a rule that carries a uniform pressure as a uniform pressure. This chapter finds that rule.

By the end you will be able to say what the contact patch test is, work out by hand the loads that one surface's points hand to another surface's corners, and tell which of four ways of reading contact passes the test and why.

## What a point hands on

Take two flat faces pressed together. Contact is read at **readings**: places on the face, each standing for a share of the face's area, where the gap between the two surfaces is measured. A reading at a place $x$ that stands for the area $w$ (its length along the face times the slice's depth), with the gap $g$ there, stores the penalty energy of the chapter on tissues that touch,

$$ E = \tfrac12\,k\,w\,\max(0, -g)^2 , $$

and so carries the contact pressure $p = k\,\max(0,-g)$ over its area, a force $p\,w$.

The gap at $x$ is read on each surface by the [interpolation](../tissue/elements.md) along its own edges: the place $x$ lies on one edge of each surface, and the surface's position there is $N_1$ times its first corner plus $N_2$ times its second, with $N_1 + N_2 = 1$. The reading's force goes to each surface's corners by the same weights, as a point's force went to the corners of its brick:

$$ f_b = \sum_{\text{readings } r} N_b(x_r)\; p_r\, w_r . $$

In words: **each corner of a surface receives, from every reading on the edges beside it, that reading's force times the corner's weight at the reading.**

Because the weights of each reading add up to 1, the corners of one surface together receive exactly $\sum_r p_r\,w_r$: nothing is lost or made. That is true of every way of placing the readings. What differs is how the total is shared among the corners.

## The patch test

There is one contact problem whose answer is known without computing anything. Two blocks of one material stand one on the other on a frictionless floor, free to widen sideways, and a uniform pressure $p$ presses down on the top. Every part of both blocks is squeezed alike: the vertical stress is $-p$ everywhere, nothing else, and the contact pressure is $p$ all along the face between them.

A model built of [elements](../tissue/elements.md) can show that state exactly, because a uniform stress is the stress of a displacement that changes linearly, and linear displacements are what the elements are made of. So it must, whatever the meshes of the two blocks. The **contact patch test** asks whether a way of reading contact reproduces this uniform state on two meshes that do not match. A way that fails it makes up pressures and stresses that are not there, and does so wherever two surfaces meet, however simple the load.

The uniform state hands each corner of the lower block's top the force of a uniform pressure on its share of the face: $p$ times half of each edge beside it, times the depth. Those are the **consistent loads**. A way of reading passes the test exactly when the loads its readings hand each surface's corners are the consistent loads of that surface.

## Four ways to read contact

**One pass, node to segment.** The readings are the corners of one surface, the *tested* surface, each standing for half of each edge beside it, and the gap is read against the edge of the other surface that lies under it. This is **node-to-segment contact**, and it is what the simulator does with each body's points. The tested surface receives its consistent loads, since its readings are its own corners with their own shares. The other surface receives the forces at the places where the tested corners happen to fall.

**Two passes.** Readings at the corners of both surfaces, each surface tested against the other. Neither surface is favoured, and neither body's corners can pass through the other's edges. The simulator tests the points of each of two bodies against the other in this way. Each pass carries part of the load, and each surface receives forces both at its own corners and at the other's.

**Gauss points.** Two readings on each edge of the tested surface, at the two Gauss points of the edge, each standing for half the edge. These are the sample points of the chapter on elements, placed so that a sum of two values integrates a straight line, or the product of two straight lines, exactly over the edge. An edge whose readings are its Gauss points tests the whole edge and not only its ends.

**Segments.** Each edge of the tested surface is cut where a corner of the other surface lies on it, and each piece gets its own two Gauss points. On a piece, both surfaces' interpolations are straight lines, so the two readings integrate the gap and the loads exactly over every place where one edge faces one edge. This is how the **mortar method** integrates contact ([Puso, Laursen and Solberg 2004](../appendix/sources.md#puso2004eccomas); a mortar formulation for large deformations is [Popp, Gee and Wall 2009](../appendix/sources.md#popp2009)). The mortar method enforces the contact with pressures as unknowns of their own; the laboratory uses a penalty on the same pieces.

The report by Puso, Laursen and Solberg, read beyond its abstract in its introduction and examples, gives the outcome on sliding blocks: the mortar method passes the patch test "when the element segments are affine", that is, when they are straight, and node-to-segment contact on meshes that do not match "blew up less than half way through" a frictional sliding test.

## A worked example

The upper block is cut into 7 edges across its 40 mm, the lower into 4, so the upper corners are $40/7 = 5.714$ mm apart and the lower ones 10 mm apart. Read contact in one pass at the upper corners, and work out the load handed to the lower block's left corner, in millimetres of face (multiply by $p$ and the depth for a force).

| Upper corner at | Stands for | Weight of the lower left corner there | Handed to the lower left corner |
|---|---|---|---|
| 0 mm | $5.714 \div 2 = 2.857$ mm | 1 | 2.857 mm |
| 5.714 mm | 5.714 mm | $1 - 5.714/10 = 0.4286$ | 2.449 mm |
| 11.43 mm and beyond | | 0 | 0 |
| | | **Total** | **5.306 mm** |

The lower left corner's own share of the face is half its edge, 5 mm. It receives 5.306 mm: 0.306 mm too much, which is 3.06 % of the 10 mm share of an inner corner. The same sum for the three inner corners gives each 9.796 mm against its 10 mm. The totals agree, $2 \times 5.306 + 3 \times 9.796 = 40.0$ mm, as the weights promise; the sharing does not. The lower block is pressed a little harder at its edges than in its middle, and the uniform state is not its balance.

Now read the other way, at the lower block's five corners, and the upper block's seven corners share forces that arrive only at 0, 10, 20, 30 and 40 mm. An upper corner far from any of them receives nothing; one beside one receives up to the force of 10 mm of face. The error of the loads is 56 % of an upper corner's share.

## Try it: the contact patch test

Each square is coloured by how far its vertical stress lies from the exact $-p$. The dots are the readings.

<kenoma-lab name="contact-patch-test"></kenoma-lab>

1. **Check the worked example.** With 7 edges on the upper block and 4 on the lower, read at the upper block's corners. There are 8 readings, and the loads handed to the lower block's corners are wrong by 3.06 %, as worked out above. The stress is wrong by up to 2.6 % of $p$, the pressures at the readings run from 0.974 to 1.011 kPa, and the force carried across the face is 0.400 N, the whole of the 1 kPa on 40 mm by 10 mm.
2. **Predict, then check.** Test the lower block's top instead, its 5 corners against the upper block's edges. Which is worse? The loads on the upper corners are wrong by 56 %, the stress by 35 % of $p$, and the pressures run from 0.85 to 1.07 kPa. Testing the coarser surface leaves the finer one with forces in the wrong places.
3. **Two passes.** Choose two passes. There are 13 readings, and each carries only part of the load: the pressures at them run from 0.40 to 0.69 kPa, and the overlap is 0.035 mm where the penalty would allow 0.05 mm at 1 kPa, since both passes push. The stress is still wrong by 7.2 % of $p$.
4. **Gauss points.** Choose Gauss points, testing the upper block: the stress error falls to 0.8 % of $p$, since the whole of each upper edge is read. Testing the lower block's four long edges, it is 6.1 %. Each of those edges spans several upper edges, and two Gauss points cannot follow the corners that the upper block has in the middle of a lower edge.
5. **Segments.** Choose segments. There are 20 readings, two on each of the 10 pieces where one edge faces one edge, whichever surface is tested. The stress is exact, every reading carries 1.000 kPa, the loads are the consistent loads, and the overlap is 0.050 mm, exactly the pressure divided by the penalty.
6. **Match the meshes.** Set both blocks to 4 edges and try every way. Each one passes: with matching meshes the readings at one surface's corners are also at the other's.

## Points on curved surfaces in three dimensions

The arm's surfaces are triangles in three dimensions, and the simulator reads contact between them as the chapter on tissues that touch describes: in one pass at each body's vertices and triangle middles, against the other body, and in both directions, so in two passes. The patch test says what that costs. It carries pressure evenly only where the triangles of the two bodies match, which they never do, and it hands each body's corners forces where the other's points fall. The [chapter on even triangles](remeshing.md) showed why the atlas's triangles make this worse: a point can stand for an edge tens of millimetres long. Reading the arm's contact at Gauss points or on the pieces of every pair of overlapping triangles is the same idea in three dimensions, where the pieces are polygons found by clipping one triangle against another. The simulator does not yet read contact that way.

**Which points press.** A point that presses one moment and is free the next is said to switch. The set of readings that press is the **active set**, and a Newton search finds it along the way: each iteration reads which points are in overlap at the shape it has reached, and a change of shape can change the set. In the simulator's measurement of the 2 kg curl of the arm, 340 steps of 5 ms, the searches took 5,357 Newton iterations, and 6,760 times a reading entered or left contact. Muscle against bone made 55 % of those switches, most of them where pronator teres (25 %) and the extensor carpi radialis longus (15 %) lie on the radius as it turns under them; muscle against muscle made 45 %. Of the 2,542 iterations that began within 1 N of balance, only 403 had been reached by any switch, so switching is not what slows the last iterations of a search.

**Exact contact.** Contact without overlap asks three things of each reading: its gap is not negative, its pressure is not negative, and one of the two is zero, since a pressure acts only where the surfaces touch. Such a pair of conditions is a **complementarity condition**. It can be solved exactly by **semismooth Newton**: Newton's method on a function that is smooth except where a reading switches, whose iterations decide the active set and the pressures together ([Hintermüller, Ito and Kunisch 2002](../appendix/sources.md#hintermueller2002)). The simulator has this method as an option. On the first 12 steps of the curl it took the deepest point inside bone from 0.38 mm to 0.0003 mm, and between muscles from 0.13 to 0.0007 mm, and it left the elbow's angle within 0.002° of the penalty's. It took twice the Newton iterations, 592 against 296, and nearly three times as long a step. The penalty's overlap of a fraction of a millimetre is the cheaper price.

## Check against measurement

The patch test is checked against its exact answer, which needs no measurement. No measurement of the pressure between two tissues was read for this book.

## What this model leaves out

- **Curved surfaces.** The blocks meet on a straight face. On a curved one the pieces' normals differ, and the mortar method passes the patch test only for straight segments.
- **Sliding.** The blocks are pressed and do not slide; a reading that slides from one edge to the next changes its weights, and its force jumps unless the face is read on pieces. [Stuck, sliding, or free to part](interface-laws.md) is about interfaces that slide.
- **Pressures as unknowns.** The mortar method proper solves for a field of pressures; the laboratory keeps the penalty and its overlap. [Barriers that never let surfaces cross](barriers.md) compares the ways of enforcing contact.
- **Three dimensions.** The laboratory is a slice. The clipping of triangles against triangles that three dimensions need is left out.

## Summary

- Each reading hands its force to each surface's corners by the interpolation weights there. The total is always the pressure times the area read; the sharing depends on where the readings are.
- The contact patch test asks that two blocks on meshes that do not match, pressed by a uniform pressure, show the uniform stress exactly. A way of reading passes when it hands every corner its consistent load.
- Reading at one surface's corners fails on mismatched meshes, worst when the coarse surface is tested; two passes and Gauss points fail less; reading on the pieces where one edge faces one edge, as the mortar method does, passes on any meshes.
- The simulator reads the arm's contact at points, in both directions. Most switching of contact is muscle on bone, and exact contact by semismooth Newton costs twice the iterations.

**Next:** most of the arm's neighbours never part at all; [Stuck, sliding, or free to part](interface-laws.md) gives them laws of their own.
