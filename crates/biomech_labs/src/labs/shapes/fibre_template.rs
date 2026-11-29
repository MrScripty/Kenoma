//! Fibres drawn in a cube and carried into a muscle by its parametrisation,
//! set beside the fibres of a potential solved on the same body.

use std::f64::consts::FRAC_PI_2;

use biomech::geometry::mesh::TriangleMesh;
use biomech::shape::map::{
    boundary_surface, push_forward, BentBar, BroadBlock, CubeMap, FibreTemplate, Spindle,
};
use biomech::tissue::fibre_field::FibreField;
use biomech::tissue::lattice::{Lattice, LatticeSettings};
use biomech::tissue::solid::DEFAULT_MIN_FILL;
use nalgebra::Vector3;

use super::super::tissue::surfaces::{asset, geometry_error};
use super::{label, line, percentile, plot_spec, readout, ruler, series, shape_error, source};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Lattice spacing of the potential, in metres: 4 mm, and 5 mm for the
/// broad block, which is wider (so that one solve stays near a second in
/// the browser).
const SPACING: f64 = 0.004;
const BROAD_SPACING: f64 = 0.005;
/// How many times more the "along the muscle" potential conducts along
/// the muscle's line than across it: within the 30.6–94 that round 10
/// fitted for the long head of biceps, brachialis and ECRL.
pub(crate) const ALONG_RATIO: f64 = 30.0;
/// Template points drawn, along u, v and w.
const DRAWN: [usize; 3] = [12, 6, 3];

/// The three bodies, each a map from the unit cube.
pub(crate) fn spindle() -> Spindle {
    Spindle {
        length: 0.12,
        end_half_width: 0.005,
        belly_half_width: 0.015,
        end_half_depth: 0.004,
        belly_half_depth: 0.010,
    }
}

pub(crate) fn bent_bar() -> BentBar {
    BentBar {
        bend_radius: 0.06,
        angle: FRAC_PI_2,
        half_width: 0.012,
        half_depth: 0.010,
    }
}

pub(crate) fn broad_block() -> BroadBlock {
    BroadBlock {
        length: 0.12,
        origin_width: 0.05,
        insertion_width: 0.02,
        end_thickness: 0.008,
        belly_thickness: 0.02,
    }
}

/// One of the bodies, behind one interface.
#[derive(Clone, Copy)]
pub(crate) enum Body {
    Spindle(Spindle),
    Bent(BentBar),
    Broad(BroadBlock),
}

impl CubeMap for Body {
    fn point(&self, p: &Vector3<f64>) -> Vector3<f64> {
        match self {
            Self::Spindle(m) => m.point(p),
            Self::Bent(m) => m.point(p),
            Self::Broad(m) => m.point(p),
        }
    }
}

/// The template chosen by `index` with the template angle `angle`.
pub(crate) fn template(index: usize, angle: f64) -> FibreTemplate {
    match index {
        1 => FibreTemplate::Unipennate { angle },
        2 => FibreTemplate::Bipennate { angle },
        3 => FibreTemplate::Curved { rise: 0.3 },
        4 => FibreTemplate::Fanned { convergence: 0.8 },
        _ => FibreTemplate::Parallel,
    }
}

/// The potential's kind.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Potential {
    /// 0 on the face u = 0, 1 on the face u = 1.
    EndToEnd,
    /// Also 1 on the sheet v = ½ over the half u > ½.
    OntoSheet,
    /// End to end, conducting [`ALONG_RATIO`] times more along the line.
    Along,
    /// Onto the sheet and along the line.
    SheetAndAlong,
}

/// What solving the potential on one body gave.
pub(crate) struct Compared {
    pub(crate) lattice: Lattice,
    pub(crate) field: FibreField,
    /// Cube point of each cube's centre, where it was found.
    pub(crate) cube_points: Vec<Option<Vector3<f64>>>,
}

/// The muscle's line at cube point `p`: the image of the u axis.
fn line_direction(map: &impl CubeMap, p: &Vector3<f64>) -> Vector3<f64> {
    map.jacobian(p)
        .column(0)
        .into_owned()
        .try_normalize(0.0)
        .unwrap_or_else(Vector3::x)
}

/// The cube point of `x`, starting from the nearest of a few guesses.
fn locate(map: &impl CubeMap, x: &Vector3<f64>) -> Option<Vector3<f64>> {
    let mut best = (f64::INFINITY, Vector3::repeat(0.5));
    for i in 0..=8 {
        for j in 0..=2 {
            for k in 0..=2 {
                let p = Vector3::new(i as f64 / 8.0, j as f64 / 2.0, k as f64 / 2.0);
                let d = (map.point(&p) - x).norm();
                if d < best.0 {
                    best = (d, p);
                }
            }
        }
    }
    map.invert(x, &best.1)
}

/// Solves the potential `kind` on `body`'s lattice.
pub(crate) fn solve(
    body: &Body,
    mesh: &TriangleMesh,
    kind: Potential,
) -> Result<Compared, LabError> {
    let spacing = spacing_of(body);
    let lattice = Lattice::from_surface(mesh, &LatticeSettings::with_spacing(spacing))
        .map_err(geometry_error)?;
    let half = 0.5 * spacing;
    // The end faces are flat: the origin is the nodes within half a spacing
    // of the face u = 0's plane (or behind it), the insertion likewise.
    let middle = |u: f64| Vector3::new(u, 0.5, 0.5);
    let start_point = body.point(&middle(0.0));
    let start_inward = line_direction(body, &middle(0.0));
    let end_point = body.point(&middle(1.0));
    let end_outward = line_direction(body, &middle(1.0));
    let origin = lattice.nodes_where(|x| (x - start_point).dot(&start_inward) < half);
    let sheet = matches!(kind, Potential::OntoSheet | Potential::SheetAndAlong);
    let insertion = lattice.nodes_where(|x| {
        if (x - end_point).dot(&end_outward) > -half {
            return true;
        }
        if !sheet {
            return false;
        }
        locate(body, x).is_some_and(|p| {
            let across = body.jacobian(&p).column(1).norm();
            p.x > 0.5
                && p.x < 1.0
                && (p.y - 0.5).abs() * across <= half
                && (0.0..=1.0).contains(&p.z)
        })
    });
    let cube_points: Vec<Option<Vector3<f64>>> = (0..lattice.cells().len())
        .map(|cell| locate(body, &(lattice.cell_corner(cell) + Vector3::repeat(half))))
        .collect();
    let along = matches!(kind, Potential::Along | Potential::SheetAndAlong);
    let field = if along {
        let directions: Vec<Vector3<f64>> = cube_points
            .iter()
            .map(|p| {
                p.map_or(Vector3::x(), |p| {
                    line_direction(body, &p.map(|c| c.clamp(0.0, 1.0)))
                })
            })
            .collect();
        FibreField::solve_along(
            &lattice,
            &origin,
            &insertion,
            DEFAULT_MIN_FILL,
            &directions,
            ALONG_RATIO,
        )
    } else {
        FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)
    }
    .map_err(geometry_error)?;
    Ok(Compared {
        lattice,
        field,
        cube_points,
    })
}

/// The lattice spacing the potential of `body` is solved on.
pub(crate) fn spacing_of(body: &Body) -> f64 {
    match body {
        Body::Broad(_) => BROAD_SPACING,
        _ => SPACING,
    }
}

/// Angles, in degrees, at the centres of the cubes at least half inside
/// the body: each template fibre against the potential's fibre there, the
/// template fibre against the muscle's line, and the potential's fibre
/// against the line.
pub(crate) fn angles(
    body: &Body,
    template: &FibreTemplate,
    compared: &Compared,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let (mut between, mut template_line, mut potential_line) = (Vec::new(), Vec::new(), Vec::new());
    for (cell, info) in compared.lattice.cells().iter().enumerate() {
        if info.fill < 0.5 {
            continue;
        }
        let (Some(Some(p)), Some(potential)) = (
            compared.cube_points.get(cell),
            compared.field.directions().get(cell),
        ) else {
            continue;
        };
        if !(0.0..=1.0).contains(&p.x) || !(0.0..=1.0).contains(&p.y) || !(0.0..=1.0).contains(&p.z)
        {
            continue;
        }
        let Some(fibre) = push_forward(body, template, p) else {
            continue;
        };
        let direction = line_direction(body, p);
        between.push(fibre.angle(potential).to_degrees());
        template_line.push(fibre.angle(&direction).to_degrees());
        potential_line.push(potential.angle(&direction).to_degrees());
    }
    (between, template_line, potential_line)
}

/// A fibre direction from a cube point to the drawn picture.
fn drawn(x: &Vector3<f64>) -> [f64; 3] {
    [x.x, x.y, x.z]
}

pub(crate) struct FibreTemplateLab {
    panel: Panel,
    /// Simulated time: nothing here moves with it, the scene is fixed by
    /// the controls.
    time: f64,
    bodies: [Body; 3],
    meshes: Vec<TriangleMesh>,
    /// The potential last solved: body, kind and the result.
    compared: Option<(usize, usize, Compared)>,
}

impl FibreTemplateLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice(
                "body",
                "Body",
                &[
                    "spindle, 120 mm long",
                    "bar bent through a right angle",
                    "broad flat block on a bone",
                ],
                0,
            )
            .choice(
                "template",
                "Template in the cube",
                &[
                    "parallel",
                    "unipennate (face w = 0 to face w = 1)",
                    "bipennate about the sheet v = ½",
                    "curved",
                    "fanned",
                ],
                2,
            )
            .range(
                "angle",
                "Angle of a pennate template to the cube's long edge",
                "°",
                (0.0, 60.0, 1.0),
                45.0,
                true,
            )
            .choice(
                "potential",
                "Potential to compare with",
                &[
                    "end to end",
                    "end to end and onto the sheet v = ½",
                    "end to end, conducting 30 times more along the muscle",
                    "onto the sheet and conducting 30 times more along",
                ],
                0,
            );
        let bodies = [
            Body::Spindle(spindle()),
            Body::Bent(bent_bar()),
            Body::Broad(broad_block()),
        ];
        let meshes = bodies
            .iter()
            .map(|b| boundary_surface(b, [24, 8, 6]).map_err(shape_error))
            .collect::<Result<Vec<_>, _>>()?;
        let mut lab = Self {
            panel,
            time: 0.0,
            bodies,
            meshes,
            compared: None,
        };
        lab.prepare()?;
        Ok(lab)
    }

    fn chosen(&self) -> (usize, usize) {
        (
            self.panel.get("body") as usize,
            self.panel.get("potential") as usize,
        )
    }

    fn prepare(&mut self) -> Result<(), LabError> {
        let (body, kind) = self.chosen();
        if matches!(&self.compared, Some((b, k, _)) if *b == body && *k == kind) {
            return Ok(());
        }
        let (Some(map), Some(mesh)) = (self.bodies.get(body), self.meshes.get(body)) else {
            return Err(LabError::Model("no such body".into()));
        };
        let potential = match kind {
            1 => Potential::OntoSheet,
            2 => Potential::Along,
            3 => Potential::SheetAndAlong,
            _ => Potential::EndToEnd,
        };
        self.compared = Some((body, kind, solve(map, mesh, potential)?));
        Ok(())
    }

    fn template(&self) -> FibreTemplate {
        template(
            self.panel.get("template") as usize,
            self.panel.get("angle").to_radians(),
        )
    }
}

impl Lab for FibreTemplateLab {
    fn describe(&self) -> Description {
        Description {
            name: "fibre-template".into(),
            title: "Fibres drawn in a cube and carried into the muscle".into(),
            summary: "Each body is a map from a unit cube: u runs along it, v across it and w \
                      through its depth. A fibre template is a field of directions drawn in the \
                      cube; the red lines are those directions carried into the body by the \
                      map's Jacobian, J t made one unit long. The grey lines are the fibres of a \
                      potential solved on the same body on bricks of 4 mm (5 mm for the broad block), 0 on the face u = 0 \
                      and 1 on the face u = 1, and, if chosen, also 1 on the internal sheet \
                      v = ½ over the far half of the body, or conducting 30 times more along the \
                      muscle's line than across it. The templates are drawn, not measured; the \
                      bodies are simple shapes of a muscle's size, not muscles. The bodies are \
                      drawn at their own size, the bent bar at seven tenths."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "angles",
                "Angle between template and potential fibres, bricks in order of angle",
                "share of bricks (%)",
                "angle (°)",
            )],
            sources: vec![
                source(
                    "blemker-delp-2005",
                    "Fibre templates (parallel, pennate, curved, fanned) in a unit cube, mapped \
                     into each muscle's mesh with the same map.",
                ),
                source(
                    "choi2013-laplacian-fascicles",
                    "Fibre directions as the gradient of a potential that solves Laplace's \
                     equation (read in part).",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.0, 0.0],
                extent: [0.13, 0.08],
                azimuth: 15.0,
                elevation: 35.0,
            },
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        ["spindle", "bent-bar", "broad-block"]
            .iter()
            .zip(&self.meshes)
            .map(|(name, mesh)| asset(name, mesh))
            .collect()
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.prepare()?;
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
        let (index, _) = self.chosen();
        let template = self.template();
        let (Some(body), Some((_, _, compared))) = (self.bodies.get(index), self.compared.as_ref())
        else {
            return Frame {
                time: 0.0,
                readouts: Vec::new(),
                scene: Vec::new(),
                plots: Vec::new(),
                notice: "No such body.".into(),
            };
        };
        let scale = if index == 1 { 0.7 } else { 1.0 };
        let shift = if index == 1 {
            Vector3::new(-0.03, -0.03, 0.0)
        } else {
            Vector3::zeros()
        };
        let place = |x: Vector3<f64>| drawn(&((x + shift) * scale));
        let name = ["spindle", "bent-bar", "broad-block"]
            .get(index)
            .copied()
            .unwrap_or("spindle");
        let mut scene = vec![Item::Asset {
            name: name.into(),
            origin: drawn(&(shift * scale)),
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            scale,
            role: Role::Reference,
        }];
        // Template fibres at a grid of cube points.
        let [nu, nv, nw] = DRAWN;
        let mut smallest_det = f64::INFINITY;
        let mut worked = None;
        for i in 0..nu {
            for j in 0..nv {
                for k in 0..nw {
                    let p = Vector3::new(
                        (i as f64 + 0.5) / nu as f64,
                        (j as f64 + 0.5) / nv as f64,
                        (k as f64 + 0.5) / nw as f64,
                    );
                    smallest_det = smallest_det.min(body.jacobian(&p).determinant());
                    if let Some(a) = push_forward(body, &template, &p) {
                        let x = body.point(&p);
                        let reach = a * 0.004;
                        scene.push(line(vec![place(x - reach), place(x + reach)], Role::Muscle));
                    }
                }
            }
        }
        // The worked example's point: the belly's middle, three quarters across.
        let worked_point = Vector3::new(0.5, 0.75, 0.5);
        if let Some(a) = push_forward(body, &template, &worked_point) {
            let along = line_direction(body, &worked_point);
            worked = Some(a.angle(&along).to_degrees());
        }
        // Potential fibres in the bricks at least half inside.
        let spacing = spacing_of(body);
        let half = Vector3::repeat(0.5 * spacing);
        for (cell, info) in compared.lattice.cells().iter().enumerate() {
            if info.fill < 0.5 {
                continue;
            }
            if let Some(direction) = compared.field.directions().get(cell) {
                let centre = compared.lattice.cell_corner(cell) + half;
                let reach = direction * (0.35 * spacing);
                scene.push(line(
                    vec![place(centre - reach), place(centre + reach)],
                    Role::Guide,
                ));
            }
        }
        let bounds = self.meshes.get(index).and_then(TriangleMesh::bounds);
        if let Some(b) = &bounds {
            let below = scale * (b.min.y + shift.y) - 0.008;
            scene.push(ruler(
                b.min.x + shift.x,
                b.max.x + shift.x,
                scale,
                below,
                scale * (b.max.z + shift.z),
                0.01,
            ));
            scene.push(label(
                [0.0, scale * (b.max.y + shift.y) + 0.01, 0.0],
                "red: template carried in by J t; grey: the potential's fibres",
            ));
        }
        let (between, template_line, potential_line) = angles(body, &template, compared);
        let mut sorted = between.clone();
        sorted.sort_by(f64::total_cmp);
        let count = sorted.len().max(1) as f64;
        let curve: Vec<[f64; 2]> = sorted
            .iter()
            .enumerate()
            .map(|(i, a)| [100.0 * (i as f64 + 0.5) / count, *a])
            .collect();
        let mut readouts = vec![
            readout(
                "Smallest Jacobian determinant of the map, sampled",
                1e6 * smallest_det,
                "cm³ per unit cube",
            ),
            readout("Bricks compared", between.len() as f64, ""),
            readout(
                "Angle between template and potential fibres: median",
                percentile(&between, 0.5),
                "°",
            ),
            readout(
                "Angle between template and potential fibres: 90th percentile",
                percentile(&between, 0.9),
                "°",
            ),
            readout(
                "Template fibres' angle to the muscle's line: median",
                percentile(&template_line, 0.5),
                "°",
            ),
            readout(
                "Potential's fibres' angle to the muscle's line: median",
                percentile(&potential_line, 0.5),
                "°",
            ),
        ];
        if let Some(angle) = worked {
            readouts.push(readout(
                "Template fibre's angle to the line at u = ½, v = ¾, w = ½",
                angle,
                "°",
            ));
        }
        let plot = vec![series("angle in each brick", curve, SeriesKind::Model)];
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![PlotData {
                name: "angles".into(),
                series: plot,
                cursor: None,
            }],
            notice: if smallest_det > 0.0 {
                String::new()
            } else {
                "The map folds: its Jacobian determinant is not positive everywhere.".into()
            },
        }
    }
}
