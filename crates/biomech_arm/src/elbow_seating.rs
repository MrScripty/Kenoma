//! Seating the forearm bones on the humerus (issue I16).
//!
//! The atlas was drawn by illustrators: in its pose the trochlear notch of
//! the ulna is tilted on the trochlea and the radial head stands several
//! millimetres off the capitellum (`models/arm/elbow-report.md`). A seated
//! elbow definition (`models/arm/elbow-seated.json`, written by the
//! `arm_builder` tool) carries a [`SeatingDefinition`]: the rigid move that
//! seats the ulna, the further slide of the radius along the forearm that
//! seats its head, and the forearm's rotation axis in the seated pose. Its
//! joint surfaces and ligament attachments are given in that seated pose.
//!
//! [`seat_forearm`] applies the moves to an arm definition before the real
//! elbow is put in: every position fixed to the ulna, the radius or the
//! hand (centres of mass, inertia, joint centres and axes below the elbow,
//! muscle points, wrapping surfaces and landmarks) is moved with its bone.
//! The elbow's own joint centre stays where it is on the humerus, so the
//! flexion axis is unchanged. The bones' meshes are names only and are not
//! moved: a picture of the seated arm shows the atlas pose of the forearm.

use nalgebra::{Matrix3, Vector3};
use serde::{Deserialize, Serialize};

use crate::definition::{ArmDefinition, Surface};

/// The elbow seated on the atlas humerus, as written to
/// `models/arm/elbow-seated.json` by the `arm_builder` tool.
pub const ATLAS_SEATED_ELBOW_JSON: &str = include_str!("../../../models/arm/elbow-seated.json");

/// A rigid move of points in the world frame of the reference pose:
/// `x ↦ rotation · x + translation`, in metres.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RigidMove {
    /// Rows of the rotation matrix.
    pub rotation: [[f64; 3]; 3],
    pub translation: [f64; 3],
}

impl RigidMove {
    fn matrix(&self) -> Matrix3<f64> {
        let r = &self.rotation;
        Matrix3::new(
            r[0][0], r[0][1], r[0][2], r[1][0], r[1][1], r[1][2], r[2][0], r[2][1], r[2][2],
        )
    }

    /// Where the move carries the point `p`.
    pub fn point(&self, p: &Vector3<f64>) -> Vector3<f64> {
        self.matrix() * p + Vector3::from(self.translation)
    }

    /// Where the move turns the direction `d`.
    pub fn direction(&self, d: &Vector3<f64>) -> Vector3<f64> {
        self.matrix() * d
    }
}

/// How the forearm bones of the atlas are moved to sit on the humerus.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SeatingDefinition {
    /// The move of the ulna, and with it of the radius and the hand, from
    /// the atlas pose to the seated pose.
    pub ulna: RigidMove,
    /// The further slide of the radius, and with it of the hand, along the
    /// forearm after the ulna is seated, in metres (world axes).
    pub radius_slide: [f64; 3],
    /// The forearm's rotation axis in the seated pose: the radius turns on
    /// the ulna about the line through this point (the radius's joint
    /// centre) along this unit direction, which points towards the elbow.
    pub forearm_point: [f64; 3],
    pub forearm_axis: [f64; 3],
    /// The radial neck's own axis in the seated pose (a point on it and a
    /// unit direction towards the elbow), fixed to the radius; for reports
    /// and tests (joint round 3), not used by the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radial_neck: Option<[[f64; 3]; 2]>,
    /// The humerus's diaphysis as `bottlang2000` read it (joint round J27):
    /// a point on the line through the centres of its shaft's sections and
    /// the unit direction pointing distally. For reports and tests, not used
    /// by the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub humeral_diaphysis: Option<[[f64; 3]; 2]>,
    /// The ulna's diaphysis in the seated pose, read the same way, its
    /// direction pointing distally (joint round J27). For reports and
    /// tests, not used by the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ulnar_diaphysis: Option<[[f64; 3]; 2]>,
}

/// Errors in applying a seating.
#[derive(Debug, thiserror::Error)]
pub enum SeatingError {
    #[error("the arm has no body `{0}` to seat")]
    UnknownBody(String),
    #[error("the seating's forearm axis must be a unit vector, but its length is {0}")]
    AxisNotUnit(f64),
}

/// Applies `seating` to `arm`: the body `ulna` and every body below it are
/// moved by the ulna's move, and the body `radius` and every body below it
/// also by the radius's slide; `radius`'s turn on the ulna is put on the
/// seated forearm axis. The ulna's own joint centre and joints (the elbow's,
/// fixed to the humerus) are left as they are.
pub fn seat_forearm(
    mut arm: ArmDefinition,
    seating: &SeatingDefinition,
    ulna: &str,
    radius: &str,
) -> Result<ArmDefinition, SeatingError> {
    let axis = Vector3::from(seating.forearm_axis);
    if (axis.norm() - 1.0).abs() > 1e-9 {
        return Err(SeatingError::AxisNotUnit(axis.norm()));
    }
    // Bodies carried by the ulna, and those carried by the radius.
    let below = |root: &str, arm: &ArmDefinition| -> Result<Vec<String>, SeatingError> {
        if !arm.bodies.iter().any(|body| body.name == root) {
            return Err(SeatingError::UnknownBody(root.into()));
        }
        let mut found = vec![root.to_string()];
        // Parents are defined before their children.
        for body in &arm.bodies {
            if let Some(parent) = &body.parent {
                if found.contains(parent) && !found.contains(&body.name) {
                    found.push(body.name.clone());
                }
            }
        }
        Ok(found)
    };
    let forearm = below(ulna, &arm)?;
    let on_radius = below(radius, &arm)?;
    let slide = Vector3::from(seating.radius_slide);
    let moved = |body: &str, p: &[f64; 3]| -> [f64; 3] {
        let p = Vector3::from(*p);
        let mut q = if forearm.iter().any(|name| name == body) {
            seating.ulna.point(&p)
        } else {
            p
        };
        if on_radius.iter().any(|name| name == body) {
            q += slide;
        }
        q.into()
    };
    let turned = |body: &str, d: &[f64; 3]| -> [f64; 3] {
        let d = Vector3::from(*d);
        if forearm.iter().any(|name| name == body) {
            seating.ulna.direction(&d).into()
        } else {
            d.into()
        }
    };
    let rotation = seating.ulna.matrix();
    for body in &mut arm.bodies {
        if !forearm.contains(&body.name) {
            continue;
        }
        let name = body.name.clone();
        body.centre_of_mass = moved(&name, &body.centre_of_mass);
        let inertia = Matrix3::from_fn(|i, j| body.inertia[i][j]);
        let inertia = rotation * inertia * rotation.transpose();
        body.inertia = [0, 1, 2].map(|i| [0, 1, 2].map(|j| inertia[(i, j)]));
        if name == ulna {
            continue;
        }
        body.joint_centre = moved(&name, &body.joint_centre);
        for joint in &mut body.joints {
            joint.axis = turned(&name, &joint.axis);
        }
        if name == radius {
            body.joint_centre = seating.forearm_point;
            if let Some(joint) = body.joints.first_mut() {
                joint.axis = seating.forearm_axis;
            }
        }
    }
    for muscle in &mut arm.muscles {
        for point in &mut muscle.points {
            point.at = moved(&point.body, &point.at);
        }
        for wrap in &mut muscle.wraps {
            let body = wrap.body.clone();
            match &mut wrap.surface {
                Surface::Sphere { centre, .. } => *centre = moved(&body, centre),
                Surface::Cylinder { point, axis, .. } => {
                    *point = moved(&body, point);
                    *axis = turned(&body, axis);
                }
                Surface::EllipticCylinder {
                    point, axis, major, ..
                } => {
                    *point = moved(&body, point);
                    *axis = turned(&body, axis);
                    *major = turned(&body, major);
                }
                Surface::HeadAndNeck { centre, axis, .. } => {
                    *centre = moved(&body, centre);
                    *axis = turned(&body, axis);
                }
            }
        }
    }
    for mark in &mut arm.landmarks {
        mark.at = moved(&mark.body, &mark.at);
    }
    Ok(arm)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ATLAS_ARM_JSON;
    use biomech::spatial::rotation_about;

    fn rigid(angle: f64, shift: [f64; 3]) -> RigidMove {
        let r = rotation_about(&Vector3::new(0.3, -0.2, 1.0).normalize(), angle);
        RigidMove {
            rotation: [0, 1, 2].map(|i| [0, 1, 2].map(|j| r[(i, j)])),
            translation: shift,
        }
    }

    #[test]
    fn the_forearm_moves_with_its_bones_and_the_rest_stays(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
        let seating = SeatingDefinition {
            ulna: rigid(0.1, [0.002, -0.001, 0.0005]),
            radius_slide: [0.0, 0.004, 0.0],
            forearm_point: [0.07, 1.03, 0.23],
            forearm_axis: [0.0, 1.0, 0.0],
            radial_neck: None,
            humeral_diaphysis: None,
            ulnar_diaphysis: None,
        };
        let seated = seat_forearm(arm.clone(), &seating, "ulna", "radius")?;
        let mark = |arm: &ArmDefinition, name: &str| -> Result<Vector3<f64>, String> {
            arm.landmarks
                .iter()
                .find(|mark| mark.name == name)
                .map(|mark| Vector3::from(mark.at))
                .ok_or(format!("no {name}"))
        };
        // On the humerus: unchanged. On the ulna: moved rigidly. On the hand:
        // moved rigidly and slid with the radius.
        assert_eq!(
            mark(&arm, "shoulder_centre")?,
            mark(&seated, "shoulder_centre")?
        );
        let ulnar = seating.ulna.point(&mark(&arm, "ulnar_styloid")?);
        assert!((ulnar - mark(&seated, "ulnar_styloid")?).norm() < 1e-15);
        let wrist =
            seating.ulna.point(&mark(&arm, "wrist_centre")?) + Vector3::new(0.0, 0.004, 0.0);
        assert!((wrist - mark(&seated, "wrist_centre")?).norm() < 1e-15);
        // The elbow's joint centre stays on the humerus; the radius takes the
        // seated forearm axis.
        let body = |arm: &ArmDefinition, name: &str| {
            arm.bodies.iter().find(|body| body.name == name).cloned()
        };
        let (ulna, seated_ulna) = (body(&arm, "ulna"), body(&seated, "ulna"));
        assert_eq!(
            ulna.map(|b| b.joint_centre),
            seated_ulna.map(|b| b.joint_centre)
        );
        let radius = body(&seated, "radius").ok_or("no radius")?;
        assert_eq!(radius.joint_centre, seating.forearm_point);
        assert_eq!(radius.joints[0].axis, seating.forearm_axis);
        Ok(())
    }
}
