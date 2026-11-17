//! Contact and the start of motion in time (round P15,
//! `docs/plans/accurate-arm-baseline/reports/p15-lagged-contact.md`, after
//! r14j section 3 and r13b section 8.1). Both off by default
//! ([`TissuePath::contact_in_time`], [`TissuePath::consistent_start`]).
//!
//! **Contact frozen within each step** ([`ContactInTime::Lagged`]). By
//! default a step's solve updates the augmented Lagrangian's pressures and
//! the held planes after each balance it finds and seeks the balance again
//! ([`Augmentation`](super::Augmentation)): the step's potential changes
//! inside the step. Lagged, the contact state `s` (the pressures against
//! the bones and between bodies, and the planes paired bodies are held
//! against) is updated once, *between* steps: at the start of each time
//! step, in the shape the last one ended with and the pose it ended in,
//! and then held fixed while the step is solved once. The penalty part
//! stays live within the step, so a point that arrives during a step is
//! still pushed back, by `k d` more than its pressure. The update's energy
//! change `C(x₀; s₁, q₀) − C(x₀; s₀, q₀)` is booked in
//! [`CoupledTissue::augmentation_energy`], and is exactly the ledger's
//! `contact_update` line of the step ([`super::ledger`]). Balances without a
//! time step (the setup's, a hold) keep the updates within the solve: a
//! quasi-static balance has no next step to correct its overlap.
//!
//! **Why an update adds energy.** With the energy of a point
//! `(p² − λ²)/(2k)`, `p = max(0, λ − k g)`, the update `λ' = p` at a fixed
//! shape raises it by `k d²` at a point penetrating by `d` (or held by its
//! pressure at an open gap `−d`), and by `λ²/(2k)` at a point that has left
//! contact: the multiplier update is ascent on the dual, and never lowers
//! the stored energy. Only renewing the held planes can lower it.
//!
//! **Limited** ([`ContactInTime::LaggedLimited`]): an update is taken only
//! as far as it creates no energy (after Laursen and Chawla's dissipative
//! penalty, `laursen-chawla-1997`, abstract; r13b section 8.1). The
//! pressures move by the largest share `θ` of [`LIMITED_SHARES`] whose
//! update (pressures blended by `θ`, planes renewed with them) leaves
//! `C(x₀; s, q₀)` no higher than before; with none, nothing is updated.
//! Since a pressure update alone always adds energy, the shares that pass
//! are those that the planes' renewal pays for; the overlap is then removed
//! by the penalty alone, more slowly.
//!
//! **Relaxed** ([`ContactInTime::LaggedRelaxed`]): the same shares, the
//! largest taken whose update creates at most a given fraction of the
//! tissue's kinetic energy at the step's start, so that an update cannot
//! put more into the motion than a set part of what is moving (a
//! construction, not from a source).
//!
//! **A consistent start** ([`TissuePath::consistent_start`]). A step from
//! rest begins the Newmark family with the acceleration that balances the
//! forces at the start, `M a₀ = f − ∇E(x₀)` (r14j section 1, item 6), with
//! the lumped mass (a diagonal solve), in the pose and activations the last
//! balance ended with, instead of `a₀ = 0`. The bound coordinates start
//! with no acceleration.

use nalgebra::{DVector, Vector3};

use super::super::contact::contact_pressure;
use super::super::dynamics::NodeMotion;
use super::super::mesh_contact::HeldPlane;
use super::super::solid::{Curvature, FibreHistory};
use super::ledger::contact_of;
use super::{CoupledError, CoupledTissue, PairTerm};
use crate::multibody::Kinematics;

/// How the contact state is treated in time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ContactInTime {
    /// Updated within each solve, the balance sought again after each
    /// update (the path before round P15).
    #[default]
    InSolve,
    /// Updated once between time steps, held fixed within each step.
    Lagged,
    /// As [`Self::Lagged`], each update taken only as far as it creates no
    /// energy.
    LaggedLimited,
    /// As [`Self::Lagged`], each update taken only as far as the energy it
    /// creates stays at most `fraction` of the tissue's kinetic energy at
    /// the start of the step (a relaxed update; a construction).
    LaggedRelaxed { fraction: f64 },
}

impl ContactInTime {
    /// Whether the contact state is held fixed within each time step.
    pub fn is_lagged(self) -> bool {
        !matches!(self, Self::InSolve)
    }
}

/// The shares of an update [`ContactInTime::LaggedLimited`] tries, the
/// largest first: halvings to 1/16, then the planes' renewal alone (a
/// construction).
pub const LIMITED_SHARES: [f64; 6] = [1.0, 0.5, 0.25, 0.125, 0.0625, 0.0];

/// One update between steps ([`ContactInTime::Lagged`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LaggedUpdate {
    /// The deepest contact point before the update, in a bone or another
    /// body, in metres: the overlap the last step left.
    pub deepest: f64,
    /// The change of the contact's energy the update made, at the shape and
    /// pose it was made in, in joules.
    pub energy: f64,
    /// What the full update would have changed it by, in joules.
    pub proposed: f64,
    /// The share of the pressures' update taken: 1 for the full update, 0
    /// for the planes alone; `None` when nothing was updated.
    pub share: Option<f64>,
}

/// What the last balance ended with, for the next step's start
/// ([`TissuePath::contact_in_time`], [`TissuePath::consistent_start`]).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct LastBalance {
    pub(super) pose: DVector<f64>,
    pub(super) activations: Vec<Vec<f64>>,
}

/// The contact state: pressures against the bones (body, obstacle, point),
/// between paired bodies, and the held planes.
type ContactState = (Vec<Vec<Vec<f64>>>, Vec<Vec<f64>>, Vec<Vec<HeldPlane>>);

/// The pressures a full update proposes: against the bones (body, obstacle,
/// one per point) and between paired bodies (directed pair, one per held
/// plane or point).
type Proposed = (Vec<(usize, usize, Vec<f64>)>, Vec<(usize, Vec<f64>)>);

impl CoupledTissue {
    /// The updates made between steps so far ([`ContactInTime::Lagged`]);
    /// empty otherwise.
    pub fn lagged_updates(&self) -> &[LaggedUpdate] {
        &self.lagged_updates
    }

    fn contact_state(&self) -> ContactState {
        (
            self.multipliers.clone(),
            self.pair_multipliers.clone(),
            self.pair_frozen.clone(),
        )
    }

    fn put_contact_state(&mut self, state: &ContactState) {
        self.multipliers.clone_from(&state.0);
        self.pair_multipliers.clone_from(&state.1);
        self.pair_frozen.clone_from(&state.2);
    }

    /// The contact's energy of every group in `shapes` with the present
    /// state, the bones in pose `kinematics`.
    fn contact_energy(
        &self,
        kinematics: &Kinematics,
        shapes: &[Vec<Vector3<f64>>],
    ) -> Result<f64, CoupledError> {
        let mut total = 0.0;
        for (group, x) in self.groups.iter().zip(shapes) {
            let (bones, rest) = contact_of(group, &self.terms(group, kinematics)?, x, None)?;
            total += bones + rest;
        }
        Ok(total)
    }

    /// The pressures the full update would give in `shapes` (each point's
    /// pressure in the balance found): against the bones, by body and
    /// obstacle, and between paired bodies, by directed pair against the
    /// planes now held; and the deepest point.
    #[allow(clippy::type_complexity)]
    fn proposed_pressures(
        &self,
        kinematics: &Kinematics,
        shapes: &[Vec<Vector3<f64>>],
    ) -> Result<(Vec<(usize, usize, Vec<f64>)>, Vec<(usize, Vec<f64>)>, f64), CoupledError> {
        // Pressures solved for within the searches are not updated
        // ([`super::PathOptions::semismooth`]).
        let solved = self
            .path
            .newton
            .semismooth
            .is_some_and(|options| !options.observe_only);
        let (mut obstacles, mut pairs, mut deepest) = (Vec::new(), Vec::new(), 0.0_f64);
        for (group, shape) in self.groups.iter().zip(shapes) {
            let terms = self.terms(group, kinematics)?;
            for (body, obstacle, term) in &terms.obstacle {
                let gaps = term.gaps(shape);
                let k = term.stiffness();
                let new = gaps
                    .iter()
                    .enumerate()
                    .map(|(point, gap)| {
                        let multiplier = term.multipliers.get(point).copied().unwrap_or(0.0);
                        if solved {
                            return multiplier;
                        }
                        gap.map_or(0.0, |gap| contact_pressure(multiplier, k, gap))
                    })
                    .collect();
                deepest = gaps.iter().flatten().fold(deepest, |d, gap| d.max(-gap));
                obstacles.push((*body, *obstacle, new));
            }
            for (a, b, term) in &terms.body {
                let PairTerm::Mesh(term) = term else {
                    continue;
                };
                let Some(pair) = self
                    .directed_pairs
                    .iter()
                    .position(|pair| pair == &(*a, *b))
                else {
                    continue;
                };
                let k = term.stiffness();
                let new = term
                    .held_gaps(shape)?
                    .iter()
                    .enumerate()
                    .map(|(point, gap)| {
                        let multiplier = term.multipliers.get(point).copied().unwrap_or(0.0);
                        if solved {
                            return multiplier;
                        }
                        gap.map_or(0.0, |gap| contact_pressure(multiplier, k, gap))
                    })
                    .collect();
                deepest = term
                    .gaps(shape)?
                    .iter()
                    .flatten()
                    .fold(deepest, |d, gap| d.max(-gap));
                pairs.push((pair, new));
            }
        }
        Ok((obstacles, pairs, deepest))
    }

    /// Sets the pressures to `old + share (new − old)` and, when paired
    /// bodies are held against planes, takes the planes again in `shapes`
    /// with those pressures. `old` is the state before.
    fn take_update(
        &mut self,
        kinematics: &Kinematics,
        shapes: &[Vec<Vector3<f64>>],
        old: &ContactState,
        proposed: &Proposed,
        share: f64,
    ) -> Result<(), CoupledError> {
        self.put_contact_state(old);
        let blend = |old: &[f64], new: &[f64]| -> Vec<f64> {
            new.iter()
                .enumerate()
                .map(|(index, value)| {
                    let before = old.get(index).copied().unwrap_or(0.0);
                    before + share * (value - before)
                })
                .collect()
        };
        let (obstacles, pairs) = proposed;
        let blended: Vec<(usize, Vec<f64>)> = pairs
            .iter()
            .map(|(pair, new)| (*pair, blend(&old.1[*pair], new)))
            .collect();
        if self.pair_planes {
            // The planes are taken against the planes now held, with the
            // blended pressures.
            let mut planes = Vec::new();
            for (group, shape) in self.groups.iter().zip(shapes) {
                let terms = self.terms(group, kinematics)?;
                for (a, b, term) in &terms.body {
                    let PairTerm::Mesh(term) = term else {
                        continue;
                    };
                    let Some(pair) = self
                        .directed_pairs
                        .iter()
                        .position(|pair| pair == &(*a, *b))
                    else {
                        continue;
                    };
                    let pressures = blended
                        .iter()
                        .find(|(index, _)| *index == pair)
                        .map_or(&[][..], |(_, list)| &list[..]);
                    planes.push((pair, term.freeze(shape, pressures)?));
                }
            }
            for (pair, (list, carried)) in planes {
                self.pair_frozen[pair] = list;
                self.pair_multipliers[pair] = carried;
            }
        } else {
            for (pair, list) in blended {
                self.pair_multipliers[pair] = list;
            }
        }
        for (body, obstacle, new) in obstacles {
            self.multipliers[*body][*obstacle] = blend(&old.0[*body][*obstacle], new);
        }
        Ok(())
    }

    /// The update between steps ([`ContactInTime::Lagged`]): the contact
    /// state taken from `shapes` (where the last step ended) with the bones
    /// in pose `kinematics` (where it ended), its energy booked in
    /// [`Self::augmentation_energy`], and recorded.
    pub(super) fn lagged_update(
        &mut self,
        kinematics: &Kinematics,
        shapes: &[Vec<Vector3<f64>>],
    ) -> Result<(), CoupledError> {
        // The most energy an update may create: none when limited, a share
        // of the kinetic energy when relaxed, any otherwise.
        let allowed = match self.path.contact_in_time {
            ContactInTime::LaggedLimited => Some(0.0),
            ContactInTime::LaggedRelaxed { fraction } => Some(fraction * self.step_kinetic),
            _ => None,
        };
        let limited = allowed.is_some();
        let allowed = allowed.unwrap_or(f64::INFINITY);
        let old = self.contact_state();
        let before = self.contact_energy(kinematics, shapes)?;
        let (obstacles, pairs, deepest) = self.proposed_pressures(kinematics, shapes)?;
        let proposed = (obstacles, pairs);
        let shares: &[f64] = if limited { &LIMITED_SHARES } else { &[1.0] };
        let mut record = LaggedUpdate {
            deepest,
            ..LaggedUpdate::default()
        };
        for &share in shares {
            self.take_update(kinematics, shapes, &old, &proposed, share)?;
            let change = self.contact_energy(kinematics, shapes)? - before;
            if share == 1.0 {
                record.proposed = change;
            }
            if change <= allowed {
                record.energy = change;
                record.share = Some(share);
                break;
            }
        }
        if record.share.is_none() {
            self.put_contact_state(&old);
        }
        self.augmentation_energy += record.energy;
        if let Some(trace) = self.trace {
            trace(&format!(
                "contact updated between steps: deepest point {:.3} mm in, energy {:+.3e} J \
                 (full update {:+.3e} J), share {:?}",
                deepest * 1e3,
                record.energy,
                record.proposed,
                record.share
            ));
        }
        self.lagged_updates.push(record);
        Ok(())
    }

    /// The motion each group starts a step from when it is at rest
    /// ([`TissuePath::consistent_start`]): at rest, with the acceleration
    /// `a₀ = M⁻¹ (f − ∇E(x₀))` of the forces in its present shape, the
    /// bones in pose `kinematics`, at `activations`, and without the step's
    /// own terms (inertia, viscous). `None` for a group already moving or
    /// without mass.
    pub(super) fn consistent_starts(
        &self,
        kinematics: &Kinematics,
        activations: &[Vec<f64>],
    ) -> Result<Vec<Option<NodeMotion>>, CoupledError> {
        let histories: Option<&[FibreHistory]> = None;
        let mut starts = Vec::with_capacity(self.groups.len());
        for group in &self.groups {
            let (None, Some(mass)) = (&group.motion, &group.mass) else {
                starts.push(None);
                continue;
            };
            let terms = self.terms(group, kinematics)?;
            let system = self.system(group, &terms, activations, histories);
            let gradient = system.evaluate(&group.x, None, Curvature::Exact)?.gradient;
            let mut motion = NodeMotion::at_rest(group.x.len());
            for (node, ((acceleration, force), held)) in motion
                .accelerations
                .iter_mut()
                .zip(&gradient)
                .zip(&group.held)
                .enumerate()
            {
                let m = mass.lumped().get(node).copied().unwrap_or(0.0);
                if m <= 0.0 {
                    continue;
                }
                for axis in 0..3 {
                    if !held[axis] {
                        acceleration[axis] = -force[axis] / m;
                    }
                }
            }
            starts.push(Some(motion));
        }
        Ok(starts)
    }
}
