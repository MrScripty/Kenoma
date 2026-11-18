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
//! close into it. The friction at the two contacts can carry the object's
//! load only while the squeeze, the normal force, is at least the load
//! across the squeeze over twice the friction coefficient
//! ([`HandleContact::slip_margin`]): the finger flexors must hold the
//! fingers closed on the handle, which is what loads them.

use nalgebra::{Matrix3, Rotation3, Unit, Vector3, Vector6};
use serde::{Deserialize, Serialize};

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use biomech::model::Tendon;

use crate::definition::{
    ArmDefinition, BodyDefinition, JointDefinition, MuscleDefinition, PointDefinition, Provenance,
    Surface, WrapDefinition,
};
use crate::{Arm, ArmError};

/// The name of the fingers' body and of the grasp's coordinate.
pub const FINGERS: &str = "fingers";
pub const GRASP: &str = "grasp";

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

    /// A point of the fingers turned by `angle` about the grasp's axis.
    fn turned(&self, point: &Vector3<f64>, angle: f64) -> Vector3<f64> {
        let centre = vec3(&self.joint_centre);
        let axis = Unit::new_normalize(vec3(&self.joint.axis));
        centre + Rotation3::from_axis_angle(&axis, angle) * (point - centre)
    }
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
        let before = Arm::assemble(self.clone(), Tendon::Rigid)?;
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
            source: "derived; see the grasp's provenance".into(),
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
            let after = Arm::assemble(arm.clone(), Tendon::Rigid)?;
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
        let after = Arm::assemble(arm.clone(), Tendon::Rigid)?;
        let mut q_after = after.reference_pose();
        for tendon in &grasp.tendons {
            let change = path_length(&after, &tendon.muscle, &q_after)?
                - path_length(&before, &tendon.muscle, &q_before)?;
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
    /// kilograms in the handle: half carried at the palm's contact and half
    /// at the fingers', the two places the friction holds it.
    pub fn grasping(self, mass: f64) -> Result<Self, ArmError> {
        let grasp = self
            .grasp
            .clone()
            .ok_or_else(|| invalid("the definition has no grasp"))?;
        let arm = if self.bodies.iter().any(|body| body.name == FINGERS) {
            self
        } else {
            self.with_grasp()?
        };
        arm.carrying_at("hand", &grasp.palm_contact(), mass / 2.0)?
            .carrying_at(FINGERS, &grasp.finger_contact(), mass / 2.0)
    }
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

    /// How many times over the squeeze `normal_force` can hold a load whose
    /// part across the squeeze is `across` newtons, by friction at both
    /// contacts: `2 μ N / across` (1 is the edge of slipping).
    pub fn slip_margin(&self, normal_force: f64, across: f64) -> f64 {
        2.0 * self.friction * normal_force / across
    }

    /// The squeeze needed to hold a load `across` newtons by friction.
    pub fn needed_squeeze(&self, across: f64) -> f64 {
        across / (2.0 * self.friction)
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
