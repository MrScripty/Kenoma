//! Two turns of a straight arm about the shoulder, applied in either order.

use biomech::rotation::Quaternion;
use nalgebra::Vector3;

use super::arm::{reference_arm, ArmPose, ArmShape};
use super::bones::Bones;
use super::draw::{label, line, readout, ruler, settle, sphere};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Role, Source};
use crate::{Lab, LabError};

/// Seconds each turn takes when the lab is played.
const TURN_SECONDS: f64 = 1.0;

pub(crate) struct RotationOrderLab {
    panel: Panel,
    bones: Bones,
    shape: ArmShape,
    time: f64,
}

/// Turn A raises the arm forward: a turn about the side-to-side axis.
fn axis_a() -> Vector3<f64> {
    Vector3::z()
}

/// Turn B raises the arm out to the side: a turn about the front-to-back axis.
fn axis_b() -> Vector3<f64> {
    -Vector3::x()
}

impl RotationOrderLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "forward",
                "Turn A: raise forward by",
                "°",
                (-90.0, 180.0, 5.0),
                90.0,
                true,
            )
            .range(
                "sideways",
                "Turn B: raise sideways by",
                "°",
                (-90.0, 180.0, 5.0),
                90.0,
                true,
            );
        let bones = Bones::load()?;
        let shape = ArmShape::new(reference_arm(), &bones);
        Ok(Self {
            panel,
            bones,
            shape,
            time: 0.0,
        })
    }

    fn angles(&self) -> (f64, f64) {
        (
            self.panel.get("forward").to_radians(),
            self.panel.get("sideways").to_radians(),
        )
    }

    /// How much of each sequence has been applied, from 0 to 2. Before the
    /// lab is played it shows the finished result.
    fn progress(&self) -> f64 {
        if self.time <= 0.0 {
            2.0
        } else {
            (self.time / TURN_SECONDS).min(2.0)
        }
    }

    /// The two orientations after `progress` of the two-turn sequences:
    /// A then B, and B then A.
    fn orientations(&self, progress: f64) -> (Quaternion, Quaternion) {
        let (a, b) = self.angles();
        let (first, second) = (progress.clamp(0.0, 1.0), (progress - 1.0).clamp(0.0, 1.0));
        let turn_a = |part: f64| Quaternion::from_axis_angle(&axis_a(), a * part);
        let turn_b = |part: f64| Quaternion::from_axis_angle(&axis_b(), b * part);
        (
            turn_a(first).then(&turn_b(second)),
            turn_b(first).then(&turn_a(second)),
        )
    }

    fn hanging_palm(&self) -> Vector3<f64> {
        Vector3::new(
            0.0,
            -(self.shape.arm.upper_arm.length + self.shape.elbow_to_palm()),
            0.0,
        )
    }
}

impl Lab for RotationOrderLab {
    fn describe(&self) -> Description {
        Description {
            name: "rotation-order".into(),
            title: "Two turns in either order".into(),
            summary: "A straight, rigid arm turns about its shoulder twice: once about the \
                      side-to-side axis (A) and once about the front-to-back axis (B), both \
                      fixed in the room. The solid arm does A then B; the pale arm does B then \
                      A. Each curve is the path its hand took. The elbow is locked straight \
                      and nothing has mass. Bone shapes are from the BodyParts3D atlas; the \
                      hand is drawn as a bar."
                .into(),
            controls: self.panel.controls(),
            plots: Vec::new(),
            sources: vec![
                Source {
                    id: "wu-isb-upper-limb-2005".into(),
                    used_for: "Raising the arm forward then sideways differs from sideways \
                               then forward."
                        .into(),
                },
                Source {
                    id: "diebel-attitude-2006".into(),
                    used_for: "Unit quaternions and their product, used to combine the turns."
                        .into(),
                },
                Source {
                    id: "bodyparts3d-2009".into(),
                    used_for: "Shapes of the humerus, radius and ulna.".into(),
                },
            ],
            camera: Camera {
                target: [0.14, -0.17, 0.14],
                extent: [1.42, 1.0],
                azimuth: 52.0,
                elevation: 24.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.time < 2.0 * TURN_SECONDS {
            self.time = (self.time + seconds.max(0.0)).min(2.0 * TURN_SECONDS);
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let (a, b) = self.angles();
        let progress = self.progress();
        let shoulder = Vector3::zeros();
        let hanging = self.hanging_palm();
        let (now_ab, now_ba) = self.orientations(progress);
        let (final_ab, final_ba) = self.orientations(2.0);
        let (hand_ab, hand_ba) = (final_ab.rotate(&hanging), final_ba.rotate(&hanging));

        let mut scene = Vec::new();
        // The hanging arm's length, on a ruler beside where it started.
        ruler(
            &mut scene,
            &Vector3::new(-0.22, 0.0, -0.22),
            &Vector3::new(-0.22, -0.6, -0.22),
            6,
            2,
            (0.0, 0.6),
            "m",
            &Vector3::new(-1.0, 0.0, -1.0).normalize(),
        );
        scene.push(sphere(&shoulder, 0.016, Role::Accent));
        scene.push(label(&Vector3::new(0.0, 0.13, 0.0), "shoulder".into()));
        // Each axis is drawn right through the shoulder and named at its free end.
        scene.push(line(&[axis_a() * -0.42, axis_a() * 0.7], Role::Accent));
        scene.push(label(&(axis_a() * -0.5), "axis A (side to side)".into()));
        scene.push(line(&[axis_b() * 0.42, axis_b() * -0.7], Role::Accent));
        scene.push(label(&(axis_b() * 0.5), "axis B (front to back)".into()));

        let sequences = [
            (now_ba, false, "B then A", ("B", b), ("A", a)),
            (now_ab, true, "A then B", ("A", a), ("B", b)),
        ];
        for (orientation, solid, name, first_turn, second_turn) in sequences {
            let role = if solid { Role::Bone } else { Role::Reference };
            let pose = ArmPose::rigid(&self.shape, &orientation.to_matrix(), &shoulder);
            pose.draw(&mut scene, &self.bones, &self.shape, role);
            let palm_at = |part: f64| {
                let (ab, ba) = self.orientations(part);
                if solid { ab } else { ba }.rotate(&hanging)
            };
            // The hand's path, one leg per turn, each named with its angle.
            let legs = [
                (0.0, progress.min(1.0), first_turn),
                (1.0, progress, second_turn),
            ];
            for (from, to, (turn, angle)) in legs {
                if to <= from {
                    continue;
                }
                let path: Vec<Vector3<f64>> = (0..=30)
                    .map(|i| palm_at(from + (to - from) * f64::from(i) / 30.0))
                    .collect();
                scene.push(line(&path, if solid { Role::Accent } else { Role::Guide }));
                let done = angle * (to - from);
                let middle = palm_at(0.5 * (from + to));
                let moved = (palm_at(to) - palm_at(from)).norm();
                // A turn about the arm's own length moves the hand nowhere.
                let (at, note) = if moved > 0.02 {
                    (middle * 1.09, "")
                } else {
                    (
                        middle + Vector3::new(0.0, -0.075, 0.0),
                        ", twisting in place",
                    )
                };
                scene.push(label(
                    &at,
                    format!("{turn} {:.0}°{note}", done.to_degrees()),
                ));
            }
            let palm = orientation.rotate(&hanging);
            scene.push(sphere(
                &palm,
                0.022,
                if solid { Role::Load } else { Role::Reference },
            ));
            scene.push(label(&(palm + Vector3::new(0.0, 0.075, 0.0)), name.into()));
        }

        let notice = if self.time >= 2.0 * TURN_SECONDS {
            "Both turns are complete. Press Reset to watch them again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout(
                    "A then B: hand forward of the shoulder",
                    settle(hand_ab.x),
                    "m",
                ),
                readout("A then B: hand above the shoulder", settle(hand_ab.y), "m"),
                readout("A then B: hand to the right", settle(hand_ab.z), "m"),
                readout(
                    "B then A: hand forward of the shoulder",
                    settle(hand_ba.x),
                    "m",
                ),
                readout("B then A: hand above the shoulder", settle(hand_ba.y), "m"),
                readout("B then A: hand to the right", settle(hand_ba.z), "m"),
                readout(
                    "Distance between the two hands",
                    (hand_ab - hand_ba).norm(),
                    "m",
                ),
                readout(
                    "Angle between the two final poses",
                    final_ab.angle_to(&final_ba).to_degrees(),
                    "°",
                ),
                readout(
                    "A then B equals one turn of",
                    final_ab.axis_angle().1.to_degrees(),
                    "°",
                ),
                readout(
                    "B then A equals one turn of",
                    final_ba.axis_angle().1.to_degrees(),
                    "°",
                ),
            ],
            scene,
            plots: Vec::new(),
            notice,
        }
    }
}
