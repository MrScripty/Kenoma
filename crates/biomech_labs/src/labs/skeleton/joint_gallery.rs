//! The arm's three ideal joints, one at a time: a hinge, a pivot and a ball
//! and socket, each with the motions it leaves free.

use nalgebra::Vector3;

use super::arm::{
    reference_arm, ArmChain, COORDINATES, ELBOW_BEND, FOREARM_TURN, RAISE_FORWARD, RAISE_SIDEWAYS,
    TWIST,
};
use super::draw::{arrow, label, line, readout, settle, sphere};
use super::pose_view::{coordinate_arc, rulers, sweep, NAMES};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Role, Source};
use crate::{Lab, LabError};

const JOINTS: [&str; 3] = [
    "Hinge: the elbow",
    "Pivot: the forearm",
    "Ball and socket: the shoulder",
];
const KINDS: [&str; 3] = ["hinge", "pivot", "ball and socket"];

pub(crate) struct JointGalleryLab {
    panel: Panel,
    chain: ArmChain,
    time: f64,
}

impl JointGalleryLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice("joint", "Joint", &JOINTS, 0)
            .range("first", "First angle", "°", (0.0, 150.0, 5.0), 60.0, true)
            .range(
                "second",
                "Second angle (ball and socket only)",
                "°",
                (0.0, 120.0, 5.0),
                0.0,
                true,
            )
            .range(
                "third",
                "Third angle (ball and socket only)",
                "°",
                (-90.0, 90.0, 5.0),
                0.0,
                true,
            );
        Ok(Self {
            panel,
            chain: ArmChain::new(reference_arm())?,
            time: 0.0,
        })
    }

    fn joint(&self) -> usize {
        self.panel.get("joint") as usize
    }

    /// The coordinates the chosen joint leaves free.
    fn active(&self) -> &'static [usize] {
        match self.joint() {
            0 => &[ELBOW_BEND],
            1 => &[FOREARM_TURN],
            _ => &[RAISE_FORWARD, RAISE_SIDEWAYS, TWIST],
        }
    }

    /// The chain's coordinates as set by the sliders. Joints that are not on
    /// show are held still: the elbow at a right angle when it is not the
    /// joint being moved, so that turning and twisting can be seen.
    fn set_coordinates(&self) -> [f64; COORDINATES] {
        let angle = |name: &str| self.panel.get(name).to_radians();
        let mut q = [0.0; COORDINATES];
        match self.joint() {
            0 => q[ELBOW_BEND] = angle("first"),
            1 => {
                q[ELBOW_BEND] = std::f64::consts::FRAC_PI_2;
                q[FOREARM_TURN] = angle("first");
            }
            _ => {
                q[RAISE_FORWARD] = angle("first");
                q[RAISE_SIDEWAYS] = angle("second");
                q[TWIST] = angle("third");
                q[ELBOW_BEND] = std::f64::consts::FRAC_PI_2;
            }
        }
        q
    }

    fn coordinates(&self) -> [f64; COORDINATES] {
        let mut q = self.set_coordinates();
        if let Some((coordinate, offset)) = sweep(self.time, self.active(), &q) {
            q[coordinate] += offset;
        }
        q
    }
}

impl Lab for JointGalleryLab {
    fn describe(&self) -> Description {
        Description {
            name: "joint-gallery".into(),
            title: "Three ideal joints of the arm".into(),
            summary: "Each joint is ideal: the hinge and the pivot allow one turn about one \
                      fixed line, and the ball and socket allows three turns about one fixed \
                      point. Real joints slide and shift a little as they turn; Part 5 replaces \
                      these with bone surfaces, cartilage and ligaments. Playing the lab swings \
                      each free angle in turn. Bone shapes are from the BodyParts3D atlas; the \
                      hand is drawn as a bar."
                .into(),
            controls: self.panel.controls(),
            plots: Vec::new(),
            sources: vec![
                Source {
                    id: "wu-isb-upper-limb-2005".into(),
                    used_for: "Treating the shoulder as a ball joint and the elbow and forearm \
                               joints as hinges, and the directions of their axes."
                        .into(),
                },
                Source {
                    id: "deleva1996".into(),
                    used_for: "Segment lengths of the arm.".into(),
                },
                Source {
                    id: "bodyparts3d-2009".into(),
                    used_for: "Shapes of the humerus, radius and ulna.".into(),
                },
            ],
            camera: Camera {
                target: [0.14, -0.3, 0.05],
                extent: [1.2, 1.2],
                azimuth: 32.0,
                elevation: 12.0,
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
        let active = self.active();
        let freedoms = active.len();
        let mut scene = Vec::new();
        rulers(&mut scene);
        scene.push(label(
            &Vector3::new(0.2, 0.3, 0.0),
            format!(
                "{}: {freedoms} degree{} of freedom",
                KINDS.get(self.joint()).copied().unwrap_or("joint"),
                if freedoms == 1 { "" } else { "s" }
            ),
        ));
        let mut palm = Vector3::repeat(f64::NAN);
        let mut centre = Vector3::repeat(f64::NAN);
        if let (Ok(kinematics), Some(&joint_coordinate)) =
            (self.chain.kinematics(&q), active.first())
        {
            if let Ok(pose) = self.chain.pose(&kinematics) {
                pose.draw(&mut scene, &self.chain.bones, &self.chain.shape, Role::Bone);
                palm = pose.palm(&self.chain.shape);
                let thumb = pose.radius.0 * Vector3::z();
                scene.push(sphere(&palm, 0.02, Role::Load));
                scene.push(label(
                    &(palm + Vector3::new(0.03, -0.075, 0.0)),
                    format!("hand ({:.2}, {:.2}, {:.2}) m", palm.x, palm.y, palm.z),
                ));
                scene.push(arrow(
                    &palm,
                    &(palm + thumb * 0.1),
                    Role::Guide,
                    "thumb side".into(),
                ));
            }
            centre = self
                .chain
                .centre(&kinematics, joint_coordinate)
                .unwrap_or(centre);
            scene.push(sphere(&centre, 0.017, Role::Accent));
            // Each free angle: the line it turns about, named with its value,
            // and an arc around that line.
            for (order, &coordinate) in active.iter().enumerate() {
                let value = q.get(coordinate).copied().unwrap_or(0.0).to_degrees();
                if let Ok(axis) = self.chain.axis(&kinematics, coordinate) {
                    // The twist axis runs along the upper arm, so its name
                    // goes on the end that sticks out past the shoulder.
                    let reach = 0.24 + 0.05 * order as f64;
                    scene.push(line(
                        &[centre - axis * reach, centre + axis * reach],
                        Role::Accent,
                    ));
                    // Side-to-side axes are named at their far end, clear of the ruler.
                    let end = if axis.z > 0.9 { -1.0 } else { 1.0 };
                    scene.push(label(
                        &(centre + axis * (end * (reach + 0.05))),
                        format!(
                            "{} {value:.0}°",
                            NAMES.get(coordinate).copied().unwrap_or("")
                        ),
                    ));
                }
                let radius = 0.1 + 0.035 * order as f64;
                if let Ok(Some(item)) =
                    coordinate_arc(&self.chain, &kinematics, &q, coordinate, radius, false)
                {
                    scene.push(item);
                }
            }
        }
        Frame {
            time: self.time,
            readouts: vec![
                readout("Degrees of freedom of this joint", freedoms as f64, ""),
                readout("Hand forward of the shoulder", settle(palm.x), "m"),
                readout("Hand above the shoulder", settle(palm.y), "m"),
                readout("Hand to the right of the shoulder", settle(palm.z), "m"),
                readout(
                    "Distance from the joint to the hand",
                    (palm - centre).norm(),
                    "m",
                ),
            ],
            scene,
            plots: Vec::new(),
            notice: String::new(),
        }
    }
}
