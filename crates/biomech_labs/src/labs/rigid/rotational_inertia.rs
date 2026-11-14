//! A steady torque on a rod with a movable weight: rotational inertia sets the angular acceleration.

use std::f64::consts::TAU;

use biomech::integrate::rk4_step;
use biomech::multibody::{Joint, LinkSpec, Multibody};
use nalgebra::{DVector, Matrix3, Vector3};

use super::{
    failed_frame, label, model_error, plot_spec, point, readout, scalar, series, table,
    torque_arrow, Ruler, ROD_LENGTH, WEIGHT_MASS,
};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

const LAST_TIME: f64 = 10.0;
/// The run ends once the rod has turned this far, in radians (two full turns).
const LAST_ANGLE: f64 = 2.0 * TAU;
/// Longest piece of time advanced in one integration step, in seconds.
const SUBSTEP: f64 = 1.0 / 240.0;
/// Display length of the velocity arrow, in metres per (metre per second).
const VELOCITY_SCALE: f64 = 0.08;
/// Display length of the torque arrow along its axis, in metres per newton metre.
const TORQUE_SCALE: f64 = 0.25;

pub(crate) struct RotationalInertiaLab {
    panel: Panel,
    model: Multibody,
    time: f64,
    /// Angle turned, in radians.
    angle: f64,
    /// Angular velocity, in radians per second.
    speed: f64,
    speed_trace: Trace,
    angle_trace: Trace,
}

/// A uniform rod turning on a table about one end, with a point mass fixed along it.
///
/// The table is the plane y = 0 and carries the weight of everything on it,
/// so the model has no gravity. The rod (link 0) lies along +x at zero angle
/// and turns about the y axis through the origin; the coordinate is its
/// angle, positive counter-clockwise seen from above. The point mass (link 1)
/// sits `distance` metres from the pivot. A rod mass of zero gives a light rod.
fn rod_with_weight(rod_mass: f64, weight_mass: f64, distance: f64) -> Result<Multibody, LabError> {
    // A thin uniform rod along x has rotational inertia m L²/12 about the two
    // axes through its centre that cross it, and none about its own axis.
    let across = rod_mass * ROD_LENGTH * ROD_LENGTH / 12.0;
    let rod = LinkSpec {
        name: "rod".into(),
        parent: None,
        joint: Joint::Revolute { axis: Vector3::y() },
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass: rod_mass,
        com: Vector3::new(0.5 * ROD_LENGTH, 0.0, 0.0),
        inertia_about_com: Matrix3::from_diagonal(&Vector3::new(0.0, across, across)),
    };
    let weight = LinkSpec {
        name: "weight".into(),
        parent: Some(0),
        joint: Joint::Fixed,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::new(distance, 0.0, 0.0),
        mass: weight_mass,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::zeros(),
    };
    Multibody::new(&[rod, weight], Vector3::zeros()).map_err(model_error)
}

impl RotationalInertiaLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "torque",
                "Torque at the pivot",
                "N·m",
                (0.1, 1.5, 0.1),
                0.6,
                true,
            )
            .range(
                "distance",
                "Distance of the weight from the pivot",
                "m",
                (0.1, ROD_LENGTH, 0.025),
                ROD_LENGTH,
                true,
            )
            .range(
                "mass",
                "Mass of the weight",
                "kg",
                (1.0, 5.0, 0.5),
                WEIGHT_MASS,
                true,
            )
            .range("rod", "Mass of the rod", "kg", (0.0, 3.0, 0.1), 0.0, true);
        let mut lab = Self {
            model: Self::build(&panel)?,
            panel,
            time: 0.0,
            angle: 0.0,
            speed: 0.0,
            speed_trace: Trace::new(600),
            angle_trace: Trace::new(600),
        };
        lab.reset();
        Ok(lab)
    }

    fn build(panel: &Panel) -> Result<Multibody, LabError> {
        rod_with_weight(panel.get("rod"), panel.get("mass"), panel.get("distance"))
    }

    /// Rotational inertia of the rod and weight about the pivot, in kg·m².
    fn inertia(&self) -> Result<f64, LabError> {
        let mass_matrix = self
            .model
            .mass_matrix(&scalar(self.angle))
            .map_err(model_error)?;
        Ok(mass_matrix[(0, 0)])
    }

    fn acceleration(&self, angle: f64, speed: f64) -> Result<f64, LabError> {
        let qdd = self
            .model
            .forward_dynamics(
                &scalar(angle),
                &scalar(speed),
                &scalar(self.panel.get("torque")),
                &[],
            )
            .map_err(model_error)?;
        Ok(qdd[0])
    }

    fn finished(&self) -> bool {
        self.time >= LAST_TIME || self.angle.abs() >= LAST_ANGLE
    }

    fn record(&mut self) {
        self.speed_trace.push(self.time, self.speed);
        self.angle_trace.push(self.time, self.angle);
    }

    fn scene(&self) -> Result<Vec<Item>, LabError> {
        let kinematics = self
            .model
            .kinematics(&scalar(self.angle))
            .map_err(model_error)?;
        let tip = kinematics
            .point(0, &Vector3::new(ROD_LENGTH, 0.0, 0.0))
            .map_err(model_error)?;
        let weight = *kinematics.origin(1).map_err(model_error)?;
        let along_rod = tip / ROD_LENGTH;
        // The direction the weight moves in when the angle grows.
        let around = Vector3::y().cross(&along_rod);
        let (mass, distance) = (self.panel.get("mass"), self.panel.get("distance"));
        let radius = 0.032 * (mass / WEIGHT_MASS).cbrt();
        // A ruler fixed to the table along the rod's starting direction.
        let mut scene = Ruler {
            from: Vector3::zeros(),
            to: Vector3::new(0.4, 0.0, 0.0),
            ticks: 8,
            major: 2,
            values: (0.0, 0.4),
            unit: "m",
            across: Vector3::z(),
            number_offset: Vector3::new(0.0, 0.0, 0.06),
            number_at_start: false,
        }
        .items();
        scene.extend(table((0.0, 0.0), (0.46, 0.46)));
        scene.extend([
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: point(&tip),
                radius: 0.005,
                role: Role::Bone,
            },
            Item::Sphere {
                center: point(&weight),
                radius,
                role: Role::Load,
            },
            label(
                point(&(weight + Vector3::new(0.0, radius + 0.045, 0.0))),
                format!("{mass:.1} kg"),
            ),
            Item::Sphere {
                center: [0.0, 0.0, 0.0],
                radius: 0.013,
                role: Role::Guide,
            },
            label([-0.07, 0.0, 0.0], "pivot"),
        ]);
        scene.extend(torque_arrow(
            &Vector3::zeros(),
            &Vector3::y(),
            self.panel.get("torque"),
            TORQUE_SCALE,
        ));
        let weight_speed = distance * self.speed;
        if weight_speed.abs() > 1e-3 {
            scene.push(Item::Arrow {
                from: point(&weight),
                to: point(&(weight + around * (VELOCITY_SCALE * weight_speed))),
                role: Role::Velocity,
                label: format!("{:.2} m/s", weight_speed.abs()),
            });
        }
        if self.angle.abs() > 0.01 {
            scene.push(Item::Arc {
                center: [0.0, 0.0, 0.0],
                start: [1.0, 0.0, 0.0],
                axis: [0.0, 1.0, 0.0],
                angle: self.angle,
                radius: 0.09,
                label: format!("turned {:.0}°", self.angle.to_degrees()),
            });
        }
        Ok(scene)
    }

    fn try_frame(&self) -> Result<Frame, LabError> {
        let torque = self.panel.get("torque");
        let inertia = self.inertia()?;
        let acceleration = self.acceleration(self.angle, self.speed)?;
        let kinetic = self
            .model
            .kinetic_energy(&scalar(self.angle), &scalar(self.speed))
            .map_err(model_error)?;
        // The exact motion under a steady torque from rest, to compare with the model.
        let exact_rate = torque / inertia;
        let samples = 40;
        let span = self.time.max(1.0);
        let exact = |value: &dyn Fn(f64) -> f64| -> Vec<[f64; 2]> {
            (0..=samples)
                .map(|index| {
                    let t = span * f64::from(index) / f64::from(samples);
                    [t, value(t)]
                })
                .collect()
        };
        let notice = if self.angle.abs() >= LAST_ANGLE {
            "The rod has turned twice round. Press Reset to run it again."
        } else if self.time >= LAST_TIME {
            "The run ends at 10 s. Press Reset to run it again."
        } else {
            ""
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Rotational inertia", inertia, "kg·m²"),
                readout("Angular acceleration", acceleration, "rad/s²"),
                readout("Angular velocity", self.speed, "rad/s"),
                readout("Angle turned", self.angle, "rad"),
                readout("Work done by the torque", torque * self.angle, "J"),
                readout("Kinetic energy", kinetic, "J"),
            ],
            scene: self.scene()?,
            plots: vec![
                PlotData {
                    name: "angular-velocity".into(),
                    series: vec![
                        series("the model", self.speed_trace.points(), SeriesKind::Model),
                        series(
                            "torque ÷ rotational inertia × time",
                            exact(&|t| exact_rate * t),
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([self.time, self.speed]),
                },
                PlotData {
                    name: "angle".into(),
                    series: vec![
                        series("the model", self.angle_trace.points(), SeriesKind::Model),
                        series(
                            "½ × angular acceleration × time²",
                            exact(&|t| 0.5 * exact_rate * t * t),
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([self.time, self.angle]),
                },
            ],
            notice: notice.into(),
        })
    }
}

impl Lab for RotationalInertiaLab {
    fn describe(&self) -> Description {
        Description {
            name: "rotational-inertia".into(),
            title: "The same torque on a weight held near or far".into(),
            summary: "A rod 0.35 m long lies on a smooth table, seen from above and in front, \
                      and turns about a pivot at one end. It starts at rest, a steady torque \
                      acts at the pivot, and a weight can be fixed anywhere along the rod. \
                      Friction is left out, and the rod is light unless you give it a mass."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "angular-velocity",
                    "Angular velocity",
                    "time (s)",
                    "angular velocity (rad/s)",
                ),
                plot_spec("angle", "Angle turned", "time (s)", "angle (rad)"),
            ],
            sources: vec![
                Source {
                    id: "dourmashkin-rotational-dynamics".into(),
                    used_for: "Torque equals moment of inertia times angular acceleration for \
                               rotation about a fixed axis; rotational work."
                        .into(),
                },
                Source {
                    id: "dourmashkin-rotational-kinematics".into(),
                    used_for: "Moment of inertia of a point mass and of a uniform rod about \
                               its end; rotational kinetic energy."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.0, 0.0, 0.04],
                extent: [0.98, 0.86],
                azimuth: 0.0,
                elevation: 50.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        let restarts = self.panel.set(control, value)?;
        self.model = Self::build(&self.panel)?;
        if restarts {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        self.angle = 0.0;
        self.speed = 0.0;
        self.speed_trace.clear();
        self.angle_trace.clear();
        self.record();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let mut remaining = seconds.max(0.0);
        while remaining > 0.0 && !self.finished() {
            let h = remaining.min(SUBSTEP).min(LAST_TIME - self.time);
            let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, LabError> {
                Ok(DVector::from_vec(vec![
                    y[1],
                    self.acceleration(y[0], y[1])?,
                ]))
            };
            let state = DVector::from_vec(vec![self.angle, self.speed]);
            let next = rk4_step(&mut derivative, self.time, &state, h)?;
            (self.angle, self.speed) = (next[0], next[1]);
            self.time += h;
            remaining -= h;
            self.record();
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.try_frame()
            .unwrap_or_else(|error| failed_frame(self.time, &error))
    }
}
