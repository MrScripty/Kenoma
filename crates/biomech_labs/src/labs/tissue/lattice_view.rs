//! How a body on a lattice of bricks is drawn: the outer faces of its bricks
//! as a surface, their edges as lines, and the smooth surface the lattice
//! carries along.

use std::collections::BTreeMap;

use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::lattice::{Cell, EmbeddedSurface, Lattice};
use biomech::tissue::outer_faces::{edges, outer_faces, triangles};
use nalgebra::Vector3;

use super::block::point;
use crate::view::{Item, Role};

/// The outer faces of a chosen set of a lattice's bricks.
pub(super) struct Hull {
    /// Lattice nodes that the faces use, in the order the mesh lists them.
    nodes: Vec<usize>,
    /// Triangles over `nodes`.
    triangles: Vec<[u32; 3]>,
    /// Edges of the faces, as pairs of lattice nodes.
    edges: Vec<[usize; 2]>,
    /// The edges with those that continue one another in a straight line of
    /// the reference lattice joined into one, as pairs of lattice nodes.
    runs: Vec<[usize; 2]>,
}

impl Hull {
    /// The outer faces of the bricks of `lattice` for which `keep` holds.
    pub(super) fn new(lattice: &Lattice, keep: impl Fn(usize, &Cell) -> bool) -> Self {
        let bricks: Vec<[usize; 8]> = lattice
            .cells()
            .iter()
            .enumerate()
            .filter(|(index, cell)| keep(*index, cell))
            .map(|(_, cell)| cell.nodes)
            .collect();
        let faces = outer_faces(&bricks);
        let mut slot_of: BTreeMap<usize, u32> = BTreeMap::new();
        let mut nodes = Vec::new();
        let mut slot = |node: usize| -> u32 {
            *slot_of.entry(node).or_insert_with(|| {
                nodes.push(node);
                (nodes.len() - 1) as u32
            })
        };
        let surface = triangles(&faces)
            .into_iter()
            .map(|triangle| triangle.map(&mut slot))
            .collect();
        let edges = edges(&faces);
        let runs = straight_runs(lattice, &edges);
        Self {
            nodes,
            triangles: surface,
            edges,
            runs,
        }
    }

    /// The faces as one surface, with the lattice's nodes at `x`.
    pub(super) fn mesh(&self, x: &[Vector3<f64>], role: Role) -> Item {
        Item::Mesh {
            vertices: self
                .nodes
                .iter()
                .filter_map(|&node| x.get(node))
                .map(point)
                .collect(),
            triangles: self.triangles.clone(),
            role,
        }
    }

    /// The edges of the faces in the reference shape moved by `map`, with
    /// edges in one straight line drawn as one.
    pub(super) fn reference_lines(
        &self,
        lattice: &Lattice,
        map: impl Fn(&Vector3<f64>) -> Vector3<f64>,
        role: Role,
    ) -> Vec<Item> {
        let nodes = lattice.nodes();
        self.runs
            .iter()
            .filter_map(|&[a, b]| {
                Some(Item::Line {
                    points: vec![point(&map(nodes.get(a)?)), point(&map(nodes.get(b)?))],
                    role,
                })
            })
            .collect()
    }

    /// The edges of the faces with the lattice's nodes at `x`, each node
    /// drawn where `map` puts it.
    pub(super) fn lines(
        &self,
        x: &[Vector3<f64>],
        map: impl Fn(&Vector3<f64>) -> Vector3<f64>,
        role: Role,
    ) -> Vec<Item> {
        self.edges
            .iter()
            .filter_map(|&[a, b]| {
                Some(Item::Line {
                    points: vec![point(&map(x.get(a)?)), point(&map(x.get(b)?))],
                    role,
                })
            })
            .collect()
    }
}

/// A line of the lattice: the axis it runs along and its two other grid
/// coordinates.
type LatticeLine = (usize, i64, i64);
/// An edge on a lattice line: the grid coordinate along the line at which it
/// starts, and its two nodes in that order.
type EdgeOnLine = (i64, usize, usize);

/// Joins edges that follow one another along one line of the lattice.
fn straight_runs(lattice: &Lattice, edges: &[[usize; 2]]) -> Vec<[usize; 2]> {
    let (origin, h) = (lattice.origin(), lattice.spacing());
    let nodes = lattice.nodes();
    let grid = |node: usize| -> Option<[i64; 3]> {
        let p = nodes.get(node)? - origin;
        Some([p.x, p.y, p.z].map(|c| (c / h).round() as i64))
    };
    // Edges sorted into the lattice lines they lie on.
    let mut lines: BTreeMap<LatticeLine, Vec<EdgeOnLine>> = BTreeMap::new();
    for &[a, b] in edges {
        let (Some(ga), Some(gb)) = (grid(a), grid(b)) else {
            continue;
        };
        let Some(axis) = (0..3).find(|&axis| ga.get(axis) != gb.get(axis)) else {
            continue;
        };
        let along = |g: [i64; 3]| g.get(axis).copied().unwrap_or(0);
        let across = |g: [i64; 3], turn: usize| g.get((axis + turn) % 3).copied().unwrap_or(0);
        let (first, second) = if along(ga) <= along(gb) {
            (a, b)
        } else {
            (b, a)
        };
        lines
            .entry((axis, across(ga, 1), across(ga, 2)))
            .or_default()
            .push((along(ga).min(along(gb)), first, second));
    }
    let mut runs = Vec::new();
    for mut line in lines.into_values() {
        line.sort_unstable();
        // Where the run so far ends along the line, and its two end nodes.
        let mut current: Option<EdgeOnLine> = None;
        for (start, first, second) in line {
            current = match current {
                // The run so far ends where this edge begins.
                Some((end, from, _)) if end == start => Some((start + 1, from, second)),
                Some((_, from, to)) => {
                    runs.push([from, to]);
                    Some((start + 1, first, second))
                }
                None => Some((start + 1, first, second)),
            };
        }
        if let Some((_, from, to)) = current {
            runs.push([from, to]);
        }
    }
    runs
}

/// The smooth surface a lattice carries, with the lattice's nodes at `x`,
/// each point drawn where `map` puts it.
pub(super) fn carried_surface(
    lattice: &Lattice,
    surface: &EmbeddedSurface,
    mesh: &TriangleMesh,
    x: &[Vector3<f64>],
    map: impl Fn(&Vector3<f64>) -> Vector3<f64>,
    role: Role,
) -> Item {
    Item::Mesh {
        vertices: surface
            .points
            .iter()
            .map(|embedded| point(&map(&lattice.position(embedded, x))))
            .collect(),
        triangles: mesh.triangles().to_vec(),
        role,
    }
}
