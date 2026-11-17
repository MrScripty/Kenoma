//! The stress inside a muscle held between two bones: a block of muscle
//! tissue clamped at both ends, activated, and pressed on its belly; its
//! internal stress coloured on its surface and on a cut through it, raw or
//! recovered (`biomech::tissue::stress`).

use biomech::tissue::solid::{equilibrium, Material};
use biomech::tissue::sparse::Held;
use biomech::tissue::stress::{
    self, NodalStress, PressureRecovery, Quantity, Recovery, RecoveryMethod, SampledStress,
    DEFAULT_TISSUE_FLOOR,
};
use nalgebra::{Matrix3, Vector3};

use super::block::{model_error, point, Block};
use super::{
    arrow, line, muscle_fibre, newton_options, readout, source, MUSCLE_SHEAR_MODULUS, PEAK_STRESS,
};
use crate::labs::Panel;
use crate::view::{Camera, ColourMap, Description, Frame, Item, Role};
use crate::{Lab, LabError};

/// Length and side of the muscle, in metres, and its bricks along each axis.
const LENGTH: f64 = 0.06;
const SIDE: f64 = 0.02;
const BRICKS: [usize; 3] = [12, 4, 4];

/// The quantities offered, in the order of the picker.
const QUANTITIES: [Quantity; 10] = Quantity::ALL;

/// How the stress is carried from the Gauss points to the picture.
const RECOVERIES: [&str; 3] = [
    "patch recovery (smooth)",
    "averaged to the corners",
    "raw: one value per brick",
];

const CUTS: [&str; 3] = [
    "no cut",
    "across the fibres",
    "lengthwise, through the middle",
];

/// Colours sampled along the legend.
const LEGEND_SAMPLES: usize = 17;

pub(crate) struct StressInsideLab {
    panel: Panel,
    time: f64,
    block: Block,
    x: Vec<Vector3<f64>>,
    held: Vec<Held>,
    /// The bulk modulus the block was built with, in pascals.
    bulk: f64,
    sampled: SampledStress,
    recovered: [NodalStress; 2],
    steps: usize,
    /// Force along the length on the far end's clamp, from the solver, in newtons.
    end_pull: f64,
}

fn quantity_names() -> Vec<&'static str> {
    QUANTITIES.iter().map(|q| q.label()).collect()
}

impl StressInsideLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let names = quantity_names();
        let panel = Panel::new()
            .range("activation", "Activation", "", (0.0, 1.0, 0.05), 0.5, false)
            .range(
                "load",
                "Load pressing on the belly",
                "N",
                (0.0, 8.0, 0.25),
                3.0,
                false,
            )
            .range(
                "bulk-ratio",
                "Bulk modulus ÷ shear modulus",
                "",
                (10.0, 2000.0, 10.0),
                2000.0,
                true,
            )
            .choice("quantity", "Quantity shown", &names, 0)
            .choice(
                "recovery",
                "From the Gauss points to the picture",
                &RECOVERIES,
                0,
            )
            .choice("cut", "Cut", &CUTS, 2)
            .range(
                "cut-at",
                "Where the cut is",
                "",
                (0.05, 0.95, 0.05),
                0.5,
                false,
            )
            .choice("range", "Colour range", &["automatic", "fixed"], 0)
            .range(
                "fixed-range",
                "Fixed range: largest value",
                "kPa",
                (5.0, 400.0, 5.0),
                160.0,
                false,
            );
        let mut lab = Self::build(panel)?;
        lab.solve()?;
        Ok(lab)
    }

    fn build(panel: Panel) -> Result<Self, LabError> {
        let bulk = MUSCLE_SHEAR_MODULUS * panel.get("bulk-ratio");
        let material = Material {
            shear_modulus: MUSCLE_SHEAR_MODULUS,
            bulk_modulus: bulk,
            fibre_law: Some(Box::new(muscle_fibre())),
        };
        let size = Vector3::new(LENGTH, SIDE, SIDE);
        let block = Block::new(size, BRICKS, material, Vector3::x())?;
        let mut held = vec![[false; 3]; block.node_count()];
        for node in block.end(false).into_iter().chain(block.end(true)) {
            if let Some(flags) = held.get_mut(node) {
                *flags = [true; 3];
            }
        }
        let x = block.solid.reference().to_vec();
        let sampled = stress::sample(&block.solid, &x, &[0.0], None).map_err(stress_error)?;
        let recovered = Self::recover(&block, &sampled)?;
        Ok(Self {
            panel,
            time: 0.0,
            block,
            x,
            held,
            bulk,
            sampled,
            recovered,
            steps: 0,
            end_pull: 0.0,
        })
    }

    /// The stress carried to the corners by patch recovery and by the plain
    /// average.
    fn recover(block: &Block, sampled: &SampledStress) -> Result<[NodalStress; 2], LabError> {
        let patch = Recovery::new(&block.solid).map_err(stress_error)?;
        let average = Recovery::with(&block.solid, RecoveryMethod::Average, DEFAULT_TISSUE_FLOOR)
            .map_err(stress_error)?
            .with_pressure(PressureRecovery::Average);
        Ok([
            patch.recover(sampled).map_err(stress_error)?,
            average.recover(sampled).map_err(stress_error)?,
        ])
    }

    /// The load on the belly: a pad over the middle third of the top face,
    /// pressing down, spread over its nodes by their share of its area.
    fn loads(&self) -> Vec<Vector3<f64>> {
        let [nx, ny, nz] = BRICKS;
        let total = self.panel.get("load");
        let (from, to) = (nx / 3, 2 * nx / 3);
        let mut loads = vec![Vector3::zeros(); self.block.node_count()];
        let share = total / (4 * (to - from) * nz) as f64;
        for k in 0..nz {
            for i in from..to {
                for (di, dk) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    if let Some(load) = loads.get_mut(self.block.node(i + di, ny, k + dk)) {
                        load.y -= share;
                    }
                }
            }
        }
        loads
    }

    /// Finds the balanced shape for the controls set, from the last one; if
    /// that search fails, in four steps from the shape at rest.
    fn solve(&mut self) -> Result<(), LabError> {
        let activation = self.panel.get("activation");
        let loads = self.loads();
        let options = newton_options(1e-9, 80);
        let mut x = self.x.clone();
        let first = equilibrium(
            &self.block.solid,
            &mut x,
            &self.held,
            &loads,
            &[activation],
            &options,
        );
        let mut steps = 0;
        let converged = matches!(&first, Ok(report) if report.converged);
        if let Ok(report) = &first {
            steps += report.iterations;
        }
        if !converged {
            x = self.block.solid.reference().to_vec();
            for part in 1..=4 {
                let share = f64::from(part) / 4.0;
                let partial: Vec<Vector3<f64>> = loads.iter().map(|l| l * share).collect();
                let report = equilibrium(
                    &self.block.solid,
                    &mut x,
                    &self.held,
                    &partial,
                    &[activation * share],
                    &options,
                )
                .map_err(model_error)?;
                steps += report.iterations;
                if !report.converged {
                    return Err(LabError::Model(format!(
                        "the search for the balanced shape stopped after {} steps with {:.2e} N \
                         unbalanced",
                        report.iterations, report.residual
                    )));
                }
            }
        }
        let state = self
            .block
            .solid
            .assemble(&x, &[activation], None)
            .map_err(model_error)?;
        self.end_pull = self
            .block
            .end(true)
            .iter()
            .filter_map(|&node| state.gradient.get(node))
            .map(|g| g.x)
            .sum();
        self.sampled =
            stress::sample(&self.block.solid, &x, &[activation], None).map_err(stress_error)?;
        self.recovered = Self::recover(&self.block, &self.sampled)?;
        self.x = x;
        self.steps = steps;
        Ok(())
    }

    fn quantity(&self) -> Quantity {
        QUANTITIES
            .get(self.panel.get("quantity") as usize)
            .copied()
            .unwrap_or(Quantity::FibreActive)
    }

    /// The raw stress of each brick as a field with one entry per brick:
    /// the mean over its Gauss points (its own pressure).
    fn per_brick(&self) -> NodalStress {
        let count = self.sampled.elements.len();
        let mut field = NodalStress {
            cauchy: Vec::with_capacity(count),
            pressure: Vec::with_capacity(count),
            fibre_direction: Vec::with_capacity(count),
            fibre_active: Vec::with_capacity(count),
            fibre_passive: Vec::with_capacity(count),
            element_error: self.recovered[0].element_error.clone(),
            node_error: self.recovered[0].element_error.clone(),
            checkerboard: self.recovered[0].checkerboard.clone(),
            relative_error: self.recovered[0].relative_error,
        };
        for element in &self.sampled.elements {
            let mean = |f: &dyn Fn(&stress::PointStress) -> f64| {
                element.points.iter().map(f).sum::<f64>() / 8.0
            };
            let sigma: Matrix3<f64> = element
                .points
                .iter()
                .map(|p| p.cauchy)
                .sum::<Matrix3<f64>>()
                / 8.0;
            let direction: Vector3<f64> = element
                .points
                .iter()
                .filter_map(|p| p.fibre.map(|f| f.direction))
                .sum();
            field.cauchy.push(sigma);
            field.pressure.push(element.pressure);
            field.fibre_direction.push(direction.try_normalize(0.0));
            field
                .fibre_active
                .push(mean(&|p| p.fibre.map_or(0.0, |f| f.active)));
            field
                .fibre_passive
                .push(mean(&|p| p.fibre.map_or(0.0, |f| f.passive)));
        }
        field
    }

    /// The bricks drawn: all, or those on the near side of the cut.
    fn kept(&self) -> Vec<bool> {
        let [nx, ny, _] = BRICKS;
        let cut = self.panel.get("cut") as usize;
        let at = self.panel.get("cut-at");
        (0..self.sampled.elements.len())
            .map(|e| {
                let (i, k) = (e % nx, e / (nx * ny));
                match cut {
                    1 => i < ((at * nx as f64).round() as usize).clamp(1, nx),
                    2 => k < ((at * BRICKS[2] as f64).round() as usize).clamp(1, BRICKS[2]),
                    _ => true,
                }
            })
            .collect()
    }

    /// The outer faces of the kept bricks, each with the brick it belongs to.
    fn faces(&self, kept: &[bool]) -> Vec<([usize; 4], usize)> {
        const LOCAL: [[usize; 4]; 6] = [
            [0, 2, 6, 4],
            [1, 3, 7, 5],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 1, 3, 2],
            [4, 5, 7, 6],
        ];
        let mut all: Vec<([usize; 4], usize, [usize; 4])> = Vec::new();
        for (e, element) in self.block.solid.elements().iter().enumerate() {
            if !kept.get(e).copied().unwrap_or(false) {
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
        let once = |key: &[usize; 4]| {
            let first = keys.partition_point(|k| k < key);
            let last = keys.partition_point(|k| k <= key);
            last - first == 1
        };
        all.into_iter()
            .filter(|(_, _, key)| once(key))
            .map(|(face, e, _)| (face, e))
            .collect()
    }
}

fn stress_error(error: stress::StressError) -> LabError {
    LabError::Model(error.to_string())
}

impl Lab for StressInsideLab {
    fn describe(&self) -> Description {
        Description {
            name: "stress-inside".into(),
            title: "The stress inside a muscle".into(),
            summary: "A block of muscle 60 mm long and 20 mm square, its fibres along its \
                      length, is clamped at both ends to bone and activated, and a pad presses \
                      on the middle of its belly. The simulator finds the balanced shape, then \
                      the Cauchy stress at the eight sample points of each of its 192 bricks; \
                      the picture shows one measure of it on the surface and on a cut through \
                      the block, either as each brick's own value or carried to the corners. \
                      Pressure is one number per brick in this element and can alternate from \
                      brick to brick; averaging it to the corners removes that. The recovery \
                      error marks where the bricks are too coarse for the stress. The block \
                      has no tendon, fascia or blood, and its ends are glued, not attached \
                      by aponeuroses."
                .into(),
            controls: self.panel.controls(),
            plots: Vec::new(),
            sources: vec![
                source(
                    "bonet-wood-2008",
                    "The Cauchy stress σ = P F^T / J from the first Piola–Kirchhoff stress, and \
                     the pressure as minus a third of its trace.",
                ),
                source(
                    "nagtegaal1974",
                    "One mean volume ratio per brick, which keeps a nearly incompressible \
                     brick from locking and makes the pressure one number per brick.",
                ),
                source(
                    "holzapfel2000",
                    "The split of the stored energy into shape-changing and volume-changing \
                     parts, from which the fibre tension (stretch × the fibre law's stress ÷ J) and its share of the stress \
                     follow.",
                ),
                source(
                    "blemker-delp-2005",
                    "Muscle as a fibre-reinforced solid whose fibres carry the \
                     one-dimensional model's active and passive stress.",
                ),
            ],
            camera: Camera {
                target: [0.5 * LENGTH, -0.002, 0.0],
                extent: [0.1, 0.06],
                azimuth: 28.0,
                elevation: 22.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        let before = self.panel.get(control);
        self.panel.set(control, value)?;
        match control {
            "bulk-ratio" => {
                if (MUSCLE_SHEAR_MODULUS * self.panel.get("bulk-ratio") - self.bulk).abs() > 1e-9 {
                    let panel = std::mem::replace(&mut self.panel, Panel::new());
                    *self = Self::build(panel)?;
                    self.solve()?;
                }
            }
            "activation" | "load" => {
                if let Err(error) = self.solve() {
                    // Keep the last balanced shape and the control it was found for.
                    self.panel.set(control, before)?;
                    return Err(error);
                }
            }
            _ => {}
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
        let recovery = self.panel.get("recovery") as usize;
        let raw = self.per_brick();
        let field: &NodalStress = match recovery {
            0 => &self.recovered[0],
            1 => &self.recovered[1],
            _ => &raw,
        };
        let value_at = |index: usize| field.value(quantity, index) * 1e-3;
        let kept = self.kept();
        let faces = self.faces(&kept);
        // Every face corner its own vertex, so that a raw picture shows each
        // brick's value without blending into its neighbours'.
        let mut vertices = Vec::with_capacity(4 * faces.len());
        let mut values = Vec::with_capacity(4 * faces.len());
        let mut triangles = Vec::with_capacity(2 * faces.len());
        for (face, brick) in &faces {
            let base = vertices.len() as u32;
            for &node in face {
                vertices.push(self.x.get(node).map_or([0.0; 3], point));
                values.push(if recovery == 2 {
                    value_at(*brick)
                } else {
                    value_at(node)
                });
            }
            triangles.push([base, base + 1, base + 2]);
            triangles.push([base, base + 2, base + 3]);
        }
        let largest = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let smallest = values.iter().copied().fold(f64::INFINITY, f64::min);
        let signed = quantity.signed();
        let (low, high) = if self.panel.get("range") > 0.5 {
            let top = self.panel.get("fixed-range");
            if signed {
                (-top, top)
            } else {
                (0.0, top)
            }
        } else if signed {
            let reach = largest.abs().max(smallest.abs()).max(1e-9);
            (-reach, reach)
        } else {
            (smallest.min(0.0), largest.max(1e-9))
        };
        let map = if signed {
            ColourMap::CoolWarm
        } else {
            ColourMap::Viridis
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
                title: format!("{} ({})", quantity.label(), RECOVERIES[recovery.min(2)]),
                unit: "kPa".into(),
                min: low,
                max: high,
                colours: map.samples(LEGEND_SAMPLES),
            },
        ];
        // The clamps, and the pad's load.
        for at in [0.0, LENGTH] {
            scene.push(super::block::plate(
                at,
                if at > 0.0 { 1.0 } else { -1.0 },
                0.003,
                [0.013, 0.013],
                Role::Bone,
            ));
        }
        let load = self.panel.get("load");
        if load > 0.0 {
            let top = 0.5 * SIDE + 0.004;
            scene.push(arrow(
                [0.5 * LENGTH, top + 0.012, 0.0],
                [0.5 * LENGTH, top, 0.0],
                Role::Load,
                format!("{load:.2} N on the belly"),
            ));
        }
        // Principal directions on the cut, for the principal stresses.
        if matches!(quantity, Quantity::PrincipalMax | Quantity::PrincipalMin)
            && recovery < 2
            && self.panel.get("cut") > 0.5
        {
            let pick = if quantity == Quantity::PrincipalMax {
                0
            } else {
                2
            };
            let half = 0.35 * LENGTH / BRICKS[0] as f64;
            let mut on_cut: Vec<usize> = faces
                .iter()
                .flat_map(|(face, _)| face.iter().copied())
                .collect();
            on_cut.sort_unstable();
            on_cut.dedup();
            let cut_axis = if self.panel.get("cut") < 1.5 { 0 } else { 2 };
            let cut_at = on_cut
                .iter()
                .filter_map(|&n| self.block.solid.reference().get(n))
                .map(|p| p[cut_axis])
                .fold(f64::NEG_INFINITY, f64::max);
            for node in on_cut {
                let (Some(reference), Some(at), Some(sigma)) = (
                    self.block.solid.reference().get(node),
                    self.x.get(node),
                    field.cauchy.get(node),
                ) else {
                    continue;
                };
                if (reference[cut_axis] - cut_at).abs() > 1e-9 || cut_at >= LENGTH - 1e-9 {
                    continue;
                }
                let direction = stress::principal(sigma)[pick].1;
                scene.push(line(
                    vec![
                        point(&(at - direction * half)),
                        point(&(at + direction * half)),
                    ],
                    Role::Guide,
                ));
            }
        }

        // Readouts. The force along the length through the plane of nodes
        // nearest the cut position, from the recovered stress, against the
        // solver's pull on the far clamp.
        let plane = ((self.panel.get("cut-at") * BRICKS[0] as f64).round() as usize)
            .clamp(1, BRICKS[0] - 1);
        let through = self.force_through(plane, &self.recovered[0]);
        let activation = self.panel.get("activation");
        let nominal: f64 = self
            .sampled
            .elements
            .iter()
            .flat_map(|e| e.points.iter())
            .filter_map(|p| p.fibre.map(|f| f.nominal_active))
            .sum::<f64>()
            / (8 * self.sampled.elements.len()).max(1) as f64;
        let checkerboard = {
            let list = &self.recovered[0].checkerboard;
            (list.iter().map(|c| c * c).sum::<f64>() / list.len().max(1) as f64).sqrt()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Shown: largest", largest, "kPa"),
                readout("Shown: smallest", smallest, "kPa"),
                readout(
                    "Pull along the length through the cut plane, from the recovered stress",
                    through,
                    "N",
                ),
                readout("Pull on the far clamp, from the solver", self.end_pull, "N"),
                readout("Mean nominal active fibre stress", nominal * 1e-3, "kPa"),
                readout(
                    "Peak stress × activation (σ₀ a)",
                    PEAK_STRESS * activation * 1e-3,
                    "kPa",
                ),
                readout(
                    "Recovery error, relative (Zienkiewicz–Zhu)",
                    100.0 * self.recovered[0].relative_error,
                    "%",
                ),
                readout(
                    "Pressure alternating brick to brick (RMS)",
                    checkerboard * 1e-3,
                    "kPa",
                ),
                readout("Steps of the search for balance", self.steps as f64, ""),
            ],
            scene,
            plots: Vec::new(),
            notice: String::new(),
        }
    }
}

impl StressInsideLab {
    /// `∫ σ* n da` along the length over the deformed plane of nodes `i`
    /// bricks from the near end, by the 2 × 2 Gauss rule on each face, in
    /// newtons: the pull the far part exerts on the near part.
    fn force_through(&self, i: usize, field: &NodalStress) -> f64 {
        let [_, ny, nz] = BRICKS;
        let gauss = 1.0 / 3.0_f64.sqrt();
        let mut force = 0.0;
        for k in 0..nz {
            for j in 0..ny {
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
                    let n = [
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
                    let (mut along_s, mut along_t) = (Vector3::zeros(), Vector3::zeros());
                    let mut sigma = Matrix3::zeros();
                    for c in 0..4 {
                        let (Some(x), Some(s)) =
                            (self.x.get(corners[c]), field.cauchy.get(corners[c]))
                        else {
                            continue;
                        };
                        along_s += x * ds[c];
                        along_t += x * dt[c];
                        sigma += s * n[c];
                    }
                    // Corners run +y then +z, so s × t points along +x.
                    force += (sigma * along_s.cross(&along_t)).x;
                }
            }
        }
        force
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_recovered_pull_through_a_cut_is_the_clamp_s_pull() -> Result<(), LabError> {
        // The block's own check: with the muscle active and the belly
        // pressed, the pull along the length through any plane of nodes,
        // from the recovered stress, is the pull the solver finds on the far
        // clamp, to within a few per cent (the load presses across the
        // length, so the whole pull passes through every plane).
        let lab = StressInsideLab::new()?;
        assert!(lab.end_pull > 1.0, "pull {}", lab.end_pull);
        for plane in 1..BRICKS[0] {
            let through = lab.force_through(plane, &lab.recovered[0]);
            println!(
                "plane {plane}: {through:.3} N against {:.3} N",
                lab.end_pull
            );
            assert!(
                (through - lab.end_pull).abs() < 0.05 * lab.end_pull,
                "plane {plane}: {through} N against {} N",
                lab.end_pull
            );
        }
        Ok(())
    }

    #[test]
    fn every_quantity_recovery_and_cut_draws_a_coloured_surface() -> Result<(), LabError> {
        let mut lab = StressInsideLab::new()?;
        for quantity in 0..QUANTITIES.len() {
            for recovery in 0..RECOVERIES.len() {
                for cut in 0..CUTS.len() {
                    lab.set("quantity", quantity as f64)?;
                    lab.set("recovery", recovery as f64)?;
                    lab.set("cut", cut as f64)?;
                    let frame = lab.frame();
                    let Some(Item::Field {
                        vertices, colours, ..
                    }) = frame.scene.first()
                    else {
                        return Err(LabError::Model("no field".into()));
                    };
                    assert_eq!(vertices.len(), colours.len());
                    assert!(colours.iter().flatten().all(|c| (0.0..=1.0).contains(c)));
                    assert!(
                        matches!(frame.scene.get(1), Some(Item::Legend { min, max, .. }) if max > min)
                    );
                }
            }
        }
        Ok(())
    }
}
