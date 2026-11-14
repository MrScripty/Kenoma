//! The rectangular block of bricks the tissue labs share: its nodes, its
//! supports and how it is drawn.
//!
//! The block lies along +x. Its axis is the x axis itself, so its
//! cross-section is centred on y = 0 and z = 0 and it thickens evenly on all
//! four sides.

use biomech::tissue::outer_faces::{edges, outer_faces, triangles};
use biomech::tissue::solid::{Material, Solid, SolidError};
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use crate::view::{Item, Role};
use crate::LabError;

pub(super) fn model_error(error: SolidError) -> LabError {
    LabError::Model(error.to_string())
}

pub(super) fn point(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

/// The three axes a block face can be square to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }

    pub(super) fn unit(self) -> Vector3<f64> {
        match self {
            Self::X => Vector3::x(),
            Self::Y => Vector3::y(),
            Self::Z => Vector3::z(),
        }
    }
}

/// A block of equal bricks and the surface it shows.
pub(super) struct Block {
    pub(super) solid: Solid,
    /// Edge lengths along x, y and z, in metres.
    pub(super) size: Vector3<f64>,
    divisions: [usize; 3],
    faces: Vec<[usize; 4]>,
    surface: Vec<[u32; 3]>,
    edges: Vec<[usize; 2]>,
}

impl Block {
    /// A block `size.x` long with a `size.y` × `size.z` cross-section centred
    /// on the x axis, cut into `divisions` bricks, with fibres along `fibre`.
    pub(super) fn new(
        size: Vector3<f64>,
        divisions: [usize; 3],
        material: Material,
        fibre: Vector3<f64>,
    ) -> Result<Self, LabError> {
        let origin = Vector3::new(0.0, -0.5 * size.y, -0.5 * size.z);
        let solid = Solid::block(origin, size, divisions, material, fibre).map_err(model_error)?;
        let bricks: Vec<[usize; 8]> = solid.elements().iter().map(|e| e.nodes).collect();
        let faces = outer_faces(&bricks);
        let surface = triangles(&faces)
            .into_iter()
            .map(|triangle| triangle.map(|node| node as u32))
            .collect();
        let edges = edges(&faces);
        Ok(Self {
            solid,
            size,
            divisions,
            faces,
            surface,
            edges,
        })
    }

    pub(super) fn node_count(&self) -> usize {
        self.solid.node_count()
    }

    /// Index of the node `i` bricks along x, `j` along y and `k` along z.
    pub(super) fn node(&self, i: usize, j: usize, k: usize) -> usize {
        let [nx, ny, _] = self.divisions;
        i + (nx + 1) * (j + (ny + 1) * k)
    }

    /// The nodes on the layer `layer` bricks along `axis`.
    pub(super) fn layer(&self, axis: Axis, layer: usize) -> Vec<usize> {
        let [nx, ny, nz] = self.divisions;
        let mut nodes = Vec::new();
        for k in 0..=nz {
            for j in 0..=ny {
                for i in 0..=nx {
                    if [i, j, k][axis.index()] == layer {
                        nodes.push(self.node(i, j, k));
                    }
                }
            }
        }
        nodes
    }

    /// The nodes of the end face at x = 0 (`far` false) or at the far end.
    pub(super) fn end(&self, far: bool) -> Vec<usize> {
        self.layer(Axis::X, if far { self.divisions[0] } else { 0 })
    }

    /// Supports that keep the block's axis on the x axis without stopping it
    /// from thickening: the middle layer of nodes across y cannot move along
    /// y, and the middle layer across z cannot move along z. The block must
    /// have an even number of bricks across both.
    pub(super) fn centred(&self) -> Vec<Held> {
        let mut held = vec![[false; 3]; self.node_count()];
        for (axis, slot) in [(Axis::Y, 1), (Axis::Z, 2)] {
            for node in self.layer(axis, self.divisions[axis.index()] / 2) {
                if let Some(flags) = held.get_mut(node) {
                    flags[slot] = true;
                }
            }
        }
        held
    }

    /// The reference shape moved so that every length along x is multiplied
    /// by `along` and every length across it by `across`.
    pub(super) fn scaled(&self, along: f64, across: f64) -> Vec<Vector3<f64>> {
        self.solid
            .reference()
            .iter()
            .map(|p| Vector3::new(along * p.x, across * p.y, across * p.z))
            .collect()
    }

    /// A total force spread over the far end face in proportion to each
    /// node's share of the area.
    pub(super) fn end_load(&self, total: Vector3<f64>) -> Vec<Vector3<f64>> {
        let [nx, ny, nz] = self.divisions;
        let mut loads = vec![Vector3::zeros(); self.node_count()];
        let share = total / (4 * ny * nz) as f64;
        for k in 0..nz {
            for j in 0..ny {
                for (dj, dk) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    if let Some(load) = loads.get_mut(self.node(nx, j + dj, k + dk)) {
                        *load += share;
                    }
                }
            }
        }
        loads
    }

    /// Mean position of the nodes in `nodes`.
    pub(super) fn mean(x: &[Vector3<f64>], nodes: &[usize]) -> Vector3<f64> {
        let sum: Vector3<f64> = nodes.iter().filter_map(|&node| x.get(node)).sum();
        sum / nodes.len().max(1) as f64
    }

    /// The largest distance between two nodes of `nodes` along `axis`.
    pub(super) fn span(x: &[Vector3<f64>], nodes: &[usize], axis: Axis) -> f64 {
        let values = || {
            nodes
                .iter()
                .filter_map(|&node| x.get(node))
                .map(|p| p[axis.index()])
        };
        values().fold(f64::NEG_INFINITY, f64::max) - values().fold(f64::INFINITY, f64::min)
    }

    /// The block's surface in the shape `x`, as one mesh.
    pub(super) fn mesh(&self, x: &[Vector3<f64>], role: Role) -> Item {
        Item::Mesh {
            vertices: x.iter().map(point).collect(),
            triangles: self.surface.clone(),
            role,
        }
    }

    /// Outward directions at every node of the surface, for lifting lines
    /// clear of the faces they are drawn on.
    fn outward(&self, x: &[Vector3<f64>]) -> Vec<Vector3<f64>> {
        let mut normals = vec![Vector3::zeros(); x.len()];
        for face in &self.faces {
            let corners: Vec<Vector3<f64>> = face
                .iter()
                .filter_map(|&node| x.get(node).copied())
                .collect();
            if let [a, b, c, d] = corners.as_slice() {
                let normal = (c - a).cross(&(d - b));
                for &node in face {
                    if let Some(slot) = normals.get_mut(node) {
                        *slot += normal;
                    }
                }
            }
        }
        normals
            .into_iter()
            .map(|n| n.try_normalize(1e-30).unwrap_or_else(Vector3::zeros))
            .collect()
    }

    /// Distance by which lines are lifted off the surface, in metres.
    fn lift(&self) -> f64 {
        0.004 * self.size.max()
    }

    /// The edges of the bricks that show on the surface, in the shape `x`.
    pub(super) fn brick_lines(&self, x: &[Vector3<f64>], role: Role) -> Vec<Item> {
        let outward = self.outward(x);
        let lift = self.lift();
        let raised = |node: usize| -> Option<[f64; 3]> {
            Some(point(&(x.get(node)? + outward.get(node)? * lift)))
        };
        self.edges
            .iter()
            .filter_map(|&[a, b]| {
                Some(Item::Line {
                    points: vec![raised(a)?, raised(b)?],
                    role,
                })
            })
            .collect()
    }

    /// Lines that follow the fibres across every face they lie in, two per
    /// brick, in the shape `x`. `along` is the axis the fibres had in the
    /// reference shape.
    pub(super) fn fibre_lines(&self, x: &[Vector3<f64>], along: Axis, role: Role) -> Vec<Item> {
        let reference = self.solid.reference();
        let lift = 1.5 * self.lift();
        let mut lines = Vec::new();
        for face in &self.faces {
            let corners: Vec<(Vector3<f64>, Vector3<f64>)> = face
                .iter()
                .filter_map(|&node| Some((*reference.get(node)?, *x.get(node)?)))
                .collect();
            let [a, b, c, d] = corners.as_slice() else {
                continue;
            };
            let normal = (c.1 - a.1).cross(&(d.1 - b.1));
            let Some(normal) = normal.try_normalize(1e-30) else {
                continue;
            };
            // The face's sides run a→b and b→c. Fibres cross the face along
            // whichever pair of sides they are parallel to; a face square to
            // the fibres shows none.
            let unit = along.unit();
            let parallel = |from: &Vector3<f64>, to: &Vector3<f64>| {
                (to - from).cross(&unit).norm() < 1e-9 * (to - from).norm()
            };
            let (start, finish) = if parallel(&a.0, &b.0) {
                ((a.1, d.1), (b.1, c.1))
            } else if parallel(&b.0, &c.0) {
                ((a.1, b.1), (d.1, c.1))
            } else {
                continue;
            };
            for fraction in [0.25, 0.75] {
                let from = start.0 + (start.1 - start.0) * fraction + normal * lift;
                let to = finish.0 + (finish.1 - finish.0) * fraction + normal * lift;
                lines.push(Item::Line {
                    points: vec![point(&from), point(&to)],
                    role,
                });
            }
        }
        lines
    }

    /// The twelve edges of the block in its reference shape, moved by `map`.
    pub(super) fn outline(
        &self,
        map: impl Fn(&Vector3<f64>) -> Vector3<f64>,
        role: Role,
    ) -> Vec<Item> {
        let [nx, ny, nz] = self.divisions;
        let reference = self.solid.reference();
        let corner = |i: usize, j: usize, k: usize| -> Option<[f64; 3]> {
            reference
                .get(self.node(i * nx, j * ny, k * nz))
                .map(|p| point(&map(p)))
        };
        let mut items = Vec::new();
        let mut edge = |from: Option<[f64; 3]>, to: Option<[f64; 3]>| {
            if let (Some(from), Some(to)) = (from, to) {
                items.push(Item::Line {
                    points: vec![from, to],
                    role,
                });
            }
        };
        for a in 0..2 {
            for b in 0..2 {
                edge(corner(0, a, b), corner(1, a, b));
                edge(corner(a, 0, b), corner(a, 1, b));
                edge(corner(a, b, 0), corner(a, b, 1));
            }
        }
        items
    }
}

/// A flat plate square to the x axis, `thickness` thick, with its tissue
/// side at `x`. `side` is +1 for a plate lying beyond the tissue, −1 for one
/// before it.
pub(super) fn plate(x: f64, side: f64, thickness: f64, half: [f64; 2], role: Role) -> Item {
    Item::Box {
        center: [x + 0.5 * side * thickness, 0.0, 0.0],
        half_extents: [0.5 * thickness, half[0], half[1]],
        axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        role,
    }
}
