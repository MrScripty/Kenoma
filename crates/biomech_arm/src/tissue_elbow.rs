//! The elbow moved by the tissue of its muscles.
//!
//! The skeleton is the arm with every joint but the elbow held in the atlas
//! pose and a weight in the hand. Its nine elbow muscles are deformable
//! bodies ([`crate::tissue_arm`]), which act on the bones through their
//! attachments and through contact. Since tissue round 15 the forearm's
//! other muscles, which have no body yet, pull on the bones beside them as
//! line muscles ([`LineMuscles`], [`ElbowSettings::line_muscles`]); they
//! touch nothing.
//!
//! # The controller
//!
//! The bodies are driven by activations, and the activations come from the
//! task controller that drives the line model ([`biomech::task`]), used as
//! it is: at every step it is given the tissue arm's actual elbow angle and
//! speed and the present activations, works out the joint force that would
//! bring the elbow back to the target motion, and shares it among the line
//! muscles, whose strengths it knows. It plans for the end of the
//! activation horizon, when the activations it asks for arrive
//! ([`biomech::model::Model::track_ahead`]), as every run of the line model
//! does; it reckons tendons as stretched, which changes nothing here, since
//! the controller's line model has rigid tendons. The line model is the
//! controller's picture of the arm, not the arm. Where the bodies are weaker or stronger
//! than their line muscles the elbow falls behind or runs ahead of the
//! target, and the controller's own correction for position and speed
//! errors makes up part of the difference.
//!
//! That proportional feedback alone leaves an error that does not go away:
//! a body weaker than its line muscle is asked for the moment the line
//! model believes it will give, and the elbow settles where the position
//! error makes up the shortfall. The controller therefore also keeps an
//! estimate of the model's error ([`ModelErrorEstimate`]): after every step it
//! compares the elbow moment the tissue delivered with the moment the line
//! muscles would have delivered in the same state at the same activations,
//! and follows the difference with a first-order lag. It then asks the
//! line model for the wanted moment less that estimate, so that what the
//! tissue delivers is what was wanted. The estimate is a filtered
//! measurement, not an integral of the tracking error: when the bodies are
//! at their strongest and still fall short it stays at the measured
//! difference and cannot wind up, and the shortfall is reported by the
//! line model's sharing of the load as beyond the muscles' strength.
//!
//! # The coupling
//!
//! Skeleton and tissue are stepped together by the scheme of
//! [`biomech::tissue::motion`], one tissue solve per step. A step in which
//! any activation would change by more than [`ElbowSettings::activation_step`]
//! is taken in equal parts, and a part whose tissue solve fails is taken in
//! two halves: the tissue's search is cheap for small changes and slow, or
//! stuck, for large ones.
//!
//! # The account of work
//!
//! Three amounts are kept, all in joules:
//!
//! - the work of the tissue's joint force on the skeleton, by the trapezoid
//!   rule over each step, and the energy lost in joint damping
//!   ([`biomech::tissue::motion`]); their difference should be the change of
//!   the skeleton's kinetic and gravitational energy;
//! - the work delivered by the active fibres: at every integration point of
//!   every muscle cube, the mean over the step of the active stress (the
//!   belly law's stress less its stress relaxed, `(F₀ / A) a f_act f_v cos α`,
//!   [`biomech::tissue::belly`]) times the shortening of the fibre, times
//!   the volume the point stands for;
//! - the energy stored in the tissue's passive structures and contacts
//!   (ground substance, volume change, passive fibre stretch, tendons,
//!   penalties), from [`biomech::tissue::coupled::CoupledTissue::passive_energy`].
//!
//! The fibres' work should equal the work on the skeleton plus the gain in
//! stored energy. It does so only to the accuracy of the time stepping: the
//! fibres' rate in the tissue's step is a backward difference over the
//! step, and their work is summed by the trapezoid rule. Measured in the
//! `tissue-skeleton` laboratory, which keeps the same account, the residual
//! falls fourfold for each halving of the step (0.003 65, 0.000 9 and
//! 0.000 22 mJ at 16, 8 and 4 ms): of second order, not of first as was
//! once said here. The order was not measured on the arm's curl.

use biomech::model::{Model, ModelError, Tendon};
use biomech::muscle::activation::activation_rate;
use biomech::task::{Target, Tracking};
use biomech::tissue::coupled::{CoupledError, TissueLoad, TissueShape};
use biomech::tissue::material::FibreLaw;
use biomech::tissue::motion::{Drive, Motion};
use biomech::tissue::regions::Region;
use biomech::tissue::solid::SolidError;
use nalgebra::DVector;

use biomech::multibody::Multibody;

use crate::definition::ArmDefinition;
use crate::grasp::Hold;
use crate::tissue_arm::{
    held_line_definition, BodySettings, Contact, SolveSettings, TissueArm, TissueArmError, ELBOW,
};
use crate::tissue_definition::TissueDefinition;
use crate::tissue_mass::{give_mass, SegmentShare, TissueMass, TissueMassError};
use crate::{Arm, ArmError};

mod balance_cap;
mod line_muscles;
mod step_control;
pub use balance_cap::{BalanceCap, ACTIVE, PROPOSED_FRACTION};
pub use line_muscles::{HeldJoints, LineMuscles};
pub use step_control::StepControl;

/// Every joint of the arm but the elbow.
pub const HELD_JOINTS: [&str; 6] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "forearm_pronation",
    "wrist_flexion",
    "wrist_deviation",
];

/// Tissue round 23: the joints the skeleton the tissue moves holds:
/// [`HELD_JOINTS`], less the forearm's rotation when `forearm` turns it in
/// that skeleton ([`Forearm::Free`]).
pub fn skeleton_held(forearm: Forearm) -> Vec<&'static str> {
    held_except(if forearm.turns_in_skeleton() {
        &[ELBOW, Forearm::COORDINATE][..]
    } else {
        &[ELBOW][..]
    })
}

/// Tissue round 23: [`HELD_JOINTS`] less the coordinates `moving`: the
/// joints to hold in a line model of a recording whose coordinates are
/// `moving` (the elbow alone, or the elbow and the forearm's rotation).
pub fn held_except<S: AsRef<str>>(moving: &[S]) -> Vec<&'static str> {
    HELD_JOINTS
        .iter()
        .copied()
        .filter(|joint| !moving.iter().any(|name| name.as_ref() == *joint))
        .collect()
}

/// How the tissue-driven elbow is run. Every value here is a choice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElbowSettings {
    /// Mass held in the hand, in kilograms.
    pub load: f64,
    /// How it is held: in the lumped grasp's handle, the fingers closed on
    /// it and held with the wrist (the default since grasp round 2), or
    /// welded to the hand at `grip`
    /// ([`crate::tissue_arm::held_line_definition`]).
    pub hold: Hold,
    /// Viscous damping of the elbow, in N·m·s/rad (0.2 in the line model's
    /// curl, `tests/atlas_lift.rs`).
    pub joint_damping: f64,
    /// How firmly the controller holds the motion to its target (the line
    /// model's curl uses errors decaying at 20 per second and activations
    /// steered over 0.02 s).
    pub tracking: Tracking,
    /// Length of a step of skeleton and tissue together, in seconds.
    pub time_step: f64,
    /// Largest change of any activation in one tissue solve; a step that
    /// would change one by more is taken in parts.
    pub activation_step: f64,
    /// Largest turn of the elbow in one tissue solve when the elbow is
    /// placed by hand instead of moving under the tissue's forces, in
    /// radians.
    pub turn_step: f64,
    /// How many times a part whose tissue solve fails may be halved.
    pub max_halvings: usize,
    /// Time constant of the controller's estimate of the model's error, in
    /// seconds; `None` for a controller without one (see the module
    /// description).
    pub model_error_time: Option<f64>,
    /// Round P3: steps that grow, as whole numbers of `time_step`, where the
    /// elbow's motion allows ([`StepControl`]); `None` takes every step of
    /// `time_step`.
    pub step_control: Option<StepControl>,
    /// Tissue round 15: the forearm's muscles that have no body pull on the
    /// bones as line muscles beside the bodies, driven by a controller that
    /// knows them ([`LineMuscles`]); on by default, the more complete
    /// anatomy. Off leaves them out, as before.
    pub line_muscles: bool,
    /// Tissue round 16: how the controller treats the wrist ([`Wrist`]).
    /// Read only with [`Self::line_muscles`]: without them the controller's
    /// model has the elbow alone.
    pub wrist: Wrist,
    /// Tissue round 22: how the controller treats the forearm's rotation
    /// ([`Forearm`]). Read only with [`Self::line_muscles`], as the wrist.
    pub forearm: Forearm,
}

impl ElbowSettings {
    /// The joints held in the controller's model ([`controller_held`]).
    pub fn controller_held(&self) -> Vec<&'static str> {
        controller_held(self.wrist, self.forearm)
    }

    /// Tissue round 23: the joints held in the skeleton the tissue moves
    /// ([`skeleton_held`]).
    pub fn skeleton_held(&self) -> Vec<&'static str> {
        skeleton_held(self.forearm)
    }
}

/// Tissue round 16: the wrist in the controller's picture of the arm. The
/// skeleton the tissue moves holds the wrist in both: only the elbow moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wrist {
    /// Held in the controller's model, as in the line model's curl
    /// (`tests/atlas_lift.rs`): the controller may recruit the wrist's
    /// muscles for their elbow moment alone, and the held wrist carries
    /// their wrist moment and the hand's load (tissue round 15).
    Held,
    /// Free in the controller's model, its flexion and deviation held still
    /// at the reference by the muscles: the controller must balance the
    /// hand and the load at the wrist with the muscles that cross it, as a
    /// real arm does, and uses them for the elbow only within that balance.
    /// The default since tissue round 16: the 2 kg curl with it is met
    /// (`reports/tissue-round16.md`).
    #[default]
    Balanced,
}

impl Wrist {
    /// The coordinates of the wrist.
    pub const COORDINATES: [&'static str; 2] = ["wrist_flexion", "wrist_deviation"];

    /// The joints held in the controller's model with the forearm's
    /// rotation held: [`HELD_JOINTS`], less the wrist's when it is
    /// balanced.
    pub fn controller_held(self) -> Vec<&'static str> {
        controller_held(self, Forearm::Held)
    }
}

/// Tissue round 22 (LS1's proposal, `reports/sharing-ls1.md` section 5):
/// the forearm's rotation in the controller's picture of the arm. In a curl
/// with a weight in the hand nothing holds the forearm's rotation but its
/// muscles: biceps supinates and brachioradialis and pronator teres pronate
/// as they flex, so whether the controller must balance it changes how it
/// shares the elbow's moment (LS1: at the curl's end the line controller's
/// BA/BL goes from 1.56 to 1.29 and BR/BL from 1.12 to 0.62). In `Held`
/// and `Balanced` the skeleton the tissue moves holds the rotation, as it
/// holds the wrist: its one coordinate is the elbow. Since tissue round 23
/// `Free` turns it in that skeleton too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Forearm {
    /// Held in the controller's model: a support carries whatever rotation
    /// moment the muscles and the load put on the forearm (the curl's rule
    /// until tissue round 22).
    Held,
    /// Free in the controller's model and held still at the reference by
    /// the muscles: the controller must balance the forearm's rotation with
    /// the muscles that cross it, and uses them for the elbow only within
    /// that balance. The default from tissue round 22 to 23: the 2 kg curl
    /// with it is met (`reports/tissue-round22.md`). The skeleton the tissue
    /// moves still holds the rotation, so whatever moment about it the
    /// bodies give beyond their line muscles is carried by a support.
    Balanced,
    /// Tissue round 23 (the lead's decision after tissue round 22): balanced
    /// in the controller's model as `Balanced`, and free in the skeleton the
    /// tissue moves too, a second coordinate beside the elbow. Nothing holds
    /// the forearm's rotation but the muscles, bodies and line muscles
    /// alike, as in a hand-held curl; the controller holds it still at the
    /// reference by feedback and by its estimate of the model's error about
    /// it, as it does the elbow ([`ModelErrorEstimate::forearm`]).
    #[default]
    Free,
}

impl Forearm {
    /// The coordinate of the forearm's rotation.
    pub const COORDINATE: &'static str = "forearm_pronation";

    /// Whether the controller balances the rotation with the muscles.
    pub fn balanced_by_muscles(self) -> bool {
        self != Forearm::Held
    }

    /// Whether the skeleton the tissue moves turns the forearm (tissue
    /// round 23).
    pub fn turns_in_skeleton(self) -> bool {
        self == Forearm::Free
    }
}

/// The joints held in the controller's model: [`HELD_JOINTS`], less the
/// wrist's when `wrist` is balanced and less the forearm's rotation when
/// `forearm` is.
pub fn controller_held(wrist: Wrist, forearm: Forearm) -> Vec<&'static str> {
    HELD_JOINTS
        .iter()
        .copied()
        .filter(|joint| wrist == Wrist::Held || !Wrist::COORDINATES.contains(joint))
        .filter(|joint| !forearm.balanced_by_muscles() || *joint != Forearm::COORDINATE)
        .collect()
}

impl Default for ElbowSettings {
    /// The line model's curl, in steps of 5 ms (a third of the activation
    /// time constant), with activations changing by at most 0.025 and the
    /// elbow placed by a degree per solve, which keep the tissue's search to
    /// a few iterations.
    fn default() -> Self {
        Self {
            load: 2.0,
            hold: Hold::Grasp,
            joint_damping: 0.2,
            tracking: Tracking::critically_damped(20.0, 0.02).with_tendons_as_stretched(),
            time_step: 0.005,
            activation_step: 0.025,
            turn_step: 1.0_f64.to_radians(),
            max_halvings: 3,
            model_error_time: Some(MODEL_ERROR_TIME),
            step_control: None,
            line_muscles: true,
            wrist: Wrist::default(),
            forearm: Forearm::default(),
        }
    }
}

/// Time constant of the controller's estimate of the model's error, in
/// seconds: the muscles' deactivation time (`models/arm/arm.json`, the
/// slower of their two time constants). The estimate acts through the
/// activations, and is not let change faster than they can follow it down.
pub const MODEL_ERROR_TIME: f64 = 0.06;

/// The controller's running estimate of how far the tissue's elbow moment
/// falls short of, or exceeds, the line model's: see the module
/// description.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModelErrorEstimate {
    /// Tissue moment less line-muscle moment in the same state and at the
    /// same activations, followed with a first-order lag, in N·m.
    pub estimate: f64,
    /// Tissue round 23: the same about the forearm's rotation, when the
    /// skeleton turns it ([`Forearm::Free`]); zero otherwise.
    pub forearm: f64,
}

impl ModelErrorEstimate {
    /// Follows `measured` (N·m) over `time_step` seconds with time constant
    /// `time`: the exact step of the first-order lag for a measurement held
    /// over the step.
    pub fn follow(&mut self, measured: f64, time_step: f64, time: f64) {
        self.estimate += lag_share(time_step, time) * (measured - self.estimate);
    }

    /// Tissue round 23: [`Self::follow`] for the forearm's rotation.
    pub fn follow_forearm(&mut self, measured: f64, time_step: f64, time: f64) {
        self.forearm += lag_share(time_step, time) * (measured - self.forearm);
    }
}

/// The share of the way a first-order lag of time constant `time` goes to a
/// measurement held over `time_step` seconds.
fn lag_share(time_step: f64, time: f64) -> f64 {
    1.0 - (-time_step / time).exp()
}

#[derive(Debug, thiserror::Error)]
pub enum ElbowError {
    #[error(transparent)]
    Arm(#[from] ArmError),
    #[error(transparent)]
    Bodies(#[from] TissueArmError),
    #[error(transparent)]
    Model(#[from] ModelError),
    #[error(transparent)]
    Tissue(#[from] CoupledError),
    #[error(transparent)]
    Solid(#[from] SolidError),
    #[error(transparent)]
    Mass(#[from] TissueMassError),
    #[error("the arm has {found} free joint coordinates; the tissue elbow needs exactly one")]
    NotAnElbow { found: usize },
    #[error(
        "the skeleton has {found} free joint coordinates; the tissue elbow needs {expected} \
         (the elbow, and the forearm's rotation when it turns)"
    )]
    WrongCoordinates { found: usize, expected: usize },
    #[error("the controller's mass matrix is not positive definite")]
    MassMatrix,
    #[error("{found} activations were given for {expected} bodies")]
    WrongBodyCount { expected: usize, found: usize },
}

/// A target motion of the elbow: wait, move smoothly, hold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurlPlan {
    /// Elbow angles at the start and the end, in radians.
    pub from: f64,
    pub to: f64,
    /// Seconds held at `from` before the move, for the controller and the
    /// tissue to come into balance.
    pub lead_in: f64,
    /// Seconds the minimum-jerk move takes.
    pub duration: f64,
    /// Seconds held at `to` afterwards.
    pub hold: f64,
}

impl CurlPlan {
    /// The line model's curl (`tests/atlas_lift.rs`): 20° to 110° in 1 s,
    /// held for 0.5 s; after 0.2 s at 20°.
    pub fn atlas_lift() -> Self {
        Self {
            from: 20.0_f64.to_radians(),
            to: 110.0_f64.to_radians(),
            lead_in: 0.2,
            duration: 1.0,
            hold: 0.5,
        }
    }

    /// Whole length of the plan, in seconds.
    pub fn length(&self) -> f64 {
        self.lead_in + self.duration + self.hold
    }

    /// Where the elbow should be `time` seconds into the plan.
    pub fn target(&self, time: f64) -> Target {
        Target::minimum_jerk(
            &DVector::from_element(1, self.from),
            &DVector::from_element(1, self.to),
            self.duration,
            time - self.lead_in,
        )
    }
}

/// The tissue elbow and the line model at one instant of a run.
#[derive(Clone, Debug)]
pub struct ElbowSample {
    /// Seconds since the plan began.
    pub time: f64,
    /// Target angle, angle and speed of the elbow, in radians (per second).
    pub target: f64,
    pub q: f64,
    pub qd: f64,
    /// One activation per body.
    pub activations: Vec<f64>,
    /// Elbow moment of the tissue, and of the line muscles in the same
    /// state at the same activations, in newton metres.
    pub moment: f64,
    pub line_moment: f64,
    /// Elbow moment the controller wanted from the muscles at the start of
    /// the step that ended here, for the end of its activation horizon
    /// (from the target motion and the errors, by inverse dynamics), and its
    /// estimate of the model's error then, in
    /// newton metres. With the correction it asked the line model for the
    /// first less the second.
    pub wanted_moment: f64,
    pub model_error: f64,
    /// Tissue round 15: the elbow moment of the line muscles beside the
    /// bodies, in newton metres, their activations and their tensions, in
    /// newtons (zero and empty without them). The elbow is moved by
    /// `moment` and this together.
    pub line_muscle_moment: f64,
    pub line_muscle_activations: Vec<f64>,
    pub line_muscle_pulls: Vec<f64>,
    /// Pull of each body on its insertion (for a body that ends on another
    /// muscle, on that muscle through its tie), and the tension of its line
    /// muscle in the same state, in newtons.
    pub pulls: Vec<f64>,
    pub line_pulls: Vec<f64>,
    /// Deepest penetration of a contact point into a bone and into another
    /// muscle, in metres.
    pub deepest_in_bone: f64,
    pub deepest_in_muscle: f64,
    /// Tissue round T30: `deepest_in_muscle` split in two, in metres: the
    /// deepest press of one body into another (a contact's penetration, or
    /// an interface's press beyond its rest gap), and the largest
    /// displacement of an interface's tie from its rest, both ways
    /// (the coupled tissue's `TissueLoad`).
    pub deepest_press_in_muscle: f64,
    pub widest_tie_displacement: f64,
    /// Tissue solves this step took, and their iterations.
    pub solves: usize,
    pub iterations: usize,
    /// Tissue round 23: the forearm's rotation, when the skeleton turns it
    /// ([`Forearm::Free`]); `None` when the skeleton holds it.
    pub forearm: Option<ForearmSample>,
    /// Tissue round 23: the skeleton's coordinates, their targets and the
    /// tissue's joint forces on them, in the order of
    /// [`TissueElbow::coordinate_names`] (for a recording).
    pub pose: Vec<f64>,
    pub pose_target: Vec<f64>,
    pub joint_forces: Vec<f64>,
}

/// Tissue round 23: the forearm's rotation at one instant of a run with it
/// free in the skeleton the tissue moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForearmSample {
    /// Angle and speed of the rotation, in radians (per second), and the
    /// angle the controller holds it at (its reference).
    pub q: f64,
    pub qd: f64,
    pub target: f64,
    /// Moment of the tissue about it, of the bodies' line muscles in the
    /// same state at the same activations, and of the line muscles beside
    /// the bodies, in newton metres (pronation positive, as the coordinate).
    pub moment: f64,
    pub line_moment: f64,
    pub line_muscle_moment: f64,
    /// The controller's estimate of the model's error about it at the start
    /// of the step that ended here, in newton metres.
    pub model_error: f64,
}

/// Energy exchanged since the account was last cleared, in joules.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorkAccount {
    /// Work of the tissue's joint force on the skeleton.
    pub on_skeleton: f64,
    /// Energy lost in joint damping.
    pub damping: f64,
    /// Work delivered by the active fibres.
    pub fibres: f64,
    /// Tissue round 15: work of the line muscles beside the bodies on the
    /// skeleton (zero without them).
    pub line_muscles: f64,
}

/// The fibres of one body at one instant: stretch and active stress at each
/// integration point of each cube.
#[derive(Clone, Debug, Default)]
struct FibreState {
    stretches: Vec<[f64; 8]>,
    stresses: Vec<[f64; 8]>,
}

/// The arm with its elbow free, its muscles as tissue.
pub struct TissueElbow {
    /// The line model: the same skeleton with line muscles whose peak
    /// forces come from the atlas volumes. The controller's picture.
    pub arm: Arm,
    pub model: Model,
    pub bodies: TissueArm,
    pub settings: ElbowSettings,
    /// Elbow angle and speed, in radians (per second).
    pub q: f64,
    pub qd: f64,
    /// Tissue round 23: the forearm's rotation, angle and speed (radians,
    /// per second), when the skeleton turns it ([`Forearm::Free`]); `None`
    /// when it holds it at the reference.
    pub forearm: Option<[f64; 2]>,
    /// One activation per body.
    pub activations: Vec<f64>,
    /// What the tissue did to the skeleton at the last solve.
    pub load: Option<TissueLoad>,
    pub account: WorkAccount,
    /// The controller's estimate of the model's error.
    pub model_error: ModelErrorEstimate,
    /// Tissue solves and their iterations since the elbow was built.
    pub solves: usize,
    pub iterations: usize,
    /// Round P17: before each tissue solve, cap what its energy stop may
    /// leave unbalanced at a node at this share of the active muscles'
    /// pulls ([`BalanceCap`]); `None` leaves the path's own cap.
    pub balance_cap: Option<BalanceCap>,
    /// Tissue round 15: the line muscles beside the bodies and the
    /// controller that drives both ([`ElbowSettings::line_muscles`]).
    pub line_muscles: Option<LineMuscles>,
    fibres: Vec<FibreState>,
    motion: Option<Motion>,
    /// The skeleton the elbow is moved with when the tissue has its own
    /// mass ([`Self::give_tissue_mass`]); the line model's otherwise.
    moved: Option<Multibody>,
    /// The tissue's mass alone, whose weight is taken off the skeleton
    /// ([`biomech::tissue::motion::Drive::relieved`]).
    relieved: Option<Multibody>,
    /// Tissue round 23: the elbow's coordinate in the skeleton, and the
    /// forearm's rotation's and its reference when the skeleton turns it.
    elbow_index: usize,
    forearm_index: Option<(usize, f64)>,
}

impl TissueElbow {
    /// Builds the arm of `definition` with only its elbow free and the
    /// weight in its hand, and its muscles from `tissue` as bodies, at rest
    /// in the atlas pose.
    pub fn new(
        definition: &ArmDefinition,
        tissue: &TissueDefinition,
        contact: &Contact<'_>,
        body: &BodySettings,
        solve: &SolveSettings,
        settings: ElbowSettings,
    ) -> Result<Self, ElbowError> {
        let names: Vec<&str> = tissue
            .muscles
            .iter()
            .map(|muscle| muscle.name.as_str())
            .collect();
        let held = settings.skeleton_held();
        let line = held_line_definition(
            definition,
            tissue,
            &names,
            &held,
            settings.load,
            settings.hold,
        )?;
        let arm = Arm::assemble(line, Tendon::Rigid)?;
        let expected = 1 + usize::from(settings.forearm.turns_in_skeleton());
        let found = arm.coordinates.len();
        let forearm_coordinate = arm.coordinate(Forearm::COORDINATE);
        let (Some(elbow_index), true) = (
            arm.coordinate(ELBOW),
            found == expected && forearm_coordinate.is_some() == (expected == 2),
        ) else {
            return Err(ElbowError::WrongCoordinates { found, expected });
        };
        let reference = arm.reference_pose();
        let forearm_index = forearm_coordinate.map(|index| (index, reference[index]));
        // Tissue round 23: the forearm's rotation, when it turns, is damped
        // as the elbow is: the controller's model has that damping on every
        // coordinate ([`LineMuscles`]), so the skeleton and the controller's
        // picture of it agree (a choice; no measurement of the rotation's
        // viscous damping is used).
        let model = arm
            .model
            .clone()
            .with_damping(DVector::from_element(found, settings.joint_damping))?;
        let bodies = TissueArm::build(&arm, tissue, &[], contact, body, solve)?;
        let count = bodies.bodies.len();
        let line_muscles = if settings.line_muscles {
            let order: Vec<&str> = bodies.bodies.iter().map(|b| b.name.as_str()).collect();
            Some(LineMuscles::with_skeleton(
                definition,
                tissue,
                &order,
                (settings.load, settings.hold),
                HeldJoints {
                    controller: &settings.controller_held(),
                    skeleton: &held,
                },
                settings.joint_damping,
                body.resting_activation,
            )?)
        } else {
            None
        };
        let q = reference[elbow_index];
        let mut elbow = Self {
            arm,
            model,
            bodies,
            settings,
            q,
            qd: 0.0,
            forearm: forearm_index.map(|(_, angle)| [angle, 0.0]),
            activations: vec![body.resting_activation; count],
            load: None,
            account: WorkAccount::default(),
            model_error: ModelErrorEstimate::default(),
            solves: 0,
            iterations: 0,
            balance_cap: None,
            line_muscles,
            fibres: Vec::new(),
            motion: None,
            moved: None,
            relieved: None,
            elbow_index,
            forearm_index,
        };
        elbow.fibres = (0..count)
            .map(|index| elbow.fibre_state(index, None))
            .collect::<Result<_, _>>()?;
        Ok(elbow)
    }

    fn pose(&self) -> DVector<f64> {
        self.pose_at(self.q)
    }

    /// The skeleton's pose with the elbow at `angle` and the forearm's
    /// rotation, when it turns, where it is.
    fn pose_at(&self, angle: f64) -> DVector<f64> {
        let mut pose = DVector::zeros(self.arm.coordinates.len());
        pose[self.elbow_index] = angle;
        if let (Some((index, _)), Some([rotation, _])) = (self.forearm_index, self.forearm) {
            pose[index] = rotation;
        }
        pose
    }

    /// The skeleton's speeds.
    fn speeds(&self) -> DVector<f64> {
        let mut speeds = DVector::zeros(self.arm.coordinates.len());
        speeds[self.elbow_index] = self.qd;
        if let (Some((index, _)), Some([_, speed])) = (self.forearm_index, self.forearm) {
            speeds[index] = speed;
        }
        speeds
    }

    /// Takes the skeleton's state from `q` and `qd`.
    fn set_state(&mut self, q: &DVector<f64>, qd: &DVector<f64>) {
        self.q = q[self.elbow_index];
        self.qd = qd[self.elbow_index];
        if let Some((index, _)) = self.forearm_index {
            self.forearm = Some([q[index], qd[index]]);
        }
    }

    /// Tissue round 23: the names of the skeleton's coordinates, in the order
    /// of its poses ([`ElbowSample::pose`]): the elbow, and the forearm's
    /// rotation when the skeleton turns it.
    pub fn coordinate_names(&self) -> Vec<String> {
        self.arm
            .coordinates
            .iter()
            .map(|coordinate| coordinate.name.clone())
            .collect()
    }

    /// Tissue round 23: the pose of the skeleton the tissue moves now, in the
    /// order of [`Self::coordinate_names`].
    pub fn skeleton_pose(&self) -> DVector<f64> {
        self.pose()
    }

    /// Tissue round T30: every pair term's depths in the present shape and
    /// pose ([`biomech::tissue::coupled::CoupledTissue::pair_depths`]): a
    /// contact's penetration and a shared interface's displacement from its
    /// rest gap kept apart.
    pub fn pair_depths_now(
        &self,
    ) -> Result<Vec<biomech::tissue::coupled::PairDepth>, CoupledError> {
        self.bodies.tissue.pair_depths(self.skeleton(), &self.pose())
    }

    /// Tissue round 23: the skeleton's speeds now, in the same order.
    pub fn skeleton_speeds(&self) -> DVector<f64> {
        self.speeds()
    }

    /// Tissue round 23: the elbow's coordinate in the skeleton's poses.
    pub fn elbow_coordinate(&self) -> usize {
        self.elbow_index
    }

    /// Tissue round T27: the bodies' elbow moment in the last balance, in
    /// newton-metres (zero before the first), and each body's pull on the
    /// bone it inserts on, in newtons, as the curl's samples give them.
    pub fn moment_and_pulls_now(&self) -> (f64, Vec<f64>) {
        let load = self.load.as_ref();
        let moment = load.map_or(0.0, |load| load.joint_forces[self.elbow_index]);
        (moment, balance_cap::body_pulls(&self.bodies, load))
    }

    /// Tissue round T28: what the controller's line model says of the
    /// present state at the present activations: the bodies' line muscles'
    /// elbow moment, in newton-metres, and each body's line muscle's
    /// tension, in newtons (the second terms of the model's error,
    /// [`ModelErrorEstimate`]).
    pub fn line_moment_and_pulls_now(&self) -> Result<(f64, Vec<f64>), ElbowError> {
        let (forces, pulls) = self.line_now()?;
        Ok((forces[self.elbow_index], pulls))
    }

    /// Tissue round T28: each body's own share of the bodies' elbow moment in
    /// the last balance (through its attachments and its contact with the
    /// bones; [`biomech::tissue::coupled::BodyLoad::link_forces`]), in
    /// newton-metres; empty before the first balance.
    pub fn body_moments_now(&self) -> Result<Vec<f64>, ElbowError> {
        let Some(load) = &self.load else {
            return Ok(Vec::new());
        };
        let pose = self.pose();
        load.bodies
            .iter()
            .map(|body| {
                let forces = self
                    .skeleton()
                    .generalized_force(&pose, &body.link_forces)
                    .map_err(CoupledError::from)?;
                Ok(forces[self.elbow_index])
            })
            .collect()
    }

    /// Tissue round T29: what turns each body about the elbow's axis in the
    /// present shape, term by term
    /// ([`biomech::tissue::coupled::CoupledTissue::term_moments`]), at the
    /// present activations with the fibres held still. Each entry is the
    /// moment about the elbow's axis (the skeleton's own, so that its sign
    /// is the elbow moment's) of what the term applies to the body.
    pub fn term_moments_now(
        &self,
    ) -> Result<Vec<Vec<biomech::tissue::coupled::TermMoment>>, ElbowError> {
        let pose = self.pose();
        let (point, axis) = self.elbow_axis_now()?;
        Ok(self.bodies.tissue.term_moments(
            self.skeleton(),
            &pose,
            &self.bodies.activations(&self.activations),
            &point,
            &axis,
        )?)
    }

    /// Tissue round T29: the elbow's axis in the present pose, a point on
    /// it (the elbow link's origin) and its unit direction, in the world.
    pub fn elbow_axis_now(
        &self,
    ) -> Result<(nalgebra::Vector3<f64>, nalgebra::Vector3<f64>), ElbowError> {
        let pose = self.pose();
        let skeleton = self.skeleton();
        let kinematics = skeleton.kinematics(&pose).map_err(CoupledError::from)?;
        let link = (0..skeleton.link_count())
            .find(|&link| skeleton.coordinate_of(link) == Some(self.elbow_index))
            .ok_or(ElbowError::NotAnElbow { found: 0 })?;
        let axis = skeleton
            .joint_axis(&kinematics, link)
            .map_err(CoupledError::from)?
            .ok_or(ElbowError::NotAnElbow { found: 0 })?;
        let point = *kinematics.origin(link).map_err(CoupledError::from)?;
        Ok((point, axis))
    }

    /// Tissue round T29: the contact pressures body `a`'s points carry
    /// against body `b` and the area each stands for
    /// ([`biomech::tissue::coupled::CoupledTissue::pair_pressures`]).
    pub fn pair_pressures_now(&self, a: usize, b: usize) -> Result<Vec<(f64, f64)>, ElbowError> {
        Ok(self
            .bodies
            .tissue
            .pair_pressures(self.skeleton(), &self.pose(), a, b)?)
    }

    /// Tissue round T29: each node force of the terms whose names contain
    /// `wanted` ([`biomech::tissue::coupled::CoupledTissue::term_node_forces`]),
    /// at the present activations with the fibres held still.
    pub fn term_node_forces_now(
        &self,
        wanted: &str,
    ) -> Result<Vec<biomech::tissue::coupled::TermNodeForce>, ElbowError> {
        Ok(self.bodies.tissue.term_node_forces(
            self.skeleton(),
            &self.pose(),
            &self.bodies.activations(&self.activations),
            wanted,
        )?)
    }

    /// Tissue round T28: each body's fibres in its present shape, beside its
    /// line muscle's: the volume-weighted mean over the body's muscle cubes
    /// of the normalised fibre length and of the active stress at full
    /// activation as a share of the peak stress (`cos α f_L`, still), and the
    /// line muscle's normalised fibre length and elbow moment arm (metres)
    /// in the same state.
    pub fn fibre_lengths_now(&self) -> Result<Vec<[f64; 4]>, ElbowError> {
        let line = self.line_activations(&self.activations);
        let state = self.model.pack(&self.pose(), &self.speeds(), &line, &[])?;
        let evaluation = self.model.evaluate(&state, &line)?;
        let point_volume = self.bodies.settings.spacing.powi(3) / 8.0;
        let mut out = Vec::with_capacity(self.bodies.bodies.len());
        for (index, info) in self.bodies.bodies.iter().enumerate() {
            let report = &evaluation.muscles[info.line.index];
            let (line_length, arm) = (
                report.state.norm_fiber_length,
                report.moment_arms[self.elbow_index],
            );
            let Some(body) = self.bodies.tissue.body(index) else {
                out.push([f64::NAN, f64::NAN, line_length, arm]);
                continue;
            };
            let history = body
                .solid
                .fibre_history(self.bodies.tissue.positions(index), 1.0)?;
            let (mut volume, mut length, mut capacity) = (0.0, 0.0, 0.0);
            for (cube, points) in history.stretches().iter().enumerate() {
                let (Some(Some(law)), Region::Muscle) = (info.fibres.get(cube), info.regions[cube])
                else {
                    continue;
                };
                let weight = body.solid.weight(cube) * point_volume;
                for (point, share) in body.solid.point_shares(cube).iter().enumerate() {
                    let stretch = points[point];
                    let v = weight * share;
                    volume += v;
                    length += v * law.norm_length(stretch);
                    capacity += v
                        * (law.response(stretch, 1.0).stress - law.response(stretch, 0.0).stress)
                        / law.peak_stress();
                }
            }
            out.push([length / volume, capacity / volume, line_length, arm]);
        }
        Ok(out)
    }

    /// Gives the bodies their own mass, with weight, inertia or both as
    /// `options` say, and takes the same mass off the skeleton's segments
    /// ([`crate::tissue_mass`]): with inertia the elbow is moved by the
    /// skeleton without it; with weight alone the skeleton keeps the
    /// tissue's inertia and loses its weight. The controller's line model
    /// keeps the whole segments: its picture of the arm is unchanged. Call
    /// it once, before [`Self::start`], with the bodies as built. Returns
    /// what was taken off each segment.
    pub fn give_tissue_mass(
        &mut self,
        options: &TissueMass,
    ) -> Result<Vec<SegmentShare>, ElbowError> {
        if !options.any() {
            return Ok(Vec::new());
        }
        let split = give_mass(&self.arm, &mut self.bodies, self.model.skeleton(), options)?;
        self.moved = Some(split.skeleton);
        self.relieved = split.relieved;
        Ok(split.shares)
    }

    /// Gives the bodies their own viscous damping and starts the tissue's
    /// energy ledger as `options` say ([`crate::tissue_damping`]); with
    /// nothing named, nothing changes.
    pub fn give_tissue_damping(
        &mut self,
        options: &crate::tissue_damping::TissueDamping,
    ) -> Result<(), ElbowError> {
        crate::tissue_damping::give_damping(&mut self.bodies, options)?;
        Ok(())
    }

    /// The skeleton the elbow is moved with.
    fn skeleton(&self) -> &Multibody {
        self.moved.as_ref().unwrap_or_else(|| self.model.skeleton())
    }

    /// Kinetic energy of the tissue's own motion, in joules: zero unless
    /// the tissue has inertia.
    pub fn tissue_kinetic_energy(&self) -> f64 {
        self.bodies.tissue.kinetic_energy()
    }

    /// Stretch and active stress of body `index`'s fibres in its present
    /// shape; with `before` (the stretches a step of `time_step` seconds
    /// began with) the stress includes the force–velocity factor.
    fn fibre_state(
        &self,
        index: usize,
        before: Option<(&FibreState, f64)>,
    ) -> Result<FibreState, SolidError> {
        let info = &self.bodies.bodies[index];
        let empty = FibreState::default();
        let Some(body) = self.bodies.tissue.body(index) else {
            return Ok(empty);
        };
        // The step length only labels the history; the stretches are those
        // of the present shape.
        let history = body
            .solid
            .fibre_history(self.bodies.tissue.positions(index), 1.0)?;
        let stretches = history.stretches().to_vec();
        let activation = self.activations[index];
        // The active part of the stress is the stress of the cube's own law
        // less the stress it would have relaxed: the same law, with the
        // force–velocity factor of the step when there is one.
        let stresses = stretches
            .iter()
            .enumerate()
            .map(|(cube, points)| {
                let mut stress = [0.0; 8];
                let Some(Some(law)) = info.fibres.get(cube) else {
                    return stress;
                };
                for (point, value) in stress.iter_mut().enumerate() {
                    let stretch = points[point];
                    let at = |activation: f64| match before {
                        Some((earlier, step)) => {
                            law.response_over_step(
                                stretch,
                                activation,
                                earlier.stretches[cube][point],
                                step,
                            )
                            .stress
                        }
                        None => law.response(stretch, activation).stress,
                    };
                    *value = at(activation) - at(0.0);
                }
                stress
            })
            .collect();
        Ok(FibreState {
            stretches,
            stresses,
        })
    }

    /// Brings the fibres' record up to the present shape after a step of
    /// `time_step` seconds and adds the work they delivered to the account.
    fn account_for_fibres(&mut self, time_step: f64) -> Result<(), SolidError> {
        for index in 0..self.bodies.bodies.len() {
            let now = self.fibre_state(index, Some((&self.fibres[index], time_step)))?;
            let Some(body) = self.bodies.tissue.body(index) else {
                continue;
            };
            let point_volume = self.bodies.settings.spacing.powi(3) / 8.0;
            let before = &self.fibres[index];
            let mut work = 0.0;
            for cube in 0..now.stretches.len() {
                if self.bodies.bodies[index].regions[cube] != Region::Muscle {
                    continue;
                }
                let volume = body.solid.weight(cube) * point_volume;
                // Each point stands for its share of the cube's tissue.
                let shares = body.solid.point_shares(cube);
                for (point, share) in shares.iter().enumerate() {
                    let shortening = before.stretches[cube][point] - now.stretches[cube][point];
                    let stress = 0.5 * (before.stresses[cube][point] + now.stresses[cube][point]);
                    work += stress * shortening * volume * share;
                }
            }
            self.account.fibres += work;
            self.fibres[index] = now;
        }
        Ok(())
    }

    /// One tissue solve with the elbow placed at `angle` and the bodies at
    /// `activations`, over `time_step` seconds. The elbow is at rest
    /// afterwards.
    pub fn place(
        &mut self,
        angle: f64,
        activations: &[f64],
        time_step: f64,
    ) -> Result<&TissueLoad, ElbowError> {
        if activations.len() != self.activations.len() {
            return Err(ElbowError::WrongBodyCount {
                expected: self.activations.len(),
                found: activations.len(),
            });
        }
        // Placed by hand, the tissue is brought to balance and left at rest:
        // its inertia, when it has one, is set aside for the solve.
        let skeleton = self.skeleton().clone();
        let inertia = self.bodies.tissue.dynamics.inertia.take();
        let load = self.bodies.tissue.step(
            &skeleton,
            &self.pose_at(angle),
            &self.bodies.activations(activations),
            time_step,
        );
        self.bodies.tissue.dynamics.inertia = inertia;
        let load = load?;
        self.q = angle;
        self.qd = 0.0;
        if let Some([_, speed]) = &mut self.forearm {
            *speed = 0.0;
        }
        self.activations = activations.to_vec();
        self.motion = None;
        if let Some(line) = &mut self.line_muscles {
            line.last_force = None;
        }
        self.solves += 1;
        self.iterations += load.bodies.first().map_or(0, |body| body.solve.iterations);
        self.account_for_fibres(time_step)?;
        Ok(self.load.insert(load))
    }

    /// The reference state of every run (issue I46): the first balance of
    /// the bodies as built, in the present pose at the present activations,
    /// with nothing to push apart ([`TissueArm::start`]). Returns the
    /// deepest contact point in a bone and in another body before it, in
    /// metres (zero when the built shapes are free of overlap).
    pub fn start(&mut self) -> Result<(f64, f64), ElbowError> {
        let skeleton = self.skeleton().clone();
        let (in_bone, in_muscle, load) =
            self.bodies
                .start(&skeleton, &self.pose(), &self.activations)?;
        self.load = Some(load);
        self.fibres = (0..self.bodies.bodies.len())
            .map(|index| self.fibre_state(index, None))
            .collect::<Result<_, _>>()?;
        Ok((in_bone, in_muscle))
    }

    /// Removes the overlap between the bodies and the bones and between
    /// neighbouring bodies, over `stages` solves in the present pose (the
    /// start before the builder made the shapes free of overlap; kept for
    /// comparison). Returns the deepest overlap found with a bone and with
    /// another body, in metres.
    pub fn settle(&mut self, stages: usize) -> Result<(f64, f64), ElbowError> {
        let skeleton = self.skeleton().clone();
        let (in_bone, in_muscle, load) =
            self.bodies
                .settle(&skeleton, &self.pose(), &self.activations, stages)?;
        self.load = Some(load);
        self.fibres = (0..self.bodies.bodies.len())
            .map(|index| self.fibre_state(index, None))
            .collect::<Result<_, _>>()?;
        Ok((in_bone, in_muscle))
    }

    /// Turns the elbow to `angle` and brings the bodies to `activations`,
    /// by hand, in as many equal solves of `time_step` seconds as keep each
    /// within the settings' largest turn and largest change of activation.
    pub fn bring(
        &mut self,
        angle: f64,
        activations: &[f64],
        time_step: f64,
    ) -> Result<(), ElbowError> {
        if activations.len() != self.activations.len() {
            return Err(ElbowError::WrongBodyCount {
                expected: self.activations.len(),
                found: activations.len(),
            });
        }
        let (from_angle, from) = (self.q, self.activations.clone());
        let largest_change = from
            .iter()
            .zip(activations)
            .map(|(a, b)| (b - a).abs())
            .fold(0.0, f64::max);
        let parts = ((angle - from_angle).abs() / self.settings.turn_step)
            .max(largest_change / self.settings.activation_step)
            .ceil()
            .max(1.0) as usize;
        for part in 1..=parts {
            let share = part as f64 / parts as f64;
            let blended: Vec<f64> = from
                .iter()
                .zip(activations)
                .map(|(a, b)| a + (b - a) * share)
                .collect();
            self.place(
                from_angle + (angle - from_angle) * share,
                &blended,
                time_step,
            )?;
        }
        Ok(())
    }

    /// The activations of the bodies in the order of the line model's muscles.
    fn line_activations(&self, per_body: &[f64]) -> Vec<f64> {
        let mut line = vec![0.0; self.model.muscles().len()];
        for (body, activation) in self.bodies.bodies.iter().zip(per_body) {
            line[body.line.index] = *activation;
        }
        line
    }

    /// Mechanical energy of the skeleton now: kinetic and gravitational.
    /// Where the tissue carries the weight of mass the skeleton keeps the
    /// inertia of ([`Self::give_tissue_mass`]), that mass's gravitational
    /// energy is the tissue's ([`Self::stored_energy`]), not the skeleton's.
    pub fn skeleton_energy(&self) -> Result<f64, ElbowError> {
        let skeleton = self.skeleton();
        let (q, qd) = (self.pose(), self.speeds());
        let relieved = match &self.relieved {
            Some(relieved) => relieved.potential_energy(&q).map_err(CoupledError::from)?,
            None => 0.0,
        };
        Ok(skeleton
            .kinetic_energy(&q, &qd)
            .and_then(|kinetic| Ok(kinetic + skeleton.potential_energy(&q)?))
            .map_err(CoupledError::from)?
            - relieved)
    }

    /// Energy stored in the tissue's passive structures and contacts now.
    pub fn stored_energy(&self) -> Result<f64, ElbowError> {
        // The contact's energy as the augmented contact stores it. The
        // updates of the contact pressures change that energy in place
        // (`CoupledTissue::augmentation_energy` sums the changes); taken
        // off, the 1 kg curl's fibre account missed 0.232 J, of which the
        // updates were 0.245 J; left in, it closes to -0.013 J
        // (`tests/tissue_lift.rs` prints both). With the muscles kept
        // apart too (their pressures and held planes updated in place as
        // well), left in it misses +0.185 J of 9.17 J with 1 kg and
        // -0.171 J of 13.25 J with 2 kg on 8 mm cubes; taken off, +0.858
        // and +0.465 J. Why it no longer closes as well is not known.
        // With the tissue's weight ([`Self::give_tissue_mass`]) this
        // includes the tissue's gravitational energy.
        Ok(self
            .bodies
            .tissue
            .passive_energy(self.skeleton(), &self.pose())?)
    }

    /// Advances skeleton and tissue through `time_step` seconds while the
    /// activations go evenly from their present values to `activations`
    /// (and the line muscles', when there are any, to `lines`); in parts,
    /// and in halves where a tissue solve fails. Returns the number of
    /// tissue solves and their iterations.
    fn advance(
        &mut self,
        activations: &[f64],
        lines: &[f64],
        time_step: f64,
        halvings_left: usize,
    ) -> Result<(usize, usize), ElbowError> {
        let from = self.activations.clone();
        let lines_from = self
            .line_muscles
            .as_ref()
            .map_or_else(Vec::new, |line| line.activations.clone());
        let largest_change = from
            .iter()
            .zip(activations)
            .map(|(a, b)| (b - a).abs())
            .fold(0.0, f64::max);
        let parts = (largest_change / self.settings.activation_step)
            .ceil()
            .max(1.0) as usize;
        let (mut solves, mut iterations) = (0, 0);
        for part in 1..=parts {
            let share = part as f64 / parts as f64;
            let blended: Vec<f64> = from
                .iter()
                .zip(activations)
                .map(|(a, b)| a + (b - a) * share)
                .collect();
            let lines_blended: Vec<f64> = lines_from
                .iter()
                .zip(lines)
                .map(|(a, b)| a + (b - a) * share)
                .collect();
            let step = time_step / parts as f64;
            let (more_solves, more_iterations) =
                self.part(&blended, &lines_blended, step, halvings_left)?;
            solves += more_solves;
            iterations += more_iterations;
        }
        Ok((solves, iterations))
    }

    /// One part of [`Self::advance`]: a single step of skeleton and tissue,
    /// or two halves of it if the tissue's solve fails.
    fn part(
        &mut self,
        activations: &[f64],
        lines: &[f64],
        time_step: f64,
        halvings_left: usize,
    ) -> Result<(usize, usize), ElbowError> {
        let damping = self.model.damping().clone();
        let skeleton = self.skeleton().clone();
        let relieved = self.relieved.clone();
        let drive = Drive {
            skeleton: &skeleton,
            damping: &damping,
            relieved: relieved.as_ref(),
        };
        let mut motion = match self.motion.take() {
            Some(motion) => motion,
            None => {
                let load = match self.load.take() {
                    Some(load) => load,
                    None => self.bodies.tissue.step(
                        &skeleton,
                        &self.pose(),
                        &self.bodies.activations(&self.activations),
                        time_step,
                    )?,
                };
                let (pose, speed) = (self.pose(), self.speeds());
                match &self.line_muscles {
                    // The line muscles at the activations they have now.
                    Some(line) => drive.resume_applying(pose, speed, load, &mut |q, qd| {
                        Ok::<_, ElbowError>(line.joint_forces(q, qd, &line.activations)?)
                    })?,
                    None => drive.resume(pose, speed, load)?,
                }
            }
        };
        // The line muscles' joint force at the start of the step, for the
        // account of their work: as the last step left it, or, after the
        // elbow was placed by hand, in the present state.
        let line_start = match &self.line_muscles {
            Some(line) => Some(match &line.last_force {
                Some(force) => force.clone(),
                None => line.joint_forces(&motion.q, &motion.qd, &line.activations)?,
            }),
            None => None,
        };
        if let Some(cap) = self.balance_cap {
            let floor = self.bodies.tissue.settings.newton.force_tolerance;
            self.bodies.tissue.path.newton.near.force_cap =
                cap.cap(&self.bodies, &motion.load, &self.activations, floor);
        }
        let shape: TissueShape = self.bodies.tissue.shape();
        let wanted = self.bodies.activations(activations);
        let start_q = motion.q.clone();
        let stepped = match &self.line_muscles {
            // The line muscles at the activations of the step's end, as the
            // bodies.
            Some(line) => drive.step_applying(
                &mut self.bodies.tissue,
                &mut motion,
                &wanted,
                time_step,
                &mut |q, qd| Ok::<_, ElbowError>(line.joint_forces(q, qd, lines)?),
            ),
            None => drive
                .step(&mut self.bodies.tissue, &mut motion, &wanted, time_step)
                .map_err(ElbowError::from),
        };
        match stepped {
            Ok(work) => {
                if let (Some(line), Some(start)) = (&mut self.line_muscles, &line_start) {
                    let end = line.joint_forces(&motion.q, &motion.qd, lines)?;
                    self.account.line_muscles += 0.5 * (start + &end).dot(&(&motion.q - &start_q));
                    line.activations = lines.to_vec();
                    line.last_force = Some(end);
                }
                self.set_state(&motion.q, &motion.qd);
                self.activations = activations.to_vec();
                self.account.on_skeleton += work.tissue;
                self.account.damping += work.damping;
                let iterations = motion
                    .load
                    .bodies
                    .first()
                    .map_or(0, |body| body.solve.iterations);
                self.load = Some(motion.load.clone());
                self.motion = Some(motion);
                self.solves += 1;
                self.iterations += iterations;
                self.account_for_fibres(time_step)?;
                Ok((1, iterations))
            }
            Err(ElbowError::Tissue(CoupledError::NotConverged { .. })) if halvings_left > 0 => {
                // Put everything back and take the part in two halves.
                self.bodies.tissue.set_shape(&shape)?;
                self.motion = Some(motion);
                let halfway: Vec<f64> = self
                    .activations
                    .iter()
                    .zip(activations)
                    .map(|(a, b)| 0.5 * (a + b))
                    .collect();
                let lines_halfway: Vec<f64> = self
                    .line_muscles
                    .as_ref()
                    .map_or(&[][..], |line| &line.activations)
                    .iter()
                    .zip(lines)
                    .map(|(a, b)| 0.5 * (a + b))
                    .collect();
                let first =
                    self.part(&halfway, &lines_halfway, 0.5 * time_step, halvings_left - 1)?;
                let second = self.part(activations, lines, 0.5 * time_step, halvings_left - 1)?;
                Ok((first.0 + second.0, first.1 + second.1))
            }
            Err(error) => Err(error),
        }
    }

    /// The elbow's inertia in the present pose, in kg·m²: the change of
    /// inverse dynamics' joint force per unit of joint acceleration.
    fn inertia(&self) -> Result<f64, ElbowError> {
        let skeleton = self.model.skeleton();
        let (q, qd) = (self.pose(), self.speeds());
        let elbow = self.elbow_index;
        let at = |acceleration: f64| {
            let mut accelerations = DVector::zeros(q.len());
            accelerations[elbow] = acceleration;
            skeleton
                .inverse_dynamics(&q, &qd, &accelerations, &[])
                .map(|force| force[elbow])
                .map_err(CoupledError::from)
        };
        Ok(at(1.0)? - at(0.0)?)
    }

    /// What the line model says of the present state at the present
    /// activations: its joint forces on the skeleton (the elbow moment, and
    /// the moment about the forearm's rotation when it turns) and the
    /// tension of each body's line muscle.
    fn line_now(&self) -> Result<(DVector<f64>, Vec<f64>), ElbowError> {
        let line = self.line_activations(&self.activations);
        let state = self.model.pack(&self.pose(), &self.speeds(), &line, &[])?;
        let evaluation = self.model.evaluate(&state, &line)?;
        let pulls = self
            .bodies
            .bodies
            .iter()
            .map(|body| evaluation.muscles[body.line.index].state.tendon_force)
            .collect();
        Ok((evaluation.muscle_joint_forces, pulls))
    }

    /// The present state as a sample at `time` seconds with the elbow's
    /// target at `target`.
    fn sample(
        &self,
        time: f64,
        target: f64,
        (wanted_moment, model_error): (f64, ModelErrorEstimate),
        (solves, iterations): (usize, usize),
    ) -> Result<ElbowSample, ElbowError> {
        let (line_forces, line_pulls) = self.line_now()?;
        let (pose, speeds) = (self.pose(), self.speeds());
        let (line_muscle_moment, line_muscle_pulls) = match &self.line_muscles {
            Some(lines) => lines.now(&pose, &speeds)?,
            None => (0.0, Vec::new()),
        };
        let load = self.load.as_ref();
        let pulls = balance_cap::body_pulls(&self.bodies, load);
        let joint_forces: Vec<f64> = match load {
            Some(load) => load.joint_forces.iter().copied().collect(),
            None => vec![0.0; pose.len()],
        };
        let forearm = match (self.forearm_index, self.forearm) {
            (Some((index, reference)), Some([q, qd])) => Some(ForearmSample {
                q,
                qd,
                target: reference,
                moment: joint_forces[index],
                line_moment: line_forces[index],
                line_muscle_moment: match &self.line_muscles {
                    Some(lines) => match lines.skeleton_forearm {
                        Some(at) => lines.joint_forces(&pose, &speeds, &lines.activations)?[at],
                        None => 0.0,
                    },
                    None => 0.0,
                },
                model_error: model_error.forearm,
            }),
            _ => None,
        };
        let mut pose_target = pose.clone();
        pose_target[self.elbow_index] = target;
        if let Some((index, reference)) = self.forearm_index {
            pose_target[index] = reference;
        }
        let model_error = model_error.estimate;
        Ok(ElbowSample {
            time,
            target,
            q: self.q,
            qd: self.qd,
            activations: self.activations.clone(),
            moment: joint_forces[self.elbow_index],
            line_moment: line_forces[self.elbow_index],
            wanted_moment,
            model_error,
            line_muscle_moment,
            line_muscle_activations: self
                .line_muscles
                .as_ref()
                .map_or_else(Vec::new, |lines| lines.activations.clone()),
            line_muscle_pulls,
            pulls,
            line_pulls,
            deepest_in_bone: load.map_or(0.0, |load| load.deepest_in_obstacle),
            deepest_in_muscle: load.map_or(0.0, |load| load.deepest_in_body),
            deepest_press_in_muscle: load.map_or(0.0, |load| load.deepest_press_in_body),
            widest_tie_displacement: load.map_or(0.0, |load| load.widest_tie_displacement),
            solves,
            iterations,
            forearm,
            pose: pose.iter().copied().collect(),
            pose_target: pose_target.iter().copied().collect(),
            joint_forces,
        })
    }

    /// Tissue round 23: the elbow's target `elbow` (one coordinate) as the
    /// skeleton's, the forearm's rotation, when it turns, held still at its
    /// reference.
    fn skeleton_target(&self, elbow: &Target) -> Target {
        let count = self.arm.coordinates.len();
        let mut target = Target::hold(DVector::zeros(count));
        target.q[self.elbow_index] = elbow.q[0];
        target.qd[self.elbow_index] = elbow.qd[0];
        target.qdd[self.elbow_index] = elbow.qdd[0];
        if let Some((index, reference)) = self.forearm_index {
            target.q[index] = reference;
        }
        target
    }

    /// Follows `plan` from the present state (which should be at rest at
    /// the plan's first angle): at every step the line model's controller
    /// is asked for excitations, the activations follow them, and skeleton
    /// and tissue are advanced together. `each` is given the sample after
    /// every step, and the elbow itself, to record what it wants or to set
    /// what the next step's tissue solve reads (tissue round 21, for
    /// neurovascular round 3's two-way vein load: the vein channels of
    /// `biomech::tissue::coupled::WallChannel`, whose venous pressures move
    /// with the curl, set with `bodies.tissue.set_channels` between steps).
    /// A callback that only reads leaves the run as it was.
    pub fn follow(
        &mut self,
        plan: &CurlPlan,
        mut each: impl FnMut(&ElbowSample, &mut Self) -> Result<(), ElbowError>,
    ) -> Result<Vec<ElbowSample>, ElbowError> {
        let base = self.settings.time_step;
        let steps = (plan.length() / base).round() as usize;
        let mut samples = Vec::with_capacity(steps + 1);
        let first = self.sample(0.0, plan.target(0.0).q[0], (0.0, self.model_error), (0, 0))?;
        each(&first, self)?;
        samples.push(first);
        // The base step reached, and the rung of the next step
        // ([`StepControl`]); without step control every step is one base
        // step.
        let (mut step, mut rung) = (0, 0);
        while step < steps {
            let time = step as f64 * base;
            if self.settings.step_control.is_some() {
                rung = StepControl::fitting_rung(rung, step, steps);
            }
            let multiple = StepControl::LADDER[rung];
            let dt = if multiple == 1 {
                base
            } else {
                multiple as f64 * base
            };
            let elbow_index = self.elbow_index;
            let before = self.motion.as_ref().map(|motion| motion.qdd[elbow_index]);
            // Planned for the end of the activation horizon, when the
            // activations asked for now arrive (`Model::track_ahead`).
            // The correction for the model's error: the wanted moment less
            // the estimate, asked for through the target's acceleration
            // then (the elbow is one coordinate, so a change of acceleration
            // δ changes the wanted moment by the elbow's inertia times δ).
            let target = plan.target(time);
            let mut ahead = self
                .skeleton_target(&plan.target(time + self.settings.tracking.activation_horizon));
            let uncorrected = plan.target(time + self.settings.tracking.activation_horizon);
            let estimate = self.model_error;
            let correction = estimate.estimate;
            // Tissue round 23: with the forearm turning in the skeleton, the
            // estimate about its rotation is corrected for too.
            let forearm_correction = if self.forearm_index.is_some() {
                estimate.forearm
            } else {
                0.0
            };
            let correcting = self.settings.model_error_time.is_some()
                && (correction != 0.0 || forearm_correction != 0.0);
            if correcting {
                let inertia = self.inertia()?;
                ahead.qdd[elbow_index] -= correction / inertia;
            }
            // With line muscles beside the bodies, the controller's line
            // model has them too (and the grasp free, held on the handle);
            // the correction is the same change of the elbow's target.
            // Tissue round 16: with the wrist balanced, a change of the
            // elbow's acceleration alone would also ask the wrist for the
            // moment that accelerates the hand and the load with it, which
            // the correction does not mean; the change of the target's
            // accelerations is then the one that changes the wanted joint
            // forces by the correction at the elbow alone.
            let (command, elbow) = match &self.line_muscles {
                Some(lines) => {
                    let state = lines.controller_state_turned(
                        self.q,
                        self.qd,
                        self.forearm,
                        &self.activations,
                    )?;
                    // Tissue round 22: likewise with the forearm's rotation
                    // balanced. Tissue round 23: with it turning in the
                    // skeleton, the controller sees its actual angle and
                    // speed, holds it at the reference, and the change of
                    // the target's accelerations also corrects for the
                    // estimate about it.
                    let others_free = self.settings.wrist == Wrist::Balanced
                        || self.settings.forearm.balanced_by_muscles();
                    let ahead = if others_free && correcting {
                        lines.corrected_target_turned(
                            &uncorrected,
                            self.q,
                            self.forearm,
                            [correction, forearm_correction],
                        )?
                    } else {
                        lines.target(&elbow_part(&ahead, elbow_index))
                    };
                    let command = lines.controller.track_ahead(
                        &state,
                        &lines.target(&target),
                        &ahead,
                        self.settings.tracking,
                    )?;
                    (command, lines.elbow)
                }
                None => {
                    // Without the line muscles the controller is the bodies'
                    // line muscles on the skeleton itself; with the forearm
                    // turning it holds the rotation at its reference.
                    let line = self.line_activations(&self.activations);
                    let state = self.model.pack(&self.pose(), &self.speeds(), &line, &[])?;
                    let command = self.model.track_ahead(
                        &state,
                        &self.skeleton_target(&target),
                        &ahead,
                        self.settings.tracking,
                    )?;
                    (command, elbow_index)
                }
            };
            let wanted_moment = command.wanted_joint_forces[elbow]
                + if self.settings.model_error_time.is_some() {
                    correction
                } else {
                    0.0
                };
            // Activations follow the excitations, held over the step
            // (fourth-order Runge–Kutta in four sub-steps: the activation
            // time constant is three steps long).
            let (muscles, body_index) = match &self.line_muscles {
                Some(lines) => (lines.controller.muscles(), lines.body_index.clone()),
                None => (
                    self.model.muscles(),
                    self.bodies
                        .bodies
                        .iter()
                        .map(|body| body.line.index)
                        .collect(),
                ),
            };
            let next: Vec<f64> = body_index
                .iter()
                .zip(&self.activations)
                .map(|(&index, &activation)| {
                    follow_excitation(activation, command.excitations[index], &muscles[index], dt)
                })
                .collect();
            let lines_next: Vec<f64> = match &self.line_muscles {
                Some(lines) => lines
                    .line_index
                    .iter()
                    .zip(&lines.activations)
                    .map(|(&index, &activation)| {
                        follow_excitation(
                            activation,
                            command.excitations[index],
                            &muscles[index],
                            dt,
                        )
                    })
                    .collect(),
                None => Vec::new(),
            };
            let cost = self.advance(&next, &lines_next, dt, self.settings.max_halvings)?;
            if let Some(control) = self.settings.step_control {
                let after = self.motion.as_ref().map(|motion| motion.qdd[elbow_index]);
                let error = match (before, after) {
                    (Some(before), Some(after)) => StepControl::error(dt, before, after),
                    _ => 0.0,
                };
                rung = control.next_rung(rung, error);
            }
            step += multiple;
            let after = time + dt;
            let sample = self.sample(
                after,
                plan.target(after).q[0],
                (wanted_moment, estimate),
                cost,
            )?;
            if let Some(time_constant) = self.settings.model_error_time {
                self.model_error
                    .follow(sample.moment - sample.line_moment, dt, time_constant);
                if let Some(forearm) = &sample.forearm {
                    self.model_error.follow_forearm(
                        forearm.moment - forearm.line_moment,
                        dt,
                        time_constant,
                    );
                }
            }
            each(&sample, self)?;
            samples.push(sample);
        }
        Ok(samples)
    }
}

/// The elbow's part of the skeleton's target `skeleton` (the elbow at
/// `elbow`), as a one-coordinate target.
fn elbow_part(skeleton: &Target, elbow: usize) -> Target {
    let mut target = Target::hold(DVector::from_element(1, skeleton.q[elbow]));
    target.qd[0] = skeleton.qd[elbow];
    target.qdd[0] = skeleton.qdd[elbow];
    target
}

/// The activation `activation` of `muscle` after `dt` seconds of the
/// excitation `excitation` held: fourth-order Runge–Kutta in four sub-steps
/// (the activation time constant is three steps long).
fn follow_excitation(
    activation: f64,
    excitation: f64,
    muscle: &biomech::model::Muscle,
    dt: f64,
) -> f64 {
    let rate = |a: f64| {
        activation_rate(
            a,
            excitation,
            muscle.activation_time,
            muscle.deactivation_time,
            muscle.activation_smoothing,
        )
    };
    let h = dt / 4.0;
    let mut a = activation;
    for _ in 0..4 {
        let k1 = rate(a);
        let k2 = rate(a + 0.5 * h * k1);
        let k3 = rate(a + 0.5 * h * k2);
        let k4 = rate(a + h * k3);
        a += h * (k1 + 2.0 * k2 + 2.0 * k3 + k4) / 6.0;
    }
    a.clamp(0.0, 1.0)
}

/// The line model at one instant of its own curl.
#[derive(Clone, Debug)]
pub struct LineSample {
    pub time: f64,
    pub target: f64,
    pub q: f64,
    pub qd: f64,
    /// One activation per muscle of the line model.
    pub activations: Vec<f64>,
    /// Elbow moment of the muscles, and each muscle's tension.
    pub moment: f64,
    pub pulls: Vec<f64>,
    /// Work delivered by the active fibres and energy lost in joint
    /// damping since the start, in joules.
    pub fibre_work: f64,
    pub damping_loss: f64,
}

/// The line model following `plan` by itself, with tendons that do not
/// stretch, from rest at the plan's first angle with the activations that
/// hold it there: what the tissue elbow is compared with. Integrated by the
/// classical fourth-order Runge–Kutta method in steps of `time_step`
/// seconds and sampled every `every` steps.
pub fn line_curl(
    model: &Model,
    plan: &CurlPlan,
    tracking: Tracking,
    time_step: f64,
    every: usize,
) -> Result<Vec<LineSample>, ModelError> {
    let from = DVector::from_element(1, plan.from);
    let count = model.muscles().len();
    let resting = vec![tracking.minimum_activation; count];
    let guess = model.pack(&from, &DVector::zeros(1), &resting, &[])?;
    let still = Target::hold(from.clone());
    let holding = model
        .track_ahead(&guess, &still, &still, tracking)?
        .wanted_activations;
    let start = model.pack(&from, &DVector::zeros(1), &holding, &[])?;
    let n = start.len();
    let mut y = DVector::zeros(n + 2);
    y.rows_mut(0, n).copy_from(&start);
    // Planned for the end of the activation horizon, as the tissue elbow's
    // controller is.
    let ahead_of = |state: &DVector<f64>, time: f64| {
        model.track_ahead(
            state,
            &plan.target(time),
            &plan.target(time + tracking.activation_horizon),
            tracking,
        )
    };
    let derivative = |time: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let state = y.rows(0, n).into_owned();
        let command = ahead_of(&state, time)?;
        let evaluation = model.evaluate(&state, &command.excitations)?;
        let mut dy = DVector::zeros(n + 2);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.active_power;
        dy[n + 1] = evaluation.damping_power;
        Ok(dy)
    };
    let sample = |time: f64, y: &DVector<f64>| -> Result<LineSample, ModelError> {
        let state = y.rows(0, n).into_owned();
        let command = ahead_of(&state, time)?;
        let evaluation = model.evaluate(&state, &command.excitations)?;
        Ok(LineSample {
            time,
            target: plan.target(time).q[0],
            q: y[0],
            qd: y[1],
            activations: y.as_slice()[2..2 + count].to_vec(),
            moment: evaluation.muscle_joint_forces[0],
            pulls: evaluation
                .muscles
                .iter()
                .map(|muscle| muscle.state.tendon_force)
                .collect(),
            fibre_work: y[n],
            damping_loss: y[n + 1],
        })
    };
    let steps = (plan.length() / time_step).round() as usize;
    let mut samples = vec![sample(0.0, &y)?];
    for step in 0..steps {
        let time = step as f64 * time_step;
        let k1 = derivative(time, &y)?;
        let k2 = derivative(time + 0.5 * time_step, &(&y + &k1 * (0.5 * time_step)))?;
        let k3 = derivative(time + 0.5 * time_step, &(&y + &k2 * (0.5 * time_step)))?;
        let k4 = derivative(time + time_step, &(&y + &k3 * time_step))?;
        y += (k1 + k2 * 2.0 + k3 * 2.0 + k4) * (time_step / 6.0);
        if (step + 1) % every.max(1) == 0 {
            samples.push(sample(time + time_step, &y)?);
        }
    }
    Ok(samples)
}
