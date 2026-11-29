//! The arrow square to a lever and a pull, whose length measures turning leverage.

use biomech::spatial::rotation_about;
use nalgebra::Vector3;

use super::{
    angle_between, arrow, beside, beyond, label, line, number, point, readout, sphere,
    turning_axis, world_axes, LabelRoom,
};
use crate::labs::Panel;
use crate::view::{
    Camera, Description, Frame, Item, PlotData, PlotSpec, Role, Series, SeriesKind, Source,
};
use crate::{Lab, LabError};

/// How fast Play turns the pull, in radians per second.
const TURN_RATE: f64 = std::f64::consts::FRAC_PI_6;
/// Seconds for one full turn at [`TURN_RATE`].
const FULL_TURN_SECONDS: f64 = 12.0;
/// How far each axis reaches from the origin, in metres.
const REACH: f64 = 0.5;
/// Drawn length of a force arrow, in metres per newton.
const FORCE_SCALE: f64 = 0.01;
/// Drawn length of the cross-product arrow, in metres per newton-metre.
const CROSS_SCALE: f64 = 0.06;
/// Room kept around the label of an arrow or a point.
const ROOM: LabelRoom = LabelRoom {
    gap: 0.06,
    half_width: 0.1,
};
/// Angle between plotted samples, in radians.
const PLOT_STEP: f64 = std::f64::consts::PI / 60.0;

pub(crate) struct CrossProductLab {
    panel: Panel,
    time: f64,
}

impl CrossProductLab {
    pub(crate) fn new() -> Self {
        let lever = (-0.3, 0.3, 0.05);
        let pull = (-20.0, 20.0, 2.0);
        let panel = Panel::new()
            .range("rx", "r: x component", "m", lever, 0.3, true)
            .range("ry", "r: y component", "m", lever, 0.0, true)
            .range("rz", "r: z component", "m", lever, 0.0, true)
            .range("fx", "F: x component", "N", pull, 0.0, true)
            .range("fy", "F: y component", "N", pull, -20.0, true)
            .range("fz", "F: z component", "N", pull, 0.0, true);
        Self { panel, time: 0.0 }
    }

    /// The lever and the pull as the controls give them.
    fn arrows(&self) -> (Vector3<f64>, Vector3<f64>) {
        let get = |name| self.panel.get(name);
        (
            Vector3::new(get("rx"), get("ry"), get("rz")),
            Vector3::new(get("fx"), get("fy"), get("fz")),
        )
    }

    /// The pull after it has been turned by `turned` radians away from the
    /// lever, in the plane the two arrows share.
    fn pull_after(&self, turned: f64) -> Vector3<f64> {
        let (lever, start) = self.arrows();
        rotation_about(&turning_axis(&lever, &start), turned) * start
    }
}

impl Lab for CrossProductLab {
    fn describe(&self) -> Description {
        Description {
            name: "cross-product".into(),
            title: "The turning leverage of a pull".into(),
            summary: "Arrow r runs along the forearm from the elbow to the hand, and a pull F \
                      acts at the hand. Their cross product r × F is square to both, and its \
                      length is the area of the parallelogram they span. Press Play and the \
                      pull turns steadily through a full circle. Forces are drawn at 1 cm per \
                      newton and r × F at 6 cm per newton-metre. Nothing moves in response to \
                      the pull; that is the subject of the torque chapter."
                .into(),
            controls: self.panel.controls(),
            plots: vec![PlotSpec {
                name: "leverage".into(),
                title: "Length of r × F as the pull turns".into(),
                x_label: "angle from r round to F (°)".into(),
                y_label: "r × F, signed (N·m)".into(),
            }],
            sources: vec![
                Source {
                    id: "hartman-apex-calculus".into(),
                    used_for: "The cross product by components, the right-hand rule, and its \
                               length as the area of a parallelogram (section 10.4)."
                        .into(),
                },
                Source {
                    id: "long-keller-active-calculus-multi".into(),
                    used_for: "The right-hand rule with the fingers curled from the first arrow \
                               toward the second (section 9.5)."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.05, -0.03, 0.0],
                extent: [1.15, 1.1],
                azimuth: -40.0,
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
        self.time = (self.time + seconds.max(0.0)).min(FULL_TURN_SECONDS);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let (lever, start) = self.arrows();
        let turned = TURN_RATE * self.time;
        let pull = self.pull_after(turned);
        let cross = lever.cross(&pull);
        let angle = angle_between(&lever, &pull);
        let origin = Vector3::zeros();
        let drawn_pull = pull * FORCE_SCALE;
        let far = lever + drawn_pull;

        let mut scene = world_axes(REACH, 0.1, "m");
        scene.extend([
            Item::Mesh {
                vertices: vec![
                    point(&origin),
                    point(&lever),
                    point(&far),
                    point(&drawn_pull),
                ],
                triangles: vec![[0, 1, 2], [0, 2, 3]],
                role: Role::Reference,
            },
            line(&[origin, drawn_pull, far], Role::Guide),
            arrow(&origin, &lever, Role::Bone, ""),
            arrow(&lever, &far, Role::Force, ""),
            label(
                &beyond(&lever, &far, ROOM),
                format!("pull F: {} N", number(pull.norm())),
            ),
            arrow(&origin, &(cross * CROSS_SCALE), Role::Accent, ""),
            label(
                &beyond(&origin, &(cross * CROSS_SCALE), ROOM),
                format!("r × F: {} N·m", number(cross.norm())),
            ),
            sphere(&origin, 0.014, Role::Bone),
            sphere(&lever, 0.014, Role::Bone),
            label(
                &beside(&origin, &lever, &far, ROOM),
                format!("r, elbow to hand: {} m", number(lever.norm())),
            ),
        ]);
        if angle > 1e-6 && lever.norm() > 1e-9 && pull.norm() > 1e-9 {
            let axis = turning_axis(&lever, &pull);
            scene.push(Item::Arc {
                center: [0.0; 3],
                start: point(&lever),
                axis: point(&axis),
                angle,
                radius: 0.09,
                label: format!("{}°", number(angle.to_degrees())),
            });
        }

        // Signed length: positive while r × F points the way it did at the start.
        let start_axis = turning_axis(&lever, &start);
        let start_angle = angle_between(&lever, &start);
        let exact = (0..=120)
            .map(|i| {
                let theta = start_angle + PLOT_STEP * f64::from(i);
                [
                    theta.to_degrees(),
                    lever.norm() * start.norm() * theta.sin(),
                ]
            })
            .collect();
        let swept = (0..)
            .map(|i| PLOT_STEP * f64::from(i))
            .take_while(|&sample| sample < turned)
            .chain([turned])
            .map(|sample| {
                [
                    (start_angle + sample).to_degrees(),
                    lever.cross(&self.pull_after(sample)).dot(&start_axis),
                ]
            })
            .collect();
        let notice = if self.time >= FULL_TURN_SECONDS {
            "The pull has made a full turn. Press Reset to turn it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("r × F: x component", cross.x, "N·m"),
                readout("r × F: y component", cross.y, "N·m"),
                readout("r × F: z component", cross.z, "N·m"),
                readout("Length of r × F", cross.norm(), "N·m"),
                readout("Length of r", lever.norm(), "m"),
                readout("Length of F", pull.norm(), "N"),
                readout("Angle between r and F", angle.to_degrees(), "°"),
            ],
            scene,
            plots: vec![PlotData {
                name: "leverage".into(),
                series: vec![
                    Series {
                        label: "length of r × length of F × sine of the angle".into(),
                        points: exact,
                        kind: SeriesKind::Exact,
                        source: None,
                    },
                    Series {
                        label: "from components".into(),
                        points: swept,
                        kind: SeriesKind::Model,
                        source: None,
                    },
                ],
                cursor: Some([(start_angle + turned).to_degrees(), cross.dot(&start_axis)]),
            }],
            notice,
        }
    }
}
