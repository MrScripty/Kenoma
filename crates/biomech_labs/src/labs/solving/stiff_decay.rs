//! One fast decay, `y′ = −λ y`, stepped by an explicit rule and two implicit ones.

use std::convert::Infallible;

use biomech::integrate::{
    amplification, backward_euler_step, euler_step, tr_bdf2_step, ImplicitStepError, Tolerance,
};
use nalgebra::DVector;

use super::{label, line, number, plot_spec, readout, series, source, sphere, Graph, Presses};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Rate of the decay, per second: the value falls to 37 % in 10 ms.
const RATE: f64 = 100.0;
const RULES: [&str; 3] = ["Explicit Euler", "Backward Euler", "TR-BDF2"];
/// A run ends after this many steps.
const LAST_STEP: usize = 40;
/// A run stops early once the computed value passes this size.
const RUNAWAY: f64 = 100.0;
/// How closely the implicit rules solve the equation of each step.
const SOLVE: Tolerance = Tolerance {
    absolute: 1e-9,
    relative: 1e-9,
};
/// Steps shown along the scene's time axis.
const SHOWN_STEPS: f64 = 12.0;
/// Largest size of value the scene's vertical ruler reaches.
const SHOWN_SIZE: f64 = 2.0;
/// Largest step × rate on the amplification plot, and the lowest factor drawn.
const PLOT_REACH: f64 = 20.0;
const PLOT_FLOOR: f64 = -2.0;

pub(crate) struct StiffDecayLab {
    panel: Panel,
    presses: Presses,
    /// The computed value at the start and after each step.
    values: Vec<f64>,
    /// Why the rule could not take its next step, if it could not.
    failure: Option<String>,
}

impl StiffDecayLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .choice("rule", "Stepping rule", &RULES, 0)
            .range("step", "Step size", "ms", (1.0, 200.0, 1.0), 25.0, true);
        let mut lab = Self {
            panel,
            presses: Presses::every(0.2),
            values: Vec::new(),
            failure: None,
        };
        lab.reset();
        lab
    }

    fn rule(&self) -> usize {
        (self.panel.get("rule") as usize).min(RULES.len() - 1)
    }

    /// The chosen step, in seconds.
    fn step_seconds(&self) -> f64 {
        self.panel.get("step") * 1e-3
    }

    /// Step × rate: the one number the behaviour of every rule depends on.
    fn step_times_rate(&self) -> f64 {
        self.step_seconds() * RATE
    }

    fn factor(&self) -> f64 {
        let z = -self.step_times_rate();
        match self.rule() {
            0 => amplification::explicit_euler(z),
            1 => amplification::backward_euler(z),
            _ => amplification::tr_bdf2(z),
        }
    }

    fn current(&self) -> f64 {
        self.values.last().copied().unwrap_or(1.0)
    }

    fn steps(&self) -> usize {
        self.values.len().saturating_sub(1)
    }

    fn time(&self) -> f64 {
        self.steps() as f64 * self.step_seconds()
    }

    fn ran_away(&self) -> bool {
        self.current().abs() > RUNAWAY
    }

    fn finished(&self) -> bool {
        self.ran_away() || self.failure.is_some() || self.steps() >= LAST_STEP
    }

    /// One step of the chosen rule from the value `y`.
    fn step(&self, y: f64) -> Result<f64, String> {
        let mut decay = |_: f64, y: &DVector<f64>| Ok::<_, Infallible>(y * -RATE);
        let (t, h) = (self.time(), self.step_seconds());
        let start = DVector::from_element(1, y);
        let unsolved = |error: ImplicitStepError<Infallible>| error.to_string();
        let next = match self.rule() {
            0 => match euler_step(&mut decay, t, &start, h) {
                Ok(next) => next,
                Err(never) => match never {},
            },
            1 => backward_euler_step(&mut decay, t, &start, h, SOLVE).map_err(unsolved)?,
            _ => tr_bdf2_step(&mut decay, t, &start, h, SOLVE).map_err(unsolved)?,
        };
        Ok(next[0])
    }

    fn graph(&self) -> Graph {
        Graph {
            origin: [-0.6, 0.0],
            scale: [
                1.2 / (SHOWN_STEPS * self.panel.get("step")),
                0.3 / SHOWN_SIZE,
            ],
        }
    }

    fn scene(&self) -> Vec<Item> {
        let graph = self.graph();
        let step_ms = self.panel.get("step");
        let last_ms = SHOWN_STEPS * step_ms;
        let mut scene = graph.axis(true, (0.0, last_ms), 0.0, (12, 4), 0, "ms");
        scene.extend(graph.axis(false, (-SHOWN_SIZE, SHOWN_SIZE), 0.0, (8, 2), 0, ""));
        scene.push(label(graph.at(0.5 * last_ms, -SHOWN_SIZE - 0.55), "time"));
        scene.push(label(
            graph.at(-0.06 * last_ms, SHOWN_SIZE + 0.45),
            "value, as a multiple of its start",
        ));
        // The exact decay.
        let exact = |ms: f64| (-RATE * ms * 1e-3).exp();
        scene.push(line(
            (0..=120)
                .map(|i| {
                    let ms = last_ms * f64::from(i) / 120.0;
                    graph.at(ms, exact(ms))
                })
                .collect(),
            Role::Reference,
        ));
        // The computed values, as far as they stay on the ruler.
        let on_ruler = |value: f64| value.abs() <= SHOWN_SIZE * 1.1;
        let shown: Vec<(usize, f64)> = self
            .values
            .iter()
            .copied()
            .enumerate()
            .take(SHOWN_STEPS as usize + 1)
            .collect();
        let mut run = Vec::new();
        for &(index, value) in &shown {
            if on_ruler(value) {
                let at = graph.at(index as f64 * step_ms, value);
                run.push(at);
                scene.push(sphere(at, 0.012, Role::Load));
            } else {
                // Lead the line off the ruler toward the point that left it.
                run.push(graph.at(index as f64 * step_ms, value.signum() * SHOWN_SIZE * 1.25));
                break;
            }
        }
        if run.len() > 1 {
            scene.push(line(run, Role::Load));
        }
        let (steps, value) = (self.steps(), self.current());
        let now_ms = steps as f64 * step_ms;
        if steps as f64 <= SHOWN_STEPS {
            let text = format!("computed: {}", number(value, 3));
            if on_ruler(value) {
                scene.push(label(
                    graph.at(now_ms + 0.9 * step_ms, value + 0.35 * value.signum()),
                    text,
                ));
            } else {
                scene.push(label(
                    graph.at(now_ms + 0.9 * step_ms, value.signum() * SHOWN_SIZE * 1.45),
                    format!("{text}, off the ruler"),
                ));
            }
            scene.push(sphere(
                graph.at(now_ms, exact(now_ms)),
                0.01,
                Role::Reference,
            ));
        }
        scene.push(label(
            graph.at(0.72 * last_ms, 0.55),
            format!("exact after {steps} steps: {}", number(exact(now_ms), 3)),
        ));
        scene
    }

    fn notice(&self) -> String {
        if let Some(failure) = &self.failure {
            format!("Stopped: {failure}.")
        } else if self.ran_away() {
            format!(
                "Stopped: the computed value has grown past {RUNAWAY:.0} times its start, while \
                 the true value only shrinks. The step is longer than explicit Euler's limit of \
                 2 ÷ λ = {:.0} ms.",
                2e3 / RATE
            )
        } else if self.steps() >= LAST_STEP {
            format!("The run ends after {LAST_STEP} steps. Press Reset to run it again.")
        } else {
            String::new()
        }
    }
}

impl Lab for StiffDecayLab {
    fn describe(&self) -> Description {
        Description {
            name: "stiff-decay".into(),
            title: "One fast decay, three stepping rules".into(),
            summary: "A value that decays toward zero at a rate λ = 100 per second, as a tendon's \
                      force settles toward its balance: y′ = −λ y, starting from 1. The pale curve is \
                      the exact decay. Each press of Step takes one step of the chosen size with \
                      the chosen rule. Nothing else is modelled: one number, one rate."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "value",
                    "The value after each step",
                    "time (ms)",
                    "value (multiple of its start)",
                ),
                plot_spec(
                    "amplification",
                    "What one step multiplies the value by",
                    "step × rate, h λ",
                    "amplification factor",
                ),
            ],
            sources: vec![
                source(
                    "fjordholm-numerical-odes-2022",
                    "The explicit and implicit Euler rules on y′ = λy, their stability \
                     functions 1 + hλ and 1/(1 − hλ), and the step limit 2/|λ| of the explicit \
                     rule (example 2.1 and section 3.1).",
                ),
                source(
                    "hosea-shampine-1996",
                    "The TR-BDF2 rule and its stability function (sections 2 and 6).",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.0, 0.0],
                extent: [1.75, 1.0],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: self.presses.frame_seconds(),
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.presses.clear();
        self.values.clear();
        self.values.push(1.0);
        self.failure = None;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let room = if self.finished() {
            0
        } else {
            (LAST_STEP - self.steps()) as u32
        };
        for _ in 0..self.presses.take(seconds, room) {
            if self.finished() {
                break;
            }
            match self.step(self.current()) {
                Ok(next) => self.values.push(next),
                Err(reason) => self.failure = Some(reason),
            }
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let (hk, factor) = (self.step_times_rate(), self.factor());
        let (time, value) = (self.time(), self.current());
        let step_ms = self.panel.get("step");
        let exact = (-RATE * time).exp();
        let span_ms = (self.steps().max(10) as f64) * step_ms;
        let curve = |f: &dyn Fn(f64) -> f64, floor: f64| -> Vec<[f64; 2]> {
            (0..=200)
                .map(|i| PLOT_REACH * f64::from(i) / 200.0)
                .map(|hk| [hk, f(-hk)])
                .filter(|point| point[1] >= floor)
                .collect()
        };
        Frame {
            time,
            readouts: vec![
                readout("Step × rate, h λ", hk, ""),
                readout("One step multiplies the value by", factor, ""),
                readout("Steps taken", self.steps() as f64, ""),
                readout("Computed value", value, ""),
                readout("Exact value", exact, ""),
                readout("Explicit Euler's step limit, 2 ÷ λ", 2e3 / RATE, "ms"),
            ],
            scene: self.scene(),
            plots: vec![
                PlotData {
                    name: "value".into(),
                    series: vec![
                        series(
                            "exact decay",
                            (0..=100)
                                .map(|i| {
                                    let ms = span_ms * f64::from(i) / 100.0;
                                    [ms, (-RATE * ms * 1e-3).exp()]
                                })
                                .collect(),
                            SeriesKind::Exact,
                        ),
                        series(
                            RULES.get(self.rule()).copied().unwrap_or("rule"),
                            self.values
                                .iter()
                                .enumerate()
                                .map(|(index, value)| [index as f64 * step_ms, *value])
                                .collect(),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: Some([time * 1e3, value]),
                },
                PlotData {
                    name: "amplification".into(),
                    series: vec![
                        series(
                            "exact: e to the power −h λ",
                            curve(&f64::exp, PLOT_FLOOR),
                            SeriesKind::Exact,
                        ),
                        series(
                            "−1: past this the size grows",
                            vec![[0.0, -1.0], [PLOT_REACH, -1.0]],
                            SeriesKind::Exact,
                        ),
                        series(
                            "Explicit Euler",
                            curve(&amplification::explicit_euler, PLOT_FLOOR),
                            SeriesKind::Model,
                        ),
                        series(
                            "Backward Euler",
                            curve(&amplification::backward_euler, PLOT_FLOOR),
                            SeriesKind::Model,
                        ),
                        series(
                            "TR-BDF2",
                            curve(&amplification::tr_bdf2, PLOT_FLOOR),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: (factor >= PLOT_FLOOR).then_some([hk, factor]),
                },
            ],
            notice: self.notice(),
        }
    }
}
