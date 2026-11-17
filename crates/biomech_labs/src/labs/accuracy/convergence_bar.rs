//! The bar of the chapter on bricks, bent on squares of five sizes, linear
//! or quadratic, against its exact deflection: the order of convergence read
//! from a log–log plot and from three sizes, and Richardson extrapolation.

use biomech::convergence::{observed_order, richardson};
use biomech::plane::analysis::{displacement_at, energy_error, solve, Solution};
use biomech::plane::cantilever::Cantilever;
use biomech::plane::mesh::Mesh;
use biomech::plane::Kind;
use biomech::plane::PlaneError;

use super::{
    cantilever, coloured_slice, exact_outline, label, log10, plane_error, plot_spec, readout,
    ruler_mm, series, source, wall_and_load, DEPTH, LENGTH, LOAD,
};
use crate::labs::Panel;
use crate::view::{Camera, ColourMap, Description, Frame, PlotData, SeriesKind};
use crate::{Lab, LabError};

/// The elements offered, in the order of the picker.
const ELEMENTS: [Kind; 4] = [Kind::Q4Mean, Kind::Q4, Kind::Q9Linear, Kind::Q9];
/// Squares across the depth for each size offered; six times as many along.
const ACROSS: [usize; 5] = [1, 2, 3, 4, 8];
const SIZES: [&str; 5] = [
    "10 mm (1 across)",
    "5 mm (2 across)",
    "3.3 mm (3 across)",
    "2.5 mm (4 across)",
    "1.25 mm (8 across)",
];
/// The bulk moduli offered, as multiples of the shear modulus.
const RATIOS: [f64; 3] = [10.0, 1000.0, 1.0e5];
const RATIO_NAMES: [&str; 3] = ["10", "1 000", "100 000"];
/// The three sizes the order is read from: 5, 2.5 and 1.25 mm.
const TRIPLE: [usize; 3] = [1, 3, 4];

/// What one mesh gave.
#[derive(Clone, Copy)]
struct Measured {
    /// Side of the squares, in metres.
    size: f64,
    unknowns: usize,
    /// Deflection of the middle of the free end, metres, downward positive.
    tip: f64,
    /// Error in the energy norm relative to the exact field's norm.
    energy: f64,
}

/// The mesh shown, its answer and each cell's share of the error.
struct Shown {
    mesh: Mesh,
    solution: Solution,
    error_per_area: Vec<f64>,
}

pub(crate) struct ConvergenceBarLab {
    panel: Panel,
    time: f64,
    bar: Cantilever,
    /// One row per element of `ELEMENTS`, one entry per size of `ACROSS`.
    measured: Vec<Vec<Measured>>,
    shown: Shown,
}

fn run(bar: &Cantilever, kind: Kind, across: usize) -> Result<(Measured, Shown), PlaneError> {
    let mesh = Mesh::rectangle(
        kind,
        [0.0, -0.5 * DEPTH],
        [LENGTH, DEPTH],
        [6 * across, across],
        |_| true,
    )?;
    let solution = solve(
        &mesh,
        &bar.material,
        bar.thickness,
        &bar.held_end(&mesh),
        &bar.end_loads(&mesh),
    )?;
    let tip = displacement_at(&mesh, &solution, [LENGTH, 0.0]).map_or(f64::NAN, |u| -u[1]);
    let error = energy_error(&mesh, &bar.material, bar.thickness, &solution, |p| {
        bar.strain(p)
    })?;
    let size = DEPTH / across as f64;
    let area = size * size * bar.thickness;
    let error_per_area = error.per_cell.iter().map(|e| e / area).collect();
    Ok((
        Measured {
            size,
            unknowns: solution.unknowns,
            tip,
            energy: error.relative(),
        },
        Shown {
            mesh,
            solution,
            error_per_area,
        },
    ))
}

impl ConvergenceBarLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let names: Vec<&str> = ELEMENTS.iter().map(|k| k.label()).collect();
        let panel = Panel::new()
            .choice("element", "Element", &names, 0)
            .choice("size", "Square size shown", &SIZES, 1)
            .choice(
                "bulk-ratio",
                "Bulk modulus ÷ shear modulus",
                &RATIO_NAMES,
                1,
            );
        Self::build(panel)
    }

    fn build(panel: Panel) -> Result<Self, LabError> {
        let ratio = RATIOS
            .get(panel.get("bulk-ratio") as usize)
            .copied()
            .unwrap_or(1000.0);
        let bar = cantilever(ratio)?;
        let mut measured = Vec::with_capacity(ELEMENTS.len());
        for kind in ELEMENTS {
            let mut row = Vec::with_capacity(ACROSS.len());
            for across in ACROSS {
                row.push(run(&bar, kind, across).map_err(plane_error)?.0);
            }
            measured.push(row);
        }
        let shown = Self::show(&bar, &panel)?;
        Ok(Self {
            panel,
            time: 0.0,
            bar,
            measured,
            shown,
        })
    }

    fn element_index(panel: &Panel) -> usize {
        (panel.get("element") as usize).min(ELEMENTS.len() - 1)
    }

    fn size_index(panel: &Panel) -> usize {
        (panel.get("size") as usize).min(ACROSS.len() - 1)
    }

    fn show(bar: &Cantilever, panel: &Panel) -> Result<Shown, LabError> {
        let kind = ELEMENTS[Self::element_index(panel)];
        let across = ACROSS[Self::size_index(panel)];
        Ok(run(bar, kind, across).map_err(plane_error)?.1)
    }

    fn row(&self) -> &[Measured] {
        self.measured
            .get(Self::element_index(&self.panel))
            .map_or(&[], Vec::as_slice)
    }

    /// The order read from the three sizes 5, 2.5 and 1.25 mm for the
    /// quantity `of`, and the Richardson value of the tip deflection.
    fn orders(&self) -> (Option<f64>, Option<f64>, Option<f64>) {
        let row = self.row();
        let pick = |i: usize| row.get(TRIPLE[i]).copied();
        let (Some(a), Some(b), Some(c)) = (pick(0), pick(1), pick(2)) else {
            return (None, None, None);
        };
        let tip = observed_order(a.tip, b.tip, c.tip, 2.0);
        // The energy error itself falls to zero, so its order is the slope
        // between successive sizes: log₂(e_h / e_{h/2}), averaged over two.
        let energy = (a.energy > 0.0 && b.energy > 0.0 && c.energy > 0.0)
            .then(|| 0.5 * ((a.energy / b.energy).log2() + (b.energy / c.energy).log2()));
        let extrapolated = tip.and_then(|p| richardson(b.tip, c.tip, 2.0, p));
        (tip, energy, extrapolated)
    }
}

impl Lab for ConvergenceBarLab {
    fn describe(&self) -> Description {
        Description {
            name: "convergence-bar".into(),
            title: "How fine is fine enough?".into(),
            summary: "A flat slice through the bar of the chapter on bricks, 60 mm by 10 mm, \
                      held at the wall and loaded with 0.05 N at its free end, is cut into \
                      squares of five sizes and solved with four kinds of square element. \
                      Each answer is compared with the exact deflection from the theory of \
                      elasticity, and the plots show how fast the error falls. The slice \
                      bends in its own plane only (plane strain), with small displacements \
                      and a linear law, so that the exact answer is known; the simulator's \
                      bricks are three-dimensional and nonlinear."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "error-size",
                    "Error against square size (both scales logarithmic)",
                    "log₁₀ of the square size in mm",
                    "log₁₀ of the error in %",
                ),
                plot_spec(
                    "error-unknowns",
                    "Error in the energy norm against unknowns, every element",
                    "log₁₀ of the number of unknowns",
                    "log₁₀ of the error in %",
                ),
            ],
            sources: vec![
                source(
                    "augarde-deeks-2008",
                    "The exact displacement of a cantilever under a parabolic end load \
                     (Timoshenko and Goodier's solution), and its use as a test of \
                     finite elements, with the end held in the exact shape.",
                ),
                source(
                    "bower-solids",
                    "The shear modulus of rubber, 0.4 MPa, and the four- and nine-node \
                     square elements.",
                ),
            ],
            camera: Camera {
                target: [0.052, -0.004, 0.0],
                extent: [0.13, 0.05],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
        if control == "bulk-ratio" {
            let panel = std::mem::replace(&mut self.panel, Panel::new());
            *self = Self::build(panel)?;
        } else {
            self.shown = Self::show(&self.bar, &self.panel)?;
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
        let shown = &self.shown;
        let row = self.row();
        let size_index = Self::size_index(&self.panel);
        let here = row.get(size_index).copied();
        let exact_tip = -self.bar.tip_deflection();
        let largest = shown
            .error_per_area
            .iter()
            .copied()
            .fold(0.0_f64, f64::max)
            .max(f64::MIN_POSITIVE);
        let shares: Vec<f64> = shown
            .error_per_area
            .iter()
            .map(|e| 100.0 * e / largest)
            .collect();
        let mut scene = coloured_slice(
            &shown.mesh,
            &shown.solution,
            &shares,
            (0.0, 100.0),
            ColourMap::Viridis,
            ("Error energy per area, share of the largest", "%"),
        );
        scene.push(exact_outline(&self.bar));
        let tip_y = -here.map_or(0.0, |m| m.tip);
        scene.extend(wall_and_load(LOAD, [LENGTH, tip_y]));
        scene.push(ruler_mm(0.0, LENGTH, -0.5 * DEPTH - 0.009, 0.01, 2));
        scene.push(label(
            [0.0, 0.5 * DEPTH + 0.004, 0.0],
            format!(
                "tip {:.3} mm (exact {:.3} mm, purple)",
                1e3 * here.map_or(0.0, |m| m.tip),
                1e3 * exact_tip
            ),
        ));

        let point = |m: &Measured, value: f64| -> Option<[f64; 2]> {
            Some([log10(1e3 * m.size)?, log10(100.0 * value)?])
        };
        let tip_points: Vec<[f64; 2]> = row
            .iter()
            .filter_map(|m| point(m, (m.tip / exact_tip - 1.0).abs()))
            .collect();
        let energy_points: Vec<[f64; 2]> = row.iter().filter_map(|m| point(m, m.energy)).collect();
        // Lines of slope 1 and 2 through the coarsest energy point, for comparison.
        let slope = |p: f64| -> Vec<[f64; 2]> {
            energy_points.first().map_or(Vec::new(), |&[x0, y0]| {
                let x1 = (1.25_f64).log10();
                vec![[x0, y0], [x1, y0 + p * (x1 - x0)]]
            })
        };
        let unknown_series = ELEMENTS
            .iter()
            .zip(&self.measured)
            .map(|(kind, row)| {
                let points = row
                    .iter()
                    .filter_map(|m| Some([log10(m.unknowns as f64)?, log10(100.0 * m.energy)?]))
                    .collect();
                series(kind.label(), points, SeriesKind::Model)
            })
            .collect();
        let cursor = here.and_then(|m| point(&m, m.energy));
        let plots = vec![
            PlotData {
                name: "error-size".into(),
                series: vec![
                    series("tip deflection", tip_points, SeriesKind::Model),
                    series("energy norm", energy_points.clone(), SeriesKind::Model),
                    series("slope 1, for comparison", slope(1.0), SeriesKind::Exact),
                    series("slope 2, for comparison", slope(2.0), SeriesKind::Exact),
                ],
                cursor,
            },
            PlotData {
                name: "error-unknowns".into(),
                series: unknown_series,
                cursor: here
                    .and_then(|m| Some([log10(m.unknowns as f64)?, log10(100.0 * m.energy)?])),
            },
        ];

        let (tip_order, energy_order, extrapolated) = self.orders();
        let mut notice = String::new();
        if tip_order.is_none() {
            notice = "The tip deflections at 5, 2.5 and 1.25 mm do not approach a limit from one \
                      side, so no order can be read from them."
                .into();
        }
        let tip = here.map_or(0.0, |m| m.tip);
        Frame {
            time: self.time,
            readouts: vec![
                readout("Square size", 1e3 * here.map_or(0.0, |m| m.size), "mm"),
                readout("Unknowns", here.map_or(0.0, |m| m.unknowns as f64), ""),
                readout("Tip deflection, squares", 1e3 * tip, "mm"),
                readout("Tip deflection, exact", 1e3 * exact_tip, "mm"),
                readout("Tip deflection error", 100.0 * (tip / exact_tip - 1.0), "%"),
                readout(
                    "Error in the energy norm",
                    100.0 * here.map_or(0.0, |m| m.energy),
                    "%",
                ),
                readout(
                    "Order from 5, 2.5 and 1.25 mm: tip deflection",
                    tip_order.unwrap_or(0.0),
                    "",
                ),
                readout(
                    "Order from 5, 2.5 and 1.25 mm: energy norm",
                    energy_order.unwrap_or(0.0),
                    "",
                ),
                readout(
                    "Tip deflection extrapolated to size zero (Richardson)",
                    1e3 * extrapolated.unwrap_or(0.0),
                    "mm",
                ),
                readout(
                    "Error of the extrapolated deflection",
                    extrapolated.map_or(0.0, |u| 100.0 * (u / exact_tip - 1.0)),
                    "%",
                ),
            ],
            scene,
            plots,
            notice,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_simulator_s_element_converges_at_second_order_in_deflection() -> Result<(), LabError> {
        let lab = ConvergenceBarLab::new()?;
        let (tip, energy, extrapolated) = lab.orders();
        let tip = tip.ok_or_else(|| LabError::Model("no order".into()))?;
        let energy = energy.ok_or_else(|| LabError::Model("no order".into()))?;
        assert!((tip - 2.0).abs() < 0.2, "{tip}");
        assert!((energy - 1.0).abs() < 0.1, "{energy}");
        let exact = -lab.bar.tip_deflection();
        let extrapolated = extrapolated.ok_or_else(|| LabError::Model("no value".into()))?;
        assert!(
            (extrapolated / exact - 1.0).abs() < 1e-3,
            "{extrapolated} {exact}"
        );
        Ok(())
    }
}
