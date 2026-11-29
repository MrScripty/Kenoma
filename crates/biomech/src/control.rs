//! Choosing muscle activations that produce wanted joint forces.
//!
//! More muscles cross a joint than it has degrees of freedom, so many
//! activation patterns give the same joint forces. The standard way to pick
//! one is static optimisation: among all patterns that produce the wanted
//! joint forces, take the one with the least total squared activation
//! (Crowninshield & Brand 1981, *J. Biomech.* 14:793–801; Anderson & Pandy
//! 2001, *J. Biomech.* 34:153–161). Activations are confined to 0–1, so a
//! request beyond the muscles' strength is met as closely as possible.
//!
//! # What changed when load sharing was solved on the joint equations
//!
//! [`share_load`] used to run the method of multipliers with every round
//! minimised by cyclic coordinate descent over the muscles
//! ([`box_constrained_quadratic`]); that routine is kept unchanged for the
//! tests in `control/reference.rs`, and `control/equivalence.rs` compares
//! the two. It took milliseconds for the whole arm; the present routine
//! takes tens of microseconds and returns the same answers to rounding,
//! with one difference, accepted on purpose:
//!
//! - **A request within the muscles' strength but near its edge is now met
//!   exactly.** There the multipliers of the answer are large, and the old
//!   rounds crept towards them and stopped short. On 1500 random requests
//!   that can be met, the old routine stopped within 1e-9 (in units of each
//!   joint's strongest muscle) of 110 and left up to 4.8e-2 of a joint's
//!   strength unmet on 166 more, some of them reported as converged; the
//!   present routine meets every one to 1e-12. Meeting a request that can
//!   be met is what [`share_load`] promises. No call made by the arm's
//!   tests and laboratories is of this kind: none of their answers differs
//!   from the old routine's by more than 5e-12 in any activation.
//!
//! The direct step does not meet every such request. Of 15,000 random
//! requests that can be met it met 14,997, and of 1500 exactly at the edge
//! 1482. The others, at or within a hair of the edge, are where its system
//! is nearly singular or its multipliers so large (1e3 to 1e4) that the
//! solution misses the request by rounding (1.5e-12 against the 1e-12
//! asked) or the line search can find no fall; they go to the rounds. The
//! old rule stopped or ran out of rounds on all 21 short of the request;
//! they are now finished like a request beyond strength (below), and all
//! meet the condition for the least shortfall to [`LEAST`].
//!
//! A request beyond the muscles' strength goes through the old rounds. Where
//! the old rule for stopping them stops at the least shortfall, the answer
//! is the old one. The old rule could also stop early, before the shortfall
//! was the least the limits allow, and report the result as converged; it
//! now goes on to the least shortfall (see `method_of_multipliers`), so
//! those answers changed: on 15,000 random requests beyond strength, 458
//! had stopped early, by up to 2.7e-2 in the scaled units below, and 74 had
//! run out of rounds. With numbers that are not finite the result is now no
//! activation with `converged` false, where the old routine returned
//! activations that were not numbers.

use nalgebra::{DMatrix, DVector};

/// Minimises `½ xᵀQx − cᵀx` subject to `lower ≤ x ≤ upper`, for a symmetric
/// positive-definite `Q`, by cyclic coordinate descent from `start`: each
/// sweep sets one coordinate at a time to its best value given the others,
/// clipped to its bounds. Returns the minimiser and whether it converged.
pub fn box_constrained_quadratic(
    q: &DMatrix<f64>,
    c: &DVector<f64>,
    (lower, upper): (f64, f64),
    start: &DVector<f64>,
    tolerance: f64,
    max_sweeps: usize,
) -> (DVector<f64>, bool) {
    let n = c.len();
    let mut x = start.map(|value| value.clamp(lower, upper));
    for _ in 0..max_sweeps {
        let mut largest_change: f64 = 0.0;
        for i in 0..n {
            // Gradient component with x_i's own term removed.
            let rest: f64 = (0..n).filter(|&j| j != i).map(|j| q[(i, j)] * x[j]).sum();
            let best = ((c[i] - rest) / q[(i, i)]).clamp(lower, upper);
            largest_change = largest_change.max((best - x[i]).abs());
            x[i] = best;
        }
        if largest_change <= tolerance {
            return (x, true);
        }
    }
    (x, false)
}

/// Result of [`share_load`].
#[derive(Clone, Debug)]
pub struct LoadSharing {
    /// One activation per muscle, each between 0 and 1.
    pub activations: DVector<f64>,
    /// Wanted joint forces minus what the chosen activations deliver. Zero
    /// when the request is within the muscles' strength.
    pub shortfall: DVector<f64>,
    pub converged: bool,
}

/// Weight of the mismatch in the method of multipliers.
const PENALTY: f64 = 10.0;
/// What the weight is multiplied by each time the mismatch stops shrinking
/// before the shortfall is the least, and the largest it is raised to.
const PENALTY_GROWTH: f64 = 10.0;
const LARGEST_PENALTY: f64 = 1e8;
/// Rounds of the method of multipliers the old routine allowed.
const OUTER_ITERATIONS: usize = 2000;
/// Rounds allowed beyond those, while the shortfall is not the least, and
/// how often in them the shortfall is checked and the weight raised.
const MORE_ROUNDS: usize = 2000;
const CHECK_EVERY: usize = 100;
/// A joint whose strongest muscle has less than this fraction of the
/// strongest capacity anywhere is scaled like the strongest joint.
const POWERLESS: f64 = 1e-9;
/// The request counts as met when the mismatch of the scaled joint forces
/// (the root of the sum of their squares) is no larger than this.
const MET: f64 = 1e-12;
/// The mismatch counts as having stopped shrinking when one round of the
/// method of multipliers changes its size by no more than this.
const STALLED: f64 = 1e-13;
/// A guess of which muscles are at a limit counts as right when solving for
/// it puts no activation further than this on the wrong side of a limit.
/// It is far above rounding, and small enough that a guess accepted with
/// it still meets the request to within [`MET`].
const TIE: f64 = 1e-13;
/// Corrections of the guess allowed in one solve. Ten are seldom needed.
const CORRECTIONS: usize = 100;
/// A combination of joint forces counts as beyond the muscles in between
/// when the system for the guess, or one of its pivots, is smaller than
/// this fraction of what the muscles in between give the joints singly.
const DEPENDENT: f64 = 1e-10;
/// Iterations allowed in finding the eigenvalues of a singular system; a
/// few per joint are needed.
const EIGEN_ITERATIONS: usize = 1000;
/// Halvings in the search along a correction that overshoots: enough to
/// place the lowest point to rounding.
const HALVINGS: usize = 52;
/// The shortfall counts as the least the limits allow when no muscle free
/// to change can lower half the squared mismatch (in the scaled units of
/// [`scaled_by_joint_strength`]) at a rate above this per unit of its
/// activation. Far above rounding (about 1e-13 for the whole arm), and
/// small enough to bound what is left (see `method_of_multipliers`).
const LEAST: f64 = 1e-11;
/// Two slopes of half the squared mismatch, one this many times the other,
/// are taken as a possible boundary between the muscles the least
/// shortfall holds at a limit and those it leaves free; see
/// `least_shortfall`.
const GAP: f64 = 4.0;

/// Activations of least total squared effort whose joint forces match `wanted`.
///
/// `capacity` has one row per joint coordinate and one column per muscle:
/// the joint force that muscle gives at full activation (moment arm times
/// its active force at the current length and speed). `passive` is the joint
/// force the muscles give at zero activation.
///
/// A request beyond the muscles' strength leaves a `shortfall`. With several
/// joints, each joint's shortfall is counted as a fraction of the strongest
/// muscle's capacity at that joint, and the sum of the squares of those
/// fractions is what is made least.
///
/// # Method
///
/// There are few joints and many muscles, so the problem is solved on the
/// joint equations. Write `M` for the capacities, `b` for the joint forces
/// needed of the active fibres and `λ` for one multiplier per joint. For any
/// `λ`, the activations `clip(Mᵀλ)`, each muscle's column of `M` times `λ`
/// clipped to 0–1, have less effort than any other activations within the
/// limits that deliver the same joint forces. The answer is therefore
/// `clip(Mᵀλ)` for the `λ` that makes those activations deliver `b`.
///
/// 1. **Directly.** For a guess of which muscles are at 0, which at 1 and
///    which in between, `λ` solves a symmetric system with one row per
///    joint: `(Σ mᵢmᵢᵀ over the muscles in between) λ = b − Σ mᵢ over the
///    muscles at 1`, with `mᵢ` the column of muscle i. The guess is
///    corrected from where `Mᵀλ` falls and the system solved again, until
///    the guess is confirmed. This is the primal–dual active set strategy,
///    which is Newton's method on the clipped equations (Hintermüller, Ito &
///    Kunisch 2002, *SIAM J. Optim.* 13:865–888, sections 2 and 3). Their
///    proofs of convergence are for a problem with limits on one side and a
///    matrix of a special kind. So here a correction that overshoots is cut
///    back to the lowest point, along it, of the convex function whose slope
///    the clipped equations are: every correction then lowers that function
///    and none can be repeated. Cutting a Newton step back is the line
///    search of Boyd & Vandenberghe 2004, *Convex Optimization*, section
///    9.5.2. When the muscles in between cannot produce every combination
///    of joint forces, the system is singular. It is then solved for the
///    combinations they can produce, and if something is needed of the
///    others, `λ` is moved in that direction to where the function is
///    lowest, which is where a muscle at a limit comes off it. If the
///    function falls for ever, the request is beyond the muscles' strength
///    and this step fails. A confirmed guess gives the exact answer, to
///    rounding.
/// 2. **By the method of multipliers** when step 1 fails (Nocedal & Wright,
///    *Numerical Optimization*, 2nd ed., chapter 17): a moderate penalty on
///    the mismatch is minimised repeatedly while a multiplier accumulates
///    the remaining mismatch. Each minimisation is solved exactly, on the
///    joint equations as in step 1; the penalty adds the identity to the
///    system, which keeps it solvable. Every round's activations are
///    `clip(Mᵀλ)` for that round's `λ`, so they are the least effort for
///    what they deliver, and the rounds bring what they deliver towards the
///    nearest to `b` that the limits allow. When the mismatch has stopped
///    shrinking, the answer is checked against the condition for the least
///    shortfall; if it fails, the least shortfall is found exactly from the
///    mismatch reached (see `method_of_multipliers`). `converged` is true
///    only when the request is met or that condition holds.
pub fn share_load(
    capacity: &DMatrix<f64>,
    passive: &DVector<f64>,
    wanted: &DVector<f64>,
) -> LoadSharing {
    let (matrix, needed) = scaled_by_joint_strength(capacity, wanted - passive);
    let (found, converged) = match least_effort(&matrix, &needed) {
        Some(found) => (found, true),
        None => method_of_multipliers(&matrix, &needed),
    };
    let shortfall = (wanted - passive) - capacity * &found.activations;
    LoadSharing {
        activations: found.activations,
        shortfall,
        converged,
    }
}

/// The capacities and the joint forces needed of the active fibres, with
/// each joint's row divided by the strongest capacity at that joint.
///
/// The answer to a request within the muscles' strength does not depend on
/// the scales; the shortfall of one beyond it is the least in these scaled
/// units. The scales also set how fast the method of multipliers settles:
/// under one scale for all joints, a joint with weak muscles (forearm
/// rotation beside the shoulder) settles thousands of times more slowly
/// than one with strong muscles.
fn scaled_by_joint_strength(
    capacity: &DMatrix<f64>,
    mut needed: DVector<f64>,
) -> (DMatrix<f64>, DVector<f64>) {
    let overall = capacity.amax().max(f64::MIN_POSITIVE);
    let mut matrix = capacity.clone();
    for (joint, mut row) in matrix.row_iter_mut().enumerate() {
        let own = row.amax();
        let scale = if own > POWERLESS * overall {
            own
        } else {
            overall
        };
        row /= scale;
        if let Some(value) = needed.get_mut(joint) {
            *value /= scale;
        }
    }
    (matrix, needed)
}

/// Where a muscle's activation lies in a guess at the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// At 0.
    Off,
    /// Strictly between 0 and 1.
    Between,
    /// At 1.
    Full,
}

impl Side {
    /// The side the multipliers put a muscle on, where `pull` is the
    /// muscle's activation before clipping, `mᵢ·λ`.
    fn of(pull: f64) -> Self {
        if pull <= 0.0 {
            Self::Off
        } else if pull >= 1.0 {
            Self::Full
        } else {
            Self::Between
        }
    }
}

/// Multipliers of the joint equations with the activations they give.
#[derive(Clone, Debug)]
struct Shared {
    /// One multiplier per joint.
    multipliers: DVector<f64>,
    /// `clip(Mᵀλ)`: one activation per muscle.
    activations: DVector<f64>,
}

/// Multipliers with every muscle's activation before clipping, `Mᵀλ`.
type Reached = (DVector<f64>, DVector<f64>);

/// What solving the clipped equations for a guess of the sides calls for.
enum Correction {
    /// Going to these multipliers, which solve them if the guess is right.
    To(DVector<f64>),
    /// Going along this direction of unit length: the muscles in between
    /// cannot produce what is needed along it, so while the guess holds the
    /// function of the equations falls steadily that way.
    Along(DVector<f64>),
}

/// The clipped equations `weight · M clip(Mᵀλ) + ridge · λ = target` for the
/// multipliers `λ`.
///
/// With weight 1 and no ridge these are the joint equations themselves,
/// `M clip(Mᵀλ) = b`. With the penalty as weight and a ridge of 1 they are
/// the condition for the minimum of one round of the method of multipliers.
/// Their left side minus their right is the slope in `λ` of the convex
/// function `weight · Σ h(mᵢ·λ) + ½ ridge |λ|² − target·λ`, where `h(t)` is
/// 0 below 0, `t²/2` up to 1 and `t − ½` beyond. Solving them is finding
/// where that function is lowest.
struct ClippedEquations<'a> {
    matrix: &'a DMatrix<f64>,
    weight: f64,
    ridge: f64,
    target: &'a DVector<f64>,
}

impl ClippedEquations<'_> {
    /// The correction that the guess `sides` calls for, from the multipliers
    /// `held` if any have been reached.
    ///
    /// If the guess is right about every muscle, the equations read
    /// `(weight · Σ mᵢmᵢᵀ over the muscles in between + ridge · I) λ =
    /// target − weight · Σ mᵢ over the muscles at 1`.
    ///
    /// With a ridge of 1 the matrix is `ρ NᵀN + I`, where the rows of `N`
    /// are the columns of the muscles in between. Whatever those columns
    /// are, it is symmetric with a diagonal of at least one and no
    /// eigenvalue below one (`Kenoma.Control.loadSharing_matrix`), so it
    /// can always be factorised. Without a ridge the matrix is singular
    /// when the muscles in between cannot produce every combination of
    /// joint forces. The system is then solved for the combinations they
    /// can produce, with `λ` left as held along the others; unless
    /// something is needed along the others, in which case that is the
    /// direction to go.
    ///
    /// Returns `None` only for numbers that are not finite.
    fn correction_for(&self, sides: &[Side], held: Option<&DVector<f64>>) -> Option<Correction> {
        let joints = self.matrix.nrows();
        let mut system = DMatrix::identity(joints, joints) * self.ridge;
        let mut right = self.target.clone();
        for (column, side) in self.matrix.column_iter().zip(sides) {
            match side {
                Side::Off => {}
                Side::Between => system.ger(self.weight, &column, &column, 1.0),
                Side::Full => right.axpy(-self.weight, &column, 1.0),
            }
        }
        // The factorisation's squared pivots are what is left of the
        // diagonal once the joints before are accounted for: one that is
        // nearly nothing marks a combination the muscles cannot produce.
        let diagonal = system.diagonal();
        if let Some(factor) = system.clone().cholesky() {
            let pivots = factor.l_dirty().diagonal();
            if pivots
                .iter()
                .zip(diagonal.iter())
                .all(|(pivot, whole)| pivot * pivot > DEPENDENT * whole)
            {
                return Some(Correction::To(factor.solve(&right)));
            }
        }
        if !system
            .iter()
            .chain(right.iter())
            .all(|value| value.is_finite())
        {
            return None;
        }
        let parts = system.try_symmetric_eigen(f64::EPSILON, EIGEN_ITERATIONS)?;
        let largest = parts.eigenvalues.amax();
        let mut solved = DVector::zeros(joints);
        let mut unmet = DVector::zeros(joints);
        for (&value, vector) in parts
            .eigenvalues
            .iter()
            .zip(parts.eigenvectors.column_iter())
        {
            if value > DEPENDENT * largest {
                solved.axpy(vector.dot(&right) / value, &vector, 1.0);
            } else {
                unmet.axpy(vector.dot(&right), &vector, 1.0);
                if let Some(held) = held {
                    solved.axpy(vector.dot(held), &vector, 1.0);
                }
            }
        }
        let size = unmet.norm();
        Some(if size > MET {
            Correction::Along(unmet / size)
        } else {
            Correction::To(solved)
        })
    }

    /// Solves the equations, starting from the multipliers `start` or, with
    /// none, from the guess that every muscle is in between.
    ///
    /// Returns `None` when the function of the equations has no lowest
    /// point, which is when the equations have no solution; when the guess
    /// is not confirmed within [`CORRECTIONS`] corrections; and for numbers
    /// that are not finite.
    fn solve(&self, start: Option<&DVector<f64>>) -> Option<Shared> {
        let mut reached: Option<Reached> =
            start.map(|multipliers| (multipliers.clone(), self.matrix.tr_mul(multipliers)));
        let mut sides: Vec<Side> = match &reached {
            Some((_, pulls)) => pulls.iter().map(|&pull| Side::of(pull)).collect(),
            None => vec![Side::Between; self.matrix.ncols()],
        };
        for _ in 0..CORRECTIONS {
            let held = reached.as_ref().map(|(multipliers, _)| multipliers);
            let next = match self.correction_for(&sides, held)? {
                Correction::To(multipliers) => {
                    let pulls = self.matrix.tr_mul(&multipliers);
                    // How far solving for the guess puts any activation on
                    // the wrong side of a limit. A multiplier that has
                    // overflowed gives pulls that are not numbers, and
                    // `f64::max` would pass over them: the fold keeps them,
                    // so that such a guess is never confirmed.
                    let wrong = sides
                        .iter()
                        .zip(pulls.iter())
                        .map(|(side, &pull)| {
                            let clipped = pull.clamp(0.0, 1.0);
                            match side {
                                Side::Off => clipped,
                                Side::Between => (pull - clipped).abs(),
                                Side::Full => 1.0 - clipped,
                            }
                        })
                        .fold(0.0, |worst: f64, wrong| {
                            if wrong.is_nan() || wrong > worst {
                                wrong
                            } else {
                                worst
                            }
                        });
                    if wrong <= TIE {
                        return Some(Shared {
                            multipliers,
                            activations: pulls.map(|pull| pull.clamp(0.0, 1.0)),
                        });
                    }
                    match &reached {
                        None => (multipliers, pulls),
                        Some(from) => self.lowest_towards(from, (multipliers, pulls))?,
                    }
                }
                Correction::Along(direction) => {
                    let from = reached.take().unwrap_or_else(|| {
                        (
                            DVector::zeros(self.matrix.nrows()),
                            DVector::zeros(self.matrix.ncols()),
                        )
                    });
                    self.lowest_along(&from, &direction)?
                }
            };
            sides = next.1.iter().map(|&pull| Side::of(pull)).collect();
            reached = Some(next);
        }
        None
    }

    /// The point on the way from the multipliers `from` to `to` at which the
    /// convex function of the equations is lowest.
    ///
    /// `to` solves the equations for the sides `from` puts the muscles on,
    /// so the function falls on leaving `from`. It rises again before `to`
    /// only if muscles change side on the way. Returns `None` if rounding
    /// leaves no fall to follow.
    fn lowest_towards(&self, (from, from_pulls): &Reached, to: Reached) -> Option<Reached> {
        let step = &to.0 - from;
        let pull_steps = &to.1 - from_pulls;
        let (along, squared, wanted) =
            (from.dot(&step), step.norm_squared(), self.target.dot(&step));
        // Slope of the function along the way, at the fraction `s` of it.
        let slope = |s: f64| {
            let clipped: f64 = from_pulls
                .iter()
                .zip(pull_steps.iter())
                .map(|(pull, change)| (pull + s * change).clamp(0.0, 1.0) * change)
                .sum();
            self.weight * clipped + self.ridge * (along + s * squared) - wanted
        };
        if slope(1.0) <= 0.0 {
            return Some(to);
        }
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..HALVINGS {
            let middle = 0.5 * (low + high);
            if slope(middle) <= 0.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        if low == 0.0 {
            return None;
        }
        let multipliers = from + step * low;
        let pulls = self.matrix.tr_mul(&multipliers);
        Some((multipliers, pulls))
    }

    /// The point at which the convex function of the equations is lowest on
    /// the ray from the multipliers `from` along `direction`, of unit
    /// length.
    ///
    /// Along the ray the slope of the function rises in straight pieces that
    /// join where a muscle reaches a limit, so the lowest point is found by
    /// stepping from one such distance to the next until the slope is no
    /// longer negative. A slope within [`MET`] of nothing counts as nothing.
    /// Returns `None` when the function falls for ever along the ray: the
    /// equations then have no solution.
    fn lowest_along(
        &self,
        (from, from_pulls): &Reached,
        direction: &DVector<f64>,
    ) -> Option<Reached> {
        let pull_steps = self.matrix.tr_mul(direction);
        let (along, wanted) = (from.dot(direction), self.target.dot(direction));
        // Slope of the function along the ray, at the distance `s`.
        let slope = |s: f64| {
            let clipped: f64 = from_pulls
                .iter()
                .zip(pull_steps.iter())
                .map(|(pull, change)| (pull + s * change).clamp(0.0, 1.0) * change)
                .sum();
            self.weight * clipped + self.ridge * (along + s) - wanted
        };
        // The distances at which a muscle reaches 0 or 1.
        let mut limits: Vec<f64> = from_pulls
            .iter()
            .zip(pull_steps.iter())
            .flat_map(|(pull, change)| [-pull / change, (1.0 - pull) / change])
            .filter(|distance| distance.is_finite() && *distance > 0.0)
            .collect();
        limits.sort_by(f64::total_cmp);
        let (mut near, mut near_slope) = (0.0, slope(0.0));
        let mut lowest = None;
        for limit in limits {
            let limit_slope = slope(limit);
            if limit_slope >= 0.0 {
                // The slope is straight from `near` to `limit`.
                lowest = Some(near + (limit - near) * near_slope / (near_slope - limit_slope));
                break;
            }
            (near, near_slope) = (limit, limit_slope);
            if near_slope >= -MET {
                lowest = Some(near);
                break;
            }
        }
        // Past the last limit only the ridge still raises the slope.
        let distance = match lowest {
            Some(distance) => distance,
            None if self.ridge > 0.0 => near - near_slope / self.ridge,
            None => return None,
        };
        if distance.is_nan() || distance <= 0.0 {
            return None;
        }
        let multipliers = from + direction * distance;
        let pulls = self.matrix.tr_mul(&multipliers);
        Some((multipliers, pulls))
    }
}

/// The activations of least effort that deliver exactly the scaled joint
/// forces `needed` through the scaled capacities `matrix`, when they can be
/// found directly: step 1 of [`share_load`].
fn least_effort(matrix: &DMatrix<f64>, needed: &DVector<f64>) -> Option<Shared> {
    let equations = ClippedEquations {
        matrix,
        weight: 1.0,
        ridge: 0.0,
        target: needed,
    };
    let found = equations.solve(None)?;
    // A system close to singular can be solved too inaccurately for its
    // solution to be an answer. The request must be met as closely as the
    // method of multipliers would have to meet it.
    let mismatch = matrix * &found.activations - needed;
    (mismatch.norm() <= MET).then_some(found)
}

/// How far `activations` are from the least shortfall: the largest rate,
/// per unit of activation, at which a muscle free to change in that
/// direction would lower half the squared mismatch `½|Ma − b|²`. Nothing at
/// the least shortfall; not a number if the numbers are not finite.
fn least_shortfall_failure(
    matrix: &DMatrix<f64>,
    needed: &DVector<f64>,
    activations: &DVector<f64>,
) -> f64 {
    let slopes = matrix.tr_mul(&(matrix * activations - needed));
    slopes
        .iter()
        .zip(activations.iter())
        .map(|(&slope, &activation)| {
            if activation <= 0.0 {
                (-slope).max(0.0)
            } else if activation >= 1.0 {
                slope.max(0.0)
            } else {
                slope.abs()
            }
        })
        .fold(0.0, |worst: f64, failure| {
            if failure.is_nan() || failure > worst {
                failure
            } else {
                worst
            }
        })
}

/// The method of multipliers on the scaled problem: step 2 of
/// [`share_load`]. Returns the answer and whether it meets the request or
/// has the least shortfall (to [`LEAST`]).
///
/// One round minimises `½|a|² + μ·(Ma − b) + ½ρ|Ma − b|²` over activations
/// within the limits, for the multiplier `μ` accumulated so far. Its
/// minimiser is `clip(Mᵀλ)` for the `λ` with `ρ M clip(Mᵀλ) + λ = ρb − μ`,
/// and that `λ` is minus the next round's multiplier. The rounds, their
/// penalty, their number and the update of the multiplier are those of the
/// routine this one replaced (`control/reference.rs`); only each round's
/// minimisation is new, solved exactly instead of by coordinate descent.
///
/// # The condition for the least shortfall
///
/// Beyond the muscles' strength the answer is the activations of least
/// effort among those that make the mismatch `r = Ma − b` least. Half its
/// squared size, `f(a) = ½|Ma − b|²`, is convex in `a`, and its slope along
/// the activation of muscle i is `gᵢ = mᵢ·r`. On a box a convex function is
/// least exactly where no change the limits allow lowers it at first: a
/// muscle below 1 must have `gᵢ ≥ 0` (raising it does not help) and a
/// muscle above 0 must have `gᵢ ≤ 0`; so `gᵢ ≥ 0` at 0, `gᵢ ≤ 0` at 1 and
/// `gᵢ = 0` in between. The least mismatch `r*` is the same for every
/// answer, since `f` is strictly convex in `Ma`.
///
/// The condition is held to [`LEAST`]: no slope breaks it by more than
/// `ε`. That bounds what is left. With `a*` an answer, convexity gives
/// `f(a) − f(a*) ≤ Σ gᵢ(aᵢ − a*ᵢ)`, and each term is at most `ε` (at 0,
/// `aᵢ − a*ᵢ ≤ 0` and `gᵢ ≥ −ε`; at 1 the mirror; in between `|gᵢ| ≤ ε`),
/// so `f(a) − f(a*) ≤ nε` for `n` muscles. And `f(a) − f(a*)` is
/// `½|r − r*|² + g*·(a − a*)`, at least `½|r − r*|²`, since by the condition
/// at `a*` the last term is not negative. So the mismatch is within
/// `√(2nε)` of the least one: 3e-5 in the scaled units for 45 muscles,
/// though in practice it is met to rounding.
///
/// # Stopping
///
/// The old rule stopped the rounds when the size of the whole mismatch,
/// `|Ma − b|`, changed by no more than [`STALLED`] from one round to the
/// next. Beyond strength that size is mostly the part of the mismatch that
/// cannot be removed, and a part that can still be removed changes it
/// little: at second order when it lies at right angles to the rest, and
/// little per round whenever the rounds settle slowly. So that rule could
/// stop while the shortfall was not yet the least (in 458 of 15,000 random
/// requests beyond strength, by up to 2.7e-2), and the rounds could also
/// run out (74 more). Now, wherever that rule would stop, and when the
/// rounds run out, the condition is checked. If it holds the round is the
/// answer, as before. If not, the answer is found exactly from the
/// mismatch reached ([`least_shortfall`]) and kept if it meets the
/// condition; otherwise the rounds go on.
fn method_of_multipliers(matrix: &DMatrix<f64>, needed: &DVector<f64>) -> (Shared, bool) {
    let mut multiplier = DVector::zeros(needed.len());
    let mut shared = Shared {
        multipliers: DVector::zeros(needed.len()),
        activations: DVector::zeros(matrix.ncols()),
    };
    let settled = |shared: &Shared, mismatch: &DVector<f64>| -> Option<Shared> {
        if !mismatch.iter().all(|value| value.is_finite()) {
            return None;
        }
        if least_shortfall_failure(matrix, needed, &shared.activations) <= LEAST {
            return Some(shared.clone());
        }
        least_shortfall(matrix, needed, mismatch)
    };
    let mut last_mismatch = f64::INFINITY;
    let mut penalty = PENALTY;
    for count in 0..OUTER_ITERATIONS + MORE_ROUNDS {
        let target = needed * penalty - &multiplier;
        let round = ClippedEquations {
            matrix,
            weight: penalty,
            ridge: 1.0,
            target: &target,
        };
        let Some(found) = round.solve(Some(&shared.multipliers)) else {
            break;
        };
        shared = found;
        let mismatch = matrix * &shared.activations - needed;
        let size = mismatch.norm();
        if size <= MET {
            return (shared, true);
        }
        // The mismatch has stopped shrinking because the muscles are
        // saturated (or the old routine's rounds are used up, after which
        // this is checked every so often): done if the shortfall is the
        // least. If not, the rounds go on with a heavier weight, which
        // makes them settle faster.
        let overdue =
            count >= OUTER_ITERATIONS && (count - OUTER_ITERATIONS).is_multiple_of(CHECK_EVERY);
        if overdue || (last_mismatch - size).abs() <= STALLED {
            if let Some(answer) = settled(&shared, &mismatch) {
                return (answer, true);
            }
            penalty = (penalty * PENALTY_GROWTH).min(LARGEST_PENALTY);
        }
        last_mismatch = size;
        multiplier += mismatch * penalty;
    }
    let mismatch = matrix * &shared.activations - needed;
    match settled(&shared, &mismatch) {
        Some(answer) => (answer, true),
        None => (shared, false),
    }
}

/// The activations of least effort among those with the least shortfall,
/// found exactly from `mismatch`, a mismatch near the least one, or `None`
/// if what is found does not meet the condition for the least shortfall.
///
/// Write `g*` for the slopes `Mᵀr*` at the least mismatch `r*`. A muscle
/// with `g*ᵢ < 0` is at 1 in every answer and one with `g*ᵢ > 0` at 0 (the
/// condition of `method_of_multipliers`). The others, with `g*ᵢ = 0`, are
/// free: their columns are at right angles to `r*`. So with `c` the joint
/// forces `b` less what the muscles at 1 give, the free muscles must
/// deliver the part of `c` they can produce, its projection on the span of
/// their columns, and `r*` is minus the rest. That part is within the free
/// muscles' strength, and step 1 finds the least effort that delivers it.
///
/// The slopes `g*` are not known before `r*` is. They are estimated by the
/// slopes `g` at `mismatch`: near the least mismatch the free muscles'
/// slopes are small and the others' are not, so the free muscles are
/// those below a gap in the sizes of the slopes. Every gap where one size
/// is [`GAP`] times the next smaller is tried, the widest first, and then
/// the whole lot as free; a wrong guess fails the condition and the next is
/// tried. The multipliers returned are those of the free muscles: their
/// activations are `clip` of their pulls, the others are at their limits.
fn least_shortfall(
    matrix: &DMatrix<f64>,
    needed: &DVector<f64>,
    mismatch: &DVector<f64>,
) -> Option<Shared> {
    let slopes = matrix.tr_mul(mismatch);
    let mut sizes: Vec<f64> = slopes.iter().map(|slope| slope.abs()).collect();
    sizes.sort_by(f64::total_cmp);
    // (how wide the gap is, a slope inside it), the widest first; a gap
    // above a slope of nothing is the widest of all.
    let mut gaps: Vec<(f64, f64)> = sizes
        .windows(2)
        .filter_map(|pair| match *pair {
            [below, above] if above > GAP * below => {
                let inside = if below > 0.0 {
                    (above * below).sqrt()
                } else {
                    0.5 * above
                };
                Some((above / below, inside))
            }
            _ => None,
        })
        .collect();
    gaps.sort_by(|a, b| b.0.total_cmp(&a.0));
    let everything_free = 2.0 * sizes.last().copied().unwrap_or(0.0);
    gaps.into_iter()
        .map(|(_, threshold)| threshold)
        .chain(std::iter::once(everything_free))
        .find_map(|free_slope| {
            let sides: Vec<Side> = slopes
                .iter()
                .map(|&slope| {
                    if slope > free_slope {
                        Side::Off
                    } else if slope < -free_slope {
                        Side::Full
                    } else {
                        Side::Between
                    }
                })
                .collect();
            let found = least_effort_of_the_free(matrix, needed, &sides)?;
            (least_shortfall_failure(matrix, needed, &found.activations) <= LEAST).then_some(found)
        })
}

/// The activations with the muscles marked `Off` at 0, those marked `Full`
/// at 1, and the rest (marked `Between`) of least effort delivering the
/// part of what is still needed that they can produce.
fn least_effort_of_the_free(
    matrix: &DMatrix<f64>,
    needed: &DVector<f64>,
    sides: &[Side],
) -> Option<Shared> {
    let joints = matrix.nrows();
    let mut rest = needed.clone();
    let mut free = Vec::new();
    for (muscle, (column, side)) in matrix.column_iter().zip(sides).enumerate() {
        match side {
            Side::Off => {}
            Side::Full => rest -= column,
            Side::Between => free.push(muscle),
        }
    }
    let free_matrix = matrix.select_columns(&free);
    // The projection of `rest` on the span of the free muscles' columns,
    // from the eigenvectors of `NNᵀ` that are not nearly nothing.
    let parts = (&free_matrix * free_matrix.transpose())
        .try_symmetric_eigen(f64::EPSILON, EIGEN_ITERATIONS)?;
    let largest = parts.eigenvalues.amax();
    let mut reachable = DVector::zeros(joints);
    for (&value, vector) in parts
        .eigenvalues
        .iter()
        .zip(parts.eigenvectors.column_iter())
    {
        if value > DEPENDENT * largest {
            reachable.axpy(vector.dot(&rest), &vector, 1.0);
        }
    }
    let found = least_effort(&free_matrix, &reachable)?;
    let mut activations = DVector::zeros(matrix.ncols());
    for (muscle, side) in sides.iter().enumerate() {
        if *side == Side::Full {
            activations[muscle] = 1.0;
        }
    }
    for (&muscle, &activation) in free.iter().zip(found.activations.iter()) {
        activations[muscle] = activation;
    }
    Some(Shared {
        multipliers: found.multipliers,
        activations,
    })
}

#[cfg(test)]
mod equivalence;
#[cfg(test)]
mod reference;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interior_minimum_solves_the_linear_system() {
        let q = DMatrix::from_row_slice(2, 2, &[4.0, 1.0, 1.0, 3.0]);
        let c = DVector::from_vec(vec![1.0, 2.0]);
        let (x, converged) =
            box_constrained_quadratic(&q, &c, (-10.0, 10.0), &DVector::zeros(2), 1e-14, 1000);
        assert!(converged);
        assert!((&q * &x - &c).norm() < 1e-12);
    }

    #[test]
    fn bounds_hold_and_the_gradient_points_outward_at_active_bounds() {
        // Unconstrained minimum is at (2, −1); the box [0, 1]² clips both.
        let q = DMatrix::from_row_slice(2, 2, &[2.0, 0.0, 0.0, 2.0]);
        let c = DVector::from_vec(vec![4.0, -2.0]);
        let (x, converged) =
            box_constrained_quadratic(&q, &c, (0.0, 1.0), &DVector::zeros(2), 1e-14, 1000);
        assert!(converged);
        assert_eq!((x[0], x[1]), (1.0, 0.0));
        let gradient = &q * &x - &c;
        assert!(gradient[0] < 0.0 && gradient[1] > 0.0); // would leave the box if allowed
    }

    #[test]
    fn two_muscles_share_a_torque_in_proportion_to_their_capacity() {
        // Minimising a₁² + a₂² with k₁a₁ + k₂a₂ = τ gives aᵢ = τ kᵢ/(k₁² + k₂²).
        let capacity = DMatrix::from_row_slice(1, 2, &[30.0, 10.0]);
        let result = share_load(
            &capacity,
            &DVector::zeros(1),
            &DVector::from_element(1, 8.0),
        );
        assert!(result.converged);
        let denominator = 30.0 * 30.0 + 10.0 * 10.0;
        assert!((result.activations[0] - 8.0 * 30.0 / denominator).abs() < 1e-9);
        assert!((result.activations[1] - 8.0 * 10.0 / denominator).abs() < 1e-9);
        assert!(result.shortfall.norm() < 1e-9);
    }

    #[test]
    fn opposing_muscles_are_left_off_and_passive_force_is_credited() {
        // A flexor (+20 N·m) and an extensor (−15 N·m); 6 N·m of flexion is
        // wanted and the passive tissues already give 1 N·m.
        let capacity = DMatrix::from_row_slice(1, 2, &[20.0, -15.0]);
        let result = share_load(
            &capacity,
            &DVector::from_element(1, 1.0),
            &DVector::from_element(1, 6.0),
        );
        assert!((result.activations[0] - 0.25).abs() < 1e-9);
        assert!(result.activations[1].abs() < 1e-9);
    }

    #[test]
    fn a_request_beyond_strength_saturates_and_reports_the_shortfall() {
        let capacity = DMatrix::from_row_slice(1, 2, &[20.0, 10.0]);
        let result = share_load(
            &capacity,
            &DVector::zeros(1),
            &DVector::from_element(1, 50.0),
        );
        assert!((result.activations[0] - 1.0).abs() < 1e-12);
        assert!((result.activations[1] - 1.0).abs() < 1e-12);
        assert!((result.shortfall[0] - 20.0).abs() < 1e-9);
    }

    #[test]
    fn a_weak_joint_beside_a_strong_one_is_met() {
        // Two joints whose muscles differ a hundredfold in capacity, as a
        // shoulder and a forearm do. No activation reaches a limit, so the
        // answer is the closed form a = Cᵀ(CCᵀ)⁻¹τ.
        let capacity = DMatrix::from_row_slice(2, 4, &[40.0, 30.0, 35.0, 0.0, 0.3, 0.2, 0.1, 0.4]);
        let wanted = DVector::from_vec(vec![12.0, 0.15]);
        let result = share_load(&capacity, &DVector::zeros(2), &wanted);
        assert!(result.converged);
        assert!(result.shortfall.amax() < 1e-10);
        let gram = &capacity * capacity.transpose();
        let determinant = gram[(0, 0)] * gram[(1, 1)] - gram[(0, 1)] * gram[(1, 0)];
        let multiplier = DVector::from_vec(vec![
            (gram[(1, 1)] * wanted[0] - gram[(0, 1)] * wanted[1]) / determinant,
            (gram[(0, 0)] * wanted[1] - gram[(1, 0)] * wanted[0]) / determinant,
        ]);
        let closed_form = capacity.transpose() * multiplier;
        assert!(closed_form.iter().all(|a| *a > 0.0 && *a < 1.0));
        assert!((&result.activations - &closed_form).amax() < 1e-9);
    }

    #[test]
    fn joints_that_cannot_both_be_met_miss_by_equal_fractions_of_their_strength() {
        // One muscle crosses two joints, with 20 N·m of capacity at the first
        // and 1 N·m at the second. The first joint wants half its activation
        // and the second all of it. Counting each miss as a fraction of the
        // joint's strongest capacity, (a − ½)² + (a − 1)² is least at a = ¾.
        // (Counted in N·m it would be least at a = 201/401, and the second
        // joint would get half of what it wants.)
        let capacity = DMatrix::from_row_slice(2, 1, &[20.0, 1.0]);
        let wanted = DVector::from_vec(vec![10.0, 1.0]);
        let result = share_load(&capacity, &DVector::zeros(2), &wanted);
        assert!(result.converged);
        assert!((result.activations[0] - 0.75).abs() < 1e-6);
        assert!((result.shortfall[0] + 5.0).abs() < 1e-4);
        assert!((result.shortfall[1] - 0.25).abs() < 1e-5);
    }

    #[test]
    fn a_joint_no_muscle_acts_on_keeps_its_whole_request_as_shortfall() {
        let capacity = DMatrix::from_row_slice(2, 2, &[20.0, 10.0, 0.0, 0.0]);
        let wanted = DVector::from_vec(vec![8.0, 3.0]);
        let result = share_load(&capacity, &DVector::zeros(2), &wanted);
        assert!(result.converged);
        // The second joint's 3 N·m never shrinks, and beside it the first
        // joint's remainder changes the size of the whole mismatch only at
        // second order, so the rounds stop with the first joint met to
        // about 1e-7 N·m. That is not the least shortfall, and the answer
        // is finished exactly: the first joint is met to rounding.
        assert!((result.activations[0] - 8.0 * 20.0 / 500.0).abs() < 1e-12);
        assert!((result.activations[1] - 8.0 * 10.0 / 500.0).abs() < 1e-12);
        assert!(result.shortfall[0].abs() < 1e-12);
        assert!((result.shortfall[1] - 3.0).abs() < 1e-12);
    }

    #[test]
    fn a_request_beyond_strength_gets_the_least_shortfall() {
        // Two joints and three muscles. The request at the first joint is
        // beyond what the muscles can give it, and the muscle that helps it
        // most also pulls the second joint, which wants nothing. In units of
        // each joint's strongest muscle the columns are (1, 0.8), (0.6, 0)
        // and (0, 1) and the request (3, 0). With the second and third
        // muscles at 1 and 0, the mismatch (a + 0.6 − 3, 0.8a) is least at
        // a = 2.4/1.64, beyond 1, so the first muscle is at 1 too. Then the
        // slopes Mᵀr, with r = (−1.4, 0.8), are −0.76, −0.84 and 0.8: none
        // of the three can change in a direction that shrinks the mismatch.
        let capacity = DMatrix::from_row_slice(2, 3, &[10.0, 6.0, 0.0, 4.0, 0.0, 5.0]);
        let wanted = DVector::from_vec(vec![30.0, 0.0]);
        let result = share_load(&capacity, &DVector::zeros(2), &wanted);
        assert!(result.converged);
        assert_eq!(result.activations.as_slice(), &[1.0, 1.0, 0.0]);
        let (matrix, needed) = scaled_by_joint_strength(&capacity, wanted);
        assert!(least_shortfall_failure(&matrix, &needed, &result.activations) <= LEAST);
        assert!((result.shortfall[0] - 14.0).abs() < 1e-12);
        assert!((result.shortfall[1] + 4.0).abs() < 1e-12);
    }
}
