//! Soft tissue under its own weight: a column hanging from its top, or a
//! bar held at both ends, for a shear modulus from that of fat to that of
//! active muscle.

use biomech::tissue::dynamics::BodyMass;
use biomech::tissue::solid::{equilibrium, Material};
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{model_error, Axis, Block};
use super::{
    arrow, dashed_series, label, model_series, newton_options, plot_spec, readout, ruler_mm,
    source, upright_ruler_mm,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

/// Density of skeletal muscle, kg/m³ (`ward2005-density`, quoting Mendez
/// and Keys 1960).
const DENSITY: f64 = 1060.0;
/// Acceleration of gravity, m/s².
const GRAVITY: f64 = 9.81;
/// Bulk modulus ÷ shear modulus.
const BULK_RATIO: f64 = 1000.0;
/// The column: 10 mm square, 100 mm long, in 2 × 20 × 2 bricks.
const COLUMN: ([f64; 3], [usize; 3]) = ([0.01, 0.1, 0.01], [2, 20, 2]);
/// The bar: 72 mm long, 12 mm square, in 18 × 3 × 3 bricks.
const BAR: ([f64; 3], [usize; 3]) = ([0.072, 0.012, 0.012], [18, 3, 3]);
/// The weight is applied in parts of at most this much ρ g L / μ each.
const LOAD_PART: f64 = 0.25;
const FORCE_TOLERANCE: f64 = 1e-7;

const BODIES: [&str; 2] = ["column hanging from its top", "bar held at both ends"];

struct Point {
    /// ρ g L / μ.
    scale: f64,
    /// Drop ÷ length.
    drop: f64,
}

pub(crate) struct SagLab {
    panel: Panel,
    block: Block,
    held: Vec<Held>,
    watched: Vec<usize>,
    x: Vec<Vector3<f64>>,
    weight: f64,
    carried: f64,
    /// Points found so far, for each body.
    found: [Vec<Point>; 2],
    /// Seconds the lab has run; each shape is a balance, so nothing changes with it.
    time: f64,
}

impl SagLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice("body", "Body", &BODIES, 0)
            .range(
                "shear",
                "Shear modulus",
                "kPa",
                (0.5, 50.0, 0.5),
                50.0,
                true,
            )
            .choice("gravity", "Gravity", &["off", "on"], 1);
        let (block, held, watched) = Self::build(0, 50.0e3)?;
        let x = block.solid.reference().to_vec();
        let mut lab = Self {
            panel,
            block,
            held,
            watched,
            x,
            weight: 0.0,
            carried: 0.0,
            found: [Vec::new(), Vec::new()],
            time: 0.0,
        };
        lab.solve()?;
        Ok(lab)
    }

    fn body(&self) -> usize {
        usize::from(self.panel.get("body") > 0.5)
    }

    fn shear(&self) -> f64 {
        1000.0 * self.panel.get("shear")
    }

    fn length(&self) -> f64 {
        if self.body() == 0 {
            COLUMN.0[1]
        } else {
            BAR.0[0]
        }
    }

    /// The body's bricks, its held nodes and the nodes whose drop is shown.
    fn build(body: usize, shear: f64) -> Result<(Block, Vec<Held>, Vec<usize>), LabError> {
        let (size, bricks) = if body == 0 { COLUMN } else { BAR };
        let material = Material {
            shear_modulus: shear,
            bulk_modulus: BULK_RATIO * shear,
            fibre_law: None,
        };
        let block = Block::new(Vector3::from(size), bricks, material, Vector3::x())?;
        let mut held = vec![[false; 3]; block.node_count()];
        let (ends, watched) = if body == 0 {
            (block.layer(Axis::Y, bricks[1]), block.layer(Axis::Y, 0))
        } else {
            let mut ends = block.end(false);
            ends.extend(block.end(true));
            (ends, block.layer(Axis::X, bricks[0] / 2))
        };
        for node in ends {
            held[node] = [true; 3];
        }
        Ok((block, held, watched))
    }

    fn solve(&mut self) -> Result<(), LabError> {
        let body = self.body();
        let shear = self.shear();
        let (block, held, watched) = Self::build(body, shear)?;
        self.block = block;
        self.held = held;
        self.watched = watched;
        let solid = &self.block.solid;
        let mass = BodyMass::new(solid, &vec![DENSITY; solid.elements().len()])
            .map_err(|error| LabError::Model(error.to_string()))?;
        let on = self.panel.get("gravity") > 0.5;
        let gravity = Vector3::new(0.0, if on { -GRAVITY } else { 0.0 }, 0.0);
        let loads: Vec<Vector3<f64>> = mass.lumped().iter().map(|m| gravity * *m).collect();
        self.weight = mass.total() * GRAVITY;
        let scale = DENSITY * GRAVITY * self.length() / shear;
        let parts = if on {
            (scale / LOAD_PART).ceil().max(1.0) as usize
        } else {
            1
        };
        let mut x = solid.reference().to_vec();
        let options = newton_options(FORCE_TOLERANCE, 100);
        for part in 1..=parts {
            let share = part as f64 / parts as f64;
            let partial: Vec<Vector3<f64>> = loads.iter().map(|f| f * share).collect();
            let report = equilibrium(solid, &mut x, &self.held, &partial, &[0.0], &options)
                .map_err(model_error)?;
            if !report.converged {
                return Err(LabError::Model(format!(
                    "the search for the balanced shape stopped with {:.2e} N unbalanced",
                    report.residual
                )));
            }
        }
        // What the held nodes carry: the tissue pushes on a node with minus
        // the gradient of its energy, and the support makes up the rest.
        let state = solid.assemble(&x, &[0.0], None).map_err(model_error)?;
        self.carried = state
            .gradient
            .iter()
            .zip(&loads)
            .zip(&self.held)
            .filter(|(_, flags)| flags[1])
            .map(|((g, f), _)| (g - f).y)
            .sum();
        self.x = x;
        if on {
            let drop = self.drop() / self.length();
            let found = &mut self.found[body];
            found.retain(|p| (p.scale - scale).abs() > 1e-9 * scale);
            found.push(Point { scale, drop });
            found.sort_by(|a, b| a.scale.total_cmp(&b.scale));
        }
        Ok(())
    }

    /// Mean downward movement of the watched nodes, in metres.
    fn drop(&self) -> f64 {
        let reference = self.block.solid.reference();
        -self
            .watched
            .iter()
            .map(|&n| self.x[n].y - reference[n].y)
            .sum::<f64>()
            / self.watched.len().max(1) as f64
    }

    /// Linear theory for a column hanging under its own weight:
    /// ρ g L² / (2E), with E = 3μ for a solid that keeps its volume.
    fn column_theory(&self) -> f64 {
        let length = COLUMN.0[1];
        DENSITY * GRAVITY * length * length / (2.0 * 3.0 * self.shear())
    }
}

impl Lab for SagLab {
    fn describe(&self) -> Description {
        Description {
            name: "sag-and-jiggle".into(),
            title: "Tissue that has weight".into(),
            summary: "Soft tissue of the density of muscle, 1,060 kg/m³, given its weight \
                      as a load on every node through the bricks' shape functions. The \
                      column is 10 mm square and 100 mm long, glued at its top; the bar is \
                      12 mm square and 72 mm long, glued at both ends. The shear modulus \
                      runs from about that of fat, 0.5 kPa, to that of working muscle, 50 \
                      kPa. The drop is that of the column's foot, or of the bar's middle. \
                      Left out: the tissue has no fibres, no neighbours and no motion; each \
                      shape is a balance."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "drop",
                "Drop ÷ length against weight ÷ stiffness",
                "ρ g L / μ",
                "drop ÷ length",
            )],
            sources: vec![
                source(
                    "ward2005-density",
                    "Density of fresh skeletal muscle, 1.0597 g/cm³, from Mendez and Keys \
                     1960 as the abstract quotes it, rounded to 1,060 kg/m³.",
                ),
                source(
                    "eby2015",
                    "Shear modulus of relaxed biceps muscle, 5.2 kPa (Table 1): the middle \
                     of the range offered.",
                ),
            ],
            camera: Camera {
                target: [0.03, -0.01, 0.0],
                extent: [0.13, 0.13],
                azimuth: 20.0,
                elevation: 12.0,
            },
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.solve()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        let _ = self.solve();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let body = self.body();
        let drop = self.drop();
        let length = self.length();
        let scale = DENSITY * GRAVITY * length / self.shear();
        let mut scene = vec![self.block.mesh(&self.x, Role::Muscle)];
        scene.extend(self.block.brick_lines(&self.x, Role::Guide));
        scene.extend(self.block.outline(|p| *p, Role::Reference));
        let size = self.block.size;
        let front = 0.5 * size.z;
        if body == 0 {
            let top = 0.5 * size.y;
            scene.push(Item::Box {
                center: [0.5 * size.x, top + 0.002, 0.0],
                half_extents: [0.012, 0.002, 0.012],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            });
            scene.push(upright_ruler_mm(-0.008, -0.06, 0.05, front, 0.005, 2));
            scene.push(label(
                [0.03, -0.5 * size.y - 0.006, front],
                format!("foot dropped {:.3} mm", (1000.0 * drop).max(0.0)),
            ));
        } else {
            for x in [0.0, size.x] {
                let side = if x > 0.0 { 1.0 } else { -1.0 };
                scene.push(Item::Box {
                    center: [x + side * 0.002, 0.0, 0.0],
                    half_extents: [0.002, 0.012, 0.012],
                    axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    role: Role::Bone,
                });
            }
            scene.push(ruler_mm(0.0, size.x, -0.035, front, 0.004, 3));
            scene.push(upright_ruler_mm(-0.01, -0.03, 0.01, front, 0.005, 2));
            scene.push(label(
                [0.5 * size.x, -0.5 * size.y - 0.008 - drop, front],
                format!("middle dropped {:.3} mm", (1000.0 * drop).max(0.0)),
            ));
        }
        if self.panel.get("gravity") > 0.5 {
            scene.push(arrow(
                [0.09, 0.02, 0.0],
                [0.09, 0.0, 0.0],
                Role::Load,
                "gravity 9.81 m/s²",
            ));
        }
        let found = &self.found[body];
        let mut series = vec![model_series(
            "the model",
            found.iter().map(|p| [p.scale, p.drop]).collect(),
        )];
        if body == 0 {
            let largest = found.iter().map(|p| p.scale).fold(scale, f64::max);
            series.push(dashed_series(
                "linear theory for the column, (ρ g L / μ) ÷ 6",
                vec![[0.0, 0.0], [largest, largest / 6.0]],
            ));
        }
        let on = self.panel.get("gravity") > 0.5;
        Frame {
            time: self.time,
            readouts: vec![
                readout(
                    "Weight of the tissue",
                    if on { self.weight } else { 0.0 },
                    "N",
                ),
                readout(
                    "Carried by the glued ends",
                    if on { self.carried } else { 0.0 },
                    "N",
                ),
                readout("Drop", 1000.0 * drop, "mm"),
                readout(
                    "Linear theory for the column, ρ g L² ÷ (2 × 3μ)",
                    1000.0 * self.column_theory(),
                    "mm",
                ),
                readout("Weight ÷ stiffness, ρ g L / μ", scale, ""),
                readout("Drop ÷ length", drop / length, ""),
            ],
            scene,
            plots: vec![PlotData {
                name: "drop".into(),
                series,
                cursor: on.then_some([scale, drop / length]),
            }],
            notice: String::new(),
        }
    }
}
