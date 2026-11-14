//! The upper arm and forearm as two links on two hinges, moving freely so
//! that the coupling between the joints can be seen.

use biomech::inertia::MassProperties;
use biomech::integrate::rk4_step;
use biomech::multibody::{Joint, LinkSpec, Multibody};
use nalgebra::{DVector, Matrix3, Vector3};

use super::arm::{reference_arm, ArmPose, ArmShape, GRAVITY};
use super::bones::Bones;
use super::draw::{arc, arrow, label, model_error, plot_spec, readout, series, sphere};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

const STEP: f64 = 1e-3;
const LAST_TIME: f64 = 10.0;
/// Elbow angle, either way, at which the forearm meets the upper arm.
const FOLDED: f64 = 150.0 * std::f64::consts::PI / 180.0;
const FORCE_SCALE: f64 = 0.004;
const VELOCITY_SCALE: f64 = 0.06;

pub(crate) struct TwoLinkLab {
    panel: Panel,
    bones: Bones,
    shape: ArmShape,
    model: Multibody,
    limb: MassProperties,
    time: f64,
    pending: f64,
    /// Shoulder and elbow angles (rad) followed by their rates (rad/s).
    state: [f64; 4],
    work: f64,
    passed_straight: bool,
    notice: String,
    ended: bool,
    kinetic: Trace,
    potential: Trace,
    balance: Trace,
    shoulder_angle: Trace,
    elbow_angle: Trace,
}

impl TwoLinkLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "shoulder",
                "Starting shoulder angle",
                "°",
                (-60.0, 120.0, 5.0),
                0.0,
                true,
            )
            .range(
                "elbow",
                "Starting elbow angle",
                "°",
                (0.0, 140.0, 5.0),
                60.0,
                true,
            )
            .choice("gravity", "Gravity", &["Earth gravity", "No gravity"], 0)
            .range(
                "torque",
                "Shoulder torque",
                "N·m",
                (-6.0, 6.0, 0.5),
                0.0,
                true,
            );
        let bones = Bones::load()?;
        let shape = ArmShape::new(reference_arm(), &bones);
        let limb = shape.arm.forearm_with_hand();
        let model = Self::build(&shape, &limb, true)?;
        let mut lab = Self {
            panel,
            bones,
            shape,
            model,
            limb,
            time: 0.0,
            pending: 0.0,
            state: [0.0; 4],
            work: 0.0,
            passed_straight: false,
            notice: String::new(),
            ended: false,
            kinetic: Trace::new(800),
            potential: Trace::new(800),
            balance: Trace::new(800),
            shoulder_angle: Trace::new(800),
            elbow_angle: Trace::new(800),
        };
        lab.reset();
        Ok(lab)
    }

    fn build(
        shape: &ArmShape,
        limb: &MassProperties,
        gravity: bool,
    ) -> Result<Multibody, LabError> {
        let upper = shape.arm.upper_arm.mass_properties();
        let link = |name: &str, parent, origin: Vector3<f64>, body: &MassProperties| LinkSpec {
            name: name.into(),
            parent,
            joint: Joint::Revolute { axis: Vector3::z() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: origin,
            mass: body.mass,
            com: body.com,
            inertia_about_com: body.inertia_about_com,
        };
        let elbow = Vector3::new(0.0, -shape.arm.upper_arm.length, 0.0);
        let pull = if gravity { -GRAVITY } else { 0.0 };
        Multibody::new(
            &[
                link("upper arm", None, Vector3::zeros(), &upper),
                link("forearm and hand", Some(0), elbow, limb),
            ],
            Vector3::new(0.0, pull, 0.0),
        )
        .map_err(model_error)
    }

    fn gravity_on(&self) -> bool {
        self.panel.get("gravity") < 0.5
    }

    fn q(&self) -> DVector<f64> {
        DVector::from_vec(vec![self.state[0], self.state[1]])
    }

    fn qd(&self) -> DVector<f64> {
        DVector::from_vec(vec![self.state[2], self.state[3]])
    }

    fn tau(&self) -> DVector<f64> {
        DVector::from_vec(vec![self.panel.get("torque"), 0.0])
    }

    fn kinetic_energy(&self) -> f64 {
        self.model
            .kinetic_energy(&self.q(), &self.qd())
            .unwrap_or(f64::NAN)
    }

    /// Gravitational potential energy above the straight, hanging arm.
    fn potential_energy(&self, q: &DVector<f64>) -> f64 {
        let at = |q: &DVector<f64>| self.model.potential_energy(q).unwrap_or(f64::NAN);
        at(q) - at(&DVector::zeros(2))
    }

    fn starting_energy(&self) -> f64 {
        self.potential_energy(&DVector::from_vec(vec![
            self.panel.get("shoulder").to_radians(),
            self.panel.get("elbow").to_radians(),
        ]))
    }

    fn record(&mut self) {
        let (kinetic, potential) = (self.kinetic_energy(), self.potential_energy(&self.q()));
        self.kinetic.push(self.time, kinetic);
        self.potential.push(self.time, potential);
        self.balance
            .push(self.time, kinetic + potential - self.work);
        self.shoulder_angle
            .push(self.time, self.state[0].to_degrees());
        self.elbow_angle.push(self.time, self.state[1].to_degrees());
    }

    fn step(&mut self) -> Result<(), LabError> {
        let tau = self.tau();
        let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, LabError> {
            let (q, qd) = (y.rows(0, 2).into_owned(), y.rows(2, 2).into_owned());
            let qdd = self
                .model
                .forward_dynamics(&q, &qd, &tau, &[])
                .map_err(model_error)?;
            Ok(DVector::from_vec(vec![qd[0], qd[1], qdd[0], qdd[1]]))
        };
        let next = rk4_step(
            &mut derivative,
            0.0,
            &DVector::from_column_slice(&self.state),
            STEP,
        )?;
        self.work += tau[0] * (next[0] - self.state[0]);
        let was_bent = self.state[1] >= 0.0;
        self.state = [next[0], next[1], next[2], next[3]];
        if self.state[1].abs() > FOLDED {
            self.end("Stopped: the forearm has folded against the upper arm.");
        } else if self.state[0].abs() > 2.0 * std::f64::consts::PI {
            self.end(
                "Stopped: the upper arm has gone all the way round the shoulder. A real \
                 shoulder cannot; the ideal hinge has no stop.",
            );
        } else if was_bent && self.state[1] < 0.0 && !self.passed_straight {
            self.passed_straight = true;
            self.notice = "The elbow is now straight. A real elbow stops here; this ideal \
                           hinge has no stop, so the forearm swings on past it. Press Play to \
                           continue."
                .into();
        }
        Ok(())
    }

    fn end(&mut self, why: &str) {
        self.ended = true;
        self.notice = why.into();
    }
}

impl Lab for TwoLinkLab {
    fn describe(&self) -> Description {
        Description {
            name: "two-link-arm".into(),
            title: "Two links, two hinges: the arm as a chain".into(),
            summary: "The upper arm turns on a hinge at the shoulder and the forearm with the \
                      hand on a hinge at the elbow, both in one vertical plane, sized for a \
                      1.75 m, 70 kg person. No torque ever acts at the elbow, yet the elbow \
                      moves. There are no muscles, no joint stops and no friction. Bone shapes \
                      are from the BodyParts3D atlas; the hand is drawn as a bar."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec("energy", "Energy", "time (s)", "energy (J)"),
                plot_spec("angles", "Joint angles", "time (s)", "angle (°)"),
            ],
            sources: vec![
                Source {
                    id: "featherstone-2008".into(),
                    used_for: "Algorithms for the mass matrix and the accelerations of a chain."
                        .into(),
                },
                Source {
                    id: "deleva1996".into(),
                    used_for: "Mass, centre of mass and radius of gyration of each segment.".into(),
                },
                Source {
                    id: "bodyparts3d-2009".into(),
                    used_for: "Shapes of the humerus, radius and ulna.".into(),
                },
            ],
            camera: Camera {
                target: [0.06, -0.3, 0.0],
                extent: [1.3, 1.06],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            if control == "gravity" {
                self.model = Self::build(&self.shape, &self.limb, self.gravity_on())?;
            }
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        self.pending = 0.0;
        self.state = [
            self.panel.get("shoulder").to_radians(),
            self.panel.get("elbow").to_radians(),
            0.0,
            0.0,
        ];
        self.work = 0.0;
        self.passed_straight = false;
        self.notice.clear();
        self.ended = false;
        for trace in [
            &mut self.kinetic,
            &mut self.potential,
            &mut self.balance,
            &mut self.shoulder_angle,
            &mut self.elbow_angle,
        ] {
            trace.clear();
        }
        self.record();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.ended {
            return Ok(());
        }
        // A pause at the straight elbow lasts until the reader asks for more time.
        self.notice.clear();
        self.pending += seconds.max(0.0);
        let mut since_record = 0;
        while self.pending >= STEP && !self.ended && self.notice.is_empty() {
            self.step()?;
            self.pending -= STEP;
            self.time += STEP;
            since_record += 1;
            if self.time >= LAST_TIME && !self.ended {
                self.end("The run ends at 10 s. Press Reset to run it again.");
            }
            if since_record == 10 {
                self.record();
                since_record = 0;
            }
        }
        if !self.notice.is_empty() {
            self.pending = 0.0;
        }
        if since_record > 0 {
            self.record();
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let [q1, q2, ..] = self.state;
        let torque = self.panel.get("torque");
        let shoulder = Vector3::zeros();
        let pose = ArmPose::planar(&self.shape, &shoulder, q1, q2);
        let elbow = pose.elbow();
        let palm = pose.palm(&self.shape);
        let upper = self.shape.arm.upper_arm;
        let upper_centre = pose.upper.0 * Vector3::new(0.0, -upper.com_from_proximal, 0.0);
        let limb_centre = elbow + pose.forearm.0 * self.limb.com;

        let mass = self.model.mass_matrix(&self.q()).ok();
        let entry =
            |row: usize, column: usize| mass.as_ref().map_or(f64::NAN, |m| m[(row, column)]);
        let acceleration = self
            .model
            .forward_dynamics(&self.q(), &self.qd(), &self.tau(), &[])
            .ok();
        let accel = |index: usize| acceleration.as_ref().map_or(f64::NAN, |a| a[index]);
        let kinetic = self.kinetic_energy();
        let potential = self.potential_energy(&self.q());

        let mut scene = Vec::new();
        pose.draw(&mut scene, &self.bones, &self.shape, Role::Bone);
        scene.push(Item::Ruler {
            from: [-0.6, -0.72, 0.0],
            to: [0.6, -0.72, 0.0],
            ticks: 12,
            major: 2,
            value_from: -0.6,
            value_to: 0.6,
            unit: "m".into(),
        });
        scene.push(sphere(&shoulder, 0.014, Role::Accent));
        scene.push(label(
            &Vector3::new(-0.17, 0.045, 0.0),
            if torque == 0.0 {
                "shoulder (no torque)".into()
            } else {
                format!("shoulder torque {torque:.1} N·m")
            },
        ));
        scene.push(sphere(&elbow, 0.012, Role::Accent));
        scene.push(arc(
            &shoulder,
            &Vector3::new(0.0, -1.0, 0.0),
            &Vector3::z(),
            q1,
            0.11,
            if q1.abs() < 0.035 {
                String::new()
            } else {
                format!("{:.0}°", q1.to_degrees())
            },
        ));
        scene.push(arc(
            &elbow,
            &(pose.upper.0 * Vector3::new(0.0, -1.0, 0.0)),
            &Vector3::z(),
            q2,
            0.08,
            if q2.abs() < 0.035 {
                String::new()
            } else {
                format!("{:.0}°", q2.to_degrees())
            },
        ));
        // Each body's name is set off to one side: behind the upper arm and
        // on the bending side of the forearm.
        let bodies = [
            (
                upper_centre,
                pose.upper.0 * Vector3::new(-0.1, 0.0, 0.0) + Vector3::new(-0.13, 0.0, 0.0),
                "upper arm",
                upper.mass,
            ),
            (
                limb_centre,
                pose.forearm.0 * Vector3::new(0.09, 0.0, 0.0) + Vector3::new(0.1, 0.0, 0.0),
                "forearm + hand",
                self.limb.mass,
            ),
        ];
        for (centre, aside, name, kilograms) in bodies {
            scene.push(sphere(&centre, 0.013, Role::Load));
            scene.push(label(
                &(centre + aside),
                format!("{name} {kilograms:.2} kg"),
            ));
            if self.gravity_on() {
                let weight = kilograms * GRAVITY;
                scene.push(arrow(
                    &centre,
                    &(centre - Vector3::y() * (FORCE_SCALE * weight)),
                    Role::Force,
                    format!("{weight:.1} N"),
                ));
            }
        }
        let palm_velocity = self
            .model
            .velocities(&self.q(), &self.qd())
            .and_then(|v| v.point(1, &Vector3::new(0.0, -self.shape.elbow_to_palm(), 0.0)))
            .unwrap_or_else(|_| Vector3::zeros());
        if palm_velocity.norm() > 1e-3 {
            scene.push(arrow(
                &palm,
                &(palm + palm_velocity * VELOCITY_SCALE),
                Role::Velocity,
                format!("{:.2} m/s", palm_velocity.norm()),
            ));
        }

        let balance = kinetic + potential - self.work;
        let start = self.starting_energy();
        Frame {
            time: self.time,
            readouts: vec![
                readout("Shoulder angle", q1.to_degrees(), "°"),
                readout("Elbow angle", q2.to_degrees(), "°"),
                readout("Mass matrix: shoulder, M11", entry(0, 0), "kg·m²"),
                readout("Mass matrix: coupling, M12", entry(0, 1), "kg·m²"),
                readout("Mass matrix: elbow, M22", entry(1, 1), "kg·m²"),
                readout("Shoulder angular acceleration", accel(0), "rad/s²"),
                readout("Elbow angular acceleration", accel(1), "rad/s²"),
                readout("Kinetic energy", kinetic, "J"),
                readout("Potential energy above hanging", potential, "J"),
                readout("Work done by the shoulder torque", self.work, "J"),
                readout("Energy unaccounted for", balance - start, "J"),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "energy".into(),
                    series: vec![
                        series(
                            "starting energy (should not change)",
                            vec![[0.0, start], [self.time.max(0.5), start]],
                            SeriesKind::Exact,
                        ),
                        series("kinetic", self.kinetic.points(), SeriesKind::Model),
                        series(
                            "potential (height)",
                            self.potential.points(),
                            SeriesKind::Model,
                        ),
                        series(
                            "kinetic + potential − work put in",
                            self.balance.points(),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "angles".into(),
                    series: vec![
                        series("shoulder", self.shoulder_angle.points(), SeriesKind::Model),
                        series("elbow", self.elbow_angle.points(), SeriesKind::Model),
                    ],
                    cursor: None,
                },
            ],
            notice: self.notice.clone(),
        }
    }
}
