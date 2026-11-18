//! The arm definition file.
//!
//! Everything geometric is given in one pose, the **reference pose** (the
//! pose of the anatomy atlas the model was built from), in one world frame:
//! metres, x forward (the way the subject faces), y up, z towards the
//! subject's right. Positions
//! of joints, centres of mass, muscle path points and wrapping surfaces are
//! world positions in that pose; [`crate::Arm::assemble`] works out where
//! each one sits on its bone.

use serde::{Deserialize, Serialize};

/// The file format version this crate reads.
pub const SCHEMA: u32 = 1;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ArmDefinition {
    pub schema: u32,
    pub name: String,
    pub subject: Subject,
    /// Gravitational acceleration in the world frame, in m/s².
    pub gravity: [f64; 3],
    pub activation: ActivationDefinition,
    /// The fibres' force–velocity curve, the same for every muscle. A
    /// definition without one has the published curve of the muscle model.
    #[serde(default)]
    pub fibres: FibreDynamicsDefinition,
    /// Parents come before their children.
    pub bodies: Vec<BodyDefinition>,
    /// Named points that move with a body, for attaching loads and for
    /// describing tasks.
    #[serde(default)]
    pub landmarks: Vec<LandmarkDefinition>,
    pub muscles: Vec<MuscleDefinition>,
    /// The lumped grasp (stage H1 of R18e), added to the arm by
    /// [`ArmDefinition::with_grasp`]; see [`crate::grasp`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grasp: Option<crate::grasp::GraspDefinition>,
}

/// A named point fixed to a body.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LandmarkDefinition {
    pub name: String,
    pub body: String,
    pub at: [f64; 3],
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    pub stature_m: f64,
    pub body_mass_kg: f64,
    pub description: String,
}

/// How fast activation follows excitation, the same for every muscle.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ActivationDefinition {
    pub activation_time_s: f64,
    pub deactivation_time_s: f64,
    pub smoothing: f64,
    pub source: String,
}

/// The fibres' force–velocity curve: the four constants of the muscle
/// model's form `d1 asinh(d2 v + d3) + d4`
/// ([`biomech::muscle::curves::ForceVelocity`]).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FibreDynamicsDefinition {
    pub force_velocity: [f64; 4],
    /// How the constants were obtained.
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub source: String,
}

impl Default for FibreDynamicsDefinition {
    fn default() -> Self {
        Self {
            force_velocity: biomech::muscle::curves::ForceVelocity::DE_GROOTE_2016.constants,
            note: "The published curve of the muscle model.".into(),
            source: "degroote2016".into(),
        }
    }
}

/// The tendon strain at peak force of a muscle whose definition does not
/// state one: the muscle model's default (OpenSim 4.6).
fn default_tendon_strain() -> f64 {
    0.049
}

/// A rigid body and the joint that carries it on its parent.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BodyDefinition {
    pub name: String,
    /// `None` for the one body that is fixed in the world.
    pub parent: Option<String>,
    /// The point every axis of this body's joint passes through.
    pub joint_centre: [f64; 3],
    /// The joint's turns, in order from the parent outward. Empty for a body
    /// welded to its parent.
    pub joints: Vec<JointDefinition>,
    /// Kilograms.
    pub mass: f64,
    pub centre_of_mass: [f64; 3],
    /// Rotational inertia about the centre of mass, in world axes, in kg·m².
    pub inertia: [[f64; 3]; 3],
    /// Atlas files drawn with this body.
    #[serde(default)]
    pub meshes: Vec<String>,
    #[serde(default)]
    pub source: String,
}

/// What a joint coordinate measures.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JointKind {
    /// An angle about the axis, in radians.
    #[default]
    Turn,
    /// A distance along the axis, in metres. Used by joints whose bones are
    /// free to shift against each other (see [`crate::real_elbow`]).
    Slide,
}

impl JointKind {
    fn is_turn(&self) -> bool {
        *self == JointKind::Turn
    }
}

/// One freedom of a joint: a turn about a fixed axis or a slide along it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct JointDefinition {
    /// Name of the joint coordinate, for example `elbow_flexion`.
    pub coordinate: String,
    /// A turn (the default, and left out of the file) or a slide.
    #[serde(default, skip_serializing_if = "JointKind::is_turn")]
    pub kind: JointKind,
    /// Unit vector; a positive coordinate turns the body about it by the
    /// right-hand rule, or slides it along it.
    pub axis: [f64; 3],
    /// Value of the coordinate in the reference pose, in radians (metres for a slide).
    pub reference_angle: f64,
    /// Smallest and largest value the joint reaches, in radians (metres for a slide).
    pub range: [f64; 2],
    #[serde(default)]
    pub source: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MuscleDefinition {
    pub name: String,
    /// Maximum isometric force, in newtons.
    pub peak_force: f64,
    /// Metres.
    pub optimal_fibre_length: f64,
    /// Metres.
    pub tendon_slack_length: f64,
    /// Pennation angle at optimal fibre length, in radians.
    pub pennation: f64,
    /// Tendon strain at which the tendon carries the peak force.
    #[serde(default = "default_tendon_strain")]
    pub tendon_strain_at_peak_force: f64,
    /// The path from origin to insertion.
    pub points: Vec<PointDefinition>,
    #[serde(default)]
    pub wraps: Vec<WrapDefinition>,
    /// Where each value comes from: registry source ids and the rule used
    /// for anything derived or chosen.
    #[serde(default)]
    pub provenance: Vec<Provenance>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    /// What the entry is about, for example `peak_force` or `path`.
    pub of: String,
    /// `measured` (copied from the source), `derived` (computed from the
    /// atlas or from sourced values by the stated rule), `assumed` (an
    /// assumption made by the source), `calibrated` (set so that the model
    /// matches the measurement named) or `chosen`.
    pub kind: String,
    /// Registry id of the source, when there is one.
    #[serde(default)]
    pub source: String,
    pub note: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PointDefinition {
    pub body: String,
    pub at: [f64; 3],
}

/// A surface the path passes around between two consecutive points.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WrapDefinition {
    /// The surface lies between path points `after_point` and `after_point + 1`.
    pub after_point: usize,
    /// The body the surface is fixed to.
    pub body: String,
    pub surface: Surface,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Surface {
    Sphere {
        centre: [f64; 3],
        radius: f64,
    },
    /// A cylinder through `point` along `axis`.
    ///
    /// The turn about the axis from the span's first point to its second,
    /// in the way `sense` names, is counted from `least_turn` (radians) to a
    /// full turn more. Zero (the default) counts a turn of nought to a full
    /// turn. A negative value is how far the second point may fall behind
    /// the first, where the path is straight, before it counts as a full
    /// turn ahead: a tendon that unwinds from a bone as the bone turns.
    ///
    /// With `ends` the cylinder has a finite length, like the shaft of a
    /// bone: it reaches from the first to the second of those heights along
    /// the axis, measured from `point`, and a path that would touch it
    /// beyond an end is straight.
    ///
    /// With `held` the path is held on the surface on both sides, as a
    /// retinaculum or a fibro-osseous tunnel holds a tendon at the wrist:
    /// it does not lift off (bowstring) where a free path would, and its
    /// moment arm about the axis stays the radius (`Obstacle::Spool`).
    Cylinder {
        point: [f64; 3],
        axis: [f64; 3],
        radius: f64,
        sense: WrapSense,
        #[serde(default, skip_serializing_if = "is_zero")]
        least_turn: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ends: Option<[f64; 2]>,
        #[serde(default, skip_serializing_if = "is_false")]
        held: bool,
        /// Coulomb friction coefficient of the sheath the tendon slides in
        /// here (R18g). Used only when tendon friction is asked for
        /// ([`crate::tendon_friction`]); off, the path is frictionless.
        #[serde(default, skip_serializing_if = "is_zero")]
        friction: f64,
    },
}

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// Which way round a cylinder the path goes from its first point to its
/// second, as a turn about the cylinder's axis by the right-hand rule.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WrapSense {
    Positive,
    Negative,
    Shortest,
}
