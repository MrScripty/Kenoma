//! Newton's method in one variable: the stretch of a block that keeps its
//! volume, pushed or pulled on its end, with and without a line search.

use biomech::tissue::solid::Material;
use nalgebra::Vector3;

use super::block::{model_error, plate, Block};
use super::{
    arrow, block_size, dashed_series, label, model_series, plot_spec, readout, ruler_mm, source,
    upright_ruler_mm, BRICKS, LENGTH, MUSCLE_SHEAR_MODULUS, SIDE,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Seconds of lab time for each step of the search.
const STEP_SECONDS: f64 = 0.5;
/// Most steps the lab will take before it stops and says so.
const MOST_STEPS: usize = 30;
/// The search stops when the slope of the potential energy is below this, in joules.
const SLOPE_TOLERANCE: f64 = 1e-9;
/// Step in stretch used to estimate the curvature from two slopes.
const CURVATURE_STEP: f64 = 1e-5;
/// Stretch ratios below this are not tried: the block would be nearly flat.
const SHORTEST: f64 = 0.02;
/// Share of the fall promised by the slope that a shortened step must deliver.
const ENOUGH: f64 = 1e-4;

/// The search at one stretch.
#[derive(Clone, Copy)]
struct Stage {
    stretch: f64,
    /// Potential energy, in joules.
    potential: f64,
    /// Its rate of change with stretch, in joules.
    slope: f64,
}

pub(crate) struct NewtonLineLab {
    panel: Panel,
    time: f64,
    block: Block,
    /// Where the search started and where each step left it.
    history: Vec<Stage>,
    /// The full Newton step from the present stretch and the share of it the
    /// last step took.
    curvature: f64,
    share: f64,
    /// Why the search cannot go on, when it cannot.
    stopped: String,
    /// The potential energy over the range the plot shows, in millijoules,
    /// for the load set.
    curve: Vec<[f64; 2]>,
}

/// The range of stretch ratios the energy plot covers.
const PLOT_RANGE: (f64, f64) = (0.3, 1.7);

impl NewtonLineLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "load",
                "Load on the end: pull (+) or push (−)",
                "N",
                (-8.0, 4.0, 0.5),
                -4.0,
                true,
            )
            .range(
                "start",
                "Stretch ratio the search starts from",
                "",
                (0.4, 1.6, 0.05),
                1.0,
                true,
            )
            .choice(
                "line-search",
                "Line search",
                &["Off: always the full step", "On: halve until energy falls"],
                0,
            );
        let material = Material {
            shear_modulus: MUSCLE_SHEAR_MODULUS,
            bulk_modulus: 1000.0 * MUSCLE_SHEAR_MODULUS,
            fibre_law: None,
        };
        let block = Block::new(block_size(), BRICKS, material, Vector3::x())?;
        let mut lab = Self {
            panel,
            time: 0.0,
            block,
            history: Vec::new(),
            curvature: 0.0,
            share: 1.0,
            stopped: String::new(),
            curve: Vec::new(),
        };
        lab.restart()?;
        Ok(lab)
    }

    fn load(&self) -> f64 {
        self.panel.get("load")
    }

    fn line_search(&self) -> bool {
        self.panel.get("line-search") > 0.5
    }

    /// The block `stretch` times its rest length, thinned or thickened so
    /// that its volume is exactly kept.
    fn shape(&self, stretch: f64) -> Vec<Vector3<f64>> {
        self.block.scaled(stretch, stretch.powf(-0.5))
    }

    /// Potential energy and its slope at `stretch`, from the simulator's
    /// stored energy and nodal forces. The slope is the sum over the nodes of
    /// the energy's gradient times the rate at which the node moves as the
    /// stretch grows, less the load times the length at rest.
    fn measure(&self, stretch: f64) -> Result<Stage, LabError> {
        let state = self
            .block
            .solid
            .assemble(&self.shape(stretch), &[], None)
            .map_err(model_error)?;
        let across = -0.5 * stretch.powf(-1.5);
        let stored_slope: f64 = state
            .gradient
            .iter()
            .zip(self.block.solid.reference())
            .map(|(gradient, rest)| {
                gradient.dot(&Vector3::new(rest.x, across * rest.y, across * rest.z))
            })
            .sum();
        Ok(Stage {
            stretch,
            potential: state.energy - self.load() * LENGTH * stretch,
            slope: stored_slope - self.load() * LENGTH,
        })
    }

    /// The rate of change of the slope at `stretch`, from two slopes a small
    /// step apart.
    fn curvature_at(&self, stretch: f64) -> Result<f64, LabError> {
        let after = self.measure(stretch + CURVATURE_STEP)?;
        let before = self.measure(stretch - CURVATURE_STEP)?;
        Ok((after.slope - before.slope) / (2.0 * CURVATURE_STEP))
    }

    fn restart(&mut self) -> Result<(), LabError> {
        self.time = 0.0;
        self.history.clear();
        self.share = 1.0;
        self.stopped.clear();
        let (low, high) = PLOT_RANGE;
        self.curve.clear();
        for index in 0..=70 {
            let stretch = low + (high - low) * f64::from(index) / 70.0;
            let stage = self.measure(stretch)?;
            self.curve.push([stretch, 1000.0 * stage.potential]);
        }
        let start = self.measure(self.panel.get("start"))?;
        self.curvature = self.curvature_at(start.stretch)?;
        self.history.push(start);
        Ok(())
    }

    fn here(&self) -> Option<Stage> {
        self.history.last().copied()
    }

    fn balanced(&self) -> bool {
        self.here()
            .is_some_and(|stage| stage.slope.abs() <= SLOPE_TOLERANCE)
    }

    /// One step of Newton's method from the present stretch.
    fn step(&mut self) -> Result<(), LabError> {
        let Some(here) = self.here() else {
            return Ok(());
        };
        let full = -here.slope / self.curvature;
        let mut share = 1.0;
        let next = loop {
            let stretch = here.stretch + share * full;
            if stretch > SHORTEST {
                let trial = self.measure(stretch)?;
                let fallen = trial.potential <= here.potential + ENOUGH * share * here.slope * full;
                if fallen || !self.line_search() {
                    break trial;
                }
            } else if !self.line_search() {
                self.stopped = format!(
                    "The full step would take the stretch ratio from {:.3} to {:.3}: the \
                     block would be squashed flat or turned inside out. Without a line \
                     search the method has no answer to that and stops.",
                    here.stretch, stretch
                );
                return Ok(());
            }
            share *= 0.5;
            if share < 1e-9 {
                self.stopped =
                    "No shortened step lowers the energy, so the search stops here.".into();
                return Ok(());
            }
        };
        self.share = share;
        self.curvature = self.curvature_at(next.stretch)?;
        self.history.push(next);
        Ok(())
    }

    fn steps_taken(&self) -> usize {
        self.history.len().saturating_sub(1)
    }
}

impl Lab for NewtonLineLab {
    fn describe(&self) -> Description {
        Description {
            name: "newton-one-variable".into(),
            title: "Newton's method in one variable".into(),
            summary: "A block of the neo-Hookean solid, 40 mm long and 20 mm square, with a \
                      shear modulus of 5 kPa, rests against a greased plate while a steady \
                      load pulls or pushes on its other end. Only one number is left free, \
                      the stretch ratio along the block: the sides follow so that the volume \
                      is kept. The thin outline is the block at rest. Each press of Step is \
                      one step of Newton's method on the \
                      potential energy. The dashed curve is the parabola the method fits at \
                      the present stretch. A real search moves every node of the block at \
                      once; the next laboratory shows that."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "potential",
                    "Potential energy against stretch",
                    "stretch ratio",
                    "potential energy (mJ)",
                ),
                plot_spec(
                    "slope",
                    "Size of the slope after each step",
                    "steps taken",
                    "slope in joules, as a power of ten",
                ),
            ],
            sources: vec![
                source(
                    "boyd-vandenberghe-2004",
                    "The Newton step as the minimiser of the second-order approximation \
                     (section 9.5.1) and the backtracking line search (section 9.2).",
                ),
                source(
                    "bower-solids",
                    "The neo-Hookean stored energy (section 3.5.5).",
                ),
            ],
            camera: Camera {
                target: [0.03, -0.002, 0.0],
                extent: [0.125, 0.085],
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
        // Measuring a block that keeps its volume cannot fail; if it did,
        // the last good state would stay on show.
        let _ = self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        // The small allowance keeps six frames of a twelfth of a step each
        // from falling one rounding error short of a whole step.
        let due = (self.time / STEP_SECONDS + 1e-6).floor() as usize;
        while self.steps_taken() < due.min(MOST_STEPS)
            && !self.balanced()
            && self.stopped.is_empty()
        {
            self.step()?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let steps = self.steps_taken();
        let here = self.here().unwrap_or(Stage {
            stretch: 1.0,
            potential: 0.0,
            slope: 0.0,
        });
        let load = self.load();
        let full = if self.curvature == 0.0 {
            0.0
        } else {
            -here.slope / self.curvature
        };
        let x = self.shape(here.stretch);
        let length = here.stretch * LENGTH;
        let half = 0.5 * SIDE * here.stretch.powf(-0.5);
        let front = 0.5 * SIDE;

        let mut scene = vec![
            plate(0.0, -1.0, 0.003, [0.03, 0.03], Role::Bone),
            self.block.mesh(&x, Role::Muscle),
        ];
        scene.extend(self.block.brick_lines(&x, Role::Guide));
        scene.extend(self.block.outline(|p| *p, Role::Reference));
        scene.push(ruler_mm(0.0, 0.07, -0.034, front, 0.005, 2));
        scene.extend(upright_ruler_mm(-0.014, -0.03, 0.03, front, 0.005, 2));
        scene.extend([
            label([-0.004, 0.036, 0.0], "greased plate"),
            label([LENGTH + 0.006, 0.5 * SIDE + 0.004, -0.5 * SIDE], "at rest"),
            label(
                [0.5 * length, half + 0.007, 0.0],
                format!(
                    "after {steps} step{}: stretch ratio {:.4}",
                    if steps == 1 { "" } else { "s" },
                    here.stretch
                ),
            ),
        ]);
        if load != 0.0 {
            // A pull points away from the block; a push points into its end.
            let reach = 0.004 + 0.002 * load.abs();
            let (from, to) = if load > 0.0 {
                (length, length + reach)
            } else {
                (length + reach, length)
            };
            scene.push(arrow(
                [from, 0.0, 0.0],
                [to, 0.0, 0.0],
                Role::Load,
                format!(
                    "load {} with {:.1} N",
                    if load > 0.0 { "pulls" } else { "pushes" },
                    load.abs()
                ),
            ));
        }
        let notice = if !self.stopped.is_empty() {
            self.stopped.clone()
        } else if self.balanced() && steps > 0 {
            format!(
                "Balanced after {steps} step{}: the slope of the potential energy is below \
                 a billionth of a joule. Press Reset to search again.",
                if steps == 1 { "" } else { "s" }
            )
        } else if steps >= MOST_STEPS {
            format!("The search has not found the balance in {MOST_STEPS} steps and stops here.")
        } else {
            String::new()
        };

        let (low, high) = PLOT_RANGE;
        let top = self
            .curve
            .iter()
            .map(|point| point[1])
            .fold(f64::NEG_INFINITY, f64::max);
        // The parabola with the present value, slope and curvature, kept to
        // the part that fits on the plot.
        let parabola: Vec<[f64; 2]> = (0..=70)
            .map(|index| {
                let stretch = low + (high - low) * f64::from(index) / 70.0;
                let d = stretch - here.stretch;
                [
                    stretch,
                    1000.0 * (here.potential + here.slope * d + 0.5 * self.curvature * d * d),
                ]
            })
            .filter(|point| point[1] <= top)
            .collect();
        let visited: Vec<[f64; 2]> = self
            .history
            .iter()
            .map(|stage| [stage.stretch, 1000.0 * stage.potential])
            .collect();
        let power = |slope: f64| slope.abs().max(1e-16).log10();
        Frame {
            time: self.time,
            readouts: vec![
                readout("Steps taken", steps as f64, ""),
                readout("Stretch ratio", here.stretch, ""),
                readout("Potential energy", 1000.0 * here.potential, "mJ"),
                readout("Slope of the potential energy", 1000.0 * here.slope, "mJ"),
                readout(
                    "Curvature of the potential energy",
                    1000.0 * self.curvature,
                    "mJ",
                ),
                readout("Full Newton step: −slope ÷ curvature", full, ""),
                readout("Share of the full step taken last", self.share, ""),
                readout(
                    "Rise in potential energy over the last step",
                    1000.0
                        * (here.potential
                            - self
                                .history
                                .iter()
                                .rev()
                                .nth(1)
                                .map_or(here.potential, |stage| stage.potential)),
                    "mJ",
                ),
                readout("Length", 1000.0 * length, "mm"),
                readout("Width", 2000.0 * half, "mm"),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "potential".into(),
                    series: vec![
                        model_series("potential energy of the block", self.curve.clone()),
                        model_series("where the search has been", visited),
                        dashed_series("the parabola fitted at the present stretch", parabola),
                    ],
                    cursor: Some([here.stretch, 1000.0 * here.potential]),
                },
                PlotData {
                    name: "slope".into(),
                    series: vec![
                        model_series(
                            "the search",
                            self.history
                                .iter()
                                .enumerate()
                                .map(|(step, stage)| [step as f64, power(stage.slope)])
                                .collect(),
                        ),
                        dashed_series(
                            "small enough to stop",
                            vec![
                                [0.0, power(SLOPE_TOLERANCE)],
                                [steps.max(1) as f64, power(SLOPE_TOLERANCE)],
                            ],
                        ),
                    ],
                    cursor: Some([steps as f64, power(here.slope)]),
                },
            ],
            notice,
        }
    }
}
