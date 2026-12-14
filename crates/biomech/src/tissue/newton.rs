//! The search for the shape that minimises a system's total potential.
//!
//! The total potential is `Π(x) = E(x) − Σ load·x`, with `E` the energy of a
//! [`System`]. At each iteration the energy is replaced by its quadratic
//! approximation and a step is computed from it; a backtracking line search
//! then shortens the step until the potential decreases and no element
//! turns inside out (Nocedal & Wright, *Numerical Optimization*, 2nd ed.,
//! chapters 3 and 7).
//!
//! The step uses the exact second derivative when that is positive definite
//! on the free coordinates, which gives Newton's method its quadratic
//! convergence near the answer. Away from the answer it may not be; then the
//! step uses the positive stiffness ([`Curvature::Positive`]), which always
//! gives a downhill direction. Native builds solve by sparse Cholesky
//! factorisation, which also decides whether the matrix is positive
//! definite; the browser build has no direct solver and uses conjugate
//! gradients, truncated where they meet negative curvature.
//!
//! Close to the answer the decrease in potential that a step promises falls
//! below the rounding error of the potential itself, which is a sum of many
//! element energies of both signs. The potential can then no longer tell a
//! good step from a bad one, and a search that relies on it stalls with a
//! small unbalanced force left over (a few tenths of a micronewton in the
//! tests). Such a step is judged instead by the slope of the potential along
//! it, which is computed from the forces and keeps its relative accuracy: it
//! is accepted when the size of the slope has at least halved.

use nalgebra::Vector3;

use super::counters::{self, Counter, Probe, ProbeKind, StepRecord};
use super::economy::{self, EconomyOptions};
use super::fallback::{self, FallbackOptions, TrustRadius};
use super::indefinite::{self, FailureRecord};
use super::multigrid::forcing::Forcing;
use super::multigrid::step as multigrid_step;
use super::near_balance::{self, NearBalanceOptions, SearchEnd, SearchObserver, StepKind};
use super::semismooth::{self, Semismooth};
use super::solid::{Curvature, NewtonOptions, NewtonReport, SolidError};
use super::sparse::{conjugate_gradient, BlockMatrix, Held};
use super::system::{EigenFilter, Evaluation, KeptStiffness, System};

/// Diagonal added to the positive stiffness, as a fraction of its largest
/// diagonal entry: keeps the factorisation defined when the removal of
/// negative curvature leaves zero eigenvalues.
const POSITIVE_SHIFT: f64 = 1e-9;

/// Halvings of the step the line search tries before giving up.
pub(super) const MAX_HALVINGS: usize = 40;

/// Fraction of the decrease predicted by the slope that a step must achieve
/// to be accepted (the Armijo condition).
pub(super) const SUFFICIENT_DECREASE: f64 = 1e-4;

/// Rounding error allowed for in the potential, as a fraction of its size:
/// a few thousand units in the last place, for a sum over thousands of
/// element energies that largely cancel.
pub(super) const POTENTIAL_RESOLUTION: f64 = 1e-12;

/// When the potential cannot resolve a step, the step is accepted if the
/// slope along it is at most this fraction of the slope at the start. A full
/// Newton step near the answer takes the slope to almost nothing.
const SLOPE_REDUCTION: f64 = 0.5;

/// Factor by which a shift ([`Shift`]) is raised after the shifted
/// stiffness fails to factorise, and lowered after a full step
/// ([`Shift::adapt`]).
const SHIFT_GROWTH: f64 = 4.0;

/// Shifts tried in one iteration before the positive stiffness is used: up
/// to `SHIFT_GROWTH⁷`, about 16,000 times the first.
const SHIFT_TRIES: usize = 8;

/// An adapted shift ([`Shift::adapt`]) lowered below this fraction of the
/// first shift is dropped, and the exact stiffness is tried again.
const SHIFT_DROP: f64 = 1.0 / 16.0;

/// A step with a kept factor ([`PathOptions::reuse`]) is followed by
/// another only if it brought the largest unbalanced force down to at most
/// this fraction of what it was.
const REUSE_CONTRACTION: f64 = 0.5;

/// Density that turns a node's lumped volume into the mass of the
/// inertia-like shift ([`ShiftMetric::LumpedMass`]) and of the curvature
/// probes ([`PathOptions::diagnose`]): skeletal muscle, 1,060 kg/m³
/// (`mendez-keys-1960`, as quoted in round R12c). It sets the size of a
/// regulariser of the search's steps only; the tissue has no mass.
pub const REGULARISER_DENSITY: f64 = 1060.0;

/// Time over which the curvature probes take the lumped mass
/// ([`PathOptions::diagnose`]): the curl's step, 5 ms.
pub const DIAGNOSE_TIME: f64 = 0.005;

/// Shifts the curvature probes try ([`PathOptions::diagnose`]), in N/m:
/// from the first, by factors of ten up to the last, then halved and
/// doubled to within a factor of about 1.2.
const PROBE_SHIFTS: (f64, f64) = (1e-3, 1e8);

/// The direct solver of one search, which analyses a matrix pattern once
/// and reuses the analysis for as long as the pattern stays the same.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct Direct {
    solver: Option<super::direct::DirectSolver>,
    /// The last factor a step was solved with, when asked to keep it
    /// ([`PathOptions::predictor`], [`PathOptions::reuse`]).
    last: Option<super::direct::Factor>,
    keep_last: bool,
    /// The order of elimination asked for, and the nodes' positions it is
    /// made from ([`PathOptions::nested_dissection`]).
    ordering: super::direct::Ordering,
    positions: Vec<Vector3<f64>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Direct {
    /// The step that solves `K d = b`, when `K` is positive definite on the
    /// free coordinates.
    fn step(
        &mut self,
        matrix: &BlockMatrix,
        rhs: &[Vector3<f64>],
        held: &[Held],
    ) -> Option<Vec<Vector3<f64>>> {
        self.analyse(matrix, held);
        if !self.keep_last {
            return self.solver.as_ref()?.solve(matrix, rhs);
        }
        let factor = self.solver.as_ref()?.factorise(matrix)?;
        let step = factor.solve(rhs);
        if step.is_some() {
            self.last = Some(factor);
        }
        step
    }

    /// Analyses the pattern of `matrix` unless the analysis kept holds for
    /// it.
    fn analyse(&mut self, matrix: &BlockMatrix, held: &[Held]) {
        let reusable = self.solver.as_ref().is_some_and(|solver| {
            solver.matches(matrix, held) && solver.ordering() == self.ordering
        });
        if !reusable {
            // The analysis just replaced lends its order of elimination to
            // the new one on the GPU back end; the CPU's does not read it
            // ([`super::direct::DirectSolver::analyse_after`]).
            let previous = self.solver.take();
            self.solver = match self.ordering {
                super::direct::Ordering::MinimumDegree => {
                    super::direct::DirectSolver::analyse_after(
                        matrix,
                        held,
                        super::direct::Ordering::MinimumDegree,
                        &[],
                        previous.as_ref(),
                    )
                }
                ordering => super::direct::DirectSolver::analyse_after(
                    matrix,
                    held,
                    ordering,
                    &self.positions,
                    previous.as_ref(),
                ),
            };
        }
    }

    /// Whether `matrix` is positive definite on the free coordinates, for
    /// the curvature probes; the factor kept is left as it is.
    fn factorises(&mut self, matrix: &BlockMatrix, held: &[Held]) -> bool {
        self.analyse(matrix, held);
        self.solver
            .as_ref()
            .and_then(|solver| solver.factorise(matrix))
            .is_some()
    }

    /// Eliminate in a nested-dissection order made from the nodes at `x`,
    /// or in `faer`'s default order.
    fn order_by(&mut self, nested_dissection: bool, x: &[Vector3<f64>]) {
        self.positions.clear();
        self.ordering = if nested_dissection {
            self.positions.extend_from_slice(x);
            super::direct::Ordering::NestedDissection
        } else {
            super::direct::Ordering::MinimumDegree
        };
    }

    /// A step solved with the last factor kept, if one is.
    fn predicted(&mut self, rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> {
        self.last.as_ref()?.solve(rhs)
    }

    /// `matrix` kept on the GPU for the shifted tries of one iteration
    /// ([`super::direct::DirectSolver::shift_base`]); `None` on the CPU back
    /// end, whose tries are made as before.
    fn shift_base(
        &mut self,
        matrix: &BlockMatrix,
        held: &[Held],
        weights: Option<&[f64]>,
    ) -> Option<super::direct::ShiftBase> {
        if super::backend::selected() != super::backend::SolverBackend::Cuda {
            return None;
        }
        self.analyse(matrix, held);
        self.solver.as_ref()?.shift_base(matrix, weights)
    }

    /// [`Self::step`] for `base`'s matrix with its diagonal shifted by
    /// `size` (times its weights): the outer `None` when the GPU failed
    /// and the step must be made from the shifted matrix as usual.
    fn step_shifted(
        &mut self,
        base: &super::direct::ShiftBase,
        size: f64,
        rhs: &[Vector3<f64>],
    ) -> Option<Option<Vec<Vector3<f64>>>> {
        let factor = self.solver.as_ref()?.factorise_shifted(base, size)?;
        let Some(factor) = factor else {
            return Some(None);
        };
        let step = factor.solve(rhs);
        if self.keep_last && step.is_some() {
            self.last = Some(factor);
        }
        Some(step)
    }

    /// The factor of `stiffness` with its diagonal shifted by `size` on
    /// every free coordinate (round SOLVE2's ladder,
    /// [`super::shift_ladder`]): on the GPU from `base` when there is one,
    /// otherwise formed in `shifted`. `None` when it is not positive
    /// definite. The factor kept is left as it is ([`Self::keep`]).
    fn factor_shifted(
        &mut self,
        stiffness: &BlockMatrix,
        shifted: &mut BlockMatrix,
        base: Option<&super::direct::ShiftBase>,
        size: f64,
        held: &[Held],
    ) -> Option<super::direct::Factor> {
        if let Some(base) = base {
            if let Some(outcome) = self
                .solver
                .as_ref()
                .and_then(|solver| solver.factorise_shifted(base, size))
            {
                return outcome;
            }
        }
        shifted.clone_from(stiffness);
        add_shift(shifted, size, None, held);
        self.analyse(shifted, held);
        self.solver.as_ref()?.factorise(shifted)
    }

    /// Keeps `factor`, a step's, when asked to keep the last
    /// ([`Self::keep_last`]).
    fn keep(&mut self, factor: super::direct::Factor) {
        if self.keep_last {
            self.last = Some(factor);
        }
    }

    /// Whether to keep the last factor for a predictor step.
    fn keep_last(&mut self, keep: bool) {
        self.keep_last = keep;
    }

    /// Forget the last factor kept.
    fn forget_last(&mut self) {
        self.last = None;
    }

    /// Whether a factor is kept for a predictor step.
    fn has_last(&self) -> bool {
        self.last.is_some()
    }
}

/// The browser build has no direct solver; conjugate gradients are used.
#[cfg(target_arch = "wasm32")]
#[derive(Default)]
struct Direct;

/// The browser build keeps no matrix on a GPU.
#[cfg(target_arch = "wasm32")]
enum ShiftBaseNone {}

#[cfg(target_arch = "wasm32")]
impl Direct {
    fn step(
        &mut self,
        _matrix: &BlockMatrix,
        _rhs: &[Vector3<f64>],
        _held: &[Held],
    ) -> Option<Vec<Vector3<f64>>> {
        None
    }

    fn predicted(&mut self, _rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> {
        None
    }

    fn shift_base(
        &mut self,
        _matrix: &BlockMatrix,
        _held: &[Held],
        _weights: Option<&[f64]>,
    ) -> Option<ShiftBaseNone> {
        None
    }

    fn step_shifted(
        &mut self,
        _base: &ShiftBaseNone,
        _size: f64,
        _rhs: &[Vector3<f64>],
    ) -> Option<Option<Vec<Vector3<f64>>>> {
        None
    }

    fn factorises(&mut self, _matrix: &BlockMatrix, _held: &[Held]) -> bool {
        false
    }

    fn order_by(&mut self, _nested_dissection: bool, _x: &[Vector3<f64>]) {}

    fn keep_last(&mut self, _keep: bool) {}

    fn forget_last(&mut self) {}

    fn has_last(&self) -> bool {
        false
    }
}

/// Ways of choosing a search's steps that change the path it takes to a
/// balance, not the equations it solves: prototypes measured in round P2
/// (`docs/plans/accurate-arm-baseline/reports/p1-solver-performance.md`,
/// section P2). Each is off by default. A balance reached by another path
/// passes the same force test, but the tissue has more than one balance near
/// its starting state (issue I46), so adopting one waits for I46's
/// reference state and the curl's results within stated tolerances.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathOptions {
    /// After the exact stiffness fails to factorise, take this many more
    /// steps with the positive stiffness without trying the exact one, and
    /// without assembling it ("project on demand", `longva2023-pitfalls`
    /// section 5, without its rule on the step length). Zero tries the exact
    /// stiffness at every step.
    pub positive_steps_after_failure: usize,
    /// Remove a brick's negative curvature by taking the absolute values of
    /// its stiffness's eigenvalues instead of setting the negative ones to
    /// zero (`chen2024-abs-eigen`).
    pub absolute_eigenvalues: bool,
    /// Begin each search after the first with one step of the factor the
    /// last search ended with, against the forces at the start: a tangent
    /// predictor for the change of the bound nodes and the activations,
    /// taken with the line search; the search then goes on from where it
    /// leads.
    pub predictor: bool,
    /// Round P3. When the exact stiffness `K` fails to factorise, try
    /// `K + σD` before the positive stiffness, with `σ` raised until it
    /// factorises (a shifted, or regularised, Newton step;
    /// `nocedal-wright-2006` chapter 3). `None` does not.
    pub shift: Option<Shift>,
    /// Round P3. Add this stiffness, in N/m, to every free coordinate of the
    /// positive stiffness, in place of the shift of a billionth of its
    /// largest diagonal entry that keeps it factorisable: a regularised
    /// projected Newton step, which keeps the step short along the
    /// directions whose curvature the projection removed. `None` keeps the
    /// billionth.
    pub positive_shift: Option<f64>,
    /// Round P3. The line search tries its next, shorter step at the
    /// minimum of the quadratic through the potential at the start, its
    /// slope there and the potential at the step just rejected, kept within
    /// a tenth and a half of that step (`nocedal-wright-2006` section 3.5),
    /// instead of halving the step. A step rejected because a brick turned
    /// inside out is still halved.
    pub interpolate: bool,
    /// Round P3. After a step with a new factor, take up to this many more
    /// steps with the same factor, against the forces only, while each
    /// brings the largest unbalanced force down to at most half what it was
    /// (a chord, or simplified, Newton method: an inexact Newton method
    /// whose inexactness is in the matrix, the form open to a direct
    /// solver). Zero renews the stiffness at every step.
    pub reuse: usize,
    /// Round P3. Eliminate the free coordinates in a nested-dissection
    /// order made from the nodes' positions at the start of each search
    /// ([`super::ordering`]), instead of `faer`'s minimum-degree order.
    /// The factor is the same to rounding; the steps differ by it.
    pub nested_dissection: bool,
    /// Round P3. Probe the stiffness's curvature without changing the
    /// search: wherever the exact stiffness fails to factorise, and at each
    /// balance reached, find the smallest shift `σ` that makes `K + σI`
    /// factorise and whether `K + M/τ²` does, `M` the lumped mass and `τ`
    /// [`DIAGNOSE_TIME`]; the probes are kept by
    /// [`super::counters::take_probes`]. Each probe costs a dozen
    /// factorisations, so the time of a run with it is not the search's.
    pub diagnose: bool,
    /// How each step's linear system is solved.
    pub linear_solver: LinearSolver,
    /// Round P7. Solve the contact pressures with the displacements by
    /// semismooth Newton ([`super::semismooth`]): in each iteration the
    /// active readings' pressures are found with the step's factor so that
    /// their linearised gaps close, instead of being held fixed through the
    /// search. `None` holds them fixed.
    pub semismooth: Option<Semismooth>,
    /// Round P11. Ways of stepping where the exact stiffness is not
    /// positive definite other than the positive stiffness alone, and their
    /// diagnosis ([`super::fallback`]); each off by default.
    pub fallback: FallbackOptions,
    /// Round P16. The record of the iterations near the balance, and ways
    /// of stopping or stepping there ([`super::near_balance`]); each off by
    /// default.
    pub near: NearBalanceOptions,
    /// Round P19. Ways of reaching the same balance with less work
    /// ([`super::economy`]); each off by default.
    pub economy: EconomyOptions,
}

/// How the shift of [`PathOptions::shift`] is laid on the coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShiftMetric {
    /// `σI`: the same stiffness `σ`, in N/m, added to every free
    /// coordinate.
    Identity,
    /// `σM`: on each node, `σ` (in 1/s²) times the node's lumped mass,
    /// [`REGULARISER_DENSITY`] times its lumped volume. With `σ = 1/τ²` it
    /// is the term an implicit step of `τ` seconds would add for the
    /// tissue's inertia (round R12c, section 3.5), used here as a
    /// regulariser of the step only: it changes the matrix the step is
    /// solved with, not the forces, so the balance sought is the same.
    LumpedMass,
}

/// The shift of [`PathOptions::shift`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shift {
    pub metric: ShiftMetric,
    /// The first shift tried: in N/m for [`ShiftMetric::Identity`], in
    /// 1/s² for [`ShiftMetric::LumpedMass`]. It is raised fourfold after
    /// each failed factorisation, up to eight times.
    pub size: f64,
    /// Keep the shift that worked from one iteration to the next instead of
    /// starting again from the exact stiffness and `size`: lowered fourfold
    /// after each full step, doubled after a step the line search had to
    /// shorten, and dropped, so that the exact stiffness is tried again,
    /// once it falls below a sixteenth of `size` (Levenberg–Marquardt, the
    /// shift standing for the radius of a trust region; `nocedal-wright-2006`
    /// chapter 4).
    pub adapt: bool,
    /// Start the shifts of an iteration whose exact stiffness fails at a
    /// quarter of the last shift that worked in the search, if that is more
    /// than `size`, instead of at `size`: the exact stiffness is still tried
    /// first in every iteration, but fewer shifts fail before one works.
    pub remember: bool,
}

/// The solver of each Newton step's linear system (round P4,
/// `docs/plans/accurate-arm-baseline/reports/p4-multigrid.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinearSolver {
    /// Sparse Cholesky factorisation (native builds; the browser build uses
    /// block-Jacobi conjugate gradients), which also decides whether the
    /// exact stiffness is positive definite.
    #[default]
    Direct,
    /// Conjugate gradients preconditioned by a smoothed-aggregation
    /// multigrid ([`super::multigrid`]), solved only as accurately as the
    /// search needs (Eisenstat–Walker forcing terms,
    /// [`super::multigrid::forcing`]). Negative curvature met by the
    /// iteration on the exact stiffness, or a hierarchy that cannot be
    /// built, sends the step to the positive stiffness, as a failed
    /// factorisation does. Changes the path: the steps are inexact.
    Multigrid,
    /// The direct solver, as [`Self::Direct`], with every system also
    /// solved by the multigrid to the forcing tolerance and logged with
    /// both times and the two answers' difference
    /// ([`super::multigrid::record`]). The search is exactly that of
    /// [`Self::Direct`].
    MultigridShadow,
}

fn free_residual(
    gradient: &[Vector3<f64>],
    loads: &[Vector3<f64>],
    held: &[Held],
) -> (Vec<Vector3<f64>>, f64) {
    let mut largest: f64 = 0.0;
    let residual = gradient
        .iter()
        .zip(loads)
        .zip(held)
        .map(|((g, load), flags)| {
            let mut r = g - load;
            for axis in 0..3 {
                if flags[axis] {
                    r[axis] = 0.0;
                } else {
                    largest = largest.max(r[axis].abs());
                }
            }
            r
        })
        .collect();
    (residual, largest)
}

/// The step from the exact stiffness by an iterative solve, when the build
/// has no direct solver. `None` when the stiffness has negative curvature.
#[cfg(target_arch = "wasm32")]
fn iterative_exact_step(
    stiffness: &BlockMatrix,
    downhill: &[Vector3<f64>],
    held: &[Held],
    options: &NewtonOptions,
    linear_iterations: &mut usize,
) -> Option<Vec<Vector3<f64>>> {
    let (step, report) = conjugate_gradient(
        stiffness,
        downhill,
        held,
        options.linear_tolerance,
        options.max_linear_iterations,
    );
    *linear_iterations += report.iterations;
    (!report.truncated).then_some(step)
}

/// Native builds reach this only after the factorisation has shown the
/// exact stiffness not to be positive definite, so there is nothing to try.
#[cfg(not(target_arch = "wasm32"))]
fn iterative_exact_step(
    _stiffness: &BlockMatrix,
    _downhill: &[Vector3<f64>],
    _held: &[Held],
    _options: &NewtonOptions,
    _linear_iterations: &mut usize,
) -> Option<Vec<Vector3<f64>>> {
    None
}

/// The direct solver's step, as [`Direct::step`]; in the shadow mode
/// ([`LinearSolver::MultigridShadow`]) the same system is also solved by the
/// multigrid to `tolerance` and logged, without changing the step.
#[allow(clippy::too_many_arguments)]
fn direct_step_shadowed(
    direct: &mut Direct,
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
    x: &[Vector3<f64>],
    tolerance: f64,
    options: &NewtonOptions,
    path: &PathOptions,
    positive: bool,
) -> Option<Vec<Vector3<f64>>> {
    if path.linear_solver != LinearSolver::MultigridShadow {
        return direct.step(matrix, rhs, held);
    }
    let seconds = multigrid_step::clock();
    let step = direct.step(matrix, rhs, held);
    let seconds = seconds();
    multigrid_step::shadow(
        matrix,
        rhs,
        held,
        x,
        tolerance,
        options.max_linear_iterations,
        positive,
        step.as_deref(),
        seconds,
    );
    step
}

/// The backtracking line search on the total potential along `step` from
/// `x`, whose stored energy is `energy` and whose potential falls along the
/// step at `slope`: the accepted shape, or `None` when no step is
/// acceptable.
/// A step the line search accepted: the shape it leads to, and the
/// fraction of the step taken.
type Accepted = (Vec<Vector3<f64>>, f64);

#[allow(clippy::too_many_arguments)]
fn line_search(
    system: &System<'_>,
    x: &[Vector3<f64>],
    step: &[Vector3<f64>],
    slope: f64,
    energy: f64,
    loads: &[Vector3<f64>],
    potential: &dyn Fn(f64, &[Vector3<f64>]) -> f64,
    interpolate: bool,
    cubic: bool,
    halvings: usize,
    relaxation: Option<&super::relax::Relaxation>,
) -> Result<Option<(Accepted, Evaluation)>, SolidError> {
    let start = potential(energy, x);
    // The last trial rejected by the potential, for the cubic rule
    // ([`EconomyOptions::cubic`]): its scale and change of the potential.
    let mut rejected: Option<(f64, f64)> = None;
    // Close to equilibrium the decrease in potential falls below what
    // floating-point arithmetic can resolve; allow for that rounding.
    let size = start.abs().max(energy.abs());
    let noise = 8.0 * f64::EPSILON * size;
    let resolution = POTENTIAL_RESOLUTION * size;
    let mut scale = 1.0;
    for _ in 0..halvings {
        let trial: Vec<Vector3<f64>> = x.iter().zip(step).map(|(p, d)| p + d * scale).collect();
        counters::count(Counter::LineSearchTrials);
        counters::count(Counter::ForceEvaluations);
        // Round SOLVE3 ([`EconomyOptions::relax`]): the nodes only nearly
        // empty bricks hold are first put where their bricks balance them,
        // no further from the step's shape than the step moved them; if
        // that shape is not accepted, the step's own is tried at the same
        // length before the step is shortened.
        let relaxed = relaxation.and_then(|relaxation| {
            let mut moved = trial.clone();
            relaxation.relax(system, &mut moved, loads, step, scale);
            let evaluated = counters::timed(Counter::TrialNanos, || {
                system.evaluate(&moved, None, Curvature::Exact)
            });
            match evaluated {
                Ok(candidate) => {
                    let value = potential(candidate.energy, &moved);
                    (value <= start + SUFFICIENT_DECREASE * scale * slope + noise)
                        .then_some((moved, candidate))
                }
                Err(_) => None,
            }
        });
        if let Some((moved, candidate)) = relaxed {
            super::relax::count_accepted();
            return Ok(Some(((moved, scale), candidate)));
        }
        if relaxation.is_some() {
            counters::count(Counter::ForceEvaluations);
        }
        let evaluated = counters::timed(Counter::TrialNanos, || {
            system.evaluate(&trial, None, Curvature::Exact)
        });
        match evaluated {
            Ok(candidate) => {
                let value = potential(candidate.energy, &trial);
                let required = SUFFICIENT_DECREASE * scale * slope;
                let by_potential = value <= start + required + noise;
                // Slope of the potential along the step at the trial
                // shape; the step is zero on held coordinates.
                let by_slope = required.abs() < resolution && value <= start + resolution && {
                    let trial_slope: f64 = candidate
                        .gradient
                        .iter()
                        .zip(loads)
                        .zip(step)
                        .map(|((g, load), d)| (g - load).dot(d))
                        .sum();
                    trial_slope.abs() <= SLOPE_REDUCTION * slope.abs()
                };
                if by_potential || by_slope {
                    return Ok(Some(((trial, scale), candidate)));
                }
                scale = if cubic {
                    let next = economy::cubic_scale(scale, value - start, slope, rejected);
                    rejected = Some((scale, value - start));
                    next
                } else if interpolate {
                    interpolated_scale(scale, value - start, slope)
                } else {
                    scale * 0.5
                };
            }
            Err(SolidError::Deformation { .. }) => {
                counters::count(Counter::InvertedTrials);
                scale *= 0.5
            }
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

/// [`NearBalanceOptions::force_merit`]: the backtracking line search of
/// [`line_search`], halving, that also asks the free forces' sum of squares
/// to fall as a Newton step promises ([`near_balance::force_merit_met`]);
/// `None` when no step of [`MAX_HALVINGS`] passes both tests.
#[allow(clippy::too_many_arguments)]
fn merit_line_search(
    system: &System<'_>,
    x: &[Vector3<f64>],
    step: &[Vector3<f64>],
    slope: f64,
    energy: f64,
    loads: &[Vector3<f64>],
    held: &[Held],
    potential: &dyn Fn(f64, &[Vector3<f64>]) -> f64,
    start_squares: f64,
) -> Result<Option<Accepted>, SolidError> {
    let start = potential(energy, x);
    let size = start.abs().max(energy.abs());
    let noise = 8.0 * f64::EPSILON * size;
    let resolution = POTENTIAL_RESOLUTION * size;
    let squares = |gradient: &[Vector3<f64>]| -> f64 {
        free_residual(gradient, loads, held)
            .0
            .iter()
            .map(Vector3::norm_squared)
            .sum()
    };
    let mut scale = 1.0;
    for _ in 0..MAX_HALVINGS {
        let trial: Vec<Vector3<f64>> = x.iter().zip(step).map(|(p, d)| p + d * scale).collect();
        counters::count(Counter::LineSearchTrials);
        counters::count(Counter::ForceEvaluations);
        match system.evaluate(&trial, None, Curvature::Exact) {
            Ok(candidate) => {
                let value = potential(candidate.energy, &trial);
                let required = SUFFICIENT_DECREASE * scale * slope;
                let by_potential = value <= start + required + noise
                    || (required.abs() < resolution && value <= start + resolution);
                if by_potential
                    && near_balance::force_merit_met(
                        start_squares,
                        squares(&candidate.gradient),
                        scale,
                    )
                {
                    return Ok(Some((trial, scale)));
                }
                scale *= 0.5;
            }
            Err(SolidError::Deformation { .. }) => scale *= 0.5,
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

/// [`PathOptions::interpolate`]: the next step's scale after one of `scale`
/// changed the potential by `change`, the slope at the start being
/// `slope`: the minimum of the quadratic through the two, within a tenth
/// and a half of `scale`.
fn interpolated_scale(scale: f64, change: f64, slope: f64) -> f64 {
    let curvature = (change - slope * scale) / (scale * scale);
    let minimum = -slope / (2.0 * curvature);
    if curvature > 0.0 && minimum.is_finite() {
        minimum.clamp(0.1 * scale, 0.5 * scale)
    } else {
        0.5 * scale
    }
}

/// Adds `size` times `weights[node]` (or `size` alone, without weights) to
/// the diagonal block of every node of `matrix` with a free coordinate.
fn add_shift(matrix: &mut BlockMatrix, size: f64, weights: Option<&[f64]>, held: &[Held]) {
    let mut amounts = Vec::with_capacity(held.len());
    for (node, flags) in held.iter().enumerate() {
        if flags.iter().all(|&flag| flag) {
            continue;
        }
        let value = size * weights.map_or(1.0, |weights| weights[node]);
        if value > 0.0 {
            amounts.push((node, value));
        }
    }
    // One addition after another, as `BlockMatrix::add` of the identity
    // times each value; on the GPU for a matrix kept there (lane GPU3).
    matrix.add_identity_to_nodes(&amounts);
}

/// [`PathOptions::diagnose`]: probes the curvature of `stiffness` and
/// keeps what it finds.
#[allow(clippy::too_many_arguments)]
fn probe(
    kind: ProbeKind,
    direct: &mut Direct,
    stiffness: &BlockMatrix,
    shifted: &mut BlockMatrix,
    masses: &[f64],
    held: &[Held],
    residual: f64,
) {
    let mut factorises_with = |size: f64, weights: Option<&[f64]>| {
        shifted.clone_from(stiffness);
        add_shift(shifted, size, weights, held);
        direct.factorises(shifted, held)
    };
    let positive_definite = kind == ProbeKind::Balance && factorises_with(0.0, None);
    let cured_by_mass = factorises_with(1.0 / (DIAGNOSE_TIME * DIAGNOSE_TIME), Some(masses));
    let shift = if positive_definite {
        0.0
    } else {
        let (mut low, mut high) = (0.0, PROBE_SHIFTS.0);
        while high <= PROBE_SHIFTS.1 && !factorises_with(high, None) {
            (low, high) = (high, high * 10.0);
        }
        if high > PROBE_SHIFTS.1 {
            f64::INFINITY
        } else {
            // Halve the bracket's ratio until it is within 1.2.
            while low > 0.0 && high / low > 1.2 {
                let middle = (low * high).sqrt();
                if factorises_with(middle, None) {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            high
        }
    };
    counters::record(Probe {
        kind,
        residual,
        positive_definite,
        shift,
        cured_by_mass,
    });
}

/// [`PathOptions::predictor`]: one step of the factor the last search kept,
/// against the forces in `x`, taken with the line search when it goes
/// downhill; `x` is left as it is otherwise.
fn predict(
    system: &System<'_>,
    x: &mut [Vector3<f64>],
    held: &[Held],
    loads: &[Vector3<f64>],
    direct: &mut Direct,
    potential: &dyn Fn(f64, &[Vector3<f64>]) -> f64,
) -> Result<(), SolidError> {
    if !direct.has_last() {
        return Ok(());
    }
    counters::count(Counter::ForceEvaluations);
    let state = system.evaluate(x, None, Curvature::Exact)?;
    let (residual, _) = free_residual(&state.gradient, loads, held);
    let downhill: Vec<Vector3<f64>> = residual.iter().map(|r| -r).collect();
    let Some(mut step) = direct.predicted(&downhill) else {
        return Ok(());
    };
    let slope: f64 = residual.iter().zip(&step).map(|(r, d)| r.dot(d)).sum();
    if slope.is_nan() || slope >= 0.0 {
        return Ok(());
    }
    let extension = system.extension();
    extension.place(&mut step);
    if let Some(((next, _), _)) = line_search(
        system,
        x,
        &step,
        slope,
        state.energy,
        loads,
        potential,
        false,
        false,
        MAX_HALVINGS,
        None,
    )? {
        x.copy_from_slice(&next);
        extension.place(x);
    }
    Ok(())
}

/// One system to be brought to equilibrium, for [`minimise_each`]: the
/// arguments of [`minimise`].
pub struct Problem<'a> {
    pub system: &'a System<'a>,
    pub x: &'a mut [Vector3<f64>],
    pub held: &'a [Held],
    pub loads: &'a [Vector3<f64>],
    pub options: NewtonOptions,
}

/// Brings several systems that have nothing to do with each other (bodies
/// that do not touch) to equilibrium, each as [`minimise`] would. With the
/// crate's `parallel` feature they are solved on several threads, one
/// system to a thread; each system's result is exactly what it is when
/// solved alone.
pub fn minimise_each(problems: &mut [Problem<'_>]) -> Vec<Result<NewtonReport, SolidError>> {
    let solve = |problem: &mut Problem<'_>| {
        minimise(
            problem.system,
            problem.x,
            problem.held,
            problem.loads,
            &problem.options,
        )
    };
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        problems.par_iter_mut().map(solve).collect()
    }
    #[cfg(not(feature = "parallel"))]
    {
        problems.iter_mut().map(solve).collect()
    }
}

/// [`minimise_each`], each problem keeping its direct solver's symbolic
/// analysis in its own `factorisations` entry for the next search
/// ([`minimise_reusing`]). The results are exactly what [`minimise_each`]
/// gives. `factorisations` must hold one entry per problem; any problem
/// beyond its end is solved without one.
pub fn minimise_each_reusing(
    problems: &mut [Problem<'_>],
    factorisations: &mut [&mut Factorisation],
    path: &PathOptions,
) -> Vec<Result<NewtonReport, SolidError>> {
    let mut spare: Vec<Factorisation> = (factorisations.len()..problems.len())
        .map(|_| Factorisation::default())
        .collect();
    let mut kept: Vec<&mut Factorisation> = factorisations
        .iter_mut()
        .map(|factorisation| &mut **factorisation)
        .chain(spare.iter_mut())
        .collect();
    let solve = |(problem, factorisation): (&mut Problem<'_>, &mut &mut Factorisation)| {
        minimise_with(
            problem.system,
            problem.x,
            problem.held,
            problem.loads,
            &problem.options,
            path,
            factorisation,
        )
    };
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        problems
            .par_iter_mut()
            .zip(kept.par_iter_mut())
            .map(solve)
            .collect()
    }
    #[cfg(not(feature = "parallel"))]
    {
        problems
            .iter_mut()
            .zip(kept.iter_mut())
            .map(solve)
            .collect()
    }
}

/// The symbolic analysis of the direct solver, kept from one search to the
/// next ([`minimise_reusing`]). A caller that solves the same system again
/// and again (the same bodies, terms and held coordinates, in a new pose)
/// saves the analysis of every search after the first; the analysis is
/// redone whenever the matrix's pattern or the held coordinates change, so
/// a stale one is never used.
#[derive(Default)]
pub struct Factorisation {
    direct: Direct,
    /// What the searches learnt of the stiffness's lowest eigenvalue
    /// ([`EconomyOptions::certify_shift`]).
    #[cfg(not(target_arch = "wasm32"))]
    mode: super::shift_ladder::LowestMode,
}

impl std::fmt::Debug for Factorisation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Factorisation")
            .finish_non_exhaustive()
    }
}

/// The stiffness of a system in balance, factorised once, for the response
/// of its free coordinates to small changes of its held ones and of its
/// terms (a bone moved a little). Each step costs one evaluation of the
/// forces (without their derivative) and one solve with the kept factor;
/// repeated, the steps are a Newton search whose stiffness is not renewed
/// and that takes no line search, so it is meant for the small changes of
/// the finite differences that estimate a derivative of the forces, not
/// for balances in general.
pub struct LinearResponse {
    #[cfg(not(target_arch = "wasm32"))]
    factor: super::direct::Factor,
}

impl LinearResponse {
    /// The response of `system` about shape `x` (in balance, or close to
    /// it), with `held` coordinates. The exact stiffness is used when it is
    /// positive definite on the free coordinates, otherwise the positive
    /// stiffness ([`Curvature::Positive`]). `None` when neither can be
    /// factorised, when nodes follow others ([`System::extension`]), and in
    /// the browser build, which has no direct solver.
    pub fn at(
        system: &System<'_>,
        x: &[Vector3<f64>],
        held: &[Held],
        factorisation: &mut Factorisation,
    ) -> Result<Option<Self>, SolidError> {
        if !system.extension().is_empty() {
            return Ok(None);
        }
        let count = system.node_count();
        if x.len() != count || held.len() != count {
            return Err(SolidError::WrongLength {
                expected: count,
                found: x.len().min(held.len()),
            });
        }
        Self::factorised(system, x, held, factorisation)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn factorised(
        system: &System<'_>,
        x: &[Vector3<f64>],
        held: &[Held],
        factorisation: &mut Factorisation,
    ) -> Result<Option<Self>, SolidError> {
        let direct = &mut factorisation.direct;
        let mut factorise = |matrix: &BlockMatrix| {
            let reusable = direct
                .solver
                .as_ref()
                .is_some_and(|solver| solver.matches(matrix, held));
            if !reusable {
                direct.solver = super::direct::DirectSolver::analyse(matrix, held);
            }
            direct.solver.as_ref()?.factorise(matrix)
        };
        let mut stiffness = system.stiffness_pattern();
        let mut kept = KeptStiffness::default();
        counters::timed(Counter::AssemblyNanos, || {
            system.evaluate_keeping(x, &mut stiffness, &mut kept)
        })?;
        if let Some(factor) = factorise(&stiffness) {
            return Ok(Some(Self { factor }));
        }
        let mut positive = system.stiffness_pattern();
        system.positive_stiffness(x, &kept, &mut positive)?;
        positive.add_to_diagonal(POSITIVE_SHIFT * positive.largest_diagonal());
        Ok(factorise(&positive).map(|factor| Self { factor }))
    }

    #[cfg(target_arch = "wasm32")]
    fn factorised(
        _system: &System<'_>,
        _x: &[Vector3<f64>],
        _held: &[Held],
        _factorisation: &mut Factorisation,
    ) -> Result<Option<Self>, SolidError> {
        Ok(None)
    }

    /// Moves the free coordinates of `x` by one step of the kept stiffness
    /// against the out-of-balance force of `system` at `x` under `loads`:
    /// to first order, the shape in balance with the held coordinates and
    /// the terms as they now are. Returns the largest out-of-balance force
    /// before the step.
    pub fn respond(
        &self,
        system: &System<'_>,
        x: &mut [Vector3<f64>],
        held: &[Held],
        loads: &[Vector3<f64>],
    ) -> Result<f64, SolidError> {
        let state = system.evaluate(x, None, Curvature::Exact)?;
        let (residual, largest) = free_residual(&state.gradient, loads, held);
        let downhill: Vec<Vector3<f64>> = residual.iter().map(|r| -r).collect();
        let step = self.solve(&downhill).ok_or(SolidError::WrongLength {
            expected: x.len(),
            found: downhill.len(),
        })?;
        for (p, d) in x.iter_mut().zip(&step) {
            *p += d;
        }
        Ok(largest)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn solve(&self, rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> {
        self.factor.solve(rhs)
    }

    #[cfg(target_arch = "wasm32")]
    fn solve(&self, _rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> {
        None
    }
}

/// Moves the free coordinates of `x` to the shape that minimises the
/// system's energy less the work of the loads.
///
/// Coordinates flagged in `held` keep the values they have in `x` on entry.
/// `loads` are constant forces applied to the nodes, in newtons. The shape
/// given on entry must be valid (no element inside out).
///
/// Nodes that follow others ([`System::extension`]) are not unknowns: they
/// are put where the nodes they follow put them, on entry and after every
/// step, and the loads on them are carried to those nodes. None of them may
/// be held ([`SolidError::HeldTiedNode`]).
pub fn minimise(
    system: &System<'_>,
    x: &mut [Vector3<f64>],
    held: &[Held],
    loads: &[Vector3<f64>],
    options: &NewtonOptions,
) -> Result<NewtonReport, SolidError> {
    minimise_reusing(
        system,
        x,
        held,
        loads,
        options,
        &mut Factorisation::default(),
    )
}

/// [`minimise`], keeping the direct solver's symbolic analysis in
/// `factorisation` for the next search of the same system. The result is
/// exactly what [`minimise`] gives.
pub fn minimise_reusing(
    system: &System<'_>,
    x: &mut [Vector3<f64>],
    held: &[Held],
    loads: &[Vector3<f64>],
    options: &NewtonOptions,
    factorisation: &mut Factorisation,
) -> Result<NewtonReport, SolidError> {
    minimise_with(
        system,
        x,
        held,
        loads,
        options,
        &PathOptions::default(),
        factorisation,
    )
}

/// [`minimise_reusing`], with its steps chosen as `path` says. With the
/// default path the result is exactly what [`minimise_reusing`] gives.
pub fn minimise_with(
    system: &System<'_>,
    x: &mut [Vector3<f64>],
    held: &[Held],
    loads: &[Vector3<f64>],
    options: &NewtonOptions,
    path: &PathOptions,
    factorisation: &mut Factorisation,
) -> Result<NewtonReport, SolidError> {
    let count = system.node_count();
    for length in [x.len(), held.len(), loads.len()] {
        if length != count {
            return Err(SolidError::WrongLength {
                expected: count,
                found: length,
            });
        }
    }
    let extension = system.extension();
    if let Some(entry) = extension
        .tied()
        .iter()
        .find(|entry| held[entry.node].iter().any(|&flag| flag))
    {
        return Err(SolidError::HeldTiedNode { node: entry.node });
    }
    // The tied nodes are not solved for, and the loads on them act on the
    // nodes they follow.
    let mut carried_loads;
    let mut solve_held;
    let (loads, held) = if extension.is_empty() {
        (loads, held)
    } else {
        extension.place(x);
        carried_loads = loads.to_vec();
        extension.carry(&mut carried_loads);
        solve_held = held.to_vec();
        for entry in extension.tied() {
            solve_held[entry.node] = [true; 3];
        }
        (&carried_loads[..], &solve_held[..])
    };
    let potential = |energy: f64, shape: &[Vector3<f64>]| -> f64 {
        energy
            - shape
                .iter()
                .zip(loads)
                .map(|(p, load)| p.dot(load))
                .sum::<f64>()
    };
    // Round SOLVE3 ([`EconomyOptions::relax`]): the nodes eliminated at
    // every shape the line search tries.
    let relaxation = path
        .economy
        .relax
        .map(|fill| super::relax::Relaxation::new(system, held, fill))
        .filter(|relaxation| relaxation.node_count() > 0);
    let mut stiffness = system.stiffness_pattern();
    let mut positive_stiffness = system.stiffness_pattern();
    counters::count(Counter::Searches);
    // The exact stiffness with a shift added ([`PathOptions::shift`],
    // [`PathOptions::diagnose`]), and each node's lumped mass.
    let mut shifted =
        if path.shift.is_some() || path.diagnose || path.fallback.continuation.is_some() {
            system.stiffness_pattern()
        } else {
            BlockMatrix::for_elements::<[usize; 0]>(0, &[])
        };
    let masses: Vec<f64> = if path.diagnose
        || path
            .shift
            .is_some_and(|shift| shift.metric == ShiftMetric::LumpedMass)
        || path
            .fallback
            .continuation
            .is_some_and(|shift| shift.metric == ShiftMetric::LumpedMass)
    {
        system
            .lumped_volumes()
            .into_iter()
            .map(|volume| REGULARISER_DENSITY * volume)
            .collect()
    } else {
        Vec::new()
    };
    let direct = &mut factorisation.direct;
    #[cfg(not(target_arch = "wasm32"))]
    let mode = &mut factorisation.mode;
    direct.order_by(path.nested_dissection, x);
    // The contact terms whose pressures the search solves for
    // ([`PathOptions::semismooth`]); none unless asked.
    let constraints = if path.semismooth.is_some() {
        system.complementarities()
    } else {
        Vec::new()
    };
    let contact = path.semismooth.filter(|_| !constraints.is_empty());
    // Whether the pressures are solved for, not only watched.
    let solving = contact.filter(|options| !options.observe_only);
    direct.keep_last(
        path.predictor || path.reuse > 0 || solving.is_some() || path.fallback.uses_cg(),
    );
    if path.predictor {
        predict(system, x, held, loads, direct, &potential)?;
    } else {
        direct.forget_last();
    }
    let filter = if path.absolute_eigenvalues {
        EigenFilter::Absolute
    } else {
        EigenFilter::Clamp
    };
    let mut linear_iterations = 0;
    let mut forcing = Forcing::default();
    let mut positive_steps = 0;
    // Steps still to be taken with the positive stiffness alone
    // ([`PathOptions::positive_steps_after_failure`]).
    let mut positive_only = 0;
    // Each brick's own stiffness in the current shape, from which the
    // positive stiffness is formed when the exact one is not positive
    // definite.
    let mut kept = KeptStiffness::default();
    // The record of the search ([`PathOptions::near`]), made before the
    // first assembly so that a start shape that cannot be evaluated is
    // recorded too (round P19).
    let mut observer = SearchObserver::new(path.near.observe, system);
    counters::count(Counter::Assemblies);
    let mut state = match counters::timed(Counter::AssemblyNanos, || {
        system.evaluate_keeping(x, &mut stiffness, &mut kept)
    }) {
        Ok(state) => state,
        Err(error) => {
            // Round SOLVE1: a start that cannot be evaluated (a brick inside
            // out there) is counted.
            counters::count(Counter::StartFailures);
            return Err(error);
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    if path.diagnose {
        if let Some(sizes) = super::direct::factor_sizes(&stiffness, held, x) {
            counters::record_sizes(sizes);
        }
    }
    // Whether `stiffness` is the exact stiffness in the present shape; it is
    // not after a step with a kept factor ([`PathOptions::reuse`]), nor while
    // only the positive stiffness is used.
    let mut assembled = true;
    // Steps the kept factor may still be used for, and whether the next
    // step is to be one ([`PathOptions::reuse`]).
    let mut reuses_left = 0;
    let mut reuse_next = false;
    // The shift kept from the last iteration ([`Shift::adapt`]); zero tries
    // the exact stiffness.
    let mut kept_shift = 0.0;
    // The last shift that worked ([`Shift::remember`]).
    let mut last_shift = 0.0_f64;
    // The largest unbalanced force at the search's start
    // ([`FallbackOptions::continuation`]) and the trust radius
    // ([`FallbackOptions::trust`]).
    let mut search_start = 0.0;
    let mut trust_radius = TrustRadius::default();
    // The raise of the shift that last factorised in this search
    // ([`FallbackOptions::continuation`]).
    let mut continuation_boost = 1.0_f64;
    // The fraction of the clamp that last factorised, and the matrix it is
    // blended in ([`FallbackOptions::blend`]).
    let mut last_blend = 0.0;
    let mut blend_matrix = if path.fallback.blend {
        system.stiffness_pattern()
    } else {
        BlockMatrix::for_elements::<[usize; 0]>(0, &[])
    };
    // Each node's share of the force tolerance
    // ([`NearBalanceOptions::volume_scaled`]); none unless asked.
    let shares = path
        .near
        .volume_scaled
        .map(|floor| near_balance::tolerance_shares(&system.lumped_volumes(), floor));
    // Round SOLVE1 ([`EconomyOptions::retry`]): the attempts made again at
    // the present shape with a larger shift after a short line search found
    // no step, and the factor the positive stiffness's shift is raised by
    // in them; both start again with each new iteration.
    let mut retried = 0;
    let mut retry_scale = 1.0;
    let mut iteration = 0;
    while iteration <= options.max_iterations {
        let (mut residual, largest) = free_residual(&state.gradient, loads, held);
        if iteration == 0 {
            search_start = largest;
        }
        // How far the contact pressures miss their complementarity
        // condition ([`PathOptions::semismooth`]); zero when they are held.
        let switched = if contact.is_some() && retried == 0 {
            semismooth::observe(&constraints, x, largest)?
        } else {
            false
        };
        if path.near.observe {
            observer.begin(
                iteration,
                x,
                &residual,
                largest,
                potential(state.energy, x),
                switched,
            );
        }
        let unmet = match solving {
            Some(_) => semismooth::residual(&constraints, x)?,
            None => 0.0,
        };
        let tested = match &shares {
            Some(shares) => near_balance::scaled_largest(&residual, shares),
            None => largest,
        };
        let balanced = tested <= options.force_tolerance && unmet <= options.force_tolerance;
        if balanced || iteration == options.max_iterations {
            counters::add(Counter::Iterations, iteration as u64);
            let end = if balanced {
                SearchEnd::Balanced
            } else {
                SearchEnd::IterationLimit
            };
            observer.finish(iteration, x, largest, end, options.force_tolerance);
            // Lane V1 (`KENOMA_CUDA_AUDIT=1`): a balance the card accepted
            // is tested again on the CPU's evaluation of the same shape.
            if balanced {
                super::audit::accepted(
                    system,
                    x,
                    loads,
                    held,
                    shares.as_deref(),
                    super::audit::AcceptedEnd::Balanced {
                        tolerance: options.force_tolerance,
                    },
                    largest,
                );
            }
            if path.diagnose && assembled && largest <= options.force_tolerance {
                probe(
                    ProbeKind::Balance,
                    direct,
                    &stiffness,
                    &mut shifted,
                    &masses,
                    held,
                    largest,
                );
            }
            return Ok(NewtonReport {
                converged: balanced,
                iterations: iteration,
                residual: largest,
                energy: state.energy,
                linear_iterations,
                positive_steps,
            });
        }
        if retried == 0 {
            semismooth::count_iteration(largest);
        }
        let mut downhill: Vec<Vector3<f64>> = residual.iter().map(|r| -r).collect();
        let positive_before = positive_steps;
        // A step with the factor kept from an earlier iteration
        // ([`PathOptions::reuse`]).
        let reused = if reuse_next {
            direct.predicted(&downhill)
        } else {
            None
        };
        let was_reused = reused.is_some();
        if reused.is_some() {
            counters::count(Counter::ReusedSteps);
        } else if reuse_next {
            counters::count(Counter::Assemblies);
            state = counters::timed(Counter::AssemblyNanos, || {
                system.evaluate_keeping(x, &mut stiffness, &mut kept)
            })?;
            assembled = true;
        }
        reuse_next = false;
        // Whether this iteration's step comes from a factor made in it, and
        // whether from a shifted stiffness.
        let mut new_factor = reused.is_none();
        let mut shift_used = None;
        let adapting = path.shift.is_some_and(|shift| shift.adapt) && kept_shift > 0.0;
        // The shift that shrinks with the force
        // ([`FallbackOptions::continuation`]), in place of the exact
        // stiffness alone.
        let continuing = match path.fallback.continuation {
            Some(continuation) if assembled && reused.is_none() && positive_only == 0 => {
                let ratio = if search_start > 0.0 {
                    (largest / search_start).min(1.0)
                } else {
                    1.0
                };
                Some((continuation, continuation.size * ratio))
            }
            _ => None,
        };
        // The diagnosis of a failure of the exact stiffness
        // ([`FallbackOptions::why`]), finished once the step is known.
        let mut why: Option<FailureRecord> = None;
        // The linear tolerance of an iterative step (only the multigrid's
        // solves use it).
        let forced = if path.linear_solver == LinearSolver::Direct {
            options.linear_tolerance
        } else {
            let norm = residual
                .iter()
                .map(Vector3::norm_squared)
                .sum::<f64>()
                .sqrt();
            forcing.tolerance(norm, options.force_tolerance)
        };
        // Near the balance the exact stiffness is tried before the shift
        // that shrinks with the force ([`NearBalanceOptions::exact_first`]).
        let exact_first =
            continuing.is_some() && path.near.exact_first && largest < near_balance::NEAR;
        let exact = if reused.is_some() {
            reused
        } else if positive_only > 0 {
            positive_only -= 1;
            None
        } else if adapting || (continuing.is_some() && !exact_first) {
            None
        } else {
            counters::count(Counter::ExactAttempts);
            let exact = match path.linear_solver {
                LinearSolver::Multigrid => multigrid_step::step(
                    &stiffness,
                    &downhill,
                    held,
                    x,
                    forced,
                    options.max_linear_iterations,
                    false,
                )
                .map(|(step, report)| {
                    linear_iterations += report.iterations;
                    step
                }),
                _ => direct_step_shadowed(
                    direct, &stiffness, &downhill, held, x, forced, options, path, false,
                )
                .or_else(|| {
                    iterative_exact_step(
                        &stiffness,
                        &downhill,
                        held,
                        options,
                        &mut linear_iterations,
                    )
                }),
            };
            if exact.is_none() {
                counters::count(Counter::ExactFailures);
                positive_only = path.positive_steps_after_failure;
                if path.diagnose {
                    probe(
                        ProbeKind::Failure,
                        direct,
                        &stiffness,
                        &mut shifted,
                        &masses,
                        held,
                        largest,
                    );
                }
                if path.fallback.why && assembled {
                    why = Some(examine_failure(
                        system,
                        x,
                        &kept,
                        direct,
                        held,
                        largest,
                        &mut positive_stiffness,
                    )?);
                }
            }
            exact
        };
        let exact_found = exact_first && exact.is_some();
        // The shifted stiffness ([`PathOptions::shift`]).
        let exact = match (exact, path.shift) {
            (None, _) if continuing.is_some() => continuing.and_then(|(continuation, size)| {
                let weights =
                    (continuation.metric == ShiftMetric::LumpedMass).then_some(&masses[..]);
                // Start from a quarter of the raise that last worked in
                // this search, so that fewer shifts fail before one works.
                // Round P19 ([`EconomyOptions::hold_shift`]): from the raise
                // itself, which the shrinking force lowers anyway.
                let mut boost = if path.economy.hold_shift {
                    continuation_boost.max(1.0)
                } else {
                    (continuation_boost / SHIFT_GROWTH).max(1.0)
                };
                // The CUDA back end keeps the matrix on the GPU and shifts
                // it there for each try (lane GPU2): the same shifted
                // matrix, without a copy per try.
                let base = direct.shift_base(&stiffness, held, weights);
                // Round SOLVE2 ([`EconomyOptions::certify_shift`]): the same
                // rung, found with fewer failed factorisations.
                #[cfg(not(target_arch = "wasm32"))]
                if path.economy.certify_shift && weights.is_none() {
                    let mut boosts = Vec::with_capacity(fallback::CONTINUATION_TRIES + 1);
                    let mut raise = boost;
                    for _ in 0..=fallback::CONTINUATION_TRIES {
                        boosts.push(raise);
                        raise *= SHIFT_GROWTH;
                    }
                    let sizes: Vec<f64> = boosts[..fallback::CONTINUATION_TRIES]
                        .iter()
                        .map(|boost| size * boost)
                        .collect();
                    let previous = direct.last.take();
                    let found = super::shift_ladder::search(
                        &sizes,
                        mode,
                        held,
                        &downhill,
                        |x| stiffness.multiply(x),
                        previous.as_ref(),
                        || stiffness.largest_diagonal(),
                        |shift| {
                            direct.factor_shifted(
                                &stiffness,
                                &mut shifted,
                                base.as_ref(),
                                shift,
                                held,
                            )
                        },
                    );
                    // The factor kept is as before unless a new one is kept.
                    direct.last = previous;
                    return match found {
                        Some(found) => {
                            continuation_boost = boosts[found.rung];
                            direct.keep(found.factor);
                            Some(found.step)
                        }
                        None => {
                            continuation_boost = boosts[fallback::CONTINUATION_TRIES];
                            None
                        }
                    };
                }
                for _ in 0..fallback::CONTINUATION_TRIES {
                    counters::count(Counter::ShiftedAttempts);
                    let on_device = base
                        .as_ref()
                        .and_then(|base| direct.step_shifted(base, size * boost, &downhill));
                    let stepped = match on_device {
                        Some(stepped) => stepped,
                        None => {
                            shifted.clone_from(&stiffness);
                            add_shift(&mut shifted, size * boost, weights, held);
                            direct.step(&shifted, &downhill, held)
                        }
                    };
                    if let Some(step) = stepped {
                        counters::count(Counter::ShiftedSteps);
                        continuation_boost = boost;
                        return Some(step);
                    }
                    counters::count(Counter::ShiftedFailures);
                    boost *= SHIFT_GROWTH;
                }
                continuation_boost = boost;
                None
            }),
            (None, Some(shift)) if assembled => {
                let weights = (shift.metric == ShiftMetric::LumpedMass).then_some(&masses[..]);
                let mut size = if adapting {
                    kept_shift
                } else if shift.remember {
                    shift.size.max(last_shift / SHIFT_GROWTH)
                } else {
                    shift.size
                };
                let mut found = None;
                for _ in 0..SHIFT_TRIES {
                    counters::count(Counter::ShiftedAttempts);
                    shifted.clone_from(&stiffness);
                    add_shift(&mut shifted, size, weights, held);
                    if let Some(step) = direct.step(&shifted, &downhill, held) {
                        counters::count(Counter::ShiftedSteps);
                        shift_used = Some(size);
                        last_shift = size;
                        found = Some(step);
                        break;
                    }
                    counters::count(Counter::ShiftedFailures);
                    size *= SHIFT_GROWTH;
                }
                if found.is_none() {
                    kept_shift = 0.0;
                }
                found
            }
            (exact, _) => exact,
        };
        let mut step = match exact {
            Some(step) => step,
            None => {
                positive_steps += 1;
                counters::count(Counter::PositiveSteps);
                counters::count(Counter::PositiveAssemblies);
                let continued = continuing.map(|(continuation, size)| {
                    let weights =
                        (continuation.metric == ShiftMetric::LumpedMass).then_some(&masses[..]);
                    (size * retry_scale, weights)
                });
                // Only the most indefinite bricks clamped, while that
                // factorises ([`FallbackOptions::partial`]).
                let partial = if path.fallback.partial && assembled {
                    partial_step(
                        system,
                        x,
                        &kept,
                        direct,
                        &mut positive_stiffness,
                        &downhill,
                        held,
                        continued,
                    )?
                } else {
                    None
                };
                if partial.is_none() {
                    system.positive_stiffness_filtered(
                        x,
                        &kept,
                        &mut positive_stiffness,
                        filter,
                    )?;
                    match path.positive_shift {
                        Some(size) => add_shift(&mut positive_stiffness, size, None, held),
                        None => positive_stiffness.add_to_diagonal(
                            POSITIVE_SHIFT * positive_stiffness.largest_diagonal(),
                        ),
                    }
                    if let Some((size, weights)) = continued {
                        add_shift(&mut positive_stiffness, size, weights, held);
                    }
                }
                // A fraction of the clamp only, while that factorises
                // ([`FallbackOptions::blend`]).
                let blended = if partial.is_none() && path.fallback.blend && assembled {
                    blend_step(
                        &stiffness,
                        &mut positive_stiffness,
                        &mut blend_matrix,
                        direct,
                        &downhill,
                        held,
                        &mut last_blend,
                    )
                } else {
                    None
                };
                let solved = if partial.is_some() {
                    partial
                } else if blended.is_some() {
                    blended
                } else {
                    match path.linear_solver {
                        LinearSolver::Multigrid => multigrid_step::step(
                            &positive_stiffness,
                            &downhill,
                            held,
                            x,
                            forced,
                            options.max_linear_iterations,
                            true,
                        )
                        .map(|(step, report)| {
                            linear_iterations += report.iterations;
                            step
                        })
                        .or_else(|| direct.step(&positive_stiffness, &downhill, held)),
                        _ => direct_step_shadowed(
                            direct,
                            &positive_stiffness,
                            &downhill,
                            held,
                            x,
                            forced,
                            options,
                            path,
                            true,
                        ),
                    }
                };
                match solved {
                    Some(step) => step,
                    None => {
                        new_factor = false;
                        let (step, report) = conjugate_gradient(
                            &positive_stiffness,
                            &downhill,
                            held,
                            options.linear_tolerance,
                            options.max_linear_iterations,
                        );
                        linear_iterations += report.iterations;
                        step
                    }
                }
            }
        };
        // The contact pressures for this step, found with its factor
        // ([`PathOptions::semismooth`]); the step and the forces become
        // those with the new pressures.
        if solving.is_some() && new_factor && path.linear_solver != LinearSolver::Multigrid {
            let update = semismooth::update(
                &constraints,
                x,
                &mut step,
                &downhill,
                &mut state.gradient,
                extension,
                options.force_tolerance,
                &mut |rhs| direct.predicted(rhs),
            )?;
            state.energy += update.energy;
            residual = free_residual(&state.gradient, loads, held).0;
            downhill = residual.iter().map(|r| -r).collect();
        }
        // The step of the positive stiffness improved by conjugate
        // gradients on the exact one, and a direction of negative curvature
        // ([`FallbackOptions`]).
        let fallen_back = positive_steps > positive_before;
        if let Some(mut record) = why.take() {
            record.finish(&stiffness, &positive_stiffness, &step, &downhill);
            indefinite::record(record);
        }
        let mut curve = None;
        let mut trust_step = None;
        if fallen_back
            && new_factor
            && assembled
            && path.fallback.uses_cg()
            && path.linear_solver != LinearSolver::Multigrid
        {
            if let Some(improved) = fallback::improve(
                &stiffness,
                &positive_stiffness,
                &downhill,
                held,
                &step,
                largest,
                &path.fallback,
                trust_radius,
                &mut |rhs| direct.predicted(rhs),
            ) {
                step = improved.step;
                curve = improved.curve;
                trust_step = Some((improved.norm, improved.boundary));
            }
        }
        let mut slope: f64 = residual.iter().zip(&step).map(|(r, d)| r.dot(d)).sum();
        let mut steepest = false;
        if slope.is_nan() || slope >= 0.0 {
            // Not a descent direction: fall back to steepest descent.
            step = downhill;
            slope = -residual.iter().map(Vector3::norm_squared).sum::<f64>();
            steepest = true;
        }
        // How the step was made ([`PathOptions::near`]).
        let kind = if was_reused {
            StepKind::Reused
        } else if steepest {
            StepKind::Steepest
        } else if fallen_back {
            if trust_step.is_some() {
                StepKind::PositiveCg
            } else {
                StepKind::Positive
            }
        } else if shift_used.is_some() || (continuing.is_some() && !exact_found) {
            StepKind::Shifted
        } else {
            StepKind::Exact
        };
        let newton_kind = matches!(kind, StepKind::Exact | StepKind::Shifted);
        // The energy test near the balance ([`NearBalanceOptions::energy_stop`]):
        // the step promises less than the energy asked for, and is not taken.
        // A retried attempt's step is shortened by its larger shift, so its
        // promise does not stand for the Newton step's (round SOLVE1).
        if let (Some(energy), 0) = (path.near.energy_stop, retried) {
            let capped = path.near.force_cap.is_none_or(|cap| largest <= cap);
            if newton_kind && largest < near_balance::NEAR && capped && -0.5 * slope < energy {
                counters::add(Counter::Iterations, iteration as u64);
                observer.finish(
                    iteration,
                    x,
                    largest,
                    SearchEnd::EnergyStop,
                    options.force_tolerance,
                );
                // Lane V1 (`KENOMA_CUDA_AUDIT=1`): the force part of the
                // stop tested again on the CPU's evaluation.
                super::audit::accepted(
                    system,
                    x,
                    loads,
                    held,
                    None,
                    super::audit::AcceptedEnd::EnergyStop {
                        bound: path
                            .near
                            .force_cap
                            .map_or(near_balance::NEAR, |cap| cap.min(near_balance::NEAR)),
                    },
                    largest,
                );
                return Ok(NewtonReport {
                    converged: true,
                    iterations: iteration,
                    residual: largest,
                    energy: state.energy,
                    linear_iterations,
                    positive_steps,
                });
            }
        }
        // Round SOLVE3's diagnostic (`KENOMA_CONSISTENCY`): the step before
        // its tied nodes are placed, for the check below.
        let unplaced = (assembled && !was_reused && super::consistency::wanted())
            .then(|| step.clone());
        // The tied nodes move as the nodes they follow. The slope is
        // unchanged: the residual is zero on them.
        extension.place(&mut step);
        if let Some(unplaced) = unplaced {
            let label = format!(
                "{},{iteration},{kind:?},{largest:e}",
                counters::snapshot().searches
            );
            super::consistency::check(
                system, x, &step, &unplaced, &stiffness, loads, held, &label,
            );
        }
        let curved = match curve.as_mut() {
            Some((direction, curvature)) => {
                extension.place(direction);
                fallback::curvilinear_search(
                    system,
                    x,
                    &step,
                    direction,
                    slope,
                    *curvature,
                    state.energy,
                    &potential,
                )?
            }
            None => None,
        };
        // A step whose length the exact stiffness's model along it says is
        // too short is lengthened to that model's minimum
        // ([`NearBalanceOptions::stretch`]).
        if path.near.stretch
            && largest < near_balance::NEAR
            && assembled
            && matches!(
                kind,
                StepKind::Shifted | StepKind::Positive | StepKind::PositiveCg
            )
        {
            let curvature: f64 = stiffness
                .multiply(&step)
                .iter()
                .zip(&step)
                .map(|(k, d)| k.dot(d))
                .sum();
            if curvature > 0.0 {
                let length = (-slope / curvature).min(near_balance::STRETCH_LIMIT);
                if length > 1.0 {
                    for d in &mut step {
                        *d *= length;
                    }
                    slope *= length;
                    near_balance::count_stretch();
                }
            }
        }
        let trials_before = if path.near.observe {
            counters::snapshot().line_search_trials
        } else {
            0
        };
        // The forces' sum of squares as a second test near the balance
        // ([`NearBalanceOptions::force_merit`]).
        let merit = if path.near.force_merit && newton_kind && largest < near_balance::NEAR {
            merit_line_search(
                system,
                x,
                &step,
                slope,
                state.energy,
                loads,
                held,
                &potential,
                residual.iter().map(Vector3::norm_squared).sum(),
            )?
        } else {
            None
        };
        // Round SOLVE1 ([`EconomyOptions::retry`]): a step of a new factor
        // made with the shift that shrinks with the force is tried only to
        // a short length; if none is accepted the iteration is made again
        // with a larger shift.
        let retry = path.economy.retry.filter(|_| {
            retried < economy::RETRIES && continuing.is_some() && new_factor && solving.is_none()
        });
        // The forces at the shape the plain line search accepted, for the
        // test of [`PathOptions::reuse`] (round SOLVE1: not evaluated again).
        let mut accepted_forces = None;
        let accepted = match (curved, merit) {
            (Some(accepted), _) | (None, Some(accepted)) => Some(accepted),
            (None, None) => line_search(
                system,
                x,
                &step,
                slope,
                state.energy,
                loads,
                &potential,
                path.interpolate,
                path.economy.cubic,
                retry.unwrap_or(MAX_HALVINGS),
                relaxation.as_ref(),
            )?
            .map(|(accepted, forces)| {
                accepted_forces = Some(forces);
                accepted
            }),
        };
        if accepted.is_none() && retry.is_some() {
            counters::count(Counter::Retries);
            retried += 1;
            if fallen_back {
                retry_scale *= economy::RETRY_GROWTH;
            } else {
                // The next attempt starts from this growth times the raise
                // that factorised (the shifts start from a quarter of the
                // raise kept, or from the raise itself with `hold_shift`).
                let quarter = if path.economy.hold_shift {
                    1.0
                } else {
                    SHIFT_GROWTH
                };
                continuation_boost *= economy::RETRY_GROWTH * quarter;
            }
            continue;
        }
        retried = 0;
        retry_scale = 1.0;
        if accepted.is_none() && was_reused {
            // A step of a kept factor that goes nowhere ends the reuse, not
            // the search: the stiffness is assembled here and the iteration
            // made with it (round SOLVE1).
            reuses_left = 0;
            counters::count(Counter::Assemblies);
            state = counters::timed(Counter::AssemblyNanos, || {
                system.evaluate_keeping(x, &mut stiffness, &mut kept)
            })?;
            assembled = true;
            iteration += 1;
            continue;
        }
        let Some((next, scale)) = accepted else {
            // No acceptable step: report the current, unconverged state.
            counters::add(Counter::Iterations, iteration as u64);
            observer.finish(
                iteration,
                x,
                largest,
                SearchEnd::LineSearch,
                options.force_tolerance,
            );
            return Ok(NewtonReport {
                converged: false,
                iterations: iteration,
                residual: largest,
                energy: state.energy,
                linear_iterations,
                positive_steps,
            });
        };
        if path.near.observe {
            observer.stepped(
                kind,
                scale,
                counters::snapshot().line_search_trials - trials_before,
                slope,
                &step,
                (assembled && !was_reused).then_some(&stiffness),
            );
        }
        x.copy_from_slice(&next);
        // Keep rounding from moving the tied nodes off their places.
        extension.place(x);
        if let Some((norm, boundary)) = trust_step.filter(|_| path.fallback.trust) {
            trust_radius.update(norm, boundary, scale);
        }
        if path.diagnose {
            counters::record_step(StepRecord {
                iteration,
                residual: largest,
                scale,
                positive: positive_steps > positive_before,
            });
        }
        if let (Some(shift), Some(size)) = (path.shift, shift_used) {
            if shift.adapt {
                kept_shift = if scale < 1.0 {
                    size * 2.0
                } else if size / SHIFT_GROWTH < SHIFT_DROP * shift.size {
                    0.0
                } else {
                    size / SHIFT_GROWTH
                };
            }
        }
        if new_factor {
            reuses_left = path.reuse;
        }
        if reuses_left > 0 {
            // A step with the kept factor follows if this one has brought
            // the forces down enough ([`PathOptions::reuse`]). Since round
            // SOLVE1 the forces are those the line search evaluated at the
            // shape it accepted, not evaluated again (the tied nodes put
            // back in their places after it may differ from them in the last
            // digit).
            let forces = match accepted_forces.take() {
                Some(forces) => forces,
                None => {
                    counters::count(Counter::ForceEvaluations);
                    system.evaluate(x, None, Curvature::Exact)?
                }
            };
            let (_, next_largest) = free_residual(&forces.gradient, loads, held);
            if next_largest <= REUSE_CONTRACTION * largest {
                reuses_left -= 1;
                state = forces;
                assembled = false;
                reuse_next = true;
                iteration += 1;
                continue;
            }
            reuses_left = 0;
        }
        counters::count(Counter::Assemblies);
        state = if positive_only > 0 {
            // The exact stiffness will not be tried: only the bricks'
            // stiffnesses are kept, for the positive one.
            assembled = false;
            system.evaluate_kept_only(x, &mut kept)?
        } else {
            assembled = true;
            counters::timed(Counter::AssemblyNanos, || {
                system.evaluate_keeping(x, &mut stiffness, &mut kept)
            })?
        };
        iteration += 1;
    }
    // The loop always returns from inside; this value is never produced.
    Ok(NewtonReport {
        converged: false,
        iterations: options.max_iterations,
        residual: f64::NAN,
        energy: state.energy,
        linear_iterations,
        positive_steps,
    })
}

/// [`FallbackOptions::why`]: the diagnosis of a failure of the exact
/// stiffness at `x`, whose bricks' stiffnesses `kept` holds: the bricks
/// examined, and whether the exact stiffness without the terms' curvature,
/// or without the bricks', factorises (`scratch` is overwritten).
#[allow(clippy::too_many_arguments)]
fn examine_failure(
    system: &System<'_>,
    x: &[Vector3<f64>],
    kept: &KeptStiffness,
    direct: &mut Direct,
    held: &[Held],
    largest: f64,
    scratch: &mut BlockMatrix,
) -> Result<FailureRecord, SolidError> {
    // The CUDA back end does not keep the bricks' stiffnesses: they are
    // evaluated on the CPU in this shape for the diagnosis (never on the
    // CPU back end, which keeps them).
    let refreshed;
    let kept = if system.kept_complete(kept) {
        kept
    } else {
        let mut fresh = KeptStiffness::default();
        system.evaluate_kept_only(x, &mut fresh)?;
        refreshed = fresh;
        &refreshed
    };
    let bodies = indefinite::examine(system, x, kept)?;
    let mut factorises_as =
        |filter: EigenFilter, terms: Curvature| -> Result<Option<bool>, SolidError> {
            if !system.stiffness_filtered(x, kept, scratch, filter, terms)? {
                return Ok(None);
            }
            scratch.add_to_diagonal(POSITIVE_SHIFT * scratch.largest_diagonal());
            Ok(Some(direct.factorises(scratch, held)))
        };
    let without_term_curvature = factorises_as(EigenFilter::Keep, Curvature::Positive)?;
    let without_brick_curvature = factorises_as(EigenFilter::Clamp, Curvature::Exact)?;
    Ok(FailureRecord {
        residual: largest,
        bodies,
        without_term_curvature,
        without_brick_curvature,
        ..FailureRecord::default()
    })
}

/// [`FallbackOptions::partial`]: the step of a stiffness whose bricks are
/// clamped only where their smallest eigenvalue is below minus each of
/// [`fallback::PARTIAL_LADDER`]'s fractions of their mean diagonal in
/// turn, the first that factorises; `None` when none does. `matrix` holds
/// the stiffness used, with `continued`'s shift added.
#[allow(clippy::too_many_arguments)]
fn partial_step(
    system: &System<'_>,
    x: &[Vector3<f64>],
    kept: &KeptStiffness,
    direct: &mut Direct,
    matrix: &mut BlockMatrix,
    downhill: &[Vector3<f64>],
    held: &[Held],
    continued: Option<(f64, Option<&[f64]>)>,
) -> Result<Option<Vec<Vector3<f64>>>, SolidError> {
    for fraction in fallback::PARTIAL_LADDER {
        if !system.stiffness_filtered(
            x,
            kept,
            matrix,
            EigenFilter::Partial(fraction),
            Curvature::Positive,
        )? {
            return Ok(None);
        }
        matrix.add_to_diagonal(POSITIVE_SHIFT * matrix.largest_diagonal());
        if let Some((size, weights)) = continued {
            add_shift(matrix, size, weights, held);
        }
        fallback::count(fallback::Work::PartialTries);
        if let Some(step) = direct.step(matrix, downhill, held) {
            fallback::count(fallback::Work::PartialSteps);
            return Ok(Some(step));
        }
    }
    Ok(None)
}

/// [`FallbackOptions::blend`]: the step of `K + t (K₊ − K)`, `K` the exact
/// stiffness and `K₊` the positive one (`positive`, with its small shift),
/// for the smallest `t` of the ladder from [`fallback::blend_start`] up by
/// [`fallback::BLEND_GROWTH`] that factorises; `None` when none below 1
/// does. On success `positive` holds the blended matrix and `last` its `t`.
fn blend_step(
    exact: &BlockMatrix,
    positive: &mut BlockMatrix,
    blended: &mut BlockMatrix,
    direct: &mut Direct,
    downhill: &[Vector3<f64>],
    held: &[Held],
    last: &mut f64,
) -> Option<Vec<Vector3<f64>>> {
    let mut fraction = fallback::blend_start(*last);
    while fraction < 1.0 {
        fallback::blend(exact, positive, fraction, blended);
        fallback::count(fallback::Work::BlendTries);
        if let Some(step) = direct.step(blended, downhill, held) {
            fallback::count(fallback::Work::BlendSteps);
            std::mem::swap(positive, blended);
            *last = fraction;
            return Some(step);
        }
        fraction *= fallback::BLEND_GROWTH;
    }
    *last = 1.0;
    None
}
