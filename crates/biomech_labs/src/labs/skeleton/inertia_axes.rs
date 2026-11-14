//! One body, one torque, different axes: a forearm idealised as a uniform
//! cylinder is spun about an axis the reader chooses.

use biomech::inertia::{about_axis, shifted, solid_cylinder};
use biomech::integrate::rk4_step;
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::spatial::rotation_about;
use nalgebra::{DVector, Matrix3, Vector3};

use super::bones::Bones;
use super::draw::{
    arc, arrow, capsule, label, model_error, plot_spec, readout, series, sphere, wire_cylinder,
};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

const STEP: f64 = 1e-3;
const LAST_TIME: f64 = 3.0;
/// Display length of the torque arrow, in metres per newton-metre.
const TORQUE_SCALE: f64 = 1.0;
/// Display length of a velocity arrow, in metres per (metre per second).
const VELOCITY_SCALE: f64 = 0.03;

const PIVOTS: [&str; 2] = ["Through the centre of mass", "Through one end (the elbow)"];

pub(crate) struct InertiaAxesLab {
    panel: Panel,
    bones: Bones,
    model: Multibody,
    time: f64,
    pending: f64,
    angle: f64,
    speed: f64,
    ended: bool,
    angle_trace: Trace,
}

/// What the current control values describe, in the cylinder's own frame:
/// the elbow end at the origin and the cylinder running along −y.
struct Setup {
    mass: f64,
    length: f64,
    radius: f64,
    torque: f64,
    /// Unit axis the body turns about.
    axis: Vector3<f64>,
    /// Point of the body the axis passes through.
    pivot: Vector3<f64>,
    centre: Vector3<f64>,
    /// Inertia tensor about the pivot.
    tensor: Matrix3<f64>,
}

impl Setup {
    fn axis_at(tilt: f64) -> Vector3<f64> {
        Vector3::new(0.0, -tilt.cos(), tilt.sin())
    }

    fn inertia(&self) -> f64 {
        about_axis(&self.tensor, &self.axis)
    }

    /// A point on the rim of the far end, used to show the motion.
    fn marked_point(&self) -> Vector3<f64> {
        Vector3::new(self.radius, -self.length, 0.0)
    }
}

/// Turns the cylinder's frame so that it lies along +x at angle zero.
fn lying_down() -> Matrix3<f64> {
    rotation_about(&Vector3::z(), std::f64::consts::FRAC_PI_2)
}

impl InertiaAxesLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice("pivot", "The axis passes", &PIVOTS, 1)
            .range(
                "tilt",
                "Axis tilt away from the long axis",
                "°",
                (0.0, 90.0, 5.0),
                90.0,
                true,
            )
            .range(
                "torque",
                "Torque about the axis",
                "N·m",
                (0.05, 0.3, 0.05),
                0.1,
                true,
            )
            .range("mass", "Mass", "kg", (0.5, 3.0, 0.1), 1.2, true)
            .range("length", "Length", "m", (0.15, 0.35, 0.01), 0.25, true)
            .range("radius", "Radius", "m", (0.02, 0.06, 0.005), 0.04, true);
        let bones = Bones::load()?;
        let model = Self::build(&Self::setup_of(&panel))?;
        let mut lab = Self {
            panel,
            bones,
            model,
            time: 0.0,
            pending: 0.0,
            angle: 0.0,
            speed: 0.0,
            ended: false,
            angle_trace: Trace::new(600),
        };
        lab.reset();
        Ok(lab)
    }

    fn setup_of(panel: &Panel) -> Setup {
        let (mass, length, radius) = (panel.get("mass"), panel.get("length"), panel.get("radius"));
        let centre = Vector3::new(0.0, -0.5 * length, 0.0);
        let pivot = if panel.get("pivot") < 0.5 {
            centre
        } else {
            Vector3::zeros()
        };
        let about_centre = solid_cylinder(mass, radius, length, &Vector3::y());
        Setup {
            mass,
            length,
            radius,
            torque: panel.get("torque"),
            axis: Setup::axis_at(panel.get("tilt").to_radians()),
            pivot,
            centre,
            tensor: shifted(&about_centre, mass, &(centre - pivot)),
        }
    }

    fn setup(&self) -> Setup {
        Self::setup_of(&self.panel)
    }

    /// The cylinder on a hinge along the chosen axis, with no gravity.
    fn build(setup: &Setup) -> Result<Multibody, LabError> {
        let link = LinkSpec {
            name: "cylinder".into(),
            parent: None,
            joint: Joint::Revolute { axis: setup.axis },
            rotation_in_parent: lying_down(),
            origin_in_parent: Vector3::zeros(),
            mass: setup.mass,
            com: setup.centre - setup.pivot,
            inertia_about_com: solid_cylinder(
                setup.mass,
                setup.radius,
                setup.length,
                &Vector3::y(),
            ),
        };
        Multibody::new(&[link], Vector3::zeros()).map_err(model_error)
    }

    fn one(value: f64) -> DVector<f64> {
        DVector::from_element(1, value)
    }

    fn acceleration(&self, angle: f64, speed: f64) -> Result<f64, LabError> {
        let torque = Self::one(self.panel.get("torque"));
        let qdd = self
            .model
            .forward_dynamics(&Self::one(angle), &Self::one(speed), &torque, &[])
            .map_err(model_error)?;
        Ok(qdd[0])
    }
}

impl Lab for InertiaAxesLab {
    fn describe(&self) -> Description {
        Description {
            name: "inertia-axes".into(),
            title: "The same torque about different axes".into(),
            summary: "A forearm idealised as a uniform solid cylinder, turning on a frictionless \
                      axle under a constant torque, with no gravity. A real forearm is neither \
                      uniform nor round; the bones inside are drawn only to show which way the \
                      body is turning. Bone shapes are from the BodyParts3D atlas."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec("angle", "Angle turned", "time (s)", "angle (°)"),
                plot_spec(
                    "inertia",
                    "Inertia about the axis, by tilt",
                    "axis tilt (°)",
                    "inertia (kg·m²)",
                ),
            ],
            sources: vec![
                Source {
                    id: "peraire-widnall-inertia-2009".into(),
                    used_for: "The inertia tensor, the inertia about a chosen axis and the \
                               parallel-axis rule."
                        .into(),
                },
                Source {
                    id: "bodyparts3d-2009".into(),
                    used_for: "Shapes of the radius and ulna.".into(),
                },
            ],
            camera: Camera {
                target: [0.05, -0.03, 0.0],
                extent: [0.8, 0.72],
                azimuth: 35.0,
                elevation: 20.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.model = Self::build(&self.setup())?;
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        self.pending = 0.0;
        self.angle = 0.0;
        self.speed = 0.0;
        self.ended = false;
        self.angle_trace.clear();
        self.angle_trace.push(0.0, 0.0);
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.ended {
            return Ok(());
        }
        self.pending += seconds.max(0.0);
        while self.pending >= STEP && !self.ended {
            let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, LabError> {
                Ok(DVector::from_vec(vec![
                    y[1],
                    self.acceleration(y[0], y[1])?,
                ]))
            };
            let state = DVector::from_vec(vec![self.angle, self.speed]);
            let next = rk4_step(&mut derivative, 0.0, &state, STEP)?;
            self.angle = next[0];
            self.speed = next[1];
            self.pending -= STEP;
            self.time += STEP;
            self.ended = self.time >= LAST_TIME - 0.5 * STEP;
        }
        self.angle_trace.push(self.time, self.angle.to_degrees());
        Ok(())
    }

    fn frame(&self) -> Frame {
        let setup = self.setup();
        let inertia = setup.inertia();
        let (q, qd) = (Self::one(self.angle), Self::one(self.speed));
        let rotation = self
            .model
            .kinematics(&q)
            .and_then(|k| k.rotation(0).copied())
            .unwrap_or_else(|_| Matrix3::identity());
        // The pivot stays at the world origin; everything else is placed from it.
        let place = |local: &Vector3<f64>| rotation * (local - setup.pivot);
        let axis = lying_down() * setup.axis;
        let marked = place(&setup.marked_point());
        let marked_velocity = self
            .model
            .velocities(&q, &qd)
            .and_then(|v| v.point(0, &(setup.marked_point() - setup.pivot)))
            .unwrap_or_else(|_| Vector3::zeros());
        let kinetic = self.model.kinetic_energy(&q, &qd).unwrap_or(f64::NAN);
        let acceleration = self
            .acceleration(self.angle, self.speed)
            .unwrap_or(f64::NAN);

        let mut scene = Vec::new();
        let scale = setup.length / self.bones.forearm_length;
        let elbow = place(&Vector3::zeros());
        scene.push(self.bones.ulna.item(&rotation, &elbow, scale, Role::Bone));
        scene.push(self.bones.radius.item(&rotation, &elbow, scale, Role::Bone));
        wire_cylinder(
            &mut scene,
            &elbow,
            &place(&Vector3::new(0.0, -setup.length, 0.0)),
            setup.radius,
            Role::Guide,
        );
        // The axle the body turns on, with the torque drawn along it: seen
        // with the arrow pointing at you, the torque turns the body anticlockwise.
        scene.push(capsule(&(axis * -0.3), &(axis * 0.3), 0.003, Role::Guide));
        scene.push(label(&(axis * 0.34), "axis".into()));
        scene.push(sphere(&Vector3::zeros(), 0.009, Role::Accent));
        scene.push(arrow(
            &(axis * 0.07),
            &(axis * (0.07 + TORQUE_SCALE * setup.torque)),
            Role::Force,
            format!("torque {:.2} N·m", setup.torque),
        ));
        let centre = place(&setup.centre);
        scene.push(sphere(&centre, 0.012, Role::Load));
        scene.push(label(
            &(centre + Vector3::new(0.0, setup.radius + 0.045, 0.0)),
            format!("centre of mass, {:.1} kg", setup.mass),
        ));
        scene.push(sphere(&marked, 0.008, Role::Accent));
        if marked_velocity.norm() > 1e-3 {
            scene.push(arrow(
                &marked,
                &(marked + marked_velocity * VELOCITY_SCALE),
                Role::Velocity,
                format!("{:.2} m/s", marked_velocity.norm()),
            ));
        } else {
            scene.push(label(
                &(marked + Vector3::new(0.045, 0.03, 0.0)),
                "mark".into(),
            ));
        }
        // The angle turned, drawn from where the marked point started.
        let start = lying_down() * (setup.marked_point() - setup.pivot);
        let across = start - axis * start.dot(&axis);
        if across.norm() > 1e-6 && self.angle != 0.0 {
            scene.push(arc(
                &(axis * start.dot(&axis)),
                &across,
                &axis,
                self.angle % (2.0 * std::f64::consts::PI),
                across.norm().min(0.12),
                format!("{:.0}°", self.angle.to_degrees()),
            ));
        }
        // A ruler under the starting pose shows the cylinder's length.
        let reach = (setup.centre - setup.pivot).norm() + 0.5 * setup.length;
        let ruler_left = (lying_down() * -setup.pivot).x;
        let ruler_y = -(reach.max(setup.radius) + 0.05);
        scene.push(Item::Ruler {
            from: [ruler_left, ruler_y, 0.0],
            to: [ruler_left + setup.length, ruler_y, 0.0],
            ticks: 5,
            major: 5,
            value_from: 0.0,
            value_to: setup.length,
            unit: "m".into(),
        });

        let tilts: Vec<f64> = (0..=18).map(|i| f64::from(i) * 5.0).collect();
        let along = 0.5 * setup.mass * setup.radius * setup.radius;
        let across_inertia =
            setup.mass * (3.0 * setup.radius * setup.radius + setup.length * setup.length) / 12.0
                + setup.mass * (setup.centre - setup.pivot).norm_squared();
        let model_curve = tilts
            .iter()
            .map(|t| {
                [
                    *t,
                    about_axis(&setup.tensor, &Setup::axis_at(t.to_radians())),
                ]
            })
            .collect();
        let exact_curve = tilts
            .iter()
            .map(|t| {
                let (s, c) = t.to_radians().sin_cos();
                [*t, along * c * c + across_inertia * s * s]
            })
            .collect();
        let exact_angle = (0..=60)
            .map(|i| {
                let t = self.time * f64::from(i) / 60.0;
                [t, (0.5 * setup.torque / inertia * t * t).to_degrees()]
            })
            .collect();
        let notice = if self.ended {
            "The run ends at 3 s. Press Reset to run it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Inertia about the axis", 1e3 * inertia, "×10⁻³ kg·m²"),
                readout("Angular acceleration", acceleration, "rad/s²"),
                readout("Angular velocity", self.speed, "rad/s"),
                readout("Angle turned", self.angle.to_degrees(), "°"),
                readout("Work done by the torque", setup.torque * self.angle, "J"),
                readout("Kinetic energy", kinetic, "J"),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "angle".into(),
                    series: vec![
                        series(
                            "½ × (torque ÷ inertia) × t²",
                            exact_angle,
                            SeriesKind::Exact,
                        ),
                        series("simulator", self.angle_trace.points(), SeriesKind::Model),
                    ],
                    cursor: Some([self.time, self.angle.to_degrees()]),
                },
                PlotData {
                    name: "inertia".into(),
                    series: vec![
                        series(
                            "along × cos² + across × sin²",
                            exact_curve,
                            SeriesKind::Exact,
                        ),
                        series("from the inertia tensor", model_curve, SeriesKind::Model),
                    ],
                    cursor: Some([self.panel.get("tilt"), inertia]),
                },
            ],
            notice,
        }
    }
}
