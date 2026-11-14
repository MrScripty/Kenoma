//! Three angles at the shoulder, and the pose where two of their axes line up.

use biomech::rotation::Quaternion;
use nalgebra::{Matrix3, Vector3};

use super::arm::{
    reference_arm, ArmChain, COORDINATES, ELBOW_BEND, RAISE_FORWARD, RAISE_SIDEWAYS, TWIST,
};
use super::draw::{arc, arrow, label, line, plot_spec, readout, series, settle, sphere};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

/// Rate at which playing the lab drives angles 1 and 3, in radians per second.
const RATE: f64 = 30.0 * std::f64::consts::PI / 180.0;
const LAST_TIME: f64 = 6.0;
/// Below this, the three axes are treated as lying in one plane.
const LOCK_TOLERANCE: f64 = 1e-9;

pub(crate) struct GimbalLockLab {
    panel: Panel,
    chain: ArmChain,
    time: f64,
}

impl GimbalLockLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "first",
                "Angle 1: raise forward",
                "°",
                (-90.0, 150.0, 5.0),
                0.0,
                true,
            )
            .range(
                "second",
                "Angle 2: raise sideways",
                "°",
                (0.0, 90.0, 5.0),
                60.0,
                true,
            )
            .range(
                "third",
                "Angle 3: twist inward",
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

    /// The chain's coordinates now: the three shoulder angles, with the
    /// elbow held at a right angle so that twisting the upper arm shows.
    fn coordinates(&self) -> [f64; COORDINATES] {
        let mut q = [0.0; COORDINATES];
        q[RAISE_FORWARD] = self.panel.get("first").to_radians() + RATE * self.time;
        q[RAISE_SIDEWAYS] = self.panel.get("second").to_radians();
        q[TWIST] = self.panel.get("third").to_radians() + RATE * self.time;
        q[ELBOW_BEND] = std::f64::consts::FRAC_PI_2;
        q
    }

    /// Coordinate rates while the lab is played.
    fn rates() -> [f64; COORDINATES] {
        let mut rates = [0.0; COORDINATES];
        rates[RAISE_FORWARD] = RATE;
        rates[TWIST] = RATE;
        rates
    }
}

impl Lab for GimbalLockLab {
    fn describe(&self) -> Description {
        Description {
            name: "gimbal-lock".into(),
            title: "Three angles and their bad spot".into(),
            summary: "The upper arm's orientation is set by three angles, each a turn about its \
                      own axis: forward about a fixed side-to-side axis, sideways about an axis \
                      carried by the first turn, and a twist about the arm's own length. Playing \
                      the lab increases angles 1 and 3 together. The elbow is held at a right \
                      angle, and nothing has mass. Bone shapes are from the BodyParts3D atlas; \
                      the hand is drawn as a bar."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "independence",
                "How independent the three axes are",
                "angle 2 (°)",
                "volume spanned by the axes",
            )],
            sources: vec![
                Source {
                    id: "diebel-attitude-2006".into(),
                    used_for: "Gimbal lock of three-angle sequences, and unit quaternions as \
                               the lock-free alternative."
                        .into(),
                },
                Source {
                    id: "wu-isb-upper-limb-2005".into(),
                    used_for: "Describing the upper arm relative to the trunk by three angles."
                        .into(),
                },
                Source {
                    id: "bodyparts3d-2009".into(),
                    used_for: "Shapes of the humerus, radius and ulna.".into(),
                },
            ],
            camera: Camera {
                target: [0.08, -0.12, 0.06],
                extent: [1.0, 0.86],
                azimuth: 40.0,
                elevation: 20.0,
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
        if self.time < LAST_TIME {
            self.time = (self.time + seconds.max(0.0)).min(LAST_TIME);
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let q = self.coordinates();
        let shoulder = Vector3::zeros();
        let mut scene = Vec::new();
        let mut axes = [Vector3::zeros(); 3];
        let mut orientation = Matrix3::identity();
        if let Ok(kinematics) = self.chain.kinematics(&q) {
            if let Ok(pose) = self.chain.pose(&kinematics) {
                orientation = pose.upper.0;
                pose.draw(&mut scene, &self.chain.bones, &self.chain.shape, Role::Bone);
            }
            for (index, axis) in axes.iter_mut().enumerate() {
                *axis = self
                    .chain
                    .axis(&kinematics, index)
                    .unwrap_or_else(|_| Vector3::zeros());
            }
        }
        let [first, second, third] = axes;
        let volume = Matrix3::from_columns(&axes).determinant().abs();
        let turning = self
            .chain
            .upper_arm_turning(&q, &Self::rates())
            .unwrap_or_else(|_| Vector3::zeros());
        let quaternion = Quaternion::from_matrix(&orientation);

        scene.push(sphere(&shoulder, 0.016, Role::Accent));
        // Each axis is a line through the shoulder; the labelled ends are the
        // ones that swing together as angle 2 approaches a right angle.
        let ends = [
            (-first, 0.48, "axis 1"),
            (second, 0.33, "axis 2"),
            (third, 0.3, "axis 3"),
        ];
        for (direction, reach, name) in ends {
            scene.push(line(&[direction * -0.33, direction * reach], Role::Accent));
            scene.push(label(&(direction * (reach + 0.035)), name.into()));
        }
        let between = (-first).dot(&third).clamp(-1.0, 1.0).acos();
        let normal = (-first).cross(&third);
        if normal.norm() > 1e-9 {
            scene.push(arc(
                &shoulder,
                &-first,
                &normal,
                between,
                0.17,
                format!("{:.0}°", between.to_degrees()),
            ));
        }
        if turning.norm() > 1e-6 {
            scene.push(arrow(
                &shoulder,
                &(turning * (0.3 / RATE)),
                Role::Velocity,
                format!("turning at {:.2} rad/s", turning.norm()),
            ));
        }

        let curve = (0..=18)
            .map(|i| {
                let degrees = f64::from(i) * 5.0;
                [degrees, degrees.to_radians().cos()]
            })
            .collect();
        let notice = if self.time >= LAST_TIME {
            "The run ends at 6 s. Press Reset to run it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Angle 1", q[RAISE_FORWARD].to_degrees(), "°"),
                readout("Angle 2", q[RAISE_SIDEWAYS].to_degrees(), "°"),
                readout("Angle 3", q[TWIST].to_degrees(), "°"),
                readout(
                    "Angle between axis 1 and axis 3",
                    settle(between.to_degrees()),
                    "°",
                ),
                readout("Volume spanned by the three axes", settle(volume), ""),
                readout(
                    "Independent directions of turning",
                    if volume > LOCK_TOLERANCE { 3.0 } else { 2.0 },
                    "",
                ),
                readout(
                    "Turning rate when angles 1 and 3 rise together",
                    settle(turning.norm().to_degrees()),
                    "°/s",
                ),
                readout("Quaternion w", settle(quaternion.w), ""),
                readout("Quaternion x", settle(quaternion.x), ""),
                readout("Quaternion y", settle(quaternion.y), ""),
                readout("Quaternion z", settle(quaternion.z), ""),
            ],
            scene,
            plots: vec![PlotData {
                name: "independence".into(),
                series: vec![series("cosine of angle 2", curve, SeriesKind::Exact)],
                cursor: Some([q[RAISE_SIDEWAYS].to_degrees(), volume]),
            }],
            notice,
        }
    }
}
