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
    /// The individual fingers and thumb (hand stage H2), added to the arm by
    /// [`ArmDefinition::with_hand`] in place of the lumped grasp; see
    /// [`crate::hand`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hand: Option<crate::hand::HandDefinition>,
    /// The shoulder girdle as moving bones ([`crate::girdle`]): the default
    /// where the arm has a free shoulder ([`crate::Girdle::of`]). Without
    /// it, with the shoulder held, or assembled with
    /// [`crate::Girdle::Fixed`], the collar bone and shoulder blade are part
    /// of the fixed thorax.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub girdle: Option<GirdleDefinition>,
    /// The wrist as two joints in series, with the proximal carpal row
    /// driven by the hand's two angles ([`crate::carpus`], carpus round 1).
    /// Without it the wrist is one universal joint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carpus: Option<crate::carpus::CarpusDefinition>,
}

/// The collar bone and shoulder blade turned by a shoulder rhythm: their
/// orientations against the thorax are straight-line functions of how far
/// the humerus is raised from the trunk ([`crate::girdle`]). Positions are
/// world positions in the atlas pose; angles are radians.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GirdleDefinition {
    /// The thorax's axes in the world (ISB: forward, up, right), each a
    /// unit vector.
    pub thorax_axes: [[f64; 3]; 3],
    /// The point the collar bone turns about.
    pub sternoclavicular_centre: [f64; 3],
    /// The point the shoulder blade turns about, carried by the collar bone.
    pub acromioclavicular_centre: [f64; 3],
    pub clavicle: GirdleBoneDefinition,
    pub scapula: GirdleBoneDefinition,
    /// The coordinates whose angles give the humerus's elevation
    /// `acos(cos f · cos a)`.
    pub flexion: String,
    pub abduction: String,
    /// Their values in the pose at which the girdle is at rest; used too when
    /// either is held.
    pub rest_flexion: f64,
    pub rest_abduction: f64,
    /// Below this elevation the girdle follows the square of the elevation,
    /// so that the rhythm is smooth where the arm hangs (radians).
    pub linear_from: f64,
    /// Flexion below zero (extension) counts as `f·exp(f/scale)`, which
    /// returns to nothing: the girdle stays near rest in extension.
    pub extension_scale: f64,
    /// Path points that move with the collar bone or the shoulder blade
    /// rather than the thorax.
    pub carried: Vec<CarriedPointDefinition>,
    /// Tendon slack lengths set again with the girdle at rest, for the
    /// muscles whose calibration pose or range the girdle changes.
    #[serde(default)]
    pub tendon_slack_lengths: Vec<GirdleTendonDefinition>,
    /// Surfaces fixed to the scapula that muscle lines pass under (the
    /// coracoacromial arch).
    #[serde(default)]
    pub wraps: Vec<GirdleWrapDefinition>,
    /// Lines of the glenohumeral capsule, from the scapula to the humerus,
    /// that restrain the joint at the ends of its range.
    #[serde(default)]
    pub capsule: Vec<CapsuleLineDefinition>,
    /// The glenoid's frame on the scapula, from which postures of the
    /// humerus against the scapula are read as the capsule's cadaver
    /// studies state them ([`crate::scapular_posture`]; capsule round C1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glenoid: Option<GlenoidFrameDefinition>,
    /// The capsule as one membrane between its measured ends (capsule
    /// round C1, [`crate::capsule_membrane`]); staged: it acts in place of
    /// the lines it names only when `on`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capsule_membrane: Option<CapsuleMembraneDefinition>,
    /// The capsule as a fibre-reinforced membrane (capsule round C2), staged
    /// beside the isotropic one: it never acts from here (a variant puts it
    /// in `capsule_membrane`, turned on), and the builder writes it to its
    /// own file rather than `arm.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capsule_fibre_membrane: Option<CapsuleMembraneDefinition>,
    /// The girdle's own muscles (trapezius, serratus anterior, the
    /// rhomboids, levator scapulae, pectoralis minor), from the thorax to
    /// the collar bone or the shoulder blade. They are part of the arm only
    /// when the girdle moves: fixed to the thorax they would neither change
    /// length nor act.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub muscles: Vec<MuscleDefinition>,
    /// The scapulothoracic gliding surface (shoulder round 3): an ellipsoid
    /// fitted to the outer surface of the right ribs, fixed to the thorax,
    /// that serratus anterior passes over and the scapula slides on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scapulothoracic: Option<GlidingSurfaceDefinition>,
    #[serde(default)]
    pub provenance: Vec<Provenance>,
}

/// The scapulothoracic gliding surface: the ellipsoid
/// `Σ ((p − centre) · axes[k] / radii[k])² = 1`, in the atlas world frame.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GlidingSurfaceDefinition {
    pub centre: [f64; 3],
    /// Unit vectors: the thorax's forward, up and right axes.
    pub axes: [[f64; 3]; 3],
    /// Semi-axes along `axes`, in metres.
    pub radii: [f64; 3],
    /// The scapula's points that slide on it, in the atlas pose (carried
    /// by the scapula): the inferior angle (AI) and the root of the spine
    /// (TS).
    pub scapula_points: [[f64; 3]; 2],
}

impl GlidingSurfaceDefinition {
    /// How far `point` lies outside the surface along the line from the
    /// centre, in metres (negative inside): `|p − c| (1 − 1/ρ)` with `ρ`
    /// the point's ellipsoidal radius.
    pub fn radial_distance(&self, point: &[f64; 3]) -> f64 {
        let r: [f64; 3] = std::array::from_fn(|k| point[k] - self.centre[k]);
        let along = |k: usize| -> f64 { (0..3).map(|i| r[i] * self.axes[k][i]).sum::<f64>() };
        let rho = (0..3)
            .map(|k| (along(k) / self.radii[k]).powi(2))
            .sum::<f64>()
            .sqrt();
        let length = r.iter().map(|x| x * x).sum::<f64>().sqrt();
        if rho == 0.0 {
            return -self.radii.iter().copied().fold(f64::INFINITY, f64::min);
        }
        length * (1.0 - 1.0 / rho)
    }
}

/// A surface on the scapula that a muscle's path passes around, placed
/// before the muscle's own surfaces between the same two points.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GirdleWrapDefinition {
    pub muscle: String,
    pub after_point: usize,
    pub surface: Surface,
}

/// One line of the glenohumeral capsule: from the glenoid's rim (on the
/// scapula) to the humerus, around the head of the humerus.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CapsuleLineDefinition {
    pub name: String,
    /// World positions in the atlas pose.
    pub glenoid: [f64; 3],
    pub humerus: [f64; 3],
    /// The sphere the line passes over, on the humerus.
    pub head_centre: [f64; 3],
    pub head_radius: f64,
    /// Length at which the line starts to carry load, in metres.
    pub zero_load_length: f64,
    pub law: CapsuleLaw,
    pub provenance: Vec<Provenance>,
}

/// The force law of a capsule line.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CapsuleLaw {
    /// Veronda–Westmann tissue, `W = C₁[e^{C₂(Ĩ₁−3)} − 1] − (C₁C₂/2)(Ĩ₂−3)`,
    /// stretched along the line: `c1` in pascals, `c2` dimensionless, over a
    /// cross-section `area` in square metres.
    VerondaWestmann { c1: f64, c2: f64, area: f64 },
    /// A measured structural stiffness in N/m past a toe region (the
    /// ligament law of `biomech::ligament`).
    Linear { stiffness: f64, toe_strain: f64 },
}

/// The glenoid's frame (R18c's patch rule, measured by the builder), world
/// positions and directions in the atlas pose, carried by the scapula.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GlenoidFrameDefinition {
    /// The centre of the glenoid's articular patch.
    pub centre: [f64; 3],
    /// Unit vector along the glenoid's long axis, upwards.
    pub superior: [f64; 3],
    /// Unit vector from the glenoid's centre towards the head's centre.
    pub normal: [f64; 3],
    /// The head's centre (the glenohumeral joint's centre), carried by the
    /// humerus.
    pub head: [f64; 3],
}

/// The glenohumeral capsule as one membrane (capsule round C1): triangles
/// between a ring of nodes on the glenoid's rim and a ring on the humerus
/// beyond the head's articular margin, their middle nodes free, the sheet
/// sliding without friction over the head's sphere. Every geometric value
/// is in metres; the reference positions are those of the construction
/// posture (the capsule's measured strain-free posture), the bound
/// positions those of the atlas pose.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CapsuleMembraneDefinition {
    /// Whether the membrane acts in the assembled arm (with the moving
    /// girdle), in place of the lines named in `replaces`. Staged: false
    /// until it is validated.
    pub on: bool,
    /// The capsule lines the membrane replaces when `on`.
    pub replaces: Vec<String>,
    pub nodes: Vec<MembraneNodeDefinition>,
    pub triangles: Vec<MembraneTriangleDefinition>,
    /// The sphere of the head the sheet slides on, carried by the humerus.
    pub head_centre: [f64; 3],
    pub head_radius: f64,
    /// Penalty of the sheet's contact with the head, in pascals per metre
    /// of penetration (each node's share of the sheet's area times this is
    /// its spring).
    pub contact_stiffness: f64,
    #[serde(default)]
    pub provenance: Vec<Provenance>,
}

/// One node of the capsule membrane.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MembraneNodeDefinition {
    /// Its place in the construction posture (the reference shape).
    pub reference: [f64; 3],
    /// The bone it is fixed to (`scapula` or `humerus`), or none for a free
    /// node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bound: Option<String>,
    /// Where it lies in the atlas pose if carried by the scapula and by the
    /// humerus from the construction posture; a free node's start in a new
    /// pose blends the two by `share`.
    pub on_scapula: [f64; 3],
    pub on_humerus: [f64; 3],
    pub share: f64,
}

/// One triangle of the capsule membrane: a Veronda–Westmann sheet
/// ([`crate::capsule_membrane::SheetLaw`]) whose reference shape is the
/// construction shape scaled by `meridian_scale` along `meridian`.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MembraneTriangleDefinition {
    pub nodes: [usize; 3],
    /// Veronda–Westmann constants: `c1` in pascals, `c2` dimensionless.
    pub c1: f64,
    pub c2: f64,
    /// Reference thickness, in metres.
    pub thickness: f64,
    /// The direction from the glenoid towards the humerus in the
    /// construction posture, and the scale of the reference shape along it.
    pub meridian: [f64; 3],
    pub meridian_scale: f64,
    /// Capsule round C2: the triangle's collagen reinforcement, if it is
    /// fibre-reinforced ([`crate::capsule_membrane::Reinforcement`]); none
    /// for the isotropic sheet of capsule round C1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fibre: Option<MembraneFibreDefinition>,
}

/// The fibre reinforcement of one membrane triangle (capsule round C2).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MembraneFibreDefinition {
    /// The fibres' direction in the construction posture (projected onto
    /// the triangle's plane; its sign does not matter).
    pub direction: [f64; 3],
    /// The measured ratio of the tissue's tangent modulus along the fibres
    /// to that across them (at least one).
    pub transverse_ratio: f64,
}

/// One girdle bone's orientation against the thorax, as ISB Y–X′–Z″ angles.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GirdleBoneDefinition {
    /// Atlas files drawn with the bone.
    pub meshes: Vec<String>,
    /// The bone as drawn in the atlas.
    pub atlas_angles: [f64; 3],
    /// The bone at rest, when the humerus is at the rest elevation.
    pub rest_angles: [f64; 3],
    /// Change of each angle per radian of elevation.
    pub rhythm: [f64; 3],
}

/// A path point carried by a girdle bone.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CarriedPointDefinition {
    pub muscle: String,
    pub point: usize,
    /// Own-mesh stage 10: the point is one of the muscle's `parts`' (this
    /// index), not of its own path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<usize>,
    /// `clavicle` or `scapula`.
    pub bone: String,
}

/// A muscle's tendon slack length with the girdle moving, in metres.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GirdleTendonDefinition {
    pub muscle: String,
    pub tendon_slack_length: f64,
    pub note: String,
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
    /// The fibres' passive force–length curve, the same for every muscle
    /// ([`biomech::muscle::curves::PassiveForceLength`]); the muscle model's
    /// published curve when not stated.
    #[serde(default)]
    pub passive: PassiveCurveDefinition,
}

impl Default for FibreDynamicsDefinition {
    fn default() -> Self {
        Self {
            force_velocity: biomech::muscle::curves::ForceVelocity::DE_GROOTE_2016.constants,
            note: "The published curve of the muscle model.".into(),
            source: "degroote2016".into(),
            passive: PassiveCurveDefinition::default(),
        }
    }
}

/// The fibres' passive force–length curve: its shape and its strain at peak
/// force ([`biomech::muscle::curves::PassiveForceLength`]).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PassiveCurveDefinition {
    pub shape: f64,
    pub strain_at_peak_force: f64,
    /// How the constants were obtained.
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub source: String,
    /// The longest normalised fibre length (fibre length over optimal fibre
    /// length) at which the curve's source measured passive force. Beyond it
    /// the curve is an extrapolation, and a pose that takes a muscle there is
    /// flagged ([`crate::passive_range`]), not refitted. `None` for a curve
    /// that is not a measurement's (the muscle model's published one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measured_to: Option<f64>,
}

impl Default for PassiveCurveDefinition {
    fn default() -> Self {
        let published = biomech::muscle::curves::PassiveForceLength::DE_GROOTE_2016;
        Self {
            shape: published.shape,
            strain_at_peak_force: published.strain_at_one,
            note: "The published curve of the muscle model.".into(),
            source: "degroote2016".into(),
            measured_to: None,
        }
    }
}

impl PassiveCurveDefinition {
    /// The curve the muscle model uses.
    pub fn curve(&self) -> biomech::muscle::curves::PassiveForceLength {
        biomech::muscle::curves::PassiveForceLength {
            shape: self.shape,
            strain_at_one: self.strain_at_peak_force,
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
    /// Further paths counted in this one's length and pull in their shares
    /// (hand H2b, `biomech::path::PathPart`): the branches of a tendon
    /// network, or the tendon a muscle's origin rides on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PathPartDefinition>,
    /// The path's last span is a ligament of this length (metres) that goes
    /// slack when its ends come closer (carpus round 7,
    /// `biomech::path::MusclePath::with_slack_end`): flexor carpi ulnaris's
    /// continuation beyond the pisiform. `None`: the span is tendon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slack_end: Option<f64>,
}

/// A part of a muscle's path ([`MuscleDefinition::parts`]). A branch's first
/// point is the muscle's last; `after_point` counts in the part's points.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PathPartDefinition {
    /// The part's length and pull count this many times (negative: the
    /// muscle's origin rides on the part).
    pub share: f64,
    /// Metres added to the length. With `relative` it is set when the hand
    /// is added (`ArmDefinition::with_hand`) so that the part adds nothing
    /// in the reference pose.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub offset: f64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub relative: bool,
    pub points: Vec<PointDefinition>,
    #[serde(default)]
    pub wraps: Vec<WrapDefinition>,
    pub note: String,
}

/// A held pulley's moment arm made to follow a measured curve of its joint's
/// angle (`biomech::path::Cam`).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CamDefinition {
    /// The measured moment arm, metres: `a θ² + b θ + c` as `[a, b, c]`,
    /// with θ the joint angle in radians, positive in the joint's positive
    /// sense about the pulley's axis.
    pub moment_arm: [f64; 3],
    /// The range the curve was fitted over, radians; beyond it the end
    /// values hold.
    pub range: [f64; 2],
    /// The moment arm the pulley itself gives (its radius, signed as
    /// `moment_arm`); the cam adds the difference.
    pub pulley: f64,
    /// Perpendicular to the axis: the direction from the axis to the path's
    /// point after the pulley when the joint angle is zero (reference pose).
    pub zero: [f64; 3],
    pub source: String,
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
    /// beyond an end is straight, or with `rims` passes over the end's rim.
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
        /// With `ends`: a path that would touch the cylinder beyond an end
        /// passes over that end's rim instead of being straight, so its
        /// length changes continuously as the bodies move (own-mesh stage
        /// 6; `Obstacle::Spool`'s `rims`). Not used with `held`.
        #[serde(default, skip_serializing_if = "is_false")]
        rims: bool,
        /// Coulomb friction coefficient of the sheath the tendon slides in
        /// here (R18g). Used only when tendon friction is asked for
        /// ([`crate::tendon_friction`]); off, the path is frictionless.
        #[serde(default, skip_serializing_if = "is_zero")]
        friction: f64,
        /// With `held`: the moment arm follows a measured curve of the
        /// joint's angle (hand H2b).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cam: Option<CamDefinition>,
    },
    /// An elliptic cylinder through `point` along `axis`, its cross-section
    /// the ellipse with semi-axes `radii` along `major` and `axis × major`
    /// (shoulder round 3: the section of the scapulothoracic gliding
    /// surface a muscle passes over). The path takes the shorter way round.
    EllipticCylinder {
        point: [f64; 3],
        axis: [f64; 3],
        major: [f64; 3],
        radii: [f64; 2],
    },
    /// The head of the humerus joined to its neck (shoulder round 6): the
    /// sphere about `centre`, and past the circle where they meet, the
    /// narrower cylinder of `neck_radius` on `axis` through the centre,
    /// `axis` pointing from the head down the neck (`Obstacle::HeadAndNeck`).
    HeadAndNeck {
        centre: [f64; 3],
        axis: [f64; 3],
        radius: f64,
        neck_radius: f64,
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
