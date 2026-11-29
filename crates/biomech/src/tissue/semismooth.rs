//! Contact as a complementarity condition, solved by semismooth Newton
//! (round P7, `docs/plans/accurate-arm-baseline/reports/p7-semismooth-contact.md`).
//! Off unless [`super::newton::PathOptions::semismooth`] is set.
//!
//! # What is solved
//!
//! Each contact reading `i` (a surface point against a bone, or a point
//! against a held plane of another body) has a gap `gᵢ(x)` and a pressure
//! `λᵢ`. Frictionless contact asks for
//!
//! ```text
//! gᵢ ≥ 0,   λᵢ ≥ 0,   gᵢ λᵢ = 0,
//! ```
//!
//! written with the complementarity function of the augmented Lagrangian
//! (Alart and Curnier 1991, `alart-curnier-1991`) as
//! `Cᵢ = λᵢ − max(0, λᵢ − k gᵢ) = 0` for any `k > 0`, here the contact's
//! penalty stiffness. `C` is semismooth; Newton's method on it with its
//! generalised derivative is the primal–dual active-set method
//! (Hintermüller, Ito and Kunisch 2002, `hintermueller2002`): in each
//! iteration the readings with `λᵢ − k gᵢ > 0` are active and their
//! linearised gaps are set to zero, the others carry no pressure.
//!
//! # How it fits the search without enlarging the matrix
//!
//! The terms keep the energy of [`super::contact::Augmented`]: with `λ`
//! fixed, `A (max(0, λ − k g)² − λ²) / 2k` per reading, whose stiffness on
//! the active set is `k A ∇g ∇gᵀ` (plus the gap's curvature for the
//! bone). The search factorises that matrix `M` as before, and the active
//! readings' pressures `μ` are found with the same factor by the
//! augmented-Lagrangian (Uzawa) iteration on the linearised problem:
//!
//! ```text
//! M δx = −r + Σᵢ Aᵢ (μᵢ − λᵢ) ∇gᵢ,   μᵢ ← μᵢ − k (gᵢ + ∇gᵢ·δx)
//! ```
//!
//! starting from `μ = λ`, until the linearised gaps close. Its fixed point
//! solves the saddle-point system of the active set (the tissue's stiffness
//! with the gaps' rows) without forming it: each inner iteration is one
//! solve with the factor already made. Then `λ ← max(0, μ)` (zero on the
//! inactive readings), the search's energy and forces are those with the
//! new pressures, and `δx` is the Newton step of that energy, taken with
//! the line search. The next active set follows from the new `λ` and `x`.
//! At a balance `λ = max(0, λ − k g)` holds at every reading, to the force
//! tolerance: the gaps of the pressed readings are closed, not `p / k`.
//!
//! A compliance (`g + λ/κ ≥ 0`, to keep the linearised problem solvable
//! where more readings are active than the cubes under them can satisfy)
//! was tried and taken out: on the block of `tests/tissue_semismooth.rs` it
//! converged for `κ` of 1, 3 and 10⁴ times `k` and failed for 10 and 100.
//!
//! # Geometry
//!
//! The bone's distance is read through the smooth grid at every evaluation,
//! as before: within a search its gap and normal follow the point, so the
//! geometry is updated each iteration, consistently with the energy. The
//! planes paired muscles are held against are taken once per search
//! ([`super::mesh_contact::MeshContact::freeze`]), so their gaps are
//! linear in the nodes within it, and are taken again between searches
//! while a point lies deeper than the tolerance in the other body's
//! triangles.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use nalgebra::Vector3;

use super::contact::{Augmented, ObstacleContact, Smooth};
use super::extension::Extension;
use super::mesh_contact::MeshContact;
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// The options of the semismooth contact ([`super::newton::PathOptions::semismooth`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Semismooth {
    /// Only watch which readings switch between active and inactive from
    /// one iteration to the next ([`take_switching`]), without solving for
    /// the pressures: the search is the plain one.
    pub observe_only: bool,
}

/// Which contact a term is: the surface points of body `body` against
/// obstacle `other` (`bone`) or against body `other`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContactLabel {
    pub body: usize,
    pub other: usize,
    pub bone: bool,
}

/// How often one contact's readings switched within the searches
/// ([`take_switching`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Switching {
    /// Iterations at which the active set was read, and the active
    /// readings summed over them.
    pub observations: u64,
    pub active: u64,
    /// Readings that became active, and that stopped being active, since
    /// the iteration before in the same search.
    pub entries: u64,
    pub exits: u64,
    /// Entries and exits arriving at a shape whose largest unbalanced
    /// force is below [`SMALL_FORCE`].
    pub near_balance: u64,
    /// Iterations near the balance at which at least one reading of this
    /// contact switched.
    pub near_balance_iterations: u64,
}

static SWITCHING: Mutex<BTreeMap<ContactLabel, Switching>> = Mutex::new(BTreeMap::new());

/// The switching counted since the last call, contact by contact, which
/// forgets it.
pub fn take_switching() -> Vec<(ContactLabel, Switching)> {
    SWITCHING
        .lock()
        .map(|mut map| std::mem::take(&mut *map).into_iter().collect())
        .unwrap_or_default()
}

/// What a contact term remembers of its active set between iterations.
#[derive(Debug)]
pub struct Observer {
    pub label: ContactLabel,
    previous: Mutex<Option<Vec<usize>>>,
}

impl Observer {
    pub fn new(label: ContactLabel) -> Self {
        Self {
            label,
            previous: Mutex::new(None),
        }
    }

    /// Forgets the last active set: the next search starts afresh.
    pub fn forget(&self) {
        if let Ok(mut previous) = self.previous.lock() {
            *previous = None;
        }
    }
}

/// Reads the active set of every term in shape `x` (a reading is active
/// where `λ − k g > 0`) and counts the readings that switched since the
/// last reading in the same search; `largest` is the largest unbalanced
/// force at `x`. Returns whether any reading switched. Counting changes no
/// result.
pub fn observe(
    terms: &[&dyn Complementarity],
    x: &[Vector3<f64>],
    largest: f64,
) -> Result<bool, SolidError> {
    let mut switched = false;
    for term in terms {
        let k = term.stiffness();
        let multipliers = term.multipliers();
        let mut active: Vec<usize> = term
            .readings(x)?
            .into_iter()
            .filter(|reading| multipliers.get(reading.index) - k * reading.gap > 0.0)
            .map(|reading| reading.index)
            .collect();
        active.sort_unstable();
        let observer = term.observer();
        let Ok(mut previous) = observer.previous.lock() else {
            continue;
        };
        let mut counted = Switching {
            observations: 1,
            active: active.len() as u64,
            ..Switching::default()
        };
        if let Some(before) = previous.as_ref() {
            let entries = active
                .iter()
                .filter(|index| before.binary_search(index).is_err())
                .count() as u64;
            let exits = before
                .iter()
                .filter(|index| active.binary_search(index).is_err())
                .count() as u64;
            counted.entries = entries;
            counted.exits = exits;
            switched |= entries + exits > 0;
            if largest < SMALL_FORCE {
                counted.near_balance = entries + exits;
                counted.near_balance_iterations = u64::from(entries + exits > 0);
            }
        }
        *previous = Some(active);
        if let Ok(mut map) = SWITCHING.lock() {
            let sum = map.entry(observer.label).or_default();
            sum.observations += counted.observations;
            sum.active += counted.active;
            sum.entries += counted.entries;
            sum.exits += counted.exits;
            sum.near_balance += counted.near_balance;
            sum.near_balance_iterations += counted.near_balance_iterations;
        }
    }
    if switched && largest < SMALL_FORCE {
        SWITCHING_NEAR_BALANCE.fetch_add(1, Ordering::Relaxed);
    }
    Ok(switched)
}

/// Inner iterations allowed in one Newton iteration to close the
/// linearised gaps (a construction: each costs one solve with the factor
/// already made).
pub const MAX_INNER_ITERATIONS: usize = 30;

/// The inner iterations stop when no active reading's force would change
/// by more than this fraction of the search's force tolerance.
const INNER_FRACTION: f64 = 0.1;

/// Iterations of every search taken with the largest unbalanced force
/// below [`SMALL_FORCE`], and the semismooth updates' work: counts for the
/// measurements, process-wide and only ever added to (as
/// [`super::counters`]); counting changes no result.
static SMALL_FORCE_ITERATIONS: AtomicU64 = AtomicU64::new(0);
static UPDATES: AtomicU64 = AtomicU64::new(0);
static INNER_SOLVES: AtomicU64 = AtomicU64::new(0);
static ACTIVE_READINGS: AtomicU64 = AtomicU64::new(0);
static SWITCHING_NEAR_BALANCE: AtomicU64 = AtomicU64::new(0);
static DIVERGED: AtomicU64 = AtomicU64::new(0);

/// The force below which an iteration counts as spent near the balance
/// ([`Work::small_force_iterations`]), in newtons: the 1 N of round P3.
pub const SMALL_FORCE: f64 = 1.0;

/// Counts one Newton iteration that steps from a shape whose largest
/// unbalanced force is `largest`.
pub(crate) fn count_iteration(largest: f64) {
    if largest < SMALL_FORCE {
        SMALL_FORCE_ITERATIONS.fetch_add(1, Ordering::Relaxed);
    }
}

/// The counts so far; subtract two ([`Work::since`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// Newton iterations stepping from a shape with less than
    /// [`SMALL_FORCE`] unbalanced, in every search, semismooth or not.
    pub small_force_iterations: u64,
    /// Semismooth updates, the solves they made with a factor, and the
    /// active readings they held, summed.
    pub updates: u64,
    pub inner_solves: u64,
    pub active_readings: u64,
    /// Shapes below [`SMALL_FORCE`] reached with at least one reading of
    /// any contact switched since the iteration before ([`observe`]).
    pub switching_near_balance: u64,
    /// Updates whose inner iteration stopped because the gaps opened
    /// further, and was cut back to its last iterate.
    pub cut_back: u64,
}

/// The counts now.
pub fn work() -> Work {
    Work {
        small_force_iterations: SMALL_FORCE_ITERATIONS.load(Ordering::Relaxed),
        updates: UPDATES.load(Ordering::Relaxed),
        inner_solves: INNER_SOLVES.load(Ordering::Relaxed),
        active_readings: ACTIVE_READINGS.load(Ordering::Relaxed),
        switching_near_balance: SWITCHING_NEAR_BALANCE.load(Ordering::Relaxed),
        cut_back: DIVERGED.load(Ordering::Relaxed),
    }
}

impl Work {
    /// The work counted between `earlier` and `self`.
    pub fn since(&self, earlier: &Work) -> Work {
        Work {
            small_force_iterations: self.small_force_iterations - earlier.small_force_iterations,
            updates: self.updates - earlier.updates,
            inner_solves: self.inner_solves - earlier.inner_solves,
            active_readings: self.active_readings - earlier.active_readings,
            switching_near_balance: self.switching_near_balance - earlier.switching_near_balance,
            cut_back: self.cut_back - earlier.cut_back,
        }
    }
}

/// Contact pressures that change within a search, one per reading, in
/// pascals. Stored as bits so that the terms reading them are `Sync`.
#[derive(Debug, Default)]
pub struct Multipliers(Vec<AtomicU64>);

impl Multipliers {
    /// `count` pressures, the first from `values` and the rest zero.
    pub fn new(values: &[f64], count: usize) -> Self {
        Self(
            (0..count.max(values.len()))
                .map(|index| AtomicU64::new(values.get(index).copied().unwrap_or(0.0).to_bits()))
                .collect(),
        )
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, index: usize) -> f64 {
        self.0
            .get(index)
            .map_or(0.0, |bits| f64::from_bits(bits.load(Ordering::Relaxed)))
    }

    pub fn set(&self, index: usize, value: f64) {
        if let Some(bits) = self.0.get(index) {
            bits.store(value.to_bits(), Ordering::Relaxed);
        }
    }

    /// The pressures now.
    pub fn values(&self) -> Vec<f64> {
        (0..self.len()).map(|index| self.get(index)).collect()
    }
}

/// One reading of a contact term in a shape: its pressure's index, its gap
/// beyond the offset (negative where it penetrates), the area it stands
/// for, and the gradient of the gap with respect to each node it depends
/// on.
#[derive(Clone, Debug)]
pub struct Reading {
    pub index: usize,
    pub gap: f64,
    pub area: f64,
    pub slopes: Vec<(usize, Vector3<f64>)>,
}

/// A contact term whose pressures the search may change
/// ([`super::system::System::complementarities`]).
pub trait Complementarity: EnergyTerm {
    fn multipliers(&self) -> &Multipliers;
    /// Which contact it is, and its last active set ([`observe`]).
    fn observer(&self) -> &Observer;
    /// The penalty stiffness `k`, in pascals per metre.
    fn stiffness(&self) -> f64;
    /// Every reading in shape `x`, active or not.
    fn readings(&self, x: &[Vector3<f64>]) -> Result<Vec<Reading>, SolidError>;
}

/// Contact with a bone ([`Augmented`] over [`Smooth`] [`ObstacleContact`])
/// with pressures the search may change.
#[derive(Debug)]
pub struct LiveObstacle<'a> {
    pub contact: Smooth<ObstacleContact<'a>>,
    pub multipliers: &'a Multipliers,
    pub observer: Observer,
}

impl EnergyTerm for LiveObstacle<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let values = self.multipliers.values();
        Augmented {
            contact: self.contact.clone(),
            multipliers: &values,
        }
        .accumulate(x, gradient, stiffness, curvature)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.contact.couplings()
    }

    fn complementarity(&self) -> Option<&dyn Complementarity> {
        Some(self)
    }
}

impl Complementarity for LiveObstacle<'_> {
    fn multipliers(&self) -> &Multipliers {
        self.multipliers
    }

    fn observer(&self) -> &Observer {
        &self.observer
    }

    fn stiffness(&self) -> f64 {
        self.contact.0.settings.stiffness
    }

    fn readings(&self, x: &[Vector3<f64>]) -> Result<Vec<Reading>, SolidError> {
        let contact = &self.contact.0;
        Ok(contact
            .surface
            .points
            .iter()
            .enumerate()
            .filter_map(|(index, point)| {
                let (gap, normal, _) = contact.gap(point, x, true)?;
                Some(Reading {
                    index,
                    gap,
                    area: point.area,
                    slopes: point
                        .nodes
                        .iter()
                        .zip(&point.weights)
                        .map(|(node, weight)| (*node, normal * *weight))
                        .collect(),
                })
            })
            .collect())
    }
}

/// Contact between paired bodies against each other's triangles
/// ([`MeshContact`]) with pressures the search may change.
#[derive(Debug)]
pub struct LiveMesh<'a> {
    pub contact: MeshContact<'a>,
    pub multipliers: &'a Multipliers,
    pub observer: Observer,
}

impl EnergyTerm for LiveMesh<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let values = self.multipliers.values();
        MeshContact {
            multipliers: &values,
            ..self.contact
        }
        .accumulate(x, gradient, stiffness, curvature)
    }

    fn complementarity(&self) -> Option<&dyn Complementarity> {
        Some(self)
    }
}

impl Complementarity for LiveMesh<'_> {
    fn multipliers(&self) -> &Multipliers {
        self.multipliers
    }

    fn observer(&self) -> &Observer {
        &self.observer
    }

    fn stiffness(&self) -> f64 {
        self.contact.settings.stiffness
    }

    fn readings(&self, x: &[Vector3<f64>]) -> Result<Vec<Reading>, SolidError> {
        let contact = &self.contact;
        let other = contact.other;
        Ok(contact
            .readings(x, contact.settings.offset, true)?
            .into_iter()
            .map(|(index, at, gap, normal, triangle, weights)| {
                let point = &contact.surface.points[at];
                let mut slopes: BTreeMap<usize, Vector3<f64>> = BTreeMap::new();
                for (node, weight) in &point.nodes {
                    *slopes.entry(*node).or_insert_with(Vector3::zeros) += normal * *weight;
                }
                for (corner, share) in other.triangles[triangle].iter().zip(weights) {
                    let carried = &other.vertices[*corner as usize];
                    for (node, weight) in carried.nodes.iter().zip(&carried.weights) {
                        *slopes.entry(*node).or_insert_with(Vector3::zeros) -=
                            normal * (share * weight);
                    }
                }
                Reading {
                    index,
                    gap,
                    area: point.area,
                    slopes: slopes.into_iter().collect(),
                }
            })
            .collect())
    }
}

/// The largest force by which the pressures of `terms` in shape `x` miss
/// the complementarity condition, `Aᵢ |λᵢ − max(0, λᵢ − k gᵢ)|`, in newtons;
/// zero when there are none.
pub fn residual(terms: &[&dyn Complementarity], x: &[Vector3<f64>]) -> Result<f64, SolidError> {
    let mut largest: f64 = 0.0;
    for term in terms {
        let k = term.stiffness();
        let multipliers = term.multipliers();
        for reading in term.readings(x)? {
            let multiplier = multipliers.get(reading.index);
            let miss = multiplier - super::contact::contact_pressure(multiplier, k, reading.gap);
            largest = largest.max(reading.area * miss.abs());
        }
    }
    Ok(largest)
}

/// A solve with the factor of the present iteration: the step for a
/// right-hand side, or `None` when there is no factor.
pub type Solve<'a> = dyn FnMut(&[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> + 'a;

/// What one semismooth update did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Update {
    /// Readings active in it.
    pub active: usize,
    /// Inner iterations taken (solves with the factor).
    pub inner: usize,
    /// Change of the search's energy at the present shape, in joules.
    pub energy: f64,
}

/// One semismooth update in a Newton iteration at shape `x`: finds the
/// active readings' pressures with the factor `solve` uses (see the module
/// description), replaces `step`, which `solve` made from `downhill`, by
/// the step with those pressures, and sets every pressure of `terms`. Adds
/// the change this makes to the energy's gradient to `gradient` (carried
/// from tied nodes as the system carries it) and returns the update. A
/// failed solve leaves the pressures and the step as they were.
#[allow(clippy::too_many_arguments)]
pub fn update(
    terms: &[&dyn Complementarity],
    x: &[Vector3<f64>],
    step: &mut Vec<Vector3<f64>>,
    downhill: &[Vector3<f64>],
    gradient: &mut [Vector3<f64>],
    extension: &Extension,
    force_tolerance: f64,
    solve: &mut Solve<'_>,
) -> Result<Update, SolidError> {
    // The active readings of each term, with the pressure each starts from.
    let mut active: Vec<(usize, Reading, f64)> = Vec::new();
    for (owner, term) in terms.iter().enumerate() {
        let k = term.stiffness();
        for reading in term.readings(x)? {
            let multiplier = term.multipliers().get(reading.index);
            if multiplier - k * reading.gap > 0.0 {
                active.push((owner, reading, multiplier));
            }
        }
    }
    let mut pressures: Vec<f64> = active.iter().map(|(_, _, start)| *start).collect();
    let mut inner = 0;
    let mut placed = step.clone();
    // The last iterate and how far its linearised gaps stayed open: the
    // iteration contracts only where the tissue's part of the factor's
    // matrix is positive semi-definite, which the exact stiffness need not
    // be, so an iterate that opens the gaps further is not taken.
    let mut last: Option<(f64, Vec<Vector3<f64>>, Vec<f64>)> = None;
    while inner < MAX_INNER_ITERATIONS {
        placed.clone_from(step);
        extension.place(&mut placed);
        let mut worst: f64 = 0.0;
        let mut next = pressures.clone();
        for ((owner, reading, _), (pressure, new)) in
            active.iter().zip(pressures.iter().zip(next.iter_mut()))
        {
            let k = terms[*owner].stiffness();
            let moved: f64 = reading
                .slopes
                .iter()
                .map(|(node, slope)| slope.dot(&placed[*node]))
                .sum();
            let closing = k * (reading.gap + moved);
            worst = worst.max(reading.area * closing.abs());
            *new = pressure - closing;
        }
        if worst <= INNER_FRACTION * force_tolerance {
            break;
        }
        if let Some((before, earlier_step, earlier_pressures)) = last.take() {
            if worst >= before || worst.is_nan() {
                *step = earlier_step;
                pressures = earlier_pressures;
                DIVERGED.fetch_add(1, Ordering::Relaxed);
                break;
            }
        }
        last = Some((worst, step.clone(), pressures.clone()));
        let mut push = vec![Vector3::zeros(); x.len()];
        for ((_, reading, start), pressure) in active.iter().zip(&next) {
            let change = reading.area * (pressure - start);
            for (node, slope) in &reading.slopes {
                push[*node] += slope * change;
            }
        }
        extension.carry(&mut push);
        let rhs: Vec<Vector3<f64>> = downhill.iter().zip(&push).map(|(d, p)| d + p).collect();
        let Some(solved) = solve(&rhs) else {
            return Ok(Update::default());
        };
        *step = solved;
        pressures = next;
        inner += 1;
    }
    // The energy and forces of the terms before and after the pressures
    // change.
    let mut before = vec![Vector3::zeros(); x.len()];
    let mut energy = 0.0;
    for term in terms {
        energy -= term.accumulate(x, &mut before, None, Curvature::Exact)?;
    }
    for term in terms {
        let multipliers = term.multipliers();
        for index in 0..multipliers.len() {
            multipliers.set(index, 0.0);
        }
    }
    for ((owner, reading, _), pressure) in active.iter().zip(&pressures) {
        terms[*owner]
            .multipliers()
            .set(reading.index, pressure.max(0.0));
    }
    let mut after = vec![Vector3::zeros(); x.len()];
    for term in terms {
        energy += term.accumulate(x, &mut after, None, Curvature::Exact)?;
    }
    let mut change: Vec<Vector3<f64>> = after.iter().zip(&before).map(|(a, b)| a - b).collect();
    extension.carry(&mut change);
    for (sum, delta) in gradient.iter_mut().zip(&change) {
        *sum += delta;
    }
    UPDATES.fetch_add(1, Ordering::Relaxed);
    INNER_SOLVES.fetch_add(inner as u64, Ordering::Relaxed);
    ACTIVE_READINGS.fetch_add(active.len() as u64, Ordering::Relaxed);
    Ok(Update {
        active: active.len(),
        inner,
        energy,
    })
}
