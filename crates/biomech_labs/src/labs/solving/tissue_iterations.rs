//! A block of tissue pulled gently while its bulk modulus is raised, and the
//! number of conjugate-gradient iterations its linear system then takes.

use biomech::tissue::solid::{Material, Solid};
use biomech::tissue::sparse::{conjugate_gradient, Held};
use nalgebra::Vector3;

use super::{failed_frame, label, line, plot_spec, readout, series, source, Presses};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Size of the block, in metres: 2 cm square and 4 cm long.
const SIDE: f64 = 0.02;
const LENGTH: f64 = 0.04;
/// Shear modulus of the tissue's ground substance, in pascals.
const SHEAR: f64 = 3.0e3;
/// Total pull on the top face, in newtons.
const PULL: f64 = 0.1;
/// The bulk modulus is the shear modulus times ten to the power `sample / 2`.
const LAST_SAMPLE: usize = 10;
/// The linear solve stops when this fraction of the starting residual is left.
const LINEAR_TOLERANCE: f64 = 1e-8;
const MAX_ITERATIONS: usize = 20_000;
/// Bricks along each short side of the block; twice as many along its length.
const MESHES: [usize; 3] = [2, 3, 4];
const MESH_NAMES: [&str; 3] = ["2 × 2 × 4 bricks", "3 × 3 × 6 bricks", "4 × 4 × 8 bricks"];
const DEFAULT_MESH: usize = 1;
/// Displacements are drawn this many times larger than they are.
const MAGNIFY: f64 = 5.0;

/// What one linear solve found.
#[derive(Clone, Copy)]
struct Sample {
    /// Bulk modulus ÷ shear modulus, as a power of ten.
    exponent: f64,
    iterations: usize,
    /// Displacement of the far top corner, in metres.
    corner: Vector3<f64>,
}

impl Sample {
    fn ratio(&self) -> f64 {
        10f64.powf(self.exponent)
    }

    /// Change of the block's volume, as a fraction: the three strains added.
    fn volume_change(&self) -> f64 {
        self.corner.x / SIDE + self.corner.y / SIDE + self.corner.z / LENGTH
    }
}

pub(crate) struct TissueIterationsLab {
    panel: Panel,
    presses: Presses,
    samples: Vec<Sample>,
    /// Coordinates the solver finds, for the chosen mesh.
    unknowns: usize,
    failure: Option<String>,
}

fn model_error(error: impl std::fmt::Display) -> LabError {
    LabError::Model(error.to_string())
}

/// Stretch of the block if its volume could not change at all, in metres.
/// For a small stretch the pull per unit area of such tissue is three times
/// the shear modulus times the strain.
fn stretch_at_constant_volume() -> f64 {
    PULL * LENGTH / (3.0 * SHEAR * SIDE * SIDE)
}

impl TissueIterationsLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new().choice("mesh", "Bricks in the block", &MESH_NAMES, DEFAULT_MESH);
        let mut lab = Self {
            panel,
            presses: Presses::every(0.5),
            samples: Vec::new(),
            unknowns: 0,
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

    /// Solves the block's first Newton step with the bulk modulus of `sample`.
    fn solve(&mut self, sample: usize) -> Result<Sample, LabError> {
        let exponent = sample as f64 / 2.0;
        let across = self.across();
        let (nx, ny, nz) = (across, across, 2 * across);
        let material = Material {
            shear_modulus: SHEAR,
            bulk_modulus: SHEAR * 10f64.powf(exponent),
            fibre_law: None,
        };
        let solid = Solid::block(
            Vector3::zeros(),
            Vector3::new(SIDE, SIDE, LENGTH),
            [nx, ny, nz],
            material,
            Vector3::z(),
        )
        .map_err(model_error)?;
        let mut stiffness = solid.stiffness_pattern();
        solid
            .assemble(solid.reference(), &[], Some(&mut stiffness))
            .map_err(model_error)?;
        // The block stands on a smooth table (z = 0) against two smooth
        // walls (x = 0 and y = 0), and is pulled evenly on its top face.
        let node = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
        let count = solid.node_count();
        let mut held: Vec<Held> = vec![[false; 3]; count];
        let mut loads = vec![Vector3::zeros(); count];
        for k in 0..=nz {
            for j in 0..=ny {
                for i in 0..=nx {
                    if let Some(flags) = held.get_mut(node(i, j, k)) {
                        *flags = [i == 0, j == 0, k == 0];
                    }
                }
            }
        }
        // Each top brick face shares its part of the pull among its four corners.
        let share = PULL / (4 * nx * ny) as f64;
        for j in 0..ny {
            for i in 0..nx {
                for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    if let Some(load) = loads.get_mut(node(i + di, j + dj, nz)) {
                        load.z += share;
                    }
                }
            }
        }
        self.unknowns = held.iter().flatten().filter(|flag| !**flag).count();
        let (solution, report) =
            conjugate_gradient(&stiffness, &loads, &held, LINEAR_TOLERANCE, MAX_ITERATIONS);
        if report.truncated || report.relative_residual > LINEAR_TOLERANCE {
            return Err(LabError::Model(format!(
                "conjugate gradients stopped after {} iterations with {:.1e} of the residual left",
                report.iterations, report.relative_residual
            )));
        }
        let corner = solution
            .get(node(nx, ny, nz))
            .copied()
            .ok_or_else(|| LabError::Model("the block has no far corner".into()))?;
        Ok(Sample {
            exponent,
            iterations: report.iterations,
            corner,
        })
    }

    fn current(&self) -> Option<&Sample> {
        self.samples.last()
    }

    fn finished(&self) -> bool {
        self.failure.is_some() || self.samples.len() > LAST_SAMPLE
    }

    fn scene(&self, sample: &Sample) -> Vec<Item> {
        // The block's length (its z) is drawn upward; its x to the right and its y toward the viewer.
        let across = self.across();
        let stretched = [
            SIDE + MAGNIFY * sample.corner.x,
            LENGTH + MAGNIFY * sample.corner.z,
            SIDE + MAGNIFY * sample.corner.y,
        ];
        let corner = |size: [f64; 3], bits: usize| {
            [
                if bits & 1 != 0 { size[0] } else { 0.0 },
                if bits & 2 != 0 { size[1] } else { 0.0 },
                if bits & 4 != 0 { size[2] } else { 0.0 },
            ]
        };
        let outline = |size: [f64; 3], role: Role| -> Vec<Item> {
            let ring =
                |bits: [usize; 5]| line(bits.iter().map(|&b| corner(size, b)).collect(), role);
            let mut items = vec![ring([0, 1, 3, 2, 0]), ring([4, 5, 7, 6, 4])];
            items.extend(
                (0..4).map(|low| line(vec![corner(size, low), corner(size, low | 4)], role)),
            );
            items
        };
        let mut scene = vec![Item::Box {
            center: [0.5 * stretched[0], 0.5 * stretched[1], 0.5 * stretched[2]],
            half_extents: [0.5 * stretched[0], 0.5 * stretched[1], 0.5 * stretched[2]],
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            role: Role::Muscle,
        }];
        scene.extend(outline([SIDE, LENGTH, SIDE], Role::Guide));
        // The bricks, drawn on the face toward the viewer.
        let front = stretched[2] + 1e-4;
        for i in 0..=across {
            let x = stretched[0] * i as f64 / across as f64;
            scene.push(line(
                vec![[x, 0.0, front], [x, stretched[1], front]],
                Role::Accent,
            ));
        }
        for k in 0..=2 * across {
            let y = stretched[1] * k as f64 / (2 * across) as f64;
            scene.push(line(
                vec![[0.0, y, front], [stretched[0], y, front]],
                Role::Accent,
            ));
        }
        let top = [0.5 * stretched[0], stretched[1], 0.5 * stretched[2]];
        scene.push(Item::Arrow {
            from: top,
            to: [top[0], top[1] + 0.012, top[2]],
            role: Role::Force,
            label: format!("pull {PULL} N"),
        });
        scene.push(Item::Ruler {
            from: [0.0, -0.004, front],
            to: [SIDE, -0.004, front],
            ticks: 4,
            major: 2,
            value_from: 0.0,
            value_to: SIDE * 1e3,
            unit: "mm".into(),
        });
        // A ruler for the length, standing beside the block.
        let beside = -0.006;
        scene.push(line(
            vec![[beside, 0.0, front], [beside, LENGTH, front]],
            Role::Guide,
        ));
        for tick in 0..=4 {
            let y = LENGTH * f64::from(tick) / 4.0;
            scene.push(line(
                vec![[beside - 0.001, y, front], [beside + 0.001, y, front]],
                Role::Guide,
            ));
            scene.push(label(
                [beside - 0.0055, y, front],
                format!("{:.0} mm", y * 1e3),
            ));
        }
        scene.push(label(
            [0.5 * SIDE, -0.0085, front],
            "smooth table and walls: the block may slide",
        ));
        scene.push(label(
            [stretched[0] + 0.012, 0.5 * LENGTH, front],
            format!(
                "stretch {:.3} mm\n(drawn {MAGNIFY:.0}× larger)",
                sample.corner.z * 1e3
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
        let limit = stretch_at_constant_volume() * 1e3;
        let notice = match &self.failure {
            Some(reason) => format!("Stopped: {reason}."),
            None if self.finished() => {
                "The bulk modulus has reached 100 000 times the shear modulus. Press Reset to \
                 run it again."
                    .into()
            }
            None => String::new(),
        };
        Ok(Frame {
            time: self.presses.time(),
            readouts: vec![
                readout("Bulk modulus ÷ shear modulus", sample.ratio(), ""),
                readout("Shear modulus", SHEAR * 1e-3, "kPa"),
                readout("Bulk modulus", SHEAR * sample.ratio() * 1e-3, "kPa"),
                readout("Unknowns solved for", self.unknowns as f64, ""),
                readout(
                    "Conjugate-gradient iterations",
                    sample.iterations as f64,
                    "",
                ),
                readout("Stretch of the block", sample.corner.z * 1e3, "mm"),
                readout("Stretch if its volume could not change", limit, "mm"),
                readout("Change of volume", 100.0 * sample.volume_change(), "%"),
            ],
            scene: self.scene(sample),
            plots: vec![
                PlotData {
                    name: "iterations".into(),
                    series: vec![series(
                        "conjugate gradients",
                        curve(&|sample| sample.iterations as f64),
                        SeriesKind::Model,
                    )],
                    cursor: Some([sample.exponent, sample.iterations as f64]),
                },
                PlotData {
                    name: "stretch".into(),
                    series: vec![
                        series(
                            "tissue whose volume cannot change",
                            vec![[0.0, limit], [LAST_SAMPLE as f64 / 2.0, limit]],
                            SeriesKind::Exact,
                        ),
                        series(
                            "the block",
                            curve(&|sample| sample.corner.z * 1e3),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: Some([sample.exponent, sample.corner.z * 1e3]),
                },
            ],
            notice,
        })
    }
}

impl Lab for TissueIterationsLab {
    fn describe(&self) -> Description {
        Description {
            name: "tissue-iterations".into(),
            title: "Stiffer against squeezing, slower to solve".into(),
            summary: "A block of tissue 2 cm square and 4 cm long, cut into bricks, standing on \
                      a smooth table against two smooth walls and pulled gently upward. Its \
                      shear modulus stays at 3 kPa. Each press of Step multiplies its bulk \
                      modulus by about 3.2 (ten every two presses) and solves the linear system \
                      of the first Newton step again by conjugate gradients, as the browser \
                      build of the simulator does. The tissue has no fibres here, and only the \
                      first Newton step is taken. The direct solver the desktop simulator uses \
                      is not part of the browser build."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "iterations",
                    "Iterations conjugate gradients need",
                    "bulk ÷ shear modulus: 1 followed by this many zeros",
                    "iterations",
                ),
                plot_spec(
                    "stretch",
                    "Stretch of the block",
                    "bulk ÷ shear modulus: 1 followed by this many zeros",
                    "stretch (mm)",
                ),
            ],
            sources: vec![
                source(
                    "shewchuk-1994",
                    "Conjugate gradients, and the growth of their iteration count with the \
                     condition number of the matrix (sections 9 and 10).",
                ),
                source(
                    "driscoll-braun-fnc",
                    "Preconditioning by the diagonal of the matrix (section 8.8).",
                ),
            ],
            camera: Camera {
                target: [0.014, 0.019, 0.01],
                extent: [0.085, 0.066],
                azimuth: 28.0,
                elevation: 14.0,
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
