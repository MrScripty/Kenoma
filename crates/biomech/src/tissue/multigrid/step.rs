//! The Newton search's steps by the multigrid
//! ([`crate::tissue::newton::LinearSolver`]), and the shadow solves that
//! measure it beside the direct solver without changing the search.
//!
//! **Reuse.** Building a hierarchy costs as much as ten to twenty cycles
//! (`docs/plans/accurate-arm-baseline/reports/p4-multigrid.md`, section 6),
//! and from one Newton iteration to the next the stiffness changes little.
//! So a hierarchy is kept ([`Reuse`]) and used as the preconditioner of
//! later systems with the same held coordinates, while the conjugate
//! gradients always work on the current matrix: the answer is that of the
//! current system to the same tolerance, only the number of iterations
//! depends on how old the preconditioner is. A hierarchy is built afresh
//! when there is none, when the held coordinates change, when a solve
//! takes more than twice the iterations (plus ten) of the first solve with
//! it, or when it stops being positive. One built from a matrix whose solve
//! met negative curvature is not kept.

use nalgebra::Vector3;

use super::csr::Csr;
use super::hierarchy::{Hierarchy, MultigridOptions};
use super::krylov::{self, KrylovReport};
use super::record::{self, SolveRecord};
use super::{flatten, stiffness_hierarchy, unflatten};
use crate::tissue::sparse::{BlockMatrix, Held};

/// Most conjugate-gradient iterations of one step: a multigrid that has not
/// converged in this many cycles is not going to be competitive, and the
/// step is taken (or, in the shadow mode, logged) as it stands.
pub(crate) const MAX_ITERATIONS: usize = 1000;

/// A kept hierarchy is rebuilt once a solve with it takes more than this
/// many times the iterations of the first solve with it ...
const STALE_RATIO: usize = 2;
/// ... plus this many.
const STALE_MARGIN: usize = 10;

/// The hierarchy a search keeps for its next steps (see the module).
#[derive(Default)]
pub struct Reuse {
    hierarchy: Option<Hierarchy>,
    held: Vec<Held>,
    /// Iterations of the first solve with the kept hierarchy.
    first: usize,
}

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

/// One linear system of a Newton step.
pub(crate) struct System<'a> {
    pub matrix: &'a BlockMatrix,
    pub rhs: &'a [Vector3<f64>],
    pub held: &'a [Held],
    /// Node positions, for the rigid motions.
    pub positions: &'a [Vector3<f64>],
    /// Relative tolerance of the solve.
    pub tolerance: f64,
    pub max_iterations: usize,
    /// The matrix is the positive stiffness, not the exact one.
    pub positive: bool,
}

/// Solves `K d = b` by multigrid-preconditioned conjugate gradients,
/// logging the solve ([`record`]). `None` when no hierarchy can be built,
/// and, for the exact stiffness, when the iteration meets negative
/// curvature: the search then turns to the positive stiffness, as it does
/// when the factorisation fails. For the positive stiffness a truncated
/// iteration still gives a direction downhill and is returned.
pub(crate) fn step(
    reuse: &mut Reuse,
    system: &System<'_>,
) -> Option<(Vec<Vector3<f64>>, KrylovReport)> {
    let (found, entry) = solve_logged(reuse, system);
    record::push(entry);
    let (step, report) = found?;
    (system.positive || !report.truncated).then_some((step, report))
}

/// The multigrid solve of a system the search solved directly, logged with
/// the direct solve's time `direct_seconds` and its answer `direct` (`None`
/// when the factorisation failed), and not used.
pub(crate) fn shadow(
    reuse: &mut Reuse,
    system: &System<'_>,
    direct: Option<&[Vector3<f64>]>,
    direct_seconds: f64,
) {
    let (found, mut entry) = solve_logged(reuse, system);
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
    reuse: &mut Reuse,
    system: &System<'_>,
) -> (Option<(Vec<Vector3<f64>>, KrylovReport)>, SolveRecord) {
    let held = system.held;
    let mut entry = SolveRecord {
        coordinates: held.iter().flatten().filter(|&&flag| !flag).count(),
        positive: system.positive,
        tolerance: system.tolerance,
        ..SolveRecord::default()
    };
    let clock = Clock::start();
    let a = Csr::from_blocks(system.matrix, held);
    let b = flatten(system.rhs, held);
    let kept = reuse.hierarchy.is_some()
        && reuse.held == held
        && reuse.hierarchy.as_ref().map(Hierarchy::size) == Some(a.rows());
    entry.reused = kept;
    if !kept && !build(reuse, system, &mut entry) {
        entry.setup_seconds = clock.seconds();
        return (None, entry);
    }
    entry.setup_seconds = clock.seconds();
    let clock = Clock::start();
    let (mut x, mut report) = iterate(reuse, &a, &b, system);
    if kept && report.preconditioner_failed {
        // The kept hierarchy is no longer positive for this matrix: build
        // one for it and solve again.
        entry.reused = false;
        let rebuilt = Clock::start();
        let built = build(reuse, system, &mut entry);
        entry.setup_seconds += rebuilt.seconds();
        if !built {
            entry.solve_seconds = clock.seconds();
            return (None, entry);
        }
        (x, report) = iterate(reuse, &a, &b, system);
    }
    entry.solve_seconds = clock.seconds();
    if entry.reused {
        if report.iterations > STALE_RATIO * reuse.first + STALE_MARGIN {
            reuse.hierarchy = None;
        }
    } else if report.truncated {
        // Built from a matrix with negative curvature: not kept.
        reuse.hierarchy = None;
    } else {
        reuse.first = report.iterations;
    }
    if let Some(hierarchy) = &reuse.hierarchy {
        let complexity = hierarchy.complexity();
        entry.levels = complexity.sizes.len();
        entry.operator_complexity = complexity.operator_complexity;
        entry.cycle_flops = complexity.cycle_flops;
        entry.bytes = complexity.bytes;
    }
    entry.nonzeros = a.nonzeros();
    entry.iterations = report.iterations;
    entry.relative_residual = report.relative_residual;
    entry.truncated = report.truncated;
    entry.converged = report.converged;
    (Some((unflatten(&x), report)), entry)
}

/// Builds a hierarchy for the system's matrix into `reuse`; false, with the
/// error logged, when it cannot be built.
fn build(reuse: &mut Reuse, system: &System<'_>, entry: &mut SolveRecord) -> bool {
    match stiffness_hierarchy(
        system.matrix,
        system.held,
        system.positions,
        &MultigridOptions::default(),
    ) {
        Ok(hierarchy) => {
            reuse.hierarchy = Some(hierarchy);
            reuse.held = system.held.to_vec();
            true
        }
        Err(error) => {
            reuse.hierarchy = None;
            entry.setup_error = Some(error.to_string());
            false
        }
    }
}

/// Conjugate gradients on `a` preconditioned by the kept hierarchy.
fn iterate(reuse: &Reuse, a: &Csr, b: &[f64], system: &System<'_>) -> (Vec<f64>, KrylovReport) {
    let Some(hierarchy) = &reuse.hierarchy else {
        return (
            vec![0.0; b.len()],
            KrylovReport {
                iterations: 0,
                relative_residual: 1.0,
                truncated: true,
                preconditioner_failed: true,
                converged: false,
            },
        );
    };
    let precondition = |r: &[f64], z: &mut [f64]| hierarchy.apply(r, z);
    krylov::conjugate_gradient(
        a,
        b,
        &precondition,
        system.tolerance,
        system.max_iterations.min(MAX_ITERATIONS),
    )
}
