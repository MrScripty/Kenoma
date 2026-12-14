//! Lane V1 (XR1's proposal K2): an audit of the balances the CUDA back end
//! accepts, by the CPU's code, when `KENOMA_CUDA_AUDIT=1`. Off by default.
//!
//! A search on the card accepts a shape in one of two ways
//! ([`super::newton`]):
//!
//! - **balanced**: its largest unbalanced force on a free coordinate is
//!   within the search's force tolerance (10 mN on the arm), as the card
//!   evaluated it;
//! - **energy stop** ([`super::near_balance::NearBalanceOptions::energy_stop`]):
//!   the force is below [`super::near_balance::NEAR`] (1 N) and the next
//!   Newton step promises less energy than the stop asks for.
//!
//! With the audit on, the accepted shape is evaluated once more by the
//! CPU's code ([`System::evaluate_on_cpu`]: the same system, so the same
//! time step's history, its inertia, viscosity and Prony state), the same
//! loads and held coordinates are applied, and the force part of the same
//! test is made in the reference arithmetic: within the tolerance for a
//! balanced end, below the near-balance force (and the stop's cap, when it
//! has one) for an energy stop. The energy part of an energy stop needs the
//! step, so it is not repeated; the CPU's force is compared with the
//! card's instead. Each audit prints one line to standard error,
//! `cuda audit:`, the end, `pass` or `FAIL`, the CPU's largest force, the
//! card's, their difference, the bound and the time the CPU's evaluation
//! took; [`summary`] gives the totals so far.
//!
//! The audit reads the shape and changes nothing the search uses: the
//! search's state, its factor and its counts are untouched, so the card's
//! path is the same with the audit on or off. On the CPU back end it does
//! nothing (the search's own evaluation is already the CPU's).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

use nalgebra::Vector3;

use super::sparse::Held;
use super::system::System;

/// The variable that turns the audit on (`1`, `on` or `yes`).
pub const AUDIT_VARIABLE: &str = "KENOMA_CUDA_AUDIT";

static AUDITS: AtomicU64 = AtomicU64::new(0);
static ENERGY_STOPS: AtomicU64 = AtomicU64::new(0);
static FAILURES: AtomicU64 = AtomicU64::new(0);
static ERRORS: AtomicU64 = AtomicU64::new(0);
/// The largest CPU-evaluated force at a balanced end so far, as the bits
/// of a non-negative `f64` (whose order is the bits' order).
static WORST_BALANCED: AtomicU64 = AtomicU64::new(0);
/// The largest CPU-evaluated force at an energy stop so far.
static WORST_STOP: AtomicU64 = AtomicU64::new(0);
/// The largest difference between the CPU's and the card's force.
static WORST_DIFFERENCE: AtomicU64 = AtomicU64::new(0);
static NANOS: AtomicU64 = AtomicU64::new(0);

/// How the search on the card accepted the shape audited.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum AcceptedEnd {
    /// The force test was met: the tested force within `tolerance`.
    Balanced { tolerance: f64 },
    /// The energy stop: the largest force below `bound`.
    EnergyStop { bound: f64 },
}

/// The audits made so far in this process.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AuditSummary {
    /// Accepted shapes evaluated again on the CPU.
    pub audits: u64,
    /// Of those, the energy stops.
    pub energy_stops: u64,
    /// Those whose CPU-evaluated force failed the force part of the test
    /// the card applied.
    pub failures: u64,
    /// Those the CPU could not evaluate (a brick inside out in its
    /// arithmetic, for example); each is also a failure.
    pub errors: u64,
    /// The largest CPU-evaluated force on a free coordinate at a balanced
    /// end, in newtons.
    pub worst_balanced: f64,
    /// The same at an energy stop.
    pub worst_energy_stop: f64,
    /// The largest difference between the CPU's largest force and the
    /// card's at the same shape, in newtons.
    pub worst_difference: f64,
    /// The CPU's time in the audits, in seconds.
    pub seconds: f64,
}

/// Whether the audit is on: `KENOMA_CUDA_AUDIT` set and the CUDA back end
/// selected.
pub fn enabled() -> bool {
    static WANTED: OnceLock<bool> = OnceLock::new();
    *WANTED.get_or_init(|| {
        std::env::var(AUDIT_VARIABLE).is_ok_and(|value| matches!(value.trim(), "1" | "on" | "yes"))
    }) && super::backend::selected() == super::backend::SolverBackend::Cuda
}

/// The audits so far in this process.
pub fn summary() -> AuditSummary {
    let load = |value: &AtomicU64| f64::from_bits(value.load(Ordering::Relaxed));
    AuditSummary {
        audits: AUDITS.load(Ordering::Relaxed),
        energy_stops: ENERGY_STOPS.load(Ordering::Relaxed),
        failures: FAILURES.load(Ordering::Relaxed),
        errors: ERRORS.load(Ordering::Relaxed),
        worst_balanced: load(&WORST_BALANCED),
        worst_energy_stop: load(&WORST_STOP),
        worst_difference: load(&WORST_DIFFERENCE),
        seconds: NANOS.load(Ordering::Relaxed) as f64 * 1e-9,
    }
}

/// The search's balance test, as [`super::newton`] makes it: the largest
/// unbalanced force on a free coordinate, and the value tested (the same,
/// or scaled by each node's share of the tolerance when `shares` is given).
fn tested_force(
    gradient: &[Vector3<f64>],
    loads: &[Vector3<f64>],
    held: &[Held],
    shares: Option<&[f64]>,
) -> (f64, f64) {
    let mut largest: f64 = 0.0;
    let mut tested: f64 = 0.0;
    for (index, ((g, load), flags)) in gradient.iter().zip(loads).zip(held).enumerate() {
        let mut node: f64 = 0.0;
        for (axis, &flag) in flags.iter().enumerate() {
            if !flag {
                node = node.max((g[axis] - load[axis]).abs());
            }
        }
        largest = largest.max(node);
        let share = shares.and_then(|shares| shares.get(index)).copied();
        tested = tested.max(share.map_or(node, |share| node / share));
    }
    (largest, tested)
}

/// Audits the shape `x` the search accepted (`end`; the card's largest
/// force there `card_largest`), with the search's `loads`, `held` flags and
/// `shares`. Does nothing unless [`enabled`] and the system is evaluated
/// on the device.
pub(super) fn accepted(
    system: &System<'_>,
    x: &[Vector3<f64>],
    loads: &[Vector3<f64>],
    held: &[Held],
    shares: Option<&[f64]>,
    end: AcceptedEnd,
    card_largest: f64,
) {
    if !enabled() || !system.evaluated_on_device() {
        return;
    }
    let started = Instant::now();
    let evaluated = system.evaluate_on_cpu(x);
    let nanos = started.elapsed().as_nanos() as u64;
    NANOS.fetch_add(nanos, Ordering::Relaxed);
    AUDITS.fetch_add(1, Ordering::Relaxed);
    let milliseconds = nanos as f64 * 1e-6;
    let (label, bound) = match end {
        AcceptedEnd::Balanced { tolerance } => ("balanced", tolerance),
        AcceptedEnd::EnergyStop { bound } => {
            ENERGY_STOPS.fetch_add(1, Ordering::Relaxed);
            ("energy stop", bound)
        }
    };
    match evaluated {
        Ok(evaluation) => {
            let (largest, tested) = tested_force(&evaluation.gradient, loads, held, shares);
            let pass = match end {
                AcceptedEnd::Balanced { tolerance } => tested <= tolerance,
                AcceptedEnd::EnergyStop { bound } => largest < bound,
            };
            if !pass {
                FAILURES.fetch_add(1, Ordering::Relaxed);
            }
            let worst = match end {
                AcceptedEnd::Balanced { .. } => &WORST_BALANCED,
                AcceptedEnd::EnergyStop { .. } => &WORST_STOP,
            };
            worst.fetch_max(largest.to_bits(), Ordering::Relaxed);
            let difference = (largest - card_largest).abs();
            WORST_DIFFERENCE.fetch_max(difference.to_bits(), Ordering::Relaxed);
            eprintln!(
                "cuda audit: {label} {} cpu {largest:.6e} N (tested {tested:.6e}), card \
                 {card_largest:.6e} N, difference {difference:.3e} N, bound {bound:.3e} N, \
                 cpu {milliseconds:.1} ms",
                if pass { "pass" } else { "FAIL" },
            );
        }
        Err(error) => {
            FAILURES.fetch_add(1, Ordering::Relaxed);
            ERRORS.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "cuda audit: {label} FAIL the CPU could not evaluate the card's shape ({error}); \
                 card {card_largest:.6e} N, bound {bound:.3e} N, cpu {milliseconds:.1} ms"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_skips_held_coordinates_and_subtracts_the_loads() {
        let gradient = [Vector3::new(1.0, -3.0, 0.5), Vector3::new(0.2, 0.0, 9.0)];
        let loads = [Vector3::new(0.5, 0.0, 0.0), Vector3::zeros()];
        let held = [[false, true, false], [false, false, true]];
        let (largest, tested) = tested_force(&gradient, &loads, &held, None);
        assert_eq!(largest, 0.5);
        assert_eq!(tested, 0.5);
        let (_, scaled) = tested_force(&gradient, &loads, &held, Some(&[2.0, 0.1]));
        assert!((scaled - 2.0).abs() < 1e-15);
    }

    #[test]
    fn the_audit_is_off_on_the_cpu() {
        // The CPU back end is the default; the audit never runs there.
        if super::super::backend::selected() == super::super::backend::SolverBackend::Cpu {
            assert!(!enabled());
        }
    }
}
