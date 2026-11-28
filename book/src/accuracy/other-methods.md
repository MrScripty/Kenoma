# Other ways to cut a body

**The question.** This book cuts every body into equal cubes on a lattice. Other simulators cut it into tetrahedra, into bricks shaped to the body, into clouds of points, or into a few large pieces. What does each choice trade, and why does the simulator's reference model use the lattice?

The choice of how to cut a body comes before every number a simulation gives, and it is hard to undo. Each family of methods is good at something: following a shape, keeping the volume, running fast, or being easy to build. None is good at everything, and the trade-offs are sharpest for a material like muscle, which keeps its volume, has fibres and slides against its neighbours.

By the end you will be able to say why the four-node tetrahedron locks and what cures it, why bricks shaped to a body are hard to make, what meshless and reduced methods offer and what they lack, and why this book's reference model keeps the lattice.

## Tetrahedra

A **tetrahedron** is an element with four triangular faces and four corners. Any shape bounded by triangles can be filled with tetrahedra, and programs that do it automatically are robust: one meshes 98.7 % of a standard collection of awkward surface models in under two minutes each ([Hu et al. 2020](../appendix/sources.md#hu2020), abstract). A lattice can be cut into tetrahedra too, with every angle kept within bounds near a curved surface ([Labelle & Shewchuk 2007](../appendix/sources.md#labelle2007), abstract). Muscle has been simulated on four-node tetrahedra from the Visible Human data, the biceps and the triceps among them ([Teran et al. 2003, section 4](../appendix/sources.md#teran2003-fvm)).

**Why the four-node tetrahedron locks.** Its weights are linear, so its strain, and with it its volume change, is one constant through the element: one condition per element if the volume is to be kept. Count. A mesh of tetrahedra has about five or six times as many elements as nodes, so keeping the volume element by element puts about $5n$ conditions on $3n$ coordinates, and the mesh locks; keeping it once per node instead leaves about $2n$ coordinates free, and a widely used simulation toolkit recommends exactly that for tetrahedra, and keeping it per element for hexahedra ([ArtiSynth manual, section 6.7](../appendix/sources.md#artisynth-manual-incompressibility)). In a model of the heel pad, linear tetrahedra with a pressure of their own gave a peak pressure of 647 kPa where bricks gave 434 kPa, in fields described as noisy and mesh dependent ([Tadepalli et al. 2011](../appendix/sources.md#tadepalli2011)).

**Three cures.**

- **Average the volume at the nodes.** Each node takes a volume change averaged over the tetrahedra round it, each weighted by a quarter of its volume, and the volume energy is charged once per node. This is the **average nodal pressure tetrahedron** ([Bonet & Burton 1998](../appendix/sources.md#bonet-burton-1998), from its record), and nodal volume constraints on tetrahedra have been used for muscle ([Irving et al. 2007](../appendix/sources.md#irving2007), abstract).
- **Average the deformation.** Replace each element's deformation gradient by one whose volume ratio is averaged over a patch of elements: the F-bar idea of the last chapter. A composite element built from twelve small tetrahedra under one linear deformation keeps its rate of convergence as the material approaches incompressibility ([Thoutireddy et al. 2002](../appendix/sources.md#thoutireddy2002), abstract); a tetrahedron with one uniform strain shows spurious modes until its shape-changing part is stabilised ([Gee et al. 2009](../appendix/sources.md#gee2009-ut4), abstract).
- **More nodes.** A ten-node tetrahedron has quadratic weights, like the 27-node brick of the [last chapter](higher-order.md). Across thousands of meshes and five linear problems, quadratic tetrahedra were generally more efficient than linear tetrahedra and than linear or quadratic bricks, and linear tetrahedra were the least efficient in every test ([Schneider et al. 2022, section 6](../appendix/sources.md#schneider2022-tet-hex)).

The flat counterparts are triangles: the three-node triangle (linear), the same triangle with its volume change averaged at the nodes (a third of each triangle's area to each corner), and the six-node triangle (quadratic). The laboratory has all three.

## Bricks shaped to the body

A **conforming** mesh follows the body's surface with its element faces, so that no element is cut. Conforming bricks give the best of the lattice's bricks without its cut cubes: muscles have been meshed by mapping a template mesh of a cube onto each muscle's shape ([Blemker & Delp 2005](../appendix/sources.md#blemker-delp-2005)). The trouble is making them: filling an arbitrary shape with well-shaped bricks automatically is far less robust than filling it with tetrahedra ([Schneider et al. 2022](../appendix/sources.md#schneider2022-tet-hex), introduction), and a muscle that splits into heads, wraps round a bone or narrows into a tendon does not map well onto one cube. The book's part on shapes built from numbers takes this up for muscles described by a few measurements.

The lattice gives up conformity for simplicity. A whole human body has been simulated on a trilinear lattice with its volume constraint averaged per cell "in order to mitigate locking", with cut cells integrated to match the material inside them and muscles resolved as features smaller than a cell ([Patterson et al. 2012](../appendix/sources.md#patterson2012-lattice)): the same choices as this simulator's.

## Meshless and particle methods

A **meshless** method has nodes and no elements: each node's weight is built from the nodes near it, by a smooth fit. The **element-free Galerkin** method builds its weights by moving least squares, the same kind of fit as the [patch recovery](stress.md) of stress, and in its authors' examples showed no volume locking and converged faster than finite elements ([Belytschko et al. 1994](../appendix/sources.md#belytschko1994-efg), abstract). Related **particle** methods carry the material on points that move through a background grid, the **material point method** ([Sulsky et al. 1994](../appendix/sources.md#sulsky1994)), or replace the derivatives of elasticity by forces between points at a distance, **peridynamics** ([Silling 2000](../appendix/sources.md#silling2000)); both are named here only as the origins of those methods.

They are good at what elements find hard: very large distortions, cracks, flows. This book does not use them for its reference model, for three reasons.

- **Volume.** Near-incompressibility needs special treatment in them too, as it does in elements; reproducing-kernel particle methods are an example ([Chen et al. 2000](../appendix/sources.md#chen2000-rkpm), abstract).
- **Stress at the boundary.** A node's weight near a surface is built from neighbours on one side only, the situation that already makes element stress worst at a surface.
- **Precedent.** No muscle model validated against measurement was found built on them, where finite elements of every kind above have been.

The second and third are this book's judgement, from the methods' descriptions and the literature reviewed for it, not measurements.

## Fewer, larger pieces

A **reduced** model describes a body with far fewer unknowns than its mesh: a few shapes of deformation, or coarse elements whose weights are built from a fine mesh. **Numerical coarsening** is one: in one study, a coarse model with eight times fewer elements matched the fine one and ran about sixty times faster, including a material with a Poisson's ratio of 0.4999; its weights are built at rest for a simplified law and "may fail to capture very large and highly nonlinear deformation" ([Chen et al. 2018, sections 4.2–4.6](../appendix/sources.md#chen2018-coarsening)).

That is the general trade of reduced models: speed, and an error that is not bounded in advance. A reduced model is accurate for the motions it was built for and has no way to say when a motion is not one of them. For a reference model, which other models are checked against, that is the wrong way round; for a fast model checked against the reference, it may be the right one.

## A worked example: counting a triangle mesh

The slice of the laboratory bar, two elements across, cut into triangles: $12 \times 2$ squares, each cut into two triangles.

| Quantity | Calculation | Result |
|---|---|---|
| Nodes | $13 \times 3$ | 39 |
| Free coordinates | $(39 - 3) \times 2$ | 72 |
| Volume conditions, one per triangle | $2 \times 12 \times 2$ | 48 |
| Volume conditions, one per node | the nodes | 39 |

With one condition per triangle, 48 of the 72 coordinates are spent on keeping the volume. On a finer mesh the triangles outnumber the nodes two to one, and the conditions approach one for every free coordinate; with one per node they approach one for every two. The laboratory shows what the counts predict: the plain triangle locks, and averaging at the nodes frees it.

## Try it

The laboratory of the [last chapter](higher-order.md); its three triangles are the flat counterparts of the tetrahedra above.

<kenoma-lab name="locking-bar"></kenoma-lab>

1. **The linear triangle.** Choose the three-node triangle, two across, bulk modulus 1,000 times the shear modulus: 5.0 % of the exact deflection, worse than the plain four-node square's 14 %. Its cell pressures swing from −80 to +54 kPa against an exact pressure of at most 5.7 kPa.
2. **Predict, then check.** Will eight across unlock it? It bends to 14 %. More triangles bring more conditions.
3. **Average at the nodes.** Choose the triangle with its volume averaged at the nodes: 70 % at two across, 89 % at four and 97 % at eight. Raise the bulk modulus to 100,000 times the shear modulus: 74 %, 90 % and 97 %. It does not lock.
4. **The price of the cure.** At eight across and 100,000, the averaged triangle's cell pressures run from −16 to +18 kPa where the exact pressure is at most 8.1 kPa: the deflection is right and the pressure oscillates. A picture of its pressure needs the same care as the checkerboard of [Reading stress out of a body](stress.md).
5. **More nodes.** Choose the six-node triangle: 100.0 to 100.2 % of the deflection at two across, at every bulk modulus. Read its energy-norm error as the bulk modulus rises from 10 to 1,000 times the shear modulus: 3.3 % to 6.4 % at two across, 0.25 % to 1.1 % at eight. It locks a little: the deflection hides it and the strain shows it.
6. **Side by side.** In the second plot, compare all seven elements at a bulk modulus of 1,000. The plain linear elements stay low however many are used; the others close on 1.

## What this model leaves out

- **Tetrahedra in three dimensions.** The laboratory's triangles are their flat counterparts; the counts differ (five or six tetrahedra per node, two triangles), and the simulator has no tetrahedral element.
- **The nonlinear muscle problem.** Every efficiency ranking quoted here was measured on linear or mildly nonlinear problems, mostly not on nearly incompressible, fibre-reinforced tissue in contact; for the arm they are leads to be measured.
- **The meshing itself.** Making a good tetrahedral or conforming mesh of the arm's muscles, and the errors of its shape, are a separate question from the element, taken up in the book's part on shapes built from numbers.

## Summary

- Four-node tetrahedra fill any shape easily and lock: one volume condition each, five or six per node, against three coordinates per node.
- Averaging the volume at the nodes, averaging the deformation (F-bar, composite elements) or adding nodes (ten-node tetrahedra) cures it, at the cost of oscillating pressures, more work per element or more unknowns.
- Bricks shaped to the body are accurate and hard to make automatically; the lattice trades conformity for simplicity, with cut cells.
- Meshless and particle methods handle large distortion but need special treatment for volume, give poor stress at boundaries and have no validated muscle precedent; reduced models are fast, with an error not bounded in advance.

**Next:** the methods are the means; the numbers they are given come from research, and [Where the numbers come from](evidence.md) shows how.
