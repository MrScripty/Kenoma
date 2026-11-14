//! A forearm and hand on a hinge at the elbow, holding a weight, driven by a
//! stand-in torque.

use biomech::inertia::{combine, MassProperties};
use biomech::integrate::rk4_step;
use biomech::multibody::{Joint, LinkSpec, Multibody};
use nalgebra::{DVector, Matrix3, Vector3};

use super::arm::{reference_arm, ArmPose, ArmShape, GRAVITY};
use super::bones::Bones;
use super::draw::{arc, arrow, label, line, model_error, plot_spec, readout, series, sphere};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

const STEP: f64 = 1e-3;
const LAST_TIME: f64 = 10.0;
/// Largest elbow angle the lab allows, in radians.
const FULL_BEND: f64 = 150.0 * std::f64::consts::PI / 180.0;
/// Display length of a force arrow, in metres per newton.
const FORCE_SCALE: f64 = 0.003;
/// Display length of a velocity arrow, in metres per (metre per second).
const VELOCITY_SCALE: f64 = 0.06;
const RULER_DROP: f64 = 0.52;

const MODES: [&str; 3] = ["Hold still", "Lift at a steady rate", "Constant torque"];

pub(crate) struct FirstArmLab {
    panel: Panel,
    bones: Bones,
    shape: ArmShape,
    model: Multibody,
    /// Forearm and hand without the weight, in the elbow frame.
    limb: MassProperties,
    time: f64,
    pending: f64,
    angle: f64,
    speed: f64,
    work: f64,
    /// True once the run has paused at the straight elbow.
    passed_straight: bool,
    notice: String,
    ended: bool,
    kinetic: Trace,
    potential: Trace,
    work_trace: Trace,
}

impl FirstArmLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice("mode", "What the elbow torque does", &MODES, 0)
            .range(
                "weight",
                "Weight in the hand",
                "kg",
                (0.0, 8.0, 0.5),
                2.0,
                true,
            )
            .range(
                "start",
                "Starting elbow angle",
                "°",
                (0.0, 150.0, 5.0),
                90.0,
                true,
            )
            .range("rate", "Lifting rate", "°/s", (5.0, 90.0, 5.0), 30.0, true)
            .range(
                "torque",
                "Constant elbow torque",
                "N·m",
                (0.0, 40.0, 0.5),
                12.0,
                true,
            );
        let bones = Bones::load()?;
        let shape = ArmShape::new(reference_arm(), &bones);
        let limb = shape.arm.forearm_with_hand();
        let model = Self::build(&shape, &limb, panel.get("weight"))?;
        let mut lab = Self {
            panel,
            bones,
            shape,
            model,
            limb,
            time: 0.0,
            pending: 0.0,
            angle: 0.0,
            speed: 0.0,
            work: 0.0,
            passed_straight: false,
            notice: String::new(),
            ended: false,
            kinetic: Trace::new(800),
            potential: Trace::new(800),
            work_trace: Trace::new(800),
        };
        lab.reset();
        Ok(lab)
    }

    /// The forearm, hand and weight as one rigid body on a hinge at the elbow.
    fn build(shape: &ArmShape, limb: &MassProperties, weight: f64) -> Result<Multibody, LabError> {
        let body = combine(&[
            *limb,
            MassProperties {
                mass: weight,
                com: Vector3::new(0.0, -shape.elbow_to_palm(), 0.0),
                inertia_about_com: Matrix3::zeros(),
            },
        ]);
        let link = LinkSpec {
            name: "forearm, hand and weight".into(),
            parent: None,
            joint: Joint::Revolute { axis: Vector3::z() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::new(0.0, -shape.arm.upper_arm.length, 0.0),
            mass: body.mass,
            com: body.com,
            inertia_about_com: body.inertia_about_com,
        };
        Multibody::new(&[link], Vector3::new(0.0, -GRAVITY, 0.0)).map_err(model_error)
    }

    fn mode(&self) -> usize {
        self.panel.get("mode") as usize
    }

    fn one(value: f64) -> DVector<f64> {
        DVector::from_element(1, value)
    }

    /// Torque that holds the forearm still at `angle` against gravity.
    fn holding_torque(&self, angle: f64) -> Result<f64, LabError> {
        let tau = self
            .model
            .inverse_dynamics(&Self::one(angle), &Self::one(0.0), &Self::one(0.0), &[])
            .map_err(model_error)?;
        Ok(tau[0])
    }

    /// Torque the stand-in applies at this state.
    fn applied_torque(&self, angle: f64, speed: f64) -> Result<f64, LabError> {
        match self.mode() {
            2 => Ok(self.panel.get("torque")),
            _ => {
                // Holding or moving at a steady rate: whatever keeps the acceleration at zero.
                let tau = self
                    .model
                    .inverse_dynamics(&Self::one(angle), &Self::one(speed), &Self::one(0.0), &[])
                    .map_err(model_error)?;
                Ok(tau[0])
            }
        }
    }

    fn acceleration(&self, angle: f64, speed: f64, torque: f64) -> Result<f64, LabError> {
        let qdd = self
            .model
            .forward_dynamics(
                &Self::one(angle),
                &Self::one(speed),
                &Self::one(torque),
                &[],
            )
            .map_err(model_error)?;
        Ok(qdd[0])
    }

    fn kinetic_energy(&self) -> f64 {
        self.model
            .kinetic_energy(&Self::one(self.angle), &Self::one(self.speed))
            .unwrap_or(f64::NAN)
    }

    /// Gravitational potential energy above the straight, hanging pose.
    fn potential_energy(&self, angle: f64) -> f64 {
        let at = |q: f64| {
            self.model
                .potential_energy(&Self::one(q))
                .unwrap_or(f64::NAN)
        };
        at(angle) - at(0.0)
    }

    /// Angular velocity at the start: zero, except that a steady lift is
    /// already under way at its chosen rate.
    fn starting_speed(&self) -> f64 {
        if self.mode() == 1 {
            self.panel.get("rate").to_radians()
        } else {
            0.0
        }
    }

    fn starting_energy(&self) -> f64 {
        let start = self.panel.get("start").to_radians();
        let moving = self
            .model
            .kinetic_energy(&Self::one(start), &Self::one(self.starting_speed()))
            .unwrap_or(f64::NAN);
        self.potential_energy(start) + moving
    }

    fn record(&mut self) {
        self.kinetic.push(self.time, self.kinetic_energy());
        self.potential
            .push(self.time, self.potential_energy(self.angle));
        self.work_trace.push(self.time, self.work);
    }

    fn step(&mut self) -> Result<(), LabError> {
        match self.mode() {
            0 => {}
            1 => {
                let rate = self.panel.get("rate").to_radians();
                let next = (self.angle + rate * STEP).min(FULL_BEND);
                let middle = 0.5 * (self.angle + next);
                self.work += self.applied_torque(middle, rate)? * (next - self.angle);
                self.angle = next;
                self.speed = rate;
                if self.angle >= FULL_BEND {
                    self.end("The elbow has reached 150°, the end of the range this lab allows.");
                }
            }
            _ => {
                let torque = self.panel.get("torque");
                let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, LabError> {
                    Ok(DVector::from_vec(vec![
                        y[1],
                        self.acceleration(y[0], y[1], torque)?,
                    ]))
                };
                let state = DVector::from_vec(vec![self.angle, self.speed]);
                let next = rk4_step(&mut derivative, 0.0, &state, STEP)?;
                self.work += torque * (next[0] - self.angle);
                let was_bent = self.angle >= 0.0;
                self.angle = next[0];
                self.speed = next[1];
                if self.angle >= FULL_BEND {
                    self.end(
                        "Stopped: the elbow has reached 150°, the end of the range this lab \
                         allows. Nothing in this model slows the forearm before it gets there.",
                    );
                } else if self.angle < -FULL_BEND {
                    self.end("Stopped: the forearm has swung right round behind the upper arm.");
                } else if was_bent && self.angle < 0.0 && !self.passed_straight {
                    self.passed_straight = true;
                    self.notice = "The elbow is now straight. A real elbow stops here; this \
                                   ideal hinge has no stop, so the forearm swings on past it. \
                                   Press Play to continue."
                        .into();
                }
            }
        }
        Ok(())
    }

    fn end(&mut self, why: &str) {
        self.ended = true;
        self.notice = why.into();
    }
}

impl Lab for FirstArmLab {
    fn describe(&self) -> Description {
        Description {
            name: "first-arm".into(),
            title: "A forearm on a hinge, holding a weight".into(),
            summary: "The upper arm is held still. The forearm and hand are one rigid body on \
                      an ideal hinge at the elbow, sized for a 1.75 m, 70 kg person, with a \
                      weight in the palm. A stand-in torque at the elbow does what muscles will \
                      do in the next part. There are no muscles, no joint stops and no friction. \
                      Bone shapes are from the BodyParts3D atlas; the hand is drawn as a bar."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec("energy", "Where the energy goes", "time (s)", "energy (J)"),
                plot_spec(
                    "holding",
                    "Torque needed to hold each angle",
                    "elbow angle (°)",
                    "torque (N·m)",
                ),
            ],
            sources: vec![
                Source {
                    id: "deleva1996".into(),
                    used_for: "Mass, centre of mass and radius of gyration of the forearm and \
                               hand."
                        .into(),
                },
                Source {
                    id: "featherstone-2008".into(),
                    used_for: "Algorithms that turn joint torque into acceleration and back."
                        .into(),
                },
                Source {
                    id: "bodyparts3d-2009".into(),
                    used_for: "Shapes of the humerus, radius and ulna.".into(),
                },
            ],
            camera: Camera {
                target: [0.12, -0.39, 0.0],
                extent: [0.86, 1.08],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            if control == "weight" {
                self.model = Self::build(&self.shape, &self.limb, value)?;
            }
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        self.pending = 0.0;
        self.angle = self.panel.get("start").to_radians();
        self.speed = self.starting_speed();
        self.work = 0.0;
        self.passed_straight = false;
        self.notice.clear();
        self.ended = false;
        self.kinetic.clear();
        self.potential.clear();
        self.work_trace.clear();
        self.record();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.ended {
            return Ok(());
        }
        // A pause at the straight elbow lasts until the reader asks for more time.
        self.notice.clear();
        self.pending += seconds.max(0.0);
        while self.pending >= STEP && !self.ended && self.notice.is_empty() {
            self.step()?;
            self.pending -= STEP;
            self.time += STEP;
            if self.time >= LAST_TIME && !self.ended {
                self.end("The run ends at 10 s. Press Reset to run it again.");
            }
        }
        if !self.notice.is_empty() {
            self.pending = 0.0;
        }
        self.record();
        Ok(())
    }

    fn frame(&self) -> Frame {
        let weight = self.panel.get("weight");
        let shoulder = Vector3::zeros();
        let pose = ArmPose::planar(&self.shape, &shoulder, 0.0, self.angle);
        let elbow = pose.elbow();
        let palm = pose.palm(&self.shape);
        let limb_centre = elbow + pose.forearm.0 * self.limb.com;
        let torque = self
            .applied_torque(self.angle, self.speed)
            .unwrap_or(f64::NAN);
        let holding = self.holding_torque(self.angle).unwrap_or(f64::NAN);
        let acceleration = if self.mode() == 2 {
            self.acceleration(self.angle, self.speed, torque)
                .unwrap_or(f64::NAN)
        } else {
            0.0
        };
        let kinetic = self.kinetic_energy();
        let potential = self.potential_energy(self.angle);
        let ruler_y = elbow.y - RULER_DROP;

        let mut scene = Vec::new();
        pose.draw(&mut scene, &self.bones, &self.shape, Role::Bone);
        scene.push(Item::Ruler {
            from: [-0.1, ruler_y, 0.0],
            to: [0.4, ruler_y, 0.0],
            ticks: 10,
            major: 2,
            value_from: -0.1,
            value_to: 0.4,
            unit: "m".into(),
        });
        scene.push(label(
            &Vector3::new(0.15, ruler_y - 0.085, 0.0),
            "distance forward of the elbow".into(),
        ));
        scene.push(label(
            &Vector3::new(-0.14, -0.4 * self.shape.arm.upper_arm.length, 0.0),
            "upper arm (held still)".into(),
        ));
        scene.push(sphere(&elbow, 0.013, Role::Accent));
        scene.push(label(
            &Vector3::new(elbow.x - 0.17, elbow.y - 0.015, 0.0),
            format!("elbow torque {torque:.2} N·m"),
        ));
        // Names are set off to the side of the forearm that faces away from the ruler.
        let aside = pose.forearm.0 * Vector3::x();
        // A hanging forearm needs its names further out to clear the bones.
        let clear = self.angle.cos().abs();
        scene.push(arc(
            &elbow,
            &Vector3::new(0.0, -1.0, 0.0),
            &Vector3::z(),
            self.angle,
            0.085,
            format!("{:.0}°", self.angle.to_degrees()),
        ));
        // The forearm and hand's own weight, at their shared centre of mass.
        let limb_weight = self.limb.mass * GRAVITY;
        scene.push(sphere(&limb_centre, 0.011, Role::Accent));
        scene.push(line(
            &[limb_centre, Vector3::new(limb_centre.x, ruler_y, 0.0)],
            Role::Guide,
        ));
        scene.push(arrow(
            &limb_centre,
            &(limb_centre - Vector3::y() * (FORCE_SCALE * limb_weight)),
            Role::Force,
            format!("{limb_weight:.1} N"),
        ));
        scene.push(label(
            &(limb_centre + aside * (0.055 + 0.15 * clear)),
            format!("forearm + hand {:.2} kg", self.limb.mass),
        ));
        if weight > 0.0 {
            let load_weight = weight * GRAVITY;
            scene.push(sphere(&palm, 0.035 * weight.cbrt(), Role::Load));
            scene.push(line(
                &[palm, Vector3::new(palm.x, ruler_y, 0.0)],
                Role::Guide,
            ));
            scene.push(arrow(
                &palm,
                &(palm - Vector3::y() * (FORCE_SCALE * load_weight)),
                Role::Force,
                format!("{load_weight:.1} N"),
            ));
            scene.push(label(
                &(palm + aside * (0.035 * weight.cbrt() + 0.06 + 0.07 * clear)),
                format!("weight {weight:.1} kg"),
            ));
        }
        let palm_velocity = self
            .model
            .velocities(&Self::one(self.angle), &Self::one(self.speed))
            .and_then(|v| v.point(0, &Vector3::new(0.0, -self.shape.elbow_to_palm(), 0.0)))
            .unwrap_or_else(|_| Vector3::zeros());
        if palm_velocity.norm() > 1e-3 {
            scene.push(arrow(
                &palm,
                &(palm + palm_velocity * VELOCITY_SCALE),
                Role::Velocity,
                format!("{:.2} m/s", palm_velocity.norm()),
            ));
        }

        let angles: Vec<f64> = (0..=30).map(|i| f64::from(i) * 5.0).collect();
        let lever = self.limb.mass * -self.limb.com.y + weight * self.shape.elbow_to_palm();
        let model_curve = angles
            .iter()
            .map(|a| [*a, self.holding_torque(a.to_radians()).unwrap_or(f64::NAN)])
            .collect();
        let exact_curve = angles
            .iter()
            .map(|a| [*a, lever * GRAVITY * a.to_radians().sin()])
            .collect();
        Frame {
            time: self.time,
            readouts: vec![
                readout("Elbow angle", self.angle.to_degrees(), "°"),
                readout("Elbow torque applied", torque, "N·m"),
                readout("Torque needed to hold this pose", holding, "N·m"),
                readout("Angular velocity", self.speed.to_degrees(), "°/s"),
                readout("Angular acceleration", acceleration, "rad/s²"),
                readout("Power delivered by the torque", torque * self.speed, "W"),
                readout("Kinetic energy", kinetic, "J"),
                readout("Potential energy above hanging", potential, "J"),
                readout("Work done by the torque", self.work, "J"),
                readout(
                    "Energy unaccounted for",
                    kinetic + potential - self.starting_energy() - self.work,
                    "J",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "energy".into(),
                    series: vec![
                        series("kinetic", self.kinetic.points(), SeriesKind::Model),
                        series(
                            "potential (height)",
                            self.potential.points(),
                            SeriesKind::Model,
                        ),
                        series(
                            "work done by the elbow torque",
                            self.work_trace.points(),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "holding".into(),
                    series: vec![
                        series(
                            "weight × lever arm (formula)",
                            exact_curve,
                            SeriesKind::Exact,
                        ),
                        series("simulator", model_curve, SeriesKind::Model),
                    ],
                    cursor: Some([self.angle.to_degrees(), torque]),
                },
            ],
            notice: self.notice.clone(),
        }
    }
}
