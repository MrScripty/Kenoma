**Adaptive rule** — a stepping rule that estimates the error of each step it takes and uses the estimate to accept or repeat the step and to choose the length of the next.

**ADMM** — the alternating direction method of multipliers: an alternation like projective dynamics' that allows general materials and hard constraints while keeping the matrix it solves with the same from step to step. Run to the end, it gives the time step of the true material.

**Algebraic multigrid** — a multigrid that builds its coarse levels from the matrix alone, as smoothed aggregation does, and not from coarser bricks as a geometric multigrid would; the simulator's is of this kind.

**Amplification factor** — the number by which one step of a stepping rule multiplies the solution of the test equation. A rule keeps a decaying quantity from growing when the factor's size is at most 1.

**Amplitude kept per period** — the ratio of one peak of a damped vibration to the peak one period later; $e^{-\delta}$ for logarithmic decrement $\delta$.

**Analysis (of a sparse matrix)** — the first part of a sparse factorisation: choosing the order in which unknowns are eliminated and working out where every entry of the factor will lie. It depends only on the matrix's pattern, so it can be reused for every matrix of the same pattern.

**Assembly** — building the stiffness matrix and the forces of every brick for one shape; one of the units in which the solver's work is counted.

**Back end** — the part of the program that does the arithmetic of a solve; the simulator has one on the CPU and one on an NVIDIA graphics card.

**Backward Euler** — the stepping rule that advances the state using the rates at the end of the step; each step means solving an equation for the new state.

**Bit for bit** — said of two computations whose results agree in every binary digit, not merely to rounding.

**Block preconditioner** — a preconditioner for a system with two kinds of unknowns, such as moves and pressures, that treats each kind with its own rough solve.

**Bossak rule** — a member of the Newmark family of stepping rules that weights the inertia between the two ends of the step; second order, it removes vibrations too fast for the step at a rate set by its spectral radius at infinity.

**Bound node** — a node of a body of tissue that moves with a bone: its place in the bone's frame is fixed, so the bone's pose puts it in the world. The tissue pulls on the bone with the force that holds the node, reversed.

**Chebyshev smoother** — a smoother that is a polynomial, of degree 3 in the simulator, in the preconditioned matrix; it needs only products with the matrix, so it runs the same on any number of threads.

**Cholesky factorisation** — elimination for a symmetric positive definite matrix, kept for reuse. It breaks down exactly when the matrix is not positive definite.

**Chord step** — a Newton step that reuses the last factorisation of the stiffness with new forces instead of factorising again; cheaper, but it gains fewer digits.

**Condition number** — for a symmetric positive definite matrix, the ratio of the greatest curvature of its bowl to the least. The larger it is, the more steps an iterative solver needs.

**Conjugate** — said of two directions when a move along one leaves the slope of the bowl along the other unchanged.

**Conjugate gradients** — an iterative method for linear equations with a symmetric positive definite matrix, in which each step goes along the residual corrected by a share of the previous direction, so that the directions are conjugate.

**Consistency check** — a diagnostic that compares, along a Newton step, the assembled forces with the slope of the energy and the stiffness with the slope of the forces, part by part and brick by brick. It finds where the energy is far from what the stiffness predicts (`KENOMA_CONSISTENCY`).

**Covering pattern** — on the CUDA back end, a sparse pattern laid out to include the blocks of earlier matrices as well as the present one's, so that one analysis serves every later matrix it covers, the missing entries stored as zeros.

**CUDA** — NVIDIA's platform for running general computations on its graphics cards; the simulator's second back end uses it.

**Curvature along a direction** — for a stiffness matrix $K$ and a move $\mathbf{d}$, the number $\mathbf{d}\cdot K\mathbf{d} \div \mathbf{d}\cdot\mathbf{d}$: how fast the slope of the energy changes for each metre moved that way, in newtons per metre.

**Damping (of a joint)** — the fall in a muscle's torque about a joint for each radian per second at which the joint turns, in N·m·s/rad. In a muscle it comes from the slope of the force–velocity curve.

**Damping ratio** — the damping of one mode of vibration as a fraction of the least damping that would stop it vibrating; $\zeta = \delta/\sqrt{4\pi^2 + \delta^2}$ for logarithmic decrement $\delta$.

**Dashpot** — a damper whose force is in proportion to how fast it is stretched; drawn beside a spring, it pictures the Kelvin–Voigt law.

**Device** — in graphics programming, the graphics card with its own memory, as against the host.

**Dissipation potential** — a term added to a step's incremental potential whose derivative is the viscous force at the step's rate; it keeps a step with damping one minimisation.

**Dynamic amplification** — how many times further a body is moved by a force changing at frequency $f$ than by the same force held still: $1/(1 - (f/f_n)^2)$ for a natural frequency $f_n$.

**Elastography** — measuring a soft tissue's stiffness, and its loss of energy, from waves of shaking sent through it; magnetic resonance elastography does it inside a scanner.

**Elimination** — solving linear equations by using one equation to remove one unknown from the others, until one equation in one unknown is left, and then working backward.

**Energy ledger** — the account, step by step, of the work put into the tissue against its gains in kinetic and stored energy and its losses to viscosity and to the stepping rule, with the residual left over.

**Envelope (of runs)** — at each recorded instant, the range from the smallest to the largest value that a set of runs gives for one quantity.

**Error (of a guess)** — the guess at the solution of a set of equations less the true solution. An iterative method sees only the residual, but the error decides how fast it finishes.

**Event (on a graphics card)** — a timestamp the card writes when its queue of work reaches it; two events around a kernel give that kernel's own time on the card.

**Exact rewriting** — a change in how the solver computes something that gives the same answer to the rounding of the arithmetic, such as the reduction to free nodes or a different elimination order.

**Factorisation** — an elimination carried out once and kept, so that the same matrix can be solved with again for little further work.

**Fill-in** — entries of a sparse matrix that were zero and become non-zero during elimination.

**Forcing term** — in inexact Newton, the fraction of the unbalanced force that each step's linear equations are allowed to leave unsolved.

**Frame-quantity** — one recorded quantity, such as the elbow's angle or one muscle's pull, at one recorded instant of a run.

**Free tendon** — the part of a tendon beyond the muscle's belly, from the last fibres to the bone.

**Fused multiply-add** — one machine operation that forms a product and adds it to a sum with a single rounding instead of two; the simulator's kernels are compiled without it so that they round as the CPU does.

**Gauss–Newton stiffness** — the part of a stiffness matrix that keeps only the first derivatives of a contact's geometry; on a faceted surface it leaves out the folds at the triangles' edges.

**Gauss–Seidel** — an iteration that visits the corners in turn and moves each to where the forces on it balance, with its neighbours held where they are at that moment.

**Geometric multigrid** — a multigrid that builds its coarse levels from coarser bricks, as an algebraic multigrid does not.

**Ghost penalty** — a penalty on the jump of the deformation's gradient across the faces of cubes that a body's surface cuts. With a lattice that does not follow the body, it keeps nearly empty cubes from leaving nodes with almost no stiffness. Not yet tried on the arm.

**Green strain** — $\tfrac12(F^\mathsf{T}F - I)$ for deformation gradient $F$: a measure of stretch in every direction that is zero in the reference shape and unchanged by a rigid rotation.

**Host** — in graphics programming, the computer's processor and main memory, as against the device.

**Incremental potential** — the quantity whose least value is one time step's answer when the tissue has mass: stored energy, less the loads' work, plus $\tfrac12 c\,(x - \hat x)^\mathsf{T} M (x - \hat x)$.

**Inexact Newton** — Newton's method with each step's linear equations solved only until their residual is a chosen fraction of the unbalanced force.

**Interleaved pairs** — a way of timing a change on a shared machine: the code before and the code after are run in turn, several times each, so that a change in the machine's load falls on both sides alike. The median ratio of the pairs is quoted.

**Item (of the solver)** — one named setting in the tissue solver's list, such as `predict-carry` or `shift-certify`. The defaults are a fixed list; a run may add items, or drop one by naming it with a minus sign.

**Jacobian** — the table whose entry in row *i* and column *j* is the rate at which the rate of change of state *i* changes when state *j* is nudged.

**Kelvin–Voigt law** — a viscous stress acting side by side with the elastic one, like a spring and a dashpot in parallel; in the simulator $\sigma_v = 2\eta\operatorname{dev}(d)$ on the shape-changing part of the deformation.

**Kernel (on a graphics card)** — a small program that the card runs on many threads at once, each thread on its own share of the data.

**Leave-one-out** — checking a rule built from a set of runs, or of measurements, against each member in turn, with that member left out of the set it is checked against.

**Levels (of a multigrid)** — the same equations written out at several resolutions, from the body's own bricks down to a few large pieces.

**Levenberg–Marquardt shift** — a shift added to a Newton step's matrix in proportion to how far the search is from balance, so that it fades as the search closes in.

**Line muscle** — a muscle with no body of tissue that pulls on the skeleton along its path, as in the line model, beside the muscles that have bodies.

**Line-search trial** — one length of step tried by a line search; a unit in which the solver's work is counted.

**Linear convergence** — convergence in which each step of an iteration leaves a fixed fraction of the error; the steps needed grow without limit as that fraction approaches 1.

**Linear equations** — equations in which each unknown appears multiplied by a fixed number, and nothing is squared or put through a curve.

**Logarithmic decrement** — the natural logarithm of one peak of a damped vibration divided by the next, $\delta = \ln(a_n/a_{n+1})$.

**Loss tangent** — for a material shaken at a steady frequency, the ratio of the part of its stress that follows the rate of deformation to the part that follows the deformation; about twice a mode's damping ratio.

**Maxwell element** — a spring and a damper in series, whose stress relaxes away with a time of its own when its stretch is held.

**MINRES** — an iterative method for symmetric linear equations that need not be positive definite, such as a saddle-point system.

**Mixed precision** — doing part of a computation in fewer digits, such as a 32-bit factor, and the rest in more, such as 64-bit residuals, with refinement to recover the lost digits.

**Model reduction** — letting a body move only in a few tens or hundreds of chosen shapes and solving for how much of each. Run to the end, it gives the best answer among those shapes.

**Multigrid** — an iterative method that smooths the error on the body's own bricks and sends what is left to ever coarser levels, where it looks rough again and can be smoothed in turn.

**Musculotendinous junction** — the place where a muscle's fibres end and its tendon begins.

**Natural frequency** — a frequency at which a body, disturbed and let go, vibrates by itself.

**Nested dissection** — an order of elimination that cuts a mesh in half by a separator, numbers the separator last, and does the same inside each half.

**Newmark family** — the family of stepping rules for bodies with mass that goes back to Newmark in 1959; the trapezoidal rule and the Bossak rule belong to it.

**Nonlinear elimination** — solving a small part of a nonlinear system on its own at every trial of the outer search, so that the outer search sees that part already balanced.

**Path choice** — a part of the solver that changes the route a search takes to a balance (its matrix, its step lengths, its starting guess) but not the test the balance must pass.

**Pattern (of a sparse matrix)** — which entries of the matrix are not zero; contact changes it when a point starts pressing on another body.

**Perturbation (of a run)** — a change to a run so small that it should make no physical difference, used to measure how much the run's result depends on chance in its path.

**Position-based dynamics (PBD)** — the method behind many real-time simulations, which relaxes its constraints one at a time, as Gauss–Seidel does; its constraints grow stiffer as the iteration count rises or the time step falls.

**Positive definite** — said of a symmetric matrix for which every possible move costs energy; the matrix of a body at a stable balance.

**Preconditioner** — a cheap, rough solve applied to the residual in every step of an iterative method, which reshapes the bowl into a rounder one.

**Projective dynamics** — a method that takes implicit time steps with specially designed energies that an alternating optimisation can solve quickly. Run to the end, it gives the time step of those energies, not of the arm's fibres; it is a quasi-Newton method.

**Prolongation** — in multigrid, carrying a correction from a coarse level to the next finer one.

**Prony series** — a law of a material built from a spring that holds when loaded slowly and a set of Maxwell elements in parallel with it, each with its own relaxation time.

**Quasi-Newton method** — a method that takes steps like Newton's but solves each with a cheaper stand-in for the stiffness matrix, often improved from step to step by how the forces changed.

**Rate of convergence (of a cycle)** — the fraction of the residual one cycle of an iteration leaves.

**Rayleigh damping** — damping in proportion to a body's mass and stiffness matrices; its mass part brakes rigid motion, so the simulator does not use it.

**Rayleigh quotient** — $x^\mathsf{T} K x / x^\mathsf{T} x$ for a vector $x$. It is never below the lowest eigenvalue of the symmetric matrix $K$, so any vector gives an upper bound on that eigenvalue.

**Refinement (iterative)** — improving a solution by solving again for the part of the right-hand side it misses, measured with the accurate matrix; with a 32-bit factor it is guaranteed to converge only while the condition number is below about 10⁸.

**Repaired stiffness** — the stiffness matrix built from bricks whose downward curvatures have each been set to zero; it is always positive semi-definite, so a step made with it points downhill.

**Reproducibility band** — the range, frame by frame, within which runs of the default fall when nothing physical has changed, widened by a margin; a change is judged against it.

**Resident (data)** — kept in the graphics card's memory between uses instead of being copied back to the host and sent again.

**Residual (of linear equations)** — what is left of the right-hand side of a set of linear equations after a guess has been put into them. It is zero at the solution and points downhill on the bowl.

**Restriction** — in multigrid, carrying a residual from a level to the next coarser one.

**Saddle** — a point of an energy that is lowest along some directions and highest along others; at a saddle the forces can balance without the balance being stable.

**Saddle-point system** — a set of symmetric linear equations whose energy rises in some directions and falls in others, like a saddle; its matrix is not positive definite.

**Saturated (spread)** — said of a spread between runs that stays the same size however small the change that causes it.

**Separator** — a set of nodes, such as a plane of a lattice, whose removal splits a mesh into parts that share no brick.

**Shift** — a stiffness $\sigma$, in newtons per metre, added to every free coordinate of a stiffness matrix to make it positive definite.

**Smoothed aggregation** — a way of building a multigrid's coarse levels from the matrix alone: corners are gathered into small groups, each group becomes a coarse corner that can move by its six rigid motions, and the jumps between groups are smoothed.

**Smoother** — a cheap iteration that corrects each corner from its own equation and its neighbours' values. It removes error that changes sign from corner to corner quickly and smooth error slowly.

**Sparse matrix** — a matrix in which almost every entry is zero.

**Spectral radius at infinity** — $\rho_\infty$, the fraction of its amplitude that a vibration far too fast for the step keeps in each step of a rule such as Bossak's; 1 for the trapezoidal rule.

**Stable balance** — a shape at which the forces balance and the stiffness matrix is positive definite, so that every small push stores energy.

**Steepest descent** — an iterative method for linear equations that moves from each guess along the residual to the lowest point of the bowl on that line.

**Sufficient decrease** — the line search's test that a shortened step must lower the potential by at least a set share (10⁻⁴ in the simulator) of what the slope promised for that length.

**Sweep** — one visit of Gauss–Seidel, or of a smoother, to every corner.

**Symmetric matrix** — a matrix whose entry in row *i*, column *j* equals its entry in row *j*, column *i*.

**Tangent prediction** — a first guess for a search, made by moving the free nodes as far as, to first order, the move of the bound nodes asks them to; the default start of the simulator's carried moves since round SOLVE1.

**Tendon line** — in the tissue arm, a tendon that goes on as a line from the cut end of a muscle body, along the line muscle's path to the insertion, pulled by one stored energy of its length.

**Test equation** — the equation dy/dt = −λy, in which a quantity shrinks at a rate λ times its own size; the simplest equation with one rate in it.

**Tolerance (of a stepping rule)** — the error a stepping rule is allowed in one step, given for each state as an absolute amount plus a fraction of the state's size.

**Trapezoidal rule** — advancing over an interval at the average of the slopes at its two ends.

**TR-BDF2** — the simulator's implicit stepping rule: a trapezoidal stage part of the way through the step and then a stage to its end, both solved with one matrix. It is second order, never makes a decaying quantity grow, and removes infinitely fast parts completely.

**Trust region** — a limit on the length of a Newton step within which the fitted quadratic is trusted; the best step inside it follows downward curvature to its edge.

**Unit in the last place** — the size of one step in the last binary digit of a number; two good routines for the same function, such as the exponential on the CPU and on the card, may differ by one.

**Utilisation (of a graphics card)** — the share of time during which the card's processors are running a program's kernels.

**Validation** — determining how far a model's equations are an accurate picture of the real world, for the use the model is meant for.

**V-cycle** — one pass of multigrid: smooth and restrict level by level down to the coarsest, solve there outright, then prolong and smooth level by level back up.

**Velocity Verlet** — the stepping rule that changes the velocity by half a step's worth, moves the position for a whole step with that velocity, and then changes the velocity by the other half with the acceleration at the new position. It is also called Störmer–Verlet or leapfrog, and it is of second order.

**Verification** — determining that a program represents its equations, and their solution, accurately.

**Viscosity** — the ratio of a viscous stress to the rate of shape change that causes it, in Pa·s.

**Viscous stress** — a stress in proportion to how fast a material changes shape.

**XPBD** — a version of position-based dynamics whose stiffness does not depend on the iteration count. It drops parts of the stiffness matrix to do so, and so converges to the answer of changed equations, no faster than PBD.
