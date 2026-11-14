//! A block of active muscle whose far end is moved at a constant speed: its
//! pull at every time step against the force of the one-dimensional muscle
//! at the same length and speed.

use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{plate, Axis, Block};
use super::speed::{
    advance_one_step, between_plates, half_stretches, one_dimensional_pull, pull_over_step,
    rate_block, strongest, MAX_SHORTENING_VELOCITY,
};
use super::{
    arrow, dashed_series, label, model_series, plot_spec, readout, ruler_mm, sample, settle,
    source, LENGTH, SIDE,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Real seconds that one time step takes while the lab plays; one press of
/// Step is one time step.
const PRESS_SECONDS: f64 = 0.3;
/// Length of a time step, in seconds.
const TIME_STEP: f64 = 0.01;
/// Time steps the plate takes to bring the block to its optimal length, and
/// as many again beyond it.
const STEPS_TO_OPTIMAL: usize = 4;
/// Time steps for which the block is held still and switched on before the
/// plate starts to move, so that the switch-on plays no part in the run.
const HOLD_STEPS: usize = 3;
/// Largest unbalanced force accepted on a node of the relaxed block, in newtons.
const FORCE_TOLERANCE: f64 = 1e-6;
/// Speeds at which the block's pull at optimal length is worked out for the
/// plot, as fractions of the greatest shortening velocity.
const SWEEP: [f64; 9] = [-0.6, -0.45, -0.3, -0.15, 0.0, 0.15, 0.3, 0.45, 0.6];
/// Time steps the plate takes to reach the optimal length in those runs.
const SWEEP_STEPS: usize = 2;

/// The block at the end of one time step.
#[derive(Clone, Copy)]
struct Sample {
    /// Block length divided by the fibres' optimal length.
    length: f64,
    /// Fibre velocity over the step, divided by the greatest shortening velocity.
    velocity: f64,
    /// Pull on the plates, in newtons.
    pull: f64,
}

pub(crate) struct ShorteningLab {
    panel: Panel,
    block: Block,
    held: Vec<Held>,
    x: Vec<Vector3<f64>>,
    /// Real time handed to the lab since the last restart, in seconds.
    clock: f64,
    /// The block held still, then after each step of the plate.
    samples: Vec<Sample>,
    /// Pull at optimal length for each speed of [`SWEEP`], at the activation
    /// in `sweep_activation`.
    sweep: Vec<[f64; 2]>,
    sweep_activation: f64,
}

impl ShorteningLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "velocity",
                "Fibre velocity ÷ greatest shortening velocity (negative: shortening)",
                "",
                (-0.6, 0.6, 0.05),
                -0.25,
                true,
            )
            .range("activation", "Activation", "", (0.2, 1.0, 0.1), 1.0, true);
        let block = rate_block()?;
        let held = between_plates(&block);
        let x = block.solid.reference().to_vec();
        let mut lab = Self {
            panel,
            block,
            held,
            x,
            clock: 0.0,
            samples: Vec::new(),
            sweep: Vec::new(),
            sweep_activation: f64::NAN,
        };
        lab.restart()?;
        Ok(lab)
    }

    fn velocity(&self) -> f64 {
        self.panel.get("velocity")
    }

    fn activation(&self) -> f64 {
        self.panel.get("activation")
    }

    /// Change of the block's length ratio in one time step at fibre
    /// velocity `velocity`.
    fn change_per_step(velocity: f64) -> f64 {
        velocity * MAX_SHORTENING_VELOCITY * TIME_STEP
    }

    /// The block relaxed at length ratio `ratio`, then held there for a few
    /// time steps at `activation`: its shape, and its pull once it has
    /// settled.
    fn held_still(
        &self,
        ratio: f64,
        activation: f64,
    ) -> Result<(Vec<Vector3<f64>>, f64), LabError> {
        let mut x = self.block.scaled(ratio, ratio.powf(-0.5));
        let loads = vec![Vector3::zeros(); self.block.node_count()];
        settle(
            &self.block,
            &mut x,
            &self.held,
            &loads,
            0.0,
            FORCE_TOLERANCE,
        )?;
        let mut pull = 0.0;
        for _ in 0..HOLD_STEPS {
            let start = x.clone();
            advance_one_step(
                &self.block,
                &start,
                &mut x,
                &self.held,
                &[activation],
                TIME_STEP,
            )?;
            pull = pull_over_step(&self.block, &start, &x, &[activation], TIME_STEP)?;
        }
        Ok((x, pull))
    }

    /// Moves the far plate through one time step at fibre velocity
    /// `velocity`, from length ratio `from`. Returns the pull at the end.
    fn move_plate(
        &self,
        x: &mut [Vector3<f64>],
        from: f64,
        velocity: f64,
        activation: f64,
    ) -> Result<f64, LabError> {
        let to = from + Self::change_per_step(velocity);
        let start = x.to_vec();
        // First guess: the block drawn out to its new length at constant
        // volume. The end faces are then where the plates hold them.
        let (along, across) = (to / from, (from / to).sqrt());
        for p in x.iter_mut() {
            *p = Vector3::new(along * p.x, across * p.y, across * p.z);
        }
        advance_one_step(&self.block, &start, x, &self.held, &[activation], TIME_STEP)?;
        pull_over_step(&self.block, &start, x, &[activation], TIME_STEP)
    }

    /// The block's pull as it passes its optimal length, for each speed of
    /// the sweep.
    fn sweep_at(&self, activation: f64) -> Result<Vec<[f64; 2]>, LabError> {
        let mut points = Vec::with_capacity(SWEEP.len());
        for velocity in SWEEP {
            let mut ratio = 1.0 - SWEEP_STEPS as f64 * Self::change_per_step(velocity);
            let (mut x, mut pull) = self.held_still(ratio, activation)?;
            for _ in 0..SWEEP_STEPS {
                pull = self.move_plate(&mut x, ratio, velocity, activation)?;
                ratio += Self::change_per_step(velocity);
            }
            points.push([velocity, pull]);
        }
        Ok(points)
    }

    /// The block held still, switched on, at the length from which the
    /// plate will bring it to its optimal length in [`STEPS_TO_OPTIMAL`]
    /// steps.
    fn restart(&mut self) -> Result<(), LabError> {
        let (velocity, activation) = (self.velocity(), self.activation());
        self.clock = 0.0;
        self.samples.clear();
        let ratio = 1.0 - STEPS_TO_OPTIMAL as f64 * Self::change_per_step(velocity);
        let (x, pull) = self.held_still(ratio, activation)?;
        self.x = x;
        self.samples.push(Sample {
            length: ratio,
            velocity: 0.0,
            pull,
        });
        if self.sweep_activation != activation {
            self.sweep = self.sweep_at(activation)?;
            self.sweep_activation = activation;
        }
        Ok(())
    }

    fn steps_taken(&self) -> usize {
        self.samples.len().saturating_sub(1)
    }

    fn finished(&self) -> bool {
        self.steps_taken() >= 2 * STEPS_TO_OPTIMAL
    }

    fn step_once(&mut self) -> Result<(), LabError> {
        let (velocity, activation) = (self.velocity(), self.activation());
        let from = self.samples.last().map_or(1.0, |sample| sample.length);
        let mut x = self.x.clone();
        let pull = self.move_plate(&mut x, from, velocity, activation)?;
        self.x = x;
        self.samples.push(Sample {
            length: from + Self::change_per_step(velocity),
            velocity,
            pull,
        });
        Ok(())
    }
}

impl Lab for ShorteningLab {
    fn describe(&self) -> Description {
        Description {
            name: "shortening-block".into(),
            title: "A block moved at a constant speed".into(),
            summary: "A block of muscle 40 mm long and 20 mm square between two plates, held \
                      still and switched on. Each press of Step is one time step of 10 ms, in \
                      which the far plate moves at the speed set; the fourth step brings the \
                      block to its optimal length, shown by the thin outline. Every brick of \
                      the block works out its own fibre speed from its change of stretch over \
                      the step. The dashed curves are the one-dimensional muscle at the same \
                      length, speed and activation, with the small pull of the ground substance \
                      added. The tissue has no mass, and the block is stretched evenly, which a \
                      whole muscle is not."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "run",
                    "Pull during this run",
                    "block length ÷ optimal fibre length",
                    "pull (N)",
                ),
                plot_spec(
                    "curve",
                    "Pull at optimal length against speed",
                    "fibre velocity ÷ greatest shortening velocity",
                    "pull (N)",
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
                    "eby2015",
                    "Shear modulus of relaxed biceps muscle, 5.2 kPa at a right-angled elbow \
                     in adults aged 20 to 29 (Table 1), rounded to 5 kPa.",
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
        while self.steps_taken() < due && !self.finished() {
            self.step_once()?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let (velocity, activation) = (self.velocity(), self.activation());
        let now = self.samples.last().copied().unwrap_or(Sample {
            length: 1.0,
            velocity: 0.0,
            pull: 0.0,
        });
        let length = now.length * LENGTH;
        let front = 0.5 * SIDE;
        let expected = one_dimensional_pull(now.length, now.velocity, activation);
        let all: Vec<usize> = (0..self.block.node_count()).collect();
        let half_width = 0.5 * Block::span(&self.x, &all, Axis::Y);
        let fibres = half_stretches(&self.block, &self.x)
            .map_or(now.length, |(near, far)| 0.5 * (near + far));
        // Speed of the far plate, in millimetres per second.
        let plate_speed = 1e3 * now.velocity * MAX_SHORTENING_VELOCITY * LENGTH;

        let mut scene = vec![
            plate(0.0, -1.0, 0.003, [0.019, 0.019], Role::Bone),
            plate(length, 1.0, 0.003, [0.019, 0.019], Role::Bone),
            self.block.mesh(&self.x, Role::Muscle),
        ];
        scene.extend(self.block.brick_lines(&self.x, Role::Guide));
        scene.extend(self.block.fibre_lines(&self.x, Axis::X, Role::Tendon));
        scene.extend(self.block.outline(|p| *p, Role::Reference));
        scene.push(ruler_mm(0.0, 0.055, -0.022, front, 0.005, 2));
        scene.extend([
            label([-0.004, 0.024, 0.0], "fixed plate"),
            // On the block's front face: its length.
            label(
                [0.4 * length, 0.0, front + 0.001],
                format!("{:.1} mm: {:.3} of optimal", 1e3 * length, now.length),
            ),
            label(
                [0.5 * length, -half_width - 0.0045, front],
                format!("step {} of {}", self.steps_taken(), 2 * STEPS_TO_OPTIMAL),
            ),
            label(
                [0.5 * LENGTH, 0.5 * SIDE + 0.0065, -0.5 * SIDE],
                "thin outline: fibres at optimal length",
            ),
        ]);
        // Both arrows stand outside the moving plate: the pull of the block
        // on it, and the way it moves.
        let outside = length + 0.006;
        let pull_length = 0.004 + 0.00006 * now.pull.abs();
        scene.push(arrow(
            [outside + pull_length, -0.005, 0.0],
            [outside, -0.005, 0.0],
            Role::Force,
            format!("block pulls {:.1} N", now.pull),
        ));
        if plate_speed.abs() > 1e-9 {
            let run = 0.004 + 0.00003 * plate_speed.abs();
            let (from, to) = if plate_speed < 0.0 {
                (outside + run, outside)
            } else {
                (outside, outside + run)
            };
            scene.push(arrow(
                [from, 0.011, 0.0],
                [to, 0.011, 0.0],
                Role::Velocity,
                format!("plate moves {:.0} mm/s", plate_speed.abs()),
            ));
        }

        let run: Vec<[f64; 2]> = self
            .samples
            .iter()
            .map(|sample| [sample.length, sample.pull])
            .collect();
        let reach = STEPS_TO_OPTIMAL as f64 * Self::change_per_step(velocity).abs();
        let one_dimensional_run = if reach > 0.0 {
            sample(1.0 - reach, 1.0 + reach, 40, |ratio| {
                one_dimensional_pull(ratio, velocity, activation)
            })
        } else {
            vec![[1.0, one_dimensional_pull(1.0, 0.0, activation)]]
        };
        // The block's pull as it passed its optimal length in this run.
        let at_optimal = self.samples.get(STEPS_TO_OPTIMAL).map(|sample| sample.pull);
        let notice = if self.finished() {
            "The plate has taken its eight steps. Press Reset to run it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: TIME_STEP * self.steps_taken() as f64,
            readouts: vec![
                readout("Time step", 1e3 * TIME_STEP, "ms"),
                readout("Steps taken by the plate", self.steps_taken() as f64, ""),
                readout(
                    "Fibre velocity ÷ greatest shortening velocity",
                    now.velocity,
                    "",
                ),
                readout("Speed of the far plate", plate_speed, "mm/s"),
                readout("Block length ÷ optimal fibre length", now.length, ""),
                readout("Mean fibre length in the bricks ÷ optimal", fibres, ""),
                readout("Pull of the block", now.pull, "N"),
                readout(
                    "One-dimensional muscle at this length and speed",
                    expected,
                    "N",
                ),
                readout(
                    "Block minus one-dimensional muscle",
                    now.pull - expected,
                    "N",
                ),
                readout(
                    "That difference ÷ maximum isometric force",
                    100.0 * (now.pull - expected) / strongest(),
                    "%",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "run".into(),
                    series: vec![
                        model_series("the block: held still, then after each time step", run),
                        dashed_series(
                            "one-dimensional muscle at the speed set",
                            one_dimensional_run,
                        ),
                    ],
                    cursor: Some([now.length, now.pull]),
                },
                PlotData {
                    name: "curve".into(),
                    series: vec![
                        model_series(
                            "the block, two steps after the plate starts",
                            self.sweep.clone(),
                        ),
                        dashed_series(
                            "one-dimensional muscle at optimal length",
                            sample(-0.6, 0.6, 60, |speed| {
                                one_dimensional_pull(1.0, speed, activation)
                            }),
                        ),
                    ],
                    cursor: at_optimal.map(|pull| [velocity, pull]),
                },
            ],
            notice,
        }
    }
}
