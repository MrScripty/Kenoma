<!-- Terms of the part "Surfaces, sheets and tendons", in alphabetical order. -->

**Active set** — the readings of a contact that press at a given shape. A Newton search finds it again whenever a point enters or leaves contact.

**Augmented Lagrangian** — a penalty that gives each point a pressure of its own, carried from one solve to the next and updated to the pressure the point pushed with, so that the overlap shrinks with every update.

**Barrier stiffness** — the constant κ, in pascals per metre, that multiplies the barrier's energy.

**Bending stiffness** — the moment needed for each unit of curvature of a sheet, per unit of its width, written $D$; for a uniform sheet $D = E\,t^3/12$, in newton metres.

**Biaxial test** — a test of a sheet in which it is pulled in two directions at once, usually by the four arms of a cross-shaped sample.

**Bicipital aponeurosis** — a sheet, also called the lacertus fibrosus, that leaves the biceps tendon and fans out over the muscles of the forearm.

**Bounded shear law** — a law for the shear across a sliding interface that rises like a spring for a small slip and never exceeds a limit τ: τ tanh(k_t s/τ).

**Bursa** — a closed sac holding a film of fluid between two tissues, whose walls slide and can move a little apart.

**Centre line** — the curve along the middle of a rod, which carries its cross-section.

**Centroid** — the point of a cross-section about which its area balances.

**Codimensional (barrier)** — made for bodies with fewer dimensions than the space they move in, such as sheets and rods; a codimensional barrier keeps such thin bodies at least their thickness apart.

**Complementarity condition** — the three conditions of exact contact at a point: the gap is not negative, the pressure is not negative, and one of them is zero.

**Consistent loads** — the forces a uniform pressure gives the corners of a surface: the pressure times each corner's share of the face.

**Contact patch test** — two blocks on meshes that do not match, pressed together by a uniform pressure; a way of reading contact passes it when the model shows the exact, uniform stress.

**Continuous collision detection** — finding the first moment at which surfaces moving along a step would touch.

**Cosserat rod** — a rod whose cross-section may turn freely against its centre line; it has six strains: one stretch, two shears, two bends and one twist.

**Coulomb friction** — friction that holds two surfaces together until the shear reaches a coefficient times the pressure, then lets them slide with that shear.

**Deep fascia** — the sleeve of dense collagen under the skin and fat that wraps the muscles of a limb.

**Edge collapse** — merging the two ends of a short edge into one corner, so that the two triangles that shared the edge disappear.

**Edge flip** — replacing the edge shared by two triangles with the other diagonal of the four-sided patch they make.

**Edge split** — cutting an edge at its middle, so that each of the two triangles that share it becomes two.

**Enthesis** — the place where a tendon or ligament attaches to bone.

**Fabric** — a sheet whose stiffness comes from two or more families of fibres that carry tension only, held in a soft matrix.

**Feature edge** — an edge that a remeshing must keep in place, such as an edge of the boundary of an attachment area.

**Feature loop** — the closed chain of feature edges round a patch of a surface; its corners are neither moved nor removed.

**FEBio** — an open finite-element program for biomechanics; the tissue arm makes up to ten updates of its contact a step, as FEBio's sliding contact does by default.

**Fibre family** — a set of parallel fibres in a material, described by one direction and one fibre law.

**Fibre-reinforced membrane** — a sheet whose tissue is stiffer along one family of fibres than across it, as the shoulder capsule's bands are.

**Footprint** — the patch of bone over which a tendon or ligament attaches.

**Gauss points** — the two places on an edge at which a reading is taken, each standing for half the edge, placed so that the two readings add up a straight line, or the product of two straight lines, exactly over the edge; the sample points of the chapter on elements, on a line.

**Incremental potential contact (IPC)** — a way of keeping surfaces apart by a barrier, an energy that becomes infinite at touching, with every trial move checked along its path for crossings.

**Intermuscular septum** — a wall of fascia that runs from the deep fascia in to a bone and parts one group of muscles from another.

**Internal tendon** — the part of a tendon that runs on inside its muscle's belly as a band or sheet, on which the fibres start or end.

**Interosseous membrane** — the sheet of fibres that joins the radius to the ulna along most of their length.

**Isotropic remeshing** — rebuilding a surface with nearly equilateral triangles of one edge length, every corner kept on the original surface.

**Kirchhoff rod** — a rod whose cross-section can turn about its centre line but stays square to it.

**Laplace's law** — for a sleeve pressed from inside by a pressure $p$, the tension per unit of its length is $T = p\,r$, with $r$ its radius.

**Loose connective tissue** — a sparse network of thin collagen and elastic fibres in a watery matrix that fills the space between neighbouring muscles, joining them and letting them slide.

**Median** — of a list of numbers, the value larger than one half of them and smaller than the other half.

**Membrane** — a sheet that stores energy only by stretching in its own plane.

**Mortar method** — a way of enforcing contact in which the gap is integrated over each piece where an edge of one surface faces an edge of the other.

**Node-to-segment contact** — reading contact at the corners of one surface, each against the edge of the other surface that lies under it.

**Pair law** — the interface law given to one pair of neighbouring bodies, chosen from what is known of that interface: bonded, sliding with or without shear, touching, or contact.

**Plane stress** — a state in which the stress across a sheet's thickness is zero and only the stresses in its plane remain.

**Reach** — the distance d̂ beyond which the barrier does nothing; touching surfaces are held between zero and d̂ apart.

**Reading** — a place on a face where the gap between two surfaces is measured, with the share of the face it stands for.

**Reference stress (of a tendon law)** — in the tendon law by force, the stress at which a tendon cube reaches its line tendon's strain at the muscle's peak force: that force over the tendon's cross-section, so the cube's stiffness follows its force. The measured tendon law, the default since tissue round T27, has none.

**Relaxed energy** — the least energy a sheet could have over every pattern of wrinkles too small to see; the skin's energy, so that a compressed direction stores nothing.

**Resultant** — a force or moment that the material on one side of a cut exerts on the other, added up over the whole cut.

**Rod** — a slender body described by a centre line carrying a frame and an assumed cross-section that keeps its shape.

**Sag** — how far a straight chord of length e stands off a curve of radius R at its middle, about e²/8R.

**Saint-Venant's principle** — the rule that how a load is applied to a body matters only near where it is applied; far away, only its resultants matter.

**Semismooth Newton** — Newton's method on a function that is smooth except where it switches, used to find the active set and the contact pressures together.

**Shared surface** — one surface for the interface between two bodies, carried by both, on which a law holds the two sides together.

**Shear locking** — an element's false stiffness in bending, from the shear its straight edges force on it when it is bent.

**Shell element** — an element that describes a thin sheet by its middle surface and treats bending directly.

**Singular** — said of a matrix that has no inverse, so that equations with it as their matrix have no single solution.

**Slip** — the part of the difference between two facing points that lies along their surfaces.

**Sliver** — a triangle with one very small angle, two of whose corners lie close together and the third far away.

**Solid-shell element** — a brick, one through a sheet's thickness, whose strains are interpolated so that it bends without shear locking.

**Station** — a slice of a muscle body square to its length; a body has 60. Its internal tendon's force and cross-section are worked out station by station.

**Strand** — a rod that carries no frame, only a smooth centre line.

**Subtendon** — the part of a tendon that comes from one of the muscles feeding it.

**Tangential smoothing** — moving each corner of a surface towards the mean of its neighbours, only along the surface.

**Target edge length** — the length L that a remeshing aims to give every edge.

**Tension-field theory** — the description of a sheet that stores no energy in the directions in which it is compressed, as a sheet that wrinkles does.

**Tension-only** — said of fibres that store energy when stretched and none when shortened.

**Tie** — a bonded interface: an energy that holds a point of one body to a point of the other, allowing neither gap nor slip.

**Tied normal** — an interface that holds the gap at zero, pushing and pulling, and lets the surfaces slide.

**Time of impact** — the fraction of a straight step at which a point would reach the other surface: the starting gap over the distance closed by the whole step.

**Toe-linear law** — the law measured in human tendon that the tissue arm's tendon cubes take by default: an exponential toe while the crimped fibres straighten, ending at 2.6 % strain, then a straight line whose slope is the tissue's modulus, 785.6 MPa. No force or cross-section enters it.

**Uniaxial test** — a test in which a strip of material is pulled in one direction, its sides free.

**Unilateral contact** — an interface that resists overlap and lets the surfaces part.

**Valence** — the number of edges that meet at a corner of a surface of triangles; six in a mesh of equilateral triangles.

**Zone (of an interface)** — a part of one body's surface over which a pair law holds; a pair may be bonded in one zone, near a shared origin, and slide in another.
