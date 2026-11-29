//! A swinging weight with its energy accounted for: kinetic, potential, and lost to damping.

use biomech::integrate::rk4_step;
use biomech::multibody::Multibody;
use nalgebra::{DVector, Vector3};

use super::{
    failed_frame, hanging_weight, label, model_error, plot_spec, point, readout, scalar, series,
    Ruler, GRAVITY, ROD_LENGTH, WEIGHT_MASS,
};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

const LAST_TIME: f64 = 30.0;
/// Longest piece of time advanced in one integration step, in seconds.
const SUBSTEP: f64 = 0.002;
/// Display length of the velocity arrow, in metres per (metre per second).
const VELOCITY_SCALE: f64 = 0.12;
/// Horizontal position of the height ruler, in metres.
const HEIGHT_RULER_X: f64 = -0.52;
/// Left end and full length of the energy bars, in metres.
const BAR_LEFT: f64 = -0.28;
const BAR_LENGTH: f64 = 0.78;
const BAR_HALF_THICKNESS: f64 = 0.02;
/// Full-scale values offered for the energy bars, in joules.
const BAR_SCALES: [f64; 9] = [0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0];

/// An energy rounded to the nearest microjoule for display. The integration
/// error is hundreds of times smaller than that, but left in it would make a
/// total that sits exactly between two printed values flicker from one to the
/// other, as the 3.4335 J of the worked example does.
fn shown(joules: f64) -> f64 {
    (joules * 1e6).round() / 1e6
}

pub(crate) struct EnergyLab {
    panel: Panel,
    model: Multibody,
    time: f64,
    /// Angle from hanging straight down, in radians.
    angle: f64,
    /// Angular velocity, in radians per second.
    speed: f64,
    /// Energy removed by the damping torque so far, in joules.
    lost: f64,
    potential_trace: Trace,
    kinetic_trace: Trace,
    mechanical_trace: Trace,
    lost_trace: Trace,
    speed_height_trace: Trace,
}

/// The energy account at one moment, in joules, with the height and speed it is made from.
struct Account {
    bob: Vector3<f64>,
    /// Height of the weight above the lowest point of its swing, in metres.
    height: f64,
    /// Speed of the weight along its path, in metres per second.
    speed: f64,
    kinetic: f64,
    /// Gravitational potential energy, zero at the lowest point of the swing.
    potential: f64,
    lost: f64,
}

impl EnergyLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "start",
                "Starting angle",
                "°",
                (5.0, 170.0, 5.0),
                60.0,
                true,
            )
            .range(
                "damping",
                "Damping at the pivot",
                "N·m·s",
                (0.0, 0.5, 0.01),
                0.0,
                false,
            );
        let mut lab = Self {
            panel,
            model: hanging_weight(WEIGHT_MASS, ROD_LENGTH)?,
            time: 0.0,
            angle: 0.0,
            speed: 0.0,
            lost: 0.0,
            potential_trace: Trace::new(1600),
            kinetic_trace: Trace::new(1600),
            mechanical_trace: Trace::new(1600),
            lost_trace: Trace::new(1600),
            speed_height_trace: Trace::new(1600),
        };
        lab.reset();
        Ok(lab)
    }

    fn account(&self, angle: f64, speed: f64, lost: f64) -> Result<Account, LabError> {
        let (q, qd) = (scalar(angle), scalar(speed));
        let bob = self
            .model
            .kinematics(&q)
            .and_then(|kinematics| kinematics.point(0, &Vector3::new(0.0, -ROD_LENGTH, 0.0)))
            .map_err(model_error)?;
        let kinetic = self.model.kinetic_energy(&q, &qd).map_err(model_error)?;
        // The model measures potential energy from the height of the pivot;
        // the lab measures it from the lowest point of the swing.
        let potential = self.model.potential_energy(&q).map_err(model_error)?
            + WEIGHT_MASS * GRAVITY * ROD_LENGTH;
        Ok(Account {
            bob,
            height: bob.y + ROD_LENGTH,
            speed: ROD_LENGTH * speed.abs(),
            kinetic,
            potential,
            lost,
        })
    }

    fn starting_energy(&self) -> Result<f64, LabError> {
        Ok(self
            .account(self.panel.get("start").to_radians(), 0.0, 0.0)?
            .potential)
    }

    /// Rates of change of `[angle, angular velocity, energy lost]`.
    fn derivative(&self, y: &DVector<f64>) -> Result<DVector<f64>, LabError> {
        let damping = self.panel.get("damping");
        // The damping torque opposes the motion and removes energy at the
        // rate (torque × angular velocity) = damping × angular velocity².
        let acceleration = self
            .model
            .forward_dynamics(&scalar(y[0]), &scalar(y[1]), &scalar(-damping * y[1]), &[])
            .map_err(model_error)?;
        Ok(DVector::from_vec(vec![
            y[1],
            acceleration[0],
            damping * y[1] * y[1],
        ]))
    }

    fn record(&mut self) {
        if let Ok(account) = self.account(self.angle, self.speed, self.lost) {
            self.potential_trace.push(self.time, account.potential);
            self.kinetic_trace.push(self.time, account.kinetic);
            self.mechanical_trace
                .push(self.time, account.kinetic + account.potential);
            self.lost_trace.push(self.time, account.lost);
            self.speed_height_trace.push(account.height, account.speed);
        }
    }

    fn bars(account: &Account, starting_energy: f64) -> Vec<Item> {
        let full_scale = BAR_SCALES
            .iter()
            .copied()
            .find(|scale| *scale >= starting_energy)
            .unwrap_or(20.0);
        let length = |energy: f64| BAR_LENGTH * (energy / full_scale).clamp(0.0, 1.0);
        let bar = |from: f64, energy: f64, y: f64, role: Role| {
            let half = 0.5 * length(energy);
            Item::Box {
                center: [BAR_LEFT + length(from) + half, y, 0.0],
                half_extents: [half, BAR_HALF_THICKNESS, 0.01],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role,
            }
        };
        let (potential, kinetic, lost) = (account.potential, account.kinetic, account.lost);
        let total = shown(potential + kinetic + lost);
        let rows = [-0.5, -0.565, -0.63, -0.695];
        let name_at = BAR_LEFT - 0.19;
        vec![
            bar(0.0, potential, rows[0], Role::Load),
            label(
                [name_at, rows[0], 0.0],
                format!("potential {potential:.3} J"),
            ),
            bar(0.0, kinetic, rows[1], Role::Force),
            label([name_at, rows[1], 0.0], format!("kinetic {kinetic:.3} J")),
            bar(0.0, lost, rows[2], Role::Velocity),
            label([name_at, rows[2], 0.0], format!("heat {lost:.3} J")),
            // The three laid end to end: the total length is the starting energy.
            bar(0.0, potential, rows[3], Role::Load),
            bar(potential, kinetic, rows[3], Role::Force),
            bar(potential + kinetic, lost, rows[3], Role::Velocity),
            label([name_at, rows[3], 0.0], format!("total {total:.3} J")),
            Item::Ruler {
                from: [BAR_LEFT, -0.75, 0.0],
                to: [BAR_LEFT + BAR_LENGTH, -0.75, 0.0],
                ticks: 10,
                major: 5,
                value_from: 0.0,
                value_to: full_scale,
                unit: "J".into(),
            },
        ]
    }

    fn scene(&self, account: &Account, starting_energy: f64) -> Vec<Item> {
        let bob = account.bob;
        let outward = bob / ROD_LENGTH;
        let mut scene = vec![
            Item::Line {
                points: vec![[0.0, 0.0, 0.0], [0.0, -ROD_LENGTH - 0.06, 0.0]],
                role: Role::Guide,
            },
            // From the weight across to the height ruler.
            Item::Line {
                points: vec![point(&bob), [HEIGHT_RULER_X, bob.y, 0.0]],
                role: Role::Guide,
            },
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: point(&bob),
                radius: 0.006,
                role: Role::Bone,
            },
            Item::Sphere {
                center: point(&bob),
                radius: 0.04,
                role: Role::Load,
            },
            label(
                point(&(bob + outward * 0.085)),
                format!("{WEIGHT_MASS:.0} kg"),
            ),
            Item::Sphere {
                center: [0.0, 0.0, 0.0],
                radius: 0.012,
                role: Role::Guide,
            },
            label([0.0, 0.045, 0.0], "pivot"),
            Item::Arc {
                center: [0.0, 0.0, 0.0],
                start: [0.0, -1.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle: self.angle,
                radius: 0.1,
                label: format!("{:.0}°", self.angle.to_degrees()),
            },
        ];
        if account.speed > 1e-3 {
            let along_path = Vector3::new(-outward.y, outward.x, 0.0) * self.speed.signum();
            scene.push(Item::Arrow {
                from: point(&bob),
                to: point(&(bob + along_path * (VELOCITY_SCALE * account.speed))),
                role: Role::Velocity,
                label: format!("{:.2} m/s", account.speed),
            });
        }
        // Heights are read on a vertical ruler whose zero is the lowest point of the swing.
        scene.extend(
            Ruler {
                from: Vector3::new(HEIGHT_RULER_X, -ROD_LENGTH, 0.0),
                to: Vector3::new(HEIGHT_RULER_X, ROD_LENGTH, 0.0),
                ticks: 14,
                major: 4,
                values: (0.0, 2.0 * ROD_LENGTH),
                unit: "m",
                across: Vector3::x(),
                number_offset: Vector3::new(-0.07, 0.0, 0.0),
                number_at_start: true,
            }
            .items(),
        );
        scene.push(label(
            [HEIGHT_RULER_X, ROD_LENGTH + 0.05, 0.0],
            format!("height {:.3} m", account.height),
        ));
        scene.extend(Self::bars(account, starting_energy));
        scene
    }

    fn try_frame(&self) -> Result<Frame, LabError> {
        let account = self.account(self.angle, self.speed, self.lost)?;
        let starting_energy = self.starting_energy()?;
        let mechanical = account.kinetic + account.potential;
        // Speed the weight must have at each height if no energy is lost:
        // ½ m v² = m g (h₀ − h). Sampled evenly in speed.
        let starting_height = starting_energy / (WEIGHT_MASS * GRAVITY);
        let top_speed = (2.0 * GRAVITY * starting_height).sqrt();
        let conserved: Vec<[f64; 2]> = (0..=40)
            .map(|index| {
                let fraction = f64::from(index) / 40.0;
                [
                    starting_height * (1.0 - fraction * fraction),
                    top_speed * fraction,
                ]
            })
            .collect();
        let notice = if self.time >= LAST_TIME {
            "The run ends at 30 s. Press Reset to run it again."
        } else {
            ""
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Height above the lowest point", account.height, "m"),
                readout("Speed of the weight", account.speed, "m/s"),
                readout("Potential energy", shown(account.potential), "J"),
                readout("Kinetic energy", shown(account.kinetic), "J"),
                readout("Kinetic + potential", shown(mechanical), "J"),
                readout("Lost to damping, as heat", shown(account.lost), "J"),
                readout("All three together", shown(mechanical + account.lost), "J"),
            ],
            scene: self.scene(&account, starting_energy),
            plots: vec![
                PlotData {
                    name: "energy".into(),
                    // In this order the viewer's colours match the bars in the scene.
                    series: vec![
                        series(
                            "potential",
                            self.potential_trace.points(),
                            SeriesKind::Model,
                        ),
                        series("kinetic", self.kinetic_trace.points(), SeriesKind::Model),
                        series(
                            "kinetic + potential",
                            self.mechanical_trace.points(),
                            SeriesKind::Model,
                        ),
                        series(
                            "lost to damping, as heat",
                            self.lost_trace.points(),
                            SeriesKind::Model,
                        ),
                        series(
                            "starting energy",
                            vec![
                                [0.0, starting_energy],
                                [self.time.max(1.0), starting_energy],
                            ],
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "speed-height".into(),
                    series: vec![
                        series(
                            "the model",
                            self.speed_height_trace.points(),
                            SeriesKind::Model,
                        ),
                        series(
                            "no energy lost: ½ m v² = m g × height fallen",
                            conserved,
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([account.height, account.speed]),
                },
            ],
            notice: notice.into(),
        })
    }
}

impl Lab for EnergyLab {
    fn describe(&self) -> Description {
        Description {
            name: "energy".into(),
            title: "The energy of a swinging weight".into(),
            summary: "A 2 kg weight on a light rigid 0.35 m rod, released from rest. Gravity is \
                      the only force that does work on it, until you add damping: a torque at \
                      the pivot that opposes the motion and grows with angular velocity. Air \
                      resistance and the rod's own mass are left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec("energy", "Where the energy is", "time (s)", "energy (J)"),
                plot_spec(
                    "speed-height",
                    "Speed against height",
                    "height above the lowest point (m)",
                    "speed (m/s)",
                ),
            ],
            sources: vec![
                Source {
                    id: "dourmashkin-energy-work".into(),
                    used_for: "Kinetic energy, work and the work–energy relation.".into(),
                },
                Source {
                    id: "dourmashkin-potential-energy".into(),
                    used_for: "Gravitational potential energy, conservation of mechanical \
                               energy, and its loss to dissipative forces."
                        .into(),
                },
                Source {
                    id: "nist-standard-gravity".into(),
                    used_for: "Acceleration of free fall, rounded to 9.81 m/s².".into(),
                },
            ],
            camera: Camera {
                target: [-0.06, -0.2, 0.0],
                extent: [1.24, 1.27],
                azimuth: 0.0,
                elevation: 0.0,
            },
            // One press of Step (six frames) is 20 ms, so that sixteen presses
            // bring the weight to the bottom of its first swing from 60°.
            frame_seconds: 0.02 / 6.0,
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
        self.angle = self.panel.get("start").to_radians();
        self.speed = 0.0;
        self.lost = 0.0;
        self.potential_trace.clear();
        self.kinetic_trace.clear();
        self.mechanical_trace.clear();
        self.lost_trace.clear();
        self.speed_height_trace.clear();
        self.record();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let mut remaining = seconds.max(0.0);
        while remaining > 0.0 && self.time < LAST_TIME {
            let h = remaining.min(SUBSTEP).min(LAST_TIME - self.time);
            let state = DVector::from_vec(vec![self.angle, self.speed, self.lost]);
            let mut derivative = |_: f64, y: &DVector<f64>| self.derivative(y);
            let next = rk4_step(&mut derivative, self.time, &state, h)?;
            (self.angle, self.speed, self.lost) = (next[0], next[1], next[2]);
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
