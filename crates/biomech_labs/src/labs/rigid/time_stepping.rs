//! A swinging weight advanced by three time-stepping rules, with its energy and its error tracked.

use std::f64::consts::PI;

use biomech::integrate::{euler_step, rk4_step, semi_implicit_euler_step};
use biomech::multibody::Multibody;
use nalgebra::DVector;

use super::{
    failed_frame, hanging_weight, label, model_error, plot_spec, readout, scalar, series, GRAVITY,
    ROD_LENGTH, WEIGHT_MASS,
};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

/// Step of the fine reference solution, in seconds.
const REFERENCE_STEP: f64 = 2.5e-4;
const LAST_TIME: f64 = 20.0;
/// Slack when comparing accumulated times, in seconds.
const TIME_TOLERANCE: f64 = 1e-9;

const METHODS: [&str; 3] = ["Explicit Euler", "Semi-implicit Euler", "Runge–Kutta 4"];
/// Step sizes offered, in milliseconds. Each is double the one before.
const STEPS_MS: [f64; 9] = [2.5, 5.0, 10.0, 20.0, 40.0, 80.0, 160.0, 320.0, 640.0];
const STEP_NAMES: [&str; 9] = [
    "2.5 ms", "5 ms", "10 ms", "20 ms", "40 ms", "80 ms", "160 ms", "320 ms", "640 ms",
];
const DEFAULT_STEP: usize = 3;
/// The time at which the error of different step sizes is compared, in
/// seconds: about half a second, and a whole number of steps for every step
/// size up to 160 ms.
const COMPARISON_TIME: f64 = 0.48;
/// Number of step sizes, counted from the smallest, shown on the error plot.
const PLOTTED_STEPS: usize = 5;

pub(crate) struct TimeSteppingLab {
    panel: Panel,
    model: Multibody,
    time: f64,
    /// Simulated time owed to the stepping rule but shorter than one step.
    pending: f64,
    /// Angle (radians) and angular velocity (radians per second) from the chosen rule.
    state: [f64; 2],
    reference: [f64; 2],
    steps: u32,
    over_the_top: bool,
    comparison: Option<Comparison>,
    energy: Trace,
    angle: Trace,
    reference_angle: Trace,
    phase: Trace,
    reference_phase: Trace,
}

/// Angle errors of the chosen rule at the comparison time, against the fine reference.
struct Comparison {
    /// `[step in ms, size of the error in degrees]` for the plotted step sizes.
    by_step: Vec<[f64; 2]>,
    /// Signed error with the chosen step, in degrees.
    chosen: f64,
    /// Signed error with half the chosen step, in degrees.
    halved: f64,
}

impl TimeSteppingLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice("method", "Stepping rule", &METHODS, 0)
            .choice("step", "Step size", &STEP_NAMES, DEFAULT_STEP)
            .range(
                "start",
                "Starting angle",
                "°",
                (5.0, 170.0, 5.0),
                60.0,
                true,
            );
        let mut lab = Self {
            panel,
            model: hanging_weight(WEIGHT_MASS, ROD_LENGTH)?,
            time: 0.0,
            pending: 0.0,
            state: [0.0; 2],
            reference: [0.0; 2],
            steps: 0,
            over_the_top: false,
            comparison: None,
            energy: Trace::new(800),
            angle: Trace::new(800),
            reference_angle: Trace::new(800),
            phase: Trace::new(800),
            reference_phase: Trace::new(800),
        };
        lab.reset();
        Ok(lab)
    }

    fn method(&self) -> usize {
        (self.panel.get("method") as usize).min(METHODS.len() - 1)
    }

    fn step_index(&self) -> usize {
        (self.panel.get("step") as usize).min(STEPS_MS.len() - 1)
    }

    /// The chosen step size, in seconds.
    fn step_size(&self) -> f64 {
        STEPS_MS[self.step_index()] * 1e-3
    }

    fn acceleration(&self, angle: f64, speed: f64) -> Result<f64, LabError> {
        let qdd = self
            .model
            .forward_dynamics(&scalar(angle), &scalar(speed), &scalar(0.0), &[])
            .map_err(model_error)?;
        Ok(qdd[0])
    }

    /// Mechanical energy measured from the lowest point of the swing.
    fn energy_of(&self, state: [f64; 2]) -> Result<f64, LabError> {
        let (q, qd) = (scalar(state[0]), scalar(state[1]));
        let kinetic = self.model.kinetic_energy(&q, &qd).map_err(model_error)?;
        let potential = self.model.potential_energy(&q).map_err(model_error)?;
        Ok(kinetic + potential + WEIGHT_MASS * GRAVITY * ROD_LENGTH)
    }

    /// One step of size `h` with the rule numbered `method`.
    fn step(&self, method: usize, state: [f64; 2], h: f64) -> Result<[f64; 2], LabError> {
        let mut first_order = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, LabError> {
            Ok(DVector::from_vec(vec![
                y[1],
                self.acceleration(y[0], y[1])?,
            ]))
        };
        match method {
            0 => {
                let next =
                    euler_step(&mut first_order, 0.0, &DVector::from_vec(state.to_vec()), h)?;
                Ok([next[0], next[1]])
            }
            1 => {
                let mut acceleration = |_: f64,
                                        q: &DVector<f64>,
                                        v: &DVector<f64>|
                 -> Result<DVector<f64>, LabError> {
                    Ok(scalar(self.acceleration(q[0], v[0])?))
                };
                let (angle, speed) = semi_implicit_euler_step(
                    &mut acceleration,
                    0.0,
                    &scalar(state[0]),
                    &scalar(state[1]),
                    h,
                )?;
                Ok([angle[0], speed[0]])
            }
            _ => {
                let next = rk4_step(&mut first_order, 0.0, &DVector::from_vec(state.to_vec()), h)?;
                Ok([next[0], next[1]])
            }
        }
    }

    /// Runge–Kutta 4 with the fine reference step, over `duration` seconds.
    fn advance_reference(&self, mut state: [f64; 2], duration: f64) -> Result<[f64; 2], LabError> {
        let steps = (duration / REFERENCE_STEP).round().max(1.0) as u32;
        let h = duration / f64::from(steps);
        for _ in 0..steps {
            state = self.step(2, state, h)?;
        }
        Ok(state)
    }

    /// Number of steps of size `h` that reach the comparison time. The two
    /// largest step sizes overshoot it and are compared at 0.64 s instead.
    fn comparison_steps(h: f64) -> u32 {
        ((COMPARISON_TIME / h - TIME_TOLERANCE).ceil() as u32).max(1)
    }

    /// Angle after `steps` steps of size `h` from rest at `start`, in radians.
    fn angle_after(&self, start: f64, h: f64, steps: u32) -> Result<f64, LabError> {
        let method = self.method();
        let mut state = [start, 0.0];
        for _ in 0..steps {
            state = self.step(method, state, h)?;
        }
        Ok(state[0])
    }

    /// Errors of the chosen rule at the comparison time for each plotted step
    /// size, for the chosen step, and for half the chosen step.
    fn compare(&self) -> Result<Comparison, LabError> {
        let start = self.panel.get("start").to_radians();
        // Each case is (step in seconds, number of steps); the run ends at their product.
        let chosen = self.step_size();
        let chosen_steps = Self::comparison_steps(chosen);
        let mut cases: Vec<(f64, u32)> = STEPS_MS
            .iter()
            .take(PLOTTED_STEPS)
            .map(|ms| (ms * 1e-3, Self::comparison_steps(ms * 1e-3)))
            .collect();
        cases.push((chosen, chosen_steps));
        cases.push((0.5 * chosen, 2 * chosen_steps));

        // One pass of the fine reference through every end time, in order.
        let mut end_times: Vec<f64> = cases.iter().map(|(h, n)| h * f64::from(*n)).collect();
        end_times.sort_by(f64::total_cmp);
        end_times.dedup_by(|a, b| (*a - *b).abs() < TIME_TOLERANCE);
        let mut reference_angles = Vec::with_capacity(end_times.len());
        let (mut state, mut now) = ([start, 0.0], 0.0);
        for &time in &end_times {
            state = self.advance_reference(state, time - now)?;
            now = time;
            reference_angles.push(state[0]);
        }

        let mut errors = Vec::with_capacity(cases.len());
        for (h, steps) in cases {
            let end = h * f64::from(steps);
            let reference = end_times
                .iter()
                .zip(&reference_angles)
                .find(|(time, _)| (*time - end).abs() < TIME_TOLERANCE)
                .map(|(_, angle)| *angle)
                .ok_or_else(|| LabError::Model("a comparison time has no reference".into()))?;
            errors.push((self.angle_after(start, h, steps)? - reference).to_degrees());
        }
        Ok(Comparison {
            by_step: STEPS_MS
                .iter()
                .zip(&errors)
                .take(PLOTTED_STEPS)
                .map(|(ms, error)| [*ms, error.abs()])
                .collect(),
            chosen: errors[PLOTTED_STEPS],
            halved: errors[PLOTTED_STEPS + 1],
        })
    }

    fn record(&mut self) {
        if let Ok(energy) = self.energy_of(self.state) {
            self.energy.push(self.time, energy);
        }
        self.angle.push(self.time, self.state[0].to_degrees());
        self.reference_angle
            .push(self.time, self.reference[0].to_degrees());
        self.phase.push(self.state[0].to_degrees(), self.state[1]);
        self.reference_phase
            .push(self.reference[0].to_degrees(), self.reference[1]);
    }

    /// True when another step would pass the end of the run.
    fn at_the_end(&self) -> bool {
        self.time + self.step_size() > LAST_TIME + TIME_TOLERANCE
    }

    fn bob(angle: f64) -> [f64; 3] {
        [ROD_LENGTH * angle.sin(), -ROD_LENGTH * angle.cos(), 0.0]
    }

    /// The point `distance` metres beyond the weight, along the rod.
    fn beyond(angle: f64, distance: f64) -> [f64; 3] {
        let reach = ROD_LENGTH + distance;
        [reach * angle.sin(), -reach * angle.cos(), 0.0]
    }

    fn scene(&self) -> Vec<Item> {
        let [angle, speed] = self.state;
        let bob = Self::bob(angle);
        let ghost = Self::bob(self.reference[0]);
        let along_path = [angle.cos(), angle.sin()];
        let bob_speed = ROD_LENGTH * speed;
        let mut scene = vec![
            Item::Line {
                points: vec![[0.0, 0.0, 0.0], [0.0, -ROD_LENGTH * 1.15, 0.0]],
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
            label([0.0, 0.04, 0.0], "pivot"),
            label(Self::beyond(angle, 0.085), format!("{WEIGHT_MASS:.0} kg")),
            Item::Arc {
                center: [0.0, 0.0, 0.0],
                start: [0.0, -1.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle,
                radius: 0.1,
                label: format!("{:.0}°", angle.to_degrees()),
            },
        ];
        // The reference is named once it has parted from the stepped weight.
        if (angle - self.reference[0]).abs() * ROD_LENGTH > 0.07 {
            scene.push(label(Self::beyond(self.reference[0], 0.085), "reference"));
        }
        if bob_speed.abs() > 1e-3 {
            scene.push(Item::Arrow {
                from: bob,
                to: [
                    bob[0] + 0.08 * bob_speed * along_path[0],
                    bob[1] + 0.08 * bob_speed * along_path[1],
                    0.0,
                ],
                role: Role::Velocity,
                label: format!("{:.2} m/s", bob_speed.abs()),
            });
        }
        scene
    }

    fn try_frame(&self) -> Result<Frame, LabError> {
        let start = self.panel.get("start").to_radians();
        let initial_energy = self.energy_of([start, 0.0])?;
        let energy = self.energy_of(self.state)?;
        let [angle, speed] = self.state;
        let comparison = self
            .comparison
            .as_ref()
            .ok_or_else(|| LabError::Model("the step sizes could not be compared".into()))?;
        // The readout must stay a number even when halving the step removes the error entirely.
        let improvement = if comparison.halved.abs() > 1e-13 {
            comparison.chosen / comparison.halved
        } else {
            0.0
        };
        let method = METHODS[self.method()];
        let step_index = self.step_index();
        let notice = if self.over_the_top {
            "Stopped: the weight has swung over the top. It was released from rest below that \
             height, so nothing physical could carry it there. The stepping rule added the energy."
        } else if self.at_the_end() {
            "The run ends at 20 s. Press Reset to run it again."
        } else {
            ""
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Angle", angle.to_degrees(), "°"),
                readout("Angular velocity", speed, "rad/s"),
                readout("Energy", energy, "J"),
                readout(
                    "Energy error",
                    100.0 * (energy - initial_energy) / initial_energy,
                    "%",
                ),
                readout(
                    "Angle error against the reference",
                    (angle - self.reference[0]).to_degrees(),
                    "°",
                ),
                readout("Steps taken", f64::from(self.steps), ""),
                readout(
                    "Angle error after about half a second",
                    comparison.chosen,
                    "°",
                ),
                readout("Halving the step divides that error by", improvement, ""),
            ],
            scene: self.scene(),
            plots: vec![
                PlotData {
                    name: "energy".into(),
                    series: vec![
                        series(
                            "true energy (constant)",
                            vec![[0.0, initial_energy], [self.time.max(1.0), initial_energy]],
                            SeriesKind::Exact,
                        ),
                        series(method, self.energy.points(), SeriesKind::Model),
                    ],
                    cursor: Some([self.time, energy]),
                },
                PlotData {
                    name: "angle".into(),
                    series: vec![
                        series(
                            "fine-step reference",
                            self.reference_angle.points(),
                            SeriesKind::Exact,
                        ),
                        series(method, self.angle.points(), SeriesKind::Model),
                    ],
                    cursor: Some([self.time, angle.to_degrees()]),
                },
                PlotData {
                    name: "phase".into(),
                    series: vec![
                        series(
                            "fine-step reference",
                            self.reference_phase.points(),
                            SeriesKind::Exact,
                        ),
                        series(method, self.phase.points(), SeriesKind::Model),
                    ],
                    cursor: Some([angle.to_degrees(), speed]),
                },
                PlotData {
                    name: "step-error".into(),
                    series: vec![series(
                        method,
                        comparison.by_step.clone(),
                        SeriesKind::Model,
                    )],
                    cursor: (step_index < PLOTTED_STEPS)
                        .then(|| [STEPS_MS[step_index], comparison.chosen.abs()]),
                },
            ],
            notice: notice.into(),
        })
    }
}

impl Lab for TimeSteppingLab {
    fn describe(&self) -> Description {
        Description {
            name: "time-stepping".into(),
            title: "Stepping a swinging weight through time".into(),
            summary: "A 2 kg weight on a light rigid 0.35 m rod with a frictionless pivot, \
                      released from rest. Nothing adds or removes energy, so any change in the \
                      energy plot is error made by the stepping rule. The pale weight is a \
                      reference computed with steps of a quarter of a millisecond. Each press \
                      of Step moves time forward 20 ms."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec("energy", "Mechanical energy", "time (s)", "energy (J)"),
                plot_spec("angle", "Angle", "time (s)", "angle (°)"),
                plot_spec(
                    "phase",
                    "Angular velocity against angle",
                    "angle (°)",
                    "angular velocity (rad/s)",
                ),
                plot_spec(
                    "step-error",
                    "Angle error after 0.48 s, for each step size",
                    "step size (ms)",
                    "size of the angle error (°)",
                ),
            ],
            sources: vec![
                Source {
                    id: "hairer-geometric-2006".into(),
                    used_for: "Energy behaviour of explicit, symplectic and Runge–Kutta steps."
                        .into(),
                },
                Source {
                    id: "fjordholm-numerical-odes-2022".into(),
                    used_for: "The explicit Euler, symplectic Euler and fourth-order \
                               Runge–Kutta rules and their order of accuracy."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.0, -0.17, 0.0],
                extent: [0.95, 0.6],
                azimuth: 0.0,
                elevation: 0.0,
            },
            // One press of Step (six frames) is 20 ms: one step at the default step size.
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
        let start = self.panel.get("start").to_radians();
        self.time = 0.0;
        self.pending = 0.0;
        self.state = [start, 0.0];
        self.reference = [start, 0.0];
        self.steps = 0;
        self.over_the_top = false;
        self.comparison = self.compare().ok();
        self.energy.clear();
        self.angle.clear();
        self.reference_angle.clear();
        self.phase.clear();
        self.reference_phase.clear();
        self.record();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.over_the_top || self.at_the_end() {
            return Ok(());
        }
        let h = self.step_size();
        let method = self.method();
        self.pending += seconds.max(0.0);
        while self.pending + TIME_TOLERANCE >= h && !self.over_the_top && !self.at_the_end() {
            self.state = self.step(method, self.state, h)?;
            self.reference = self.advance_reference(self.reference, h)?;
            self.pending -= h;
            self.steps += 1;
            self.time = f64::from(self.steps) * h;
            self.over_the_top = self.state[0].abs() > PI;
            self.record();
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.try_frame()
            .unwrap_or_else(|error| failed_frame(self.time, &error))
    }
}
