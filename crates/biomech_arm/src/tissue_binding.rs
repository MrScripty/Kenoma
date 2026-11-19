//! Binding an attachment by the area of its footprint in each cube (tissue
//! round 13, `docs/plans/accurate-arm-baseline/reports/tissue-round13-anchorage.md`,
//! section 4).
//!
//! The default rule binds the eight corners of every cube that holds a
//! vertex of the footprint, so the count of bound nodes follows the
//! triangles' density as much as the footprint's area (round P18): on the
//! same footprint and lattice, cutting the atlas's triangles in four binds
//! up to 32 % more nodes, and the same brachialis origin binds 141 nodes on
//! the atlas's surface and 208 on the volume's. This rule binds instead the
//! corners of every cube that holds at least `share` of a cube face of the
//! footprint's area, the area found by sampling every triangle that meets
//! the footprint (a sample belongs to the footprint when the triangle's
//! corner it is nearest in barycentric terms does, the split by which the
//! vertex areas are counted). It does not depend on how finely the
//! footprint is triangulated.

use std::collections::BTreeMap;

use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::lattice::{EmbeddedSurface, Lattice};

/// The nodes bound by the default rule, binding by vertex: the eight
/// corners of every cube that holds a vertex of the footprint, in ascending
/// order. `vertices` are indices into `surface`, the footprint's mesh
/// embedded in `lattice`; an index the surface does not have binds nothing.
pub fn nodes_of_vertices(
    lattice: &Lattice,
    surface: &EmbeddedSurface,
    vertices: &[u32],
) -> Vec<usize> {
    let mut chosen = vec![false; lattice.nodes().len()];
    for &vertex in vertices {
        let Some(point) = surface.points.get(vertex as usize) else {
            continue;
        };
        let Some(cell) = lattice.cells().get(point.cell) else {
            continue;
        };
        for &node in &cell.nodes {
            if let Some(slot) = chosen.get_mut(node) {
                *slot = true;
            }
        }
    }
    (0..chosen.len())
        .filter(|&node| chosen.get(node).copied().unwrap_or(false))
        .collect()
}

/// The share of a cube face of footprint area at which a cube's corners
/// are bound when binding by area (`TISSUE_BIND=area`; not the default,
/// `crate::tissue_arm::BodySettings::bind_by_area`). Chosen in tissue
/// round 13 (section 4): "any area" over-binds slivers (brachialis's origin
/// 221 / 232 nodes on the two surfaces), a quarter of a face under-binds
/// small insertions (12 nodes for 1.4 cm²); a tenth makes the atlas's and
/// the volume's surfaces bind the same footprints within 0–12 %.
pub const DEFAULT_SHARE: f64 = 0.1;

/// Samples along each edge of a triangle: `SAMPLES²` per triangle.
const SAMPLES: usize = 24;

/// The footprint's area in each cube, in square metres, keyed by cube.
/// `footprint` holds vertex indices of `mesh`, sorted or not.
pub fn area_by_cube(
    lattice: &Lattice,
    mesh: &TriangleMesh,
    footprint: &[u32],
) -> BTreeMap<usize, f64> {
    let mut chosen = vec![false; mesh.vertices().len()];
    for &vertex in footprint {
        if let Some(slot) = chosen.get_mut(vertex as usize) {
            *slot = true;
        }
    }
    let inside = |vertex: u32| chosen.get(vertex as usize).copied().unwrap_or(false);
    let mut by_cube = BTreeMap::new();
    let n = SAMPLES;
    let step = 1.0 / n as f64;
    for (index, corners) in mesh.triangles().iter().enumerate() {
        if !corners.iter().any(|&c| inside(c)) {
            continue;
        }
        let [a, b, c] = mesh.triangle(index);
        let share = (b - a).cross(&(c - a)).norm() / 2.0 / (n * n) as f64;
        // The centres of the n² sub-triangles of a regular split.
        for i in 0..n {
            for j in 0..n - i {
                for (offset, wanted) in [(1.0 / 3.0, true), (2.0 / 3.0, i + j + 1 < n)] {
                    if !wanted {
                        continue;
                    }
                    let u = (i as f64 + offset) * step;
                    let v = (j as f64 + offset) * step;
                    let weights = [1.0 - u - v, u, v];
                    let nearest = if weights[0] >= weights[1] && weights[0] >= weights[2] {
                        corners[0]
                    } else if weights[1] >= weights[2] {
                        corners[1]
                    } else {
                        corners[2]
                    };
                    if !inside(nearest) {
                        continue;
                    }
                    let point = a * weights[0] + b * u + c * v;
                    if let Some(embedded) = lattice.embed(&point) {
                        *by_cube.entry(embedded.cell).or_insert(0.0) += share;
                    }
                }
            }
        }
    }
    by_cube
}

/// The nodes bound by area: the corners of every cube holding at least
/// `share` of a cube face of the footprint's area, or, when none does, of
/// the cube holding the most. Sorted, without repeats.
pub fn nodes_by_area(
    lattice: &Lattice,
    mesh: &TriangleMesh,
    footprint: &[u32],
    share: f64,
) -> Vec<usize> {
    let by_cube = area_by_cube(lattice, mesh, footprint);
    let least = share * lattice.spacing().powi(2);
    let mut cubes: Vec<usize> = by_cube
        .iter()
        .filter(|(_, area)| **area >= least)
        .map(|(cube, _)| *cube)
        .collect();
    if cubes.is_empty() {
        cubes.extend(
            by_cube
                .iter()
                .max_by(|p, q| p.1.total_cmp(q.1))
                .map(|(cube, _)| *cube),
        );
    }
    let mut nodes: Vec<usize> = cubes
        .iter()
        .filter_map(|&cube| lattice.cells().get(cube))
        .flat_map(|cell| cell.nodes)
        .collect();
    nodes.sort_unstable();
    nodes.dedup();
    nodes
}
