//! Tissue round 15: the forearm's muscles that have no body, as line
//! muscles beside the bodies.
//!
//! Before this round the tissue elbow left out every muscle without a body:
//! the finger flexors and extensors, the wrist's muscles, anconeus and the
//! rest pulled nothing across the elbow. Now each of them
//! ([`crate::tissue_arm::forearm_line_muscles`]) acts on the bones as the
//! line model has it: its whole path, its activation and its tension
//! (rigid tendon, as the controller's line model), on the skeleton the
//! tissue moves. The nine muscles with bodies stay bodies only.
//!
//! **The controller.** It reasons with a line model of the bodies' line
//! muscles and these together. With the object in the grasp, that model has
//! the grasp free, closed on the handle and held there by the finger
//! muscles against the handle's push, as the line model's own curl does
//! (`tests/atlas_lift.rs`), so the finger flexors carry the squeeze; the
//! skeleton the tissue moves keeps the grasp held, as before, and the line
//! muscles' pull on it is their pull in that pose. The controller's estimate
//! of the model's error still compares the bodies with their own line
//! muscles: the line muscles beside them are exact in its picture.
//!
//! **What they do not do.** They have no volume: they press on no body and
//! no bone, and no body presses on them. That waits for their bodies
//! (`complete-arm-roadmap.md`, step 5).

use biomech::model::{Model, ModelError, Tendon};
use biomech::task::Target;
use nalgebra::DVector;

use crate::definition::ArmDefinition;
use crate::grasp::{Hold, GRASP};
use crate::tissue_arm::{forearm_line_muscles, grasped_line_definition, TissueArmError, ELBOW};
use crate::tissue_definition::TissueDefinition;
use crate::Arm;

use super::{ElbowError, Forearm, HELD_JOINTS};

/// The line muscles beside the bodies, and the controller that drives both.
pub struct LineMuscles {
    /// The muscles, in the order of [`Self::activations`].
    pub names: Vec<String>,
    /// These muscles alone, on the skeleton the tissue moves (the elbow, and
    /// since tissue round 23 the forearm's rotation when that skeleton turns
    /// it): their joint force on it.
    pub on_skeleton: Model,
    /// Tissue round 23: the elbow's coordinate in [`Self::on_skeleton`], and
    /// the forearm's rotation's when the skeleton turns it.
    pub skeleton_elbow: usize,
    pub skeleton_forearm: Option<usize>,
    /// The controller's line model: the bodies' line muscles (their peak
    /// forces from the bodies' volumes, [`crate::tissue_arm::line_peak_force`])
    /// and these, with the grasp free when the object is held in it.
    pub controller: Model,
    /// The arm of [`Self::controller`].
    pub controller_arm: Arm,
    /// The elbow's coordinate in the controller's model.
    pub elbow: usize,
    /// Tissue round 23: the forearm's rotation's coordinate in the
    /// controller's model, when the controller balances it.
    pub forearm: Option<usize>,
    /// The controller's reference pose: every coordinate but the elbow is
    /// held there (the grasp closed on the handle).
    pub reference: DVector<f64>,
    /// Index in the controller's model of each body's line muscle, in the
    /// order of the bodies.
    pub body_index: Vec<usize>,
    /// Index in the controller's model of each line muscle.
    pub line_index: Vec<usize>,
    /// One activation per line muscle.
    pub activations: Vec<f64>,
    /// The line muscles' joint force on the skeleton at the end of the last
    /// step, for the account of their work; `None` before the first.
    pub last_force: Option<DVector<f64>>,
}

/// Tissue round 23: the joints held in the controller's model and in the
/// skeleton the tissue moves ([`LineMuscles::with_skeleton`]).
#[derive(Clone, Copy, Debug)]
pub struct HeldJoints<'a> {
    pub controller: &'a [&'a str],
    pub skeleton: &'a [&'a str],
}

impl LineMuscles {
    /// The forearm's muscles of `definition` without a body in `tissue`,
    /// beside the bodies `bodies` (in their order), at `activation`, for
    /// the tissue elbow holding `load` kilograms as `hold` says, with the
    /// joints `held` held in the controller's model (the wrist balanced or
    /// not, tissue round 16; the forearm's rotation, tissue round 22:
    /// [`super::controller_held`]) and joint damping `damping` (N·m·s/rad)
    /// on every coordinate of the controller.
    pub fn new(
        definition: &ArmDefinition,
        tissue: &TissueDefinition,
        bodies: &[&str],
        (load, hold): (f64, Hold),
        held: &[&str],
        damping: f64,
        activation: f64,
    ) -> Result<Self, ElbowError> {
        Self::with_skeleton(
            definition,
            tissue,
            bodies,
            (load, hold),
            HeldJoints {
                controller: held,
                skeleton: &HELD_JOINTS,
            },
            damping,
            activation,
        )
    }

    /// Tissue round 23: [`Self::new`] with the joints `held.skeleton` held in
    /// the skeleton the tissue moves (the elbow alone in [`Self::new`];
    /// with the forearm's rotation too when it turns,
    /// [`super::skeleton_held`]) and `held.controller` in the controller's
    /// model.
    pub fn with_skeleton(
        definition: &ArmDefinition,
        tissue: &TissueDefinition,
        bodies: &[&str],
        (load, hold): (f64, Hold),
        held: HeldJoints<'_>,
        damping: f64,
        activation: f64,
    ) -> Result<Self, ElbowError> {
        let full = match hold {
            Hold::Welded => definition.clone(),
            Hold::Grasp => definition.clone().grasping(load)?,
        };
        let names = forearm_line_muscles(&full, tissue);
        let kept: Vec<&str> = names.iter().map(String::as_str).collect();
        let skeleton_definition =
            grasped_line_definition(definition, tissue, &[], &kept, held.skeleton, load, hold)?;
        let skeleton_definition = match hold {
            Hold::Welded => skeleton_definition,
            Hold::Grasp => skeleton_definition.holding(&[GRASP]),
        };
        let skeleton_arm = Arm::assemble(skeleton_definition, Tendon::Rigid)?;
        let skeleton_elbow = skeleton_arm
            .coordinate(ELBOW)
            .ok_or(ElbowError::NotAnElbow {
                found: skeleton_arm.coordinates.len(),
            })?;
        let skeleton_forearm = skeleton_arm.coordinate(Forearm::COORDINATE);
        let on_skeleton = skeleton_arm.model;
        // Its muscles are the line muscles, in their order.
        if let Some(muscle) = on_skeleton
            .muscles()
            .iter()
            .zip(&names)
            .find(|(muscle, name)| muscle.name != **name)
            .map(|(muscle, _)| muscle.name.clone())
            .or_else(|| {
                (on_skeleton.muscles().len() != names.len()).then(|| "a line muscle".to_owned())
            })
        {
            return Err(TissueArmError::UnknownMuscle(muscle).into());
        }
        let controller_definition = grasped_line_definition(
            definition,
            tissue,
            bodies,
            &kept,
            held.controller,
            load,
            hold,
        )?;
        let controller_arm = Arm::assemble(controller_definition, Tendon::Rigid)?;
        let coordinates = controller_arm.coordinates.len();
        let controller = controller_arm
            .model
            .clone()
            .with_damping(DVector::from_element(coordinates, damping))?;
        let elbow = controller_arm
            .coordinate(ELBOW)
            .ok_or(ElbowError::NotAnElbow { found: coordinates })?;
        let forearm = controller_arm.coordinate(Forearm::COORDINATE);
        let index = |name: &str| {
            controller_arm
                .muscle(name)
                .ok_or_else(|| TissueArmError::UnknownMuscle(name.into()))
        };
        let body_index = bodies
            .iter()
            .map(|name| index(name))
            .collect::<Result<_, _>>()?;
        let line_index = kept
            .iter()
            .map(|name| index(name))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            activations: vec![activation; names.len()],
            names,
            on_skeleton,
            skeleton_elbow,
            skeleton_forearm,
            reference: controller_arm.reference_pose(),
            controller,
            controller_arm,
            elbow,
            forearm,
            body_index,
            line_index,
            last_force: None,
        })
    }

    /// The controller's state with the elbow at `q` turning at `qd`, every
    /// other coordinate still at the reference, the bodies' line muscles at
    /// `bodies` and the line muscles at their present activations.
    pub fn controller_state(
        &self,
        q: f64,
        qd: f64,
        bodies: &[f64],
    ) -> Result<DVector<f64>, ModelError> {
        self.controller_state_turned(q, qd, None, bodies)
    }

    /// Tissue round 23: [`Self::controller_state`] with the forearm's
    /// rotation at `forearm` (angle and speed) when given and the controller
    /// has it free, at its reference and still otherwise.
    pub fn controller_state_turned(
        &self,
        q: f64,
        qd: f64,
        forearm: Option<[f64; 2]>,
        bodies: &[f64],
    ) -> Result<DVector<f64>, ModelError> {
        let pose = self.controller_pose(q, forearm);
        let mut speeds = DVector::zeros(pose.len());
        speeds[self.elbow] = qd;
        if let (Some(index), Some([_, speed])) = (self.forearm, forearm) {
            speeds[index] = speed;
        }
        let mut activations = vec![0.0; self.controller.muscles().len()];
        for (&index, &activation) in self.body_index.iter().zip(bodies) {
            activations[index] = activation;
        }
        for (&index, &activation) in self.line_index.iter().zip(&self.activations) {
            activations[index] = activation;
        }
        self.controller.pack(&pose, &speeds, &activations, &[])
    }

    /// The elbow's target `elbow` (one coordinate) as the controller's,
    /// every other coordinate held still at the reference.
    pub fn target(&self, elbow: &Target) -> Target {
        let mut target = Target::hold(self.reference.clone());
        target.q[self.elbow] = elbow.q[0];
        target.qd[self.elbow] = elbow.qd[0];
        target.qdd[self.elbow] = elbow.qdd[0];
        target
    }

    /// Tissue round 16: the elbow's target `elbow` as the controller's (as
    /// [`Self::target`]) with its accelerations changed so that the wanted
    /// joint forces change by `-correction` N·m at the elbow and by nothing
    /// at the other coordinates: `δq̈ = −M⁻¹ e_elbow · correction`, with `M`
    /// the controller's mass matrix with the elbow at `q`. With the elbow
    /// alone this is the correction's change of the elbow's acceleration.
    pub fn corrected_target(
        &self,
        elbow: &Target,
        q: f64,
        correction: f64,
    ) -> Result<Target, ElbowError> {
        self.corrected_target_turned(elbow, q, None, [correction, 0.0])
    }

    /// The controller's reference pose with the elbow at `q` and, when given
    /// and the controller has it free, the forearm's rotation at `forearm`'s
    /// angle.
    fn controller_pose(&self, q: f64, forearm: Option<[f64; 2]>) -> DVector<f64> {
        let mut pose = self.reference.clone();
        pose[self.elbow] = q;
        if let (Some(index), Some([angle, _])) = (self.forearm, forearm) {
            pose[index] = angle;
        }
        pose
    }

    /// Tissue round 23: [`Self::corrected_target`] with the forearm's
    /// rotation at `forearm` (when the skeleton turns it) and the
    /// corrections `[elbow, forearm]`: `δq̈ = −M⁻¹ (e_elbow c_elbow +
    /// e_forearm c_forearm)`, the wanted joint forces changing by the
    /// corrections at those two coordinates and by nothing elsewhere. The
    /// forearm's correction is dropped when the controller holds the
    /// forearm.
    pub fn corrected_target_turned(
        &self,
        elbow: &Target,
        q: f64,
        forearm: Option<[f64; 2]>,
        corrections: [f64; 2],
    ) -> Result<Target, ElbowError> {
        let mut target = self.target(elbow);
        let pose = self.controller_pose(q, forearm);
        let mass = self
            .controller
            .skeleton()
            .mass_matrix(&pose)
            .map_err(biomech::tissue::coupled::CoupledError::from)?;
        let mut force = DVector::zeros(pose.len());
        force[self.elbow] = corrections[0];
        if let Some(index) = self.forearm {
            force[index] = corrections[1];
        }
        let change = mass.cholesky().ok_or(ElbowError::MassMatrix)?.solve(&force);
        target.qdd -= change;
        Ok(target)
    }

    /// The line muscles' joint force on the skeleton the tissue moves, in
    /// pose `q` with speeds `qd`, at `activations` (one per line muscle).
    pub fn joint_forces(
        &self,
        q: &DVector<f64>,
        qd: &DVector<f64>,
        activations: &[f64],
    ) -> Result<DVector<f64>, ModelError> {
        let state = self.on_skeleton.pack(q, qd, activations, &[])?;
        Ok(self
            .on_skeleton
            .evaluate(&state, activations)?
            .muscle_joint_forces)
    }

    /// The line muscles' elbow moment and each one's tension in pose `q`
    /// with speeds `qd` at their present activations.
    pub fn now(&self, q: &DVector<f64>, qd: &DVector<f64>) -> Result<(f64, Vec<f64>), ModelError> {
        let state = self.on_skeleton.pack(q, qd, &self.activations, &[])?;
        let evaluation = self.on_skeleton.evaluate(&state, &self.activations)?;
        Ok((
            evaluation.muscle_joint_forces[self.skeleton_elbow],
            evaluation
                .muscles
                .iter()
                .map(|muscle| muscle.state.tendon_force)
                .collect(),
        ))
    }
}
