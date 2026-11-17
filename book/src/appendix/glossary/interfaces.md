<!-- Terms of the part "Surfaces, sheets and tendons", in alphabetical order. -->

**Active set** — the readings of a contact that press at a given shape. A Newton search finds it again whenever a point enters or leaves contact.

**Augmented Lagrangian** — a penalty that gives each point a pressure of its own, carried from one solve to the next and updated to the pressure the point pushed with, so that the overlap shrinks with every update.

**Barrier stiffness** — the constant κ, in pascals per metre, that multiplies the barrier's energy.

**Bounded shear law** — a law for the shear across a sliding interface that rises like a spring for a small slip and never exceeds a limit τ: τ tanh(k_t s/τ).

**Bursa** — a closed sac holding a film of fluid between two tissues, whose walls slide and can move a little apart.

**Complementarity condition** — the three conditions of exact contact at a point: the gap is not negative, the pressure is not negative, and one of them is zero.

**Consistent loads** — the forces a uniform pressure gives the corners of a surface: the pressure times each corner's share of the face.

**Contact patch test** — two blocks on meshes that do not match, pressed together by a uniform pressure; a way of reading contact passes it when the model shows the exact, uniform stress.

**Continuous collision detection** — finding the first moment at which surfaces moving along a step would touch.

**Coulomb friction** — friction that holds two surfaces together until the shear reaches a coefficient times the pressure, then lets them slide with that shear.

**Edge collapse** — merging the two ends of a short edge into one corner, so that the two triangles that shared the edge disappear.

**Edge flip** — replacing the edge shared by two triangles with the other diagonal of the four-sided patch they make.

**Edge split** — cutting an edge at its middle, so that each of the two triangles that share it becomes two.

**Feature edge** — an edge that a remeshing must keep in place, such as an edge of the boundary of an attachment area.

**Feature loop** — the closed chain of feature edges round a patch of a surface; its corners are neither moved nor removed.

**Isotropic remeshing** — rebuilding a surface with nearly equilateral triangles of one edge length, every corner kept on the original surface.

**Loose connective tissue** — a sparse network of thin collagen and elastic fibres in a watery matrix that fills the space between neighbouring muscles, joining them and letting them slide.

**Median** — of a list of numbers, the value larger than one half of them and smaller than the other half.

**Mortar method** — a way of enforcing contact in which the gap is integrated over each piece where an edge of one surface faces an edge of the other.

**Node-to-segment contact** — reading contact at the corners of one surface, each against the edge of the other surface that lies under it.

**Reach** — the distance d̂ beyond which the barrier does nothing; touching surfaces are held between zero and d̂ apart.

**Reading** — a place on a face where the gap between two surfaces is measured, with the share of the face it stands for.

**Sag** — how far a straight chord of length e stands off a curve of radius R at its middle, about e²/8R.

**Semismooth Newton** — Newton's method on a function that is smooth except where it switches, used to find the active set and the contact pressures together.

**Shared surface** — one surface for the interface between two bodies, carried by both, on which a law holds the two sides together.

**Slip** — the part of the difference between two facing points that lies along their surfaces.

**Sliver** — a triangle with one very small angle, two of whose corners lie close together and the third far away.

**Tangential smoothing** — moving each corner of a surface towards the mean of its neighbours, only along the surface.

**Target edge length** — the length L that a remeshing aims to give every edge.

**Tie** — a bonded interface: an energy that holds a point of one body to a point of the other, allowing neither gap nor slip.

**Tied normal** — an interface that holds the gap at zero, pushing and pulling, and lets the surfaces slide.

**Time of impact** — the fraction of a straight step at which a point would reach the other surface: the starting gap over the distance closed by the whole step.

**Unilateral contact** — an interface that resists overlap and lets the surfaces part.

**Valence** — the number of edges that meet at a corner of a surface of triangles; six in a mesh of equilateral triangles.
