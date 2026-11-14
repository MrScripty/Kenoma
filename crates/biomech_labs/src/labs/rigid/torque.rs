//! A force on a pivoted rod: its lever arm, and its torque about the pivot.

use biomech::spatial::{force_at_point, rotation_about};
use nalgebra::Vector3;

use super::{
    label, moment, plot_spec, point, readout, right_angle_mark, series, sweep, table, torque_arrow,
    Curve, Ruler, ROD_LENGTH,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

/// Direction at which the sweep ends, in degrees.
const LAST_DIRECTION: f64 = 360.0;
/// How fast the force swings round while the lab plays, in degrees per second.
const SWEEP_RATE: f64 = 30.0;
/// Display length of the force arrow, in metres per newton.
const FORCE_SCALE: f64 = 0.05;
/// Display length of the torque arrow along its axis, in metres per newton metre.
const TORQUE_SCALE: f64 = 0.25;
/// Half-length of the drawn line of action, in metres.
const LINE_OF_ACTION_REACH: f64 = 0.6;

/// The rod lies on a table, the plane y = 0, along +x from the pivot at the
/// origin. Seen from above, counter-clockwise is a positive turn about +y.
pub(crate) struct TorqueLab {
    panel: Panel,
    time: f64,
    /// Direction of the force in degrees, counter-clockwise seen from above,
    /// measured from the rod's direction (pivot to free end).
    direction: f64,
}

/// Where the push acts and what it is.
struct Push {
    point: Vector3<f64>,
    /// Unit vector along the force.
    direction: Vector3<f64>,
    force: Vector3<f64>,
}

impl Push {
    /// Torque of the push about the pivot, the cross product `r × F`.
    fn torque(&self) -> Vector3<f64> {
        moment(&force_at_point(&self.force, &self.point))
    }

    /// Perpendicular distance from the pivot to the push's line of action.
    fn lever_arm(&self) -> f64 {
        moment(&force_at_point(&self.direction, &self.point)).norm()
    }
}

impl TorqueLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "distance",
                "Distance from the pivot to the push",
                "m",
                (0.05, ROD_LENGTH, 0.05),
                0.30,
                true,
            )
            .range(
                "direction",
                "Direction of the force at the start, measured from the rod",
                "°",
                (0.0, LAST_DIRECTION, 5.0),
                30.0,
                true,
            )
            .range(
                "force",
                "Size of the force",
                "N",
                (0.0, 6.0, 0.5),
                4.0,
                true,
            );
        Self {
            direction: panel.get("direction"),
            panel,
            time: 0.0,
        }
    }

    fn push(&self, degrees: f64) -> Push {
        let direction = rotation_about(&Vector3::y(), degrees.to_radians()) * Vector3::x();
        Push {
            point: Vector3::new(self.panel.get("distance"), 0.0, 0.0),
            direction,
            force: direction * self.panel.get("force"),
        }
    }

    /// Torque about the pivot for every force direction: from the cross
    /// product, and from the lever-arm formula.
    fn direction_curves(&self) -> (Curve, Curve) {
        let (distance, force) = (self.panel.get("distance"), self.panel.get("force"));
        (0..=72)
            .map(|step| {
                let degrees = 5.0 * f64::from(step);
                (
                    [degrees, self.push(degrees).torque().y],
                    [degrees, distance * degrees.to_radians().sin() * force],
                )
            })
            .unzip()
    }

    fn scene(&self, push: &Push, torque: f64, lever_arm: f64) -> Vec<Item> {
        let force = self.panel.get("force");
        // How far along the force the push lies from the foot of the lever arm.
        let along = push.point.dot(&push.direction);
        // The rod carries its own scale: ticks across it, numbers in front of it.
        let mut scene = Ruler {
            from: Vector3::zeros(),
            to: Vector3::new(0.4, 0.0, 0.0),
            ticks: 8,
            major: 2,
            values: (0.0, 0.4),
            unit: "m",
            across: Vector3::z(),
            number_offset: Vector3::new(0.0, 0.0, 0.05),
            number_at_start: false,
        }
        .items();
        scene.extend(table((0.23, 0.0), (0.45, 0.34)));
        scene.extend([
            Item::Line {
                points: vec![
                    point(&(push.point - push.direction * LINE_OF_ACTION_REACH)),
                    point(&(push.point + push.direction * LINE_OF_ACTION_REACH)),
                ],
                role: Role::Guide,
            },
            // Named on the side away from the arrow, beyond the foot of the lever arm.
            label(
                point(&(push.point - push.direction * (along.max(0.0) + 0.2))),
                "line of action",
            ),
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: [ROD_LENGTH, 0.0, 0.0],
                radius: 0.005,
                role: Role::Bone,
            },
            label([0.16, 0.0, -0.04], "rod"),
            Item::Sphere {
                center: [0.0, 0.0, 0.0],
                radius: 0.013,
                role: Role::Guide,
            },
            label([-0.06, 0.0, -0.03], "pivot"),
            Item::Arc {
                center: point(&push.point),
                start: [1.0, 0.0, 0.0],
                axis: [0.0, 1.0, 0.0],
                angle: self.direction.to_radians(),
                radius: 0.07,
                label: format!("{:.0}°", self.direction),
            },
        ]);
        if force > 0.0 {
            scene.push(Item::Arrow {
                from: point(&push.point),
                to: point(&(push.point + push.force * FORCE_SCALE)),
                role: Role::Force,
                label: format!("force {force:.1} N"),
            });
        }
        if lever_arm > 1e-6 {
            // The foot of the perpendicular from the pivot to the line of action.
            let foot = push.point - push.direction * along;
            // The side of the lever arm that faces away from the push.
            let clear = -push.direction * along.signum();
            // Drawn just above the rod, so that it shows when it lies along the rod.
            let above = Vector3::new(0.0, 0.008, 0.0);
            scene.push(Item::Capsule {
                from: point(&above),
                to: point(&(foot + above)),
                radius: 0.003,
                role: Role::Accent,
            });
            scene.push(right_angle_mark(
                &foot,
                &(-foot / lever_arm),
                &(-clear),
                0.016,
            ));
            scene.push(label(
                point(&(foot * 0.5 + clear * 0.1)),
                format!("lever arm {lever_arm:.3} m"),
            ));
        }
        scene.extend(torque_arrow(
            &Vector3::zeros(),
            &Vector3::y(),
            torque,
            TORQUE_SCALE,
        ));
        scene
    }
}

impl Lab for TorqueLab {
    fn describe(&self) -> Description {
        Description {
            name: "torque".into(),
            title: "The lever arm and torque of a force".into(),
            summary: "A rod 0.35 m long lies on a table, seen from above and in front. It can \
                      turn about a pivot at one end and is held still while a force pushes on \
                      it. The purple arrow standing on the pivot is the torque, drawn along the \
                      axis the force would turn the rod about. While the lab plays, the force \
                      swings slowly round. What the rod does once it is let go is left to the \
                      third laboratory of this chapter."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "direction",
                "Torque against the direction of the force",
                "direction of the force, measured from the rod (°)",
                "torque (N·m)",
            )],
            sources: vec![Source {
                id: "dourmashkin-rotational-dynamics".into(),
                used_for: "Torque about a point as the cross product r × F, its direction by \
                           the right-hand rule, and the moment (lever) arm."
                    .into(),
            }],
            camera: Camera {
                target: [0.22, 0.03, 0.0],
                extent: [0.86, 0.6],
                azimuth: 0.0,
                elevation: 50.0,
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
        self.direction = self.panel.get("direction");
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let (direction, elapsed) = sweep(self.direction, LAST_DIRECTION, SWEEP_RATE, seconds);
        self.direction = direction;
        self.time += elapsed;
        Ok(())
    }

    fn frame(&self) -> Frame {
        let push = self.push(self.direction);
        let torque = push.torque().y;
        let lever_arm = push.lever_arm();
        let (model, formula) = self.direction_curves();
        let notice = if self.direction >= LAST_DIRECTION {
            "The force has swung all the way round. Press Reset to return to the starting \
             direction."
        } else {
            ""
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Direction of the force", self.direction, "°"),
                readout("Lever arm", lever_arm, "m"),
                readout("Torque about the pivot", torque, "N·m"),
            ],
            scene: self.scene(&push, torque, lever_arm),
            plots: vec![PlotData {
                name: "direction".into(),
                series: vec![
                    series("r × F from the model", model, SeriesKind::Model),
                    series(
                        "distance × sin(direction) × force",
                        formula,
                        SeriesKind::Exact,
                    ),
                ],
                cursor: Some([self.direction, torque]),
            }],
            notice: notice.into(),
        }
    }
}
