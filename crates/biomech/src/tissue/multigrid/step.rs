//! The Newton search's steps by the multigrid
//! ([`crate::tissue::newton::LinearSolver`]), and the shadow solves that
//! measure it beside the direct solver without changing the search.

use nalgebra::Vector3;

use super::hierarchy::MultigridOptions;
use super::krylov::KrylovReport;
use super::record::{self, SolveRecord};
use super::{solve, stiffness_hierarchy};
use crate::tissue::sparse::{BlockMatrix, Held};

/// Most conjugate-gradient iterations of one step: a multigrid that has not
/// converged in this many cycles is not going to be competitive, and the
/// step is taken (or, in the shadow mode, logged) as it stands.
pub(crate) const MAX_ITERATIONS: usize = 1000;

/// A wall clock where the build has one (not in the browser, where
/// `std::time::Instant` is unavailable): only the log uses it.
struct Clock {
    #[cfg(not(target_arch = "wasm32"))]
    start: std::time::Instant,
}

impl Clock {
    fn start() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            start: std::time::Instant::now(),
        }
    }

    fn seconds(&self) -> f64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.start.elapsed().as_secs_f64()
        }
        #[cfg(target_arch = "wasm32")]
        {
            0.0
        }
    }
}

/// Starts timing a direct solve for [`shadow`].
pub(crate) fn clock() -> impl FnOnce() -> f64 {
    let clock = Clock::start();
    move || clock.seconds()
}

/// Solves `K d = b` by multigrid-preconditioned conjugate gradients to the
/// relative `tolerance`, logging the solve ([`record`]). `None` when the
/// hierarchy cannot be built, and, for the exact stiffness (`positive`
/// false), when the iteration meets negative curvature: the search then
/// turns to the positive stiffness, as it does when the factorisation
/// fails. For the positive stiffness a truncated iteration still gives a
/// direction downhill and is returned.
pub(crate) fn step(
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
    positions: &[Vector3<f64>],
    tolerance: f64,
    max_iterations: usize,
    positive: bool,
) -> Option<(Vec<Vector3<f64>>, KrylovReport)> {
    let (found, mut entry) = solve_logged(
        matrix,
        rhs,
        held,
        positions,
        tolerance,
        max_iterations,
        positive,
    );
    entry.direct_seconds = None;
    record::push(entry);
    let (step, report) = found?;
    (positive || !report.truncated).then_some((step, report))
}

/// The multigrid solve of a system the search solved directly, logged with
/// the direct solve's time `direct_seconds` and its answer `direct` (`None`
/// when the factorisation failed), and not used.
#[allow(clippy::too_many_arguments)]
pub(crate) fn shadow(
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
    positions: &[Vector3<f64>],
    tolerance: f64,
    max_iterations: usize,
    positive: bool,
    direct: Option<&[Vector3<f64>]>,
    direct_seconds: f64,
) {
    let (found, mut entry) = solve_logged(
        matrix,
        rhs,
        held,
        positions,
        tolerance,
        max_iterations,
        positive,
    );
    entry.direct_seconds = Some(direct_seconds);
    entry.direct_succeeded = Some(direct.is_some());
    if let (Some((step, _)), Some(direct)) = (&found, direct) {
        let (mut num, mut den) = (0.0, 0.0);
        for (a, b) in step.iter().zip(direct) {
            num += (a - b).norm_squared();
            den += b.norm_squared();
        }
        entry.difference_from_direct = Some((num / den.max(f64::MIN_POSITIVE)).sqrt());
    }
    record::push(entry);
}

#[allow(clippy::type_complexity)]
fn solve_logged(
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
    positions: &[Vector3<f64>],
    tolerance: f64,
    max_iterations: usize,
    positive: bool,
) -> (Option<(Vec<Vector3<f64>>, KrylovReport)>, SolveRecord) {
    let coordinates = held.iter().flatten().filter(|&&flag| !flag).count();
    let mut entry = SolveRecord {
        coordinates,
        positive,
        tolerance,
        ..SolveRecord::default()
    };
    let clock = Clock::start();
    let hierarchy = stiffness_hierarchy(matrix, held, positions, &MultigridOptions::default());
    entry.setup_seconds = clock.seconds();
    let hierarchy = match hierarchy {
        Ok(hierarchy) => hierarchy,
        Err(error) => {
            entry.setup_error = Some(error.to_string());
            return (None, entry);
        }
    };
    let complexity = hierarchy.complexity();
    entry.levels = complexity.sizes.len();
    entry.operator_complexity = complexity.operator_complexity;
    entry.cycle_flops = complexity.cycle_flops;
    entry.bytes = complexity.bytes;
    entry.nonzeros = complexity.nonzeros.first().copied().unwrap_or(0);
    let clock = Clock::start();
    let (step, report) = solve(
        &hierarchy,
        rhs,
        held,
        tolerance,
        max_iterations.min(MAX_ITERATIONS),
    );
    entry.solve_seconds = clock.seconds();
    entry.iterations = report.iterations;
    entry.relative_residual = report.relative_residual;
    entry.truncated = report.truncated;
    entry.converged = report.converged;
    (Some((step, report)), entry)
}
