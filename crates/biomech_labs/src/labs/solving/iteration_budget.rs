//! A solve stopped after a fixed number of sweeps: what node-by-node
//! Gauss–Seidel and conjugate gradients have reached by then, against the
//! answer solved to the end, for a soft spring in series with a stiff one
//! and for the pushed block of tissue of `solver-race`.

use biomech::descent::gauss_seidel;
use biomech::tissue::sparse::{conjugate_gradient, BlockMatrix, Held};
use nalgebra::{Matrix3, Vector3};

use super::solver_race::{pushed_block, LENGTH, PUSH, SIDE};
use super::{failed_frame, label, line, plot_spec, readout, series, source, sphere, Presses};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// The sweeps (or iterations) allowed, one more entry for each press of Step.
const BUDGETS: [usize; 11] = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1_000, 2_000];
/// The soft spring's stiffness, in newtons per metre; the stiff one is this
/// times the chosen ratio.
const SOFT: f64 = 100.0;
/// The pull on the end of the two springs, in newtons.
const PULL: f64 = 1.0;
/// Rest length of each spring, in metres, for the drawing.
const SPRING_LENGTH: f64 = 0.05;
const RATIOS: [f64; 3] = [1.0, 100.0, 10_000.0];
const RATIO_NAMES: [&str; 3] = ["1", "100", "10 000"];
const DEFAULT_RATIO: usize = 1;
const MODEL_NAMES: [&str; 2] = [
    "a soft spring and a stiff one, end to end",
    "the pushed block of tissue, 3 × 3 × 12 bricks",
];
/// Bricks across the block of the second model.
const BLOCK_ACROSS: usize = 3;
/// The answer solved to the end: conjugate gradients to this fraction of the residual.
const CONVERGED: f64 = 1e-12;
const MAX_ITERATIONS: usize = 20_000;
/// The block's displacements are drawn this many times larger than they are.
const MAGNIFY: f64 = 3.0;

/// The linear system of one model, and the node whose movement is read.
struct Problem {
    matrix: BlockMatrix,
    held: Vec<Held>,
    loads: Vec<Vector3<f64>>,
    end: usize,
    /// The block's reference positions, for its drawing; empty for the springs.
    reference: Vec<Vector3<f64>>,
}

/// What a solve stopped after `budget` sweeps had reached.
#[derive(Clone)]
struct Sample {
    budget: usize,
    by_sweeps: Vec<Vector3<f64>>,
    sweeps_residual: f64,
    by_gradients: Vec<Vector3<f64>>,
}

pub(crate) struct IterationBudgetLab {
    panel: Panel,
    presses: Presses,
    problem: Option<Problem>,
    converged: Vec<Vector3<f64>>,
    samples: Vec<Sample>,
    failure: Option<String>,
}

/// Two nodes on a line: the first tied to a wall by the soft spring, the
/// second tied to the first by the stiff one and pulled. Only x is free.
fn two_springs(ratio: f64) -> Problem {
    let stiff = SOFT * ratio;
    let along_x = |value: f64| Matrix3::new(value, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let mut matrix = BlockMatrix::for_elements(2, &[[0usize, 1]]);
    matrix.add(0, 0, &along_x(SOFT + stiff));
    matrix.add(0, 1, &along_x(-stiff));
    matrix.add(1, 0, &along_x(-stiff));
    matrix.add(1, 1, &along_x(stiff));
    Problem {
        matrix,
        held: vec![[false, true, true]; 2],
        loads: vec![Vector3::zeros(), Vector3::new(PULL, 0.0, 0.0)],
        end: 1,
        reference: Vec::new(),
    }
}

impl IterationBudgetLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice("model", "What is solved", &MODEL_NAMES, 0)
            .choice(
                "ratio",
                "Stiff part ÷ soft part",
                &RATIO_NAMES,
                DEFAULT_RATIO,
            );
        let mut lab = Self {
            panel,
            presses: Presses::every(0.5),
            problem: None,
            converged: Vec::new(),
            samples: Vec::new(),
            failure: None,
        };
        lab.reset();
        match lab.failure.take() {
            Some(reason) => Err(LabError::Model(reason)),
            None => Ok(lab),
        }
    }

    fn ratio(&self) -> f64 {
        let index = self.panel.get("ratio") as usize;
        RATIOS.get(index).copied().unwrap_or(100.0)
    }

    fn is_block(&self) -> bool {
        self.panel.get("model") as usize == 1
    }

    /// The load on the end node, in newtons.
    fn load(&self) -> f64 {
        if self.is_block() {
            PUSH
        } else {
            PULL
        }
    }

    fn set_up(&mut self) -> Result<(), LabError> {
        let problem = if self.is_block() {
            let block = pushed_block(BLOCK_ACROSS, self.ratio())?;
            Problem {
                reference: block.solid.reference().to_vec(),
                matrix: block.stiffness,
                held: block.held,
                loads: block.loads,
                end: block.tip,
            }
        } else {
            two_springs(self.ratio())
        };
        let (converged, report) = conjugate_gradient(
            &problem.matrix,
            &problem.loads,
            &problem.held,
            CONVERGED,
            MAX_ITERATIONS,
        );
        if report.truncated || report.relative_residual > CONVERGED {
            return Err(LabError::Model(format!(
                "the reference solve stopped after {} iterations with {:.1e} of the residual left",
                report.iterations, report.relative_residual
            )));
        }
        self.converged = converged;
        self.problem = Some(problem);
        Ok(())
    }

    fn solve(&self, budget: usize) -> Result<Sample, LabError> {
        let problem = self
            .problem
            .as_ref()
            .ok_or_else(|| LabError::Model("the model has not been set up".into()))?;
        let (by_sweeps, sweeps) =
            gauss_seidel(&problem.matrix, &problem.loads, &problem.held, 0.0, budget);
        if sweeps.truncated {
            return Err(LabError::Model(
                "a node's own stiffness is not positive definite".into(),
            ));
        }
        let (by_gradients, _) =
            conjugate_gradient(&problem.matrix, &problem.loads, &problem.held, 0.0, budget);
        Ok(Sample {
            budget,
            by_sweeps,
            sweeps_residual: sweeps.relative_residual,
            by_gradients,
        })
    }

    fn end_of(&self, solution: &[Vector3<f64>]) -> f64 {
        let end = self.problem.as_ref().map_or(0, |problem| problem.end);
        solution.get(end).map_or(0.0, |u| u.x)
    }

    fn finished(&self) -> bool {
        self.failure.is_some() || self.samples.len() >= BUDGETS.len()
    }

    fn springs_scene(&self, sample: &Sample) -> Vec<Item> {
        let mut scene = vec![line(
            vec![[0.0, -0.012, 0.0], [0.0, 0.012, 0.0]],
            Role::Bone,
        )];
        scene.push(label([0.0, -0.018, 0.0], "wall"));
        let place = |solution: &[Vector3<f64>], node: usize| {
            let rest = SPRING_LENGTH * (node + 1) as f64;
            rest + solution.get(node).map_or(0.0, |u| u.x)
        };
        let [first, second] = [place(&sample.by_sweeps, 0), place(&sample.by_sweeps, 1)];
        let spring = |from: f64, to: f64, coils: usize, role: Role| {
            let points = (0..=2 * coils)
                .map(|step| {
                    let x = from + (to - from) * step as f64 / (2 * coils) as f64;
                    let y = if step == 0 || step == 2 * coils {
                        0.0
                    } else if step % 2 == 1 {
                        0.004
                    } else {
                        -0.004
                    };
                    [x, y, 0.0]
                })
                .collect();
            line(points, role)
        };
        scene.push(spring(0.0, first, 6, Role::Tendon));
        scene.push(spring(first, second, 3, Role::Muscle));
        scene.push(label(
            [0.5 * first, 0.009, 0.0],
            format!("soft, {SOFT:.0} N/m"),
        ));
        scene.push(label(
            [0.5 * (first + second), 0.009, 0.0],
            format!("stiff, {:.0} N/m", SOFT * self.ratio()),
        ));
        scene.push(sphere([first, 0.0, 0.0], 0.0025, Role::Load));
        scene.push(sphere([second, 0.0, 0.0], 0.0025, Role::Load));
        // Where the end belongs, solved to the end.
        let goal = place(&self.converged, 1);
        scene.push(sphere([goal, 0.0, 0.0], 0.0015, Role::Reference));
        scene.push(label(
            [goal, -0.009, 0.0],
            format!("balance: {:.2} mm", 1e3 * self.end_of(&self.converged)),
        ));
        scene.push(Item::Arrow {
            from: [second + 0.003, 0.0, 0.0],
            to: [second + 0.018, 0.0, 0.0],
            role: Role::Force,
            label: format!("pull {PULL} N"),
        });
        scene.push(Item::Ruler {
            from: [0.0, -0.026, 0.0],
            to: [0.12, -0.026, 0.0],
            ticks: 12,
            major: 2,
            value_from: 0.0,
            value_to: 120.0,
            unit: "mm".into(),
        });
        scene
    }

    fn block_scene(&self, sample: &Sample) -> Vec<Item> {
        let n = BLOCK_ACROSS;
        let Some(problem) = self.problem.as_ref() else {
            return Vec::new();
        };
        let place = |solution: &[Vector3<f64>], i: usize, k: usize, depth: f64| {
            let node = i + (n + 1) * (n + 1) * k;
            let p = problem.reference.get(node).copied().unwrap_or_default()
                + solution.get(node).copied().unwrap_or_default() * MAGNIFY;
            [p.x, p.z, depth]
        };
        let mut scene = Vec::new();
        for (solution, depth, role) in [
            (&self.converged, 0.0, Role::Guide),
            (&sample.by_sweeps, 0.001, Role::Muscle),
        ] {
            for i in 0..=n {
                let points = (0..=4 * n).map(|k| place(solution, i, k, depth)).collect();
                scene.push(line(points, role));
            }
            for k in 0..=4 * n {
                let points = (0..=n).map(|i| place(solution, i, k, depth)).collect();
                scene.push(line(points, role));
            }
        }
        scene.push(Item::Arrow {
            from: [SIDE + 0.004, LENGTH, 0.001],
            to: [SIDE + 0.016, LENGTH, 0.001],
            role: Role::Force,
            label: format!("push {PUSH} N"),
        });
        scene.push(Item::Ruler {
            from: [0.0, -0.006, 0.0],
            to: [SIDE, -0.006, 0.0],
            ticks: 4,
            major: 2,
            value_from: 0.0,
            value_to: SIDE * 1e3,
            unit: "mm".into(),
        });
        scene.push(label(
            [SIDE + 0.03, 0.5 * LENGTH, 0.0],
            format!("grey: solved to the end; drawn {MAGNIFY:.0}× larger"),
        ));
        scene
    }

    fn try_frame(&self) -> Result<Frame, LabError> {
        let sample = self
            .samples
            .last()
            .ok_or_else(|| LabError::Model("nothing has been solved".into()))?;
        let truth = self.end_of(&self.converged);
        let by_sweeps = self.end_of(&sample.by_sweeps);
        let by_gradients = self.end_of(&sample.by_gradients);
        let load = self.load();
        let curve = |solution: &dyn Fn(&Sample) -> &[Vector3<f64>]| -> Vec<[f64; 2]> {
            self.samples
                .iter()
                .map(|s| [(s.budget as f64).log10(), 1e3 * self.end_of(solution(s))])
                .collect()
        };
        let last = BUDGETS.last().map_or(0.0, |&b| (b as f64).log10());
        let notice = match &self.failure {
            Some(reason) => format!("Stopped: {reason}."),
            None if self.finished() => "Two thousand sweeps have been taken. Press Reset to \
                                        run it again."
                .into(),
            None => String::new(),
        };
        Ok(Frame {
            time: self.presses.time(),
            readouts: vec![
                readout("Sweeps or iterations allowed", sample.budget as f64, ""),
                readout("Stiff part ÷ soft part", self.ratio(), ""),
                readout("End movement, Gauss–Seidel", 1e3 * by_sweeps, "mm"),
                readout(
                    "End movement, conjugate gradients",
                    1e3 * by_gradients,
                    "mm",
                ),
                readout("End movement, solved to the end", 1e3 * truth, "mm"),
                readout(
                    "Gauss–Seidel's share of the movement",
                    100.0 * by_sweeps / truth,
                    "%",
                ),
                readout(
                    "Stiffness Gauss–Seidel's answer seems to have",
                    load / by_sweeps,
                    "N/m",
                ),
                readout("Stiffness solved to the end", load / truth, "N/m"),
                readout("Residual left by Gauss–Seidel", sample.sweeps_residual, ""),
            ],
            scene: if self.is_block() {
                self.block_scene(sample)
            } else {
                self.springs_scene(sample)
            },
            plots: vec![PlotData {
                name: "movement".into(),
                series: vec![
                    series(
                        "solved to the end",
                        vec![[0.0, 1e3 * truth], [last, 1e3 * truth]],
                        SeriesKind::Exact,
                    ),
                    series("Gauss–Seidel", curve(&|s| &s.by_sweeps), SeriesKind::Model),
                    series(
                        "conjugate gradients",
                        curve(&|s| &s.by_gradients),
                        SeriesKind::Model,
                    ),
                ],
                cursor: Some([(sample.budget as f64).log10(), 1e3 * by_sweeps]),
            }],
            notice,
        })
    }
}

impl Lab for IterationBudgetLab {
    fn describe(&self) -> Description {
        Description {
            name: "iteration-budget".into(),
            title: "A fixed number of sweeps".into(),
            summary: "A linear system solved two ways and stopped after a fixed number of \
                      sweeps, which each press of Step raises: node-by-node Gauss–Seidel, the \
                      relaxation that position-based methods run, and conjugate gradients with \
                      the corner-by-corner preconditioner. Beside them is the answer solved to \
                      the end. The first model is a soft spring of 100 N/m tied to a wall and \
                      a stiffer one in series with it, pulled with 1 N; the second is the block \
                      of the solver race, 3 × 3 × 12 bricks, held at its bottom and pushed \
                      sideways at its top. The ratio sets the stiff spring against the soft one, \
                      or the block's bulk modulus against its shear modulus. Only linear \
                      equations are solved: there is no motion, and no Newton step after the \
                      first."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "movement",
                "How far the end has moved",
                "sweeps allowed: 1 followed by this many zeros",
                "movement (mm)",
            )],
            sources: vec![
                source(
                    "macklin2016-xpbd",
                    "Position-based dynamics, whose stiffness depends on its iteration count \
                     (abstract), relaxes its constraints by Gauss–Seidel (sections 3–4).",
                ),
                source(
                    "shewchuk-1994",
                    "Conjugate gradients, which leave no earlier direction undone (section 8).",
                ),
            ],
            camera: Camera {
                target: [0.06, 0.03, 0.0],
                extent: [0.16, 0.12],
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
        self.samples.clear();
        self.failure = None;
        let first = self.set_up().and_then(|()| self.solve(BUDGETS[0]));
        match first {
            Ok(sample) => self.samples.push(sample),
            Err(error) => self.failure = Some(error.to_string()),
        }
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let room = if self.finished() {
            0
        } else {
            (BUDGETS.len() - self.samples.len()) as u32
        };
        for _ in 0..self.presses.take(seconds, room) {
            let Some(&budget) = BUDGETS.get(self.samples.len()) else {
                break;
            };
            match self.solve(budget) {
                Ok(sample) => self.samples.push(sample),
                Err(error) => {
                    self.failure = Some(error.to_string());
                    break;
                }
            }
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.try_frame()
            .unwrap_or_else(|error| failed_frame(self.presses.time(), &error))
    }
}
