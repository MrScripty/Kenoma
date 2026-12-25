//! The lumped grasp (stage H1 of R18e): the four fingers as one body that
//! turns on the hand about the axis through the heads of the second to
//! fifth metacarpals, closed by the long finger flexors and a lumped
//! intrinsic actuator and opened by the long finger extensors; and a handle
//! held between the palm and the fingers by contact with friction.
//!
//! The hand stays one rigid body: the fingers' joints (MCP, PIP, DIP) are
//! lumped into one turn at the knuckles. The definition built from the atlas
//! (`ArmDefinition::grasp`) carries the geometry and the research values;
//! [`ArmDefinition::with_grasp`] turns it into a body, a joint, re-ended
//! tendons and one more muscle. With the grasp at its reference angle the
//! fingers sit as the atlas draws them, and every tendon length, and so
//! every fibre length and force, is what it is without the grasp: the
//! tendons' slack lengths take up the change of path beyond the hand's last
//! held point. The hand body gives up the fingers' mass, so the hand and
//! fingers together have the hand segment's mass, centre and inertia.
//!
//! A held object ([`ArmDefinition::grasping`]) is carried at its two
//! contacts, half at the palm and half at the fingers, and the handle
//! ([`HandleContact`]) pushes the fingers open in proportion to how far they
//! close into it. The friction at the two contacts, with the hand's wrap
//! round the handle, can carry the object's load only while the squeeze,
//! the normal force, is at least the load across the squeeze over 2 w μ,
//! plus half the load along it ([`HandleContact::contact_margin`]): the
//! finger flexors must hold the fingers closed on the handle, which is what
//! loads them. How hard they squeeze through a motion is R19b's grip law
//! ([`grip`], grasp round 3): a safety factor above that need, following
//! the load as it is planned.

use std::sync::Arc;

use nalgebra::{DVector, Matrix3, Rotation3, Unit, Vector3, Vector6};
use serde::{Deserialize, Serialize};

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use biomech::model::Tendon;

use crate::definition::{
    ArmDefinition, BodyDefinition, JointDefinition, MuscleDefinition, PointDefinition, Provenance,
    Surface, WrapDefinition,
};
use crate::{Arm, ArmError};

pub mod grip;
pub use grip::{GripLaw, GripPlan, GripReflex};

/// The name of the fingers' body and of the grasp's coordinate.
pub const FINGERS: &str = "fingers";
pub const GRASP: &str = "grasp";

/// How a held object is carried. The grasp is the default since grasp
/// round 2 (the owner's decision of 2026-11-18): the object is held in the
/// handle by friction, and the finger flexors carry it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    /// In the handle of the lumped grasp ([`ArmDefinition::grasping`]).
    #[default]
    Grasp,
    /// Fixed to the hand at the `grip` landmark
    /// ([`ArmDefinition::carrying`]), as before grasp round 2.
    Welded,
}

/// The lumped grasp as the atlas and the research give it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GraspDefinition {
    /// The point the grasp's axis passes through: the mean of the heads of
    /// the second to fifth metacarpals (atlas pose, world, metres).
    pub joint_centre: [f64; 3],
    /// The grasp's turn: axis along the knuckles, positive closing the
    /// fingers towards the palm; reference angle the fingers' flexion at
    /// the knuckles as the atlas draws them.
    pub joint: JointDefinition,
    /// The fingers' mass, centre of mass and inertia (atlas pose, world).
    pub mass: f64,
    pub centre_of_mass: [f64; 3],
    pub inertia: [[f64; 3]; 3],
    /// Atlas files drawn with the fingers (moved from the hand).
    pub meshes: Vec<String>,
    /// The long finger tendons that cross the knuckles.
    pub tendons: Vec<GraspTendon>,
    /// The intrinsic muscles of the fingers, lumped into one, complete but
    /// for its tendon slack length (set when the grasp is added).
    pub intrinsic: MuscleDefinition,
    pub handle: HandleDefinition,
    pub provenance: Vec<Provenance>,
    /// The object held in the handle, set by [`ArmDefinition::grasping`];
    /// absent from the atlas definition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<HeldObject>,
}

/// An object held in the handle by friction.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HeldObject {
    /// Kilograms.
    pub mass: f64,
    /// The squeeze the fingers are held closed with, in newtons: the
    /// grasp's angle in the reference pose is the one at which the handle
    /// pushes back with this force.
    pub squeeze: f64,
}

/// How one long tendon crosses the knuckles.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GraspTendon {
    pub muscle: String,
    /// The tendon's last point on the hand, before the knuckles: it replaces
    /// the path's points on the hand (atlas pose, world).
    pub on_hand: [f64; 3],
    /// Where it ends on the fingers (atlas pose, world).
    pub on_fingers: [f64; 3],
    /// The pulley at the knuckles, fixed to the hand: a held cylinder on the
    /// grasp's axis whose radius is the tendon's measured moment arm there.
    pub knuckle: Surface,
    /// Hand round H2r: how much more the tendon's path shortens from the
    /// atlas posture to the measured grip posture in the hand with its
    /// digits (H2, its slips weighted by their shares) than over the
    /// grasp's turn from its reference angle to its closure, in metres: the
    /// PIP and DIP's share, which one turn at the knuckles leaves out
    /// (derived by the builder). It is added to the slack length when the
    /// grasp is added, so that at the closure the fibres are as long as
    /// H2's; the moments keep the knuckle's moment arm. With the fingers
    /// open the fibres are that much shorter than H2's.
    #[serde(default)]
    pub interphalangeal_excursion: f64,
    pub source: String,
    pub note: String,
}

/// The handle and the contact that holds it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HandleDefinition {
    /// The handle's centre, carried by the hand (atlas pose, world): the
    /// `grip` landmark.
    pub centre: [f64; 3],
    /// Unit vector from the palm towards the fingers across the handle: the
    /// direction of the squeeze (atlas pose).
    pub normal: [f64; 3],
    /// Metres.
    pub radius: f64,
    /// The grasp angle at which the fingers meet the handle, in radians.
    pub closure: f64,
    /// Coulomb friction coefficient of skin on the handle.
    pub friction: f64,
    /// How many times the two contacts' friction the whole hand's wrap round
    /// the handle holds: the normal force round a cylinder held in a power
    /// grip is 2.43 times the grip a split handle measures (`welcome2004`),
    /// so the friction capacity is 2.43 μ N against the two contacts' 2 μ N,
    /// a factor of 1.22 (R19b section 1.3, derived). 1 when absent (the two
    /// contacts alone, as before grasp round 3).
    #[serde(default = "no_wrap")]
    pub wrap: f64,
    /// Normal stiffness of the contact, N/m, and its damping, N·s/m.
    pub stiffness: f64,
    pub damping: f64,
}

impl GraspDefinition {
    /// Where the fingers touch the handle, in the atlas pose (on the
    /// fingers): the point of the handle's surface on the fingers' side,
    /// turned back from the closure to the reference angle.
    pub fn finger_contact(&self) -> Vector3<f64> {
        let handle = &self.handle;
        let at_closure = vec3(&handle.centre) + vec3(&handle.normal) * handle.radius;
        self.turned(&at_closure, self.joint.reference_angle - handle.closure)
    }

    /// Where the palm touches the handle (on the hand).
    pub fn palm_contact(&self) -> Vector3<f64> {
        vec3(&self.handle.centre) - vec3(&self.handle.normal) * self.handle.radius
    }

    /// The squeeze's moment arm about the knuckles' axis, in metres: the
    /// distance from the axis of the line along the squeeze through the
    /// fingers' contact at the closure.
    pub fn squeeze_lever(&self) -> f64 {
        let handle = &self.handle;
        let normal = vec3(&handle.normal).normalize();
        let contact = vec3(&handle.centre) + normal * handle.radius;
        let offset = contact - vec3(&self.joint_centre);
        offset
            .cross(&normal)
            .dot(&vec3(&self.joint.axis).normalize())
            .abs()
    }

    /// A point of the fingers turned by `angle` about the grasp's axis.
    fn turned(&self, point: &Vector3<f64>, angle: f64) -> Vector3<f64> {
        let centre = vec3(&self.joint_centre);
        let axis = Unit::new_normalize(vec3(&self.joint.axis));
        centre + Rotation3::from_axis_angle(&axis, angle) * (point - centre)
    }
}

fn no_wrap() -> f64 {
    1.0
}

fn vec3(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

fn array(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

fn matrix(m: &[[f64; 3]; 3]) -> Matrix3<f64> {
    Matrix3::from_fn(|row, column| m[row][column])
}

/// Parallel-axis term of a point mass at `offset`.
fn shifted(mass: f64, offset: &Vector3<f64>) -> Matrix3<f64> {
    (Matrix3::identity() * offset.norm_squared() - offset * offset.transpose()) * mass
}

/// The length of a muscle's path in pose `q`.
fn path_length(arm: &Arm, muscle: &str, q: &nalgebra::DVector<f64>) -> Result<f64, ArmError> {
    let unit = arm
        .muscle(muscle)
        .and_then(|index| arm.model.muscles().get(index))
        .ok_or_else(|| invalid(format!("no muscle {muscle}")))?;
    unit.path
        .state(arm.model.skeleton(), q)
        .map(|state| state.length)
        .map_err(|source| ArmError::Path {
            muscle: muscle.into(),
            source,
        })
}

fn invalid(message: impl Into<String>) -> ArmError {
    ArmError::Grasp(message.into())
}

impl ArmDefinition {
    /// The same arm with the lumped grasp added (see the module's notes).
    pub fn with_grasp(self) -> Result<Self, ArmError> {
        let grasp = self
            .grasp
            .clone()
            .ok_or_else(|| invalid("the definition has no grasp"))?;
        if self.bodies.iter().any(|body| body.name == FINGERS) {
            return Err(invalid("the grasp has been added already"));
        }
        let before = Arm::assemble_as_drawn(self.clone(), Tendon::Rigid)?;
        let mut arm = self;
        // The fingers leave the hand: the hand keeps the rest of the segment.
        let hand = arm
            .bodies
            .iter_mut()
            .find(|body| body.name == "hand")
            .ok_or_else(|| invalid("the definition has no hand"))?;
        let (whole, centre) = (hand.mass, vec3(&hand.centre_of_mass));
        let rest = whole - grasp.mass;
        if rest <= 0.0 {
            return Err(invalid("the fingers are heavier than the hand"));
        }
        let fingers_centre = vec3(&grasp.centre_of_mass);
        let rest_centre = (centre * whole - fingers_centre * grasp.mass) / rest;
        let rest_inertia = matrix(&hand.inertia)
            - matrix(&grasp.inertia)
            - shifted(grasp.mass, &(fingers_centre - centre))
            - shifted(rest, &(rest_centre - centre));
        if rest_inertia.symmetric_eigenvalues().min() <= 0.0 {
            return Err(invalid("the hand less the fingers has no positive inertia"));
        }
        hand.mass = rest;
        hand.centre_of_mass = array(&rest_centre);
        hand.inertia = [0, 1, 2].map(|r| [0, 1, 2].map(|c| rest_inertia[(r, c)]));
        hand.meshes.retain(|mesh| !grasp.meshes.contains(mesh));
        arm.bodies.push(BodyDefinition {
            name: FINGERS.into(),
            parent: Some("hand".into()),
            joint_centre: grasp.joint_centre,
            joints: vec![grasp.joint.clone()],
            mass: grasp.mass,
            centre_of_mass: grasp.centre_of_mass,
            inertia: grasp.inertia,
            meshes: grasp.meshes.clone(),
            // A registry id: the hand segment's mass the fingers' share is
            // derived from (the grasp's provenance, "mass", says how).
            source: "deleva1996".into(),
        });
        // The long finger tendons: their points on the hand give way to one
        // held point before the knuckles, the pulley there and the end on
        // the fingers.
        for tendon in &grasp.tendons {
            let muscle = arm
                .muscles
                .iter_mut()
                .find(|muscle| muscle.name == tendon.muscle)
                .ok_or_else(|| invalid(format!("no muscle {}", tendon.muscle)))?;
            let kept = muscle
                .points
                .iter()
                .position(|point| point.body == "hand")
                .ok_or_else(|| invalid(format!("{} does not reach the hand", tendon.muscle)))?;
            if muscle.wraps.iter().any(|wrap| wrap.after_point >= kept) {
                return Err(invalid(format!(
                    "{} wraps beyond its first point on the hand",
                    tendon.muscle
                )));
            }
            muscle.points.truncate(kept);
            muscle.points.push(PointDefinition {
                body: "hand".into(),
                at: tendon.on_hand,
            });
            muscle.points.push(PointDefinition {
                body: FINGERS.into(),
                at: tendon.on_fingers,
            });
            muscle.wraps.push(WrapDefinition {
                after_point: kept,
                body: "hand".into(),
                surface: tendon.knuckle.clone(),
            });
            muscle.provenance.push(Provenance {
                of: "path at the knuckles".into(),
                kind: "derived".into(),
                source: tendon.source.clone(),
                note: tendon.note.clone(),
            });
        }
        arm.muscles.push(grasp.intrinsic.clone());
        // Each long tendon keeps its length, and with it its slack length
        // and compliance: its end on the fingers is moved along the fingers
        // until the path in the reference pose is as long as before (three
        // steps of Newton's method, the path's length growing one for one
        // with the end's distance); what is left goes to the slack length,
        // so the fibres are as long as before with the grasp at its
        // reference angle. That rest is a fraction of a micrometre except
        // for extensor digiti minimi, which the atlas ends at the knuckle.
        let q_before = before.reference_pose();
        let centre = vec3(&grasp.joint_centre);
        let axis = vec3(&grasp.joint.axis).normalize();
        for _ in 0..3 {
            let after = Arm::assemble_as_drawn(arm.clone(), Tendon::Rigid)?;
            let q_after = after.reference_pose();
            for tendon in &grasp.tendons {
                let short = path_length(&before, &tendon.muscle, &q_before)?
                    - path_length(&after, &tendon.muscle, &q_after)?;
                if let Some(end) = arm
                    .muscles
                    .iter_mut()
                    .find(|m| m.name == tendon.muscle)
                    .and_then(|muscle| muscle.points.last_mut())
                {
                    // Never nearer the knuckles than the built end: a
                    // tendon the atlas ends at the knuckle (extensor digiti
                    // minimi) is longer over them, and its slack length
                    // takes the difference below.
                    let at = vec3(&end.at);
                    let out = at - centre;
                    let along = (out - axis * out.dot(&axis)).normalize();
                    let built = vec3(&tendon.on_fingers) - centre;
                    let least = (built - axis * built.dot(&axis)).dot(&along);
                    let reach = (out.dot(&along) + short).max(least);
                    end.at = array(&(at + along * (reach - out.dot(&along))));
                }
            }
        }
        let after = Arm::assemble_as_drawn(arm.clone(), Tendon::Rigid)?;
        let mut q_after = after.reference_pose();
        for tendon in &grasp.tendons {
            // Hand H2r: and the PIP and DIP's excursion to the closure.
            let change = path_length(&after, &tendon.muscle, &q_after)?
                - path_length(&before, &tendon.muscle, &q_before)?
                + tendon.interphalangeal_excursion;
            if let Some(muscle) = arm.muscles.iter_mut().find(|m| m.name == tendon.muscle) {
                muscle.tendon_slack_length += change;
            }
        }
        let grasp_index = after
            .coordinate(GRASP)
            .ok_or_else(|| invalid("the grasp coordinate is missing"))?;
        let [low, high] = grasp.joint.range;
        let (mut shortest, mut longest) = (f64::INFINITY, 0.0_f64);
        for step in 0..=60 {
            q_after[grasp_index] = low + (high - low) * f64::from(step) / 60.0;
            let length = path_length(&after, &grasp.intrinsic.name, &q_after)?;
            (shortest, longest) = (shortest.min(length), longest.max(length));
        }
        let fibre = grasp.intrinsic.optimal_fibre_length * grasp.intrinsic.pennation.cos();
        let slack = (shortest + longest) / 2.0 - fibre;
        if slack <= 0.0 {
            return Err(invalid(
                "the intrinsic muscle's path is shorter than its fibres",
            ));
        }
        if let Some(muscle) = arm.muscles.last_mut() {
            muscle.tendon_slack_length = slack;
        }
        Ok(arm)
    }

    /// The same arm, with the grasp added, holding an object of `mass`
    /// kilograms in the handle still, in whatever orientation, with the
    /// grip law's squeeze ([`GripLaw::static_squeeze`], R19b: the safety
    /// factor over the weight's worst orientation). A motion whose squeeze
    /// follows its load: [`ArmDefinition::grasping_with`].
    pub fn grasping(self, mass: f64) -> Result<Self, ArmError> {
        let grasp = self
            .grasp
            .as_ref()
            .ok_or_else(|| invalid("the definition has no grasp"))?;
        let weight = mass * vec3(&self.gravity).norm();
        let squeeze = GripLaw::default().static_squeeze(&grasp.handle, weight);
        self.grasping_squeezing(mass, squeeze)
    }

    /// The same arm, with the grasp added, holding an object of `mass`
    /// kilograms through a motion with the squeeze the grip law `law` plans
    /// for it ([`GripLaw::plan`]): the fingers closed, in the reference pose,
    /// on the squeeze the plan gives at the first of `times`, and the plan,
    /// whose [`GripPlan::steer`] gives the controller the grasp's target as
    /// the squeeze follows the load.
    pub fn grasping_with(
        self,
        mass: f64,
        motion: impl Fn(&Arm, f64) -> Result<DVector<f64>, ArmError>,
        times: &[f64],
        law: &GripLaw,
    ) -> Result<(Self, GripPlan), ArmError> {
        let grasped = if self.bodies.iter().any(|body| body.name == FINGERS) {
            self.clone()
        } else {
            self.clone().with_grasp()?
        };
        let planning = Arm::assemble(grasped, Tendon::Rigid)?;
        let plan = law.plan(&planning, mass, |t| motion(&planning, t), times)?;
        let first = plan.planned_squeeze(plan.start());
        Ok((self.grasping_squeezing(mass, first)?, plan))
    }

    /// The same arm, with the grasp added, holding an object of `mass`
    /// kilograms through a motion at a constant squeeze, as grasp round 2
    /// did: the largest the friction needs at `times` (seconds) of the
    /// motion whose coordinates `motion` gives, on the arm with the grasp
    /// added ([`planned_squeeze`]), with no safety margin.
    pub fn grasping_through(
        self,
        mass: f64,
        motion: impl Fn(&Arm, f64) -> Result<DVector<f64>, ArmError>,
        times: &[f64],
    ) -> Result<Self, ArmError> {
        let grasped = if self.bodies.iter().any(|body| body.name == FINGERS) {
            self.clone()
        } else {
            self.clone().with_grasp()?
        };
        let planning = Arm::assemble(grasped, Tendon::Rigid)?;
        let squeeze = planned_squeeze(&planning, mass, |t| motion(&planning, t), times)?;
        self.grasping_squeezing(mass, squeeze)
    }

    /// The same arm, with the grasp added, holding an object of `mass`
    /// kilograms in the handle with a squeeze of `squeeze` newtons: the
    /// fingers closed on the handle, in the reference pose, to the angle at
    /// which it pushes back with that force; the object carried half at the
    /// palm's contact and half at the fingers', the two places the friction
    /// holds it; and the handle's contact added to the model when the arm
    /// is assembled with the grasp free ([`HandleContact`]).
    ///
    /// The fingers are closed by turning their body, the tendons' ends on
    /// it and its reference angle together, so that every coordinate means
    /// what it meant: only the reference pose changes, and a grasp held
    /// ([`ArmDefinition::holding`]) is held closed on the handle. (The
    /// atlas files drawn with the fingers are not turned.)
    pub fn grasping_squeezing(self, mass: f64, squeeze: f64) -> Result<Self, ArmError> {
        let mut arm = if self.bodies.iter().any(|body| body.name == FINGERS) {
            self
        } else {
            self.with_grasp()?
        };
        let mut grasp = arm
            .grasp
            .clone()
            .ok_or_else(|| invalid("the definition has no grasp"))?;
        if grasp.held.is_some() {
            return Err(invalid("the hand holds an object already"));
        }
        if !(mass.is_finite() && mass > 0.0 && squeeze.is_finite() && squeeze >= 0.0) {
            return Err(invalid(format!(
                "a held object needs a positive mass and a squeeze of at least zero ({mass} kg, {squeeze} N)"
            )));
        }
        let closed =
            grasp.handle.closure + squeeze / (grasp.handle.stiffness * grasp.squeeze_lever());
        let [low, high] = grasp.joint.range;
        if !(low..=high).contains(&closed) {
            return Err(invalid(format!(
                "the fingers would close to {:.1}°, outside their range",
                closed.to_degrees()
            )));
        }
        let turn = closed - grasp.joint.reference_angle;
        let centre = vec3(&grasp.joint_centre);
        let rotation =
            Rotation3::from_axis_angle(&Unit::new_normalize(vec3(&grasp.joint.axis)), turn);
        let turned = |point: &[f64; 3]| array(&(centre + rotation * (vec3(point) - centre)));
        let fingers = arm
            .bodies
            .iter_mut()
            .find(|body| body.name == FINGERS)
            .ok_or_else(|| invalid("the definition has no fingers"))?;
        fingers.centre_of_mass = turned(&fingers.centre_of_mass);
        let inertia = rotation.matrix() * matrix(&fingers.inertia) * rotation.matrix().transpose();
        fingers.inertia = [0, 1, 2].map(|r| [0, 1, 2].map(|c| inertia[(r, c)]));
        for joint in &mut fingers.joints {
            joint.reference_angle = closed;
        }
        for point in arm
            .muscles
            .iter_mut()
            .flat_map(|muscle| muscle.points.iter_mut())
            .filter(|point| point.body == FINGERS)
        {
            point.at = turned(&point.at);
        }
        if arm
            .muscles
            .iter()
            .flat_map(|muscle| &muscle.wraps)
            .any(|wrap| wrap.body == FINGERS)
        {
            return Err(invalid(
                "a path wraps on the fingers; turning it is not supported",
            ));
        }
        for landmark in arm.landmarks.iter_mut().filter(|mark| mark.body == FINGERS) {
            landmark.at = turned(&landmark.at);
        }
        grasp.centre_of_mass = turned(&grasp.centre_of_mass);
        grasp.inertia = fingers_inertia(&arm)?;
        grasp.joint.reference_angle = closed;
        for tendon in &mut grasp.tendons {
            tendon.on_fingers = turned(&tendon.on_fingers);
        }
        grasp.held = Some(HeldObject { mass, squeeze });
        let (palm, finger) = (grasp.palm_contact(), grasp.finger_contact());
        arm.grasp = Some(grasp);
        arm.carrying_at("hand", &palm, mass / 2.0)?
            .carrying_at(FINGERS, &finger, mass / 2.0)
    }
}

/// The fingers body's inertia as the definition now has it.
fn fingers_inertia(arm: &ArmDefinition) -> Result<[[f64; 3]; 3], ArmError> {
    arm.bodies
        .iter()
        .find(|body| body.name == FINGERS)
        .map(|body| body.inertia)
        .ok_or_else(|| invalid("the definition has no fingers"))
}

/// The squeeze that holds an object of `mass` kilograms by friction
/// through a motion with no margin: the largest, at `times` (seconds), of
/// [`HandleContact::needed_squeeze_with`] the object's load across and
/// along the squeeze ([`handle_load`]). `pose` gives the arm's coordinates
/// at a time. `arm` must have the grasp's definition and a hand; the grasp
/// itself need not be added.
///
/// Since grasp round 3 the load along the squeeze counts (R19b section
/// 1.3; item 4 of the owner's list): the object is carried half at each
/// contact, so the handle's contact force is the mean of the palm's and the
/// fingers' normal forces, which differ by that load; the weaker contact
/// has half of it less, and must still hold its share.
pub fn planned_squeeze(
    arm: &Arm,
    mass: f64,
    pose: impl Fn(f64) -> Result<DVector<f64>, ArmError>,
    times: &[f64],
) -> Result<f64, ArmError> {
    let grasp = arm
        .definition
        .grasp
        .as_ref()
        .ok_or_else(|| invalid("the definition has no grasp"))?;
    let mut largest: f64 = 0.0;
    for &time in times {
        let (across, along) = handle_load(arm, mass, &pose, time)?;
        largest = largest.max(needed(&grasp.handle, across, along));
    }
    Ok(largest)
}

/// The squeeze, the mean of the two contacts' normal forces, at which the
/// weaker contact holds its half of `across` by friction (with the wrap):
/// `across / (2 w μ) + |along| / 2`.
pub(crate) fn needed(handle: &HandleDefinition, across: f64, along: f64) -> f64 {
    across / (2.0 * handle.wrap * handle.friction) + along.abs() / 2.0
}

/// The load an object of `mass` kilograms puts on the handle at `time` of
/// the motion `pose`, in newtons: the force the hand must apply to it, its
/// mass times its acceleration less gravity, as its part across the squeeze
/// (which friction must hold) and its part along it (palm to fingers
/// positive). The acceleration is that of the handle's centre, carried by
/// the hand, by central differences 1 ms apart.
pub fn handle_load(
    arm: &Arm,
    mass: f64,
    pose: impl Fn(f64) -> Result<DVector<f64>, ArmError>,
    time: f64,
) -> Result<(f64, f64), ArmError> {
    let grasp = arm
        .definition
        .grasp
        .as_ref()
        .ok_or_else(|| invalid("the definition has no grasp"))?;
    handle_load_on(arm, &grasp.handle, mass, pose, time)
}

/// The same for a handle `handle` carried by the hand in place of the
/// grasp's (hand H2d: the handle the phalanges hold).
pub fn handle_load_on(
    arm: &Arm,
    handle: &HandleDefinition,
    mass: f64,
    pose: impl Fn(f64) -> Result<DVector<f64>, ArmError>,
    time: f64,
) -> Result<(f64, f64), ArmError> {
    let hand = arm
        .body("hand")
        .ok_or_else(|| invalid("the arm has no hand"))?;
    let gravity = vec3(&arm.definition.gravity);
    let place = |time: f64| -> Result<(Vector3<f64>, Vector3<f64>), ArmError> {
        let kinematics = arm.model.skeleton().kinematics(&pose(time)?)?;
        let point = arm.carried(hand, &vec3(&handle.centre), &kinematics)?;
        let normal = kinematics.rotation(hand.link)? * vec3(&handle.normal).normalize();
        Ok((point, normal))
    };
    const H: f64 = 1e-3;
    let ((before, _), (here, normal), (after, _)) =
        (place(time - H)?, place(time)?, place(time + H)?);
    let load = ((after - 2.0 * here + before) / (H * H) - gravity) * mass;
    let along = load.dot(&normal);
    Ok(((load - normal * along).norm(), along))
}

/// The force elements of a held object, for an arm assembled with the
/// grasp free: the handle's contact. None when no object is held or the
/// grasp is held (the contact is then within one rigid body).
pub(crate) fn held_elements(arm: &Arm) -> Result<Vec<Arc<dyn ForceElement>>, ArmError> {
    let held = arm
        .definition
        .grasp
        .as_ref()
        .is_some_and(|grasp| grasp.held.is_some());
    if !held || arm.coordinate(GRASP).is_none() || arm.body(FINGERS).is_none() {
        return Ok(Vec::new());
    }
    Ok(vec![Arc::new(HandleContact::of(arm)?)])
}

/// The handle's contact with the fingers: a stiff, damped spring along the
/// squeeze that pushes the fingers open, and the hand closed, as far as the
/// fingers close into the handle. Both forces act at the finger contact,
/// equal and opposite, so the pair loads only the grasp.
#[derive(Clone, Debug)]
pub struct HandleContact {
    name: String,
    hand: usize,
    fingers: usize,
    grasp: usize,
    /// In link frames: the handle's centre and the squeeze direction on the
    /// hand, the contact point on the fingers, and the grasp's axis point.
    centre: Vector3<f64>,
    normal: Vector3<f64>,
    contact: Vector3<f64>,
    axis_point: Vector3<f64>,
    axis: Vector3<f64>,
    radius: f64,
    stiffness: f64,
    damping: f64,
    friction: f64,
    wrap: f64,
}

/// What the handle does in one state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandleState {
    /// How far the fingers have closed into the handle, in metres.
    pub depth: f64,
    /// The squeeze, in newtons (zero when the fingers are off the handle).
    pub normal_force: f64,
}

impl HandleContact {
    /// The handle of an arm assembled with the grasp.
    pub fn of(arm: &Arm) -> Result<Self, ArmError> {
        let grasp = arm
            .definition
            .grasp
            .as_ref()
            .ok_or_else(|| invalid("the definition has no grasp"))?;
        let body = |name: &str| {
            arm.body(name)
                .ok_or_else(|| invalid(format!("the arm has no body {name}")))
        };
        let (hand, fingers) = (body("hand")?, body(FINGERS)?);
        let handle = &grasp.handle;
        Ok(Self {
            name: "handle".into(),
            hand: hand.link,
            fingers: fingers.link,
            grasp: arm
                .coordinate(GRASP)
                .ok_or_else(|| invalid("the grasp coordinate is missing"))?,
            centre: vec3(&handle.centre) - hand.reference_origin,
            normal: vec3(&handle.normal).normalize(),
            contact: grasp.finger_contact() - fingers.reference_origin,
            axis_point: vec3(&grasp.joint_centre) - hand.reference_origin,
            axis: vec3(&grasp.joint.axis).normalize(),
            radius: handle.radius,
            stiffness: handle.stiffness,
            damping: handle.damping,
            friction: handle.friction,
            wrap: handle.wrap,
        })
    }

    /// Depth, its rate per unit grasp speed, and the world contact point and
    /// squeeze direction.
    #[allow(clippy::type_complexity)]
    fn geometry(
        &self,
        state: &SkeletonState<'_>,
    ) -> Result<(f64, f64, Vector3<f64>, Vector3<f64>), ElementError> {
        let kinematics = state.kinematics;
        let contact = kinematics.point(self.fingers, &self.contact)?;
        let centre = kinematics.point(self.hand, &self.centre)?;
        let rotation = kinematics.rotation(self.hand)?;
        let normal = rotation * self.normal;
        let axis = rotation * self.axis;
        let axis_point = kinematics.point(self.hand, &self.axis_point)?;
        let depth = self.radius - (contact - centre).dot(&normal);
        let rate = -normal.dot(&axis.cross(&(contact - axis_point)));
        Ok((depth, rate, contact, normal))
    }

    /// Depth and squeeze in a state.
    pub fn state(&self, state: &SkeletonState<'_>) -> Result<HandleState, ElementError> {
        let (depth, rate, _, _) = self.geometry(state)?;
        Ok(HandleState {
            depth,
            normal_force: self.force(depth, rate, state),
        })
    }

    fn force(&self, depth: f64, rate: f64, state: &SkeletonState<'_>) -> f64 {
        if depth <= 0.0 {
            return 0.0;
        }
        let speed = self.grasp_speed(state) * rate;
        (self.stiffness * depth + self.damping * speed).max(0.0)
    }

    fn grasp_speed(&self, state: &SkeletonState<'_>) -> f64 {
        state
            .motion
            .and_then(|(qd, _)| qd.get(self.grasp).copied())
            .unwrap_or(0.0)
    }

    /// The elastic energy the handle's contact stores in a state, in
    /// joules (what [`ForceElement::apply`] reports).
    pub fn energy(&self, state: &SkeletonState<'_>) -> Result<f64, ElementError> {
        let depth = self.geometry(state)?.0.max(0.0);
        Ok(0.5 * self.stiffness * depth * depth)
    }

    /// How many times over the squeeze `normal_force` can hold a load whose
    /// part across the squeeze is `across` newtons, by friction at both
    /// contacts and the hand's wrap: `2 w μ N / across` (1 is the edge of
    /// slipping). With a load along the squeeze as well, see
    /// [`HandleContact::contact_margin`].
    pub fn slip_margin(&self, normal_force: f64, across: f64) -> f64 {
        2.0 * self.wrap * self.friction * normal_force / across
    }

    /// The slip margin of the weaker contact, the safety factor of R19b,
    /// when the load has a part `along` the squeeze as well: that contact's
    /// normal force is the squeeze less half of it,
    /// `2 w μ (N − |along| / 2) / across`.
    pub fn contact_margin(&self, normal_force: f64, across: f64, along: f64) -> f64 {
        2.0 * self.wrap * self.friction * (normal_force - along.abs() / 2.0) / across
    }

    /// The squeeze needed to hold a load `across` newtons by friction.
    pub fn needed_squeeze(&self, across: f64) -> f64 {
        across / (2.0 * self.wrap * self.friction)
    }

    /// The squeeze needed when the load has a part `along` the squeeze as
    /// well ([`planned_squeeze`]).
    pub fn needed_squeeze_with(&self, across: f64, along: f64) -> f64 {
        self.needed_squeeze(across) + along.abs() / 2.0
    }

    /// The grasp angle past the closure at which the contact squeezes with
    /// `normal_force` newtons, held still.
    pub fn closing_for(&self, normal_force: f64, lever: f64) -> f64 {
        normal_force / (self.stiffness * lever)
    }
}

impl ForceElement for HandleContact {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> ElementKind {
        ElementKind::Contact
    }

    /// The fingers must be pressed into the handle: the controller has to
    /// know that it pushes them open.
    fn counted_by_controller(&self) -> bool {
        true
    }

    fn apply(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError> {
        let (depth, rate, contact, normal) = self.geometry(state)?;
        let force = self.force(depth, rate, state);
        if force > 0.0 {
            let kinematics = state.kinematics;
            let push = normal * force;
            for (link, along) in [(self.fingers, push), (self.hand, -push)] {
                let applied = kinematics.force_on_link(link, &along, &contact)?;
                let total = forces.get_mut(link).ok_or(ElementError::UnknownLink {
                    element: self.name.clone(),
                    link,
                })?;
                *total += applied;
            }
        }
        let speed = self.grasp_speed(state) * rate;
        Ok(ElementLoad {
            energy: if depth > 0.0 {
                0.5 * self.stiffness * depth * depth
            } else {
                0.0
            },
            // The damping's power, while it does not have to be cut off to
            // keep the contact from pulling.
            dissipation: if force > 0.0 && self.stiffness * depth + self.damping * speed > 0.0 {
                self.damping * speed * speed
            } else {
                0.0
            },
        })
    }
}
