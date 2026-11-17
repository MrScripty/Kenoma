//! A log of the multigrid solves made inside Newton searches, for
//! measurement: how many cycles each took, what each cost in counted
//! operations, and, in the shadow mode
//! ([`crate::tissue::newton::LinearSolver::MultigridShadow`]), how far its
//! answer was from the direct solver's and how long each took. Nothing
//! reads the log but the caller of [`take`], so it cannot change a result.

use std::sync::Mutex;

/// One linear solve.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SolveRecord {
    /// Free coordinates of the system.
    pub coordinates: usize,
    /// The hierarchy was kept from an earlier system, not built for this one.
    pub reused: bool,
    /// The matrix was the positive stiffness, not the exact one.
    pub positive: bool,
    /// Relative tolerance asked for.
    pub tolerance: f64,
    /// Why the hierarchy could not be built, if it could not.
    pub setup_error: Option<String>,
    /// Conjugate-gradient iterations (one V-cycle each, and one more).
    pub iterations: usize,
    pub relative_residual: f64,
    pub truncated: bool,
    pub converged: bool,
    /// Levels, operator complexity, flops per cycle and bytes held.
    pub levels: usize,
    pub operator_complexity: f64,
    pub cycle_flops: f64,
    pub bytes: usize,
    /// Stored entries of the finest matrix.
    pub nonzeros: usize,
    /// Wall-clock seconds of the setup and of the iteration.
    pub setup_seconds: f64,
    pub solve_seconds: f64,
    /// Shadow mode: the direct solve's seconds (with its analysis when it
    /// was redone), whether it succeeded, and the multigrid answer's
    /// distance from it over the direct answer's size (Euclidean).
    pub direct_seconds: Option<f64>,
    pub direct_succeeded: Option<bool>,
    pub difference_from_direct: Option<f64>,
}

static RECORDS: Mutex<Vec<SolveRecord>> = Mutex::new(Vec::new());

/// Adds a record to the log.
pub fn push(record: SolveRecord) {
    match RECORDS.lock() {
        Ok(mut records) => records.push(record),
        Err(poisoned) => poisoned.into_inner().push(record),
    }
}

/// Takes every record logged so far, emptying the log.
pub fn take() -> Vec<SolveRecord> {
    match RECORDS.lock() {
        Ok(mut records) => std::mem::take(&mut *records),
        Err(poisoned) => std::mem::take(&mut *poisoned.into_inner()),
    }
}
