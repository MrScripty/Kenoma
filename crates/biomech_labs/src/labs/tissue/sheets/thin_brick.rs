//! A thin sheet one brick thick, clamped at one end and bent by a load at
//! the other, against the deflection of beam theory: shear locking.

use biomech::tissue::pointwise_volume::{PointwiseError, PointwiseOptions, PointwiseSolid};
use biomech::tissue::solid::{equilibrium, Material};
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::super::block::{model_error, plate, point, Block};
use super::super::{
    arrow, dashed_series, label, line, model_series, newton_options, plot_spec, readout, ruler_mm,
    source, upright_ruler_mm,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Length of the sheet, in metres: eight of the tissue arm's 8 mm cubes.
const LENGTH: f64 = 0.064;
/// Width of the sheet across the bend, in metres: one 8 mm cube.
const WIDTH: f64 = 0.008;
/// Shear modulus of the sheet, in pascals: vulcanised rubber, as in the
/// chapter on bricks (source `bower-solids`, section 3.5.7). The ratio of
/// the bricks' deflection to beam theory's does not depend on it.
const SHEAR_MODULUS: f64 = 4.0e5;
/// Bulk modulus ÷ shear modulus: a material that keeps its volume.
const BULK_RATIO: f64 = 100.0;
/// Deflection of the free end that beam theory gives under the load
/// applied, in metres. The load is chosen for each thickness so that this
/// stays the same; locking shows as the bricks falling short of it.
const BEAM_DEFLECTION: f64 = 0.003;
/// Seconds Play takes to raise the load from zero to its full value.
const LOAD_SECONDS: f64 = 2.0;
/// Bricks along the sheet that the reader may choose.
const ALONG: [usize; 2] = [8, 16];
/// Thicknesses at which the plot is made, in metres.
const PLOT_THICKNESSES: [f64; 6] = [0.008, 0.006, 0.004, 0.002, 0.0015, 0.001];
/// The worked example's thickness, in metres.
const EXAMPLE_THICKNESS: f64 = 0.002;

/// Young's modulus, Poisson's ratio and the plane-strain modulus
/// `E / (1 − ν²)` of the sheet's material.
fn moduli() -> (f64, f64, f64) {
    let (mu, kappa) = (SHEAR_MODULUS, BULK_RATIO * SHEAR_MODULUS);
    let young = 9.0 * kappa * mu / (3.0 * kappa + mu);
    let poisson = (3.0 * kappa - 2.0 * mu) / (2.0 * (3.0 * kappa + mu));
    (young, poisson, young / (1.0 - poisson * poisson))
}

/// Bending stiffness of the sheet's cross-section in plane strain,
/// `E′ w t³ / 12`, in N·m².
fn bending_stiffness(thickness: f64) -> f64 {
    moduli().2 * WIDTH * thickness.powi(3) / 12.0
}

/// The load on the free end that makes beam theory bend it by
/// [`BEAM_DEFLECTION`]: `δ · 3 E′I / L³`, in newtons.
fn load_for(thickness: f64) -> f64 {
    BEAM_DEFLECTION * 3.0 * bending_stiffness(thickness) / LENGTH.powi(3)
}

fn pointwise_error(error: PointwiseError) -> LabError {
    LabError::Model(error.to_string())
}

/// What was found for one sheet.
#[derive(Clone, Copy)]
struct Bent {
    thickness: f64,
    along: usize,
    load: f64,
    /// Distance the free end has moved down, in metres.
    deflection: f64,
    steps: usize,
}

impl Bent {
    /// Beam theory's deflection under the load applied, in metres.
    fn beam(&self) -> f64 {
        self.load / load_for(self.thickness) * BEAM_DEFLECTION
    }

    /// The bricks' deflection divided by beam theory's.
    fn ratio(&self) -> f64 {
        if self.load > 0.0 {
            self.deflection / self.beam()
        } else {
            1.0
        }
    }

    /// A brick's length along the sheet divided by its thickness.
    fn aspect(&self) -> f64 {
        LENGTH / self.along as f64 / self.thickness
    }
}

/// Bends a sheet `thickness` thick, cut into `along` bricks one brick
/// thick and one wide, with one volume ratio for each brick (`averaged`) or
/// one at each sample point. Every node is held against moving across the
/// width, so the sheet bends as a slice of a wide plate would (plane
/// strain).
/// `share` is the part of the full load applied, from 0 to 1.
fn bend(
    thickness: f64,
    along: usize,
    averaged: bool,
    share: f64,
    start: Option<&[Vector3<f64>]>,
) -> Result<(Block, Vec<Vector3<f64>>, Bent), LabError> {
    let material = Material {
        shear_modulus: SHEAR_MODULUS,
        bulk_modulus: BULK_RATIO * SHEAR_MODULUS,
        fibre_law: None,
    };
    let block = Block::new(
        Vector3::new(LENGTH, thickness, WIDTH),
        [along, 1, 1],
        material,
        Vector3::x(),
    )?;
    let mut held: Vec<Held> = vec![[false, false, true]; block.node_count()];
    for node in block.end(false) {
        if let Some(flags) = held.get_mut(node) {
            *flags = [true; 3];
        }
    }
    let load = share * load_for(thickness);
    let loads = block.end_load(Vector3::new(0.0, -load, 0.0));
    // Play starts each step from the last balanced shape.
    let mut x = match start {
        Some(shape) if shape.len() == block.node_count() => shape.to_vec(),
        _ => block.solid.reference().to_vec(),
    };
    // A thousandth of the load. The browser solves each step by
    // conjugate gradients, which on a thin, nearly incompressible sheet
    // cannot be relied on to go much lower.
    let tolerance = (1e-3 * load_for(thickness)).max(1e-12);
    let unbalanced = |steps: usize, residual: f64| {
        LabError::Model(format!(
            "the search for the balanced shape stopped after {steps} steps with \
             {residual:.2e} N unbalanced"
        ))
    };
    let steps = if averaged {
        let report = equilibrium(
            &block.solid,
            &mut x,
            &held,
            &loads,
            &[],
            &newton_options(tolerance, 200),
        )
        .map_err(model_error)?;
        if !report.converged {
            return Err(unbalanced(report.iterations, report.residual));
        }
        report.iterations
    } else {
        let pointwise = PointwiseSolid::new(
            block.solid.reference().to_vec(),
            block.solid.elements().iter().map(|e| e.nodes).collect(),
            SHEAR_MODULUS,
            BULK_RATIO * SHEAR_MODULUS,
        )
        .map_err(pointwise_error)?;
        let options = PointwiseOptions {
            force_tolerance: tolerance,
            max_iterations: 200,
            linear_tolerance: 1e-9,
            max_linear_iterations: 4000,
        };
        let report = pointwise
            .equilibrium(&mut x, &held, &loads, &options)
            .map_err(pointwise_error)?;
        if !report.converged {
            return Err(unbalanced(report.iterations, report.residual));
        }
        report.iterations
    };
    let tip = block.end(true);
    let deflection = Block::mean(block.solid.reference(), &tip).y - Block::mean(&x, &tip).y;
    Ok((
        block,
        x,
        Bent {
            thickness,
            along,
            load,
            deflection,
            steps,
        },
    ))
}

pub(crate) struct ThinBrickLab {
    panel: Panel,
    time: f64,
    block: Block,
    x: Vec<Vector3<f64>>,
    shown: Bent,
    /// Deflection ÷ beam theory against brick length ÷ thickness, eight
    /// bricks along, for the two kinds of brick.
    table: [Vec<[f64; 2]>; 2],
}

impl ThinBrickLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "thickness",
                "Thickness of the sheet",
                "mm",
                (1.0, 8.0, 0.5),
                1000.0 * EXAMPLE_THICKNESS,
                true,
            )
            .choice(
                "along",
                "Bricks along the sheet",
                &["8, each 8 mm long", "16, each 4 mm long"],
                0,
            )
            .choice(
                "brick",
                "Volume ratio of a brick taken",
                &[
                    "As one average for the brick",
                    "At each of its 8 sample points",
                ],
                0,
            );
        let mut table = [Vec::new(), Vec::new()];
        for (row, averaged) in table.iter_mut().zip([true, false]) {
            for thickness in PLOT_THICKNESSES {
                let (_, _, bent) = bend(thickness, ALONG[0], averaged, 1.0, None)?;
                row.push([bent.aspect(), bent.ratio()]);
            }
        }
        let (block, x, shown) = bend(EXAMPLE_THICKNESS, ALONG[0], true, 1.0, None)?;
        Ok(Self {
            panel,
            time: 0.0,
            block,
            x,
            shown,
            table,
        })
    }

    /// The share of the full load at the current time: all of it while the
    /// lab is at rest, and a steady rise to it while it runs.
    fn share(&self) -> f64 {
        if self.time == 0.0 {
            1.0
        } else {
            (self.time / LOAD_SECONDS).min(1.0)
        }
    }

    fn solve(&mut self) -> Result<(), LabError> {
        let thickness = 1e-3 * self.panel.get("thickness");
        let along = ALONG[(self.panel.get("along") as usize).min(ALONG.len() - 1)];
        let averaged = self.panel.get("brick") < 0.5;
        let start = (self.time > 0.0).then_some(self.x.as_slice());
        let (block, x, shown) = bend(thickness, along, averaged, self.share(), start)?;
        self.block = block;
        self.x = x;
        self.shown = shown;
        Ok(())
    }

    fn restart(&mut self) -> Result<(), LabError> {
        self.time = 0.0;
        self.solve()
    }
}

impl Lab for ThinBrickLab {
    fn describe(&self) -> Description {
        Description {
            name: "thin-brick-locking".into(),
            title: "A thin sheet of bricks that will not bend".into(),
            summary: "A sheet 64 mm long and 8 mm wide, one brick thick, is clamped to a wall \
                      at its left end and loaded downwards at its free end. Its nodes cannot \
                      move across its width, so it bends as a slice of a wide sheet would. \
                      For every thickness the full load is chosen so that beam theory bends the \
                      free end by 3 mm: the purple curve. Play raises the load from zero. The sheet is rubber that keeps its \
                      volume; the share of beam theory's deflection does not depend on how \
                      stiff it is. Left out: shell elements and membranes with a bending \
                      term, which are the cures, and the sheet's own weight."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "ratio",
                "Deflection against beam theory, 8 bricks along",
                "brick length ÷ thickness",
                "deflection ÷ beam theory",
            )],
            sources: vec![
                source(
                    "bower-solids",
                    "Shear modulus of vulcanised rubber, 0.4 MPa (section 3.5.7); Young's \
                     modulus and Poisson's ratio from the shear and bulk moduli (section \
                     3.2.5); the eight-node brick and its volume ratio averaged over the \
                     element (sections 8.1 and 8.6.3).",
                ),
                source(
                    "dourmashkin-elastic-properties",
                    "Deflection of a beam fixed at one end and loaded at the other, \
                     F L³ / (3 Y I), and its deflection curve (section 26.7).",
                ),
            ],
            camera: Camera {
                target: [0.034, -0.004, 0.0],
                extent: [0.11, 0.05],
                azimuth: 18.0,
                elevation: 12.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.restart()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        // The settings were balanced when they were made; if the search
        // failed now, the last good shape would stay on show.
        let _ = self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let before = self.share();
        let started = self.time > 0.0;
        self.time = (self.time + seconds.max(0.0)).min(LOAD_SECONDS);
        if !started || (self.share() - before).abs() > 1e-15 {
            self.solve()?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let shown = self.shown;
        let front = 0.5 * WIDTH;
        let stiffness = bending_stiffness(shown.thickness);
        let theory = |x: f64| -shown.load * x * x * (3.0 * LENGTH - x) / (6.0 * stiffness);
        let mut scene = vec![
            plate(0.0, -1.0, 0.003, [0.012, 0.008], Role::Bone),
            self.block.mesh(&self.x, Role::Cartilage),
        ];
        scene.extend(self.block.brick_lines(&self.x, Role::Guide));
        scene.extend(self.block.outline(|p| *p, Role::Reference));
        scene.push(line(
            (0..=40)
                .map(|index| {
                    let x = LENGTH * f64::from(index) / 40.0;
                    [x, theory(x), front + 0.0005]
                })
                .collect(),
            Role::Accent,
        ));
        let tip = Block::mean(&self.x, &self.block.end(true));
        let below = tip - Vector3::new(0.0, 0.5 * shown.thickness + 0.001, 0.0);
        scene.extend([
            label(
                [0.55 * LENGTH, -BEAM_DEFLECTION - 0.006, front],
                format!("beam theory: {:.2} mm down", 1000.0 * shown.beam()),
            ),
            label(
                [0.45 * LENGTH, 0.5 * shown.thickness + 0.005, 0.0],
                format!("free end {:.3} mm down", 1000.0 * shown.deflection),
            ),
            label([-0.002, 0.012, 0.0], "wall"),
            arrow(
                point(&below),
                point(&(below - Vector3::new(0.0, 0.006, 0.0))),
                Role::Load,
                String::new(),
            ),
            label(
                [LENGTH - 0.012, -BEAM_DEFLECTION - 0.012, front],
                format!("load {:.3} mN", 1000.0 * shown.load),
            ),
            ruler_mm(0.0, LENGTH, -0.018, front, 0.008, 2),
            upright_ruler_mm(LENGTH + 0.016, -0.006, 0.004, front, 0.001, 5),
        ]);
        let aspect = shown.aspect();
        let readouts = vec![
            readout("Thickness of the sheet", 1000.0 * shown.thickness, "mm"),
            readout(
                "Length of a brick along the sheet",
                1000.0 * LENGTH / shown.along as f64,
                "mm",
            ),
            readout("Brick length ÷ thickness", aspect, ""),
            readout("Load on the free end", 1000.0 * shown.load, "mN"),
            readout(
                "Deflection of the free end: bricks",
                1000.0 * shown.deflection,
                "mm",
            ),
            readout(
                "Deflection of the free end: beam theory",
                1000.0 * shown.beam(),
                "mm",
            ),
            readout("Bricks ÷ beam theory", shown.ratio(), ""),
            readout(
                "Bending stiffness per metre of width, E′t³/12",
                1000.0 * stiffness / WIDTH,
                "mN·m",
            ),
            readout("Steps of the search for balance", shown.steps as f64, ""),
        ];
        let [averaged, pointwise] = &self.table;
        let x_max = averaged.iter().map(|p| p[0]).fold(1.0, f64::max);
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![PlotData {
                name: "ratio".into(),
                series: vec![
                    model_series("one average volume ratio for each brick", averaged.clone()),
                    model_series("a volume ratio at each sample point", pointwise.clone()),
                    dashed_series("beam theory", vec![[1.0, 1.0], [x_max, 1.0]]),
                ],
                cursor: if shown.along == ALONG[0] {
                    Some([aspect, shown.ratio()])
                } else {
                    None
                },
            }],
            notice: if self.time >= LOAD_SECONDS {
                "The load has reached its full value. Press Reset to watch it again.".into()
            } else {
                String::new()
            },
        }
    }
}
