//! Forward kinematics: five joint angles in, the position of the hand out.

use nalgebra::Vector3;

use super::arm::{
    reference_arm, ArmChain, COORDINATES, ELBOW_BEND, FOREARM_TURN, RAISE_FORWARD, RAISE_SIDEWAYS,
    TWIST,
};
use super::draw::{arrow, label, line, readout, settle, sphere};
use super::pose_view::{coordinate_arc, full_swing, rulers, sweep, NAMES};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Role, Source};
use crate::{Lab, LabError};

/// Control name of each coordinate, in chain order.
const CONTROLS: [&str; COORDINATES] = ["forward", "sideways", "twist", "elbow", "turn"];
const ALL: [usize; COORDINATES] = [
    RAISE_FORWARD,
    RAISE_SIDEWAYS,
    TWIST,
    ELBOW_BEND,
    FOREARM_TURN,
];
/// How far the two chain arrows are drawn from the bones they measure.
const ARROW_OFFSET: f64 = 0.055;

pub(crate) struct ArmPoseLab {
    panel: Panel,
    chain: ArmChain,
    time: f64,
}

/// A unit vector across `along`, in the vertical plane of the arm when the
/// arm is in that plane.
fn across(along: &Vector3<f64>) -> Vector3<f64> {
    let side = Vector3::z().cross(along);
    if side.norm() > 1e-6 {
        side.normalize()
    } else {
        Vector3::y()
    }
}

impl ArmPoseLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "forward",
                "Shoulder: raise forward",
                "°",
                (-30.0, 150.0, 5.0),
                30.0,
                true,
            )
            .range(
                "sideways",
                "Shoulder: raise sideways",
                "°",
                (0.0, 120.0, 5.0),
                0.0,
                true,
            )
            .range(
                "twist",
                "Shoulder: twist inward",
                "°",
                (-60.0, 60.0, 5.0),
                0.0,
                true,
            )
            .range("elbow", "Elbow: bend", "°", (0.0, 150.0, 5.0), 60.0, true)
            .range(
                "turn",
                "Forearm: turn the palm",
                "°",
                (0.0, 150.0, 5.0),
                0.0,
                true,
            );
        Ok(Self {
            panel,
            chain: ArmChain::new(reference_arm())?,
            time: 0.0,
        })
    }

    fn set_coordinates(&self) -> [f64; COORDINATES] {
        CONTROLS.map(|name| self.panel.get(name).to_radians())
    }

    fn coordinates(&self) -> [f64; COORDINATES] {
        let mut q = self.set_coordinates();
        if let Some((coordinate, offset)) = sweep(self.time, &ALL, &q) {
            q[coordinate] += offset;
        }
        q
    }

    fn palm(&self, q: &[f64; COORDINATES]) -> Result<Vector3<f64>, LabError> {
        let kinematics = self.chain.kinematics(q)?;
        Ok(self.chain.pose(&kinematics)?.palm(&self.chain.shape))
    }
}

impl Lab for ArmPoseLab {
    fn describe(&self) -> Description {
        Description {
            name: "arm-pose".into(),
            title: "From joint angles to the hand".into(),
            summary: "The arm of a 1.75 m person as a chain of ideal joints: three angles at the \
                      shoulder, one at the elbow and one in the forearm. The five angles fix \
                      where the hand is. The two arrows are the steps of the calculation: \
                      shoulder to elbow, then elbow to palm. The wrist is held straight, the \
                      shoulder blade does not move, and nothing has mass. Playing the lab swings \
                      each angle in turn and traces the path of the hand. Bone shapes are from \
                      the BodyParts3D atlas; the hand is drawn as a bar."
                .into(),
            controls: self.panel.controls(),
            plots: Vec::new(),
            sources: vec![
                Source {
                    id: "deleva1996".into(),
                    used_for: "Segment lengths of the arm.".into(),
                },
                Source {
                    id: "wu-isb-upper-limb-2005".into(),
                    used_for: "The joint axes and the order of the three shoulder angles.".into(),
                },
                Source {
                    id: "bodyparts3d-2009".into(),
                    used_for: "Shapes of the humerus, radius and ulna.".into(),
                },
            ],
            camera: Camera {
                target: [0.14, -0.3, 0.05],
                extent: [1.2, 1.2],
                azimuth: 0.0,
                elevation: 0.0,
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
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let q = self.coordinates();
        let shoulder = Vector3::zeros();
        let mut scene = Vec::new();
        rulers(&mut scene);
        let mut elbow = Vector3::repeat(f64::NAN);
        let mut palm = Vector3::repeat(f64::NAN);
        if let Ok(kinematics) = self.chain.kinematics(&q) {
            if let Ok(pose) = self.chain.pose(&kinematics) {
                pose.draw(&mut scene, &self.chain.bones, &self.chain.shape, Role::Bone);
                elbow = pose.elbow();
                palm = pose.palm(&self.chain.shape);
                scene.push(sphere(&pose.wrist(&self.chain.shape), 0.011, Role::Accent));
            }
            for coordinate in ALL {
                let radius = match coordinate {
                    RAISE_FORWARD => 0.12,
                    RAISE_SIDEWAYS => 0.17,
                    ELBOW_BEND => 0.1,
                    _ => 0.07,
                };
                if let Ok(Some(item)) =
                    coordinate_arc(&self.chain, &kinematics, &q, coordinate, radius, true)
                {
                    scene.push(item);
                }
            }
        }
        // The chain as two arrows added tip to tail, drawn beside the bones.
        let steps = [
            (shoulder, elbow, 3.4, "upper arm"),
            (elbow, palm, 2.3, "elbow to palm"),
        ];
        for (from, to, label_reach, name) in steps {
            let aside = across(&(to - from)) * ARROW_OFFSET;
            scene.push(arrow(
                &(from + aside),
                &(to + aside),
                Role::Accent,
                String::new(),
            ));
            scene.push(label(
                &((from + to) * 0.5 + aside * label_reach),
                format!("{name} {:.3} m", (to - from).norm()),
            ));
        }
        scene.push(sphere(&shoulder, 0.014, Role::Accent));
        scene.push(label(
            &Vector3::new(0.0, 0.07, 0.0),
            "shoulder (0, 0, 0)".into(),
        ));
        scene.push(sphere(&elbow, 0.012, Role::Accent));
        scene.push(sphere(&palm, 0.02, Role::Load));
        scene.push(label(
            &(palm + Vector3::new(0.06, -0.13, 0.0)),
            format!("hand ({:.3}, {:.3}, {:.3}) m", palm.x, palm.y, palm.z),
        ));
        // While playing, trace where the moving angle carries the hand.
        let set = self.set_coordinates();
        if let Some((coordinate, _)) = sweep(self.time, &ALL, &set) {
            let reach = full_swing(coordinate, &set);
            let path = (0..=20)
                .filter_map(|i| {
                    let mut swept = set;
                    swept[coordinate] += reach * f64::from(i) / 20.0;
                    self.palm(&swept).ok()
                })
                .collect::<Vec<_>>();
            scene.push(line(&path, Role::Velocity));
            scene.push(label(
                &Vector3::new(0.25, 0.3, 0.0),
                format!(
                    "now moving: {}",
                    NAMES.get(coordinate).copied().unwrap_or("")
                ),
            ));
        }
        Frame {
            time: self.time,
            readouts: vec![
                readout("Elbow forward of the shoulder", settle(elbow.x), "m"),
                readout("Elbow above the shoulder", settle(elbow.y), "m"),
                readout("Elbow to the right of the shoulder", settle(elbow.z), "m"),
                readout("Hand forward of the shoulder", settle(palm.x), "m"),
                readout("Hand above the shoulder", settle(palm.y), "m"),
                readout("Hand to the right of the shoulder", settle(palm.z), "m"),
                readout("Straight-line distance, shoulder to hand", palm.norm(), "m"),
            ],
            scene,
            plots: Vec::new(),
            notice: String::new(),
        }
    }
}
