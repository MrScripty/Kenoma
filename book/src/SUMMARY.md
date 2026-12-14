# Summary

[About this book](about.md)

# Mathematics toolkit

- [Vectors: arrows with length and direction](math/vectors.md)
- [Matrices: machines that move points](math/matrices.md)
- [Rates of change](math/derivatives.md)
- [Adding up small pieces](math/integrals.md)

# Rigid mechanics

- [Force changes motion](rigid/force.md)
- [Torque: the turning effect of a force](rigid/torque.md)
- [Energy and work](rigid/energy.md)
- [Stepping through time](rigid/time-stepping.md)

# Skeleton

- [Bones as rigid bodies](skeleton/rigid-body.md)
- [Turning in three dimensions](skeleton/rotation.md)
- [Joints and degrees of freedom](skeleton/joints.md)
- [The equations of a moving chain](skeleton/chain-dynamics.md)
- [Scaling a skeleton to a person](skeleton/scaling.md)
- [A first arm: a forearm on a hinge](skeleton/first-arm.md)

# Muscle, tendon and ligament in one dimension

- [What a muscle is](muscle/anatomy.md)
- [How a fibre makes force: length](muscle/force-length.md)
- [How a fibre makes force: speed](muscle/force-velocity.md)
- [Switching a muscle on and off](muscle/activation.md)
- [Measured activation: how hard the elbow flexors work](muscle/measured-activation.md)
- [The fibre as a force generator](muscle/hill-model.md)
- [Fibres at an angle](muscle/pennation.md)
- [Stage 1: a muscle straight onto bone](muscle/muscle-on-bone.md)
- [Tendon: a stiff spring in series](muscle/tendon.md)
- [Balancing fibre against tendon](muscle/fibre-tendon-balance.md)
- [Stage 2: muscle, tendon, bone](muscle/muscle-tendon-bone.md)
- [Leverage: moment arms and wrapping paths](muscle/moment-arms.md)
- [Many muscles, one joint](muscle/load-sharing.md)
- [Ligaments: passive ties](muscle/ligaments.md)
- [Stage 3: the whole arm in one dimension](muscle/whole-arm-1d.md)
- [Holding tendons down: retinacula](muscle/retinacula.md)

# Real joints

- [What holds a joint together](joints/what-a-joint-is.md)
- [Joint surfaces: fitting shapes to bone](joints/surfaces.md)
- [Cartilage in contact](joints/contact.md)
- [Ligaments between real bones](joints/ligaments-3d.md)
- [Finding the pose where every force balances](joints/balance.md)
- [Stage 4: the real elbow](joints/real-elbow.md)
- [The forearm turns: the radius around the ulna](joints/forearm-rotation.md)
- [Why a relaxed elbow resists: capsule, bony stop and passive muscle](joints/passive-elbow.md)
- [Fitting bones to CT scans](joints/fitting-to-ct.md)

# Deformable tissue

- [Measuring a change of shape](tissue/deformation.md)
- [Stored energy and stress](tissue/stored-energy.md)
- [Tissue keeps its volume](tissue/volume.md)
- [Fibres in three dimensions](tissue/fibres.md)
- [Cutting a body into bricks](tissue/elements.md)
- [Finding the shape that balances](tissue/equilibrium.md)
- [A muscle from its surface](tissue/bodies-from-surfaces.md)
- [Fibres that feel their own speed](tissue/fibre-speed.md)
- [Tissues that touch](tissue/contact.md)
- [Tissue pulling on bone](tissue/attachment.md)
- [Tissue that has weight](tissue/weight.md)
- [Stage 5: a muscle in three dimensions](tissue/muscle-3d.md)

# Solving

- [Stiff equations and implicit steps](solving/stiff-steps.md)
- [Solving many equations at once](solving/linear-systems.md)
- [Steps near a saddle](solving/saddles.md)
- [Pressure as an unknown, and multigrid](solving/multigrid.md)
- [Tissue and skeleton together](solving/coupling.md)
- [Line muscles beside tissue bodies](solving/line-and-tissue.md)
- [When tissue's own inertia matters](solving/inertia.md)
- [Tissue that loses energy](solving/damping.md)
- [Keeping the books on energy](solving/energy-ledger.md)
- [How the simulator is checked](solving/trust.md)
- [When two runs disagree](solving/two-runs.md)
- [Fast methods and what they converge to](solving/fast-methods.md)
- [From the equations to the code](solving/equations-to-code.md)
- [Making the solver efficient](solving/efficiency.md)
- [Two back ends: CPU and CUDA](solving/back-ends.md)

# Surfaces, sheets and tendons

- [Even triangles](interfaces/remeshing.md)
- [Surfaces that touch everywhere](interfaces/surface-contact.md)
- [Stuck, sliding, or free to part](interfaces/interface-laws.md)
- [Barriers that never let surfaces cross](interfaces/barriers.md)
- [Sheets that only pull](interfaces/membranes.md)
- [Bending a sheet, and why thin bricks refuse to](interfaces/thin-bending.md)
- [Fabrics: two families of fibres](interfaces/fabrics.md)
- [Rods: a line and a frame](interfaces/rods.md)
- [Tendons as bodies](interfaces/tendon-volumes.md)

# How good is the answer?

- [How fine is fine enough?](accuracy/convergence.md)
- [Reading stress out of a body](accuracy/stress.md)
- [Bricks of two sizes](accuracy/refinement.md)
- [Bricks that can curve](accuracy/higher-order.md)
- [Other ways to cut a body](accuracy/other-methods.md)
- [Where the numbers come from](accuracy/evidence.md)
- [Where the model and the measurements disagree](accuracy/disagreements.md)

# Shapes from numbers

- [A muscle from a few numbers](shapes/swept-sections.md)
- [Coordinates that live in the muscle](shapes/muscle-coordinates.md)
- [Meshes that follow the muscle](shapes/conforming-meshes.md)

# The arm

- [The arm, piece by piece](arm/anatomy.md)
- [The whole arm in three dimensions](arm/whole-arm-3d.md)
- [The wrist as two rows of bones](arm/carpus.md)
- [Holding a weight with the fingers](arm/grasp.md)
- [The fingers: joints, tendons and the extensor sheet](arm/fingers.md)
- [The thumb](arm/thumb.md)
- [The moving shoulder girdle](arm/shoulder-girdle.md)
- [Fitting the arm to a person](arm/scaling.md)
- [One muscle, many people](arm/shape-variation.md)
- [Bones from CT scans: one bone, many people](arm/bone-shapes.md)
- [How much does a bone bend?](arm/bone-bending.md)
- [Nerves that slide](arm/nerves.md)
- [Arteries and veins](arm/vessels.md)
- [Skin, fat and the bursae](arm/skin-and-fat.md)
- [What the model leaves out](arm/limits.md)

# Appendices

- [Sources](appendix/sources.md)
- [Credits and acknowledgements](appendix/credits.md)
- [Data and model files](appendix/data.md)
- [Proved properties](appendix/proofs.md)
- [Building the book and the simulator](appendix/build.md)
- [Glossary](appendix/glossary.md)
