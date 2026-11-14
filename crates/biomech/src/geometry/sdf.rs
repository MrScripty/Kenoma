//! A signed distance to a surface, sampled on a regular grid.
//!
//! The value at a point is its distance from the surface, negative inside
//! the body and positive outside. The size comes from the exact closest
//! point on the triangles ([`super::bvh`]) and the sign from the generalized
//! winding number ([`super::winding`]), so neither depends on the mesh being
//! watertight or on the normals of individual triangles.
//!
//! # Accuracy
//!
//! At a grid node the stored value is the distance to the triangle mesh to
//! rounding error. Between nodes the value is interpolated linearly along
//! each axis, with spacing `h`:
//!
//! - Always, the interpolated value is within `(√3/2) h ≈ 0.87 h` of the true
//!   distance, because distance changes by at most the length travelled.
//!   Errors of that order occur only next to creases: sharp edges and corners
//!   of the surface, and places inside the body that are equally far from
//!   two sides. At the corner of a cube the error reaches `3h/8`.
//! - Where the distance is smooth the error is at most about
//!   `h² (|k₁| + |k₂|) / 8`, with `k₁`, `k₂` the principal curvatures of the
//!   level surface through the point. Next to a flat face that is zero; at
//!   distance `ρ` from the centre of a sphere it is `h² / (4ρ)`.
//! - The direction of the gradient is first-order accurate: off by up to
//!   about `h` times the larger curvature, in radians (`h/ρ` for the sphere).
//!
//! These figures are checked against a sphere and a cube in
//! `tests/geometry.rs`.
//!
//! With a narrow band of width `b`, values further from the surface than `b`
//! are stored as plus or minus `b`. Interpolated values are then accurate
//! only where all eight surrounding nodes are within the band, which holds
//! for every point closer to the surface than `b − √3 h`. Further out, and
//! provided `b > √3 h`, the value still has the right sign and is at least
//! `b − √3 h` in size.
//!
//! # What the mesh must be
//!
//! The mesh must be outward-oriented: a positive
//! [`TriangleMesh::signed_volume`] says so for a closed mesh. An inside-out
//! mesh gives a grid that is positive everywhere.
//!
//! On an open mesh the sign flips across the surface that the winding number
//! draws over each hole (for a flat rim, exactly the flat patch that closes
//! it), while the size stays the distance to the triangles that exist. The
//! value therefore jumps from `-d` to `+d` across that patch, and
//! interpolated values in the cells it passes through mean nothing. Away
//! from holes an open mesh behaves like a closed one.
//!
//! # Cost
//!
//! Each node needs one closest-point search, and nodes far from a finely
//! triangulated surface are the expensive ones. A narrow band removes that
//! cost. The sign needs a winding number only at nodes within a spacing of
//! the surface when the mesh is closed and consistently oriented (repeated
//! vertices along seams do not count against it); otherwise every node needs
//! one. With the `parallel` feature the slabs of the grid are filled on
//! several threads; the result is the same to the last bit, because no node
//! depends on a node of another row.
//!
//! As a guide, a bone 35 cm long with 136,000 triangles, sampled every
//! 1.5 mm (a million nodes), took about 5 s on one core in an optimised
//! build, and under 1 s with a band of 6 mm. The measurement is
//! `measure_sdf_build_for_a_bone_of_100k_triangles` in `tests/geometry.rs`.

use nalgebra::Vector3;

use super::bvh::{Bvh, BvhError};
use super::mesh::{Aabb, TriangleMesh};
use super::winding::WindingTree;

/// Most nodes a grid may have: one gibibyte of values.
pub const MAX_NODES: usize = 1 << 27;

/// When a node is further from the surface than this many times the step to
/// the next node along its row, that node is on the same side of the
/// surface. One step would do in exact arithmetic; the excess covers
/// rounding.
const SAME_SIDE_STEPS: f64 = 1.001;

/// Relative excess given to a distance bound derived from a neighbouring
/// node, so rounding cannot make the bound exclude the true closest point.
const BOUND_SLACK: f64 = 1e-9;

/// How to sample a mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdfSettings {
    /// Distance between neighbouring grid nodes along each axis.
    pub spacing: f64,
    /// Margin added on every side of the mesh's bounding box.
    pub padding: f64,
    /// When set, distances are exact only within this distance of the
    /// surface and are stored as plus or minus this value beyond it. Nodes
    /// outside the band are then cheap, so the cost of building follows the
    /// area of the surface rather than the volume of the box. Choose at least
    /// a few spacings.
    pub narrow_band: Option<f64>,
}

/// Why a grid could not be built.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SdfError {
    #[error("the grid spacing must be finite and positive")]
    InvalidSpacing,
    #[error("the padding must be finite and not negative")]
    InvalidPadding,
    #[error("the narrow band must be finite and positive")]
    InvalidBand,
    #[error("the grid would have more than {limit} nodes; use a larger spacing or less padding")]
    GridTooLarge { limit: usize },
    #[error(transparent)]
    Mesh(#[from] BvhError),
}

/// Signed distances to a mesh at the nodes of a regular grid.
///
/// Node `(i, j, k)` is at `origin + spacing * (i, j, k)`.
#[derive(Clone, Debug, PartialEq)]
pub struct SignedDistanceGrid {
    origin: Vector3<f64>,
    spacing: f64,
    dimensions: [usize; 3],
    /// Node values with `i` varying fastest, then `j`, then `k`.
    values: Vec<f64>,
    narrow_band: Option<f64>,
}

impl SignedDistanceGrid {
    /// Samples the signed distance to `mesh` over its bounding box grown by
    /// the padding.
    pub fn build(mesh: &TriangleMesh, settings: &SdfSettings) -> Result<Self, SdfError> {
        #[cfg(feature = "parallel")]
        let fill_slabs = slabs_at_once;
        #[cfg(not(feature = "parallel"))]
        let fill_slabs = slabs_in_turn;
        Self::build_with(mesh, settings, fill_slabs)
    }

    fn build_with(
        mesh: &TriangleMesh,
        settings: &SdfSettings,
        fill_slabs: fn(&mut [f64], usize, &SlabFill),
    ) -> Result<Self, SdfError> {
        let SdfSettings {
            spacing,
            padding,
            narrow_band,
        } = *settings;
        if !spacing.is_finite() || spacing <= 0.0 {
            return Err(SdfError::InvalidSpacing);
        }
        if !padding.is_finite() || padding < 0.0 {
            return Err(SdfError::InvalidPadding);
        }
        if narrow_band.is_some_and(|band| !band.is_finite() || band <= 0.0) {
            return Err(SdfError::InvalidBand);
        }
        let winding = WindingTree::new(mesh)?;

        let bounds = winding.bvh().bounds();
        let origin = bounds.min.add_scalar(-padding);
        let mut dimensions = [0; 3];
        let mut nodes = 1.0;
        for axis in 0..3 {
            let cells = ((bounds.max[axis] + padding - origin[axis]) / spacing)
                .ceil()
                .max(1.0);
            nodes *= cells + 1.0;
            // Also catches an infinite count from a huge box or tiny spacing.
            if nodes > MAX_NODES as f64 {
                return Err(SdfError::GridTooLarge { limit: MAX_NODES });
            }
            dimensions[axis] = cells as usize + 1;
        }

        let sampler = Sampler {
            bvh: winding.bvh(),
            winding: &winding,
            origin,
            spacing,
            band: narrow_band.unwrap_or(f64::INFINITY),
            // The winding number of a closed, consistently oriented surface
            // is a whole number that changes only across the surface, which
            // is what lets a row carry its sign forward. Seams of repeated
            // vertices do not open the surface, so weld before asking.
            sign_changes_only_at_surface: mesh.welded().topology().is_closed_and_oriented(),
        };
        let [nx, ny, nz] = dimensions;
        let mut values = vec![0.0; nx * ny * nz];
        fill_slabs(&mut values, nx * ny, &|k, slab| {
            for (j, row) in slab.chunks_mut(nx).enumerate() {
                sampler.fill_row(j, k, row);
            }
        });
        Ok(Self {
            origin,
            spacing,
            dimensions,
            values,
            narrow_band,
        })
    }

    /// Position of node `(0, 0, 0)`.
    pub fn origin(&self) -> Vector3<f64> {
        self.origin
    }

    pub fn spacing(&self) -> f64 {
        self.spacing
    }

    /// Number of nodes along each axis.
    pub fn dimensions(&self) -> [usize; 3] {
        self.dimensions
    }

    /// The band width the grid was built with, if any.
    pub fn narrow_band(&self) -> Option<f64> {
        self.narrow_band
    }

    /// Node values with `i` varying fastest, then `j`, then `k`.
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Position of node `(i, j, k)`.
    pub fn node_position(&self, [i, j, k]: [usize; 3]) -> Vector3<f64> {
        self.origin + Vector3::new(i as f64, j as f64, k as f64) * self.spacing
    }

    /// Stored value at node `(i, j, k)`. Asking for a node outside
    /// [`Self::dimensions`] is a programming error and panics.
    pub fn node_value(&self, [i, j, k]: [usize; 3]) -> f64 {
        let [nx, ny, nz] = self.dimensions;
        // Without this, an index too large along x or y would quietly name
        // a node of the next row or slab.
        assert!(
            i < nx && j < ny && k < nz,
            "node ({i}, {j}, {k}) is outside the grid"
        );
        self.values[i + nx * (j + ny * k)]
    }

    /// The region the grid covers.
    pub fn bounds(&self) -> Aabb {
        let last = self.dimensions.map(|count| count - 1);
        Aabb {
            min: self.origin,
            max: self.node_position(last),
        }
    }

    /// Whether `point` lies in the region the grid covers, faces included.
    pub fn contains(&self, point: &Vector3<f64>) -> bool {
        self.bounds().contains(point)
    }

    /// The signed distance at `point`, interpolated linearly along each axis
    /// between the eight surrounding nodes, or `None` outside the grid.
    pub fn sample(&self, point: &Vector3<f64>) -> Option<f64> {
        let (corner, [tx, ty, tz]) = self.cell(point)?;
        let c = self.cell_values(corner);
        let along_x = [
            c[0] + (c[1] - c[0]) * tx,
            c[2] + (c[3] - c[2]) * tx,
            c[4] + (c[5] - c[4]) * tx,
            c[6] + (c[7] - c[6]) * tx,
        ];
        let along_y = [
            along_x[0] + (along_x[1] - along_x[0]) * ty,
            along_x[2] + (along_x[3] - along_x[2]) * ty,
        ];
        Some(along_y[0] + (along_y[1] - along_y[0]) * tz)
    }

    /// The gradient of the interpolated distance at `point`, or `None`
    /// outside the grid.
    ///
    /// This is the exact derivative of what [`Self::sample`] returns, so the
    /// two are consistent with each other; it jumps slightly from one grid
    /// cell to the next. Its length is close to one where the distance is
    /// smooth and zero where every surrounding node is clamped by a narrow
    /// band.
    pub fn gradient(&self, point: &Vector3<f64>) -> Option<Vector3<f64>> {
        let (corner, [tx, ty, tz]) = self.cell(point)?;
        let c = self.cell_values(corner);
        let blend = |low: f64, high: f64, t: f64| low + (high - low) * t;
        // Each component is the difference along its own axis, blended
        // across the other two.
        let dx = blend(
            blend(c[1] - c[0], c[3] - c[2], ty),
            blend(c[5] - c[4], c[7] - c[6], ty),
            tz,
        );
        let dy = blend(
            blend(c[2] - c[0], c[3] - c[1], tx),
            blend(c[6] - c[4], c[7] - c[5], tx),
            tz,
        );
        let dz = blend(
            blend(c[4] - c[0], c[5] - c[1], tx),
            blend(c[6] - c[2], c[7] - c[3], tx),
            ty,
        );
        Some(Vector3::new(dx, dy, dz) / self.spacing)
    }

    /// The unit vector along which the distance grows fastest at `point`:
    /// away from the surface outside the body and towards it inside, so it
    /// approximates the outward normal near the surface. `None` outside the
    /// grid and where the gradient vanishes.
    pub fn direction(&self, point: &Vector3<f64>) -> Option<Vector3<f64>> {
        self.gradient(point)?.try_normalize(0.0)
    }

    /// The grid cell holding `point`, as the index of its lowest node and
    /// the point's position within the cell from 0 to 1 along each axis.
    fn cell(&self, point: &Vector3<f64>) -> Option<([usize; 3], [f64; 3])> {
        if !self.contains(point) {
            return None;
        }
        let mut corner = [0; 3];
        let mut fraction = [0.0; 3];
        for axis in 0..3 {
            let last_cell = self.dimensions[axis] - 2;
            // Containment was decided on positions; the clamp only absorbs
            // rounding in the division.
            let cells_along = ((point[axis] - self.origin[axis]) / self.spacing)
                .clamp(0.0, (last_cell + 1) as f64);
            corner[axis] = (cells_along.floor() as usize).min(last_cell);
            fraction[axis] = cells_along - corner[axis] as f64;
        }
        Some((corner, fraction))
    }

    /// Values at the eight nodes of a cell. Bit 0 of the position in the
    /// array selects the upper node along x, bit 1 along y, bit 2 along z.
    fn cell_values(&self, [i, j, k]: [usize; 3]) -> [f64; 8] {
        let mut values = [0.0; 8];
        for (n, value) in values.iter_mut().enumerate() {
            *value = self.node_value([i + (n & 1), j + ((n >> 1) & 1), k + ((n >> 2) & 1)]);
        }
        values
    }
}

/// Fills one slab of the grid (all nodes with the same `k`), given `k`.
/// Slabs do not depend on each other, so they can be filled in any order or
/// at the same time.
type SlabFill<'a> = dyn Fn(usize, &mut [f64]) + Sync + 'a;

/// Fills the slabs of `slab_len` values one after another.
#[cfg(any(test, not(feature = "parallel")))]
fn slabs_in_turn(values: &mut [f64], slab_len: usize, fill: &SlabFill) {
    for (k, slab) in values.chunks_mut(slab_len).enumerate() {
        fill(k, slab);
    }
}

/// Fills the slabs of `slab_len` values on the threads of rayon's pool.
#[cfg(feature = "parallel")]
fn slabs_at_once(values: &mut [f64], slab_len: usize, fill: &SlabFill) {
    use rayon::prelude::*;
    values
        .par_chunks_mut(slab_len)
        .enumerate()
        .for_each(|(k, slab)| fill(k, slab));
}

/// What is known about the previous node of a row.
#[derive(Clone, Copy)]
struct Previous {
    position: Vector3<f64>,
    /// Its distance from the surface, when that is within the band.
    distance: Option<f64>,
    /// A lower bound on its distance from the surface: the distance itself,
    /// or the band width when the surface is further than that.
    clearance: f64,
    inside: bool,
}

/// Everything needed to evaluate grid nodes.
struct Sampler<'a> {
    bvh: &'a Bvh,
    winding: &'a WindingTree,
    origin: Vector3<f64>,
    spacing: f64,
    /// Distances beyond this are not wanted; infinite without a narrow band.
    band: f64,
    sign_changes_only_at_surface: bool,
}

impl Sampler<'_> {
    /// Fills one row of nodes along x. Rows are independent of one another.
    fn fill_row(&self, j: usize, k: usize, row: &mut [f64]) {
        let mut previous: Option<Previous> = None;
        for (i, value) in row.iter_mut().enumerate() {
            let point = self.origin + Vector3::new(i as f64, j as f64, k as f64) * self.spacing;
            // Measured rather than taken to be the spacing, so that the two
            // arguments below hold for the positions as actually rounded.
            let step = previous.map_or(0.0, |node| (point - node.position).norm());

            // The surface cannot be further from this node than it was from
            // the previous one plus the step between them, which gives the
            // search a head start.
            let reach = previous
                .and_then(|node| node.distance)
                .map_or(self.band, |distance| {
                    self.band.min((distance + step) * (1.0 + BOUND_SLACK))
                });
            let mut distance = self.distance_within(&point, reach);
            if distance.is_none() && reach < self.band {
                // Not expected: the head start was wrong by more than its
                // slack. Search again without it rather than trust it.
                distance = self.distance_within(&point, self.band);
            }
            // Nothing within the band means the surface is at least that far.
            let clearance = distance.unwrap_or(self.band);

            // A step that cannot reach the surface cannot change sides.
            let inside = match previous {
                Some(node)
                    if self.sign_changes_only_at_surface
                        && node.clearance > SAME_SIDE_STEPS * step =>
                {
                    node.inside
                }
                _ => self.winding.inside(&point),
            };

            *value = if inside { -clearance } else { clearance };
            previous = Some(Previous {
                position: point,
                distance,
                clearance,
                inside,
            });
        }
    }

    /// Distance from `point` to the surface if it is at most `reach`.
    fn distance_within(&self, point: &Vector3<f64>, reach: f64) -> Option<f64> {
        if reach.is_finite() {
            self.bvh
                .closest_point_within(point, reach)
                .map(|found| found.distance)
        } else {
            Some(self.bvh.closest_point(point).distance)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid with hand-written node values, to test interpolation alone.
    fn grid(dimensions: [usize; 3], value: impl Fn([usize; 3]) -> f64) -> SignedDistanceGrid {
        let [nx, ny, nz] = dimensions;
        let mut values = Vec::new();
        for k in 0..nz {
            for j in 0..ny {
                for i in 0..nx {
                    values.push(value([i, j, k]));
                }
            }
        }
        SignedDistanceGrid {
            origin: Vector3::new(1.0, -2.0, 0.5),
            spacing: 0.25,
            dimensions,
            values,
            narrow_band: None,
        }
    }

    #[test]
    fn interpolation_reproduces_a_function_linear_along_each_axis() {
        // f = 2 + 3x - y + 4z + 5xy - 6yz + 7xz + 8xyz is linear along every
        // axis, so interpolation along each axis in turn must return it
        // exactly, with gradient (3 + 5y + 7z + 8yz, -1 + 5x - 6z + 8xz,
        // 4 - 6y + 7x + 8xy).
        let f = |p: &Vector3<f64>| {
            let (x, y, z) = (p.x, p.y, p.z);
            2.0 + 3.0 * x - y + 4.0 * z + 5.0 * x * y - 6.0 * y * z + 7.0 * x * z + 8.0 * x * y * z
        };
        let gradient = |p: &Vector3<f64>| {
            let (x, y, z) = (p.x, p.y, p.z);
            Vector3::new(
                3.0 + 5.0 * y + 7.0 * z + 8.0 * y * z,
                -1.0 + 5.0 * x - 6.0 * z + 8.0 * x * z,
                4.0 - 6.0 * y + 7.0 * x + 8.0 * x * y,
            )
        };
        let origin = Vector3::new(1.0, -2.0, 0.5);
        let g = grid([4, 3, 5], |[i, j, k]| {
            f(&(origin + Vector3::new(i as f64, j as f64, k as f64) * 0.25))
        });
        for point in [
            Vector3::new(1.1, -1.9, 0.6),
            Vector3::new(1.74, -1.51, 1.49),
            Vector3::new(1.0, -2.0, 0.5),
            Vector3::new(1.75, -1.5, 1.5),
            Vector3::new(1.25, -1.75, 1.0),
        ] {
            let value = g.sample(&point).unwrap_or(f64::NAN);
            assert!((value - f(&point)).abs() < 1e-12, "value at {point:?}");
            let slope = g.gradient(&point).unwrap_or_else(Vector3::zeros);
            assert!(
                (slope - gradient(&point)).norm() < 1e-11,
                "gradient at {point:?}"
            );
        }
    }

    #[cfg(feature = "parallel")]
    #[test]
    fn threads_give_the_same_grid_to_the_last_bit() -> Result<(), Box<dyn std::error::Error>> {
        // A bumpy closed surface (an octahedron with one corner pulled out)
        // and the same surface with a face missing, so that both ways of
        // finding the sign are exercised, with and without a narrow band.
        let corners = vec![
            Vector3::new(1.0, 0.0, 0.0),
            Vector3::new(-1.0, 0.0, 0.0),
            Vector3::new(0.0, 1.0, 0.0),
            Vector3::new(0.0, -1.0, 0.0),
            Vector3::new(0.0, 0.0, 2.5),
            Vector3::new(0.0, 0.0, -1.0),
        ];
        let faces = vec![
            [0, 2, 4],
            [2, 1, 4],
            [1, 3, 4],
            [3, 0, 4],
            [2, 0, 5],
            [1, 2, 5],
            [3, 1, 5],
            [0, 3, 5],
        ];
        let closed = TriangleMesh::new(corners.clone(), faces.clone())?;
        let open = TriangleMesh::new(corners, faces[1..].to_vec())?;
        assert!(closed.topology().is_closed_and_oriented());
        assert!(!open.topology().is_closed());
        for mesh in [&closed, &open] {
            for narrow_band in [None, Some(0.2)] {
                let settings = SdfSettings {
                    spacing: 0.05,
                    padding: 0.3,
                    narrow_band,
                };
                let threaded = SignedDistanceGrid::build(mesh, &settings)?;
                let serial = SignedDistanceGrid::build_with(mesh, &settings, slabs_in_turn)?;
                assert_eq!(threaded.dimensions, serial.dimensions);
                assert!(threaded.values.len() > 100_000);
                let same = threaded
                    .values
                    .iter()
                    .zip(&serial.values)
                    .all(|(a, b)| a.to_bits() == b.to_bits());
                assert!(same);
            }
        }
        Ok(())
    }

    #[test]
    fn points_outside_the_grid_have_no_value() {
        let g = grid([2, 2, 2], |_| 1.0);
        // The grid spans 0.25 along each axis from (1, -2, 0.5).
        assert!(g.contains(&Vector3::new(1.25, -1.75, 0.75)));
        assert_eq!(g.sample(&Vector3::new(1.25, -1.75, 0.75)), Some(1.0));
        for outside in [
            Vector3::new(0.99, -1.9, 0.6),
            Vector3::new(1.1, -1.74, 0.6),
            Vector3::new(1.1, -1.9, 0.76),
            Vector3::new(f64::NAN, -1.9, 0.6),
        ] {
            assert!(!g.contains(&outside));
            assert_eq!(g.sample(&outside), None);
            assert_eq!(g.gradient(&outside), None);
        }
        // A constant field has no direction of increase.
        assert_eq!(g.direction(&Vector3::new(1.1, -1.9, 0.6)), None);
    }
}
