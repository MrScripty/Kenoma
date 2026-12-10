//! Wall time of the host's phases of a solve, for lane GPU6's profile of
//! the work the host does between and around the GPU's (the planning of a
//! step, the renewal of held pairings, the searches, the pressure updates,
//! and inside a device evaluation the parts the host does alone).
//!
//! Like [`super::counters`], the times are process-wide and only ever added
//! to; a measurement reads [`describe`] before and after the work it wants.
//! Timing changes no result: each phase is one clock read at each end and
//! one relaxed atomic addition. The browser build has no clock and only runs
//! the work.

use std::sync::atomic::{AtomicU64, Ordering};

/// A phase of the host's work. Phases may nest (a search holds its
/// evaluations), so they are not summed. The device's phases are timed only
/// by the CUDA back end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(all(feature = "cuda", not(target_arch = "wasm32"))),
    allow(dead_code)
)]
pub(crate) enum Phase {
    /// The held planes and multipliers taken at the start of a solve
    /// (`CoupledTissue::take_planes`, or the lagged update).
    Planes,
    /// The held pairings of interfaces, layer slides and pair laws renewed
    /// at the start of a solve.
    Holds,
    /// A solve's systems built: each group's terms, its system, its bound
    /// targets and its first guess (with the bound predictor).
    Setup,
    /// The Newton searches themselves, with the carried moves after a
    /// failed first search (each holds its assemblies, factorisations and
    /// line-search trials).
    Searches,
    /// The pressure updates between searches: each group evaluated, the
    /// gaps read and the planes frozen again (not the searches after them).
    PressureUpdates,
    /// One evaluation on the device, whole (bricks, contact, the host's
    /// terms and the sums).
    DeviceEvaluation,
    /// Inside it, before the bricks' responses: positions flattened, the
    /// bodies' checks, the inverted-brick check, the laws' inputs and the
    /// volume laws.
    DevicePrepare,
    /// Inside it, after the responses: the bricks' energies and the
    /// aggregates' vectors summed, the terms' energies and forces added.
    DeviceSums,
    /// Inside the device's preparation, the host's plan of the pressing
    /// contact items (`HostContacts::plan`).
    ContactPlan,
    /// Inside the held planes and the pressure updates (lane GPU8): the
    /// groups' contact terms and systems built.
    UpdateTerms,
    /// Inside them: the groups' energies evaluated before and after.
    UpdateEnergies,
    /// Inside them: the contact terms' gaps read and their planes frozen.
    UpdateGaps,
}

const PHASES: usize = 12;

const NAMES: [&str; PHASES] = [
    "planes",
    "holds",
    "setup",
    "searches",
    "pressure updates",
    "device evaluations",
    "device prepare",
    "device sums",
    "contact plans",
    "update terms",
    "update energies",
    "update gaps",
];

static NANOS: [AtomicU64; PHASES] = [const { AtomicU64::new(0) }; PHASES];
static COUNTS: [AtomicU64; PHASES] = [const { AtomicU64::new(0) }; PHASES];

/// Runs `work` and adds its wall time to `phase`.
pub(crate) fn timed<T>(phase: Phase, work: impl FnOnce() -> T) -> T {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let started = std::time::Instant::now();
        let value = work();
        add(phase, started);
        value
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = phase;
        work()
    }
}

/// Adds the time since `started` to `phase`, once.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn add(phase: Phase, started: std::time::Instant) {
    let index = phase as usize;
    if let (Some(nanos), Some(count)) = (NANOS.get(index), COUNTS.get(index)) {
        nanos.fetch_add(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
        count.fetch_add(1, Ordering::Relaxed);
    }
}

/// Each phase's count and seconds so far, in [`Phase`]'s order.
pub fn snapshot() -> [(u64, f64); PHASES] {
    std::array::from_fn(|index| {
        (
            COUNTS[index].load(Ordering::Relaxed),
            NANOS[index].load(Ordering::Relaxed) as f64 * 1e-9,
        )
    })
}

/// The phases' work between two snapshots, as one line.
pub fn describe(now: &[(u64, f64); PHASES], earlier: &[(u64, f64); PHASES]) -> String {
    let parts: Vec<String> = NAMES
        .iter()
        .zip(now.iter().zip(earlier))
        .map(
            |(name, ((count, seconds), (count_before, seconds_before)))| {
                format!(
                    "{name} {} in {:.2} s",
                    count - count_before,
                    seconds - seconds_before
                )
            },
        )
        .collect();
    format!("host phases: {}", parts.join(", "))
}

/// The phases' work so far in this process, as one line.
pub fn describe_total() -> String {
    describe(&snapshot(), &[(0, 0.0); PHASES])
}
