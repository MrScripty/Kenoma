**Area moment of inertia** — a measure, in m⁴, of how far the area of a bar's cross-section is spread from its centre line; for a rectangle of width $w$ and height $h$ it is $w\,h^3/12$. Also called the second moment of area: the sum over the section of each piece of area times the square of its distance from the neutral axis. With Young's modulus it sets how stiffly the section bends.

**Beam theory** — the description of a slender bar by the bending of its centre line alone; it gives the deflection of a bar fixed at one end and loaded at the other as $F\,L^3/(3\,E\,I)$.

**Binding by area** — binding an attachment's nodes by sharing its patch of surface among the cubes it passes through and binding the corners of every cube that holds at least a set share of a cube's face.

**Binding by vertex** — binding an attachment's nodes by binding the corners of every cube that holds a corner of a triangle of its patch of surface; the simulator's default.

**Body force** — a force spread through the volume of a body, such as gravity, given for each cubic metre, in newtons per cubic metre.

**Brick** — an element with six faces and eight corners.

**Bulk modulus** — the pressure needed for each unit of the fraction of volume lost, written $\kappa$, in pascals; a large value means a material that is hard to squeeze.

**Clamp (of a bound origin)** — an origin bound to bone over a wide patch, which can carry a twisting load as well as a pull, so that the line of the muscle's force need not pass through the origin, as a tendon's must.

**Connected piece** — a part of the tissue inside a brick any bit of which can be reached from any other without leaving the tissue or the brick.

**Contact reach** — the distance, 2 mm in the arm, within which a muscle's surface counts as lying on a bone; the part of the surface within it is where an attachment is looked for.

**Converged** — said of a search for balance that has stopped because its residual is below the tolerance.

**Curvature** — the rate of change of a slope: the second derivative of a quantity.

**Cut brick** — a brick of the lattice that the body's surface passes through, so that only part of it, its filled fraction, holds tissue; a brick wholly inside is a whole, or full, brick.

**Deformation** — the rule that says where every point of a body's reference shape has gone.

**Deformation gradient** — the matrix $F$ that carries a small arrow drawn in the material to the arrow joining the same bits of material in the deformed shape.

**Deformed shape** — the shape a body has now.

**Depth** — for a point that has got inside an obstacle, how far inside it is: minus its signed distance, in metres.

**Distance grid** — the signed distances to one obstacle, worked out once at the nodes of a regular grid and stored; between the nodes the value is a weighted average of the eight nodes around the point.

**Elastic** — said of a material that gives back all the work done on it, so that what it has stored depends only on how it is deformed now.

**Element** — one of the small pieces into which a body is cut so that its shape can be described by the positions of their corners.

**Embedded** — said of a surface each of whose points is tied to the brick of a lattice that it lies in, so that the brick's eight corners carry it along.

**Equilibrium** — the state of a body in which the forces on every part of it add up to zero.

**Fibre direction** — a unit vector $\mathbf{a}_0$, drawn in the material in its reference shape, that points along the fibres.

**Fibre stretch** — the stretch ratio of the fibres: the length of what the deformation gradient makes of the fibre direction, $\lambda_f = |F\,\mathbf{a}_0|$.

**Fibre-span rule** — cutting a muscle's attachment down to the part of its surface at least as far from the insertion as the muscle's fibres are long.

**Fibrocartilaginous enthesis** — an attachment at which a tendon passes through a layer of cartilage-like tissue, part of it mineralised, before it reaches the bone.

**Fibrous enthesis** — an attachment at which a tendon or muscle is fastened to the shaft of a bone directly or through the periosteum.

**Filled fraction** — the share of a brick's volume that lies inside the surface of the body, written $\phi$; the brick's energy, forces and stiffness count in proportion to it.

**Finite element method** — the way of describing a deformable body by cutting it into elements and keeping only the positions of their nodes as unknowns.

**Fleshy origin** — an origin at which a muscle's fibres arise straight from the periosteum over a broad area, without a tendon.

**Ground substance** — the soft material in which the fibres of a tissue lie; in the simulator, a neo-Hookean solid.

**Hertz's law** — the exact result for two elastic balls pressed together over a contact that is small beside them; for a rigid ball of radius $R$ pressed a depth $\delta$ into a flat elastic body, the force is $\tfrac43 E^* \sqrt{R}\,\delta^{3/2}$.

**Incompressible** — said of a material whose volume cannot change; tissue, whose volume changes very little, is called nearly incompressible.

**Interpolation** — the rule that gives the position of a point inside an element as a weighted average of the positions of the element's corners.

**Laplace's equation** — the condition that a quantity has no bump or dip inside a region: its value at each point is the average of its values around the point.

**Lattice** — equal cubes laid edge to edge along the axes over a body; the cubes with some of the body inside them are the body's bricks.

**Lattice spacing** — the edge of one cube of a lattice, written $h$, in metres.

**Line search** — the shortening of a step, here by repeated halving, until the potential energy has fallen.

**Locking** — the far too stiff response of an element whose corners cannot produce a deformation that keeps the volume at every sample point.

**Mean volume ratio** — a brick's volume now divided by its volume in the reference shape, written $\theta$: the average of the volume ratios at its sample points.

**Minimum weight** — the smallest share, 0.02, for which a brick is counted, however little of it is inside the body.

**Neo-Hookean solid** — the material whose stored energy density is half its shear modulus times the amount by which the sum of the squared stretch ratios exceeds 3.

**Nodal loads** — the forces on the nodes that stand for a load spread through or over a body, found with the bricks' weights of each corner.

**Node** — a corner of an element; neighbouring elements share the nodes where they meet.

**Nominal stress** — force divided by the cross-section that carries it in the reference shape, in pascals.

**Offset** — a depth of overlap that contact forgives: a point is charged only for the part of its depth beyond it.

**Penalty** — a way of keeping bodies apart in which overlap is allowed but stores an energy that rises steeply with its depth.

**Penalty stiffness** — the constant $k$ of a penalty: the contact pressure for each metre of depth, in pascals per metre.

**Periosteum** — the thin two-layered sheet that covers the outside of a bone except where cartilage covers it.

**Potential** — for fibre directions, a number given to every point of a muscle, 0 at its origin, 1 at its insertion and smooth between, whose gradient the fibres follow.

**Potential energy** — for a body and its loads, the stored energy of the body minus, for each loaded node, the load times how far the node has gone along it; written $\Pi$, in joules.

**Quadratic convergence** — the behaviour of a search in which each step roughly squares the error of the one before, so that the number of correct digits about doubles at every step.

**Reference shape** — the shape of a body that all changes are measured from.

**Residual (of a balance)** — the largest unbalanced force on any free coordinate of any node, in newtons.

**Sample point** — one of the eight places inside a brick at which the deformation gradient and the energy density are worked out; engineers call them integration points.

**Shear modulus** — the shear stress needed for each unit of shear strain, written $\mu$, in pascals; a small value means a material that is easy to push out of shape.

**Shear strain** — the sideways displacement of the top of a sheared block divided by its height.

**Shear stress** — the force along a face divided by the area of that face, in pascals.

**Shear wave** — a sideways disturbance travelling through a soft tissue, at a speed that is the square root of its shear modulus divided by its density; so a measured speed gives the modulus.

**Signed distance** — the distance from a point to the nearest part of an obstacle's surface, positive outside the obstacle and negative inside, written $\phi$.

**Slice** — the part of a body between two values of the potential; slices in equal steps of the potential cut a muscle across its fibres.

**Solid angle** — the measure of how much of the view from a point a patch of surface fills: the area the patch covers on a ball of radius 1 round the point, of which the whole is $4\pi$.

**Stiffness matrix** — the table $K$ whose entry in row $i$ and column $j$ says how much the force on coordinate $i$ changes for each unit that coordinate $j$ moves.

**Stored energy density** — the energy stored in a piece of deformed material divided by the volume the piece had in the reference shape, written $W$, in joules per cubic metre.

**Stretch rate** — the rate at which a stretch ratio is changing, per second.

**Stretch ratio** — the length of a line drawn in the material now, divided by its length in the reference shape, written $\lambda$.

**Tolerance (of a search for balance)** — the size of residual, set in advance, below which a search for balance stops.

**True stress** — force divided by the cross-section that carries it in the deformed shape, in pascals.

**Unevenness** — half the difference between the fibre stretches of the two halves of a block.

**Volume ratio** — the volume of a small piece of material now divided by its volume in the reference shape, written $J$; it is the determinant of the deformation gradient.

**Winding number** — the number of times a closed line, or a closed surface, wraps round a point: 1 for a point inside it and 0 for a point outside.
