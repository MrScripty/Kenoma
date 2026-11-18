//! The same bar as `convergence-bar`, bent on seven kinds of element while
//! the material is made harder and harder to squeeze: which elements lock,
//! and what cures them.

use biomech::plane::analysis::{
    cell_centres, cell_pressures, displacement_at, energy_error, solve, Solution,
};
use biomech::plane::cantilever::Cantilever;
use biomech::plane::mesh::Mesh;
use biomech::plane::{Kind, PlaneError};

use super::{
    cantilever, coloured_slice, exact_outline, label, plane_error, plot_spec, readout, ruler_mm,
    series, source, wall_and_load, DEPTH, LENGTH, LOAD,
};
use crate::labs::Panel;
use crate::view::{Camera, ColourMap, Description, Frame, PlotData, SeriesKind};
use crate::{Lab, LabError};

/// The elements offered, in the order of the picker.
const ELEMENTS: [Kind; 7] = [
    Kind::Q4,
    Kind::Q4Mean,
    Kind::Q9,
    Kind::Q9Linear,
    Kind::T3,
    Kind::T3Nodal,
    Kind::T6,
];
/// Elements across the depth offered; six times as many along.
const ACROSS: [usize; 4] = [1, 2, 4, 8];
const ACROSS_NAMES: [&str; 4] = ["1", "2", "4", "8"];
/// The bulk moduli offered, as multiples of the shear modulus.
const RATIOS: [f64; 5] = [10.0, 100.0, 1000.0, 1.0e4, 1.0e5];
const RATIO_NAMES: [&str; 5] = ["10", "100", "1 000", "10 000", "100 000"];

/// The answer on one mesh.
struct Bent {
    mesh: Mesh,
    solution: Solution,
    /// Deflection of the middle of the free end, metres, downward positive.
    tip: f64,
    energy: f64,
}

fn bend(bar: &Cantilever, kind: Kind, across: usize) -> Result<Bent, PlaneError> {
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
    let energy = energy_error(&mesh, &bar.material, bar.thickness, &solution, |p| {
        bar.strain(p)
    })?
    .relative();
    Ok(Bent {
        mesh,
        solution,
        tip,
        energy,
    })
}

pub(crate) struct LockingBarLab {
    panel: Panel,
    time: f64,
    bar: Cantilever,
    shown: Bent,
    /// Tip deflection ÷ exact for each element at each bulk ratio, at the
    /// number across chosen.
    by_ratio: Vec<Vec<[f64; 2]>>,
    /// The same for each number across, at the bulk ratio chosen.
    by_across: Vec<Vec<[f64; 2]>>,
}

impl LockingBarLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let names: Vec<&str> = ELEMENTS.iter().map(|k| k.label()).collect();
        let panel = Panel::new()
            .choice("element", "Element", &names, 0)
            .choice("across", "Elements across the depth", &ACROSS_NAMES, 1)
            .choice(
                "bulk-ratio",
                "Bulk modulus ÷ shear modulus",
                &RATIO_NAMES,
                2,
            );
        let mut lab = Self {
            panel,
            time: 0.0,
            bar: cantilever(1000.0)?,
            shown: bend(&cantilever(1000.0)?, Kind::Q4, 2).map_err(plane_error)?,
            by_ratio: Vec::new(),
            by_across: Vec::new(),
        };
        lab.update(true, true)?;
        Ok(lab)
    }

    fn kind(&self) -> Kind {
        ELEMENTS[(self.panel.get("element") as usize).min(ELEMENTS.len() - 1)]
    }

    fn across(&self) -> usize {
        ACROSS[(self.panel.get("across") as usize).min(ACROSS.len() - 1)]
    }

    fn ratio(&self) -> f64 {
        RATIOS[(self.panel.get("bulk-ratio") as usize).min(RATIOS.len() - 1)]
    }

    /// Solves the case shown, and the curves of the plots that the change
    /// affects.
    fn update(&mut self, ratios: bool, acrosses: bool) -> Result<(), LabError> {
        self.bar = cantilever(self.ratio())?;
        self.shown = bend(&self.bar, self.kind(), self.across()).map_err(plane_error)?;
        if ratios {
            let across = self.across();
            let mut curves = Vec::with_capacity(ELEMENTS.len());
            for kind in ELEMENTS {
                let mut points = Vec::with_capacity(RATIOS.len());
                for ratio in RATIOS {
                    let bar = cantilever(ratio)?;
                    let bent = bend(&bar, kind, across).map_err(plane_error)?;
                    points.push([ratio.log10(), bent.tip / -bar.tip_deflection()]);
                }
                curves.push(points);
            }
            self.by_ratio = curves;
        }
        if acrosses {
            let mut curves = Vec::with_capacity(ELEMENTS.len());
            for kind in ELEMENTS {
                let mut points = Vec::with_capacity(ACROSS.len());
                for across in ACROSS {
                    let bent = bend(&self.bar, kind, across).map_err(plane_error)?;
                    points.push([across as f64, bent.tip / -self.bar.tip_deflection()]);
                }
                curves.push(points);
            }
            self.by_across = curves;
        }
        Ok(())
    }
}

impl Lab for LockingBarLab {
    fn describe(&self) -> Description {
        Description {
            name: "locking-bar".into(),
            title: "Elements that lock, and their cures".into(),
            summary: "The slice of the bar of the laboratory on convergence, held at the wall and loaded at \
                      its free end, is bent on seven kinds of element while its bulk modulus is \
                      raised from 10 to 100 000 times its shear modulus. Some elements stop \
                      bending as the material becomes harder to squeeze (they lock); charging \
                      the volume change less often, or averaging it, or giving the element \
                      more nodes, cures it. Colours show each cell's pressure. The slice bends \
                      in its own plane only, with small displacements, no fibres and a linear \
                      law; the simulator's bricks are three-dimensional and nonlinear."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "by-ratio",
                    "Tip deflection ÷ exact, against how hard the material is to squeeze",
                    "log₁₀ of bulk modulus ÷ shear modulus",
                    "deflection ÷ exact",
                ),
                plot_spec(
                    "by-across",
                    "Tip deflection ÷ exact, against elements across the depth",
                    "elements across",
                    "deflection ÷ exact",
                ),
            ],
            sources: vec![
                source(
                    "augarde-deeks-2008",
                    "The exact displacement of the cantilever under a parabolic end load, \
                     with the end held in the exact shape.",
                ),
                source(
                    "bonet-burton-1998",
                    "The linear triangle with its volume change averaged at the nodes.",
                ),
                source(
                    "bower-solids",
                    "The shear modulus of rubber, 0.4 MPa; locking of elements that must \
                     keep their volume, and its cure by a mean volume change.",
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
        let before = self.panel.get(control);
        self.panel.set(control, value)?;
        let result = match control {
            "across" => self.update(true, false),
            "bulk-ratio" => self.update(false, true),
            _ => self.update(false, false),
        };
        if let Err(error) = result {
            self.panel.set(control, before)?;
            return Err(error);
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
        let pressures =
            cell_pressures(&shown.mesh, &self.bar.material, &shown.solution).unwrap_or_default();
        let exact_pressure: Vec<f64> = cell_centres(&shown.mesh)
            .into_iter()
            .map(|c| {
                let e = self.bar.strain(c);
                -self.bar.material.bulk_modulus() * (e[0] + e[1])
            })
            .collect();
        let kpa: Vec<f64> = pressures.iter().map(|p| 1e-3 * p).collect();
        let reach = exact_pressure
            .iter()
            .chain(&pressures)
            .fold(0.0_f64, |m, p| m.max(1e-3 * p.abs()))
            .max(1e-6);
        let mut scene = coloured_slice(
            &shown.mesh,
            &shown.solution,
            &kpa,
            (-reach, reach),
            ColourMap::CoolWarm,
            ("Pressure in each cell", "kPa"),
        );
        scene.push(exact_outline(&self.bar));
        scene.extend(wall_and_load(LOAD, [LENGTH, -shown.tip]));
        scene.push(ruler_mm(0.0, LENGTH, -0.5 * DEPTH - 0.009, 0.01, 2));
        let exact_tip = -self.bar.tip_deflection();
        scene.push(label(
            [0.0, 0.5 * DEPTH + 0.004, 0.0],
            format!(
                "tip {:.3} mm (exact {:.3} mm, purple)",
                1e3 * shown.tip,
                1e3 * exact_tip
            ),
        ));
        let curves = |rows: &[Vec<[f64; 2]>]| {
            ELEMENTS
                .iter()
                .zip(rows)
                .map(|(kind, points)| series(kind.label(), points.clone(), SeriesKind::Model))
                .collect()
        };
        let index = ELEMENTS.iter().position(|k| *k == self.kind()).unwrap_or(0);
        let ratio_cursor = self.by_ratio.get(index).and_then(|p| {
            p.iter()
                .find(|q| (q[0] - self.ratio().log10()).abs() < 1e-9)
                .copied()
        });
        let across_cursor = self.by_across.get(index).and_then(|p| {
            p.iter()
                .find(|q| (q[0] - self.across() as f64).abs() < 1e-9)
                .copied()
        });
        let largest = pressures.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let smallest = pressures.iter().copied().fold(f64::INFINITY, f64::min);
        let exact_largest = exact_pressure
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        Frame {
            time: self.time,
            readouts: vec![
                readout("Tip deflection, elements", 1e3 * shown.tip, "mm"),
                readout("Tip deflection, exact", 1e3 * exact_tip, "mm"),
                readout("Deflection ÷ exact", shown.tip / exact_tip, ""),
                readout("Error in the energy norm", 100.0 * shown.energy, "%"),
                readout("Unknowns", shown.solution.unknowns as f64, ""),
                readout("Largest cell pressure", 1e-3 * largest, "kPa"),
                readout("Smallest cell pressure", 1e-3 * smallest, "kPa"),
                readout(
                    "Largest exact pressure at a cell centre",
                    1e-3 * exact_largest,
                    "kPa",
                ),
                readout(
                    "Poisson's ratio of the material",
                    self.bar.material.poisson(),
                    "",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "by-ratio".into(),
                    series: curves(&self.by_ratio),
                    cursor: ratio_cursor,
                },
                PlotData {
                    name: "by-across".into(),
                    series: curves(&self.by_across),
                    cursor: across_cursor,
                },
            ],
            notice: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ratio_of(
        lab: &mut LockingBarLab,
        element: usize,
        across: usize,
        ratio: usize,
    ) -> Result<f64, LabError> {
        lab.set("element", element as f64)?;
        lab.set("across", across as f64)?;
        lab.set("bulk-ratio", ratio as f64)?;
        Ok(lab.shown.tip / -lab.bar.tip_deflection())
    }

    #[test]
    fn the_plain_elements_lock_and_the_cured_ones_do_not() -> Result<(), LabError> {
        let mut lab = LockingBarLab::new()?;
        // At bulk modulus 100 000 times the shear modulus, two across:
        let q4 = ratio_of(&mut lab, 0, 1, 4)?;
        let mean = ratio_of(&mut lab, 1, 1, 4)?;
        let linear = ratio_of(&mut lab, 3, 1, 4)?;
        let t3 = ratio_of(&mut lab, 4, 1, 4)?;
        let t6 = ratio_of(&mut lab, 6, 1, 4)?;
        assert!(q4 < 0.2 && t3 < 0.1, "{q4} {t3}");
        assert!(
            (mean - 1.0).abs() < 0.12 && (linear - 1.0).abs() < 0.01 && (t6 - 1.0).abs() < 0.01
        );
        // The plain square does not unlock with more elements across.
        let q4_fine = ratio_of(&mut lab, 0, 3, 4)?;
        assert!(q4_fine < 0.2, "{q4_fine}");
        Ok(())
    }
}
