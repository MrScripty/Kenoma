**Adaptive rule** — a stepping rule that estimates the error of each step it takes and uses the estimate to accept or repeat the step and to choose the length of the next.

**Amplification factor** — the number by which one step of a stepping rule multiplies the solution of the test equation. A rule keeps a decaying quantity from growing when the factor's size is at most 1.

**Backward Euler** — the stepping rule that advances the state using the rates at the end of the step; each step means solving an equation for the new state.

**Bound node** — a node of a body of tissue that moves with a bone: its place in the bone's frame is fixed, so the bone's pose puts it in the world. The tissue pulls on the bone with the force that holds the node, reversed.

**Calibration** — adjusting a model's numbers to improve its agreement with measurements. Measurements used for calibration cannot also serve as validation.

**Cholesky factorisation** — elimination for a symmetric positive definite matrix, kept for reuse. It breaks down exactly when the matrix is not positive definite.

**Condition number** — for a symmetric positive definite matrix, the ratio of the greatest curvature of its bowl to the least. The larger it is, the more steps an iterative solver needs.

**Conjugate** — said of two directions when a move along one leaves the slope of the bowl along the other unchanged.

**Conjugate gradients** — an iterative method for linear equations with a symmetric positive definite matrix, in which each step goes along the residual corrected by a share of the previous direction, so that the directions are conjugate.

**Curvature along a direction** — for a stiffness matrix $K$ and a move $\mathbf{d}$, the number $\mathbf{d}\cdot K\mathbf{d} \div \mathbf{d}\cdot\mathbf{d}$: how fast the slope of the energy changes for each metre moved that way, in newtons per metre.

**Damping (of a joint)** — the fall in a muscle's torque about a joint for each radian per second at which the joint turns, in N·m·s/rad. In a muscle it comes from the slope of the force–velocity curve.

**Elimination** — solving linear equations by using one equation to remove one unknown from the others, until one equation in one unknown is left, and then working backward.

**Factorisation** — an elimination carried out once and kept, so that the same matrix can be solved with again for little further work.

**Fill-in** — entries of a sparse matrix that were zero and become non-zero during elimination.

**Jacobian** — the table whose entry in row *i* and column *j* is the rate at which the rate of change of state *i* changes when state *j* is nudged.

**Linear convergence** — the way a search finishes when each step removes about the same fraction of the error, so that it gains a fixed number of correct digits a step.

**Linear equations** — equations in which each unknown appears multiplied by a fixed number, and nothing is squared or put through a curve.

**Nested dissection** — an order of elimination that cuts a mesh in half by a separator, numbers the separator last, and does the same inside each half.

**Positive definite** — said of a symmetric matrix for which every possible move costs energy; the matrix of a body at a stable balance.

**Preconditioner** — a cheap, rough solve applied to the residual in every step of an iterative method, which reshapes the bowl into a rounder one.

**Repaired stiffness** — the stiffness matrix built from bricks whose downward curvatures have each been set to zero; it is always positive semi-definite, so a step made with it points downhill.

**Residual** — what is left of the right-hand side of a set of linear equations after a guess has been put into them. It is zero at the solution and points downhill on the bowl.

**Saddle** — a point of an energy that is lowest along some directions and highest along others; at a saddle the forces can balance without the balance being stable.

**Separator** — a set of nodes, such as a plane of a lattice, whose removal splits a mesh into parts that share no brick.

**Shift** — a stiffness $\sigma$, in newtons per metre, added to every free coordinate of a stiffness matrix to make it positive definite.

**Sparse matrix** — a matrix in which almost every entry is zero.

**Stable balance** — a shape at which the forces balance and the stiffness matrix is positive definite, so that every small push stores energy.

**Steepest descent** — an iterative method for linear equations that moves from each guess along the residual to the lowest point of the bowl on that line.

**Symmetric matrix** — a matrix whose entry in row *i*, column *j* equals its entry in row *j*, column *i*.

**Test equation** — the equation dy/dt = −λy, in which a quantity shrinks at a rate λ times its own size; the simplest equation with one rate in it.

**Tolerance** — the error a stepping rule is allowed in one step, given for each state as an absolute amount plus a fraction of the state's size.

**Trapezoidal rule** — advancing over an interval at the average of the slopes at its two ends.

**TR-BDF2** — the simulator's implicit stepping rule: a trapezoidal stage part of the way through the step and then a stage to its end, both solved with one matrix. It is second order, never makes a decaying quantity grow, and removes infinitely fast parts completely.

**Trust region** — a limit on the length of a Newton step within which the fitted quadratic is trusted; the best step inside it follows downward curvature to its edge.

**Validation** — determining how far a model's equations are an accurate picture of the real world, for the use the model is meant for.

**Velocity Verlet** — the stepping rule that changes the velocity by half a step's worth, moves the position for a whole step with that velocity, and then changes the velocity by the other half with the acceleration at the new position. It is also called Störmer–Verlet or leapfrog, and it is of second order.

**Verification** — determining that a program represents its equations, and their solution, accurately.
