//! Counts of the work the tissue's searches do, for measurements that must
//! not depend on how busy the machine is: Newton iterations, factorisations,
//! assemblies of the stiffness, line-search trials (round P3,
//! `docs/plans/accurate-arm-baseline/reports/p1-solver-performance.md`,
//! section P3).
//!
//! The counts are process-wide and only ever added to; a measurement takes a
//! [`snapshot`] before and after the work it wants to count and subtracts
//! them. Counting changes no result: each count is one relaxed atomic
//! addition beside the work it counts. The curvature probes of
//! [`super::newton::PathOptions::diagnose`] are collected here too.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// What is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Counter {
    Searches,
    Iterations,
    /// Factorisations of the exact stiffness tried, and those that failed
    /// (the matrix not positive definite on the free coordinates).
    ExactAttempts,
    ExactFailures,
    /// Steps taken with the positive stiffness.
    PositiveSteps,
    /// Factorisations of the exact stiffness with a shift added
    /// ([`super::newton::Shift`]) tried, and those that failed.
    ShiftedAttempts,
    ShiftedFailures,
    /// Steps taken with a shifted stiffness.
    ShiftedSteps,
    /// Steps taken with a factor kept from an earlier iteration
    /// ([`super::newton::PathOptions::reuse`]).
    ReusedSteps,
    /// Evaluations that assembled the exact stiffness.
    Assemblies,
    /// Formations of the positive stiffness.
    PositiveAssemblies,
    /// Evaluations of the energy and forces alone: line-search trials and
    /// the evaluations after a reused step.
    ForceEvaluations,
    LineSearchTrials,
    /// Symbolic analyses, numeric factorisations tried, and the time spent
    /// in numeric factorisation, in nanoseconds.
    Analyses,
    Factorisations,
    FactorisationNanos,
    /// Round P19: the time spent in the searches' assemblies of the exact
    /// stiffness (with the forces) and in their line-search trials, in
    /// nanoseconds.
    AssemblyNanos,
    TrialNanos,
    /// Round SOLVE1: line-search trials rejected because a brick turned
    /// inside out, and searches whose start shape could not be evaluated
    /// (a brick inside out there).
    InvertedTrials,
    StartFailures,
    /// Round SOLVE1: attempts made again with a larger shift after a short
    /// line search found no step ([`super::economy::EconomyOptions::retry`]).
    Retries,
    /// Round SOLVE2: shifted factorisations not made because a bound on
    /// the stiffness's lowest eigenvalue ruled their shifts out, and the
    /// solves and products with the stiffness that found the bounds
    /// ([`super::shift_ladder`]).
    ShiftsRuledOut,
    CertificateSolves,
    CertificateProducts,
    /// Tangent predictions that turned a brick inside out and were mended
    /// ([`super::economy::EconomyOptions::mend_start`]), and those that
    /// could not be.
    PredictionsMended,
    PredictionsUnmended,
}

const COUNTERS: usize = 26;

static COUNTS: [AtomicU64; COUNTERS] = [const { AtomicU64::new(0) }; COUNTERS];

/// Adds `amount` to `counter`.
pub(crate) fn add(counter: Counter, amount: u64) {
    COUNTS[counter as usize].fetch_add(amount, Ordering::Relaxed);
}

/// Adds one to `counter`.
pub(crate) fn count(counter: Counter) {
    add(counter, 1);
}

/// Runs `work` and adds the time it took, in nanoseconds, to `counter`
/// (round P19). The browser build has no clock and only runs `work`.
pub(crate) fn timed<T>(counter: Counter, work: impl FnOnce() -> T) -> T {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let started = std::time::Instant::now();
        let value = work();
        add(counter, started.elapsed().as_nanos() as u64);
        value
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = counter;
        work()
    }
}

/// The counts at one moment. Subtract two snapshots ([`Counts::since`]) for
/// the work done between them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub searches: u64,
    pub iterations: u64,
    pub exact_attempts: u64,
    pub exact_failures: u64,
    pub positive_steps: u64,
    pub shifted_attempts: u64,
    pub shifted_failures: u64,
    pub shifted_steps: u64,
    pub reused_steps: u64,
    pub assemblies: u64,
    pub positive_assemblies: u64,
    pub force_evaluations: u64,
    pub line_search_trials: u64,
    pub analyses: u64,
    pub factorisations: u64,
    pub factorisation_nanos: u64,
    pub assembly_nanos: u64,
    pub trial_nanos: u64,
    pub inverted_trials: u64,
    pub start_failures: u64,
    pub retries: u64,
    pub shifts_ruled_out: u64,
    pub certificate_solves: u64,
    pub certificate_products: u64,
    pub predictions_mended: u64,
    pub predictions_unmended: u64,
}

/// The counts now.
pub fn snapshot() -> Counts {
    let read = |counter: Counter| COUNTS[counter as usize].load(Ordering::Relaxed);
    Counts {
        searches: read(Counter::Searches),
        iterations: read(Counter::Iterations),
        exact_attempts: read(Counter::ExactAttempts),
        exact_failures: read(Counter::ExactFailures),
        positive_steps: read(Counter::PositiveSteps),
        shifted_attempts: read(Counter::ShiftedAttempts),
        shifted_failures: read(Counter::ShiftedFailures),
        shifted_steps: read(Counter::ShiftedSteps),
        reused_steps: read(Counter::ReusedSteps),
        assemblies: read(Counter::Assemblies),
        positive_assemblies: read(Counter::PositiveAssemblies),
        force_evaluations: read(Counter::ForceEvaluations),
        line_search_trials: read(Counter::LineSearchTrials),
        analyses: read(Counter::Analyses),
        factorisations: read(Counter::Factorisations),
        factorisation_nanos: read(Counter::FactorisationNanos),
        assembly_nanos: read(Counter::AssemblyNanos),
        trial_nanos: read(Counter::TrialNanos),
        inverted_trials: read(Counter::InvertedTrials),
        start_failures: read(Counter::StartFailures),
        retries: read(Counter::Retries),
        shifts_ruled_out: read(Counter::ShiftsRuledOut),
        certificate_solves: read(Counter::CertificateSolves),
        certificate_products: read(Counter::CertificateProducts),
        predictions_mended: read(Counter::PredictionsMended),
        predictions_unmended: read(Counter::PredictionsUnmended),
    }
}

impl Counts {
    /// The work counted between `earlier` and `self`.
    pub fn since(&self, earlier: &Counts) -> Counts {
        Counts {
            searches: self.searches - earlier.searches,
            iterations: self.iterations - earlier.iterations,
            exact_attempts: self.exact_attempts - earlier.exact_attempts,
            exact_failures: self.exact_failures - earlier.exact_failures,
            positive_steps: self.positive_steps - earlier.positive_steps,
            shifted_attempts: self.shifted_attempts - earlier.shifted_attempts,
            shifted_failures: self.shifted_failures - earlier.shifted_failures,
            shifted_steps: self.shifted_steps - earlier.shifted_steps,
            reused_steps: self.reused_steps - earlier.reused_steps,
            assemblies: self.assemblies - earlier.assemblies,
            positive_assemblies: self.positive_assemblies - earlier.positive_assemblies,
            force_evaluations: self.force_evaluations - earlier.force_evaluations,
            line_search_trials: self.line_search_trials - earlier.line_search_trials,
            analyses: self.analyses - earlier.analyses,
            factorisations: self.factorisations - earlier.factorisations,
            factorisation_nanos: self.factorisation_nanos - earlier.factorisation_nanos,
            assembly_nanos: self.assembly_nanos - earlier.assembly_nanos,
            trial_nanos: self.trial_nanos - earlier.trial_nanos,
            inverted_trials: self.inverted_trials - earlier.inverted_trials,
            start_failures: self.start_failures - earlier.start_failures,
            retries: self.retries - earlier.retries,
            shifts_ruled_out: self.shifts_ruled_out - earlier.shifts_ruled_out,
            certificate_solves: self.certificate_solves - earlier.certificate_solves,
            certificate_products: self.certificate_products - earlier.certificate_products,
            predictions_mended: self.predictions_mended - earlier.predictions_mended,
            predictions_unmended: self.predictions_unmended - earlier.predictions_unmended,
        }
    }
}

impl std::fmt::Display for Counts {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "searches {}, iterations {}, exact tried {} (failed {}), positive steps {}, shifted \
             tried {} (failed {}, steps {}), reused steps {}, assemblies {}, positive {}, \
             force-only evaluations {}, line-search trials {} (inside out {}), analyses {}, \
             factorisations {} in {:.2} s; assemblies {:.2} s, line-search trials {:.2} s; \
             searches failed at their start {}, attempts made again with a larger shift {}; \
             shifts ruled out without a factorisation {} (bound solves {}, products {}); \
             predictions mended {} (not mended {})",
            self.searches,
            self.iterations,
            self.exact_attempts,
            self.exact_failures,
            self.positive_steps,
            self.shifted_attempts,
            self.shifted_failures,
            self.shifted_steps,
            self.reused_steps,
            self.assemblies,
            self.positive_assemblies,
            self.force_evaluations,
            self.line_search_trials,
            self.inverted_trials,
            self.analyses,
            self.factorisations,
            self.factorisation_nanos as f64 * 1e-9,
            self.assembly_nanos as f64 * 1e-9,
            self.trial_nanos as f64 * 1e-9,
            self.start_failures,
            self.retries,
            self.shifts_ruled_out,
            self.certificate_solves,
            self.certificate_products,
            self.predictions_mended,
            self.predictions_unmended,
        )
    }
}

/// Where a curvature probe was made ([`super::newton::PathOptions::diagnose`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeKind {
    /// An iteration whose exact stiffness failed to factorise.
    Failure,
    /// A balance the search ended in.
    Balance,
}

/// One curvature probe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Probe {
    pub kind: ProbeKind,
    /// The largest unbalanced force on a free coordinate there, in newtons.
    pub residual: f64,
    /// Whether the exact stiffness factorised there (always false for a
    /// [`ProbeKind::Failure`]).
    pub positive_definite: bool,
    /// The smallest shift `σ` found that makes `K + σI` factorise, in N/m,
    /// to within the probe's resolution: an estimate of the size of the most
    /// negative eigenvalue of the stiffness on the free coordinates. Zero
    /// where the stiffness is positive definite; infinite when no shift
    /// tried was enough.
    pub shift: f64,
    /// Whether the stiffness plus the lumped mass over the square of the
    /// probe's time ([`super::newton::DIAGNOSE_TIME`]) factorises.
    pub cured_by_mass: bool,
}

static PROBES: Mutex<Vec<Probe>> = Mutex::new(Vec::new());

/// Keeps a curvature probe.
pub(crate) fn record(probe: Probe) {
    if let Ok(mut probes) = PROBES.lock() {
        probes.push(probe);
    }
}

/// The curvature probes made since the last call, which forgets them.
pub fn take_probes() -> Vec<Probe> {
    PROBES
        .lock()
        .map(|mut probes| std::mem::take(&mut *probes))
        .unwrap_or_default()
}

/// The size of a matrix's factor in each order, for a measurement
/// ([`super::direct::factor_sizes`], kept by [`take_factor_sizes`] when the
/// searches [diagnose](super::newton::PathOptions::diagnose)).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FactorSizes {
    /// Free coordinates.
    pub free: usize,
    /// Entries of the lower triangle of the matrix on them.
    pub matrix: usize,
    /// Entries of the factor `L` with `faer`'s minimum-degree order and with
    /// the nested-dissection order.
    pub minimum_degree: usize,
    pub nested_dissection: usize,
    /// Free nodes that carry a block outside the matrix's fixed pattern
    /// (contact): the coordinates a factorisation body by body would have
    /// to treat as its interface.
    pub interface_nodes: usize,
}

static SIZES: Mutex<Vec<FactorSizes>> = Mutex::new(Vec::new());

/// Keeps the sizes of one search's factor (made only where there is a
/// direct solver).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) fn record_sizes(sizes: FactorSizes) {
    if let Ok(mut list) = SIZES.lock() {
        list.push(sizes);
    }
}

/// The factor sizes kept since the last call, which forgets them.
pub fn take_factor_sizes() -> Vec<FactorSizes> {
    SIZES
        .lock()
        .map(|mut list| std::mem::take(&mut *list))
        .unwrap_or_default()
}

/// One step of a search, kept when the searches
/// [diagnose](super::newton::PathOptions::diagnose).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepRecord {
    /// The iteration of its search, from 0.
    pub iteration: usize,
    /// The largest unbalanced force before the step, in newtons.
    pub residual: f64,
    /// The fraction of the step the line search took.
    pub scale: f64,
    /// Whether the step came from the positive stiffness.
    pub positive: bool,
}

static STEPS: Mutex<Vec<StepRecord>> = Mutex::new(Vec::new());

/// Keeps the record of one step.
pub(crate) fn record_step(step: StepRecord) {
    if let Ok(mut list) = STEPS.lock() {
        list.push(step);
    }
}

/// The step records kept since the last call, which forgets them.
pub fn take_steps() -> Vec<StepRecord> {
    STEPS
        .lock()
        .map(|mut list| std::mem::take(&mut *list))
        .unwrap_or_default()
}

/// Round SOLVE2: `KENOMA_TERM_PROFILE=1` times each part of the CPU's
/// evaluations (the bricks, and each kind of term), with and without the
/// stiffness, for [`term_profile`]. Off by default; timing changes no
/// result.
pub(crate) fn profiling_terms() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED
        .get_or_init(|| std::env::var("KENOMA_TERM_PROFILE").is_ok_and(|value| value.trim() == "1"))
}

/// Each part's evaluations: its kind, whether with the stiffness, how many
/// and their nanoseconds.
type TermTimes = Vec<(&'static str, bool, u64, u64)>;

static TERM_TIMES: Mutex<TermTimes> = Mutex::new(Vec::new());

/// Adds one evaluation of `kind` taking `nanos` ([`profiling_terms`]).
pub(crate) fn add_term_time(kind: &'static str, with_stiffness: bool, nanos: u64) {
    let Ok(mut times) = TERM_TIMES.lock() else {
        return;
    };
    match times
        .iter_mut()
        .find(|(k, with, _, _)| *k == kind && *with == with_stiffness)
    {
        Some(entry) => {
            entry.2 += 1;
            entry.3 += nanos;
        }
        None => times.push((kind, with_stiffness, 1, nanos)),
    }
}

/// The profile since the last call (`KENOMA_TERM_PROFILE`), one line a
/// part with its share of the time, the largest first; empty when not
/// asked.
pub fn term_profile() -> Vec<String> {
    let Ok(mut times) = TERM_TIMES.lock() else {
        return Vec::new();
    };
    let mut taken = std::mem::take(&mut *times);
    taken.sort_by(|a, b| b.3.cmp(&a.3));
    let total: u64 = taken.iter().map(|entry| entry.3).sum();
    taken
        .iter()
        .map(|(kind, with, count, nanos)| {
            format!(
                "evaluation part {kind} ({}): {count} in {:.2} s, {:.2} ms each, {:.1} %",
                if *with {
                    "with stiffness"
                } else {
                    "forces only"
                },
                *nanos as f64 * 1e-9,
                *nanos as f64 * 1e-6 / (*count).max(1) as f64,
                100.0 * *nanos as f64 / total.max(1) as f64,
            )
        })
        .collect()
}
