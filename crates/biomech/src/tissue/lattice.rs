//! A body on a regular lattice of bricks, built from its closed surface.
//!
//! The surface of a muscle is too irregular to be meshed with bricks that
//! follow it. Instead the body is laid over an axis-aligned lattice of equal
//! cubes; the cubes that overlap the inside of the surface become the brick
//! elements, and every point of the surface is tied to the cube that holds
//! it, so that it moves with the cube's corners by trilinear interpolation.
//! This is the embedded lattice of McAdams, Zhu, Selle, Empey, Tamstorf,
//! Teran & Sifakis (2011), *Efficient elasticity for character skinning with
//! contact and collisions*, ACM Trans. Graph. 30(4), article 37: sections 4
//! ("a cubic background lattice is defined and its cells are labeled either
//! internal or external depending on any material overlap with the embedded
//! deforming body") and 7 (points embedded in the lattice, with their forces
//! distributed trilinearly to the corners of the cell that contains them).
//!
//! What is added here, and is not in that paper: each cube carries the
//! fraction of it that lies inside the surface, and its element is weighted
//! by that fraction (see [`super::solid::Element::fill`]). The paper counts
//! every overlapping cube as full, which makes the body one staircase layer
//! too thick; with the fractions the lattice has the volume of the surface.
//!
//! The fraction is found one of two ways ([`CubeFill`]). **Exactly**
//! ([`CubeFill::Exact`]): the surface is clipped against the cubes and each
//! cube's volume inside it found by the divergence theorem
//! ([`super::exact_fill`]); no sampling is involved, and a cube with no
//! tissue in it is left out of the lattice. Lane F1 built it for the arm's
//! bodies; it is not yet their default
//! (`docs/plans/accurate-arm-baseline/reports/f1-exact-fills.md`).
//! **By samples** ([`CubeFill::Sampled`], what [`LatticeSettings::with_spacing`]
//! gives, and what the arm's bodies use): from inside tests at a
//! regular array of sample points in the cube, each standing for its own
//! small cube. A sample far from the
//! surface counts as wholly inside or outside, as the generalized winding
//! number ([`crate::geometry::winding`]) says. A sample whose small cube the
//! surface may pass through counts for the part of that cube on the inner
//! side of the plane through the closest point of the surface, at right
//! angles to the line from that point to the sample ([`cube_fraction`]).
//! That is exact for a flat face in any direction and second-order accurate
//! for a smooth surface, where counting whole samples is first-order and
//! leaves a round bar aligned with the lattice with the same error in every
//! layer.
//!
//! The lattice is aligned with the coordinate axes of the surface it is
//! given. To align it with a muscle's long axis, transform the surface first
//! ([`TriangleMesh::transformed`]).

use nalgebra::Vector3;

use super::exact_fill::grid_moments;
use super::solid::{Element, Material, Solid, SolidError};
use crate::geometry::bvh::BvhError;
use crate::geometry::mesh::TriangleMesh;
use crate::geometry::winding::WindingTree;

/// Sample points along each edge of a cube when its filled fraction is
/// measured. Only cubes the surface passes near are sampled, so the cost
/// follows the surface's area. The accuracy reached with this default is
/// measured in `tests/tissue_bodies.rs`.
pub const DEFAULT_SAMPLES_PER_AXIS: usize = 3;

/// Most cubes the lattice's bounding grid may have (about 130 MB of working
/// storage while the lattice is built).
pub const MAX_GRID_CELLS: usize = 1 << 24;

/// Filled fraction recorded for a cube that holds a vertex of the surface
/// but none of whose sample points is inside (less than the samples can
/// resolve), or, with exact fills, no tissue at all, when no fuller cube
/// shares the vertex. The cube is kept so the vertex can be embedded; the
/// solver weights it by its minimum weight.
pub const UNRESOLVED_FILL: f64 = 1e-9;

/// Lane F1: an exact fill at or below this is an empty cube (its volume is
/// rounding: `exact_fill`'s sums agree with whole volumes to about 10⁻¹⁵
/// of a cube), and one at or above `1 −` this a whole cube.
pub const EXACT_FILL_ROUNDING: f64 = 1e-12;

/// A surface point this close to a face of its cube, as a fraction of the
/// spacing, may be embedded in the cube on the other side of that face.
const FACE_TOLERANCE: f64 = 1e-9;

/// How a cube's filled fraction, and its eighths' for
/// [`Lattice::material_shares`], are found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CubeFill {
    /// By clipping the surface against the cubes
    /// ([`super::exact_fill::grid_moments`]): exact up to rounding for the
    /// triangulated surface. Cubes with no tissue
    /// ([`EXACT_FILL_ROUNDING`]) are left out unless a vertex of the
    /// surface can be held by no other cube.
    Exact,
    /// From [`LatticeSettings::samples_per_axis`]³ sample points per cube
    /// (2³ per eighth), each counting the part of its small cube on the
    /// inner side of the plane through the closest point of the surface.
    /// Lane V1 measured it 0.26–2.10 % high on the arm's bodies.
    Sampled,
}

/// How to lay a lattice over a surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatticeSettings {
    /// Edge length of the cubes, in metres.
    pub spacing: f64,
    /// See [`DEFAULT_SAMPLES_PER_AXIS`]; used by [`CubeFill::Sampled`] only.
    pub samples_per_axis: usize,
    /// How the cubes' filled fractions are found.
    pub fill: CubeFill,
}

impl LatticeSettings {
    /// Cubes of edge `spacing` with the default sampling
    /// ([`CubeFill::Sampled`]), as the laboratories' recorded tables were
    /// made.
    pub fn with_spacing(spacing: f64) -> Self {
        Self {
            spacing,
            samples_per_axis: DEFAULT_SAMPLES_PER_AXIS,
            fill: CubeFill::Sampled,
        }
    }

    /// Cubes of edge `spacing` with exact fills ([`CubeFill::Exact`]).
    pub fn exact(spacing: f64) -> Self {
        Self {
            fill: CubeFill::Exact,
            ..Self::with_spacing(spacing)
        }
    }
}

/// Why a lattice could not be built or used.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum LatticeError {
    #[error("the lattice spacing must be finite and positive")]
    InvalidSpacing,
    #[error("at least one sample point per cube edge is needed")]
    InvalidSamples,
    #[error("the surface has no vertices")]
    EmptySurface,
    #[error(
        "the surface encloses no positive volume ({0} m³): it must be closed and outward-oriented"
    )]
    NotOutward(f64),
    #[error(
        "the lattice would have more than {limit} cubes in its bounding grid; use a larger spacing"
    )]
    TooLarge { limit: usize },
    #[error("no cube of the lattice overlaps the inside of the surface")]
    NoCells,
    #[error("point {index} lies in no cube of the lattice")]
    PointOutside { index: usize },
    #[error("expected {expected} values but received {found}")]
    WrongLength { expected: usize, found: usize },
    #[error(transparent)]
    Mesh(#[from] BvhError),
    #[error(transparent)]
    Solid(#[from] SolidError),
    #[error(transparent)]
    Extension(#[from] super::extension::ExtensionError),
}

/// One cube of the lattice.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    /// Position of the cube in the grid, counted in cubes from the lattice origin.
    pub index: [usize; 3],
    /// Corner nodes, ordered by the bits of the corner number (x, then y,
    /// then z), as [`super::solid::Element::nodes`].
    pub nodes: [usize; 8],
    /// Fraction of the cube inside the surface, above 0 and at most 1.
    pub fill: f64,
}

/// A point tied to a cube of the lattice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmbeddedPoint {
    /// Index of the cube in [`Lattice::cells`].
    pub cell: usize,
    /// Position within the cube, from 0 to 1 along each axis.
    pub local: Vector3<f64>,
}

impl EmbeddedPoint {
    /// The share of each corner of the cube in the point's position, in the
    /// cube's corner order. The shares are the trilinear shape functions;
    /// they sum to one.
    pub fn weights(&self) -> [f64; 8] {
        trilinear_weights(&self.local)
    }
}

/// Trilinear shape functions of a unit cube at `local` (0 to 1 along each
/// axis), ordered by the bits of the corner number (x, then y, then z).
pub fn trilinear_weights(local: &Vector3<f64>) -> [f64; 8] {
    let mut weights = [0.0; 8];
    for (corner, weight) in weights.iter_mut().enumerate() {
        let along = |axis: usize| {
            if (corner >> axis) & 1 == 1 {
                local[axis]
            } else {
                1.0 - local[axis]
            }
        };
        *weight = along(0) * along(1) * along(2);
    }
    weights
}

/// Derivatives of [`trilinear_weights`] with respect to `local`.
pub fn trilinear_gradients(local: &Vector3<f64>) -> [Vector3<f64>; 8] {
    let mut gradients = [Vector3::zeros(); 8];
    for (corner, gradient) in gradients.iter_mut().enumerate() {
        let bit = |axis: usize| (corner >> axis) & 1 == 1;
        let value = |axis: usize| {
            if bit(axis) {
                local[axis]
            } else {
                1.0 - local[axis]
            }
        };
        let slope = |axis: usize| if bit(axis) { 1.0 } else { -1.0 };
        *gradient = Vector3::new(
            slope(0) * value(1) * value(2),
            value(0) * slope(1) * value(2),
            value(0) * value(1) * slope(2),
        );
    }
    gradients
}

/// Components of a plane's normal smaller than this fraction of the largest
/// are treated as zero by [`cube_fraction`], whose general formula divides
/// by their product.
const FLAT_NORMAL: f64 = 1e-6;

/// The fraction of the unit cube centred on the origin that lies where
/// `normal · x < offset`. `normal` need not have unit length; a zero normal
/// gives one half.
///
/// With `a`, `b`, `c` the sizes of the normal's components and
/// `t = offset + (a + b + c)/2`, the fraction is
/// `[t³ − Σ(t − a)³ + Σ(t − a − b)³ − (t − a − b − c)³] / (6abc)`, each cube
/// counted only when its argument is positive and the sums running over the
/// components and their pairs: the volume cut from a corner of the cube by
/// the plane, less the parts of that pyramid that stick out of the three
/// faces beyond the corner, by inclusion and exclusion. A component that is
/// zero drops out and leaves the same formula one dimension lower.
pub fn cube_fraction(normal: &Vector3<f64>, offset: f64) -> f64 {
    let mut sizes = [normal.x.abs(), normal.y.abs(), normal.z.abs()];
    sizes.sort_by(|a, b| b.total_cmp(a));
    let largest = sizes[0];
    if largest.is_nan() || largest <= 0.0 {
        return 0.5;
    }
    let kept: Vec<f64> = sizes
        .iter()
        .copied()
        .filter(|&size| size > FLAT_NORMAL * largest)
        .collect();
    let t = offset + 0.5 * kept.iter().sum::<f64>();
    let power = kept.len() as i32;
    let positive = |value: f64| value.max(0.0).powi(power);
    // Inclusion and exclusion over the subsets of the kept components.
    let mut total = 0.0;
    for subset in 0..(1_usize << kept.len()) {
        let mut removed = 0.0;
        let mut sign = 1.0;
        for (bit, size) in kept.iter().enumerate() {
            if (subset >> bit) & 1 == 1 {
                removed += size;
                sign = -sign;
            }
        }
        total += sign * positive(t - removed);
    }
    let factorial = [1.0, 1.0, 2.0, 6.0][kept.len()];
    (total / (factorial * kept.iter().product::<f64>())).clamp(0.0, 1.0)
}

/// The surface of a body tied to its lattice: one embedded point per vertex,
/// and the area of surface each stands for.
#[derive(Clone, Debug, PartialEq)]
pub struct EmbeddedSurface {
    pub points: Vec<EmbeddedPoint>,
    /// Reference area belonging to each point, in square metres: a third of
    /// the area of every triangle that meets the vertex.
    pub areas: Vec<f64>,
}

/// What an element built on a cube is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellTissue {
    /// Index into the materials given to [`Lattice::solid`].
    pub material: usize,
    /// Unit fibre direction in the reference shape.
    pub fibre: Vector3<f64>,
    /// Index into the activations given when the solid is evaluated.
    pub activation_group: usize,
}

/// The cubes of a regular grid that overlap the inside of a closed surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Lattice {
    origin: Vector3<f64>,
    spacing: f64,
    cells_per_axis: [usize; 3],
    cells: Vec<Cell>,
    nodes: Vec<Vector3<f64>>,
    /// Index in `cells` of each cube of the bounding grid, or `u32::MAX`.
    cell_of_grid: Vec<u32>,
    /// How the fills were found; [`Lattice::material_shares`] finds the
    /// eighths' the same way.
    fill: CubeFill,
}

/// Number of cubes along one axis that cover `length` at `spacing`.
fn cubes_along(length: f64, spacing: f64) -> usize {
    // A length that is a whole number of spacings up to rounding must not
    // gain an empty layer.
    ((length / spacing - FACE_TOLERANCE).ceil().max(1.0)) as usize
}

impl Lattice {
    /// Lays a lattice over the closed, outward-oriented surface `mesh`. The
    /// lattice has every cube with tissue in it (with
    /// [`CubeFill::Sampled`], every cube with a sample point inside the
    /// surface), and every cube that holds a vertex of the surface no
    /// fuller cube can hold (a vertex on a face shared by two cubes goes to
    /// the fuller one).
    pub fn from_surface(
        mesh: &TriangleMesh,
        settings: &LatticeSettings,
    ) -> Result<Self, LatticeError> {
        let h = settings.spacing;
        if !h.is_finite() || h <= 0.0 {
            return Err(LatticeError::InvalidSpacing);
        }
        if settings.samples_per_axis == 0 {
            return Err(LatticeError::InvalidSamples);
        }
        let bounds = mesh.bounds().ok_or(LatticeError::EmptySurface)?;
        let volume = mesh.signed_volume();
        if volume.is_nan() || volume <= 0.0 {
            return Err(LatticeError::NotOutward(volume));
        }
        let size = bounds.size();
        let cells_per_axis = [
            cubes_along(size.x, h),
            cubes_along(size.y, h),
            cubes_along(size.z, h),
        ];
        let [nx, ny, nz] = cells_per_axis;
        let grid_cells = nx
            .checked_mul(ny)
            .and_then(|n| n.checked_mul(nz))
            .filter(|&n| n <= MAX_GRID_CELLS)
            .ok_or(LatticeError::TooLarge {
                limit: MAX_GRID_CELLS,
            })?;
        let origin = bounds.min;

        // Filled fraction of every cube of the bounding grid.
        let mut fills = match settings.fill {
            CubeFill::Exact => grid_moments(mesh, &origin, h, cells_per_axis)
                .iter()
                .map(|cube| exact_fill(cube.fill(h)))
                .collect(),
            CubeFill::Sampled => sampled_fills(mesh, &origin, h, cells_per_axis, settings)?,
        };
        debug_assert_eq!(fills.len(), grid_cells);
        // Every vertex of the surface needs a cube to be embedded in.
        for vertex in mesh.vertices() {
            let (grid, _) = locate(&origin, h, &cells_per_axis, &fills, vertex);
            let fill = &mut fills[grid[0] + nx * (grid[1] + ny * grid[2])];
            if *fill <= 0.0 {
                *fill = UNRESOLVED_FILL;
            }
        }

        // Number the cubes that are kept, and their corners.
        let node_slot = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
        let mut node_of_grid = vec![u32::MAX; (nx + 1) * (ny + 1) * (nz + 1)];
        let mut cell_of_grid = vec![u32::MAX; grid_cells];
        let mut cells = Vec::new();
        let mut nodes = Vec::new();
        for k in 0..nz {
            for j in 0..ny {
                for i in 0..nx {
                    let slot = i + nx * (j + ny * k);
                    if fills[slot] <= 0.0 {
                        continue;
                    }
                    let mut corners = [0; 8];
                    for (corner, node) in corners.iter_mut().enumerate() {
                        let (ci, cj, ck) = (
                            i + (corner & 1),
                            j + ((corner >> 1) & 1),
                            k + ((corner >> 2) & 1),
                        );
                        let entry = &mut node_of_grid[node_slot(ci, cj, ck)];
                        if *entry == u32::MAX {
                            *entry = nodes.len() as u32;
                            nodes.push(origin + Vector3::new(ci as f64, cj as f64, ck as f64) * h);
                        }
                        *node = *entry as usize;
                    }
                    cell_of_grid[slot] = cells.len() as u32;
                    cells.push(Cell {
                        index: [i, j, k],
                        nodes: corners,
                        fill: fills[slot],
                    });
                }
            }
        }
        if cells.is_empty() {
            return Err(LatticeError::NoCells);
        }
        Ok(Self {
            origin,
            spacing: h,
            cells_per_axis,
            cells,
            nodes,
            cell_of_grid,
            fill: settings.fill,
        })
    }

    /// How the cubes' fills were found.
    pub fn fill_method(&self) -> CubeFill {
        self.fill
    }

    /// Corner of the bounding grid with the smallest coordinates.
    pub fn origin(&self) -> Vector3<f64> {
        self.origin
    }

    /// Edge length of the cubes, in metres.
    pub fn spacing(&self) -> f64 {
        self.spacing
    }

    /// Number of cubes of the bounding grid along each axis.
    pub fn cells_per_axis(&self) -> [usize; 3] {
        self.cells_per_axis
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Reference positions of the nodes.
    pub fn nodes(&self) -> &[Vector3<f64>] {
        &self.nodes
    }

    /// Index in [`Self::cells`] of the cube at grid position `index`, if the
    /// lattice has one there.
    pub fn cell_at(&self, index: [usize; 3]) -> Option<usize> {
        let [nx, ny, nz] = self.cells_per_axis;
        let [i, j, k] = index;
        if i >= nx || j >= ny || k >= nz {
            return None;
        }
        let entry = self.cell_of_grid[i + nx * (j + ny * k)];
        (entry != u32::MAX).then_some(entry as usize)
    }

    /// Reference position of the corner of cube `cell` with the smallest
    /// coordinates. Asking for a cube the lattice does not have is a
    /// programming error and panics.
    pub fn cell_corner(&self, cell: usize) -> Vector3<f64> {
        self.nodes[self.cells[cell].nodes[0]]
    }

    /// For each cube, the share of its tissue that lies in each of its eight
    /// eighths (the eighth at corner `g` first by the corners' order), over
    /// an even share: all ones for a full cube; for a cube the surface cuts,
    /// each eighth's filled fraction, found as [`Self::from_surface`] found
    /// the cube's (exactly, on the grid of half the spacing, with
    /// [`CubeFill::Exact`]; from 2 × 2 × 2 sample points to each eighth with
    /// [`CubeFill::Sampled`]), over the mean of the eight. An eighth that holds less than
    /// [`super::solid::DEFAULT_MIN_FILL`] of the mean is given that much, for
    /// the reason [`super::solid::DEFAULT_MIN_FILL`] gives, and the shares are
    /// scaled back to a mean of one. `mesh` must be the surface the lattice
    /// was built from. Pass the result to
    /// [`super::solid::Solid::with_point_shares`].
    ///
    /// Without shares a cube's energy is its filled fraction times the energy
    /// of the whole cube, as if its tissue were spread over all of it; the
    /// corners outside the body then carry fibres that nothing holds at
    /// their outer ends.
    pub fn material_shares(&self, mesh: &TriangleMesh) -> Result<Vec<[f64; 8]>, LatticeError> {
        let h = self.spacing;
        let floor = super::solid::DEFAULT_MIN_FILL;
        let shares_of = |eighths: [f64; 8]| {
            let mean = eighths.iter().sum::<f64>() / 8.0;
            if mean <= 0.0 {
                return [1.0; 8];
            }
            let floored = eighths.map(|eighth| (eighth / mean).max(floor));
            let scale = 8.0 / floored.iter().sum::<f64>();
            floored.map(|share| share * scale)
        };
        if self.fill == CubeFill::Exact {
            // The eighths are the cubes of the grid of half the spacing.
            let [nx, ny, _] = self.cells_per_axis;
            let halves = grid_moments(
                mesh,
                &self.origin,
                0.5 * h,
                self.cells_per_axis.map(|n| 2 * n),
            );
            return Ok(self
                .cells
                .iter()
                .map(|cell| {
                    if cell.fill >= 1.0 - EXACT_FILL_ROUNDING {
                        return [1.0; 8];
                    }
                    let [i, j, k] = cell.index;
                    shares_of(std::array::from_fn(|g| {
                        let (a, b, c) = (
                            2 * i + (g & 1),
                            2 * j + ((g >> 1) & 1),
                            2 * k + ((g >> 2) & 1),
                        );
                        exact_fill(halves[a + 2 * nx * (b + 2 * ny * c)].fill(0.5 * h))
                    }))
                })
                .collect());
        }
        let tree = WindingTree::new(mesh)?;
        Ok((0..self.cells.len())
            .map(|cell| {
                if self.cells[cell].fill >= 1.0 - 1e-12 {
                    return [1.0; 8];
                }
                let corner = self.cell_corner(cell);
                let eighths: [f64; 8] = std::array::from_fn(|g| {
                    let mut inside = 0.0;
                    for sample in 0..8_usize {
                        let offset = Vector3::new(
                            0.5 * (g & 1) as f64 + 0.25 * (sample & 1) as f64 + 0.125,
                            0.5 * ((g >> 1) & 1) as f64 + 0.25 * ((sample >> 1) & 1) as f64 + 0.125,
                            0.5 * ((g >> 2) & 1) as f64 + 0.25 * ((sample >> 2) & 1) as f64 + 0.125,
                        ) * h;
                        inside += sample_fraction(mesh, &tree, &(corner + offset), 0.25 * h);
                    }
                    inside / 8.0
                });
                shares_of(eighths)
            })
            .collect())
    }

    /// Volume inside the surface as the lattice measures it: the sum of the
    /// cubes' filled fractions times the volume of a cube, in cubic metres.
    pub fn filled_volume(&self) -> f64 {
        self.cells.iter().map(|cell| cell.fill).sum::<f64>() * self.spacing.powi(3)
    }

    /// Indices of the nodes whose reference position satisfies `chosen`.
    pub fn nodes_where(&self, chosen: impl Fn(&Vector3<f64>) -> bool) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&node| chosen(&self.nodes[node]))
            .collect()
    }

    /// Ties the reference-shape point `point` to the cube that holds it, or
    /// `None` when the lattice has no cube there.
    pub fn embed(&self, point: &Vector3<f64>) -> Option<EmbeddedPoint> {
        let [nx, ny, nz] = self.cells_per_axis;
        // Outside the bounding grid by more than rounding: no cube.
        for axis in 0..3 {
            let along = (point[axis] - self.origin[axis]) / self.spacing;
            if !(-FACE_TOLERANCE..=self.cells_per_axis[axis] as f64 + FACE_TOLERANCE)
                .contains(&along)
            {
                return None;
            }
        }
        let fill_at =
            |grid: [usize; 3]| self.cell_at(grid).map_or(0.0, |cell| self.cells[cell].fill);
        let (grid, local) = locate_with(&self.origin, self.spacing, &[nx, ny, nz], &fill_at, point);
        self.cell_at(grid).map(|cell| EmbeddedPoint { cell, local })
    }

    /// Ties every vertex of `mesh` to the lattice. The mesh must be the
    /// surface the lattice was built from, or lie within it.
    pub fn embed_surface(&self, mesh: &TriangleMesh) -> Result<EmbeddedSurface, LatticeError> {
        let points = mesh
            .vertices()
            .iter()
            .enumerate()
            .map(|(index, vertex)| {
                self.embed(vertex)
                    .ok_or(LatticeError::PointOutside { index })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut areas = vec![0.0; mesh.vertices().len()];
        for (index, corners) in mesh.triangles().iter().enumerate() {
            let [a, b, c] = mesh.triangle(index);
            let third = (b - a).cross(&(c - a)).norm() / 6.0;
            for &corner in corners {
                areas[corner as usize] += third;
            }
        }
        Ok(EmbeddedSurface { points, areas })
    }

    /// Where the embedded point is when the lattice's nodes are at `x`.
    /// `x` must hold one position per node; fewer is a programming error and
    /// panics.
    pub fn position(&self, point: &EmbeddedPoint, x: &[Vector3<f64>]) -> Vector3<f64> {
        let cell = &self.cells[point.cell];
        let mut position = Vector3::zeros();
        for (node, weight) in cell.nodes.iter().zip(point.weights()) {
            position += x[*node] * weight;
        }
        position
    }

    /// Where every point of `surface` is when the lattice's nodes are at `x`.
    pub fn surface_positions(
        &self,
        surface: &EmbeddedSurface,
        x: &[Vector3<f64>],
    ) -> Result<Vec<Vector3<f64>>, LatticeError> {
        if x.len() != self.nodes.len() {
            return Err(LatticeError::WrongLength {
                expected: self.nodes.len(),
                found: x.len(),
            });
        }
        Ok(surface
            .points
            .iter()
            .map(|point| self.position(point, x))
            .collect())
    }

    /// The solid whose elements are the lattice's cubes, each weighted by its
    /// filled fraction. `tissue` is asked, for each cube by its index in
    /// [`Self::cells`], what the element is made of.
    pub fn solid(
        &self,
        materials: Vec<Material>,
        mut tissue: impl FnMut(usize) -> CellTissue,
    ) -> Result<Solid, LatticeError> {
        let elements = self
            .cells
            .iter()
            .enumerate()
            .map(|(index, cell)| {
                let made_of = tissue(index);
                Element {
                    nodes: cell.nodes,
                    material: made_of.material,
                    fibre: made_of.fibre,
                    activation_group: made_of.activation_group,
                    fill: cell.fill,
                }
            })
            .collect();
        Ok(Solid::new(self.nodes.clone(), elements, materials)?)
    }
}

/// An exact filled fraction ([`super::exact_fill::CubeMoments::fill`]) with
/// its rounding removed: 0 for an empty cube, 1 for a whole one, and within
/// `[0, 1]` otherwise.
fn exact_fill(fill: f64) -> f64 {
    if fill <= EXACT_FILL_ROUNDING {
        0.0
    } else if fill >= 1.0 - EXACT_FILL_ROUNDING {
        1.0
    } else {
        fill
    }
}

/// The filled fraction of every cube of the bounding grid from sample
/// points ([`CubeFill::Sampled`]); see the module description.
fn sampled_fills(
    mesh: &TriangleMesh,
    origin: &Vector3<f64>,
    h: f64,
    cells_per_axis: [usize; 3],
    settings: &LatticeSettings,
) -> Result<Vec<f64>, LatticeError> {
    let tree = WindingTree::new(mesh)?;
    let samples = settings.samples_per_axis;
    let half_diagonal = 0.5 * 3.0_f64.sqrt() * h;
    // Edge of the small cube each sample point stands for.
    let small = h / samples as f64;
    let [nx, ny, nz] = cells_per_axis;
    let mut fills = vec![0.0; nx * ny * nz];
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let corner = origin + Vector3::new(i as f64, j as f64, k as f64) * h;
                let centre = corner + Vector3::repeat(0.5 * h);
                // A cube whose centre is further from the surface than
                // its own half-diagonal is wholly on one side of it.
                let near = tree
                    .bvh()
                    .closest_point_within(&centre, half_diagonal * (1.0 + 1e-9))
                    .is_some();
                fills[i + nx * (j + ny * k)] = if near {
                    let mut inside = 0.0;
                    for c in 0..samples {
                        for b in 0..samples {
                            for a in 0..samples {
                                let offset = Vector3::new(
                                    (a as f64 + 0.5) / samples as f64,
                                    (b as f64 + 0.5) / samples as f64,
                                    (c as f64 + 0.5) / samples as f64,
                                ) * h;
                                inside += sample_fraction(mesh, &tree, &(corner + offset), small);
                            }
                        }
                    }
                    inside / (samples * samples * samples) as f64
                } else if tree.inside(&centre) {
                    1.0
                } else {
                    0.0
                };
            }
        }
    }
    Ok(fills)
}

/// The fraction inside the surface of the cube of edge `edge` centred on
/// `sample`; see the module description.
fn sample_fraction(
    mesh: &TriangleMesh,
    tree: &WindingTree,
    sample: &Vector3<f64>,
    edge: f64,
) -> f64 {
    let inside = tree.inside(sample);
    let reach = 0.5 * 3.0_f64.sqrt() * edge;
    let Some(closest) = tree.bvh().closest_point_within(sample, reach) else {
        return if inside { 1.0 } else { 0.0 };
    };
    // Outward direction at the closest point: along the line to the sample,
    // or, for a sample on the surface itself, the triangle's own normal.
    let away = sample - closest.point;
    let outward = if closest.distance > 1e-9 * edge {
        away / closest.distance * if inside { -1.0 } else { 1.0 }
    } else {
        let [a, b, c] = mesh.triangle(closest.triangle);
        match (b - a).cross(&(c - a)).try_normalize(0.0) {
            Some(normal) => normal,
            None => return 0.5,
        }
    };
    // Inside is where outward · (x − closest point) < 0.
    cube_fraction(&outward, -outward.dot(&away) / edge)
}

/// The cube of the bounding grid that holds `point`, and the point's
/// position in it. A point on a face shared by two cubes goes to the fuller
/// one, so that a vertex lying on a lattice plane does not call an empty
/// cube into the lattice.
fn locate(
    origin: &Vector3<f64>,
    spacing: f64,
    cells_per_axis: &[usize; 3],
    fills: &[f64],
    point: &Vector3<f64>,
) -> ([usize; 3], Vector3<f64>) {
    let [nx, ny, _] = *cells_per_axis;
    locate_with(
        origin,
        spacing,
        cells_per_axis,
        &|grid: [usize; 3]| fills[grid[0] + nx * (grid[1] + ny * grid[2])],
        point,
    )
}

fn locate_with(
    origin: &Vector3<f64>,
    spacing: f64,
    cells_per_axis: &[usize; 3],
    fill_at: &dyn Fn([usize; 3]) -> f64,
    point: &Vector3<f64>,
) -> ([usize; 3], Vector3<f64>) {
    // Along each axis: the cube the point falls in, and the neighbour it
    // touches when it lies on a face.
    let mut choices = [[(0_usize, 0.0_f64); 2]; 3];
    let mut counts = [1_usize; 3];
    for axis in 0..3 {
        let last = cells_per_axis[axis] - 1;
        let along = (point[axis] - origin[axis]) / spacing;
        let cube = (along.floor().max(0.0) as usize).min(last);
        let local = (along - cube as f64).clamp(0.0, 1.0);
        choices[axis][0] = (cube, local);
        if local < FACE_TOLERANCE && cube > 0 {
            choices[axis][1] = (cube - 1, 1.0);
            counts[axis] = 2;
        } else if local > 1.0 - FACE_TOLERANCE && cube < last {
            choices[axis][1] = (cube + 1, 0.0);
            counts[axis] = 2;
        }
    }
    let mut best = (
        [choices[0][0].0, choices[1][0].0, choices[2][0].0],
        Vector3::new(choices[0][0].1, choices[1][0].1, choices[2][0].1),
    );
    let mut best_fill = fill_at(best.0);
    for c in 0..counts[2] {
        for b in 0..counts[1] {
            for a in 0..counts[0] {
                let grid = [choices[0][a].0, choices[1][b].0, choices[2][c].0];
                let fill = fill_at(grid);
                if fill > best_fill {
                    best_fill = fill;
                    best = (
                        grid,
                        Vector3::new(choices[0][a].1, choices[1][b].1, choices[2][c].1),
                    );
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trilinear_weights_sum_to_one_and_pick_out_the_corners() {
        let local = Vector3::new(0.3, 0.6, 0.9);
        let weights = trilinear_weights(&local);
        assert!((weights.iter().sum::<f64>() - 1.0).abs() < 1e-15);
        // The weights reproduce the point from the corners of the unit cube.
        let mut point = Vector3::zeros();
        for (corner, weight) in weights.iter().enumerate() {
            let position = Vector3::new(
                (corner & 1) as f64,
                ((corner >> 1) & 1) as f64,
                ((corner >> 2) & 1) as f64,
            );
            point += position * *weight;
        }
        assert!((point - local).norm() < 1e-15);
        assert_eq!(trilinear_weights(&Vector3::new(1.0, 0.0, 1.0))[5], 1.0);
    }

    #[test]
    fn trilinear_gradients_are_the_derivatives_of_the_weights() {
        let local = Vector3::new(0.3, 0.6, 0.9);
        let exact = trilinear_gradients(&local);
        let step = 1e-6;
        for axis in 0..3 {
            let (mut plus, mut minus) = (local, local);
            plus[axis] += step;
            minus[axis] -= step;
            let (high, low) = (trilinear_weights(&plus), trilinear_weights(&minus));
            for corner in 0..8 {
                let numeric = (high[corner] - low[corner]) / (2.0 * step);
                assert!((numeric - exact[corner][axis]).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn cube_fraction_matches_a_count_of_points_in_the_cube() {
        // Compare with the share of a 60³ array of points in the unit cube
        // that satisfy the inequality; the array resolves the fraction to
        // about one layer of points, 1/60.
        let count = 60;
        let normals = [
            Vector3::new(0.0, 0.0, 1.0),
            Vector3::new(0.0, -2.0, 0.0),
            Vector3::new(1.0, 1.0, 0.0),
            Vector3::new(0.3, -0.5, 0.8),
            Vector3::new(1.0, 1.0, 1.0),
            Vector3::new(0.7, 1e-9, -0.2),
        ];
        for normal in normals {
            for offset in [-1.2, -0.4, -0.1, 0.0, 0.05, 0.3, 0.9] {
                let mut below = 0;
                for k in 0..count {
                    for j in 0..count {
                        for i in 0..count {
                            let x = Vector3::new(
                                (f64::from(i) + 0.5) / f64::from(count) - 0.5,
                                (f64::from(j) + 0.5) / f64::from(count) - 0.5,
                                (f64::from(k) + 0.5) / f64::from(count) - 0.5,
                            );
                            if normal.dot(&x) < offset {
                                below += 1;
                            }
                        }
                    }
                }
                let counted = f64::from(below) / f64::from(count * count * count);
                let exact = cube_fraction(&normal, offset);
                assert!(
                    (exact - counted).abs() < 1.0 / f64::from(count),
                    "normal {normal:?}, offset {offset}: {exact} against {counted}"
                );
            }
        }
        // Exact cases: a plane through the centre halves the cube whatever
        // its direction, and a plane square to an axis cuts in proportion.
        assert!((cube_fraction(&Vector3::new(0.3, -0.5, 0.8), 0.0) - 0.5).abs() < 1e-15);
        assert!((cube_fraction(&Vector3::new(0.0, 3.0, 0.0), 0.6) - 0.7).abs() < 1e-15);
        assert_eq!(cube_fraction(&Vector3::zeros(), 0.3), 0.5);
        // A corner cut off by the plane x + y + z = −3/2 + 0.3 is a pyramid
        // of volume 0.3³/6.
        let corner = cube_fraction(&Vector3::new(1.0, 1.0, 1.0), -1.2);
        assert!((corner - 0.3_f64.powi(3) / 6.0).abs() < 1e-15);
    }

    /// The corner tetrahedron `x, y, z ≥ 0`, `x + y + z ≤ size`, outward.
    fn corner_tetrahedron(size: f64) -> Result<TriangleMesh, Box<dyn std::error::Error>> {
        let vertices = vec![
            Vector3::zeros(),
            Vector3::new(size, 0.0, 0.0),
            Vector3::new(0.0, size, 0.0),
            Vector3::new(0.0, 0.0, size),
        ];
        Ok(TriangleMesh::new(
            vertices,
            vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
        )?)
    }

    #[test]
    fn exact_fills_hold_the_surfaces_volume_and_leave_empty_cubes_out(
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Lane F1. On a 2 × 2 × 2 grid the tetrahedron meets four cubes;
        // the other four touch it only at a point or along an edge, hold no
        // tissue, and must not be in the lattice. The vertices on the far
        // faces of the grid go to the cubes that hold tissue.
        let size = 0.02;
        let mesh = corner_tetrahedron(size)?;
        let exact = Lattice::from_surface(&mesh, &LatticeSettings::exact(0.5 * size))?;
        assert_eq!(exact.fill_method(), CubeFill::Exact);
        let mut kept: Vec<[usize; 3]> = exact.cells().iter().map(|cell| cell.index).collect();
        kept.sort_unstable();
        assert_eq!(kept, vec![[0, 0, 0], [0, 0, 1], [0, 1, 0], [1, 0, 0]]);
        let volume = size.powi(3) / 6.0;
        assert!((exact.filled_volume() / volume - 1.0).abs() < 1e-12);
        // Each corner cube beyond the first holds the corner tetrahedron of
        // its own edge: a sixth of the cube.
        for cell in exact.cells() {
            if cell.index != [0, 0, 0] {
                assert!((cell.fill - 1.0 / 6.0).abs() < 1e-14, "{cell:?}");
            }
        }
        exact.embed_surface(&mesh)?;
        Ok(())
    }

    #[test]
    fn exact_eighths_give_each_cut_cubes_tissue_its_place() -> Result<(), Box<dyn std::error::Error>>
    {
        // Lane F1: the eighths are found exactly too, on the grid of half
        // the spacing. The shares average to one in every cube.
        let size = 0.02;
        let mesh = corner_tetrahedron(size)?;
        let lattice = Lattice::from_surface(&mesh, &LatticeSettings::exact(0.013))?;
        let shares = lattice.material_shares(&mesh)?;
        for (cell, share) in lattice.cells().iter().zip(&shares) {
            let mean = share.iter().sum::<f64>() / 8.0;
            assert!((mean - 1.0).abs() < 1e-12, "{cell:?}: {share:?}");
        }
        // The cube at the origin is cut by the slanted face: its eighth at
        // the origin is whole, so its share is the largest.
        let first = lattice.cell_at([0, 0, 0]).ok_or("no first cube")?;
        let largest = shares[first].iter().copied().fold(f64::MIN, f64::max);
        assert_eq!(shares[first][0], largest);
        Ok(())
    }

    #[test]
    fn a_length_of_whole_spacings_gains_no_empty_layer() {
        assert_eq!(cubes_along(0.03, 0.01), 3);
        assert_eq!(cubes_along(0.030_000_001, 0.01), 4);
        assert_eq!(cubes_along(0.0, 0.01), 1);
    }
}
