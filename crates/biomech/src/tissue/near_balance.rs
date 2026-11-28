//! Round P16: why the tissue's searches take so many Newton iterations once
//! the largest unbalanced force is below 1 N
//! (`docs/plans/accurate-arm-baseline/reports/p16-near-balance.md`).
//!
//! [`NearBalanceOptions::observe`] records every iteration of every search
//! and every search's origin (the first solve of a step, a restart after an
//! update of the contact pressures, a repairing of the interfaces, a
//! halving of the bound nodes' move) without changing the search: the
//! records are kept by [`take_iterations`] and [`take_searches`]. The other
//! options are ways of stopping or stepping that change the path, each off
//! by default.
//!
//! The records are process-wide, as the counts of [`super::counters`]: a
//! measurement runs one curl at a time.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use nalgebra::Vector3;

use super::sparse::BlockMatrix;
use super::system::System;

/// The force below which an iteration counts as near the balance, in
/// newtons (round P3's 1 N, [`super::semismooth::SMALL_FORCE`]).
pub const NEAR: f64 = super::semismooth::SMALL_FORCE;

/// Round P16's options; each off unless set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NearBalanceOptions {
    /// Record each iteration and each search ([`IterationRecord`],
    /// [`SearchRecord`]). Changes no result: the records cost a product
    /// of the stiffness with the step and a lumped volume per search.
    pub observe: bool,
    /// Searches that the contact pressures will be updated after stop at
    /// this largest force, in newtons, instead of the search's tolerance;
    /// once no further update is due the balance is sought again to the
    /// tolerance from the shape reached (an inexact augmented Lagrangian:
    /// the inner problems solved only as accurately as the outer iteration
    /// needs). `None` solves every search to the tolerance.
    pub loose_updates: Option<f64>,
    /// Stop a search, without the step, when a step of the exact (or
    /// shifted) stiffness promises to lower the potential by less than this
    /// many joules (half the Newton decrement squared, `−½ gᵀd`) and the
    /// largest force is below [`NEAR`]: an energy test in place of the force
    /// test near the balance. `None` uses the force test alone.
    pub energy_stop: Option<f64>,
    /// Near the balance ([`NEAR`]), accept a step of the exact (or shifted)
    /// stiffness only if it also lowers the sum of squares of the free
    /// forces by the Armijo fraction of what the Newton step promises
    /// (`−2|r|²` per unit step); the step is halved otherwise, and after
    /// [`super::newton::MAX_HALVINGS`] the potential's line search decides
    /// alone. `false` uses the potential alone.
    pub force_merit: bool,
    /// With [`super::fallback::FallbackOptions::continuation`], try the
    /// exact stiffness first near the balance ([`NEAR`]), and the shifted
    /// one only if the exact one fails to factorise. `false` shifts at
    /// every iteration.
    pub exact_first: bool,
    /// Near the balance ([`NEAR`]), lengthen a step of a shifted or the
    /// positive stiffness to the minimum of the exact stiffness's quadratic
    /// model along it, `−gᵀd / dᵀKd`, when that is longer than the step (at
    /// most [`STRETCH_LIMIT`] times), before the line search: the shift and
    /// the clamp make the step too short along the soft directions.
    pub stretch: bool,
    /// Round P17: the energy stop ([`Self::energy_stop`]) is taken only
    /// while no free node's unbalanced force exceeds this many newtons; the
    /// caller states it as a share of the active muscles' pulls
    /// (`biomech_arm::tissue_elbow::BalanceCap`). `None`: no cap.
    pub force_cap: Option<f64>,
    /// Round P17: the force test scaled by each node's lumped tissue volume,
    /// a test of the unbalanced force per unit volume. A node passes when
    /// its force is at most the search's tolerance times its volume over
    /// the largest node volume of the system (a whole cube's), the ratio
    /// taken no smaller than this floor; interior nodes keep the tolerance,
    /// nodes of partly filled cubes are held to their share of it. `None`:
    /// the same force tolerance at every node.
    pub volume_scaled: Option<f64>,
}

/// Each node's share of the force tolerance under
/// [`NearBalanceOptions::volume_scaled`] with floor `floor`: its lumped
/// volume over the largest, at least `floor` (and at most 1).
pub fn tolerance_shares(volumes: &[f64], floor: f64) -> Vec<f64> {
    let largest = volumes.iter().copied().fold(0.0_f64, f64::max);
    volumes
        .iter()
        .map(|&volume| {
            if largest > 0.0 {
                (volume / largest).clamp(floor, 1.0)
            } else {
                1.0
            }
        })
        .collect()
}

/// The largest unbalanced force at the free coordinates of `residual`
/// divided by each node's share of the tolerance ([`tolerance_shares`]):
/// the search is balanced when this is at most the tolerance.
pub fn scaled_largest(residual: &[Vector3<f64>], shares: &[f64]) -> f64 {
    residual
        .iter()
        .zip(shares)
        .map(|(r, share)| r.amax() / share)
        .fold(0.0, f64::max)
}

/// The most a step is lengthened by [`NearBalanceOptions::stretch`].
pub const STRETCH_LIMIT: f64 = 4.0;

static STRETCHED: AtomicU64 = AtomicU64::new(0);

/// Counts a step lengthened by [`NearBalanceOptions::stretch`].
pub(crate) fn count_stretch() {
    STRETCHED.fetch_add(1, Ordering::Relaxed);
}

/// The steps lengthened by [`NearBalanceOptions::stretch`] so far.
pub fn stretched() -> u64 {
    STRETCHED.load(Ordering::Relaxed)
}

/// Where a search began.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchOrigin {
    /// The first search of a solve (a time step, or a balance by hand).
    #[default]
    SolveStart,
    /// The search after the `n`-th update of the contact pressures and
    /// held planes within a solve, from 1.
    PressureUpdate(u8),
    /// The search after the `n`-th repairing of the held interfaces.
    InterfaceRepair(u8),
    /// A search of the bound nodes carried after a failure of the step's
    /// first search, at the given depth of halving (round P19): 0 is the
    /// whole move again from the step's start shape, 1 a half of it, 2 a
    /// quarter, and so on.
    Halving(u8),
    /// The final search to the tolerance after loose searches
    /// ([`NearBalanceOptions::loose_updates`]).
    Polish,
}

impl SearchOrigin {
    fn code(self) -> u64 {
        match self {
            Self::SolveStart => 0,
            Self::PressureUpdate(n) => 0x100 | u64::from(n),
            Self::InterfaceRepair(n) => 0x200 | u64::from(n),
            Self::Halving(n) => 0x300 | u64::from(n),
            Self::Polish => 0x400,
        }
    }

    fn from_code(code: u64) -> Self {
        let n = (code & 0xff) as u8;
        match code >> 8 {
            1 => Self::PressureUpdate(n),
            2 => Self::InterfaceRepair(n),
            3 => Self::Halving(n),
            4 => Self::Polish,
            _ => Self::SolveStart,
        }
    }

    /// A short name for tables.
    pub fn label(self) -> String {
        match self {
            Self::SolveStart => "start".into(),
            Self::PressureUpdate(n) => format!("update{n}"),
            Self::InterfaceRepair(n) => format!("repair{n}"),
            Self::Halving(n) => format!("halving{n}"),
            Self::Polish => "polish".into(),
        }
    }
}

static ORIGIN: AtomicU64 = AtomicU64::new(0);
static SEARCH: AtomicU64 = AtomicU64::new(0);
static BOUND_MOVE: AtomicU64 = AtomicU64::new(0);

/// Says how far, at most, the bound nodes are moved from the start of the
/// searches begun from now on, in metres (round P19; recorded in
/// [`SearchRecord::bound_move`]). Setting it changes no result.
pub fn set_bound_move(distance: f64) {
    BOUND_MOVE.store(distance.to_bits(), Ordering::Relaxed);
}

fn bound_move() -> f64 {
    f64::from_bits(BOUND_MOVE.load(Ordering::Relaxed))
}

/// How a search ended (round P19).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchEnd {
    /// The force test was met.
    #[default]
    Balanced,
    /// The energy test near the balance stopped it
    /// ([`NearBalanceOptions::energy_stop`]).
    EnergyStop,
    /// The line search found no acceptable step.
    LineSearch,
    /// The iteration limit was reached.
    IterationLimit,
    /// An evaluation turned a brick inside out (or another error ended
    /// it) before its first iteration began: the start shape itself.
    FailedAtStart,
    /// An evaluation failed within an iteration, after its first.
    FailedInSearch,
}

impl SearchEnd {
    /// A short name for tables.
    pub fn label(self) -> &'static str {
        match self {
            Self::Balanced => "balanced",
            Self::EnergyStop => "energy",
            Self::LineSearch => "linesearch",
            Self::IterationLimit => "limit",
            Self::FailedAtStart => "failed-start",
            Self::FailedInSearch => "failed-search",
        }
    }

    /// Whether the search reached a balance.
    pub fn converged(self) -> bool {
        matches!(self, Self::Balanced | Self::EnergyStop)
    }
}

/// Says where the searches begun from now on begin ([`SearchOrigin`]).
/// Setting it changes no result.
pub fn set_origin(origin: SearchOrigin) {
    ORIGIN.store(origin.code(), Ordering::Relaxed);
}

/// Where the searches begun now begin.
pub fn origin() -> SearchOrigin {
    SearchOrigin::from_code(ORIGIN.load(Ordering::Relaxed))
}

/// How a step was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
    /// The exact stiffness.
    Exact,
    /// The exact stiffness with a shift ([`super::newton::PathOptions::shift`]
    /// or [`super::fallback::FallbackOptions::continuation`]).
    Shifted,
    /// The positive stiffness.
    Positive,
    /// The positive stiffness improved by conjugate gradients on the exact
    /// one ([`super::fallback::FallbackOptions::newton_cg`]).
    PositiveCg,
    /// A factor kept from an earlier iteration.
    Reused,
    /// Steepest descent (the step was not downhill).
    Steepest,
}

impl StepKind {
    /// A one-letter code for the tables.
    pub fn letter(self) -> char {
        match self {
            Self::Exact => 'E',
            Self::Shifted => 'S',
            Self::Positive => 'P',
            Self::PositiveCg => 'C',
            Self::Reused => 'R',
            Self::Steepest => 'D',
        }
    }
}

/// One iteration of a search, recorded when it has been taken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IterationRecord {
    /// The search, numbered through the process, and where it began.
    pub search: u64,
    pub origin: SearchOrigin,
    /// The iteration within the search, from 0.
    pub iteration: usize,
    /// The largest free force before the step, the Euclidean norm of the
    /// free forces, and the largest at the search's start, in newtons.
    pub residual: f64,
    pub residual_norm: f64,
    pub start_residual: f64,
    /// The node with the largest free force, the body it belongs to, and
    /// its lumped volume over the mean of the system's.
    pub node: usize,
    pub body: usize,
    pub node_volume: f64,
    /// Whether the node with the largest force is the one of the last
    /// iteration.
    pub same_node: bool,
    /// Whether a contact point switched in or out of contact since the
    /// last iteration (only with `switching` or `semismooth`, else false).
    pub switched: bool,
    pub kind: StepKind,
    /// The fraction of the step the line search took and its trials.
    pub scale: f64,
    pub trials: u64,
    /// `gᵀd` (negative: downhill), `dᵀKd` with the exact stiffness (NaN
    /// where it was not assembled), and the largest displacement of a node
    /// coordinate in the step taken, in metres.
    pub slope: f64,
    pub curvature: f64,
    pub step_largest: f64,
    /// The total potential before the step, and its change over the step
    /// taken, in joules.
    pub potential: f64,
    pub change: f64,
    /// The largest free force after the step.
    pub next_residual: f64,
    /// Whether a contact point switched over the step.
    pub switched_after: bool,
    /// The largest distance of a node from where the search ended, at the
    /// iteration's start, in metres.
    pub distance_to_end: f64,
}

impl IterationRecord {
    /// The change of the potential the quadratic model of the exact
    /// stiffness predicts for the step taken.
    pub fn predicted(&self) -> f64 {
        self.scale * self.slope + 0.5 * self.scale * self.scale * self.curvature
    }
}

/// One search, recorded when it ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SearchRecord {
    pub search: u64,
    pub origin: SearchOrigin,
    pub start_residual: f64,
    pub end_residual: f64,
    pub iterations: usize,
    /// Iterations begun below [`NEAR`].
    pub near: usize,
    pub converged: bool,
    /// The force tolerance the search was asked for.
    pub tolerance: f64,
    /// How it ended (round P19).
    pub end: SearchEnd,
    /// How far, at most, the bound nodes were moved from where the step
    /// began, in metres (round P19; [`set_bound_move`]).
    pub bound_move: f64,
}

static ITERATIONS: Mutex<Vec<IterationRecord>> = Mutex::new(Vec::new());
static SEARCHES: Mutex<Vec<SearchRecord>> = Mutex::new(Vec::new());

/// The iteration records kept since the last call, which forgets them.
pub fn take_iterations() -> Vec<IterationRecord> {
    ITERATIONS
        .lock()
        .map(|mut list| std::mem::take(&mut *list))
        .unwrap_or_default()
}

/// The search records kept since the last call, which forgets them.
pub fn take_searches() -> Vec<SearchRecord> {
    SEARCHES
        .lock()
        .map(|mut list| std::mem::take(&mut *list))
        .unwrap_or_default()
}

/// The observer of one search ([`NearBalanceOptions::observe`]); does
/// nothing when off.
pub(crate) struct SearchObserver {
    on: bool,
    search: u64,
    origin: SearchOrigin,
    volumes: Vec<f64>,
    offsets: Vec<usize>,
    start_residual: f64,
    near: usize,
    pending: Option<IterationRecord>,
    last_node: Option<usize>,
    /// The record of the iteration begun, before its step is known.
    current: Option<IterationRecord>,
    /// The records of the iterations taken and the shapes they began in,
    /// kept until the search ends.
    done: Vec<(IterationRecord, Vec<Vector3<f64>>)>,
    shape: Vec<Vector3<f64>>,
    /// Whether [`Self::finish`] was called; a search dropped without it
    /// ended in an error (round P19).
    finished: bool,
    /// The iterations begun.
    begun: usize,
    bound_move: f64,
}

impl SearchObserver {
    pub(crate) fn new(on: bool, system: &System<'_>) -> Self {
        let (volumes, offsets) = if on {
            let volumes = system.lumped_volumes();
            let mean = volumes.iter().sum::<f64>() / volumes.len().max(1) as f64;
            (
                volumes
                    .into_iter()
                    .map(|v| v / mean.max(f64::MIN_POSITIVE))
                    .collect(),
                system.body_offsets(),
            )
        } else {
            (Vec::new(), Vec::new())
        };
        Self {
            on,
            search: if on {
                SEARCH.fetch_add(1, Ordering::Relaxed)
            } else {
                0
            },
            origin: origin(),
            volumes,
            offsets,
            start_residual: 0.0,
            near: 0,
            pending: None,
            last_node: None,
            current: None,
            done: Vec::new(),
            shape: Vec::new(),
            finished: false,
            begun: 0,
            bound_move: bound_move(),
        }
    }

    /// An iteration begins at a shape whose free forces are `residual`
    /// (zero on held coordinates), largest `largest`, potential `potential`;
    /// `switched` says whether a contact point switched since the last.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn begin(
        &mut self,
        iteration: usize,
        x: &[Vector3<f64>],
        residual: &[Vector3<f64>],
        largest: f64,
        potential: f64,
        switched: bool,
    ) {
        if !self.on {
            return;
        }
        if iteration == 0 {
            self.start_residual = largest;
        }
        self.begun = iteration + 1;
        if let Some(mut record) = self.pending.take() {
            record.change = potential - record.potential;
            record.next_residual = largest;
            record.switched_after = switched;
            self.done.push((record, std::mem::take(&mut self.shape)));
        }
        self.shape = x.to_vec();
        let (mut node, mut top) = (0, -1.0);
        for (index, r) in residual.iter().enumerate() {
            let size = r.amax();
            if size > top {
                (node, top) = (index, size);
            }
        }
        let body = self.offsets.iter().rposition(|&o| o <= node).unwrap_or(0);
        self.current = Some(IterationRecord {
            search: self.search,
            origin: self.origin,
            iteration,
            residual: largest,
            residual_norm: residual
                .iter()
                .map(Vector3::norm_squared)
                .sum::<f64>()
                .sqrt(),
            start_residual: self.start_residual,
            node,
            body,
            node_volume: self.volumes.get(node).copied().unwrap_or(f64::NAN),
            same_node: self.last_node == Some(node),
            switched,
            kind: StepKind::Exact,
            scale: f64::NAN,
            trials: 0,
            slope: f64::NAN,
            curvature: f64::NAN,
            step_largest: f64::NAN,
            potential,
            change: f64::NAN,
            next_residual: f64::NAN,
            switched_after: false,
            distance_to_end: f64::NAN,
        });
        self.last_node = Some(node);
    }

    /// The step of the iteration begun was taken.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stepped(
        &mut self,
        kind: StepKind,
        scale: f64,
        trials: u64,
        slope: f64,
        step: &[Vector3<f64>],
        stiffness: Option<&BlockMatrix>,
    ) {
        let Some(mut record) = self.current.take() else {
            return;
        };
        record.kind = kind;
        record.scale = scale;
        record.trials = trials;
        record.slope = slope;
        record.curvature = stiffness.map_or(f64::NAN, |matrix| {
            matrix
                .multiply(step)
                .iter()
                .zip(step)
                .map(|(k, d)| k.dot(d))
                .sum()
        });
        record.step_largest = scale * step.iter().map(|d| d.amax()).fold(0.0, f64::max);
        if record.residual < NEAR {
            self.near += 1;
        }
        self.pending = Some(record);
    }

    /// The search ends in shape `x` with the largest force `largest`.
    pub(crate) fn finish(
        &mut self,
        iterations: usize,
        x: &[Vector3<f64>],
        largest: f64,
        end: SearchEnd,
        tolerance: f64,
    ) {
        if !self.on {
            return;
        }
        self.finished = true;
        let converged = end.converged();
        // A step taken whose end was not begun from (the search stopped
        // without a step or failed in the line search): its change is
        // unknown.
        if let Some(mut record) = self.pending.take() {
            record.next_residual = largest;
            self.done.push((record, std::mem::take(&mut self.shape)));
        }
        if let Ok(mut list) = ITERATIONS.lock() {
            for (mut record, shape) in self.done.drain(..) {
                record.distance_to_end = shape
                    .iter()
                    .zip(x)
                    .map(|(a, b)| (a - b).amax())
                    .fold(0.0, f64::max);
                list.push(record);
            }
        }
        if let Ok(mut list) = SEARCHES.lock() {
            list.push(SearchRecord {
                search: self.search,
                origin: self.origin,
                start_residual: if iterations == 0 {
                    largest
                } else {
                    self.start_residual
                },
                end_residual: largest,
                iterations,
                near: self.near,
                converged,
                tolerance,
                end,
                bound_move: self.bound_move,
            });
        }
    }
}

impl Drop for SearchObserver {
    /// A search that ended in an error (a brick turned inside out in an
    /// assembly) is recorded too (round P19; P16 lost these): its
    /// iterations, without the distance to an end it did not reach, and
    /// the search as failed.
    fn drop(&mut self) {
        if !self.on || self.finished {
            return;
        }
        if let Some(record) = self.pending.take() {
            self.done.push((record, std::mem::take(&mut self.shape)));
        }
        let end = if self.begun == 0 {
            SearchEnd::FailedAtStart
        } else {
            SearchEnd::FailedInSearch
        };
        if let Ok(mut list) = ITERATIONS.lock() {
            list.extend(self.done.drain(..).map(|(record, _)| record));
        }
        if let Ok(mut list) = SEARCHES.lock() {
            list.push(SearchRecord {
                search: self.search,
                origin: self.origin,
                start_residual: if self.begun == 0 {
                    f64::NAN
                } else {
                    self.start_residual
                },
                end_residual: f64::NAN,
                iterations: self.begun.saturating_sub(1),
                near: self.near,
                converged: false,
                tolerance: f64::NAN,
                end,
                bound_move: self.bound_move,
            });
        }
    }
}

/// [`NearBalanceOptions::force_merit`]: whether a trial with free forces
/// `trial` (zero on held coordinates) lowers half their sum of squares
/// enough against `start`'s for a step of `scale`.
pub(crate) fn force_merit_met(start: f64, trial: f64, scale: f64) -> bool {
    // Along a Newton step the derivative of ½|r|² is −|r|².
    trial <= start * (1.0 - 2.0 * super::newton::SUFFICIENT_DECREASE * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins_survive_their_codes() {
        for origin in [
            SearchOrigin::SolveStart,
            SearchOrigin::PressureUpdate(3),
            SearchOrigin::InterfaceRepair(1),
            SearchOrigin::Halving(2),
            SearchOrigin::Polish,
        ] {
            assert_eq!(SearchOrigin::from_code(origin.code()), origin);
        }
    }

    #[test]
    fn the_force_merit_asks_for_a_decrease() {
        assert!(force_merit_met(1.0, 0.5, 1.0));
        assert!(!force_merit_met(1.0, 1.0, 1.0));
        assert!(!force_merit_met(1.0, 1.1, 0.5));
    }
}
