//! Which nodes of a lattice an attachment binds to the bone: the default
//! rule, which binds every cube that holds a vertex of the footprint, against
//! binding by area, which binds every cube that holds enough of the
//! footprint's area. Both rules are the tissue arm's own
//! (`biomech_arm::tissue_binding`); the lab applies them to a sheet of
//! muscle whose lower face is its footprint on a bone, triangulated more or
//! less finely.

use std::collections::BTreeMap;

use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::lattice::{Lattice, LatticeSettings};
use biomech_arm::tissue_binding::{area_by_cube, nodes_by_area, nodes_of_vertices, DEFAULT_SHARE};
use nalgebra::Vector3;

use super::{label, line, plot_spec, readout, ruler_mm, source};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, Series, SeriesKind};
use crate::{Lab, LabError};

/// The sheet's length along x, its thickness and its width, in metres: a
/// thin sheet of muscle lying on a bone, its whole lower face the footprint.
/// Neither length nor width is a whole number of cubes, so the footprint
/// covers the last row of cubes along each edge only in part.
pub(crate) const BLOCK: [f64; 3] = [0.066, 0.004, 0.044];
/// Edge of the lattice's cubes, in metres: the tissue arm's 8 mm.
pub(crate) const SPACING: f64 = 0.008;
/// Triangle size of the worked example, in metres.
pub(crate) const EXAMPLE_TRIANGLE: f64 = 0.024;
/// Triangle sizes the plot sweeps, in millimetres.
const SWEEP_MM: [f64; 12] = [
    2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0,
];
/// Thickness of the bone drawn under the footprint, in metres.
const BONE_DEPTH: f64 = 0.004;

/// The corners' coordinates along one axis: `length` cut into equal parts no
/// longer than `size`.
fn grid_lines(length: f64, size: f64) -> Vec<f64> {
    let parts = (length / size - 1e-9).ceil().max(1.0) as usize;
    (0..=parts)
        .map(|k| length * k as f64 / parts as f64)
        .collect()
}

/// The sheet's closed surface with triangles about `size` metres across:
/// every face is cut into a grid of near-square cells, each cut in two.
pub(crate) fn block_surface(size: f64) -> Result<TriangleMesh, LabError> {
    let lines = BLOCK.map(|length| grid_lines(length, size));
    let mut vertices: Vec<Vector3<f64>> = Vec::new();
    let mut index_of: BTreeMap<[i64; 3], u32> = BTreeMap::new();
    let mut vertex = |p: Vector3<f64>| -> u32 {
        // Faces meet on shared edges: weld equal corners (to 1 nm).
        let key = [p.x, p.y, p.z].map(|c| (c * 1e9).round() as i64);
        *index_of.entry(key).or_insert_with(|| {
            vertices.push(p);
            (vertices.len() - 1) as u32
        })
    };
    let mut triangles = Vec::new();
    // Each face: the fixed axis, its side, and the two axes it spans,
    // ordered so that the normal points out of the block.
    let faces: [(usize, bool, usize, usize); 6] = [
        (0, false, 2, 1),
        (0, true, 1, 2),
        (1, false, 0, 2),
        (1, true, 2, 0),
        (2, false, 1, 0),
        (2, true, 0, 1),
    ];
    for (fixed, far, u, v) in faces {
        let (lu, lv) = (&lines[u], &lines[v]);
        let (nu, nv) = (lu.len() - 1, lv.len() - 1);
        let at = |i: usize, j: usize| -> Vector3<f64> {
            let mut p = Vector3::zeros();
            p[fixed] = if far { BLOCK[fixed] } else { 0.0 };
            p[u] = lu.get(i).copied().unwrap_or(0.0);
            p[v] = lv.get(j).copied().unwrap_or(0.0);
            p
        };
        for i in 0..nu {
            for j in 0..nv {
                let a = vertex(at(i, j));
                let b = vertex(at(i + 1, j));
                let c = vertex(at(i + 1, j + 1));
                let d = vertex(at(i, j + 1));
                triangles.push([a, b, c]);
                triangles.push([a, c, d]);
            }
        }
    }
    TriangleMesh::new(vertices, triangles)
        .map_err(|error| LabError::Model(format!("the block's surface: {error}")))
}

/// Whether the surface point `p` belongs to the footprint: the lower face.
fn on_footprint(p: &Vector3<f64>) -> bool {
    p.y.abs() < 1e-12
}

/// What each rule binds for one triangulation of the block.
pub(crate) struct Binding {
    pub(crate) mesh: TriangleMesh,
    pub(crate) lattice: Lattice,
    /// The footprint: the vertices of the block's lower face.
    pub(crate) footprint: Vec<u32>,
    /// Cubes holding a vertex of the footprint.
    pub(crate) vertex_cubes: Vec<usize>,
    /// Footprint area in each cube that holds any, square metres.
    pub(crate) area: BTreeMap<usize, f64>,
    pub(crate) vertex_nodes: Vec<usize>,
    pub(crate) area_nodes: Vec<usize>,
}

impl Binding {
    /// Builds the block with triangles about `size` metres across on cubes of
    /// [`SPACING`], and binds its lower face by both rules, binding by area at
    /// `share` of a cube face.
    pub(crate) fn new(size: f64, share: f64) -> Result<Self, LabError> {
        let mesh = block_surface(size)?;
        let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(SPACING))
            .map_err(|error| LabError::Model(format!("the lattice: {error}")))?;
        let surface = lattice
            .embed_surface(&mesh)
            .map_err(|error| LabError::Model(format!("the surface in its lattice: {error}")))?;
        let footprint: Vec<u32> = mesh
            .vertices()
            .iter()
            .enumerate()
            .filter(|(_, p)| on_footprint(p))
            .map(|(index, _)| index as u32)
            .collect();
        let mut vertex_cubes: Vec<usize> = footprint
            .iter()
            .filter_map(|&v| surface.points.get(v as usize).map(|p| p.cell))
            .collect();
        vertex_cubes.sort_unstable();
        vertex_cubes.dedup();
        let vertex_nodes = nodes_of_vertices(&lattice, &surface, &footprint);
        let area = area_by_cube(&lattice, &mesh, &footprint);
        let area_nodes = nodes_by_area(&lattice, &mesh, &footprint, share);
        Ok(Self {
            mesh,
            lattice,
            footprint,
            vertex_cubes,
            area,
            vertex_nodes,
            area_nodes,
        })
    }

    /// Cubes bound by area at `share` of a cube face (the rule's own choice,
    /// without its fallback for a footprint smaller than that everywhere).
    pub(crate) fn area_cubes(&self, share: f64) -> Vec<usize> {
        let least = share * SPACING * SPACING;
        self.area
            .iter()
            .filter(|(_, area)| **area >= least)
            .map(|(cube, _)| *cube)
            .collect()
    }

    /// The footprint's area as binding by area counts it, square metres.
    pub(crate) fn counted_area(&self) -> f64 {
        self.area.values().sum()
    }
}

pub(crate) struct BindingLab {
    panel: Panel,
    binding: Binding,
    /// Nodes bound against triangle size (mm): by vertex, by area.
    curves: (Vec<[f64; 2]>, Vec<[f64; 2]>),
    time: f64,
}

impl BindingLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "triangle",
                "Size of the surface's triangles",
                "mm",
                (2.0, 24.0, 1.0),
                1e3 * EXAMPLE_TRIANGLE,
                true,
            )
            .range(
                "share",
                "Binding by area: least share of a cube face",
                "",
                (0.02, 0.5, 0.01),
                DEFAULT_SHARE,
                true,
            )
            .choice(
                "rule",
                "Rule drawn",
                &["by vertex (the default)", "by area"],
                0,
            );
        let binding = Binding::new(EXAMPLE_TRIANGLE, DEFAULT_SHARE)?;
        let mut lab = Self {
            panel,
            binding,
            curves: (Vec::new(), Vec::new()),
            time: 0.0,
        };
        lab.sweep()?;
        Ok(lab)
    }

    fn sweep(&mut self) -> Result<(), LabError> {
        let share = self.panel.get("share");
        let (mut by_vertex, mut by_area) = (Vec::new(), Vec::new());
        for size in SWEEP_MM {
            let binding = Binding::new(size * 1e-3, share)?;
            by_vertex.push([size, binding.vertex_nodes.len() as f64]);
            by_area.push([size, binding.area_nodes.len() as f64]);
        }
        self.curves = (by_vertex, by_area);
        Ok(())
    }

    fn rebuild(&mut self) -> Result<(), LabError> {
        self.binding = Binding::new(1e-3 * self.panel.get("triangle"), self.panel.get("share"))?;
        self.sweep()
    }

    fn by_area(&self) -> bool {
        self.panel.get("rule") > 0.5
    }
}

/// The twelve edges of the cube `cell` of `lattice`.
fn cube_edges(lattice: &Lattice, cell: usize, role: Role) -> Vec<Item> {
    let corner = lattice.cell_corner(cell);
    let h = lattice.spacing();
    let at = |bits: usize| -> [f64; 3] {
        let p = corner
            + Vector3::new(
                h * (bits & 1) as f64,
                h * ((bits >> 1) & 1) as f64,
                h * ((bits >> 2) & 1) as f64,
            );
        [p.x, p.y, p.z]
    };
    let mut edges = Vec::new();
    for a in 0..8_usize {
        for axis in 0..3 {
            let b = a | (1 << axis);
            if b != a {
                edges.push(line(vec![at(a), at(b)], role));
            }
        }
    }
    edges
}

impl Lab for BindingLab {
    fn describe(&self) -> Description {
        Description {
            name: "binding-rules".into(),
            title: "Binding an attachment by vertex or by area".into(),
            summary: "A sheet of muscle lies on a bone with its whole lower face as its \
                      footprint. The default rule binds the corners of every 8 mm cube that holds \
                      a corner of the face's triangles, so how many nodes it binds depends on how \
                      finely the face is triangulated; binding by area binds every cube that \
                      holds enough of the face's area. The sheet is not solved here: the lab \
                      shows only which nodes each rule holds to the bone."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "nodes",
                "Nodes bound to the bone",
                "size of the triangles (mm)",
                "nodes bound",
            )],
            sources: vec![source(
                "mcadams2011-skinning",
                "Embedding a surface in a lattice of cubes, whose nodes carry it.",
            )],
            camera: Camera {
                target: [0.5 * BLOCK[0], 0.004, 0.5 * BLOCK[2]],
                extent: [0.1, 0.075],
                azimuth: 30.0,
                elevation: 35.0,
            },
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        let before = self.panel.get(control);
        self.panel.set(control, value)?;
        if control != "rule" && (self.panel.get(control) - before).abs() > 0.0 {
            if let Err(error) = self.rebuild() {
                self.panel.set(control, before)?;
                return Err(error);
            }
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
        let b = &self.binding;
        let share = self.panel.get("share");
        let area_cubes = b.area_cubes(share);
        let face = SPACING * SPACING;
        let mut scene = vec![Item::Box {
            center: [0.5 * BLOCK[0], -0.5 * BONE_DEPTH, 0.5 * BLOCK[2]],
            half_extents: [
                0.5 * BLOCK[0] + 0.004,
                0.5 * BONE_DEPTH,
                0.5 * BLOCK[2] + 0.004,
            ],
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            role: Role::Bone,
        }];
        scene.push(Item::Mesh {
            vertices: b.mesh.vertices().iter().map(|p| [p.x, p.y, p.z]).collect(),
            triangles: b.mesh.triangles().to_vec(),
            role: Role::Muscle,
        });
        // The footprint's triangle edges, just above the bone.
        for triangle in b.mesh.triangles() {
            let corners: Vec<[f64; 3]> = triangle
                .iter()
                .filter_map(|&c| b.mesh.vertices().get(c as usize))
                .filter(|p| on_footprint(p))
                .map(|p| [p.x, 0.0002, p.z])
                .collect();
            if corners.len() == 3 {
                let mut closed = corners.clone();
                closed.extend(corners.first().copied());
                scene.push(line(closed, Role::Tendon));
            }
        }
        for &v in &b.footprint {
            if let Some(p) = b.mesh.vertices().get(v as usize) {
                scene.push(Item::Sphere {
                    center: [p.x, 0.0003, p.z],
                    radius: 0.0006,
                    role: Role::Tendon,
                });
            }
        }
        let (cubes, nodes) = if self.by_area() {
            (&area_cubes, &b.area_nodes)
        } else {
            (&b.vertex_cubes, &b.vertex_nodes)
        };
        for &cube in cubes {
            scene.extend(cube_edges(&b.lattice, cube, Role::Accent));
        }
        for &node in nodes {
            if let Some(p) = b.lattice.nodes().get(node) {
                scene.push(Item::Sphere {
                    center: [p.x, p.y, p.z],
                    radius: 0.0009,
                    role: Role::Accent,
                });
            }
        }
        // The touched cube holding the least of the footprint, labelled with
        // its share of a face.
        if let Some((&cube, &area)) = b.area.iter().min_by(|p, q| p.1.total_cmp(q.1)) {
            let c = b.lattice.cell_corner(cube);
            scene.push(label(
                [
                    c.x + 0.5 * SPACING,
                    -BONE_DEPTH - 0.002,
                    c.z + 0.5 * SPACING,
                ],
                format!("least: {:.1} mm², {:.2} of a face", 1e6 * area, area / face),
            ));
        }
        // Ticks every 11 mm: the corners of 22 mm triangles fall on every
        // second one.
        scene.push(ruler_mm(
            0.0,
            BLOCK[0],
            -BONE_DEPTH,
            BLOCK[2] + 0.006,
            0.011,
            2,
        ));
        scene.push(label(
            [-0.004, BLOCK[1] + 0.002, 0.5 * BLOCK[2]],
            format!(
                "muscle sheet {:.0} × {:.0} × {:.0} mm",
                1e3 * BLOCK[0],
                1e3 * BLOCK[2],
                1e3 * BLOCK[1]
            ),
        ));
        scene.push(label(
            [-0.006, -BONE_DEPTH, 0.5 * BLOCK[2]],
            format!("bone; cubes {:.0} mm", 1e3 * SPACING),
        ));
        scene.push(label(
            [BLOCK[0] + 0.004, BLOCK[1] + 0.004, 0.0],
            format!(
                "{}: {} cubes, {} nodes",
                if self.by_area() {
                    "by area"
                } else {
                    "by vertex"
                },
                cubes.len(),
                nodes.len()
            ),
        ));
        let readouts = vec![
            readout(
                "Footprint: area of the lower face",
                1e6 * BLOCK[0] * BLOCK[2],
                "mm²",
            ),
            readout(
                "Footprint: triangle corners in it",
                b.footprint.len() as f64,
                "",
            ),
            readout(
                "Footprint area, as binding by area counts it",
                1e6 * b.counted_area(),
                "mm²",
            ),
            readout("Cubes the footprint touches", b.area.len() as f64, ""),
            readout("By vertex: cubes bound", b.vertex_cubes.len() as f64, ""),
            readout("By vertex: nodes bound", b.vertex_nodes.len() as f64, ""),
            readout("By area: cubes bound", area_cubes.len() as f64, ""),
            readout("By area: nodes bound", b.area_nodes.len() as f64, ""),
            readout(
                "By area: least area a cube must hold",
                1e6 * share * face,
                "mm²",
            ),
        ];
        let triangle = self.panel.get("triangle");
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![PlotData {
                name: "nodes".into(),
                series: vec![
                    Series {
                        label: "By vertex (the default)".into(),
                        points: self.curves.0.clone(),
                        kind: SeriesKind::Model,
                        source: None,
                    },
                    Series {
                        label: "By area".into(),
                        points: self.curves.1.clone(),
                        kind: SeriesKind::Model,
                        source: None,
                    },
                ],
                cursor: Some([
                    triangle,
                    if self.by_area() {
                        b.area_nodes.len() as f64
                    } else {
                        b.vertex_nodes.len() as f64
                    },
                ]),
            }],
            notice: String::new(),
        }
    }
}
