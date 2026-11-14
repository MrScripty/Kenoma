//! A block of active muscle held at a fixed length, one half switched on a
//! hundredth less than the other, stepped through time: how fast the two
//! halves drift apart, and what a time step that is too long does.

use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{plate, Axis, Block};
use super::speed::{
    advance_one_step, between_plates, half_stretches, one_dimensional_pull, pull_over_step,
    rate_block_in_two_halves, rate_law, speed_resistance, static_slope,
};
use super::{
    arrow, dashed_series, label, model_series, plot_spec, readout, ruler_mm, source, LENGTH, SIDE,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Real seconds that one time step takes while the lab plays; one press of
/// Step is one time step.
const PRESS_SECONDS: f64 = 0.15;
/// Most time steps taken in one run.
const MOST_STEPS: usize = 150;
/// Activation of the near half of the block; the far half has less by
/// [`UNEVEN`] of it.
const ACTIVATION: f64 = 1.0;
/// Share by which the far half is switched on less than the near half.
const UNEVEN: f64 = 0.01;
/// The run stops when a time step changes neither half's fibre length by
/// more than this, in optimal lengths.
const SETTLED: f64 = 2.0e-5;
/// Largest unbalanced force accepted on a node of the relaxed block, in newtons.
const FORCE_TOLERANCE: f64 = 1e-6;

/// The block at the end of one time step.
#[derive(Clone, Copy)]
struct Sample {
    /// Simulated time, in seconds.
    time: f64,
    /// Mean fibre length of each half, in optimal lengths.
    near: f64,
    far: f64,
    /// Pull on the plates, in newtons.
    pull: f64,
    /// Steps the search for this shape took, and how many of them had to
    /// use the repaired stiffness.
    search_steps: usize,
    repaired_steps: usize,
}

impl Sample {
    /// Half the difference between the two halves' fibre lengths.
    fn unevenness(&self) -> f64 {
        0.5 * (self.far - self.near)
    }
}

pub(crate) struct FallingSideLab {
    panel: Panel,
    block: Block,
    held: Vec<Held>,
    x: Vec<Vector3<f64>>,
    /// Real time handed to the lab since the last restart, in seconds.
    clock: f64,
    /// The relaxed block, then the block after each time step.
    samples: Vec<Sample>,
    /// Why the run has ended, when it has.
    ended: String,
}

impl FallingSideLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "length",
                "Block length ÷ optimal fibre length",
                "",
                (0.8, 1.5, 0.05),
                1.3,
                true,
            )
            .range("step", "Time step", "ms", (5.0, 200.0, 5.0), 10.0, true);
        let block = rate_block_in_two_halves()?;
        let held = between_plates(&block);
        let x = block.solid.reference().to_vec();
        let mut lab = Self {
            panel,
            block,
            held,
            x,
            clock: 0.0,
            samples: Vec::new(),
            ended: String::new(),
        };
        lab.restart()?;
        Ok(lab)
    }

    fn length_ratio(&self) -> f64 {
        self.panel.get("length")
    }

    /// Length of a time step, in seconds.
    fn time_step(&self) -> f64 {
        1e-3 * self.panel.get("step")
    }

    fn activations() -> [f64; 2] {
        [ACTIVATION, ACTIVATION * (1.0 - UNEVEN)]
    }

    /// The longest time step for which a step of the fibres alone has one
    /// answer, in seconds, at the length set; `None` where any step has.
    fn limit(&self) -> Option<f64> {
        rate_law().critical_time_step(self.length_ratio(), 0.0, ACTIVATION)
    }

    /// The factor by which the two-part model multiplies the unevenness in
    /// one time step, when the step is short enough to have one answer.
    fn model_growth(&self) -> Option<f64> {
        let length = self.length_ratio();
        let scale = 1.0
            + self.time_step() * static_slope(length, ACTIVATION)
                / speed_resistance(length, ACTIVATION);
        (scale > 0.0).then(|| 1.0 / scale)
    }

    /// The relaxed block, evenly stretched between its plates.
    fn restart(&mut self) -> Result<(), LabError> {
        let ratio = self.length_ratio();
        self.clock = 0.0;
        self.ended.clear();
        self.samples.clear();
        self.x = self.block.scaled(ratio, ratio.powf(-0.5));
        let loads = vec![Vector3::zeros(); self.block.node_count()];
        settle_relaxed(&self.block, &mut self.x, &self.held, &loads)?;
        let (near, far) = half_stretches(&self.block, &self.x)?;
        self.samples.push(Sample {
            time: 0.0,
            near,
            far,
            pull: 0.0,
            search_steps: 0,
            repaired_steps: 0,
        });
        Ok(())
    }

    fn steps_taken(&self) -> usize {
        self.samples.len().saturating_sub(1)
    }

    fn last(&self) -> Option<&Sample> {
        self.samples.last()
    }

    /// Takes one time step with both halves switched on.
    fn step_once(&mut self) -> Result<(), LabError> {
        let time_step = self.time_step();
        let start = self.x.clone();
        let activations = Self::activations();
        let report = match advance_one_step(
            &self.block,
            &start,
            &mut self.x,
            &self.held,
            &activations,
            time_step,
        ) {
            Ok(report) => report,
            Err(LabError::Model(reason)) => {
                // The shape the search stopped in balances nothing: keep
                // the last good one and say why the run has ended.
                self.x = start;
                self.ended = format!(
                    "The run has stopped: {reason}. A time step longer than the limit has no \
                     single answer for the search to find."
                );
                return Ok(());
            }
            Err(other) => return Err(other),
        };
        let (near, far) = half_stretches(&self.block, &self.x)?;
        let pull = pull_over_step(&self.block, &start, &self.x, &activations, time_step)?;
        let before = self.last().copied();
        self.samples.push(Sample {
            time: before.map_or(0.0, |sample| sample.time) + time_step,
            near,
            far,
            pull,
            search_steps: report.iterations,
            repaired_steps: report.positive_steps,
        });
        if let Some(before) = before {
            let moved = (near - before.near).abs().max((far - before.far).abs());
            if self.steps_taken() > 3 && moved < SETTLED {
                self.ended = "The block has stopped changing: this is a shape in which every \
                              part balances. Press Reset to run it again."
                    .into();
            }
        }
        if self.ended.is_empty() && self.steps_taken() >= MOST_STEPS {
            self.ended =
                format!("The run ends after {MOST_STEPS} time steps. Press Reset to run it again.");
        }
        Ok(())
    }

    /// Unevenness after each time step as the two-part model gives it:
    /// simulated time in milliseconds against half the difference between
    /// the halves' fibre lengths.
    fn model_unevenness(&self) -> Vec<[f64; 2]> {
        let Some(growth) = self.model_growth() else {
            return Vec::new();
        };
        let length = self.length_ratio();
        let time_step = self.time_step();
        // What the difference in activation adds in one step: half the
        // difference in active stress over the resistance to stretch rate.
        let push =
            time_step * 0.5 * UNEVEN * static_active(length) / speed_resistance(length, ACTIVATION);
        let mut points = vec![[0.0, 0.0]];
        let mut unevenness = 0.0;
        for step in 1..=self.steps_taken().max(1) {
            unevenness = growth * (unevenness + push);
            // The model is for small unevenness only.
            if unevenness.abs() > 0.05 {
                break;
            }
            points.push([1e3 * time_step * step as f64, unevenness]);
        }
        points
    }
}

/// Active stress of fully active fibres held still at `stretch`, per unit
/// of peak stress and of activation.
fn static_active(stretch: f64) -> f64 {
    biomech::muscle::curves::active_force_length(stretch).0
}

fn settle_relaxed(
    block: &Block,
    x: &mut [Vector3<f64>],
    held: &[Held],
    loads: &[Vector3<f64>],
) -> Result<(), LabError> {
    // Both halves relaxed. The block's solid has two activation groups, so
    // the shared helper, which passes one, cannot be used here.
    let options = super::newton_options(FORCE_TOLERANCE, 80);
    let report =
        biomech::tissue::solid::equilibrium(&block.solid, x, held, loads, &[0.0, 0.0], &options)
            .map_err(super::block::model_error)?;
    if report.converged {
        Ok(())
    } else {
        Err(LabError::Model(format!(
            "the search for the relaxed shape stopped after {} steps with {:.2e} N unbalanced",
            report.iterations, report.residual
        )))
    }
}

impl Lab for FallingSideLab {
    fn describe(&self) -> Description {
        Description {
            name: "falling-side-block".into(),
            title: "A stretched, active block losing its even stretch".into(),
            summary: "A block of muscle 40 mm long and 20 mm square, held between two fixed \
                      plates at the length set, relaxed at first. From the first time step on \
                      its near half is fully switched on and its far half one hundredth less. \
                      The fibres feel their own speed, and each press of Step takes one implicit \
                      time step. Beyond optimal length the stronger half shortens and stretches \
                      the weaker one, slowly while the time step is below the limit and all at \
                      once above it. The tissue has no mass, so the only thing that takes time \
                      here is the fibres' dependence on speed; the activation is switched on in \
                      a single step, which a real muscle cannot do."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "lengths",
                    "Fibre length in each half",
                    "time (ms)",
                    "fibre length ÷ optimal length",
                ),
                plot_spec(
                    "unevenness",
                    "Unevenness: half the difference between the halves",
                    "time (ms)",
                    "optimal lengths",
                ),
            ],
            sources: vec![
                source(
                    "degroote2016-supplement",
                    "Active and passive force–length curves and the force–velocity curve of \
                     the fibres.",
                ),
                source(
                    "thelen2003",
                    "Maximum shortening velocity of 10 optimal lengths per second (Table 1), an \
                     assumed value.",
                ),
                source(
                    "blemker2005",
                    "Greatest active fibre stress, 300 kPa (Table 2); fibre force added as a \
                     stress along the fibres.",
                ),
                source(
                    "fjordholm-numerical-odes-2022",
                    "The implicit (backward Euler) step: the rate is taken at the end of the \
                     step.",
                ),
            ],
            camera: Camera {
                target: [0.027, -0.001, 0.0],
                extent: [0.105, 0.07],
                azimuth: 24.0,
                elevation: 16.0,
            },
            frame_seconds: PRESS_SECONDS / 6.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.restart()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        // The settings were balanced once already when they were made, so
        // the search cannot fail here; if it did, the last good shape stays.
        let _ = self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.clock += seconds.max(0.0);
        // The small allowance keeps six frames of a sixth of a step each
        // from falling one rounding error short of a whole step.
        let due = (self.clock / PRESS_SECONDS + 1e-6).floor() as usize;
        while self.steps_taken() < due.min(MOST_STEPS) && self.ended.is_empty() {
            self.step_once()?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let ratio = self.length_ratio();
        let length = ratio * LENGTH;
        let front = 0.5 * SIDE;
        let now = self.last().copied().unwrap_or(Sample {
            time: 0.0,
            near: ratio,
            far: ratio,
            pull: 0.0,
            search_steps: 0,
            repaired_steps: 0,
        });
        let before = self
            .samples
            .len()
            .checked_sub(2)
            .and_then(|index| self.samples.get(index))
            .copied();
        let growth = before
            .filter(|sample| sample.unevenness().abs() > 1e-9)
            .map_or(0.0, |sample| now.unevenness() / sample.unevenness());
        let all: Vec<usize> = (0..self.block.node_count()).collect();
        let half_width = 0.5 * Block::span(&self.x, &all, Axis::Y);
        // Where the middle cross-section of the block is now.
        let middle = Block::mean(&self.x, &self.block.layer(Axis::X, 2)).x;

        let mut scene = vec![
            plate(0.0, -1.0, 0.003, [0.019, 0.019], Role::Bone),
            plate(length, 1.0, 0.003, [0.019, 0.019], Role::Bone),
            self.block.mesh(&self.x, Role::Muscle),
        ];
        scene.extend(self.block.brick_lines(&self.x, Role::Guide));
        scene.extend(self.block.fibre_lines(&self.x, Axis::X, Role::Tendon));
        scene.push(ruler_mm(0.0, 0.065, -0.022, front, 0.005, 4));
        scene.extend([
            // On the front face of each half: its fibres' length.
            label(
                [0.5 * middle, 0.0, front + 0.001],
                format!("near half {:.4}", now.near),
            ),
            label(
                [0.5 * (middle + length), 0.0, front + 0.001],
                format!("far half {:.4}", now.far),
            ),
            label(
                [0.5 * length, half_width + 0.007, 0.0],
                "fibre length ÷ optimal length in each half",
            ),
            label(
                [0.5 * length, -half_width - 0.0045, front],
                format!(
                    "{:.0} ms after switch-on, in steps of {:.0} ms",
                    1e3 * now.time,
                    1e3 * self.time_step()
                ),
            ),
            label([-0.004, 0.024, 0.0], "fixed plate"),
            label([length + 0.004, 0.024, 0.0], "fixed plate"),
        ]);
        if now.pull.abs() > 1e-9 {
            // Outside the far plate, pointing the way the block pulls it.
            let from = length + 0.006 + 0.004 + 0.00008 * now.pull.abs();
            scene.push(arrow(
                [from, 0.0, 0.0],
                [length + 0.006, 0.0, 0.0],
                Role::Force,
                format!("block pulls {:.1} N", now.pull),
            ));
        }

        let mut readouts = vec![
            readout("Time since switch-on", 1e3 * now.time, "ms"),
            readout("Time step", 1e3 * self.time_step(), "ms"),
            readout("Fibre length ÷ optimal, near half", now.near, ""),
            readout("Fibre length ÷ optimal, far half", now.far, ""),
            readout("Unevenness", now.unevenness(), ""),
            readout("Unevenness now ÷ one step ago", growth, ""),
        ];
        if let Some(model) = self.model_growth() {
            readouts.push(readout("The same ratio in the two-part model", model, ""));
        }
        if let Some(limit) = self.limit() {
            readouts.push(readout(
                "Longest time step with a single answer, fibres alone",
                1e3 * limit,
                "ms",
            ));
        }
        readouts.extend([
            readout("Pull on the plates", now.pull, "N"),
            readout(
                "One-dimensional muscle held still at this length",
                one_dimensional_pull(ratio, 0.0, ACTIVATION),
                "N",
            ),
            readout(
                "Steps of the search in the last time step",
                now.search_steps as f64,
                "",
            ),
            readout(
                "Of those, steps that needed the repaired stiffness",
                now.repaired_steps as f64,
                "",
            ),
        ]);

        let series_of = |value: fn(&Sample) -> f64| -> Vec<[f64; 2]> {
            self.samples
                .iter()
                .map(|sample| [1e3 * sample.time, value(sample)])
                .collect()
        };
        let mut unevenness = vec![model_series(
            "the block",
            series_of(|sample| sample.unevenness()),
        )];
        let model = self.model_unevenness();
        if model.len() > 1 {
            unevenness.push(dashed_series("two-part model, for small unevenness", model));
        }
        let notice = if !self.ended.is_empty() {
            self.ended.clone()
        } else if self.limit().is_some_and(|limit| self.time_step() >= limit) {
            "This time step is longer than the limit for the fibres: a step has no single \
             answer, and the search ends wherever its path leads."
                .to_string()
        } else {
            String::new()
        };
        Frame {
            time: now.time,
            readouts,
            scene,
            plots: vec![
                PlotData {
                    name: "lengths".into(),
                    series: vec![
                        model_series("near half, fully switched on", series_of(|s| s.near)),
                        model_series("far half, switched on to 0.99", series_of(|s| s.far)),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "unevenness".into(),
                    series: unevenness,
                    cursor: Some([1e3 * now.time, now.unevenness()]),
                },
            ],
            notice,
        }
    }
}
