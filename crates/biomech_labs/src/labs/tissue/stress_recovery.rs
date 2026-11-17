//! The rubber bar of the chapter on bricks, clamped at the wall and loaded
//! at its free end, on bricks one, two or three across: its stress raw at
//! the bricks, averaged to the corners or recovered by patches, the
//! recovery error marking where the bricks are too coarse, and the check
//! that the force and moment through a cut balance the load either way
//! (`biomech::tissue::stress`).

use biomech::tissue::solid::{equilibrium, Material};
use biomech::tissue::sparse::Held;
use biomech::tissue::stress::{
    self, ElementStress, NodalStress, PressureRecovery, Quantity, Recovery, RecoveryMethod,
    SampledStress, DEFAULT_TISSUE_FLOOR,
};
use nalgebra::{Matrix3, Vector3};

use super::block::{model_error, plate, point, Block};
use super::{arrow, newton_options, readout, source};
use crate::labs::Panel;
use crate::view::{Camera, ColourMap, Description, Frame, Item, Role};
use crate::{Lab, LabError};

/// Length and side of the bar, in metres: the bar of `brick-bending`.
const LENGTH: f64 = 0.06;
const SIDE: f64 = 0.01;
/// Shear modulus of vulcanised rubber, in pascals (source `bower-solids`,
/// section 3.5.7).
const SHEAR_MODULUS: f64 = 4.0e5;
/// Load at the free end, in newtons, downward.
const LOAD: f64 = 0.05;
/// Bricks across each side offered; six times as many along.
const ACROSS: [usize; 3] = [1, 2, 3];
const ACROSS_NAMES: [&str; 3] = ["1 (10 mm bricks)", "2 (5 mm bricks)", "3 (3.3 mm bricks)"];

const QUANTITIES: [Quantity; 5] = [
    Quantity::Pressure,
    Quantity::PrincipalMax,
    Quantity::PrincipalMin,
    Quantity::VonMises,
    Quantity::Error,
];
const RECOVERIES: [&str; 3] = [
    "raw: one value per brick",
    "averaged to the corners",
    "patch recovery (smooth)",
];
/// Colours sampled along the legend.
const LEGEND_SAMPLES: usize = 17;

pub(crate) struct StressRecoveryLab {
    panel: Panel,
    time: f64,
    block: Block,
    across: usize,
    x: Vec<Vector3<f64>>,
    loads: Vec<Vector3<f64>>,
    sampled: SampledStress,
    /// Averaged to the corners, and by patch recovery.
    recovered: [NodalStress; 2],
}

fn stress_error(error: stress::StressError) -> LabError {
    LabError::Model(error.to_string())
}

impl StressRecoveryLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let names: Vec<&str> = QUANTITIES.iter().map(|q| q.label()).collect();
        let panel = Panel::new()
            .choice("across", "Bricks across each side", &ACROSS_NAMES, 1)
            .range(
                "bulk-ratio",
                "Bulk modulus ÷ shear modulus",
                "",
                (10.0, 2000.0, 10.0),
                1000.0,
                true,
            )
            .choice("quantity", "Quantity shown", &names, 0)
            .choice(
                "recovery",
                "From the sample points to the picture",
                &RECOVERIES,
                0,
            )
            .choice(
                "cut",
                "Cut",
                &["no cut", "lengthwise, through the middle"],
                1,
            )
            .range(
                "cut-at",
                "Where the force is checked",
                "",
                (0.1, 0.9, 0.05),
                0.5,
                false,
            );
        Self::build(panel)
    }

    fn build(panel: Panel) -> Result<Self, LabError> {
        let across = ACROSS[(panel.get("across") as usize).min(ACROSS.len() - 1)];
        let material = Material {
            shear_modulus: SHEAR_MODULUS,
            bulk_modulus: panel.get("bulk-ratio") * SHEAR_MODULUS,
            fibre_law: None,
        };
        let block = Block::new(
            Vector3::new(LENGTH, SIDE, SIDE),
            [6 * across, across, across],
            material,
            Vector3::x(),
        )?;
        let mut held: Vec<Held> = vec![[false; 3]; block.node_count()];
        for node in block.end(false) {
            if let Some(flags) = held.get_mut(node) {
                *flags = [true; 3];
            }
        }
        let loads = block.end_load(Vector3::new(0.0, -LOAD, 0.0));
        let mut x = block.solid.reference().to_vec();
        // A ten-thousandth of the load, as in `brick-bending`: the browser
        // solves each step by conjugate gradients.
        let options = newton_options(1e-4 * LOAD, 60);
        let report =
            equilibrium(&block.solid, &mut x, &held, &loads, &[], &options).map_err(model_error)?;
        if !report.converged {
            return Err(LabError::Model(format!(
                "the search for the balanced shape stopped after {} steps with {:.2e} N unbalanced",
                report.iterations, report.residual
            )));
        }
        let sampled = stress::sample(&block.solid, &x, &[], None).map_err(stress_error)?;
        let average = Recovery::with(&block.solid, RecoveryMethod::Average, DEFAULT_TISSUE_FLOOR)
            .map_err(stress_error)?
            .with_pressure(PressureRecovery::Average)
            .recover(&sampled)
            .map_err(stress_error)?;
        let patch = Recovery::new(&block.solid)
            .map_err(stress_error)?
            .recover(&sampled)
            .map_err(stress_error)?;
        Ok(Self {
            panel,
            time: 0.0,
            block,
            across,
            x,
            loads,
            sampled,
            recovered: [average, patch],
        })
    }

    fn quantity(&self) -> Quantity {
        QUANTITIES[(self.panel.get("quantity") as usize).min(QUANTITIES.len() - 1)]
    }

    /// A brick's own value of `quantity`: its pressure, or the quantity of
    /// the mean of its sample points' stress, or its recovery error.
    fn raw(&self, brick: usize, element: &ElementStress, quantity: Quantity) -> f64 {
        let sigma: Matrix3<f64> = element
            .points
            .iter()
            .map(|p| p.cauchy)
            .sum::<Matrix3<f64>>()
            / 8.0;
        match quantity {
            Quantity::Pressure => element.pressure,
            Quantity::PrincipalMax => stress::principal(&sigma)[0].0,
            Quantity::PrincipalMin => stress::principal(&sigma)[2].0,
            Quantity::VonMises => stress::von_mises(&sigma),
            _ => self.recovered[1]
                .element_error
                .get(brick)
                .copied()
                .unwrap_or(0.0),
        }
    }

    /// The outer faces of the bricks drawn (all, or those behind the cut),
    /// each with its brick.
    fn faces(&self) -> Vec<([usize; 4], usize)> {
        const LOCAL: [[usize; 4]; 6] = [
            [0, 2, 6, 4],
            [1, 3, 7, 5],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 1, 3, 2],
            [4, 5, 7, 6],
        ];
        let (nx, ny) = (6 * self.across, self.across);
        let cut = self.panel.get("cut") > 0.5;
        let half = self.across.div_ceil(2);
        let mut all: Vec<([usize; 4], usize, [usize; 4])> = Vec::new();
        for (e, element) in self.block.solid.elements().iter().enumerate() {
            let k = e / (nx * ny);
            if cut && k >= half {
                continue;
            }
            for local in LOCAL {
                let face = local.map(|corner| element.nodes[corner]);
                let mut key = face;
                key.sort_unstable();
                all.push((face, e, key));
            }
        }
        let mut keys: Vec<[usize; 4]> = all.iter().map(|(_, _, key)| *key).collect();
        keys.sort_unstable();
        all.into_iter()
            .filter(|(_, _, key)| {
                keys.partition_point(|k| k <= key) - keys.partition_point(|k| k < key) == 1
            })
            .map(|(face, e, _)| (face, e))
            .collect()
    }

    /// The middle of the deformed plane of nodes `i` bricks from the wall.
    fn centre(&self, i: usize) -> Vector3<f64> {
        let n = self.across;
        let mut sum = Vector3::zeros();
        for k in 0..=n {
            for j in 0..=n {
                sum += self
                    .x
                    .get(self.block.node(i, j, k))
                    .copied()
                    .unwrap_or_default();
            }
        }
        sum / ((n + 1) * (n + 1)) as f64
    }

    /// The force of `∫ σ n da` over the deformed plane of nodes `i` bricks
    /// from the wall, by the 2 × 2 Gauss rule on each face, and its moment
    /// about the plane's middle: what the part beyond the cut exerts on the
    /// part before it.
    fn through(&self, i: usize, field: &NodalStress) -> (Vector3<f64>, Vector3<f64>) {
        let n = self.across;
        let middle = self.centre(i);
        let gauss = 1.0 / 3.0_f64.sqrt();
        let (mut force, mut moment) = (Vector3::zeros(), Vector3::zeros());
        for k in 0..n {
            for j in 0..n {
                let corners = [
                    self.block.node(i, j, k),
                    self.block.node(i, j + 1, k),
                    self.block.node(i, j, k + 1),
                    self.block.node(i, j + 1, k + 1),
                ];
                for (s, t) in [
                    (-gauss, -gauss),
                    (gauss, -gauss),
                    (-gauss, gauss),
                    (gauss, gauss),
                ] {
                    let w = [
                        (1.0 - s) * (1.0 - t) / 4.0,
                        (1.0 + s) * (1.0 - t) / 4.0,
                        (1.0 - s) * (1.0 + t) / 4.0,
                        (1.0 + s) * (1.0 + t) / 4.0,
                    ];
                    let ds = [
                        -(1.0 - t) / 4.0,
                        (1.0 - t) / 4.0,
                        -(1.0 + t) / 4.0,
                        (1.0 + t) / 4.0,
                    ];
                    let dt = [
                        -(1.0 - s) / 4.0,
                        -(1.0 + s) / 4.0,
                        (1.0 - s) / 4.0,
                        (1.0 + s) / 4.0,
                    ];
                    let (mut place, mut along_s, mut along_t) =
                        (Vector3::zeros(), Vector3::zeros(), Vector3::zeros());
                    let mut sigma = Matrix3::zeros();
                    for c in 0..4 {
                        let (Some(x), Some(s)) =
                            (self.x.get(corners[c]), field.cauchy.get(corners[c]))
                        else {
                            continue;
                        };
                        place += x * w[c];
                        along_s += x * ds[c];
                        along_t += x * dt[c];
                        sigma += s * w[c];
                    }
                    // Corners run +y then +z, so s × t points along +x.
                    let traction = sigma * along_s.cross(&along_t);
                    force += traction;
                    moment += (place - middle).cross(&traction);
                }
            }
        }
        (force, moment)
    }

    /// The plane of nodes nearest the cut position.
    fn plane(&self) -> usize {
        let nx = 6 * self.across;
        ((self.panel.get("cut-at") * nx as f64).round() as usize).clamp(1, nx - 1)
    }

    /// The moment of the load, on the deformed free end, about the middle of
    /// the plane of nodes `i` bricks from the wall.
    fn load_moment(&self, i: usize) -> Vector3<f64> {
        let middle = self.centre(i);
        self.x
            .iter()
            .zip(&self.loads)
            .map(|(x, f)| (x - middle).cross(f))
            .sum()
    }
}

impl Lab for StressRecoveryLab {
    fn describe(&self) -> Description {
        Description {
            name: "stress-recovery".into(),
            title: "Reading stress out of a bar".into(),
            summary:
                "The rubber bar of the chapter on bricks, 60 mm long and 10 mm square, clamped at \
                      the wall and loaded with 0.05 N at its free end, is solved on the \
                      simulator's bricks one, two or three across. Its stress is computed at the \
                      eight sample points of every brick and shown raw (one value per brick), \
                      averaged to the corners, or recovered by fitting a linear field to the \
                      sample points around each corner. The recovery error marks where the \
                      bricks are too coarse for the stress, and the force and moment through a \
                      cut are checked against the load. The bar has no fibres and is not \
                      tissue; its ends are a rigid wall and a load spread evenly."
                    .into(),
            controls: self.panel.controls(),
            plots: Vec::new(),
            sources: vec![
                source(
                    "bonet-wood-2008",
                    "The Cauchy stress σ = P Fᵀ / J and the pressure as minus a third of its \
                     trace.",
                ),
                source(
                    "zienkiewicz-zhu-1992a",
                    "Recovering a smooth stress by fitting a low-order polynomial to the \
                     sample-point stresses of the patch of elements around each node.",
                ),
                source(
                    "zienkiewicz-zhu-1987",
                    "The error indicator: the difference between the recovered and the raw \
                     stress, element by element.",
                ),
                source("bower-solids", "The shear modulus of rubber, 0.4 MPa."),
            ],
            camera: Camera {
                target: [0.047, -0.004, 0.0],
                extent: [0.125, 0.05],
                azimuth: 20.0,
                elevation: 18.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
        if matches!(control, "across" | "bulk-ratio") {
            let panel = std::mem::replace(&mut self.panel, Panel::new());
            *self = Self::build(panel)?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let quantity = self.quantity();
        let recovery = (self.panel.get("recovery") as usize).min(2);
        let faces = self.faces();
        let mut vertices = Vec::with_capacity(4 * faces.len());
        let mut values = Vec::with_capacity(4 * faces.len());
        let mut triangles = Vec::with_capacity(2 * faces.len());
        for (face, brick) in &faces {
            let base = vertices.len() as u32;
            let raw = self
                .sampled
                .elements
                .get(*brick)
                .map_or(0.0, |e| self.raw(*brick, e, quantity));
            for &node in face {
                vertices.push(self.x.get(node).map_or([0.0; 3], point));
                values.push(
                    1e-3 * match recovery {
                        0 => raw,
                        1 => self.recovered[0].value(quantity, node),
                        _ => self.recovered[1].value(quantity, node),
                    },
                );
            }
            triangles.push([base, base + 1, base + 2]);
            triangles.push([base, base + 2, base + 3]);
        }
        let largest = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let smallest = values.iter().copied().fold(f64::INFINITY, f64::min);
        let (low, high, map) = if quantity.signed() {
            let reach = largest.abs().max(smallest.abs()).max(1e-9);
            (-reach, reach, ColourMap::CoolWarm)
        } else {
            (smallest.min(0.0), largest.max(1e-9), ColourMap::Viridis)
        };
        let colours = values
            .iter()
            .map(|v| map.colour((v - low) / (high - low)))
            .collect();
        let mut scene = vec![
            Item::Field {
                vertices,
                triangles,
                colours,
            },
            Item::Legend {
                title: format!("{} ({})", quantity.label(), RECOVERIES[recovery]),
                unit: "kPa".into(),
                min: low,
                max: high,
                colours: map.samples(LEGEND_SAMPLES),
            },
            plate(0.0, -1.0, 0.003, [0.009, 0.009], Role::Bone),
        ];
        let tip = self
            .block
            .end(true)
            .iter()
            .filter_map(|&n| self.x.get(n))
            .fold(Vector3::zeros(), |sum, p| sum + p)
            / self.block.end(true).len().max(1) as f64;
        scene.push(arrow(
            [tip.x, tip.y + 0.014, 0.0],
            [tip.x, tip.y + 0.0065, 0.0],
            Role::Load,
            format!("{LOAD:.2} N"),
        ));
        // The plane the force is checked through.
        let plane = self.plane();
        let cut_x = self
            .x
            .get(self.block.node(plane, 0, 0))
            .map_or(0.0, |p| p.x);
        scene.push(Item::Line {
            points: vec![[cut_x, tip.y.min(0.0) - 0.008, 0.0], [cut_x, 0.012, 0.0]],
            role: Role::Reference,
        });

        let field = &self.recovered[1];
        let (force, moment) = self.through(plane, field);
        let (force_average, moment_average) = self.through(plane, &self.recovered[0]);
        let load_moment = self.load_moment(plane);
        let checkerboard = {
            let list = &field.checkerboard;
            (list.iter().map(|c| c * c).sum::<f64>() / list.len().max(1) as f64).sqrt()
        };
        let raw_pressures: Vec<f64> = self.sampled.elements.iter().map(|e| e.pressure).collect();
        let raw_reach = raw_pressures.iter().fold(0.0_f64, |m, p| m.max(p.abs()));
        let averaged_reach = self.recovered[0]
            .pressure
            .iter()
            .fold(0.0_f64, |m, p| m.max(p.abs()));
        Frame {
            time: self.time,
            readouts: vec![
                readout("Shown: largest", largest, "kPa"),
                readout("Shown: smallest", smallest, "kPa"),
                readout(
                    "Downward force through the cut, patch recovery",
                    -force.y,
                    "N",
                ),
                readout(
                    "Downward force through the cut, averaged",
                    -force_average.y,
                    "N",
                ),
                readout("Load", LOAD, "N"),
                readout(
                    "Bending moment at the cut, patch recovery",
                    -1e3 * moment.z,
                    "N·mm",
                ),
                readout(
                    "Bending moment at the cut, averaged",
                    -1e3 * moment_average.z,
                    "N·mm",
                ),
                readout(
                    "Bending moment of the load about the cut",
                    -1e3 * load_moment.z,
                    "N·mm",
                ),
                readout(
                    "Recovery error, relative (Zienkiewicz–Zhu)",
                    100.0 * field.relative_error,
                    "%",
                ),
                readout(
                    "Pressure alternating brick to brick (RMS)",
                    1e-3 * checkerboard,
                    "kPa",
                ),
                readout("Largest raw brick pressure (size)", 1e-3 * raw_reach, "kPa"),
                readout(
                    "Largest averaged pressure (size)",
                    1e-3 * averaged_reach,
                    "kPa",
                ),
            ],
            scene,
            plots: Vec::new(),
            notice: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_force_and_moment_through_a_cut_balance_the_load_on_every_mesh() -> Result<(), LabError> {
        let mut lab = StressRecoveryLab::new()?;
        for (index, &across) in ACROSS.iter().enumerate() {
            lab.set("across", index as f64)?;
            for at in [0.25, 0.5, 0.75] {
                lab.set("cut-at", at)?;
                let (force, moment) = lab.through(lab.plane(), &lab.recovered[1]);
                let (_, moment_average) = lab.through(lab.plane(), &lab.recovered[0]);
                let load_moment = lab.load_moment(lab.plane()).z;
                println!(
                    "{} across, cut at {at}: force {:.5} N, moment {:.4} (averaged {:.4}) against {:.4} N·mm; ZZ {:.3}",
                    across,
                    -force.y,
                    -1e3 * moment.z,
                    -1e3 * moment_average.z,
                    1e3 * load_moment,
                    lab.recovered[1].relative_error
                );
                // From two bricks across, the patch-recovered stress through
                // the cut carries the load's shear force and bending moment;
                // averaged to the corners it loses much of the moment, since
                // the stress at a corner is the mean of bricks above and
                // below it. With one brick across even the recovered moment
                // is far short, and the error indicator says so.
                let ratio = moment.z / load_moment;
                let averaged = moment_average.z / load_moment;
                if across > 1 {
                    assert!((-force.y - LOAD).abs() < 0.1 * LOAD, "{force:?}");
                    assert!((ratio - 1.0).abs() < 0.05, "{ratio}");
                    assert!(averaged < 0.8, "{averaged}");
                } else {
                    assert!(lab.recovered[1].relative_error > 0.5);
                    assert!(ratio < 0.6 && averaged.abs() < 1e-3, "{ratio} {averaged}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn every_quantity_and_recovery_draws_a_coloured_surface() -> Result<(), LabError> {
        let mut lab = StressRecoveryLab::new()?;
        for quantity in 0..QUANTITIES.len() {
            for recovery in 0..RECOVERIES.len() {
                lab.set("quantity", quantity as f64)?;
                lab.set("recovery", recovery as f64)?;
                let frame = lab.frame();
                let Some(Item::Field {
                    vertices, colours, ..
                }) = frame.scene.first()
                else {
                    return Err(LabError::Model("no field".into()));
                };
                assert_eq!(vertices.len(), colours.len());
                assert!(colours.iter().flatten().all(|c| (0.0..=1.0).contains(c)));
            }
        }
        Ok(())
    }

    /// Prints `stress-inside`'s readouts for each quantity and recovery, for
    /// the chapter on reading stress: `cargo test -p biomech_labs --lib
    /// print_stress_inside_readouts -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn print_stress_inside_readouts() -> Result<(), LabError> {
        let mut lab = crate::create("stress-inside")?;
        for activation in [0.5, 0.0] {
            lab.set("activation", activation)?;
            for quantity in 0..10 {
                for recovery in 0..3 {
                    lab.set("quantity", quantity as f64)?;
                    lab.set("recovery", recovery as f64)?;
                    let frame = lab.frame();
                    let title = frame.scene.iter().find_map(|item| match item {
                        Item::Legend { title, .. } => Some(title.clone()),
                        _ => None,
                    });
                    println!("activation {activation}, {title:?}:");
                    for r in &frame.readouts {
                        println!("  {}: {:.4} {}", r.label, r.value, r.unit);
                    }
                }
            }
        }
        Ok(())
    }

    /// Prints the lab's readouts for each mesh and bulk ratio, for the
    /// chapter: `cargo test -p biomech_labs --lib measure_stress_recovery --
    /// --ignored --nocapture`.
    #[test]
    #[ignore]
    fn measure_stress_recovery() -> Result<(), LabError> {
        let mut lab = StressRecoveryLab::new()?;
        for ratio in [10.0, 1000.0, 2000.0] {
            lab.set("bulk-ratio", ratio)?;
            for (index, &across) in ACROSS.iter().enumerate() {
                lab.set("across", index as f64)?;
                println!("bulk ratio {ratio}, {} across:", across);
                for r in lab.frame().readouts.iter().skip(2) {
                    println!("  {}: {:.4} {}", r.label, r.value, r.unit);
                }
            }
        }
        Ok(())
    }
}
