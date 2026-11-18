//! A bar with a thin neck, held at the wall and loaded at its free end, on
//! squares of 2.5 mm refined by one or two levels near the neck, along its
//! whole surface, or everywhere: how much of the accuracy local refinement
//! buys, and the ties that keep the small squares on the large ones' edges.

use biomech::plane::analysis::{displacement_at, edge_loads, solve, work, Solution};
use biomech::plane::mesh::Mesh;
use biomech::plane::{Elastic, Kind, PlaneError};

use super::{
    coloured_slice, label, log10, plane_error, plot_spec, readout, ruler_mm, series, source,
    wall_and_load, DEPTH, LENGTH, SHEAR_MODULUS, THICKNESS,
};
use crate::labs::Panel;
use crate::view::{Camera, ColourMap, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Side of the coarsest squares, in metres.
const BASE: f64 = 0.0025;
/// Where the neck is along the bar, and its depth, in metres: the bar keeps
/// only its lowest 2.5 mm between 25 and 35 mm from the wall.
const NECK: [f64; 2] = [0.025, 0.035];
const NECK_DEPTH: f64 = 0.0025;
/// Bulk modulus ÷ shear modulus.
const BULK_RATIO: f64 = 1000.0;
/// Total load at the free end, newtons, downward: a tenth of the other
/// bars', because the neck is far more flexible.
const NECK_LOAD: f64 = 0.005;
/// Squares of the reference answer: nine-node squares this size, in metres.
const REFERENCE_SIZE: f64 = 0.000_625;

const PLANS: [&str; 6] = [
    "none: 2.5 mm everywhere",
    "one level near the neck",
    "two levels near the neck",
    "one level along the whole surface",
    "uniform: 1.25 mm",
    "uniform: 0.625 mm",
];

/// Whether the point lies in the bar (outside the cut-away part of the neck).
fn inside(p: [f64; 2]) -> bool {
    let bottom = -0.5 * DEPTH;
    p[0] > 0.0
        && p[0] < LENGTH
        && p[1] > bottom
        && p[1] < 0.5 * DEPTH
        && !(p[0] > NECK[0] && p[0] < NECK[1] && p[1] > bottom + NECK_DEPTH)
}

/// Distance from a point to the neck's two inner corners, the places where
/// the strain is concentrated.
fn to_neck(p: [f64; 2]) -> f64 {
    let y = -0.5 * DEPTH + NECK_DEPTH;
    NECK.iter()
        .map(|&x| (p[0] - x).hypot(p[1] - y))
        .fold(f64::INFINITY, f64::min)
}

/// The mesh for a refinement plan.
fn mesh_for(plan: usize) -> Result<Mesh, PlaneError> {
    let origin = [0.0, -0.5 * DEPTH];
    let base = [
        (LENGTH / BASE).round() as usize,
        (DEPTH / BASE).round() as usize,
    ];
    let near = |levels: u32| move |c: [f64; 2]| if to_neck(c) < 2.0 * BASE { levels } else { 0 };
    match plan {
        1 => Mesh::quadtree(
            Kind::Q4Mean,
            origin,
            [LENGTH, DEPTH],
            base,
            1,
            inside,
            near(1),
        ),
        2 => Mesh::quadtree(
            Kind::Q4Mean,
            origin,
            [LENGTH, DEPTH],
            base,
            2,
            inside,
            near(2),
        ),
        3 => Mesh::quadtree(
            Kind::Q4Mean,
            origin,
            [LENGTH, DEPTH],
            base,
            1,
            inside,
            |c| {
                let edge = [[BASE, 0.0], [-BASE, 0.0], [0.0, BASE], [0.0, -BASE]];
                u32::from(edge.iter().any(|d| !inside([c[0] + d[0], c[1] + d[1]])))
            },
        ),
        4 => Mesh::quadtree(
            Kind::Q4Mean,
            origin,
            [LENGTH, DEPTH],
            base,
            1,
            inside,
            |_| 1,
        ),
        5 => Mesh::quadtree(
            Kind::Q4Mean,
            origin,
            [LENGTH, DEPTH],
            base,
            2,
            inside,
            |_| 2,
        ),
        _ => Mesh::quadtree(
            Kind::Q4Mean,
            origin,
            [LENGTH, DEPTH],
            base,
            0,
            inside,
            |_| 0,
        ),
    }
}

/// The answer on a mesh: held still at the wall, with the load spread evenly
/// over the free end.
struct Answer {
    mesh: Mesh,
    solution: Solution,
    /// Deflection of the middle of the free end, metres, downward positive.
    tip: f64,
    /// Work of the load, joules.
    work: f64,
}

fn answer(mesh: Mesh, material: &Elastic) -> Result<Answer, PlaneError> {
    let held: Vec<[Option<f64>; 2]> = mesh
        .nodes()
        .iter()
        .map(|p| {
            if p[0].abs() < 1e-12 {
                [Some(0.0), Some(0.0)]
            } else {
                [None, None]
            }
        })
        .collect();
    let traction = -NECK_LOAD / (DEPTH * THICKNESS);
    let loads = edge_loads(&mesh, LENGTH, THICKNESS, |_| [0.0, traction]);
    let solution = solve(&mesh, material, THICKNESS, &held, &loads)?;
    let tip = displacement_at(&mesh, &solution, [LENGTH, 0.0]).map_or(f64::NAN, |u| -u[1]);
    let work = work(&solution, &loads);
    Ok(Answer {
        mesh,
        solution,
        tip,
        work,
    })
}

pub(crate) struct OctreeBarLab {
    panel: Panel,
    time: f64,
    material: Elastic,
    /// The nine-node reference answer: tip deflection and work.
    reference: (f64, f64),
    shown: Answer,
    /// Unknowns and tip error (%) of every plan, in the order of `PLANS`.
    costs: Vec<(usize, f64)>,
}

impl OctreeBarLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new().choice("plan", "Refinement", &PLANS, 2);
        let material =
            Elastic::new(SHEAR_MODULUS, BULK_RATIO * SHEAR_MODULUS).map_err(plane_error)?;
        let across = [
            (LENGTH / REFERENCE_SIZE).round() as usize,
            (DEPTH / REFERENCE_SIZE).round() as usize,
        ];
        let reference_mesh = Mesh::rectangle(
            Kind::Q9Linear,
            [0.0, -0.5 * DEPTH],
            [LENGTH, DEPTH],
            across,
            inside,
        )
        .map_err(plane_error)?;
        let reference = answer(reference_mesh, &material).map_err(plane_error)?;
        let reference = (reference.tip, reference.work);
        let mut costs = Vec::with_capacity(PLANS.len());
        for plan in 0..PLANS.len() {
            let a = answer(mesh_for(plan).map_err(plane_error)?, &material).map_err(plane_error)?;
            costs.push((a.solution.unknowns, 100.0 * (a.tip / reference.0 - 1.0)));
        }
        let shown = answer(
            mesh_for(panel.get("plan") as usize).map_err(plane_error)?,
            &material,
        )
        .map_err(plane_error)?;
        Ok(Self {
            panel,
            time: 0.0,
            material,
            reference,
            shown,
            costs,
        })
    }
}

impl Lab for OctreeBarLab {
    fn describe(&self) -> Description {
        Description {
            name: "octree-bar".into(),
            title: "Squares of two sizes".into(),
            summary: "A slice through a bar 60 mm by 10 mm with a neck 2.5 mm deep, held at the \
                      wall and loaded with 0.005 N at its free end, is cut into squares of \
                      2.5 mm (the simulator's kind, with one mean volume change each), refined \
                      near the neck, along the whole surface, or everywhere. Where a large \
                      square meets two small ones, the node between them is tied to the middle \
                      of the large square's edge (red). Each answer is compared with a \
                      reference on nine-node squares of 0.625 mm. The slice bends in its own \
                      plane only, with small displacements and a linear law."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "cost",
                "Error in the tip deflection against unknowns",
                "log₁₀ of the number of unknowns",
                "log₁₀ of the error in %",
            )],
            sources: vec![
                source(
                    "bower-solids",
                    "The shear modulus of rubber, 0.4 MPa, and the four- and nine-node \
                     square elements.",
                ),
                source(
                    "badia2021-unfitted-nonlinear",
                    "Squares refined locally on a lattice, with the hanging nodes held to \
                     the coarser neighbour's edge so that the displacement stays continuous.",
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
        let plan = self.panel.get("plan") as usize;
        self.shown =
            answer(mesh_for(plan).map_err(plane_error)?, &self.material).map_err(plane_error)?;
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
        let sizes: Vec<f64> = shown.mesh.sizes().iter().map(|s| 1e3 * s).collect();
        let mut scene = coloured_slice(
            &shown.mesh,
            &shown.solution,
            &sizes,
            (0.0, 1e3 * BASE),
            ColourMap::Viridis,
            ("Square size", "mm"),
        );
        let at = |node: usize| {
            let p = shown.mesh.nodes().get(node).copied().unwrap_or([0.0; 2]);
            let u = shown
                .solution
                .displacement
                .get(node)
                .copied()
                .unwrap_or([0.0; 2]);
            [p[0] + u[0], p[1] + u[1], 0.0]
        };
        for tie in shown.mesh.ties() {
            let p = at(tie.node);
            scene.push(Item::Sphere {
                center: p,
                radius: 0.0002,
                role: Role::Force,
            });
            for end in tie.between {
                let q = at(end);
                scene.push(Item::Line {
                    points: vec![
                        p,
                        [
                            p[0] + 0.35 * (q[0] - p[0]),
                            p[1] + 0.35 * (q[1] - p[1]),
                            0.0,
                        ],
                    ],
                    role: Role::Force,
                });
            }
        }
        scene.extend(wall_and_load(NECK_LOAD, [LENGTH, -shown.tip]));
        scene.push(ruler_mm(0.0, LENGTH, -0.5 * DEPTH - 0.009, 0.01, 2));
        scene.push(label(
            [0.0, 0.5 * DEPTH + 0.004, 0.0],
            format!(
                "tip {:.3} mm (reference {:.3} mm)",
                1e3 * shown.tip,
                1e3 * self.reference.0
            ),
        ));
        let point = |&(unknowns, error): &(usize, f64)| -> Option<[f64; 2]> {
            Some([log10(unknowns as f64)?, log10(error.abs())?])
        };
        let pick = |plans: &[usize]| -> Vec<[f64; 2]> {
            plans
                .iter()
                .filter_map(|&p| self.costs.get(p).and_then(point))
                .collect()
        };
        let plan = self.panel.get("plan") as usize;
        let plots = vec![PlotData {
            name: "cost".into(),
            series: vec![
                series("uniform squares", pick(&[0, 4, 5]), SeriesKind::Model),
                series("refined near the neck", pick(&[0, 1, 2]), SeriesKind::Model),
                series(
                    "refined along the surface",
                    pick(&[0, 3]),
                    SeriesKind::Model,
                ),
            ],
            cursor: self.costs.get(plan).and_then(point),
        }];
        Frame {
            time: self.time,
            readouts: vec![
                readout("Unknowns", shown.solution.unknowns as f64, ""),
                readout("Squares", shown.mesh.cells().len() as f64, ""),
                readout("Tied nodes", shown.mesh.ties().len() as f64, ""),
                readout("Tip deflection", 1e3 * shown.tip, "mm"),
                readout("Tip deflection, reference", 1e3 * self.reference.0, "mm"),
                readout(
                    "Tip deflection error",
                    100.0 * (shown.tip / self.reference.0 - 1.0),
                    "%",
                ),
                readout(
                    "Error in the work of the load",
                    100.0 * (shown.work / self.reference.1 - 1.0),
                    "%",
                ),
            ],
            scene,
            plots,
            notice: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refining_near_the_neck_buys_most_of_the_accuracy_for_fewer_unknowns() -> Result<(), LabError>
    {
        let lab = OctreeBarLab::new()?;
        for (plan, (unknowns, error)) in PLANS.iter().zip(&lab.costs) {
            println!("{plan}: {unknowns} unknowns, tip error {error:.3} %");
        }
        let (coarse, near, uniform) = (lab.costs[0], lab.costs[2], lab.costs[5]);
        assert!(near.1.abs() < 0.5 * coarse.1.abs(), "{near:?} {coarse:?}");
        assert!(near.0 < uniform.0 / 2, "{near:?} {uniform:?}");
        Ok(())
    }
}
