//! A rubber bar clamped at one end and loaded at the other, made of bricks
//! that take one average volume ratio each or one at every sample point,
//! against the deflection of beam theory.

use biomech::tissue::pointwise_volume::{PointwiseError, PointwiseOptions, PointwiseSolid};
use biomech::tissue::solid::{equilibrium, Material};
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{model_error, plate, point, Block};
use super::{
    arrow, dashed_series, label, line, model_series, newton_options, plot_spec, readout, ruler_mm,
    source, upright_ruler_mm,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Seconds Play takes to raise the load from zero to the value set.
const LOAD_SECONDS: f64 = 2.0;
/// Length of the bar, in metres.
const LENGTH: f64 = 0.06;
/// Side of its square cross-section, in metres.
const SIDE: f64 = 0.01;
/// Bricks along the bar and across each side.
const BRICKS: [usize; 3] = [12, 2, 2];
/// Shear modulus of vulcanised rubber, in pascals: the neo-Hookean fit to
/// Treloar's measurements (source `bower-solids`, section 3.5.7).
const SHEAR_MODULUS: f64 = 4.0e5;
/// The bulk moduli offered, as multiples of the shear modulus.
const BULK_RATIOS: [f64; 4] = [1000.0, 100.0, 10.0, 1.0];
/// The load of the worked example, in newtons, at which the plot is made.
const EXAMPLE_LOAD: f64 = 0.05;

/// The same bar built from the simulator's brick and from the brick that
/// samples the volume ratio point by point.
struct Bar {
    block: Block,
    pointwise: PointwiseSolid,
    bulk_modulus: f64,
}

/// What was found for one load.
#[derive(Clone, Copy)]
struct Bent {
    load: f64,
    /// Distance the free end has moved down, in metres.
    deflection: f64,
    volume_ratio: f64,
    steps: usize,
}

fn pointwise_error(error: PointwiseError) -> LabError {
    LabError::Model(error.to_string())
}

impl Bar {
    fn new(ratio: f64) -> Result<Self, LabError> {
        let bulk_modulus = ratio * SHEAR_MODULUS;
        let material = Material {
            shear_modulus: SHEAR_MODULUS,
            bulk_modulus,
            fibre_law: None,
        };
        let block = Block::new(
            Vector3::new(LENGTH, SIDE, SIDE),
            BRICKS,
            material,
            Vector3::x(),
        )?;
        let pointwise = PointwiseSolid::new(
            block.solid.reference().to_vec(),
            block.solid.elements().iter().map(|e| e.nodes).collect(),
            SHEAR_MODULUS,
            bulk_modulus,
        )
        .map_err(pointwise_error)?;
        Ok(Self {
            block,
            pointwise,
            bulk_modulus,
        })
    }

    fn rest(&self) -> Vec<Vector3<f64>> {
        self.block.solid.reference().to_vec()
    }

    /// Young's modulus that goes with the bar's shear and bulk moduli.
    fn young(&self) -> f64 {
        9.0 * self.bulk_modulus * SHEAR_MODULUS / (3.0 * self.bulk_modulus + SHEAR_MODULUS)
    }

    /// Deflection of the free end by beam theory under `load`, in metres.
    fn beam_deflection(&self, load: f64) -> f64 {
        load * LENGTH.powi(3) / (3.0 * self.young() * SIDE.powi(4) / 12.0)
    }

    /// Lets the bar settle under `load`, starting from the shape `x`. With
    /// `averaged` it is made of the simulator's bricks; without, of bricks
    /// that take the volume ratio at each sample point.
    fn bend(
        &self,
        mut x: Vec<Vector3<f64>>,
        load: f64,
        averaged: bool,
    ) -> Result<(Vec<Vector3<f64>>, Bent), LabError> {
        let block = &self.block;
        let mut held: Vec<Held> = vec![[false; 3]; block.node_count()];
        for node in block.end(false) {
            if let Some(flags) = held.get_mut(node) {
                *flags = [true; 3];
            }
        }
        let loads = block.end_load(Vector3::new(0.0, -load, 0.0));
        // One ten-thousandth of the load. The browser solves each step's
        // equations by conjugate gradients, which on this slender, nearly
        // incompressible bar cannot be relied on to go much lower.
        let tolerance = (1e-4 * load).max(1e-9);
        let unbalanced = |steps: usize, residual: f64| {
            LabError::Model(format!(
                "the search for the balanced shape stopped after {steps} steps with \
                 {residual:.2e} N unbalanced"
            ))
        };
        let (steps, volume_ratio) = if averaged {
            let options = newton_options(tolerance, 60);
            let report = equilibrium(&block.solid, &mut x, &held, &loads, &[], &options)
                .map_err(model_error)?;
            if !report.converged {
                return Err(unbalanced(report.iterations, report.residual));
            }
            let state = block.solid.assemble(&x, &[], None).map_err(model_error)?;
            (report.iterations, state.total_volume_ratio)
        } else {
            let options = PointwiseOptions {
                force_tolerance: tolerance,
                max_iterations: 60,
                linear_tolerance: 1e-9,
                max_linear_iterations: 4000,
            };
            let report = self
                .pointwise
                .equilibrium(&mut x, &held, &loads, &options)
                .map_err(pointwise_error)?;
            if !report.converged {
                return Err(unbalanced(report.iterations, report.residual));
            }
            let state = self.pointwise.assemble(&x, None).map_err(pointwise_error)?;
            (report.iterations, state.total_volume_ratio)
        };
        let tip = block.end(true);
        let deflection = Block::mean(block.solid.reference(), &tip).y - Block::mean(&x, &tip).y;
        Ok((
            x,
            Bent {
                load,
                deflection,
                volume_ratio,
                steps,
            },
        ))
    }
}

pub(crate) struct BendingLab {
    panel: Panel,
    time: f64,
    /// One bar for each bulk modulus offered, in the order of [`BULK_RATIOS`].
    bars: Vec<Bar>,
    x: Vec<Vector3<f64>>,
    shown: Bent,
    /// Deflection divided by beam theory at the example load, for the
    /// averaged brick and the pointwise brick at each bulk modulus.
    table: [Vec<[f64; 2]>; 2],
}

impl BendingLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice(
                "brick",
                "Volume ratio of a brick taken",
                &[
                    "As one average for the brick",
                    "At each of its 8 sample points",
                ],
                0,
            )
            .choice(
                "bulk",
                "Bulk modulus ÷ shear modulus",
                &[
                    "1000: keeps its volume",
                    "100",
                    "10",
                    "1: changes volume as easily as shape",
                ],
                0,
            )
            .range(
                "load",
                "Load on the free end",
                "N",
                (0.01, 0.1, 0.01),
                EXAMPLE_LOAD,
                true,
            );
        let mut bars = Vec::with_capacity(BULK_RATIOS.len());
        let mut table = [Vec::new(), Vec::new()];
        for ratio in BULK_RATIOS {
            let bar = Bar::new(ratio)?;
            let beam = bar.beam_deflection(EXAMPLE_LOAD);
            for (row, averaged) in table.iter_mut().zip([true, false]) {
                let (_, bent) = bar.bend(bar.rest(), EXAMPLE_LOAD, averaged)?;
                row.push([ratio.log10(), bent.deflection / beam]);
            }
            bars.push(bar);
        }
        let mut lab = Self {
            panel,
            time: 0.0,
            bars,
            x: Vec::new(),
            shown: Bent {
                load: 0.0,
                deflection: 0.0,
                volume_ratio: 1.0,
                steps: 0,
            },
            table,
        };
        lab.restart()?;
        Ok(lab)
    }

    fn averaged(&self) -> bool {
        self.panel.get("brick") < 0.5
    }

    fn bulk_index(&self) -> usize {
        (self.panel.get("bulk") as usize).min(BULK_RATIOS.len() - 1)
    }

    /// The bar for the bulk modulus chosen. The list is never empty.
    fn bar(&self) -> Result<&Bar, LabError> {
        self.bars
            .get(self.bulk_index())
            .ok_or_else(|| LabError::Model("no bar has been built".into()))
    }

    /// The load at the current time: the value set while the lab is at rest,
    /// and a steady rise to it while it runs.
    fn load(&self) -> f64 {
        let target = self.panel.get("load");
        if self.time == 0.0 {
            target
        } else {
            target * (self.time / LOAD_SECONDS).min(1.0)
        }
    }

    /// Settles the bar under the load set, starting from its rest shape.
    fn restart(&mut self) -> Result<(), LabError> {
        self.time = 0.0;
        let bar = self.bar()?;
        let (x, bent) = bar.bend(bar.rest(), self.load(), self.averaged())?;
        self.x = x;
        self.shown = bent;
        Ok(())
    }
}

impl Lab for BendingLab {
    fn describe(&self) -> Description {
        Description {
            name: "brick-bending".into(),
            title: "A bar of bricks that bends, and one that locks".into(),
            summary: "A rubber bar 60 mm long and 10 mm square, cut into 48 bricks, is \
                      clamped to a wall at its left end and loaded downwards at its free \
                      end. The thin outline is the unloaded bar and the purple curve is where \
                      beam theory puts the bar's centre line. \
                      One setting chooses how each brick charges for a change of volume: \
                      once, on its average volume ratio, as the simulator does, or \
                      separately at each of its eight sample points. The bar has no weight \
                      of its own, and the load keeps pointing downwards as the bar bends."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "ratio",
                "Deflection against beam theory at a load of 0.05 N",
                "bulk modulus ÷ shear modulus, as a power of ten",
                "deflection ÷ beam theory",
            )],
            sources: vec![
                source(
                    "bower-solids",
                    "Shear modulus of vulcanised rubber, 0.4 MPa (section 3.5.7); Young's \
                     modulus from the shear and bulk moduli (section 3.2.5); volumetric \
                     locking and its cure by an average volume ratio for each element \
                     (sections 8.6.2 and 8.6.3).",
                ),
                source(
                    "dourmashkin-elastic-properties",
                    "Deflection of a beam fixed at one end and loaded at the other, \
                     F L³ / (3 Y I), and its deflection curve (section 26.7).",
                ),
            ],
            camera: Camera {
                target: [0.033, -0.007, 0.0],
                extent: [0.104, 0.052],
                azimuth: 22.0,
                elevation: 14.0,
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
        // These settings were balanced when they were made; if the search
        // failed now, the last good shape would stay on show.
        let _ = self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let bar = self.bar()?;
        // Play starts from the unloaded bar.
        let start = if self.time == 0.0 {
            bar.rest()
        } else {
            self.x.clone()
        };
        self.time = (self.time + seconds.max(0.0)).min(LOAD_SECONDS);
        if (self.load() - self.shown.load).abs() > 1e-15 {
            let bar = self.bar()?;
            let (x, bent) = bar.bend(start, self.load(), self.averaged())?;
            self.x = x;
            self.shown = bent;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let shown = self.shown;
        let front = 0.5 * SIDE;
        let mut scene = vec![plate(0.0, -1.0, 0.003, [0.016, 0.012], Role::Bone)];
        let mut readouts = Vec::new();
        let mut notice = String::new();
        let mut cursor = None;
        match self.bar() {
            Ok(bar) => {
                let young = bar.young();
                let beam = bar.beam_deflection(shown.load);
                let stiffness = young * SIDE.powi(4) / 12.0;
                let theory = |x: f64| -shown.load * x * x * (3.0 * LENGTH - x) / (6.0 * stiffness);
                scene.push(bar.block.mesh(&self.x, Role::Cartilage));
                scene.extend(bar.block.brick_lines(&self.x, Role::Guide));
                scene.extend(bar.block.outline(|p| *p, Role::Reference));
                scene.push(line(
                    (0..=40)
                        .map(|index| {
                            let x = LENGTH * f64::from(index) / 40.0;
                            [x, theory(x), front + 0.0006]
                        })
                        .collect(),
                    Role::Accent,
                ));
                let tip = Block::mean(&self.x, &bar.block.end(true));
                let below = tip - Vector3::new(0.0, 0.5 * SIDE + 0.001, 0.0);
                scene.extend([
                    label(
                        [0.6 * LENGTH, -0.5 * SIDE - beam - 0.003, front],
                        format!("beam theory: {:.2} mm down", 1000.0 * beam),
                    ),
                    label(
                        [0.5 * LENGTH, 0.5 * SIDE + 0.005, 0.0],
                        format!("free end {:.2} mm down", 1000.0 * shown.deflection),
                    ),
                    label([-0.002, 0.016, 0.0], "wall"),
                    label(
                        [LENGTH + 0.006, 0.5 * SIDE + 0.002, -0.5 * SIDE],
                        "unloaded",
                    ),
                    arrow(
                        point(&below),
                        point(&(below - Vector3::new(0.0, 0.003 + 0.06 * shown.load, 0.0))),
                        Role::Load,
                        format!("load {:.3} N", shown.load),
                    ),
                ]);
                let ratio = if beam > 0.0 {
                    shown.deflection / beam
                } else {
                    1.0
                };
                cursor = Some([(bar.bulk_modulus / SHEAR_MODULUS).log10(), ratio]);
                readouts.extend([
                    readout("Load on the free end", shown.load, "N"),
                    readout(
                        "Deflection of the free end: bricks",
                        1000.0 * shown.deflection,
                        "mm",
                    ),
                    readout(
                        "Deflection of the free end: beam theory",
                        1000.0 * beam,
                        "mm",
                    ),
                    readout("Bricks ÷ beam theory", ratio, ""),
                    readout("Young's modulus from the two moduli", 1.0e-6 * young, "MPa"),
                    readout("Volume ÷ volume at rest", shown.volume_ratio, ""),
                    readout("Steps of the search for balance", shown.steps as f64, ""),
                ]);
            }
            Err(error) => notice = error.to_string(),
        }
        scene.push(ruler_mm(0.0, 0.06, -0.027, front, 0.005, 2));
        scene.extend(upright_ruler_mm(
            LENGTH + 0.024,
            -0.02,
            0.005,
            front,
            0.001,
            5,
        ));
        if notice.is_empty() && self.time >= LOAD_SECONDS {
            notice = "The load has reached the value set. Press Reset to watch it again.".into();
        }
        let [averaged, pointwise] = &self.table;
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![PlotData {
                name: "ratio".into(),
                series: vec![
                    model_series("one average volume ratio for each brick", averaged.clone()),
                    model_series("a volume ratio at each sample point", pointwise.clone()),
                    dashed_series("beam theory", vec![[0.0, 1.0], [3.0, 1.0]]),
                ],
                cursor,
            }],
            notice,
        }
    }
}
