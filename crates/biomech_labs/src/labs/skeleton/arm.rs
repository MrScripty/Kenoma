//! The book's arm: the reference person's segments, how the atlas bones are
//! sized and posed to match them, and the five-coordinate chain from the
//! shoulder to the hand.
//!
//! World axes: x forward, y up, z to the body's right. With every coordinate
//! at zero the right arm hangs straight down from the shoulder, palm forward.

use biomech::anthropometry::{Arm, DE_LEVA_1996_MALE};
use biomech::multibody::{compound_joint, Joint, Kinematics, LinkSpec, Multibody};
use biomech::spatial::rotation_about;
use nalgebra::{DVector, Matrix3, Vector3};

use super::bones::Bones;
use super::draw::{capsule, model_error};
use crate::view::{Item, Role};
use crate::LabError;

/// Stature of the book's reference person, in metres.
pub(crate) const STATURE: f64 = 1.75;
/// Body mass of the book's reference person, in kilograms.
pub(crate) const BODY_MASS: f64 = 70.0;
/// Standard gravity, in m/s².
pub(crate) const GRAVITY: f64 = 9.81;

/// The reference person's arm: de Leva's proportions for men at 1.75 m and 70 kg.
pub(crate) fn reference_arm() -> Arm {
    DE_LEVA_1996_MALE.scaled(STATURE, BODY_MASS)
}

/// Orientation (columns are the frame's axes in the world) and origin of a frame.
pub(crate) type Frame = (Matrix3<f64>, Vector3<f64>);

/// How the atlas bones are sized to one person's segments.
pub(crate) struct ArmShape {
    pub(crate) arm: Arm,
    upper_scale: f64,
    forearm_scale: f64,
    /// Upper end of the forearm's turning axis, in the elbow frame, at this size.
    pub(crate) radial_head: Vector3<f64>,
    /// Lower end of that axis.
    pub(crate) ulnar_head: Vector3<f64>,
}

impl ArmShape {
    pub(crate) fn new(arm: Arm, bones: &Bones) -> Self {
        let forearm_scale = arm.forearm.length / bones.forearm_length;
        Self {
            arm,
            upper_scale: arm.upper_arm.length / bones.upper_arm_length,
            forearm_scale,
            radial_head: bones.radial_head * forearm_scale,
            ulnar_head: bones.ulnar_head * forearm_scale,
        }
    }

    /// Distance from the elbow to the centre of the palm, taken as the hand's
    /// centre of mass with the wrist straight.
    pub(crate) fn elbow_to_palm(&self) -> f64 {
        self.arm.forearm.length + self.arm.hand.com_from_proximal
    }

    /// Unit vector along the forearm's turning axis, in the elbow frame,
    /// pointing from the wrist end to the elbow end.
    pub(crate) fn turning_axis(&self) -> Vector3<f64> {
        (self.radial_head - self.ulnar_head).normalize()
    }
}

/// Where the three drawn bones are.
pub(crate) struct ArmPose {
    /// Shoulder frame, carrying the humerus.
    pub(crate) upper: Frame,
    /// Elbow frame, carrying the ulna.
    pub(crate) forearm: Frame,
    /// Elbow frame as carried by the radius: equal to `forearm` until the
    /// forearm turns.
    pub(crate) radius: Frame,
}

impl ArmPose {
    /// The whole arm turned as one rigid piece by `rotation` about the shoulder.
    pub(crate) fn rigid(
        shape: &ArmShape,
        rotation: &Matrix3<f64>,
        shoulder: &Vector3<f64>,
    ) -> Self {
        let elbow = shoulder + rotation * Vector3::new(0.0, -shape.arm.upper_arm.length, 0.0);
        Self {
            upper: (*rotation, *shoulder),
            forearm: (*rotation, elbow),
            radius: (*rotation, elbow),
        }
    }

    /// The arm in the vertical plane through the shoulder: the upper arm
    /// raised forward by `shoulder_angle` and the elbow bent by `elbow_angle`.
    pub(crate) fn planar(
        shape: &ArmShape,
        shoulder: &Vector3<f64>,
        shoulder_angle: f64,
        elbow_angle: f64,
    ) -> Self {
        let upper = rotation_about(&Vector3::z(), shoulder_angle);
        let forearm = rotation_about(&Vector3::z(), shoulder_angle + elbow_angle);
        let elbow = shoulder + upper * Vector3::new(0.0, -shape.arm.upper_arm.length, 0.0);
        Self {
            upper: (upper, *shoulder),
            forearm: (forearm, elbow),
            radius: (forearm, elbow),
        }
    }

    pub(crate) fn elbow(&self) -> Vector3<f64> {
        self.forearm.1
    }

    /// A point given in the elbow frame as carried by the radius and hand.
    pub(crate) fn on_hand(&self, local: &Vector3<f64>) -> Vector3<f64> {
        self.radius.1 + self.radius.0 * local
    }

    pub(crate) fn wrist(&self, shape: &ArmShape) -> Vector3<f64> {
        self.on_hand(&Vector3::new(0.0, -shape.arm.forearm.length, 0.0))
    }

    pub(crate) fn palm(&self, shape: &ArmShape) -> Vector3<f64> {
        self.on_hand(&Vector3::new(0.0, -shape.elbow_to_palm(), 0.0))
    }

    /// The three bones and a plain bar standing in for the hand, which the
    /// atlas files used here do not include.
    pub(crate) fn draw(&self, scene: &mut Vec<Item>, bones: &Bones, shape: &ArmShape, role: Role) {
        scene.push(
            bones
                .humerus
                .item(&self.upper.0, &self.upper.1, shape.upper_scale, role),
        );
        scene.push(
            bones
                .ulna
                .item(&self.forearm.0, &self.forearm.1, shape.forearm_scale, role),
        );
        scene.push(
            bones
                .radius
                .item(&self.radius.0, &self.radius.1, shape.forearm_scale, role),
        );
        let knuckle = self.on_hand(&Vector3::new(
            0.0,
            -(shape.arm.forearm.length + shape.arm.hand.length),
            0.0,
        ));
        let hand_role = if role == Role::Bone {
            Role::Guide
        } else {
            role
        };
        scene.push(capsule(&self.wrist(shape), &knuckle, 0.014, hand_role));
    }
}

/// Coordinates of [`ArmChain`], in order from the shoulder outward.
pub(crate) const RAISE_FORWARD: usize = 0;
pub(crate) const RAISE_SIDEWAYS: usize = 1;
pub(crate) const TWIST: usize = 2;
pub(crate) const ELBOW_BEND: usize = 3;
pub(crate) const FOREARM_TURN: usize = 4;
pub(crate) const COORDINATES: usize = 5;

/// The arm as a chain of ideal joints: a ball joint at the shoulder (three
/// hinges through one point), a hinge at the elbow and a pivot in the forearm.
pub(crate) struct ArmChain {
    pub(crate) shape: ArmShape,
    pub(crate) bones: Bones,
    /// Five links, one per coordinate, in the same order.
    model: Multibody,
}

impl ArmChain {
    pub(crate) fn new(arm: Arm) -> Result<Self, LabError> {
        let bones = Bones::load()?;
        let shape = ArmShape::new(arm, &bones);
        let upper = arm.upper_arm.mass_properties();
        let forearm = arm.forearm.mass_properties();
        let mut hand = arm.hand.mass_properties();
        // The hand rides on the radius, whose frame starts at the radial head.
        hand.com += Vector3::new(0.0, -arm.forearm.length, 0.0) - shape.radial_head;
        let mut links = compound_joint(
            0,
            &LinkSpec {
                name: "upper arm".into(),
                parent: None,
                joint: Joint::Fixed,
                rotation_in_parent: Matrix3::identity(),
                origin_in_parent: Vector3::zeros(),
                mass: upper.mass,
                com: upper.com,
                inertia_about_com: upper.inertia_about_com,
            },
            // Raise forward, raise sideways, twist inward.
            &[Vector3::z(), -Vector3::x(), Vector3::y()],
        );
        links.push(LinkSpec {
            name: "forearm".into(),
            parent: Some(2),
            joint: Joint::Revolute { axis: Vector3::z() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::new(0.0, -arm.upper_arm.length, 0.0),
            mass: forearm.mass,
            com: forearm.com,
            inertia_about_com: forearm.inertia_about_com,
        });
        links.push(LinkSpec {
            name: "radius and hand".into(),
            parent: Some(3),
            joint: Joint::Revolute {
                axis: shape.turning_axis(),
            },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: shape.radial_head,
            mass: hand.mass,
            com: hand.com,
            inertia_about_com: hand.inertia_about_com,
        });
        let model =
            Multibody::new(&links, Vector3::new(0.0, -GRAVITY, 0.0)).map_err(model_error)?;
        Ok(Self {
            shape,
            bones,
            model,
        })
    }

    pub(crate) fn kinematics(&self, q: &[f64; COORDINATES]) -> Result<Kinematics, LabError> {
        self.model
            .kinematics(&DVector::from_column_slice(q))
            .map_err(model_error)
    }

    pub(crate) fn pose(&self, kinematics: &Kinematics) -> Result<ArmPose, LabError> {
        let frame = |link: usize| -> Result<Frame, LabError> {
            Ok((
                *kinematics.rotation(link).map_err(model_error)?,
                *kinematics.origin(link).map_err(model_error)?,
            ))
        };
        let (radius_axes, radial_head) = frame(4)?;
        Ok(ArmPose {
            upper: frame(2)?,
            forearm: frame(3)?,
            radius: (
                radius_axes,
                radial_head - radius_axes * self.shape.radial_head,
            ),
        })
    }

    /// World direction of the axis of one coordinate's joint.
    pub(crate) fn axis(
        &self,
        kinematics: &Kinematics,
        coordinate: usize,
    ) -> Result<Vector3<f64>, LabError> {
        self.model
            .joint_axis(kinematics, coordinate)
            .map_err(model_error)?
            .ok_or_else(|| LabError::Model("this joint has no axis".into()))
    }

    /// A world point on the axis of one coordinate's joint.
    pub(crate) fn centre(
        &self,
        kinematics: &Kinematics,
        coordinate: usize,
    ) -> Result<Vector3<f64>, LabError> {
        kinematics.origin(coordinate).copied().map_err(model_error)
    }

    /// World angular velocity of the upper arm for the coordinate rates `rates`.
    pub(crate) fn upper_arm_turning(
        &self,
        q: &[f64; COORDINATES],
        rates: &[f64; COORDINATES],
    ) -> Result<Vector3<f64>, LabError> {
        self.model
            .velocities(
                &DVector::from_column_slice(q),
                &DVector::from_column_slice(rates),
            )
            .and_then(|velocities| velocities.angular(2))
            .map_err(model_error)
    }
}
