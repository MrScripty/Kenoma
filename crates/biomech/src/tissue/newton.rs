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

use super::multigrid::forcing::Forcing;
use super::multigrid::step as multigrid_step;
use super::solid::{Curvature, NewtonOptions, NewtonReport, SolidError};
use super::sparse::{conjugate_gradient, BlockMatrix, Held};
use super::system::{EigenFilter, KeptStiffness, System};

/// Diagonal added to the positive stiffness, as a fraction of its largest
/// diagonal entry: keeps the factorisation defined when the removal of
/// negative curvature leaves zero eigenvalues.
const POSITIVE_SHIFT: f64 = 1e-9;

/// Halvings of the step the line search tries before giving up.
const MAX_HALVINGS: usize = 40;

/// Fraction of the decrease predicted by the slope that a step must achieve
/// to be accepted (the Armijo condition).
const SUFFICIENT_DECREASE: f64 = 1e-4;

/// Rounding error allowed for in the potential, as a fraction of its size:
/// a few thousand units in the last place, for a sum over thousands of
/// element energies that largely cancel.
const POTENTIAL_RESOLUTION: f64 = 1e-12;

/// When the potential cannot resolve a step, the step is accepted if the
/// slope along it is at most this fraction of the slope at the start. A full
/// Newton step near the answer takes the slope to almost nothing.
const SLOPE_REDUCTION: f64 = 0.5;

/// The direct solver of one search, which analyses a matrix pattern once
/// and reuses the analysis for as long as the pattern stays the same.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct Direct {
    solver: Option<super::direct::DirectSolver>,
    /// The last factor a step was solved with, when asked to keep it
    /// ([`PathOptions::predictor`]).
    last: Option<super::direct::Factor>,
    keep_last: bool,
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
        let reusable = self
            .solver
            .as_ref()
            .is_some_and(|solver| solver.matches(matrix, held));
        if !reusable {
            self.solver = super::direct::DirectSolver::analyse(matrix, held);
        }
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

    /// A step solved with the last factor kept, if one is.
    fn predicted(&mut self, rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> {
        self.last.as_ref()?.solve(rhs)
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    /// How each step's linear system is solved.
    pub linear_solver: LinearSolver,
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
    reuse: &mut multigrid_step::Reuse,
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
        reuse,
        &multigrid_step::System {
            matrix,
            rhs,
            held,
            positions: x,
            tolerance,
            max_iterations: options.max_linear_iterations,
            positive,
        },
        step.as_deref(),
        seconds,
    );
    step
}

/// The backtracking line search on the total potential along `step` from
/// `x`, whose stored energy is `energy` and whose potential falls along the
/// step at `slope`: the accepted shape, or `None` when no step is
/// acceptable.
fn line_search(
    system: &System<'_>,
    x: &[Vector3<f64>],
    step: &[Vector3<f64>],
    slope: f64,
    energy: f64,
    loads: &[Vector3<f64>],
    potential: &dyn Fn(f64, &[Vector3<f64>]) -> f64,
) -> Result<Option<Vec<Vector3<f64>>>, SolidError> {
    let start = potential(energy, x);
    // Close to equilibrium the decrease in potential falls below what
    // floating-point arithmetic can resolve; allow for that rounding.
    let size = start.abs().max(energy.abs());
    let noise = 8.0 * f64::EPSILON * size;
    let resolution = POTENTIAL_RESOLUTION * size;
    let mut scale = 1.0;
    for _ in 0..MAX_HALVINGS {
        let trial: Vec<Vector3<f64>> = x.iter().zip(step).map(|(p, d)| p + d * scale).collect();
        match system.evaluate(&trial, None, Curvature::Exact) {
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
                    return Ok(Some(trial));
                }
                scale *= 0.5;
            }
            Err(SolidError::Deformation { .. }) => scale *= 0.5,
            Err(error) => return Err(error),
        }
    }
    Ok(None)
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
    if let Some(next) = line_search(system, x, &step, slope, state.energy, loads, potential)? {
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
    /// The multigrid hierarchy kept for the next steps
    /// ([`LinearSolver::Multigrid`]).
    multigrid: multigrid_step::Reuse,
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
        system.evaluate_keeping(x, &mut stiffness, &mut kept)?;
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
    let mut stiffness = system.stiffness_pattern();
    let mut positive_stiffness = system.stiffness_pattern();
    let direct = &mut factorisation.direct;
    let reuse = &mut factorisation.multigrid;
    direct.keep_last(path.predictor);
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
    let mut state = system.evaluate_keeping(x, &mut stiffness, &mut kept)?;
    for iteration in 0..=options.max_iterations {
        let (residual, largest) = free_residual(&state.gradient, loads, held);
        if largest <= options.force_tolerance || iteration == options.max_iterations {
            return Ok(NewtonReport {
                converged: largest <= options.force_tolerance,
                iterations: iteration,
                residual: largest,
                energy: state.energy,
                linear_iterations,
                positive_steps,
            });
        }
        let downhill: Vec<Vector3<f64>> = residual.iter().map(|r| -r).collect();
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
        let exact = if positive_only > 0 {
            positive_only -= 1;
            None
        } else {
            let exact = match path.linear_solver {
                LinearSolver::Multigrid => multigrid_step::step(
                    reuse,
                    &multigrid_step::System {
                        matrix: &stiffness,
                        rhs: &downhill,
                        held,
                        positions: x,
                        tolerance: forced,
                        max_iterations: options.max_linear_iterations,
                        positive: false,
                    },
                )
                .map(|(step, report)| {
                    linear_iterations += report.iterations;
                    step
                }),
                _ => direct_step_shadowed(
                    direct, reuse, &stiffness, &downhill, held, x, forced, options, path, false,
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
                positive_only = path.positive_steps_after_failure;
            }
            exact
        };
        let mut step = match exact {
            Some(step) => step,
            None => {
                positive_steps += 1;
                system.positive_stiffness_filtered(x, &kept, &mut positive_stiffness, filter)?;
                positive_stiffness
                    .add_to_diagonal(POSITIVE_SHIFT * positive_stiffness.largest_diagonal());
                let solved = match path.linear_solver {
                    LinearSolver::Multigrid => multigrid_step::step(
                        reuse,
                        &multigrid_step::System {
                            matrix: &positive_stiffness,
                            rhs: &downhill,
                            held,
                            positions: x,
                            tolerance: forced,
                            max_iterations: options.max_linear_iterations,
                            positive: true,
                        },
                    )
                    .map(|(step, report)| {
                        linear_iterations += report.iterations;
                        step
                    })
                    .or_else(|| direct.step(&positive_stiffness, &downhill, held)),
                    _ => direct_step_shadowed(
                        direct,
                        reuse,
                        &positive_stiffness,
                        &downhill,
                        held,
                        x,
                        forced,
                        options,
                        path,
                        true,
                    ),
                };
                match solved {
                    Some(step) => step,
                    None => {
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
        let mut slope: f64 = residual.iter().zip(&step).map(|(r, d)| r.dot(d)).sum();
        if slope.is_nan() || slope >= 0.0 {
            // Not a descent direction: fall back to steepest descent.
            step = downhill;
            slope = -residual.iter().map(Vector3::norm_squared).sum::<f64>();
        }
        // The tied nodes move as the nodes they follow. The slope is
        // unchanged: the residual is zero on them.
        extension.place(&mut step);
        let accepted = line_search(system, x, &step, slope, state.energy, loads, &potential)?;
        let Some(next) = accepted else {
            // No acceptable step: report the current, unconverged state.
            return Ok(NewtonReport {
                converged: false,
                iterations: iteration,
                residual: largest,
                energy: state.energy,
                linear_iterations,
                positive_steps,
            });
        };
        x.copy_from_slice(&next);
        // Keep rounding from moving the tied nodes off their places.
        extension.place(x);
        state = if positive_only > 0 {
            // The exact stiffness will not be tried: only the bricks'
            // stiffnesses are kept, for the positive one.
            system.evaluate_kept_only(x, &mut kept)?
        } else {
            system.evaluate_keeping(x, &mut stiffness, &mut kept)?
        };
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
