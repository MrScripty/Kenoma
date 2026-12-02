//! The humerus's posture against the scapula, as cadaver studies of the
//! glenohumeral capsule state it (`nourissat2024`, `moore2010`,
//! `southgate2009`): **abduction** is the angle of the humerus's long axis
//! (head centre to elbow centre) from the glenoid's long axis pointing
//! down, in the plane of that axis and the glenoid's normal (about the
//! plane of the scapula); **rotation** is the angle of the elbow's flexion
//! axis (a stand-in for the epicondylar axis) from the glenoid's normal
//! about the humerus's long axis, internal positive. Both are carried by
//! the moving girdle.
//!
//! Shoulder round 2 wrote this reading in the builder; capsule round C1
//! moved it here so that the tests read the same postures the builder
//! fits the capsule in.

use nalgebra::{DVector, Vector3};

use crate::definition::{ArmDefinition, GlenoidFrameDefinition};
use crate::{Arm, ArmError, Body};

/// The glenoid's frame and the elbow's axis, in the atlas pose.
#[derive(Clone, Debug, PartialEq)]
pub struct ScapularPosture {
    centre: Vector3<f64>,
    superior: Vector3<f64>,
    normal: Vector3<f64>,
    head: Vector3<f64>,
    elbow: Vector3<f64>,
    axis: Vector3<f64>,
}

fn girdle_error(message: String) -> ArmError {
    ArmError::Girdle(message)
}

impl ScapularPosture {
    /// The reading for the glenoid `glenoid` of an arm defined by
    /// `definition` (its ulna's joint gives the elbow's centre and axis).
    pub fn new(
        glenoid: &GlenoidFrameDefinition,
        definition: &ArmDefinition,
    ) -> Result<Self, ArmError> {
        let ulna = definition
            .bodies
            .iter()
            .find(|b| b.name == "ulna")
            .ok_or_else(|| girdle_error("no ulna".into()))?;
        let joint = ulna
            .joints
            .first()
            .ok_or_else(|| girdle_error("the ulna has no joint".into()))?;
        let mut axis = Vector3::from(joint.axis).normalize();
        // Pointing to the lateral epicondyle (world z is to the right).
        if axis.z < 0.0 {
            axis = -axis;
        }
        Ok(Self {
            centre: Vector3::from(glenoid.centre),
            superior: Vector3::from(glenoid.superior),
            normal: Vector3::from(glenoid.normal),
            head: Vector3::from(glenoid.head),
            elbow: Vector3::from(ulna.joint_centre),
            axis,
        })
    }

    /// The reading for the committed girdle of `arm`.
    pub fn of(arm: &Arm) -> Result<Self, ArmError> {
        let glenoid = arm
            .definition
            .girdle
            .as_ref()
            .and_then(|g| g.glenoid.as_ref())
            .ok_or_else(|| girdle_error("the definition has no glenoid frame".into()))?;
        Self::new(glenoid, &arm.definition)
    }

    /// Abduction and rotation (radians, internal positive) in pose `q`.
    pub fn angles(&self, arm: &Arm, q: &DVector<f64>) -> Result<(f64, f64), ArmError> {
        let kinematics = arm.model.skeleton().kinematics(q)?;
        let body = |name: &str| -> Result<&Body, ArmError> {
            arm.body(name)
                .ok_or_else(|| girdle_error(format!("no body `{name}`")))
        };
        let (scapula, humerus) = (body("scapula")?, body("humerus")?);
        let carry = |b: &Body, p: &Vector3<f64>| arm.carried(b, p, &kinematics);
        let c = carry(scapula, &self.centre)?;
        let superior = (carry(scapula, &(self.centre + self.superior))? - c).normalize();
        let normal = (carry(scapula, &(self.centre + self.normal))? - c).normalize();
        let head = carry(humerus, &self.head)?;
        let elbow = carry(humerus, &self.elbow)?;
        let long = (elbow - head).normalize();
        let axis = (carry(humerus, &(self.elbow + self.axis))? - elbow).normalize();
        // Signed, in the plane of the glenoid's long axis and its normal (the
        // abduction plane against the scapula), so that nought is reachable.
        let abduction = long.dot(&normal).atan2(long.dot(&(-superior)));
        let flat = |v: Vector3<f64>| (v - long * long.dot(&v)).normalize();
        // The glenoid's normal points from the glenoid to the head, that is
        // laterally, as the epicondylar axis does in neutral rotation.
        let (n, e) = (flat(normal), flat(axis));
        // External rotation turns the lateral epicondyle backwards: about
        // the long axis pointing down, internal is positive by the right hand
        // when the axis is reversed.
        let rotation = (-long).dot(&n.cross(&e)).atan2(n.dot(&e));
        Ok((abduction, rotation))
    }

    /// The model's pose (flexion 0) at abduction and rotation against the
    /// scapula, found by fixed-point steps.
    pub fn pose(&self, arm: &Arm, abduction: f64, rotation: f64) -> Result<DVector<f64>, ArmError> {
        let index = |name: &str| {
            arm.coordinate(name)
                .ok_or_else(|| girdle_error(format!("no coordinate `{name}`")))
        };
        let (a, r) = (index("shoulder_abduction")?, index("shoulder_rotation")?);
        let mut q = DVector::zeros(arm.coordinates.len());
        q[a] = abduction / 0.7;
        q[r] = rotation;
        // Which way the scapular rotation turns with the model's.
        let (_, r0) = self.angles(arm, &q)?;
        let mut probe = q.clone();
        probe[r] += 0.1;
        let (_, r1) = self.angles(arm, &probe)?;
        let sense = if r1 > r0 { 1.0 } else { -1.0 };
        for _ in 0..60 {
            let (found_a, found_r) = self.angles(arm, &q)?;
            q[a] += (abduction - found_a) / 0.7;
            q[r] += sense * (rotation - found_r);
        }
        let (found_a, found_r) = self.angles(arm, &q)?;
        if (found_a - abduction).abs() > 1e-3 || (found_r - rotation).abs() > 1e-3 {
            return Err(girdle_error(format!(
                "no pose has {:.1}° of abduction and {:.1}° of rotation against the scapula",
                abduction.to_degrees(),
                rotation.to_degrees()
            )));
        }
        Ok(q)
    }
}
