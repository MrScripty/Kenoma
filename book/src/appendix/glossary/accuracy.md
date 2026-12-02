**2:1 balance** — the rule that no brick of a refined mesh has a neighbour across a face more than one level finer, so that neighbouring bricks differ in size by a factor of two at most.

**27-node brick** — a brick with three nodes along each direction (corners, edge middles, face middles and centre), whose weights are products of quadratic weights.

**Abstract-only input** — a model value read only from a paper's abstract, not its full text; the register lists every one, and a chapter says so where one is used.

**Aggregate** — a brick wholly inside an embedded body together with the cut bricks at the surface whose outer corners are tied to it; since lane S1 each aggregate keeps one volume ratio, so one volume rule.

**Artefact (of a model)** — a result that comes from how the model is built rather than from the anatomy it stands for, such as flexor carpi ulnaris's lever flipping because the pisiform was carried on the wrong bone.

**ArtiSynth** — a widely used open toolkit for simulating muscles and bones, whose manual advises how to keep volume in tetrahedra and in hexahedra.

**Asymptotic range** — the brick sizes small enough for the error to behave as $C\,h^p$; an order read from larger bricks means nothing.

**Average nodal pressure tetrahedron** — a four-node tetrahedron whose volume change is averaged at each node over the tetrahedra round it, so that the volume is charged once per node.

**B-spline** — a curve, or a set of weights, built from pieces of polynomial joined smoothly; its weights are never negative, add up to 1 and each touches only a few spans. As a curve it is a weighted mix of a few control values, each mattering over a short stretch only.

**Cauchy stress** — force divided by the area it acts on in the deformed body, a symmetric matrix $\sigma = P F^{\mathsf T} / J$; the same as the true stress.

**Chapter-number test** — a test that pins a number the model gives, or reads a number from a chapter, so that the book stays in step with the model; it does not compare the model with a measurement.

**Checkerboard** — a spurious pattern of pressure that alternates from brick to brick in elements with one pressure per brick; also, for one brick, its own pressure less the mean of its corners' averaged pressures.

**Confidence interval (95 %)** — the band within which a group's true mean lies with 95 % confidence; for $n$ people its half-width is $t$ times the standard deviation over $\sqrt{n}$, with $t = 2.262$ for ten.

**Conforming** — said of a mesh whose element faces follow the body's surface, so that no element is cut by it.

**Continuous integration (CI)** — checks a project's hosting service runs by itself on every change. Kenoma's build the book, exercise every laboratory in a browser, check the source registry, the builder's reproducibility and the lints, and build the proofs; since 29 November 2026 they do not run the simulator's tests, which are run locally.

**Converge** — said of a method whose answers approach one value as its bricks, or steps, are made smaller.

**Cubes of a body's own** — a lattice finer than the arm's for one thin body; possible because bodies meet only at their surfaces, so no ties between lattices are needed.

**Default (of a value)** — the value the model uses unless an option changes it; in this model, the mean of the measured distribution.

**Deviator** — the part of a stress left when its pressure is taken out, $\sigma + p\,I$.

**Discretisation error** — the error made by cutting a body into pieces of finite size, as distinct from the error of the equations themselves.

**Element-free Galerkin method** — a meshless method whose weights are built by moving least squares from the nodes near each point.

**Energy norm** — for a strain field, twice its stored energy added up over the body; the energy-norm error is the energy norm of the computed strain less the exact one, divided by the energy norm of the exact strain.

**Ensemble average** — the mean of several subjects' curves taken point by point, at each angle, as against the mean of each subject's own peak wherever it fell.

**Extrapolation** — using a fitted curve beyond the range of the measurements it was fitted to. The arm's passive curve was measured to 1.34 times optimal length; beyond that it is extrapolated.

**Fault pass** — see pass from a fault.

**Fibre tension** — the part of the Cauchy stress the fibres carry, $\bar\lambda\,w'(\bar\lambda)/J$, split into an active part (made because the fibres are switched on) and a passive part.

**Finding (of the register)** — a recorded case where sources conflict or the evidence argues for another value, with a proposal; the model's value is not changed by it until a modelling round acts.

**Finite cell method** — higher-order elements on a lattice that does not follow the body, with the cells the surface cuts integrated accurately.

**Four-node square** — the flat counterpart of the eight-node brick: four corners, weights that are products of straight-line edge weights.

**Free surface** — a surface of a body that nothing presses on or pulls, so that the traction across it is zero.

**Hanging node** — a node of small bricks that lies in the middle of an edge or face of a larger neighbour and is not one of its corners.

**Hexahedron** — an element with six faces and eight corners, such as a brick; conforming hexahedra are bent to fill a body's outline.

**Ignored test** — a test left out of the ordinary run, because it is long or tests a part that is an option; it is run on request.

**Inf–sup condition** — the precise condition that a pairing of displacement and pressure in an element is stable: no pattern of pressure exists that the displacements do not feel.

**Interquartile range** — the span that holds the middle half of a set of values, from the value a quarter of the way up to the value three quarters of the way up.

**Isogeometric analysis** — using splines as elements, so that one set of weights describes both a body's shape and its deformation.

**Local support** — the property of a weight that it is non-zero only near its own node.

**Log–log plot** — a plot with both scales logarithmic, on which a power law is a straight line whose slope is the power.

**Material point method** — a particle method that carries the material on points moving through a background grid.

**Meshless method** — a method with nodes and no elements, each node's weight built from the nodes near it.

**Model-own pin** — a test that pins a number the model itself gives, not a measurement; it may be re-pinned, with a comment, when the model changes.

**Nine-node square** — a square with a node at each corner, at the middle of each edge and at its centre, whose edges can curve.

**Normal stress** — the part of the traction on a plane that pulls along the plane's normal, $\mathbf a \cdot \sigma\,\mathbf a$ for a unit direction $\mathbf a$; positive in tension.

**Numerical coarsening** — building a model of few large elements whose weights are computed from a fine mesh.

**Octree** — a mesh made by dividing bricks into eight, and those into eight again, where needed; in two dimensions, dividing squares into four gives a quadtree.

**Order of convergence** — the power $p$ in an error of $C\,h^p$: halving the bricks divides the error by $2^p$.

**Parameter register** — the record, one entry per number of the model's specifications, of each value, every candidate source with its subjects and method, and the rule that chose the value (`models/arm/register/`).

**Pass from a fault** — a measured check that passes only because of a modelling fault. By the owner's rule (29 November 2026) it is not a pass: when measured anatomy removes the fault, the anatomy is adopted after a confirming run and the check is reported as the failure it is.

**Patch** — the bricks round one node.

**Patch recovery** — fitting a linear function of position by least squares to the stress at the sample points of a node's patch, and taking its value at the node.

**Peridynamics** — a description of a solid by forces between points a distance apart, in place of derivatives.

**Plane strain** — the deformation of a slice through a long body in which nothing changes along the third direction, so that the material cannot move along it.

**Principal directions** — the three directions, square to one another, of the planes through a point on which the traction has no shear.

**Principal stresses** — the normal stresses on the planes of the principal directions, the eigenvalues of the stress; the largest is the greatest tension through the point, the smallest the greatest compression.

**Printed reference** — a measurement shown beside a test but neither pooled into its target nor tested against, because its protocol differs from the model's.

**Quadratic weights** — the weights of the three nodes of an edge at $\xi = -1$, 0 and 1: $\tfrac12\xi(\xi - 1)$, $1 - \xi^2$ and $\tfrac12\xi(\xi + 1)$.

**Reduced model** — a model of a body with far fewer unknowns than its mesh.

**Refinement** — making the bricks of a body smaller and computing again.

**Richardson extrapolation** — estimating the answer on bricks of size zero from answers on two sizes and the order: $u_{h/4} + (u_{h/4} - u_{h/2})/(2^p - 1)$.

**SD score** — the model's value less the measured mean, divided by the measured standard deviation: how many standard deviations the model lies from the average subject. The CT fit calls it a residual.

**Sexes weighted equally** — the rule that an average across people counts the women's mean and the men's mean once each, whatever their numbers: in a mean of two women and one man, the man counts as much as the two women together. Every table keeps each person's sex, "not reported" where the source is silent, so the sexes can be separated later.

**Subject metadata** — who was measured for a value: how many, their sex, age and size, and the method; kept so that the model can later be fitted to a person or a group.

**Symmetric** — said of a matrix whose entry in row $i$, column $j$ equals the one in row $j$, column $i$.

**Tetrahedron** — an element with four triangular faces and four corners.

**Tie (of a hanging node)** — the rule that fixes a hanging node at the average of the corners of the edge or face it lies on, so that the mesh stays in one piece; a node so held is a tied node, and a force on it is passed half to each end it is tied to.

**Tie reaction** — the force that holds a tied node where its rule puts it: the force the balance leaves unbalanced on that node. Tie reactions add up to no force and no moment, and they do no work on the motions the ties allow.

**Traction** — the force per unit area on a small plane through a point, $\sigma\,\mathbf n$ for the plane's unit normal $\mathbf n$.

**Trilinear** — said of the weights of an eight-cornered brick, each of which changes in a straight line along each of the cube's three directions; they carry every point of the unit cube to a point of the brick.

**von Mises stress** — the size of the deviator, $\sqrt{\tfrac32\,s : s}$; it ignores the pressure and has no direction.

**Zienkiewicz–Zhu error indicator** — the difference between the recovered and the raw stress at a brick's sample points, squared and weighted by volume: an estimate of where the bricks are too coarse.
