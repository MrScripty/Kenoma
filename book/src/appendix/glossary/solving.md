**Adaptive rule** — a stepping rule that estimates the error of each step it takes and uses the estimate to accept or repeat the step and to choose the length of the next.

**Amplification factor** — the number by which one step of a stepping rule multiplies the solution of the test equation. A rule keeps a decaying quantity from growing when the factor's size is at most 1.

**Amplitude kept per period** — the ratio of one peak of a damped vibration to the peak one period later; $e^{-\delta}$ for logarithmic decrement $\delta$.

**Backward Euler** — the stepping rule that advances the state using the rates at the end of the step; each step means solving an equation for the new state.

**Bossak rule** — a member of the Newmark family of stepping rules that weights the inertia between the two ends of the step; second order, it removes vibrations too fast for the step at a rate set by its spectral radius at infinity.

**Bound node** — a node of a body of tissue that moves with a bone: its place in the bone's frame is fixed, so the bone's pose puts it in the world. The tissue pulls on the bone with the force that holds the node, reversed.

**Calibration** — adjusting a model's numbers to improve its agreement with measurements. Measurements used for calibration cannot also serve as validation.

**Cholesky factorisation** — elimination for a symmetric positive definite matrix, kept for reuse. It breaks down exactly when the matrix is not positive definite.

**Condition number** — for a symmetric positive definite matrix, the ratio of the greatest curvature of its bowl to the least. The larger it is, the more steps an iterative solver needs.

**Conjugate** — said of two directions when a move along one leaves the slope of the bowl along the other unchanged.

**Conjugate gradients** — an iterative method for linear equations with a symmetric positive definite matrix, in which each step goes along the residual corrected by a share of the previous direction, so that the directions are conjugate.

**Damping (of a joint)** — the fall in a muscle's torque about a joint for each radian per second at which the joint turns, in N·m·s/rad. In a muscle it comes from the slope of the force–velocity curve.

**Damping ratio** — the damping of one mode of vibration as a fraction of the least damping that would stop it vibrating; $\zeta = \delta/\sqrt{4\pi^2 + \delta^2}$ for logarithmic decrement $\delta$.

**Dissipation potential** — a term added to a step's incremental potential whose derivative is the viscous force at the step's rate; it keeps a step with damping one minimisation.

**Dynamic amplification** — how many times further a body is moved by a force changing at frequency $f$ than by the same force held still: $1/(1 - (f/f_n)^2)$ for a natural frequency $f_n$.

**Elimination** — solving linear equations by using one equation to remove one unknown from the others, until one equation in one unknown is left, and then working backward.

**Energy ledger** — the account, step by step, of the work put into the tissue against its gains in kinetic and stored energy and its losses to viscosity and to the stepping rule, with the residual left over.

**Factorisation** — an elimination carried out once and kept, so that the same matrix can be solved with again for little further work.

**Fill-in** — entries of a sparse matrix that were zero and become non-zero during elimination.

**Green strain** — $\tfrac12(F^\mathsf{T}F - I)$ for deformation gradient $F$: a measure of stretch in every direction that is zero in the reference shape and unchanged by a rigid rotation.

**Incremental potential** — the quantity whose least value is one time step's answer when the tissue has mass: stored energy, less the loads' work, plus $\tfrac12 c\,(x - \hat x)^\mathsf{T} M (x - \hat x)$.

**Jacobian** — the table whose entry in row *i* and column *j* is the rate at which the rate of change of state *i* changes when state *j* is nudged.

**Kelvin–Voigt law** — a viscous stress acting side by side with the elastic one, like a spring and a dashpot in parallel; in the simulator $\sigma_v = 2\eta\operatorname{dev}(d)$ on the shape-changing part of the deformation.

**Linear equations** — equations in which each unknown appears multiplied by a fixed number, and nothing is squared or put through a curve.

**Logarithmic decrement** — the natural logarithm of one peak of a damped vibration divided by the next, $\delta = \ln(a_n/a_{n+1})$.

**Loss tangent** — for a material shaken at a steady frequency, the ratio of the part of its stress that follows the rate of deformation to the part that follows the deformation; about twice a mode's damping ratio.

**Natural frequency** — a frequency at which a body, disturbed and let go, vibrates by itself.

**Positive definite** — said of a symmetric matrix for which every possible move costs energy; the matrix of a body at a stable balance.

**Preconditioner** — a cheap, rough solve applied to the residual in every step of an iterative method, which reshapes the bowl into a rounder one.

**Rayleigh damping** — damping in proportion to a body's mass and stiffness matrices; its mass part brakes rigid motion, so the simulator does not use it.

**Residual** — what is left of the right-hand side of a set of linear equations after a guess has been put into them. It is zero at the solution and points downhill on the bowl.

**Sparse matrix** — a matrix in which almost every entry is zero.

**Spectral radius at infinity** — $\rho_\infty$, the fraction of its amplitude that a vibration far too fast for the step keeps in each step of a rule such as Bossak's; 1 for the trapezoidal rule.

**Steepest descent** — an iterative method for linear equations that moves from each guess along the residual to the lowest point of the bowl on that line.

**Symmetric matrix** — a matrix whose entry in row *i*, column *j* equals its entry in row *j*, column *i*.

**Test equation** — the equation dy/dt = −λy, in which a quantity shrinks at a rate λ times its own size; the simplest equation with one rate in it.

**Tolerance** — the error a stepping rule is allowed in one step, given for each state as an absolute amount plus a fraction of the state's size.

**TR-BDF2** — the simulator's implicit stepping rule: a trapezoidal stage part of the way through the step and then a stage to its end, both solved with one matrix. It is second order, never makes a decaying quantity grow, and removes infinitely fast parts completely.

**Trapezoidal rule** — advancing over an interval at the average of the slopes at its two ends.

**Validation** — determining how far a model's equations are an accurate picture of the real world, for the use the model is meant for.

**Velocity Verlet** — the stepping rule that changes the velocity by half a step's worth, moves the position for a whole step with that velocity, and then changes the velocity by the other half with the acceleration at the new position. It is also called Störmer–Verlet or leapfrog, and it is of second order.

**Verification** — determining that a program represents its equations, and their solution, accurately.

**Viscosity** — the ratio of a viscous stress to the rate of shape change that causes it, in Pa·s.

**Viscous stress** — a stress in proportion to how fast a material changes shape.
