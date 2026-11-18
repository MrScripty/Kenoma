//! A block of tissue cut into ever finer bricks and made ever harder to
//! squeeze, and the iterations three iterative solvers then need for the
//! linear system of its first Newton step: conjugate gradients with the
//! corner-by-corner preconditioner, conjugate gradients with a multigrid
//! cycle as the preconditioner, and MINRES on the form that keeps each
//! brick's pressure as an unknown.

use biomech::tissue::multigrid::mixed::MixedSystem;
use biomech::tissue::multigrid::{self, krylov, MultigridOptions};
use biomech::tissue::solid::{Material, Solid};
use biomech::tissue::sparse::{conjugate_gradient, BlockMatrix, Held};
use nalgebra::Vector3;

use super::{failed_frame, label, line, plot_spec, readout, series, source, Presses};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Size of the block, in metres: 24 mm square and 96 mm long.
pub(super) const SIDE: f64 = 0.024;
pub(super) const LENGTH: f64 = 0.096;
/// Shear modulus of relaxed muscle in the arm model, in pascals.
pub(super) const SHEAR: f64 = 5230.0;
/// Sideways push on the free end, in newtons, shared over its top face.
pub(super) const PUSH: f64 = 0.005;
/// The bulk modulus is the shear modulus times ten to the power `sample / 2`.
const LAST_SAMPLE: usize = 9;
/// Every solve stops when this fraction of its starting residual is left.
const TOLERANCE: f64 = 1e-8;
const MAX_ITERATIONS: usize = 20_000;
/// Bricks across the block; four times as many along it.
const MESHES: [usize; 4] = [2, 3, 4, 5];
const MESH_NAMES: [&str; 4] = [
    "2 × 2 × 8 bricks of 12 mm",
    "3 × 3 × 12 bricks of 8 mm",
    "4 × 4 × 16 bricks of 6 mm",
    "5 × 5 × 20 bricks of 4.8 mm",
];
const DEFAULT_MESH: usize = 1;
/// A multigrid level with at most this many unknowns is solved directly.
/// Smaller than the simulator's default (600) so that even the coarsest
/// block here has a coarse level below its own.
const COARSE_SIZE: usize = 60;
/// The mixed form leaves `BETA × shear ÷ bulk` of each brick's bulk
/// stiffness in its displacement block (at most a half), as P4 measured best.
const BETA: f64 = 10.0;
/// Cycles of the multigrid run on their own to measure its rate: the rate
/// is the mean fall of the residual per cycle over cycles 10 to 20.
const RATE_CYCLES: usize = 20;
/// Displacements are drawn this many times larger than they are.
const MAGNIFY: f64 = 3.0;

/// What one round of solves found.
#[derive(Clone, Copy)]
struct Sample {
    /// Bulk modulus ÷ shear modulus, as a power of ten.
    exponent: f64,
    jacobi: usize,
    multigrid: usize,
    mixed: usize,
    /// The multigrid cycle's fall of the residual per cycle, on its own.
    rate: f64,
    /// Sideways movement of the free end's far corner, in metres, by each solver.
    tip: [f64; 3],
}

impl Sample {
    fn ratio(&self) -> f64 {
        10f64.powf(self.exponent)
    }

    /// Poisson's ratio of a material with this bulk ÷ shear modulus.
    fn poisson(&self) -> f64 {
        let k = self.ratio();
        (3.0 * k - 2.0) / (2.0 * (3.0 * k + 1.0))
    }

    /// The largest difference between the three solvers' tip movements, in metres.
    fn disagreement(&self) -> f64 {
        let [a, b, c] = self.tip;
        (a - b).abs().max((a - c).abs()).max((b - c).abs())
    }
}

pub(crate) struct SolverRaceLab {
    panel: Panel,
    presses: Presses,
    samples: Vec<Sample>,
    unknowns: usize,
    levels: usize,
    /// Node positions moved by the last solve, for the drawing.
    moved: Vec<Vector3<f64>>,
    failure: Option<String>,
}

fn model_error(error: impl std::fmt::Display) -> LabError {
    LabError::Model(error.to_string())
}

/// Index of node `(i, j, k)` of a block `across` bricks wide.
fn block_node(across: usize, i: usize, j: usize, k: usize) -> usize {
    i + (across + 1) * (j + (across + 1) * k)
}

/// The block of this laboratory and of `iteration-budget`, ready to solve:
/// its stiffness at the reference shape, the held bottom end, and the push.
pub(super) struct PushedBlock {
    pub(super) solid: Solid,
    pub(super) stiffness: BlockMatrix,
    pub(super) held: Vec<Held>,
    pub(super) loads: Vec<Vector3<f64>>,
    /// The node at the far corner of the free end.
    pub(super) tip: usize,
    /// Coordinates the solvers find.
    pub(super) unknowns: usize,
}

/// The block `across` bricks wide and four times as many long, its bulk
/// modulus `ratio` times its shear modulus, held fast at its bottom end and
/// pushed sideways (along x) at its top.
pub(super) fn pushed_block(across: usize, ratio: f64) -> Result<PushedBlock, LabError> {
    let n = across;
    let material = Material {
        shear_modulus: SHEAR,
        bulk_modulus: SHEAR * ratio,
        fibre_law: None,
    };
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::new(SIDE, SIDE, LENGTH),
        [n, n, 4 * n],
        material,
        Vector3::z(),
    )
    .map_err(model_error)?;
    let mut stiffness = solid.stiffness_pattern();
    solid
        .assemble(solid.reference(), &[], Some(&mut stiffness))
        .map_err(model_error)?;
    let held: Vec<Held> = solid.reference().iter().map(|p| [p.z < 1e-12; 3]).collect();
    // Each top brick face shares its part of the push among its four corners.
    let mut loads = vec![Vector3::zeros(); solid.node_count()];
    let share = PUSH / (4 * n * n) as f64;
    for j in 0..n {
        for i in 0..n {
            for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                if let Some(load) = loads.get_mut(block_node(n, i + di, j + dj, 4 * n)) {
                    load.x += share;
                }
            }
        }
    }
    let unknowns = held.iter().flatten().filter(|flag| !**flag).count();
    Ok(PushedBlock {
        solid,
        stiffness,
        held,
        loads,
        tip: block_node(n, n, n, 4 * n),
        unknowns,
    })
}

impl SolverRaceLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new().choice("mesh", "Bricks in the block", &MESH_NAMES, DEFAULT_MESH);
        let mut lab = Self {
            panel,
            presses: Presses::every(0.5),
            samples: Vec::new(),
            unknowns: 0,
            levels: 0,
            moved: Vec::new(),
            failure: None,
        };
        lab.reset();
        match lab.failure.take() {
            Some(reason) => Err(LabError::Model(reason)),
            None => Ok(lab),
        }
    }

    fn across(&self) -> usize {
        let index = self.panel.get("mesh") as usize;
        MESHES.get(index).copied().unwrap_or(3)
    }

    fn node(&self, i: usize, j: usize, k: usize) -> usize {
        block_node(self.across(), i, j, k)
    }

    /// Solves the block's first Newton step three ways with the bulk modulus of `sample`.
    fn solve(&mut self, sample: usize) -> Result<Sample, LabError> {
        let exponent = sample as f64 / 2.0;
        let ratio = 10f64.powf(exponent);
        let PushedBlock {
            solid,
            stiffness,
            held,
            loads,
            tip: tip_node,
            unknowns,
        } = pushed_block(self.across(), ratio)?;
        self.unknowns = unknowns;
        let tip = |solution: &[Vector3<f64>]| solution.get(tip_node).map_or(0.0, |u| u.x);
        let options = MultigridOptions {
            coarse_size: COARSE_SIZE,
            ..MultigridOptions::default()
        };

        let (by_jacobi, jacobi) =
            conjugate_gradient(&stiffness, &loads, &held, TOLERANCE, MAX_ITERATIONS);
        if jacobi.truncated || jacobi.relative_residual > TOLERANCE {
            return Err(LabError::Model(format!(
                "conjugate gradients stopped after {} iterations with {:.1e} of the residual left",
                jacobi.iterations, jacobi.relative_residual
            )));
        }

        let hierarchy =
            multigrid::stiffness_hierarchy(&stiffness, &held, solid.reference(), &options)
                .map_err(model_error)?;
        self.levels = hierarchy.complexity().sizes.len();
        let a = hierarchy
            .matrix()
            .ok_or_else(|| LabError::Model("the multigrid has no finest matrix".into()))?;
        let b = multigrid::flatten(&loads, &held);
        let precondition = |r: &[f64], z: &mut [f64]| hierarchy.apply(r, z);
        let history = krylov::stationary(a, &b, &precondition, RATE_CYCLES);
        let rate = match (history.get(9), history.get(RATE_CYCLES - 1)) {
            (Some(&early), Some(&late)) if early > 0.0 => (late / early).powf(0.1),
            _ => 0.0,
        };
        let (by_multigrid, report) =
            multigrid::solve(&hierarchy, &loads, &held, TOLERANCE, MAX_ITERATIONS);
        if !report.converged {
            return Err(LabError::Model(format!(
                "multigrid conjugate gradients stopped after {} iterations",
                report.iterations
            )));
        }

        let kept = (BETA / ratio).min(0.5);
        let mixed = MixedSystem::for_solid(&solid, solid.reference(), &[], &held, kept)
            .map_err(model_error)?;
        let (by_mixed, mixed_report, _) = mixed
            .solve(
                &loads,
                solid.reference(),
                &options,
                TOLERANCE,
                MAX_ITERATIONS,
            )
            .map_err(model_error)?;
        if !mixed_report.converged {
            return Err(LabError::Model(format!(
                "MINRES stopped after {} iterations",
                mixed_report.iterations
            )));
        }

        self.moved = solid
            .reference()
            .iter()
            .zip(&by_multigrid)
            .map(|(p, u)| p + u * MAGNIFY)
            .collect();
        Ok(Sample {
            exponent,
            jacobi: jacobi.iterations,
            multigrid: report.iterations,
            mixed: mixed_report.iterations,
            rate,
            tip: [tip(&by_jacobi), tip(&by_multigrid), tip(&by_mixed)],
        })
    }

    fn current(&self) -> Option<&Sample> {
        self.samples.last()
    }

    fn finished(&self) -> bool {
        self.failure.is_some() || self.samples.len() > LAST_SAMPLE
    }

    /// The block's face toward the viewer (y = 0), before and after the push.
    /// The block's length (its z) is drawn upward and its x to the right.
    fn scene(&self, sample: &Sample) -> Vec<Item> {
        let n = self.across();
        let reference = |i: usize, k: usize| {
            [
                SIDE * i as f64 / n as f64,
                LENGTH * k as f64 / (4 * n) as f64,
                0.0,
            ]
        };
        let moved = |i: usize, k: usize| {
            let p = self
                .moved
                .get(self.node(i, 0, k))
                .copied()
                .unwrap_or_else(|| {
                    let [x, z, _] = reference(i, k);
                    Vector3::new(x, 0.0, z)
                });
            [p.x, p.z, 0.001]
        };
        let mut scene = Vec::new();
        let mut grid = |place: &dyn Fn(usize, usize) -> [f64; 3], role: Role| {
            for i in 0..=n {
                scene.push(line((0..=4 * n).map(|k| place(i, k)).collect(), role));
            }
            for k in 0..=4 * n {
                scene.push(line((0..=n).map(|i| place(i, k)).collect(), role));
            }
        };
        grid(&reference, Role::Guide);
        grid(&moved, Role::Muscle);
        let top = moved(n, 4 * n);
        scene.push(Item::Arrow {
            from: [top[0] + 0.002, top[1], top[2]],
            to: [top[0] + 0.014, top[1], top[2]],
            role: Role::Force,
            label: format!("push {PUSH} N"),
        });
        scene.push(Item::Ruler {
            from: [0.0, -0.006, 0.0],
            to: [SIDE, -0.006, 0.0],
            ticks: 4,
            major: 4,
            value_from: 0.0,
            value_to: SIDE * 1e3,
            unit: "mm".into(),
        });
        let beside = -0.008;
        scene.push(line(
            vec![[beside, 0.0, 0.0], [beside, LENGTH, 0.0]],
            Role::Guide,
        ));
        for tick in 0..=4 {
            let y = LENGTH * f64::from(tick) / 4.0;
            scene.push(line(
                vec![[beside - 0.001, y, 0.0], [beside + 0.001, y, 0.0]],
                Role::Guide,
            ));
            scene.push(label(
                [beside - 0.007, y, 0.0],
                format!("{:.0} mm", y * 1e3),
            ));
        }
        scene.push(label([0.5 * SIDE, -0.014, 0.0], "bottom end held fast"));
        scene.push(label(
            [SIDE + 0.055, 0.55 * LENGTH, 0.0],
            format!(
                "free end moves {:.3} mm, drawn {MAGNIFY:.0}× larger",
                sample.tip[1] * 1e3
            ),
        ));
        scene
    }

    fn try_frame(&self) -> Result<Frame, LabError> {
        let sample = self
            .current()
            .ok_or_else(|| LabError::Model("the block has not been solved".into()))?;
        let curve = |value: &dyn Fn(&Sample) -> f64| -> Vec<[f64; 2]> {
            self.samples
                .iter()
                .map(|sample| [sample.exponent, value(sample)])
                .collect()
        };
        let notice = match &self.failure {
            Some(reason) => format!("Stopped: {reason}."),
            None if self.finished() => {
                "The bulk modulus has reached about 31 600 times the shear modulus. Press Reset \
                 to run it again."
                    .into()
            }
            None => String::new(),
        };
        Ok(Frame {
            time: self.presses.time(),
            readouts: vec![
                readout("Bulk modulus ÷ shear modulus", sample.ratio(), ""),
                readout("Poisson's ratio", sample.poisson(), ""),
                readout("Unknowns solved for", self.unknowns as f64, ""),
                readout("Multigrid levels", self.levels as f64, ""),
                readout(
                    "Iterations, corner-by-corner conjugate gradients",
                    sample.jacobi as f64,
                    "",
                ),
                readout(
                    "Iterations, multigrid conjugate gradients",
                    sample.multigrid as f64,
                    "",
                ),
                readout(
                    "Iterations, MINRES with pressure as an unknown",
                    sample.mixed as f64,
                    "",
                ),
                readout(
                    "Residual left by one multigrid cycle on its own",
                    sample.rate,
                    "",
                ),
                readout(
                    "Sideways movement of the free end",
                    sample.tip[1] * 1e3,
                    "mm",
                ),
                readout(
                    "Largest difference between the three answers",
                    sample.disagreement() * 1e6,
                    "µm",
                ),
            ],
            scene: self.scene(sample),
            plots: vec![
                PlotData {
                    name: "iterations".into(),
                    series: vec![
                        series(
                            "corner-by-corner conjugate gradients",
                            curve(&|s| s.jacobi as f64),
                            SeriesKind::Model,
                        ),
                        series(
                            "multigrid conjugate gradients",
                            curve(&|s| s.multigrid as f64),
                            SeriesKind::Model,
                        ),
                        series(
                            "MINRES, pressure as an unknown",
                            curve(&|s| s.mixed as f64),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: Some([sample.exponent, sample.multigrid as f64]),
                },
                PlotData {
                    name: "rate".into(),
                    series: vec![series(
                        "one multigrid cycle",
                        curve(&|s| s.rate),
                        SeriesKind::Model,
                    )],
                    cursor: Some([sample.exponent, sample.rate]),
                },
            ],
            notice,
        })
    }
}

impl Lab for SolverRaceLab {
    fn describe(&self) -> Description {
        Description {
            name: "solver-race".into(),
            title: "Three iterative solvers against a block that will not squeeze".into(),
            summary: "A block of tissue 24 mm square and 96 mm long, held fast at its bottom \
                      end and pushed gently sideways at its top. Its shear modulus stays at \
                      5.23 kPa, that of relaxed muscle in the arm model. Each press of Step \
                      multiplies its bulk modulus by about 3.2 and solves the linear system of \
                      the first Newton step three ways, each to a hundred-millionth of its \
                      starting residual: conjugate gradients with the corner-by-corner \
                      preconditioner, conjugate gradients with one cycle of the simulator's \
                      smoothed-aggregation multigrid as the preconditioner, and MINRES on the \
                      form that keeps each brick's pressure as an unknown, with that multigrid \
                      inside its preconditioner. The tissue has no fibres, the block touches \
                      nothing, and only the first Newton step is solved. The direct solver the \
                      desktop simulator uses is not part of the browser build."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "iterations",
                    "Iterations each solver needs",
                    "bulk ÷ shear modulus: 1 followed by this many zeros",
                    "iterations",
                ),
                plot_spec(
                    "rate",
                    "Residual left by one multigrid cycle",
                    "bulk ÷ shear modulus: 1 followed by this many zeros",
                    "fraction left per cycle",
                ),
            ],
            sources: vec![
                source(
                    "shewchuk-1994",
                    "Conjugate gradients and preconditioning (sections 8 and 12).",
                ),
                source(
                    "vanek-mandel-brezina-1996",
                    "Smoothed aggregation, the way the multigrid builds its coarse levels.",
                ),
                source(
                    "adams2003-chebyshev",
                    "The Chebyshev polynomial the multigrid smooths with.",
                ),
                source(
                    "paige-saunders-1975",
                    "MINRES, for the symmetric system that is not positive definite.",
                ),
                source(
                    "zhu2010-multigrid",
                    "A multigrid on the displacements alone slows as the tissue nears \
                     incompressibility (section 9.1).",
                ),
            ],
            camera: Camera {
                target: [0.04, 0.045, 0.0],
                extent: [0.14, 0.13],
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
        match self.solve(0) {
            Ok(sample) => self.samples.push(sample),
            Err(error) => self.failure = Some(error.to_string()),
        }
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let room = if self.finished() {
            0
        } else {
            (LAST_SAMPLE + 1 - self.samples.len()) as u32
        };
        for _ in 0..self.presses.take(seconds, room) {
            if self.finished() {
                break;
            }
            match self.solve(self.samples.len()) {
                Ok(sample) => self.samples.push(sample),
                Err(error) => self.failure = Some(error.to_string()),
            }
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.try_frame()
            .unwrap_or_else(|error| failed_frame(self.presses.time(), &error))
    }
}
