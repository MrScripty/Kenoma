//! An excitation pulse and the activation that lags behind it.

use std::convert::Infallible;

use biomech::integrate::rk4_step;
use biomech::muscle::activation::activation_rate;
use nalgebra::DVector;

use super::support::{
    arrow, bar, dashed_series, label, model_series, plot_spec, readout, ruler, source,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Excitation outside the pulse, and the activation the run starts from.
const RESTING: f64 = 0.01;
const PULSE_START: f64 = 0.05;
const WINDOW: f64 = 1.0;
/// Integration step, in seconds.
const STEP: f64 = 5e-4;
/// Smoothing constants offered: a sharp switch, and the published value.
const BLENDS: [f64; 2] = [10.0, 0.1];
/// Smoothing so large that the two rates do not blend at all.
const UNBLENDED: f64 = 1e9;
/// Simulated seconds per second of viewing in slow motion.
const SLOW_MOTION: f64 = 0.1;

pub(crate) struct ActivationLab {
    panel: Panel,
    time: f64,
    /// Activation every [`STEP`] seconds across the window.
    activation: Vec<f64>,
    unblended: Vec<f64>,
    rise_half_time: f64,
    fall_half_time: f64,
}

fn rk4(a: f64, excitation: f64, times: (f64, f64), smoothing: f64, h: f64) -> f64 {
    let mut rate = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> {
        Ok(DVector::from_element(
            1,
            activation_rate(y[0], excitation, times.0, times.1, smoothing),
        ))
    };
    match rk4_step(&mut rate, 0.0, &DVector::from_element(1, a), h) {
        Ok(next) => next[0],
        Err(never) => match never {},
    }
}

impl ActivationLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "level",
                "Excitation during the pulse",
                "",
                (0.05, 1.0, 0.05),
                1.0,
                true,
            )
            .range(
                "duration",
                "Pulse length",
                "ms",
                (20.0, 600.0, 10.0),
                300.0,
                true,
            )
            .range(
                "rise",
                "Activation time constant",
                "ms",
                (5.0, 50.0, 1.0),
                15.0,
                true,
            )
            .range(
                "fall",
                "Deactivation time constant",
                "ms",
                (10.0, 150.0, 5.0),
                60.0,
                true,
            )
            .choice(
                "blend",
                "Switch between the two rates",
                &["Sharp (b = 10)", "Blended, as published (b = 0.1)"],
                0,
            )
            .choice(
                "playback",
                "Playback",
                &["10 times slower than life", "Life speed"],
                0,
            );
        let mut lab = Self {
            panel,
            time: 0.0,
            activation: Vec::new(),
            unblended: Vec::new(),
            rise_half_time: 0.0,
            fall_half_time: 0.0,
        };
        lab.reset();
        lab
    }

    fn times(&self) -> (f64, f64) {
        (1e-3 * self.panel.get("rise"), 1e-3 * self.panel.get("fall"))
    }

    fn smoothing(&self) -> f64 {
        BLENDS[(self.panel.get("blend") as usize).min(1)]
    }

    fn excitation_at(&self, time: f64) -> f64 {
        let end = PULSE_START + 1e-3 * self.panel.get("duration");
        if (PULSE_START..end).contains(&time) {
            self.panel.get("level")
        } else {
            RESTING
        }
    }

    fn trajectory(&self, smoothing: f64) -> Vec<f64> {
        let steps = (WINDOW / STEP).round() as usize;
        let mut samples = Vec::with_capacity(steps + 1);
        let mut a = RESTING;
        samples.push(a);
        for index in 0..steps {
            // The pulse edges fall on step boundaries, so the excitation is
            // constant within each step.
            let excitation = self.excitation_at((index as f64 + 0.5) * STEP);
            a = rk4(a, excitation, self.times(), smoothing, STEP);
            samples.push(a);
        }
        samples
    }

    /// Time for activation to move from `from` to `target` under a constant excitation.
    fn time_to_reach(&self, from: f64, target: f64, excitation: f64) -> f64 {
        let h = 5e-5;
        let (mut a, mut time) = (from, 0.0);
        let rising = target > from;
        while (rising && a < target) || (!rising && a > target) {
            let next = rk4(a, excitation, self.times(), self.smoothing(), h);
            if (rising && next >= target) || (!rising && next <= target) {
                // Finish the last step by straight-line interpolation.
                return time + h * (target - a) / (next - a);
            }
            a = next;
            time += h;
            if time > 5.0 {
                break;
            }
        }
        time
    }

    fn activation_at(&self, samples: &[f64], time: f64) -> f64 {
        let position = (time / STEP).clamp(0.0, (samples.len().saturating_sub(1)) as f64);
        let index = position.floor() as usize;
        let lower = samples.get(index).copied().unwrap_or(RESTING);
        let upper = samples.get(index + 1).copied().unwrap_or(lower);
        lower + (upper - lower) * (position - index as f64)
    }
}

impl Lab for ActivationLab {
    fn describe(&self) -> Description {
        Description {
            name: "activation".into(),
            title: "Excitation and the activation that follows it".into(),
            summary: "A pulse of excitation and the activation it produces in the simulator's \
                      first-order model. The model has one number for the whole muscle: it \
                      leaves out fatigue, the recruitment of motor units one by one, and any \
                      memory of earlier contractions."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "activation",
                "Excitation and activation",
                "time (ms)",
                "level (0 to 1)",
            )],
            sources: vec![
                source(
                    "degroote2016-paper",
                    "Activation equation with its smooth blend and the constants 15 ms, 60 ms, b = 0.1; b = 10 is the value the OpenSim 4.6 version of this model recommends.",
                ),
                source(
                    "thelen2003",
                    "The two-rate form and its scaling with the activation level.",
                ),
            ],
            camera: Camera {
                target: [0.5, 0.125, 0.0],
                extent: [1.3, 0.58],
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
        self.time = 0.0;
        self.activation = self.trajectory(self.smoothing());
        self.unblended = self.trajectory(UNBLENDED);
        let level = self.panel.get("level");
        self.rise_half_time = self.time_to_reach(RESTING, 0.5 * level, level);
        self.fall_half_time = self.time_to_reach(level, 0.5 * level, RESTING);
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let scale = if self.panel.get("playback") < 0.5 {
            SLOW_MOTION
        } else {
            1.0
        };
        self.time = (self.time + scale * seconds.max(0.0)).min(WINDOW);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let excitation = self.excitation_at(self.time);
        let activation = self.activation_at(&self.activation, self.time);
        let (rise, fall) = self.times();
        let rate = activation_rate(activation, excitation, rise, fall, self.smoothing());
        let pulse_end = PULSE_START + 1e-3 * self.panel.get("duration");
        let level = self.panel.get("level");

        let mut scene = vec![
            ruler(0.0, 1.0, -0.05, (10, 2), (0.0, 1.0), ""),
            bar(0.0, excitation, 0.27, 0.0, [0.028, 0.028], Role::Load),
            label(
                [0.5, 0.34, 0.0],
                format!("excitation {excitation:.2} (signal from the nerve)"),
            ),
            bar(0.0, activation, 0.1, 0.0, [0.028, 0.028], Role::Muscle),
            label(
                [0.5, 0.03, 0.0],
                format!("activation {activation:.2} (share of the fibre's force switched on)"),
            ),
        ];
        if rate.abs() > 0.5 {
            scene.push(arrow(
                [activation, 0.1, 0.0],
                [activation + 0.003 * rate, 0.1, 0.0],
                Role::Velocity,
                format!(
                    "{} {:.1} per second",
                    if rate > 0.0 { "rising" } else { "falling" },
                    rate.abs()
                ),
            ));
        }
        let thinned = |samples: &[f64]| -> Vec<[f64; 2]> {
            samples
                .iter()
                .enumerate()
                .step_by(4)
                .map(|(index, a)| [1e3 * STEP * index as f64, *a])
                .collect()
        };
        let notice = if self.time >= WINDOW {
            "The recording ends after one second. Press Reset to run it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Time", 1e3 * self.time, "ms"),
                readout("Excitation", excitation, ""),
                readout("Activation", activation, ""),
                readout("Rate of change of activation", rate, "per second"),
                readout(
                    "Switch-on: time to reach half the pulse level",
                    1e3 * self.rise_half_time,
                    "ms",
                ),
                readout(
                    "Switch-off: time to fall back to half",
                    1e3 * self.fall_half_time,
                    "ms",
                ),
            ],
            scene,
            plots: vec![PlotData {
                name: "activation".into(),
                series: vec![
                    model_series(
                        "excitation",
                        vec![
                            [0.0, RESTING],
                            [1e3 * PULSE_START, RESTING],
                            [1e3 * PULSE_START, level],
                            [1e3 * pulse_end, level],
                            [1e3 * pulse_end, RESTING],
                            [1e3 * WINDOW, RESTING],
                        ],
                    ),
                    model_series("activation", thinned(&self.activation)),
                    dashed_series(
                        "two separate rates, no blending",
                        thinned(&self.unblended),
                        None,
                    ),
                ],
                cursor: Some([1e3 * self.time, activation]),
            }],
            notice,
        }
    }
}
