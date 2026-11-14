//! The search for the balanced shape of a block of muscle, one Newton step
//! at a time, with the potential energy and the unbalanced force after each.

use biomech::tissue::solid::equilibrium;
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{model_error, plate, point, Axis, Block};
use super::{
    arrow, block_size, dashed_series, label, model_series, muscle, newton_options, plot_spec,
    readout, ruler_mm, settle, source, upright_ruler_mm, BRICKS, LENGTH, MUSCLE_BULK_MODULUS, SIDE,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Seconds of lab time for each step of the search.
const STEP_SECONDS: f64 = 0.5;
/// The search stops when no node has more than this unbalanced, in newtons.
const FORCE_TOLERANCE: f64 = 1e-6;
/// Most steps the lab will take before it stops and says so.
const MOST_STEPS: usize = 60;
/// Length of the arrow drawn for the largest unbalanced force met so far, in metres.
const LONGEST_ARROW: f64 = 0.012;

/// The search after some number of steps.
#[derive(Clone, Copy)]
struct Stage {
    /// Stored energy minus the weight times the distance it has been pulled, in joules.
    potential: f64,
    /// Largest unbalanced force on any free coordinate, in newtons.
    residual: f64,
}

pub(crate) struct NewtonLab {
    panel: Panel,
    time: f64,
    block: Block,
    held: Vec<Held>,
    x: Vec<Vector3<f64>>,
    /// The search at the start and after each step taken.
    history: Vec<Stage>,
    /// Unbalanced force on each node in the shape `x`, in newtons.
    unbalanced: Vec<Vector3<f64>>,
    volume_ratio: f64,
}

impl NewtonLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range("activation", "Activation", "", (0.05, 1.0, 0.05), 0.2, true)
            // Under less than 4 N the fully active fibres would shorten below
            // half their optimal length, where the search cannot reach a
            // millionth of a newton (see the weight of the volume lab).
            .range("weight", "Weight", "N", (4.0, 24.0, 1.0), 12.0, true)
            .choice(
                "start",
                "The search starts from",
                &[
                    "Relaxed block under the weight",
                    "Optimal length, not yet loaded",
                ],
                0,
            );
        let block = Block::new(
            block_size(),
            BRICKS,
            muscle(MUSCLE_BULK_MODULUS),
            Vector3::x(),
        )?;
        let mut held = block.centred();
        for node in block.end(false) {
            if let Some(flags) = held.get_mut(node) {
                flags[0] = true;
            }
        }
        let x = block.solid.reference().to_vec();
        let mut lab = Self {
            panel,
            time: 0.0,
            block,
            held,
            x,
            history: Vec::new(),
            unbalanced: Vec::new(),
            volume_ratio: 1.0,
        };
        lab.restart()?;
        Ok(lab)
    }

    fn activation(&self) -> f64 {
        self.panel.get("activation")
    }

    fn loads(&self) -> Vec<Vector3<f64>> {
        self.block
            .end_load(Vector3::new(self.panel.get("weight"), 0.0, 0.0))
    }

    fn balanced(&self) -> bool {
        self.history
            .last()
            .is_some_and(|stage| stage.residual <= FORCE_TOLERANCE)
    }

    /// Takes `steps` Newton steps from the shape in `x` and records where the
    /// search then stands. With no steps it only measures the shape.
    fn search(&mut self, steps: usize) -> Result<(), LabError> {
        let loads = self.loads();
        let activation = [self.activation()];
        let options = newton_options(FORCE_TOLERANCE, steps);
        let report = equilibrium(
            &self.block.solid,
            &mut self.x,
            &self.held,
            &loads,
            &activation,
            &options,
        )
        .map_err(model_error)?;
        let state = self
            .block
            .solid
            .assemble(&self.x, &activation, None)
            .map_err(model_error)?;
        let work: f64 = self.x.iter().zip(&loads).map(|(p, load)| p.dot(load)).sum();
        self.unbalanced = state
            .gradient
            .iter()
            .zip(&loads)
            .zip(&self.held)
            .map(|((gradient, load), flags)| {
                // The tissue pushes a node with minus the gradient of its
                // energy; a held coordinate is balanced by its support.
                let mut force = load - gradient;
                for (axis, &fixed) in flags.iter().enumerate() {
                    if fixed {
                        force[axis] = 0.0;
                    }
                }
                force
            })
            .collect();
        self.volume_ratio = state.total_volume_ratio;
        self.history.push(Stage {
            potential: report.energy - work,
            residual: report.residual,
        });
        Ok(())
    }

    /// Puts the block in the shape the search starts from and measures it.
    fn restart(&mut self) -> Result<(), LabError> {
        self.time = 0.0;
        self.history.clear();
        self.x = self.block.solid.reference().to_vec();
        if self.panel.get("start") < 0.5 {
            let loads = self.loads();
            settle(
                &self.block,
                &mut self.x,
                &self.held,
                &loads,
                0.0,
                FORCE_TOLERANCE,
            )?;
        }
        self.search(0)
    }

    fn steps_taken(&self) -> usize {
        self.history.len().saturating_sub(1)
    }
}

impl Lab for NewtonLab {
    fn describe(&self) -> Description {
        Description {
            name: "newton-steps".into(),
            title: "Newton's method finds the balanced shape".into(),
            summary: "The block of muscle of the earlier laboratories, with a weight pulling \
                      on its right end. The pale lines are its fibres and the thin outline is \
                      the block with them at their optimal length. The fibres are switched \
                      on to the activation set, \
                      and the simulator searches for the shape in which every node is in \
                      balance. Each press of Step is one step of Newton's method; Play takes \
                      two a second. The arrows are the unbalanced forces on the nodes, with \
                      the largest met so far in the search drawn 12 mm long. The shapes on the way are trial shapes, not \
                      a motion: the block has no mass here and no time passes for it."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "potential",
                    "Potential energy after each step",
                    "steps taken",
                    "potential energy (mJ)",
                ),
                plot_spec(
                    "residual",
                    "Largest unbalanced force after each step",
                    "steps taken",
                    "force in newtons, as a power of ten",
                ),
            ],
            sources: vec![
                source(
                    "boyd-vandenberghe-2004",
                    "Newton's method with a backtracking line search, and its two phases: \
                     shortened steps first, then full steps that double the number of \
                     correct digits (sections 9.2 and 9.5).",
                ),
                source(
                    "blemker2005",
                    "Bulk modulus of muscle tissue, 10 MPa, and greatest active fibre \
                     stress, 300 kPa (Table 2).",
                ),
                source(
                    "eby2015",
                    "Shear modulus of relaxed biceps muscle, 5.2 kPa (Table 1), rounded to \
                     5 kPa.",
                ),
            ],
            camera: Camera {
                target: [0.026, -0.002, 0.0],
                extent: [0.11, 0.072],
                azimuth: 24.0,
                elevation: 16.0,
            },
            frame_seconds: STEP_SECONDS / 6.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.restart()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        // The starting shape was found when the settings were made; if the
        // search for it failed now, the last good shape would stay on show.
        let _ = self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        // The small allowance keeps six frames of a twelfth of a step each
        // from falling one rounding error short of a whole step.
        let due = (self.time / STEP_SECONDS + 1e-6).floor() as usize;
        while self.steps_taken() < due.min(MOST_STEPS) && !self.balanced() {
            self.search(1)?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let steps = self.steps_taken();
        let first = self.history.first().copied();
        let last = self.history.last().copied();
        let residual = last.map_or(0.0, |stage| stage.residual);
        let potential = last.map_or(0.0, |stage| stage.potential);
        let all: Vec<usize> = (0..self.block.node_count()).collect();
        let length = Block::mean(&self.x, &self.block.end(true)).x;
        let width = Block::span(&self.x, &all, Axis::Y);
        let front = 0.5 * SIDE;

        let mut scene = vec![
            plate(0.0, -1.0, 0.003, [0.019, 0.019], Role::Bone),
            self.block.mesh(&self.x, Role::Muscle),
        ];
        scene.extend(self.block.brick_lines(&self.x, Role::Guide));
        scene.extend(self.block.fibre_lines(&self.x, Axis::X, Role::Tendon));
        scene.extend(self.block.outline(|p| *p, Role::Reference));
        scene.push(ruler_mm(0.0, 0.06, -0.022, front, 0.005, 2));
        scene.extend(upright_ruler_mm(-0.012, -0.02, 0.02, front, 0.005, 2));
        // The largest unbalanced force met so far in the search is drawn
        // `LONGEST_ARROW` long, so a trial shape that is badly out of
        // balance does not fill the view with arrows.
        let worst = self
            .history
            .iter()
            .map(|stage| stage.residual)
            .fold(0.0, f64::max);
        let scale = if worst > 0.0 {
            LONGEST_ARROW / worst
        } else {
            0.0
        };
        let largest = self
            .unbalanced
            .iter()
            .map(Vector3::norm)
            .fold(0.0, f64::max);
        let mut labelled = false;
        for (position, force) in self.x.iter().zip(&self.unbalanced) {
            let reach = force * scale;
            if reach.norm() < 0.0004 {
                continue;
            }
            // Only the largest arrow carries a number, so the labels do not pile up.
            let text = if !labelled && force.norm() >= 0.999 * largest {
                labelled = true;
                format!("unbalanced {:.3} N", force.norm())
            } else {
                String::new()
            };
            scene.push(arrow(
                point(position),
                point(&(position + reach)),
                Role::Force,
                text,
            ));
        }
        scene.extend([
            label(
                [0.5 * length + 0.012, 0.5 * width + 0.008, 0.0],
                format!(
                    "after {steps} step{}: {:.1} mm long, {:.1} mm wide",
                    if steps == 1 { "" } else { "s" },
                    1000.0 * length,
                    1000.0 * width
                ),
            ),
            label(
                [0.5 * length + 0.014, -0.5 * width - 0.0045, front],
                // Plain decimals while the force is large enough to read
                // that way, powers of ten once it is not.
                if residual >= 1e-3 {
                    format!("largest unbalanced force {residual:.3} N")
                } else {
                    format!("largest unbalanced force {residual:.1e} N")
                },
            ),
            label([-0.004, 0.024, 0.0], "greased plate"),
            label(
                [LENGTH + 0.006, 0.5 * SIDE + 0.004, -0.5 * SIDE],
                "fibres at optimal length",
            ),
        ]);
        let notice = if self.balanced() && steps > 0 {
            format!(
                "Balanced after {steps} step{}: no node has more than a millionth of a \
                 newton unbalanced. Press Reset to search again.",
                if steps == 1 { "" } else { "s" }
            )
        } else if steps >= MOST_STEPS {
            format!("The search has not balanced the block in {MOST_STEPS} steps and stops here.")
        } else {
            String::new()
        };
        let stages = |f: &dyn Fn(&Stage) -> f64| -> Vec<[f64; 2]> {
            self.history
                .iter()
                .enumerate()
                .map(|(step, stage)| [step as f64, f(stage)])
                .collect()
        };
        // A force of exactly zero has no power of ten; show it at the
        // smallest size the arithmetic can tell from zero.
        let power = |force: f64| force.max(1e-16).log10();
        let span = (steps.max(1)) as f64;
        Frame {
            time: self.time,
            readouts: vec![
                readout("Steps taken", steps as f64, ""),
                readout("Largest unbalanced force", residual, "N"),
                readout("Largest unbalanced force allowed", FORCE_TOLERANCE, "N"),
                readout(
                    "Potential energy: stored energy − weight × length",
                    1000.0 * potential,
                    "mJ",
                ),
                readout(
                    "Fall in potential energy since the start",
                    1000.0 * (first.map_or(0.0, |stage| stage.potential) - potential),
                    "mJ",
                ),
                readout("Length", 1000.0 * length, "mm"),
                readout("Width", 1000.0 * width, "mm"),
                readout("Volume ÷ volume at optimal length", self.volume_ratio, ""),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "potential".into(),
                    series: vec![model_series(
                        "the search",
                        stages(&|stage| 1000.0 * stage.potential),
                    )],
                    cursor: Some([steps as f64, 1000.0 * potential]),
                },
                PlotData {
                    name: "residual".into(),
                    series: vec![
                        model_series("the search", stages(&|stage| power(stage.residual))),
                        dashed_series(
                            "allowed: a millionth of a newton",
                            vec![
                                [0.0, power(FORCE_TOLERANCE)],
                                [span, power(FORCE_TOLERANCE)],
                            ],
                        ),
                    ],
                    cursor: Some([steps as f64, power(residual)]),
                },
            ],
            notice,
        }
    }
}
