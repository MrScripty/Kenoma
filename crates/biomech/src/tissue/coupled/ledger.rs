//! The energy ledger of the tissue (round P9): where the energy of each
//! balance or time step went, line by line, as a diagnostic that changes no
//! result ([`CoupledTissue::ledger`]).
//!
//! **The identity.** At the end of a step the free nodes balance the
//! gradient of the step's potential, `Π = I + S + C + G + V`: the inertia
//! term `I` ([`super::super::dynamics::Inertia`]), the bodies' own energy `S`
//! (passive and active fibres, ground substance; over the step when the
//! fibres depend on rate), the contact and tie terms `C` (with the contact
//! state `s` — the augmented Lagrangian's pressures and the held planes —
//! and the skeleton's pose `q`), the weight `G` and the viscous term `V`
//! ([`super::super::viscosity`]). With `Δx = x₁ − x₀`, each force is
//! taken as the mean of its value at the end of the last balance and at the
//! end of this one, `f̄ = ½ (∇Π₀(x₀) + ∇Π₁(x₁))`, each with its own step's
//! potential (the trapezoidal rule of quadrature, second order; where the
//! last balance's forces are not known, the end's alone). `Δx · f̄` is the
//! work of the bound nodes' reactions (held coordinates) plus the work of
//! what is left unbalanced at the free ones. With the mean, the
//! trapezoidal rule's inertial work `Δx · M (a₀ + a₁)/2` is exactly its
//! change of kinetic energy, so its numerical line holds only its error on
//! a nonlinear body. Each piece is split into a change of a state function
//! and what the quadrature adds to it (all forces below are means):
//!
//! - inertia: `Δx · ∇I = ΔK + D_inertia` (`K` the kinetic energy at the
//!   step's ends, `D_inertia` the integrator's own loss or gain);
//! - elastic: `Δx · ∇U = ΔU + D_elastic`, `U` the bodies' energy with every
//!   activation zero (ground substance and passive fibres);
//! - muscles: the rest of `∇S`, the active fibres' force: their work is
//!   `W_muscle = −Δx · (∇S − ∇U)`;
//! - contact: `Δx · ∇C = T + D_contact`, with `T` the tissue's share of the
//!   change below;
//! - weight: `Δx · ∇G = ΔG` exactly (a linear potential; any difference is
//!   rounding, added to the numerical line);
//! - viscous: `Δx · ∇V`, the work of the viscous force, dissipated;
//! - Prony laws (round P14, [`super::super::prony`]): `Δx · ∇P = ΔB +
//!   D_prony`, `B` the laws' stored energy (the matrix's equilibrium part,
//!   the branches' free energy and the fibres' relaxed curve less the
//!   body's own), `D_prony` their dissipation, quadrature included.
//!
//! The change of the contact's stored energy from the start,
//! `C(x₀; s₀, q₀)`, to the end, `C(x₁; s₁, q₁)`, is split three ways, all
//! but the first with the end's contact state `s₁` (`Cᵢⱼ = C(xᵢ; s₁, qⱼ)`):
//!
//! - **contact update** `C(x₀; s₁, q₀) − C(x₀; s₀, q₀)`: the energy the
//!   change of contact state (pressures and held planes updated within the
//!   solve) put into the potential, at the step's start shape and pose: work
//!   done by no modelled agent (r13b section 6.3). Its own line, so that a
//!   later `contact=lagged` can be compared on it: an update made between
//!   steps, at the end shape and pose of one step, is exactly this line of
//!   the next. The pressures' own record of their updates, each measured at
//!   the shape where it was made ([`CoupledTissue::augmentation_energy`]),
//!   is reported beside it.
//! - the tissue's share `T = ∫₀¹ ∇ₓC(x(s), q(s)) · Δx ds` along the step's
//!   straight path in shape and pose, by Gauss quadrature on panels: the
//!   contact force's work on the tissue's motion;
//! - **bones through contact** `C₁₁ − C(x₀; s₁, q₀) − T`: the rest, the
//!   moving obstacles' work. (Valued at the step's ends alone, a bone that
//!   moves a few millimetres in a step into the start shape, or the tissue
//!   into the start pose, gives a penetration energy far from either path,
//!   and the numerical line has to take it back: on the curl's first turn,
//!   ±2 J.)
//!
//! Then
//!
//! ```text
//! W_muscle + W_bones,bound + W_bones,contact + W_external + W_contact-update
//!   = ΔK + ΔU + ΔC + ΔG + D_viscous + D_numerical + residual
//! ```
//!
//! with `D_numerical = D_inertia + D_elastic + D_contact (+ rounding of the
//! weight)`. The residual is minus the work of the unbalanced force at the
//! free nodes (reported as `newton`) plus rounding: what the balance left
//! unaccounted. `D_numerical` is the step's numerical dissipation: zero for
//! the trapezoidal rule on a linear body, `½ Δvᵀ M Δv + ½ Δxᵀ K Δx` a step
//! for backward Euler on one (r13b section 10.3, item 4).
//!
//! External loads: the tissue has none besides its weight, which is a state
//! line (`G`); the column is kept for a body loaded otherwise.

use nalgebra::{DVector, Vector3};

use super::super::dynamics::NodeMotion;
use super::super::mesh_contact::HeldPlane;
use super::super::solid::{Curvature, FibreHistory};
use super::super::system::EnergyTerm;
use super::{CoupledError, CoupledTissue, Group, GroupTerms};

/// The forces of each term on every node of one group at the end of a
/// balance, as the ledger splits them.
#[derive(Clone, Debug)]
pub(in crate::tissue) struct Forces {
    solid: Vec<Vector3<f64>>,
    elastic: Vec<Vector3<f64>>,
    contact: Vec<Vector3<f64>>,
    weight: Vec<Vector3<f64>>,
    inertia: Vec<Vector3<f64>>,
    viscous: Vec<Vector3<f64>>,
    prony: Vec<Vector3<f64>>,
}

/// What the ledger keeps of the end of a balance for the next one.
#[derive(Clone, Debug)]
pub(in crate::tissue) struct Start {
    pose: DVector<f64>,
    forces: Vec<Forces>,
}

/// The mean of `now` and `then` when there is a `then`.
fn mean(now: &[Vector3<f64>], then: Option<&[Vector3<f64>]>) -> Vec<Vector3<f64>> {
    match then {
        Some(then) if then.len() == now.len() => {
            now.iter().zip(then).map(|(a, b)| (a + b) * 0.5).collect()
        }
        _ => now.to_vec(),
    }
}
use crate::multibody::{Kinematics, Multibody};

/// Panels of the two-point Gauss rule for the contact's work along a step
/// ([`CoupledTissue::contact_work_along`]).
const CONTACT_PANELS: usize = 4;

/// The header of [`EnergyStep::csv_row`]'s columns.
pub const LEDGER_CSV_HEADER: &str = "step,time_step,kinetic,elastic,contact,gravitational,\
d_kinetic,d_elastic,d_contact,d_gravitational,muscle_work,bone_work_bound,\
bone_work_contact,external_work,contact_update,contact_update_in_solve,viscous,\
numerical,numerical_inertia,numerical_elastic,numerical_contact,newton,residual,\
prony_stored,d_prony_stored,prony";

/// One balance or time step of the ledger, in joules. State values
/// (`kinetic`, `elastic`, `contact`, `gravitational`) are at the end; the
/// rest are over the step. See the module description for each line.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnergyStep {
    /// The step's length, in seconds; `None` for a balance without a step.
    pub time_step: Option<f64>,
    pub kinetic: f64,
    /// Ground substance and passive fibres.
    pub elastic: f64,
    /// Contact with bones, between bodies, and ties, and the channels'
    /// contents ([`super::channels`]); since tissue round T30 also the
    /// anchors and the tendon lines ([`held_of`]).
    pub contact: f64,
    /// The tissue's gravitational energy (zero without its weight).
    pub gravitational: f64,
    pub d_kinetic: f64,
    pub d_elastic: f64,
    pub d_contact: f64,
    pub d_gravitational: f64,
    /// Work of the active fibres on the tissue.
    pub muscle_work: f64,
    /// Work of the bones on the tissue through the bound nodes.
    pub bone_work_bound: f64,
    /// Work of the bones on the tissue through contact (obstacles moving).
    pub bone_work_contact: f64,
    /// Work of other applied loads (none in [`CoupledTissue`]).
    pub external_work: f64,
    /// Energy the changes of contact state put into the potential, at the
    /// step's start shape.
    pub contact_update: f64,
    /// The same changes as the pressures' updates record them, each at the
    /// shape where it was made ([`CoupledTissue::augmentation_energy`]).
    pub contact_update_in_solve: f64,
    /// Energy dissipated by the viscous damping.
    pub viscous: f64,
    /// Numerical dissipation of the step (positive: lost).
    pub numerical: f64,
    pub numerical_inertia: f64,
    pub numerical_elastic: f64,
    pub numerical_contact: f64,
    /// Work of the force left unbalanced at the free nodes.
    pub newton: f64,
    /// In − (changes + dissipation): what is not accounted for.
    pub residual: f64,
    /// The Prony laws' stored energy at the end (round P14).
    pub prony_stored: f64,
    pub d_prony_stored: f64,
    /// Energy the Prony laws dissipated: their forces' work less the
    /// change of their stored energy.
    pub prony: f64,
}

impl EnergyStep {
    /// A line for a step whose ledger could not be made.
    fn failed(time_step: Option<f64>) -> Self {
        let nan = f64::NAN;
        Self {
            time_step,
            kinetic: nan,
            elastic: nan,
            contact: nan,
            gravitational: nan,
            d_kinetic: nan,
            d_elastic: nan,
            d_contact: nan,
            d_gravitational: nan,
            muscle_work: nan,
            bone_work_bound: nan,
            bone_work_contact: nan,
            external_work: nan,
            contact_update: nan,
            contact_update_in_solve: nan,
            viscous: nan,
            numerical: nan,
            numerical_inertia: nan,
            numerical_elastic: nan,
            numerical_contact: nan,
            newton: nan,
            residual: nan,
            prony_stored: nan,
            d_prony_stored: nan,
            prony: nan,
        }
    }

    /// Everything that went in: muscles, bones, other loads and the
    /// contact updates.
    pub fn work_in(&self) -> f64 {
        self.muscle_work
            + self.bone_work_bound
            + self.bone_work_contact
            + self.external_work
            + self.contact_update
    }

    /// The line as comma-separated values, numbered `step`, in the order of
    /// [`LEDGER_CSV_HEADER`].
    pub fn csv_row(&self, step: usize) -> String {
        let values = [
            self.time_step.unwrap_or(0.0),
            self.kinetic,
            self.elastic,
            self.contact,
            self.gravitational,
            self.d_kinetic,
            self.d_elastic,
            self.d_contact,
            self.d_gravitational,
            self.muscle_work,
            self.bone_work_bound,
            self.bone_work_contact,
            self.external_work,
            self.contact_update,
            self.contact_update_in_solve,
            self.viscous,
            self.numerical,
            self.numerical_inertia,
            self.numerical_elastic,
            self.numerical_contact,
            self.newton,
            self.residual,
            self.prony_stored,
            self.d_prony_stored,
            self.prony,
        ];
        let mut row = step.to_string();
        for value in values {
            row.push(',');
            row.push_str(&format!("{value:.9e}"));
        }
        row
    }

    /// The lines of `steps` added up (state values are the last line's).
    pub fn total(steps: &[EnergyStep]) -> EnergyStep {
        let mut sum = EnergyStep::default();
        for step in steps {
            sum.time_step = Some(sum.time_step.unwrap_or(0.0) + step.time_step.unwrap_or(0.0));
            (sum.kinetic, sum.elastic, sum.contact, sum.gravitational) =
                (step.kinetic, step.elastic, step.contact, step.gravitational);
            sum.d_kinetic += step.d_kinetic;
            sum.d_elastic += step.d_elastic;
            sum.d_contact += step.d_contact;
            sum.d_gravitational += step.d_gravitational;
            sum.muscle_work += step.muscle_work;
            sum.bone_work_bound += step.bone_work_bound;
            sum.bone_work_contact += step.bone_work_contact;
            sum.external_work += step.external_work;
            sum.contact_update += step.contact_update;
            sum.contact_update_in_solve += step.contact_update_in_solve;
            sum.viscous += step.viscous;
            sum.numerical += step.numerical;
            sum.numerical_inertia += step.numerical_inertia;
            sum.numerical_elastic += step.numerical_elastic;
            sum.numerical_contact += step.numerical_contact;
            sum.newton += step.newton;
            sum.residual += step.residual;
            sum.prony_stored = step.prony_stored;
            sum.d_prony_stored += step.d_prony_stored;
            sum.prony += step.prony;
        }
        sum
    }
}

/// The state at the start of a step that the ledger needs.
pub(in crate::tissue) struct Before<'a> {
    pub(in crate::tissue) shapes: &'a [Vec<Vector3<f64>>],
    pub(in crate::tissue) multipliers: &'a [Vec<Vec<f64>>],
    pub(in crate::tissue) pair_multipliers: &'a [Vec<f64>],
    pub(in crate::tissue) pair_frozen: &'a [Vec<HeldPlane>],
    pub(in crate::tissue) kinetic: f64,
    pub(in crate::tissue) contact_update_in_solve: f64,
}

fn work(dx: &[Vector3<f64>], gradient: &[Vector3<f64>]) -> f64 {
    dx.iter().zip(gradient).map(|(d, g)| d.dot(g)).sum()
}

/// Energy of `term` at `x`, adding its gradient to `gradient` when given.
fn energy_of(
    term: &dyn EnergyTerm,
    x: &[Vector3<f64>],
    gradient: Option<&mut [Vector3<f64>]>,
) -> Result<f64, CoupledError> {
    match gradient {
        Some(gradient) => Ok(term.accumulate(x, gradient, None, Curvature::Exact)?),
        None => {
            let mut scratch = vec![Vector3::zeros(); x.len()];
            Ok(term.accumulate(x, &mut scratch, None, Curvature::Exact)?)
        }
    }
}

/// The contact and tie energy of a group at `x`: with bones, and the rest
/// (between bodies and ties), adding the gradient when given.
pub(super) fn contact_of(
    group: &Group,
    terms: &GroupTerms<'_>,
    x: &[Vector3<f64>],
    mut gradient: Option<&mut [Vector3<f64>]>,
) -> Result<(f64, f64), CoupledError> {
    let mut with_bones = 0.0;
    for (_, _, term) in &terms.obstacle {
        with_bones += energy_of(term, x, gradient.as_deref_mut())?;
    }
    let mut rest = 0.0;
    for (_, _, term) in &terms.body {
        rest += energy_of(term, x, gradient.as_deref_mut())?;
    }
    for (_, _, tie) in &group.ties {
        rest += energy_of(tie, x, gradient.as_deref_mut())?;
    }
    // the channels' contents (neurovascular round 2): a stored energy of
    // the shape and the carrying link's pose, booked as contact is
    for channel in &terms.channels {
        rest += energy_of(channel, x, gradient.as_deref_mut())?;
    }
    Ok((with_bones, rest))
}

/// The energy of the terms that hold the tissue to the bones besides the
/// bound nodes (tissue round T30): the anchors and the tendons that run on
/// from bodies as lines, both stored energies of the shape and the
/// skeleton's pose, booked as contact with bones is, adding the gradient
/// when given. (Before round T30 the ledger left the tendon lines out, so
/// that their work fell into its residual and numerical lines.)
pub(super) fn held_of(
    terms: &GroupTerms<'_>,
    x: &[Vector3<f64>],
    mut gradient: Option<&mut [Vector3<f64>]>,
) -> Result<f64, CoupledError> {
    let mut held = 0.0;
    for (_, _, anchor) in &terms.anchors {
        held += energy_of(anchor, x, gradient.as_deref_mut())?;
    }
    for (_, tendon) in &terms.tendons {
        held += energy_of(tendon, x, gradient.as_deref_mut())?;
    }
    Ok(held)
}

impl CoupledTissue {
    /// The kinetic energy of the groups moving with `motions`.
    pub(super) fn kinetic_of(&self, motions: &[Option<NodeMotion>]) -> f64 {
        let Some(inertia) = self.dynamics.inertia else {
            return 0.0;
        };
        self.groups
            .iter()
            .zip(motions)
            .filter_map(|(group, motion)| {
                Some(
                    group
                        .mass
                        .as_ref()?
                        .kinetic_energy(inertia.mass, &motion.as_ref()?.velocities),
                )
            })
            .sum()
    }

    /// The ledger's line for the balance just found: from `before` to
    /// `shapes`, with the skeleton in pose `q`, the contact state now that
    /// of the end and every step term (inertia, viscous) still in place.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn ledger_step(
        &mut self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
        histories: Option<&[FibreHistory]>,
        before: Before<'_>,
        shapes: &[Vec<Vector3<f64>>],
        kinetic_after: f64,
        time_step: Option<f64>,
    ) -> (EnergyStep, Option<Start>) {
        self.try_ledger_step(
            skeleton,
            q,
            activations,
            histories,
            &before,
            shapes,
            kinetic_after,
            time_step,
        )
        .map(|(line, start)| (line, Some(start)))
        .unwrap_or_else(|_| (EnergyStep::failed(time_step), None))
    }

    #[allow(clippy::too_many_arguments)]
    fn try_ledger_step(
        &mut self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
        histories: Option<&[FibreHistory]>,
        before: &Before<'_>,
        shapes: &[Vec<Vector3<f64>>],
        kinetic_after: f64,
        time_step: Option<f64>,
    ) -> Result<(EnergyStep, Start), CoupledError> {
        let end = skeleton.kinematics(q)?;
        let start_pose = match &self.ledger_start {
            Some(start) if start.pose.len() == q.len() => start.pose.clone(),
            _ => q.clone(),
        };
        let previous = self
            .ledger_start
            .as_ref()
            .filter(|start| start.forces.len() == self.groups.len())
            .map(|start| &start.forces);
        let mut kept = Vec::with_capacity(self.groups.len());
        let start = skeleton.kinematics(&start_pose)?;
        let mut line = EnergyStep {
            time_step,
            kinetic: kinetic_after,
            d_kinetic: kinetic_after - before.kinetic,
            contact_update_in_solve: before.contact_update_in_solve,
            ..EnergyStep::default()
        };
        let mut contact_end = 0.0;
        let (mut elastic_start, mut gravity_start) = (0.0, 0.0);
        for (index, group) in self.groups.iter().enumerate() {
            let (x0, x1) = (&before.shapes[index], &shapes[index]);
            let size = x1.len();
            let dx: Vec<Vector3<f64>> = x1.iter().zip(x0.iter()).map(|(a, b)| a - b).collect();
            let terms = self.terms(group, &end)?;
            let mut solid = vec![Vector3::zeros(); size];
            let mut elastic = vec![Vector3::zeros(); size];
            for (slot, &body) in group.bodies.iter().enumerate() {
                let body_solid = &self.bodies[body].solid;
                let range = group.offsets[slot]..group.offsets[slot] + body_solid.node_count();
                let acts = &activations[body];
                let relaxed = vec![0.0; acts.len()];
                let own = match histories {
                    Some(list) => body_solid.assemble_over_step(
                        &x1[range.clone()],
                        acts,
                        &list[body],
                        None,
                    )?,
                    None => body_solid.assemble(&x1[range.clone()], acts, None)?,
                };
                let passive_end = body_solid.assemble(&x1[range.clone()], &relaxed, None)?;
                let passive_start = body_solid.assemble(&x0[range.clone()], &relaxed, None)?;
                for (node, (g, p)) in range.zip(own.gradient.iter().zip(&passive_end.gradient)) {
                    solid[node] += g;
                    elastic[node] += p;
                }
                line.elastic += passive_end.energy;
                elastic_start += passive_start.energy;
            }
            // Soft-tissue rounds ST2/ST3: a layer body's skin and fat are
            // passive elastic tissue.
            for layer in &terms.layers {
                let mut gradient = vec![Vector3::zeros(); size];
                line.elastic += energy_of(layer, x1, Some(&mut gradient))?;
                elastic_start += energy_of(layer, x0, None)?;
                for ((s, e), g) in solid.iter_mut().zip(elastic.iter_mut()).zip(&gradient) {
                    *s += g;
                    *e += g;
                }
            }
            let mut contact = vec![Vector3::zeros(); size];
            let (bones, rest) = contact_of(group, &terms, x1, Some(&mut contact))?;
            let bones = bones + held_of(&terms, x1, Some(&mut contact))?;
            contact_end += bones + rest;
            let mut weight = vec![Vector3::zeros(); size];
            if let Some(term) = &terms.weight {
                line.gravitational += energy_of(term, x1, Some(&mut weight))?;
                gravity_start += energy_of(term, x0, None)?;
            }
            let mut inertia = vec![Vector3::zeros(); size];
            if let Some(term) = &terms.inertia {
                energy_of(term, x1, Some(&mut inertia))?;
            }
            let mut viscous = vec![Vector3::zeros(); size];
            if let Some(term) = &terms.viscous {
                energy_of(term, x1, Some(&mut viscous))?;
            }
            let mut prony = vec![Vector3::zeros(); size];
            if let Some(term) = &terms.viscoelastic {
                energy_of(term, x1, Some(&mut prony))?;
                let (before_stored, after_stored) = self.viscoelastic_stored(group, x0, x1)?;
                line.prony_stored += after_stored;
                line.d_prony_stored += after_stored - before_stored;
            }
            let then = previous.map(|list| &list[index]);
            let forces = Forces {
                solid: mean(&solid, then.map(|f| &f.solid[..])),
                elastic: mean(&elastic, then.map(|f| &f.elastic[..])),
                contact: mean(&contact, then.map(|f| &f.contact[..])),
                weight: mean(&weight, then.map(|f| &f.weight[..])),
                inertia: mean(&inertia, then.map(|f| &f.inertia[..])),
                viscous: mean(&viscous, then.map(|f| &f.viscous[..])),
                prony: mean(&prony, then.map(|f| &f.prony[..])),
            };
            let elastic_work = work(&dx, &forces.elastic);
            line.muscle_work -= work(&dx, &forces.solid) - elastic_work;
            line.numerical_elastic += elastic_work;
            line.numerical_contact += work(&dx, &forces.contact);
            line.numerical_inertia += work(&dx, &forces.inertia);
            line.numerical += work(&dx, &forces.weight);
            line.viscous += work(&dx, &forces.viscous);
            line.prony += work(&dx, &forces.prony);
            for (node, (step, held)) in dx.iter().zip(&group.held).enumerate() {
                let total = forces.solid[node]
                    + forces.contact[node]
                    + forces.weight[node]
                    + forces.inertia[node]
                    + forces.viscous[node]
                    + forces.prony[node];
                for axis in 0..3 {
                    let piece = step[axis] * total[axis];
                    if held[axis] {
                        line.bone_work_bound += piece;
                    } else {
                        line.newton += piece;
                    }
                }
            }
            kept.push(Forces {
                solid,
                elastic,
                contact,
                weight,
                inertia,
                viscous,
                prony,
            });
        }
        // The contact with the end's state at the start shape and pose, and
        // the tissue's share of its change along the step's straight path.
        let (_, start_shape_start_pose) = self.contact_at(before.shapes, &end, &start)?;
        let tissue_part =
            self.contact_work_along(skeleton, &start_pose, q, before.shapes, shapes)?;
        // The contact at the start shape and pose with the start's state.
        let mut multipliers = before.multipliers.to_vec();
        let mut pair_multipliers = before.pair_multipliers.to_vec();
        let mut pair_frozen = before.pair_frozen.to_vec();
        std::mem::swap(&mut self.multipliers, &mut multipliers);
        std::mem::swap(&mut self.pair_multipliers, &mut pair_multipliers);
        std::mem::swap(&mut self.pair_frozen, &mut pair_frozen);
        let old_state = self.contact_at(before.shapes, &end, &start);
        std::mem::swap(&mut self.multipliers, &mut multipliers);
        std::mem::swap(&mut self.pair_multipliers, &mut pair_multipliers);
        std::mem::swap(&mut self.pair_frozen, &mut pair_frozen);
        let (_, start_state_start_pose) = old_state?;

        line.contact = contact_end;
        line.d_elastic = line.elastic - elastic_start;
        line.d_contact = contact_end - start_state_start_pose;
        line.d_gravitational = line.gravitational - gravity_start;
        // The change of state, at the start shape and pose.
        line.contact_update = start_shape_start_pose - start_state_start_pose;
        // With the end's state, the change from (x₀, q₀) to (x₁, q₁) less
        // the tissue's share is the bones'.
        line.bone_work_contact = contact_end - start_shape_start_pose - tissue_part;
        // The quadrature's work less the change of each state function.
        line.numerical -= line.d_gravitational;
        line.numerical_elastic -= line.d_elastic;
        line.numerical_contact -= tissue_part;
        line.numerical_inertia -= line.d_kinetic;
        line.numerical += line.numerical_elastic + line.numerical_contact + line.numerical_inertia;
        line.prony -= line.d_prony_stored;
        line.residual = line.work_in()
            - (line.d_kinetic
                + line.d_elastic
                + line.d_contact
                + line.d_gravitational
                + line.d_prony_stored
                + line.viscous
                + line.prony
                + line.numerical);
        Ok((
            line,
            Start {
                pose: q.clone(),
                forces: kept,
            },
        ))
    }

    /// `∫₀¹ ∇ₓC(x(s), q(s)) · Δx ds` along the straight path from
    /// (`starts`, `start_pose`) to (`ends`, `end_pose`) with the present
    /// contact state: the work of the contact forces on the tissue's
    /// motion while the bones move too, by the two-point Gauss rule on
    /// [`CONTACT_PANELS`] panels (the contact is a stiff, kinked function of
    /// both, so one evaluation at each end does not do).
    fn contact_work_along(
        &self,
        skeleton: &Multibody,
        start_pose: &DVector<f64>,
        end_pose: &DVector<f64>,
        starts: &[Vec<Vector3<f64>>],
        ends: &[Vec<Vector3<f64>>],
    ) -> Result<f64, CoupledError> {
        let point = 0.5 / 3.0_f64.sqrt();
        let mut total = 0.0;
        for panel in 0..CONTACT_PANELS {
            for offset in [0.5 - point, 0.5 + point] {
                let s = (panel as f64 + offset) / CONTACT_PANELS as f64;
                let pose = start_pose + (end_pose - start_pose) * s;
                let kinematics = skeleton.kinematics(&pose)?;
                for ((group, x0), x1) in self.groups.iter().zip(starts).zip(ends) {
                    let x: Vec<Vector3<f64>> =
                        x0.iter().zip(x1).map(|(a, b)| a + (b - a) * s).collect();
                    let mut gradient = vec![Vector3::zeros(); x.len()];
                    let terms = self.terms(group, &kinematics)?;
                    contact_of(group, &terms, &x, Some(&mut gradient))?;
                    held_of(&terms, &x, Some(&mut gradient))?;
                    let dx: Vec<Vector3<f64>> = x0.iter().zip(x1).map(|(a, b)| b - a).collect();
                    total += work(&dx, &gradient) * 0.5 / CONTACT_PANELS as f64;
                }
            }
        }
        Ok(total)
    }

    /// The contact energy of every group at `shapes` with the present
    /// contact state, the bones in pose `end` and in pose `start`.
    fn contact_at(
        &self,
        shapes: &[Vec<Vector3<f64>>],
        end: &Kinematics,
        start: &Kinematics,
    ) -> Result<(f64, f64), CoupledError> {
        let (mut at_end, mut at_start) = (0.0, 0.0);
        for (group, x) in self.groups.iter().zip(shapes) {
            let terms = self.terms(group, end)?;
            let (bones, rest) = contact_of(group, &terms, x, None)?;
            at_end += bones + rest + held_of(&terms, x, None)?;
            let terms = self.terms(group, start)?;
            let (bones, rest) = contact_of(group, &terms, x, None)?;
            at_start += bones + rest + held_of(&terms, x, None)?;
        }
        Ok((at_end, at_start))
    }
}
