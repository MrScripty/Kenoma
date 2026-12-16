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
use biomech::tissue::lattice::{EmbeddedPoint, EmbeddedSurface, Lattice};
use nalgebra::Vector3;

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

/// Of `nodes` (chosen by either rule), those whose reference position lies
/// within `reach` metres of the footprint's surface: of the triangles of
/// `mesh` whose three corners are all in `footprint` (vertex indices of
/// `mesh`), and of its vertices. A tendon is held to the bone at its
/// enthesis, the footprint itself, not through the whole cube that holds a
/// piece of it (tissue round 17,
/// `docs/plans/accurate-arm-baseline/reports/tissue-round17.md`, section
/// 1). When no node is that close, the nearest one is kept, so that the
/// end stays bound. Sorted, without repeats.
pub fn nodes_near_footprint(
    lattice: &Lattice,
    mesh: &TriangleMesh,
    footprint: &[u32],
    nodes: &[usize],
    reach: f64,
) -> Vec<usize> {
    use biomech::geometry::distance::closest_point_on_triangle;
    let mut inside = vec![false; mesh.vertices().len()];
    for &vertex in footprint {
        if let Some(slot) = inside.get_mut(vertex as usize) {
            *slot = true;
        }
    }
    let triangles: Vec<usize> = (0..mesh.triangles().len())
        .filter(|&t| {
            mesh.triangles()[t]
                .iter()
                .all(|&c| inside.get(c as usize).copied().unwrap_or(false))
        })
        .collect();
    let points: Vec<_> = footprint
        .iter()
        .filter_map(|&v| mesh.vertices().get(v as usize).copied())
        .collect();
    let distance = |node: usize| {
        let Some(x) = lattice.nodes().get(node) else {
            return f64::INFINITY;
        };
        let to_vertices = points
            .iter()
            .map(|p| (p - x).norm())
            .fold(f64::INFINITY, f64::min);
        triangles
            .iter()
            .map(|&t| {
                let [a, b, c] = mesh.triangle(t);
                (closest_point_on_triangle(x, &a, &b, &c).point - x).norm()
            })
            .fold(to_vertices, f64::min)
    };
    let mut kept: Vec<usize> = nodes
        .iter()
        .copied()
        .filter(|&node| distance(node) <= reach)
        .collect();
    if kept.is_empty() {
        kept.extend(
            nodes
                .iter()
                .copied()
                .min_by(|&a, &b| distance(a).total_cmp(&distance(b))),
        );
    }
    kept.sort_unstable();
    kept.dedup();
    kept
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
    let mut by_cube = BTreeMap::new();
    for_each_sample(mesh, footprint, SAMPLES, |point, share| {
        if let Some(embedded) = lattice.embed(&point) {
            *by_cube.entry(embedded.cell).or_insert(0.0) += share;
        }
    });
    by_cube
}

/// Points spread over the footprint (tissue round T30, the anchors of
/// [`biomech::tissue::anchor`]): the centres of the `per_edge²` sub-triangles
/// of a regular split of every triangle that meets the footprint, each kept
/// when the triangle's corner it is nearest in barycentric terms is in the
/// footprint (the split by which vertex areas are counted, as
/// [`area_by_cube`]), with the area it stands for and its place in
/// `lattice`. Points the lattice does not hold are left out. Their areas
/// sum to the footprint's vertex area.
pub fn footprint_samples(
    lattice: &Lattice,
    mesh: &TriangleMesh,
    footprint: &[u32],
    per_edge: usize,
) -> Vec<(EmbeddedPoint, Vector3<f64>, f64)> {
    let mut samples = Vec::new();
    for_each_sample(mesh, footprint, per_edge.max(1), |point, share| {
        if let Some(embedded) = lattice.embed(&point) {
            samples.push((embedded, point, share));
        }
    });
    samples
}

/// Calls `visit` with every sample of the footprint and the area it stands
/// for: see [`footprint_samples`].
fn for_each_sample(
    mesh: &TriangleMesh,
    footprint: &[u32],
    n: usize,
    mut visit: impl FnMut(Vector3<f64>, f64),
) {
    let mut chosen = vec![false; mesh.vertices().len()];
    for &vertex in footprint {
        if let Some(slot) = chosen.get_mut(vertex as usize) {
            *slot = true;
        }
    }
    let inside = |vertex: u32| chosen.get(vertex as usize).copied().unwrap_or(false);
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
                    visit(a * weights[0] + b * u + c * v, share);
                }
            }
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use biomech::tissue::lattice::LatticeSettings;
    use nalgebra::Vector3;

    /// A closed box `size` metres on a side, its lowest corner at the
    /// origin, its faces wound outward.
    fn box_mesh(size: f64) -> Option<TriangleMesh> {
        let v = |x: f64, y: f64, z: f64| Vector3::new(x * size, y * size, z * size);
        let vertices = vec![
            v(0.0, 0.0, 0.0),
            v(1.0, 0.0, 0.0),
            v(1.0, 1.0, 0.0),
            v(0.0, 1.0, 0.0),
            v(0.0, 0.0, 1.0),
            v(1.0, 0.0, 1.0),
            v(1.0, 1.0, 1.0),
            v(0.0, 1.0, 1.0),
        ];
        let triangles = vec![
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ];
        TriangleMesh::new(vertices, triangles).ok()
    }

    #[test]
    fn an_enthesis_binds_only_the_corners_next_to_its_footprint(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let (spacing, size) = (0.008, 0.02);
        let mesh = box_mesh(size).ok_or("not a closed box")?;
        let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
        let surface = lattice.embed_surface(&mesh)?;
        // The footprint: the bottom face (its four corners and two
        // triangles), the plane z = 0 over the box's square.
        let footprint = [0, 1, 2, 3];
        let whole = nodes_of_vertices(&lattice, &surface, &footprint);
        let reach = 0.5 * spacing;
        let kept = nodes_near_footprint(&lattice, &mesh, &footprint, &whole, reach);
        assert!(!kept.is_empty() && kept.len() < whole.len());
        let outside = |c: f64| (-c).max(c - size).max(0.0);
        for &node in &whole {
            let x = lattice.nodes()[node];
            let distance = (outside(x.x).powi(2) + outside(x.y).powi(2) + x.z.powi(2)).sqrt();
            // A node exactly at the reach may fall either way by rounding.
            if (distance - reach).abs() < 1e-9 {
                continue;
            }
            assert_eq!(
                kept.contains(&node),
                distance < reach,
                "node at {x:?}, {distance} m from the footprint"
            );
        }
        Ok(())
    }
}
