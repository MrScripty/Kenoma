//! A bowl in two unknowns, and the paths steepest descent and conjugate
//! gradients take to its lowest point as the bowl is made narrower.

use biomech::descent::steepest_descent;
use biomech::tissue::sparse::{conjugate_gradient, BlockMatrix, Held, LinearReport};
use nalgebra::{Matrix3, Vector3};

use super::{label, line, number, plot_spec, readout, series, source, sphere, Graph, Presses};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// A run ends after this many steps.
const LAST_STEP: usize = 80;
/// A method has arrived when this fraction of the starting residual is left.
const ARRIVED: f64 = 1e-6;
/// Residuals below this are rounding, and are reported as zero.
const ROUNDING: f64 = 1e-12;
/// Most steps allowed when counting how many a method needs.
const COUNT_LIMIT: usize = 100_000;
/// Narrowness values at which the steps needed are measured for the plot.
const SAMPLED: [f64; 17] = [
    1.0, 2.0, 3.0, 5.0, 7.0, 9.0, 12.0, 15.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0,
];
/// Energy levels of the drawn contours, as fractions of the energy at the start.
const CONTOURS: [f64; 5] = [1.0, 0.64, 0.36, 0.16, 0.04];

type Solver =
    fn(&BlockMatrix, &[Vector3<f64>], &[Held], f64, usize) -> (Vec<Vector3<f64>>, LinearReport);

/// The system `K d = b` in two unknowns: the x coordinates of two nodes.
struct Bowl {
    matrix: BlockMatrix,
    rhs: [Vector3<f64>; 2],
    held: [Held; 2],
}

impl Bowl {
    /// The bowl `½(a x² + 2 b x y + a y²) − b₁ x` whose curvatures across and
    /// along its valley are `narrowness` and 1, loaded so that the start, at
    /// the origin, is the worst starting point for steepest descent.
    fn new(narrowness: f64) -> Self {
        let (a, b) = (0.5 * (narrowness + 1.0), 0.5 * (narrowness - 1.0));
        let only_x = |value: f64| Matrix3::new(value, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        let mut matrix = BlockMatrix::for_elements(2, &[[0usize, 1]]);
        for node in 0..2 {
            matrix.add(node, node, &only_x(a));
            matrix.add(node, 1 - node, &only_x(b));
        }
        Self {
            matrix,
            rhs: [
                Vector3::new(2.0 * narrowness / (narrowness + 1.0), 0.0, 0.0),
                Vector3::zeros(),
            ],
            held: [[false, true, true]; 2],
        }
    }

    /// Where `solver` stands after at most `steps` steps, and what is left of the residual.
    fn after(&self, solver: Solver, steps: usize, tolerance: f64) -> ([f64; 2], LinearReport) {
        let (solution, report) = solver(&self.matrix, &self.rhs, &self.held, tolerance, steps);
        let x = |node: usize| solution.get(node).map_or(0.0, |value| value.x);
        ([x(0), x(1)], report)
    }

    /// Steps `solver` takes to leave only [`ARRIVED`] of the residual.
    fn steps_needed(&self, solver: Solver) -> usize {
        self.after(solver, COUNT_LIMIT, ARRIVED).1.iterations
    }
}

/// The lowest point of the bowl.
fn lowest(narrowness: f64) -> [f64; 2] {
    [1.0, -(narrowness - 1.0) / (narrowness + 1.0)]
}

/// Steps steepest descent needs from the worst start, in closed form: each
/// step multiplies the residual by `(κ − 1)/(κ + 1)`.
fn steps_in_closed_form(narrowness: f64) -> f64 {
    if narrowness <= 1.0 {
        return 1.0;
    }
    let factor = (narrowness - 1.0) / (narrowness + 1.0);
    // Counted from logarithms, an exact whole number of steps can come out a
    // hair above itself; that hair is not another step.
    (ARRIVED.ln() / factor.ln() - 1e-9).ceil()
}

/// One method's position and remaining residual after each step.
#[derive(Default)]
struct Path {
    points: Vec<[f64; 2]>,
    residuals: Vec<f64>,
}

impl Path {
    fn start() -> Self {
        Self {
            points: vec![[0.0, 0.0]],
            residuals: vec![1.0],
        }
    }

    fn extend(&mut self, bowl: &Bowl, solver: Solver) {
        let (point, report) = bowl.after(solver, self.points.len(), ROUNDING);
        self.points.push(point);
        self.residuals.push(if report.relative_residual < ROUNDING {
            0.0
        } else {
            report.relative_residual
        });
    }

    fn here(&self) -> [f64; 2] {
        self.points.last().copied().unwrap_or([0.0, 0.0])
    }

    fn residual(&self) -> f64 {
        self.residuals.last().copied().unwrap_or(1.0)
    }

    fn residual_curve(&self) -> Vec<[f64; 2]> {
        self.residuals
            .iter()
            .enumerate()
            .map(|(step, left)| [step as f64, *left])
            .collect()
    }
}

pub(crate) struct DescentPathsLab {
    panel: Panel,
    presses: Presses,
    bowl: Bowl,
    descent: Path,
    conjugate: Path,
    /// `[narrowness, steps needed]` measured for each method, for the plot.
    descent_needs: Vec<[f64; 2]>,
    conjugate_needs: Vec<[f64; 2]>,
}

impl DescentPathsLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new().range(
            "narrowness",
            "Narrowness: steepest ÷ shallowest curvature",
            "",
            (1.0, 100.0, 1.0),
            9.0,
            true,
        );
        let measure = |solver: Solver| -> Vec<[f64; 2]> {
            SAMPLED
                .iter()
                .map(|&narrowness| {
                    [
                        narrowness,
                        Bowl::new(narrowness).steps_needed(solver) as f64,
                    ]
                })
                .collect()
        };
        let mut lab = Self {
            panel,
            presses: Presses::every(0.1),
            bowl: Bowl::new(9.0),
            descent: Path::default(),
            conjugate: Path::default(),
            descent_needs: measure(steepest_descent),
            conjugate_needs: measure(conjugate_gradient),
        };
        lab.reset();
        lab
    }

    fn narrowness(&self) -> f64 {
        self.panel.get("narrowness")
    }

    fn steps(&self) -> usize {
        self.descent.points.len().saturating_sub(1)
    }

    fn scene(&self) -> Vec<Item> {
        let narrowness = self.narrowness();
        let graph = Graph {
            origin: [-0.32, 0.28],
            scale: [0.3, 0.3],
        };
        let [bottom_x, bottom_y] = lowest(narrowness);
        let mut scene = graph.axis(true, (-0.5, 2.5), -2.4, (12, 2), 1, "");
        scene.extend(graph.axis(false, (-2.0, 0.5), -0.7, (10, 2), 1, ""));
        scene.push(label(graph.at(1.0, -2.75), "x"));
        scene.push(label(graph.at(-1.15, -0.75), "y"));
        // Contours: curves of equal height on the bowl. Across the valley the
        // curvature is `narrowness`, along it 1.
        let start_energy = narrowness / (narrowness + 1.0);
        let root_half = std::f64::consts::FRAC_1_SQRT_2;
        for level in CONTOURS {
            let energy = level * start_energy;
            let points = (0..=96)
                .map(|i| {
                    let turn = std::f64::consts::TAU * f64::from(i) / 96.0;
                    let across = (2.0 * energy / narrowness).sqrt() * turn.cos();
                    let along = (2.0 * energy).sqrt() * turn.sin();
                    graph.at(
                        bottom_x + root_half * (across + along),
                        bottom_y + root_half * (across - along),
                    )
                })
                .collect();
            scene.push(line(points, Role::Guide));
        }
        let place = |point: &[f64; 2]| graph.at(point[0], point[1]);
        // Each method's path, with a dot of the same colour beside its name
        // above the bowl. The colours are those of the curves in the plots.
        for (path, role, radius, row) in [
            (&self.descent, Role::Load, 0.012, 0.42),
            (&self.conjugate, Role::Force, 0.009, 0.18),
        ] {
            if path.points.len() > 1 {
                scene.push(line(path.points.iter().map(place).collect(), role));
            }
            scene.push(sphere(place(&path.here()), radius, role));
            scene.push(sphere(graph.at(0.42, row), 0.01, role));
        }
        scene.push(sphere(graph.at(bottom_x, bottom_y), 0.007, Role::Reference));
        scene.push(label(
            graph.at(bottom_x + 0.75, bottom_y - 0.32),
            format!(
                "lowest point ({}, {})",
                number(bottom_x, 3),
                number(bottom_y, 3)
            ),
        ));
        scene.push(label(graph.at(-0.25, 0.22), "start (0, 0)"));
        let [dx, dy] = self.descent.here();
        let [cx, cy] = self.conjugate.here();
        scene.push(label(
            graph.at(1.55, 0.42),
            format!("steepest descent: ({}, {})", number(dx, 3), number(dy, 3)),
        ));
        scene.push(label(
            graph.at(1.55, 0.18),
            format!(
                "conjugate gradients: ({}, {})",
                number(cx, 3),
                number(cy, 3)
            ),
        ));
        scene
    }
}

impl Lab for DescentPathsLab {
    fn describe(&self) -> Description {
        Description {
            name: "descent-paths".into(),
            title: "Two ways down a bowl".into(),
            summary: "Two equations in two unknowns, drawn as a bowl seen from above: the rings \
                      are curves of equal height and the lowest point is the solution. Both \
                      methods start at (0, 0), the worst place for steepest descent to start. \
                      Each press of Step takes one step of each method. The bowl is the simplest \
                      possible: real systems have thousands of unknowns, and the simulator's \
                      conjugate gradients also use a preconditioner, which makes no difference \
                      to this bowl."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "residual",
                    "How much of the residual is left",
                    "steps taken",
                    "fraction of the starting residual",
                ),
                plot_spec(
                    "steps-needed",
                    "Steps needed to shrink the residual a millionfold",
                    "narrowness of the bowl",
                    "steps",
                ),
            ],
            sources: vec![
                source(
                    "shewchuk-1994",
                    "Steepest descent and conjugate gradients on a quadratic bowl, the zigzag \
                     path, the worst starting point and the factor (κ − 1)/(κ + 1) by which \
                     each steepest-descent step then shrinks the error (sections 4, 6.2 and 8).",
                ),
                source(
                    "hestenes-stiefel-1952",
                    "The method of conjugate gradients, which reaches the solution of n \
                     equations in n steps.",
                ),
            ],
            camera: Camera {
                target: [-0.05, -0.07, 0.0],
                extent: [1.3, 1.12],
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
        self.bowl = Bowl::new(self.narrowness());
        self.descent = Path::start();
        self.conjugate = Path::start();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let room = LAST_STEP.saturating_sub(self.steps()) as u32;
        for _ in 0..self.presses.take(seconds, room) {
            self.descent.extend(&self.bowl, steepest_descent);
            self.conjugate.extend(&self.bowl, conjugate_gradient);
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let narrowness = self.narrowness();
        let factor = (narrowness - 1.0) / (narrowness + 1.0);
        let steps = self.steps();
        let [dx, dy] = self.descent.here();
        let [cx, cy] = self.conjugate.here();
        let descent_needs = self.bowl.steps_needed(steepest_descent) as f64;
        let conjugate_needs = self.bowl.steps_needed(conjugate_gradient) as f64;
        let notice = if steps >= LAST_STEP {
            format!("The run ends after {LAST_STEP} steps. Press Reset to run it again.")
        } else {
            String::new()
        };
        Frame {
            time: self.presses.time(),
            readouts: vec![
                readout("Steps taken", steps as f64, ""),
                readout("Steepest descent: x", dx, ""),
                readout("Steepest descent: y", dy, ""),
                readout(
                    "Steepest descent: residual left",
                    self.descent.residual(),
                    "",
                ),
                readout("Conjugate gradients: x", cx, ""),
                readout("Conjugate gradients: y", cy, ""),
                readout(
                    "Conjugate gradients: residual left",
                    self.conjugate.residual(),
                    "",
                ),
                readout(
                    "Steepest descent: steps to shrink the residual a millionfold",
                    descent_needs,
                    "",
                ),
                readout(
                    "Conjugate gradients: steps to shrink it a millionfold",
                    conjugate_needs,
                    "",
                ),
            ],
            scene: self.scene(),
            plots: vec![
                PlotData {
                    name: "residual".into(),
                    series: vec![
                        series(
                            "formula: (κ − 1)/(κ + 1) at every step",
                            (0..=steps.max(10))
                                .map(|step| [step as f64, factor.powi(step as i32)])
                                .collect(),
                            SeriesKind::Exact,
                        ),
                        series(
                            "steepest descent",
                            self.descent.residual_curve(),
                            SeriesKind::Model,
                        ),
                        series(
                            "conjugate gradients",
                            self.conjugate.residual_curve(),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: Some([steps as f64, self.descent.residual()]),
                },
                PlotData {
                    name: "steps-needed".into(),
                    series: vec![
                        series(
                            "formula for steepest descent",
                            (0..=99)
                                .map(|i| 1.0 + f64::from(i))
                                .map(|kappa| [kappa, steps_in_closed_form(kappa)])
                                .collect(),
                            SeriesKind::Exact,
                        ),
                        series(
                            "steepest descent",
                            self.descent_needs.clone(),
                            SeriesKind::Model,
                        ),
                        series(
                            "conjugate gradients",
                            self.conjugate_needs.clone(),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: Some([narrowness, descent_needs]),
                },
            ],
            notice,
        }
    }
}
