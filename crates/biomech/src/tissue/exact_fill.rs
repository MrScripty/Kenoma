//! Exact filled fractions and first moments of a lattice's cubes, by
//! clipping the closed surface against the cubes (lane V1, XR1's proposal
//! K3). [`super::lattice::Lattice::from_surface`] takes its fills, and
//! [`super::lattice::Lattice::material_shares`] its eighths', from here with
//! [`super::lattice::CubeFill::Exact`] (lane F1; not yet the arm's default).
//!
//! **The method.** For a closed, outward-oriented surface `S` and a column
//! of cubes along x over the square `Q` of the y–z plane, let `P(X)` be the
//! volume inside `S`, over `Q`, with `x < X`. The field `F = (x − X, 0, 0)`
//! has divergence one, vanishes on the plane `x = X` and is tangent to the
//! column's four side walls, so by the divergence theorem `P(X)` is the flux
//! of `F` through the part of `S` over `Q` with `x < X`:
//!
//! `P(X) = Σ_T ∫_{T ∩ Q ∩ {x < X}} (x − X) n_x dA`,
//!
//! summed over the surface's triangles `T` with outward unit normal `n`. The
//! volume of cube `i` is `P(x_{i+1}) − P(x_i)`. Each triangle is clipped
//! against the column's walls and the plane (Sutherland–Hodgman against axis
//! planes, convex polygons only), and `n_x dA` over each piece is its signed
//! area projected on the y–z plane. The integrand is linear (quadratic for
//! the moments: `F = (½(x² − X²), 0, 0)` gives `∫ x dV`, `F = ((x − X) y, 0,
//! 0)` gives `∫ y dV`), and is integrated exactly over each piece's fan of
//! triangles by the edge-midpoint rule, exact to degree two. The result is
//! exact up to rounding for the triangulated surface: no sampling.
//!
//! This is the divergence-theorem form of cut-cell geometry (as in Rheon's
//! `cut_cell/clipping.rs`, and in the moment-fitted quadrature of
//! `muller-kummer-oberlack-2013`), reduced to clipping triangles against
//! axis planes. The sum over every cube equals the surface's enclosed
//! volume by the same theorem; the test below checks it against
//! [`TriangleMesh::signed_volume`], which is computed differently.

use nalgebra::Vector3;

use crate::geometry::mesh::TriangleMesh;

/// One cube's exact share of the inside of a surface.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CubeMoments {
    /// The volume inside, in cubic metres.
    pub volume: f64,
    /// `∫ (p − corner) dV` over the inside, in m⁴: with `volume`, the
    /// centroid of the cube's tissue relative to its lowest corner.
    pub first: Vector3<f64>,
}

impl CubeMoments {
    /// The filled fraction, `volume / h³`, unclamped (rounding may leave it
    /// a few parts in 10¹⁵ outside `[0, 1]`).
    pub fn fill(&self, spacing: f64) -> f64 {
        self.volume / spacing.powi(3)
    }

    /// The centroid of the tissue in the cube, relative to its lowest
    /// corner, over the spacing (so in `[0, 1]³`); `None` for an empty
    /// cube.
    pub fn centroid(&self, spacing: f64) -> Option<Vector3<f64>> {
        (self.volume > 0.0).then(|| self.first / (self.volume * spacing))
    }
}

/// Keeps the part of the convex polygon `points` with coordinate `axis` at
/// most (`below`) or at least `value`, the cut points placed on the plane
/// exactly.
fn clip(points: &[Vector3<f64>], axis: usize, value: f64, below: bool) -> Vec<Vector3<f64>> {
    let inside = |p: &Vector3<f64>| {
        if below {
            p[axis] <= value
        } else {
            p[axis] >= value
        }
    };
    let mut kept = Vec::with_capacity(points.len() + 2);
    for (index, current) in points.iter().enumerate() {
        let next = &points[(index + 1) % points.len()];
        let (a, b) = (inside(current), inside(next));
        if a {
            kept.push(*current);
        }
        if a != b {
            let t = (value - current[axis]) / (next[axis] - current[axis]);
            let mut cut = current + (next - current) * t;
            cut[axis] = value;
            kept.push(cut);
        }
    }
    if kept.len() < 3 {
        kept.clear();
    }
    kept
}

/// The prefix integrals of a polygon over the part with `x < plane`, the
/// coordinates relative to `base` (the column's lowest corner, its x at
/// the grid's origin): `[∫(x − X) n_x, ∫½(x² − X²) n_x, ∫(x − X) y n_x,
/// ∫(x − X) z n_x]` with `X = plane − base.x`.
fn prefix(points: &[Vector3<f64>], plane: f64, base: &Vector3<f64>) -> [f64; 4] {
    let piece = clip(points, 0, plane, true);
    let mut sums = [0.0; 4];
    if piece.len() < 3 {
        return sums;
    }
    let big_x = plane - base.x;
    let local: Vec<Vector3<f64>> = piece.iter().map(|p| p - base).collect();
    let first = local[0];
    for pair in local[1..].windows(2) {
        let (b, c) = (pair[0], pair[1]);
        // The signed area of the fan triangle projected on the y–z plane:
        // n_x dA over it.
        let area_x = 0.5 * ((b.y - first.y) * (c.z - first.z) - (b.z - first.z) * (c.y - first.y));
        // Edge midpoints: the rule exact to degree two on a triangle.
        for m in [(first + b) * 0.5, (b + c) * 0.5, (c + first) * 0.5] {
            let w = area_x / 3.0;
            sums[0] += w * (m.x - big_x);
            sums[1] += w * 0.5 * (m.x * m.x - big_x * big_x);
            sums[2] += w * (m.x - big_x) * m.y;
            sums[3] += w * (m.x - big_x) * m.z;
        }
    }
    sums
}

/// The whole-polygon totals beyond its far end: `[∫ n_x, ∫ y n_x, ∫ z n_x]`
/// with the coordinates relative to `base`.
fn totals(points: &[Vector3<f64>], base: &Vector3<f64>) -> [f64; 3] {
    let local: Vec<Vector3<f64>> = points.iter().map(|p| p - base).collect();
    let first = local[0];
    let mut sums = [0.0; 3];
    for pair in local[1..].windows(2) {
        let (b, c) = (pair[0], pair[1]);
        let area_x = 0.5 * ((b.y - first.y) * (c.z - first.z) - (b.z - first.z) * (c.y - first.y));
        let centroid = (first + b + c) / 3.0;
        sums[0] += area_x;
        sums[1] += area_x * centroid.y;
        sums[2] += area_x * centroid.z;
    }
    sums
}

/// Every cube's exact volume and first moment inside the closed,
/// outward-oriented surface `mesh`, over the grid of `cells` cubes of edge
/// `spacing` from `origin`, indexed `i + nx (j + ny k)` as the lattice's
/// bounding grid is. Parts of the surface outside the grid are ignored, so
/// the grid must hold the whole surface (as a lattice's grid does).
pub fn grid_moments(
    mesh: &TriangleMesh,
    origin: &Vector3<f64>,
    spacing: f64,
    cells: [usize; 3],
) -> Vec<CubeMoments> {
    let [nx, ny, nz] = cells;
    let h = spacing;
    let mut cubes = vec![CubeMoments::default(); nx * ny * nz];
    if nx == 0 || ny == 0 || nz == 0 || h.is_nan() || h <= 0.0 {
        return cubes;
    }
    // Per column, the sums over pieces wholly below a cube, added from the
    // first cube above each piece on (a difference array along x).
    let mut beyond = vec![[0.0_f64; 3]; (nx + 1) * ny * nz];
    let column = |j: usize, k: usize| ny * k + j;
    let index_of = |value: f64, axis: usize, count: usize| -> usize {
        let at = ((value - origin[axis]) / h).floor();
        if at < 0.0 {
            0
        } else {
            (at as usize).min(count - 1)
        }
    };
    for triangle in 0..mesh.triangles().len() {
        let corners = mesh.triangle(triangle);
        let (mut low, mut high) = (corners[0], corners[0]);
        for p in &corners[1..] {
            low = low.inf(p);
            high = high.sup(p);
        }
        for k in index_of(low.z, 2, nz)..=index_of(high.z, 2, nz) {
            let z0 = origin.z + k as f64 * h;
            for j in index_of(low.y, 1, ny)..=index_of(high.y, 1, ny) {
                let y0 = origin.y + j as f64 * h;
                let mut piece = clip(&corners, 1, y0, false);
                piece = clip(&piece, 1, y0 + h, true);
                piece = clip(&piece, 2, z0, false);
                piece = clip(&piece, 2, z0 + h, true);
                if piece.len() < 3 {
                    continue;
                }
                let base = Vector3::new(origin.x, y0, z0);
                let (a, b) = piece
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| {
                        (a.min(p.x), b.max(p.x))
                    });
                let first = index_of(a, 0, nx);
                // The first cube wholly above the piece.
                let past = (((b - origin.x) / h).ceil().max(0.0) as usize).min(nx);
                let mut lower = prefix(&piece, origin.x + first as f64 * h, &base);
                for i in first..past {
                    let upper = prefix(&piece, origin.x + (i + 1) as f64 * h, &base);
                    let cube = &mut cubes[i + nx * column(j, k)];
                    cube.volume += upper[0] - lower[0];
                    cube.first.x += upper[1] - lower[1];
                    cube.first.y += upper[2] - lower[2];
                    cube.first.z += upper[3] - lower[3];
                    lower = upper;
                }
                if past < nx {
                    let whole = totals(&piece, &base);
                    let slot = &mut beyond[past + (nx + 1) * column(j, k)];
                    for (sum, add) in slot.iter_mut().zip(whole) {
                        *sum += add;
                    }
                }
            }
        }
    }
    // Each cube wholly above a piece gains `P(x_{i+1}) − P(x_i)` of it:
    // `−h ∫ n_x` of volume, `−h (x_i + h/2) ∫ n_x` and `−h ∫ y n_x` (z
    // likewise) of moment, with x measured from the grid's origin.
    for k in 0..nz {
        for j in 0..ny {
            let mut running = [0.0_f64; 3];
            for i in 0..nx {
                let slot = beyond[i + (nx + 1) * column(j, k)];
                for (sum, add) in running.iter_mut().zip(slot) {
                    *sum += add;
                }
                let cube = &mut cubes[i + nx * column(j, k)];
                let middle = (i as f64 + 0.5) * h;
                cube.volume -= h * running[0];
                cube.first.x -= h * middle * running[0];
                cube.first.y -= h * running[1];
                cube.first.z -= h * running[2];
                // The moments so far are about the column's base (x from
                // the grid's origin); move x's to the cube's corner.
                cube.first.x -= i as f64 * h * cube.volume;
            }
        }
    }
    cubes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A closed, outward box from `low` to `high`, rotated by `rotation`
    /// about its centre.
    fn boxed(
        low: Vector3<f64>,
        high: Vector3<f64>,
        rotation: nalgebra::Rotation3<f64>,
    ) -> Result<TriangleMesh, Box<dyn std::error::Error>> {
        let centre = (low + high) * 0.5;
        let vertices: Vec<Vector3<f64>> = (0..8)
            .map(|c| {
                let p = Vector3::new(
                    if c & 1 == 0 { low.x } else { high.x },
                    if c & 2 == 0 { low.y } else { high.y },
                    if c & 4 == 0 { low.z } else { high.z },
                );
                centre + rotation * (p - centre)
            })
            .collect();
        let faces = [
            [0, 2, 3, 1], // -z
            [4, 5, 7, 6], // +z
            [0, 1, 5, 4], // -y
            [2, 6, 7, 3], // +y
            [0, 4, 6, 2], // -x
            [1, 3, 7, 5], // +x
        ];
        let triangles = faces
            .iter()
            .flat_map(|f| [[f[0], f[1], f[2]], [f[0], f[2], f[3]]])
            .collect();
        Ok(TriangleMesh::new(vertices, triangles)?)
    }

    #[test]
    fn an_axis_aligned_box_gives_the_products_of_its_overlaps(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mesh = boxed(
            Vector3::new(0.13, 0.27, 0.05),
            Vector3::new(0.81, 0.66, 0.93),
            nalgebra::Rotation3::identity(),
        )?;
        assert!(mesh.signed_volume() > 0.0);
        let h = 0.25;
        let cubes = grid_moments(&mesh, &Vector3::zeros(), h, [4, 4, 4]);
        let overlap = |lo: f64, hi: f64, i: usize| {
            let (a, b) = (i as f64 * h, (i + 1) as f64 * h);
            (hi.min(b) - lo.max(a)).max(0.0)
        };
        for k in 0..4 {
            for j in 0..4 {
                for i in 0..4 {
                    let (ox, oy, oz) = (
                        overlap(0.13, 0.81, i),
                        overlap(0.27, 0.66, j),
                        overlap(0.05, 0.93, k),
                    );
                    let cube = cubes[i + 4 * (j + 4 * k)];
                    assert!((cube.volume - ox * oy * oz).abs() < 1e-15, "{i} {j} {k}");
                    if ox * oy * oz > 0.0 {
                        // The centroid of a box is its centre.
                        let centre = Vector3::new(
                            0.13_f64.max(i as f64 * h) + 0.5 * ox - i as f64 * h,
                            0.27_f64.max(j as f64 * h) + 0.5 * oy - j as f64 * h,
                            0.05_f64.max(k as f64 * h) + 0.5 * oz - k as f64 * h,
                        );
                        let found = cube.first / cube.volume;
                        assert!(
                            (found - centre).amax() < 1e-13,
                            "{i} {j} {k}: {found} {centre}"
                        );
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn a_tilted_box_is_divided_without_loss() -> Result<(), Box<dyn std::error::Error>> {
        let rotation = nalgebra::Rotation3::from_euler_angles(0.3, -0.7, 1.1);
        let mesh = boxed(
            Vector3::new(0.3, 0.32, 0.31),
            Vector3::new(0.71, 0.66, 0.69),
            rotation,
        )?;
        let bounds = mesh.bounds().ok_or("no bounds")?;
        let h = 0.037;
        let size = bounds.size();
        let cells = [
            (size.x / h).ceil() as usize,
            (size.y / h).ceil() as usize,
            (size.z / h).ceil() as usize,
        ];
        let cubes = grid_moments(&mesh, &bounds.min, h, cells);
        let total: f64 = cubes.iter().map(|c| c.volume).sum();
        let expected = 0.41 * 0.34 * 0.38;
        assert!((total - expected).abs() < 1e-14, "{total} {expected}");
        assert!((total - mesh.signed_volume()).abs() < 1e-14);
        // Every fill in [0, 1] up to rounding, and the centroid of the
        // whole is the box's centre.
        let mut moment = Vector3::zeros();
        for k in 0..cells[2] {
            for j in 0..cells[1] {
                for i in 0..cells[0] {
                    let cube = cubes[i + cells[0] * (j + cells[1] * k)];
                    let fill = cube.fill(h);
                    assert!((-1e-12..=1.0 + 1e-12).contains(&fill), "{fill}");
                    let corner = bounds.min + Vector3::new(i as f64, j as f64, k as f64) * h;
                    moment += cube.first + corner * cube.volume;
                }
            }
        }
        let centre = Vector3::new(0.505, 0.49, 0.5);
        assert!((moment / total - centre).amax() < 1e-12);
        Ok(())
    }
}
