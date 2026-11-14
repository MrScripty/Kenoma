//! A swinging weight advanced by three time-stepping rules, with its energy tracked.

use biomech::integrate::rk4_step;
use biomech::multibody::{Joint, LinkSpec, Multibody, MultibodyError};
use nalgebra::{DVector, Matrix3, Vector3};

use crate::labs::{Panel, Trace};
use crate::view::{
    Camera, Description, Frame, Item, PlotData, PlotSpec, Readout, Role, Series, SeriesKind, Source,
};
use crate::{Lab, LabError};

const LENGTH: f64 = 0.35;
const MASS: f64 = 2.0;
const GRAVITY: f64 = 9.81;
/// Step of the fine reference solution, in seconds.
const REFERENCE_STEP: f64 = 2.5e-4;
const LAST_TIME: f64 = 20.0;
/// The run stops once the energy is this many times its starting value.
const RUNAWAY_FACTOR: f64 = 6.0;

const METHODS: [&str; 3] = ["Explicit Euler", "Semi-implicit Euler", "Runge–Kutta 4"];

pub(crate) struct TimeSteppingLab {
    panel: Panel,
    model: Multibody,
    time: f64,
    /// Simulated time owed to the stepping rule but shorter than one step.
    pending: f64,
    state: [f64; 2],
    reference: [f64; 2],
    steps: u32,
    stopped: bool,
    energy: Trace,
    angle: Trace,
    reference_angle: Trace,
}

fn model_error(error: MultibodyError) -> LabError {
    LabError::Model(error.to_string())
}

impl TimeSteppingLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice("method", "Stepping rule", &METHODS, 0)
            .range("step", "Step size", "ms", (1.0, 100.0, 1.0), 20.0, true)
            .range(
                "start",
                "Starting angle",
                "°",
                (5.0, 170.0, 5.0),
                60.0,
                true,
            );
        let link = LinkSpec {
            name: "weight".into(),
            parent: None,
            joint: Joint::Revolute { axis: Vector3::z() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: MASS,
            com: Vector3::new(0.0, -LENGTH, 0.0),
            inertia_about_com: Matrix3::zeros(),
        };
        let model =
            Multibody::new(&[link], Vector3::new(0.0, -GRAVITY, 0.0)).map_err(model_error)?;
        let mut lab = Self {
            panel,
            model,
            time: 0.0,
            pending: 0.0,
            state: [0.0; 2],
            reference: [0.0; 2],
            steps: 0,
            stopped: false,
            energy: Trace::new(800),
            angle: Trace::new(800),
            reference_angle: Trace::new(800),
        };
        lab.reset();
        Ok(lab)
    }

    fn acceleration(&self, angle: f64, speed: f64) -> Result<f64, LabError> {
        let qdd = self
            .model
            .forward_dynamics(
                &DVector::from_element(1, angle),
                &DVector::from_element(1, speed),
                &DVector::zeros(1),
                &[],
            )
            .map_err(model_error)?;
        Ok(qdd[0])
    }

    /// Mechanical energy measured from the lowest point of the swing.
    fn energy_of(&self, state: [f64; 2]) -> f64 {
        let (q, qd) = (
            DVector::from_element(1, state[0]),
            DVector::from_element(1, state[1]),
        );
        let kinetic = self.model.kinetic_energy(&q, &qd).unwrap_or(f64::NAN);
        let potential = self.model.potential_energy(&q).unwrap_or(f64::NAN);
        kinetic + potential + MASS * GRAVITY * LENGTH
    }

    fn rk4(&self, state: [f64; 2], h: f64) -> Result<[f64; 2], LabError> {
        let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, LabError> {
            Ok(DVector::from_vec(vec![
                y[1],
                self.acceleration(y[0], y[1])?,
            ]))
        };
        let next = rk4_step(&mut derivative, 0.0, &DVector::from_vec(state.to_vec()), h)?;
        Ok([next[0], next[1]])
    }

    fn step(&self, state: [f64; 2], h: f64) -> Result<[f64; 2], LabError> {
        let [angle, speed] = state;
        match self.panel.get("method") as usize {
            0 => {
                let acceleration = self.acceleration(angle, speed)?;
                Ok([angle + h * speed, speed + h * acceleration])
            }
            1 => {
                let new_speed = speed + h * self.acceleration(angle, speed)?;
                Ok([angle + h * new_speed, new_speed])
            }
            _ => self.rk4(state, h),
        }
    }

    fn record(&mut self) {
        self.energy.push(self.time, self.energy_of(self.state));
        self.angle.push(self.time, self.state[0].to_degrees());
        self.reference_angle
            .push(self.time, self.reference[0].to_degrees());
    }

    fn bob(angle: f64) -> [f64; 3] {
        [LENGTH * angle.sin(), -LENGTH * angle.cos(), 0.0]
    }
}

impl Lab for TimeSteppingLab {
    fn describe(&self) -> Description {
        Description {
            name: "time-stepping".into(),
            title: "Stepping a swinging weight through time".into(),
            summary: "A 2 kg weight on a rigid 0.35 m rod with a frictionless pivot. Nothing \
                      removes or adds energy, so any change in the energy plot is error made \
                      by the stepping rule. The pale weight is a fine-step reference."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                PlotSpec {
                    name: "energy".into(),
                    title: "Mechanical energy".into(),
                    x_label: "time (s)".into(),
                    y_label: "energy (J)".into(),
                },
                PlotSpec {
                    name: "angle".into(),
                    title: "Angle".into(),
                    x_label: "time (s)".into(),
                    y_label: "angle (°)".into(),
                },
            ],
            sources: vec![Source {
                id: "hairer-geometric-2006".into(),
                used_for: "Energy behaviour of explicit, symplectic and Runge–Kutta steps.".into(),
            }],
            camera: Camera {
                target: [0.0, -0.17, 0.0],
                extent: [0.95, 0.6],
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
        let start = self.panel.get("start").to_radians();
        self.time = 0.0;
        self.pending = 0.0;
        self.state = [start, 0.0];
        self.reference = [start, 0.0];
        self.steps = 0;
        self.stopped = false;
        self.energy.clear();
        self.angle.clear();
        self.reference_angle.clear();
        self.record();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.stopped || self.time >= LAST_TIME {
            return Ok(());
        }
        let h = self.panel.get("step") * 1e-3;
        let initial_energy = self.energy_of([self.panel.get("start").to_radians(), 0.0]);
        self.pending += seconds.max(0.0);
        while self.pending >= h && !self.stopped && self.time < LAST_TIME {
            self.state = self.step(self.state, h)?;
            let reference_steps = (h / REFERENCE_STEP).round().max(1.0) as u32;
            let reference_h = h / f64::from(reference_steps);
            for _ in 0..reference_steps {
                self.reference = self.rk4(self.reference, reference_h)?;
            }
            self.pending -= h;
            self.time += h;
            self.steps += 1;
            self.record();
            if self.energy_of(self.state) > RUNAWAY_FACTOR * initial_energy {
                self.stopped = true;
            }
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let initial_energy = self.energy_of([self.panel.get("start").to_radians(), 0.0]);
        let energy = self.energy_of(self.state);
        let [angle, speed] = self.state;
        let bob = Self::bob(angle);
        let ghost = Self::bob(self.reference[0]);
        let tangent = [angle.cos(), angle.sin(), 0.0];
        let speed_along = LENGTH * speed;
        let mut scene = vec![
            Item::Line {
                points: vec![[0.0, 0.0, 0.0], [0.0, -LENGTH * 1.15, 0.0]],
                role: Role::Guide,
            },
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: ghost,
                radius: 0.004,
                role: Role::Reference,
            },
            Item::Sphere {
                center: ghost,
                radius: 0.035,
                role: Role::Reference,
            },
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: bob,
                radius: 0.006,
                role: Role::Bone,
            },
            Item::Sphere {
                center: bob,
                radius: 0.04,
                role: Role::Load,
            },
            Item::Sphere {
                center: [0.0, 0.0, 0.0],
                radius: 0.012,
                role: Role::Guide,
            },
            Item::Label {
                at: [0.0, 0.04, 0.0],
                text: "pivot".into(),
            },
            Item::Arc {
                center: [0.0, 0.0, 0.0],
                start: [0.0, -1.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle,
                radius: 0.1,
                label: format!("{:.0}°", angle.to_degrees()),
            },
        ];
        if speed_along.abs() > 1e-3 {
            scene.push(Item::Arrow {
                from: bob,
                to: [
                    bob[0] + 0.08 * speed_along * tangent[0],
                    bob[1] + 0.08 * speed_along * tangent[1],
                    0.0,
                ],
                role: Role::Velocity,
                label: format!("{:.2} m/s", speed_along.abs()),
            });
        }
        let notice = if self.stopped {
            "Stopped: the energy has grown to six times its starting value. Nothing physical \
             added that energy; the stepping rule did."
                .to_string()
        } else if self.time >= LAST_TIME {
            "The run ends at 20 s. Press Reset to run it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                Readout {
                    label: "Angle".into(),
                    value: angle.to_degrees(),
                    unit: "°".into(),
                },
                Readout {
                    label: "Energy".into(),
                    value: energy,
                    unit: "J".into(),
                },
                Readout {
                    label: "Energy error".into(),
                    value: 100.0 * (energy - initial_energy) / initial_energy,
                    unit: "%".into(),
                },
                Readout {
                    label: "Angle error against the reference".into(),
                    value: (angle - self.reference[0]).to_degrees(),
                    unit: "°".into(),
                },
                Readout {
                    label: "Steps taken".into(),
                    value: f64::from(self.steps),
                    unit: String::new(),
                },
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "energy".into(),
                    series: vec![
                        Series {
                            label: "true energy (constant)".into(),
                            points: vec![
                                [0.0, initial_energy],
                                [self.time.max(1.0), initial_energy],
                            ],
                            kind: SeriesKind::Exact,
                            source: None,
                        },
                        Series {
                            label: METHODS[(self.panel.get("method") as usize).min(2)].into(),
                            points: self.energy.points(),
                            kind: SeriesKind::Model,
                            source: None,
                        },
                    ],
                    cursor: Some([self.time, energy]),
                },
                PlotData {
                    name: "angle".into(),
                    series: vec![
                        Series {
                            label: "fine-step reference".into(),
                            points: self.reference_angle.points(),
                            kind: SeriesKind::Exact,
                            source: None,
                        },
                        Series {
                            label: METHODS[(self.panel.get("method") as usize).min(2)].into(),
                            points: self.angle.points(),
                            kind: SeriesKind::Model,
                            source: None,
                        },
                    ],
                    cursor: Some([self.time, angle.to_degrees()]),
                },
            ],
            notice,
        }
    }
}
