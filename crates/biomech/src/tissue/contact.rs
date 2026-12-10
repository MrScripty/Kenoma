//! Contact: keeping the surface of a body out of a rigid obstacle, and out
//! of another deformable body.
//!
//! The points that can touch are the points of the body's surface embedded
//! in its lattice ([`super::lattice::EmbeddedSurface`]). The obstacle is a
//! signed distance sampled on a grid ([`SignedDistanceGrid`]) in the
//! obstacle's own frame, placed in the world by a rotation and a
//! translation. A surface point at signed distance `φ` from the obstacle
//! stores the energy
//!
//! ```text
//! E = ½ k A d²,   d = max(0, −φ − offset)
//! ```
//!
//! with `d` the depth of penetration, `A` the area of surface the point
//! stands for and `k` the penalty stiffness (pressure per metre of
//! penetration). The force on the point is `k A d ∇φ`: along the outward
//! normal of the obstacle, so the contact is frictionless. It is shared
//! among the eight corners of the cube that holds the point in proportion
//! to the point's trilinear weights, and the stiffness likewise.
//!
//! This is the scheme of McAdams et al. (2011), *Efficient elasticity for
//! character skinning with contact and collisions*, ACM Trans. Graph. 30(4),
//! section 7: collision proxies embedded in the lattice, a level set queried
//! at each proxy for rigid objects, a penalty that depends on penetration
//! depth and outward normal, and forces distributed trilinearly to the
//! cell's vertices. It differs in taking the depth and the normal directly
//! from the distance grid (the paper attaches a zero-length spring to the
//! closest surface point), which makes the force the exact derivative of an
//! energy; and both first and second derivatives of that energy are used.
//!
//! # Exactness
//!
//! The grid's value between nodes is trilinear, and so are the derivatives
//! used here: the force is the exact gradient of the energy and the
//! stiffness its exact Hessian, `k A (∇φ ∇φᵀ + (φ + offset) ∇∇φ)` where the
//! point penetrates. The gradient of a trilinear interpolant jumps a little
//! from one grid cell to the next, so the energy has kinks in its second
//! derivative there, and the contact switches on at `d = 0` with a jump in
//! stiffness; Newton's method copes with both through its line search.
//!
//! # What is tested, and what that leaves unguarded
//!
//! Only the contact points are tested: a point that lies in the other body
//! is pushed out, and nothing else is looked at. With the surface's
//! vertices as the only points ([`ContactSurface::new`]) two things follow.
//! A vertex that lies on the other body's surface (as the end rings of two
//! cylinders lie on each other's flat ends) is on that body, not in it, and
//! carries no force. And the surface between two vertices can lie inside
//! the other body while both vertices are out of it. In
//! `tests/tissue_contact_overlap.rs` two cylinders with vertices one cube
//! (2.5 mm) apart overlap by 0.25 mm beside their ends while the contact
//! finds 11 of the 15 vertices that are inside and reports a deepest
//! penetration of 0.012 mm.
//!
//! [`ContactSurface::with_triangle_centres`] adds a point at the centre of
//! every triangle; in the same scene the surfaces then overlap by 0.023 mm
//! and the contact reports 0.023 mm. The depth a contact reports is in any
//! case its own account, of the points it found; the overlap of two
//! deformed surfaces is measured independently by [`super::overlap`].
//!
//! # A smoother distance for deep contact
//!
//! Across a face between two cells of the grid the trilinear interpolant
//! keeps its value but not its slope along the face's normal. The contact
//! force is the depth times that slope, so wherever a point penetrates
//! deeply the force jumps as the point crosses from one cell to the next,
//! by the contact force times the change in the slope's direction. A
//! minimum of the energy can then lie on such a face with unbalanced force
//! on both sides, and no search can bring the imbalance below the size of
//! the jump. For shallow contact the jumps are far below any tolerance; for
//! a tendon pulled over the edge of a bone, with tens of newtons on a few
//! points a millimetre deep, they are tenths of a newton.
//!
//! [`Smooth`] wraps either kind of contact and reads the distance through
//! [`smooth_interpolant`] instead: the quadratic B-spline through the grid's
//! values, whose slope is continuous everywhere. It reproduces a flat
//! surface exactly and rounds a curved one off by about `h² / (8 R)` (grid
//! spacing `h`, radius of curvature `R`): 0.03 mm for a 1.5 mm grid on a
//! surface of radius 10 mm. Between two bodies it removes the jumps of the
//! reference distance; the smaller jumps where a point passes from one cube
//! of the other body to the next remain.
//!
//! The grid must reach as far as the body can penetrate. Outside the grid a
//! point is taken not to touch. If the grid was built with a narrow band,
//! distances deeper than the band are clamped: the energy there stops
//! growing and its gradient vanishes, so the band must be wider than the
//! deepest overlap expected.
//!
//! # Overlap in the starting shape
//!
//! An atlas may draw a muscle a few millimetres inside a bone. Switching
//! contact on at full strength in such a shape throws the surface out in one
//! step. The `offset` moves the obstacle's surface inwards by that amount:
//! start with the offset equal to the deepest overlap
//! ([`ObstacleContact::deepest_penetration`]), so that nothing touches, and
//! reduce it to zero over several solves.
//!
//! # A penetration that does not grow with the pressure
//!
//! A penalty lets a point sink by `p / k` under a pressure `p`. Where the
//! lattice cannot follow the bone (a tendon cube of 8 mm laid over a bony
//! ridge), the whole load of a cube can come to rest on the two or three
//! points over the ridge, and their pressure is several times what the
//! penalty was sized for: on the arm's bodies 3 to 4 MPa against 1 MPa, so
//! 1.4 mm deep. A stiffer penalty only moves the problem: four times the
//! stiffness took the deepest point from 1.36 to 0.83 mm, because the load
//! gathered on still fewer points (`biomech_arm/tests/tissue_muscles.rs`,
//! `measure_where_contact_points_enter_bone`). [`Augmented`] gives each
//! point a pressure `λ` of its own, the multiplier of the augmented
//! Lagrangian method (Simo and Laursen 1992, `simo-laursen-1992`): the point
//! pushes with `max(0, λ − k g)` and stores
//! `A (max(0, λ − k g)² − λ²) / (2k)`, whose derivative that is; with no
//! multiplier this is the penalty above. After a balance, setting each `λ`
//! to the pressure its point pushed with and seeking the balance again
//! leaves the point less deep each time, whatever the pressure
//! ([`super::coupled::Augmentation`] does this between solves;
//! `tests/tissue_contact.rs` measures the fall).

//!
//! # Two deformable bodies
//!
//! A deformable body has no fixed distance field. Following McAdams et al.
//! (section 7, "Self-collision penetration depth evaluation"), a surface
//! point of body A is tested against body B by finding the deformed cube of
//! B's lattice that contains it, pulling the point back through that cube to
//! B's reference shape, and reading there the signed distance to B's
//! reference surface, `φ₀`, which is computed once. The same penalty energy
//! is then used with `φ = φ₀(X)`, `X` being the pulled-back point
//! ([`BodyContact`]).
//!
//! `X` depends on where A's point is and on where the eight corners of B's
//! cube are. Moving A's point by `u` at fixed corners, or the corners so
//! that the cube's material under the point moves by `−u`, changes `X` by
//! the same amount; so the force on A's point is `−k A d ∇ₓφ` and the
//! corners of B's cube receive exactly the opposite force, shared by the
//! trilinear weights of the point within the cube. Action equals reaction
//! and no net moment is created, to rounding. The stiffness is again the
//! exact second derivative of the energy, including the terms from the
//! cube's changing shape.
//!
//! Differences from the paper: the pull-back inverts the cube's trilinear
//! map exactly (Newton's method) where the paper cuts the cube into
//! tetrahedra; the depth is `−φ₀(X)`, measured in B's reference shape,
//! where the paper measures to the deformed position of the closest
//! reference surface point; and a body is not tested against itself. To
//! treat two bodies alike, add one [`BodyContact`] for A's points against B
//! and one for B's points against A.
//!
//! The energy is continuous as a point passes from one cube of B to the
//! next, but its gradient has a small jump there (the cubes deform
//! differently), as it has between cells of a distance grid.

use nalgebra::{Matrix3, Vector3};

use super::lattice::{trilinear_gradients, trilinear_weights, EmbeddedSurface, Lattice};
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;
use crate::geometry::sdf::SignedDistanceGrid;

/// Largest penetration, as a fraction of the lattice spacing, that
/// [`ContactSettings::for_pressure`] allows at the pressure it is given. A
/// twentieth of a cube is well below what the lattice resolves of the
/// surface, while keeping the penalty within a few hundred times the
/// tissue's own stiffness per node, which the direct solver handles without
/// loss of accuracy.
pub const DEFAULT_PENETRATION_FRACTION: f64 = 0.05;

/// How hard contact pushes back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactSettings {
    /// Penalty stiffness `k`: contact pressure per metre of penetration, in
    /// pascals per metre.
    pub stiffness: f64,
    /// Depth of overlap that is tolerated without force, in metres; see the
    /// module description. Zero for full contact.
    pub offset: f64,
}

impl ContactSettings {
    /// A penalty under which a contact pressure of `pressure` pascals
    /// penetrates by [`DEFAULT_PENETRATION_FRACTION`] of the lattice spacing
    /// `spacing`, with no offset. Give the largest contact pressure expected.
    pub fn for_pressure(pressure: f64, spacing: f64) -> Self {
        Self {
            stiffness: pressure / (DEFAULT_PENETRATION_FRACTION * spacing),
            offset: 0.0,
        }
    }

    /// The same penalty with a different offset.
    pub fn with_offset(self, offset: f64) -> Self {
        Self { offset, ..self }
    }
}

/// A point of a body's surface and the nodes that carry it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactPoint {
    /// The eight corners of the cube that holds the point, in the system's
    /// node numbering.
    pub nodes: [usize; 8],
    /// Share of each corner in the point's position.
    pub weights: [f64; 8],
    /// Reference area of surface the point stands for, in square metres.
    pub area: f64,
}

impl ContactPoint {
    /// Where the point is when the system's nodes are at `x`.
    pub fn position(&self, x: &[Vector3<f64>]) -> Vector3<f64> {
        let mut position = Vector3::zeros();
        for (node, weight) in self.nodes.iter().zip(&self.weights) {
            position += x[*node] * *weight;
        }
        position
    }
}

/// The surface points of one body that can touch something.
#[derive(Clone, Debug, PartialEq)]
pub struct ContactSurface {
    pub points: Vec<ContactPoint>,
}

impl ContactSurface {
    /// The embedded surface of a body on `lattice` whose first node is node
    /// `node_offset` of the system ([`super::system::System::add_body`]).
    pub fn new(lattice: &Lattice, surface: &EmbeddedSurface, node_offset: usize) -> Self {
        let points = surface
            .points
            .iter()
            .zip(&surface.areas)
            .map(|(point, &area)| ContactPoint {
                nodes: lattice.cells()[point.cell]
                    .nodes
                    .map(|node| node + node_offset),
                weights: point.weights(),
                area,
            })
            .collect();
        Self { points }
    }
}

impl ContactSurface {
    /// As [`Self::new`], with one more point at the centre of every
    /// triangle of the surface; returns the surface and, for each added
    /// point, the three vertices of its triangle.
    ///
    /// The vertices alone guard the surface only where they are: where they
    /// are as far apart as the lattice's cubes, the surface between a
    /// vertex that is not inside the other body and its neighbour can lie
    /// well inside it (0.25 mm in `tests/tissue_contact_overlap.rs`, beside
    /// the rims of two cylinders whose end vertices lie on each other's
    /// flat ends, where a vertex is on the other body, not in it). A centre
    /// takes half of its triangle's area and the three vertices share the
    /// other half, so the whole area is unchanged. A centre that lies in no
    /// cube of the lattice (a chord across a concave corner) is left out
    /// and its triangle's area stays with the vertices.
    pub fn with_triangle_centres(
        lattice: &Lattice,
        surface: &EmbeddedSurface,
        triangles: &[[u32; 3]],
        node_offset: usize,
    ) -> (Self, Vec<[u32; 3]>) {
        let mut dense = Self::new(lattice, surface, node_offset);
        let reference: Vec<Vector3<f64>> = surface
            .points
            .iter()
            .map(|point| lattice.position(point, lattice.nodes()))
            .collect();
        let mut owners = Vec::new();
        for corners in triangles {
            let [a, b, c] = corners.map(|corner| corner as usize);
            let (Some(pa), Some(pb), Some(pc)) =
                (reference.get(a), reference.get(b), reference.get(c))
            else {
                continue;
            };
            let Some(place) = lattice.embed(&((pa + pb + pc) / 3.0)) else {
                continue;
            };
            let area = 0.5 * (pb - pa).cross(&(pc - pa)).norm();
            for corner in [a, b, c] {
                dense.points[corner].area -= area / 6.0;
            }
            dense.points.push(ContactPoint {
                nodes: lattice.cells()[place.cell]
                    .nodes
                    .map(|node| node + node_offset),
                weights: place.weights(),
                area: 0.5 * area,
            });
            owners.push(*corners);
        }
        (dense, owners)
    }
}

/// A rigid obstacle: a signed distance in the obstacle's own frame, and
/// where that frame is. A point `p` of the obstacle's frame is at
/// `rotation · p + translation` in the world.
#[derive(Clone, Copy, Debug)]
pub struct RigidObstacle<'a> {
    pub distance: &'a SignedDistanceGrid,
    pub rotation: Matrix3<f64>,
    pub translation: Vector3<f64>,
}

impl<'a> RigidObstacle<'a> {
    /// An obstacle whose frame is the world's.
    pub fn fixed(distance: &'a SignedDistanceGrid) -> Self {
        Self {
            distance,
            rotation: Matrix3::identity(),
            translation: Vector3::zeros(),
        }
    }

    /// Signed distance from the obstacle at the world point `point`, with
    /// its gradient and second derivative in world coordinates; `None`
    /// outside the grid.
    pub fn distance_at(&self, point: &Vector3<f64>) -> Option<(f64, Vector3<f64>, Matrix3<f64>)> {
        self.distance_as(point, false)
    }

    /// As [`Self::distance_at`], read through [`smooth_interpolant`].
    pub fn smooth_distance_at(
        &self,
        point: &Vector3<f64>,
    ) -> Option<(f64, Vector3<f64>, Matrix3<f64>)> {
        self.distance_as(point, true)
    }

    fn distance_as(
        &self,
        point: &Vector3<f64>,
        smooth: bool,
    ) -> Option<(f64, Vector3<f64>, Matrix3<f64>)> {
        let local = self.rotation.transpose() * (point - self.translation);
        let (value, gradient, hessian) = distance_in(self.distance, &local, smooth)?;
        Some((
            value,
            self.rotation * gradient,
            self.rotation * hessian * self.rotation.transpose(),
        ))
    }
}

/// Value, gradient and second derivative of the grid's trilinear
/// interpolant at `point` (grid frame), or `None` outside the grid. The
/// value and gradient are those of [`SignedDistanceGrid::sample`] and
/// [`SignedDistanceGrid::gradient`]; the second derivative has only its
/// mixed terms, a trilinear function being linear along each axis.
pub fn interpolant(
    grid: &SignedDistanceGrid,
    point: &Vector3<f64>,
) -> Option<(f64, Vector3<f64>, Matrix3<f64>)> {
    if !grid.contains(point) {
        return None;
    }
    let h = grid.spacing();
    let mut corner = [0; 3];
    let mut local = Vector3::zeros();
    for axis in 0..3 {
        let last_cell = grid.dimensions()[axis].checked_sub(2)?;
        let along = (point[axis] - grid.origin()[axis]) / h;
        corner[axis] = (along.floor().max(0.0) as usize).min(last_cell);
        local[axis] = along - corner[axis] as f64;
    }
    let weights = trilinear_weights(&local);
    let slopes = trilinear_gradients(&local);
    let mut value = 0.0;
    let mut gradient = Vector3::zeros();
    let mut hessian = Matrix3::zeros();
    for n in 0..8 {
        let bit = |axis: usize| (n >> axis) & 1;
        let node_value =
            grid.node_value([corner[0] + bit(0), corner[1] + bit(1), corner[2] + bit(2)]);
        value += weights[n] * node_value;
        gradient += slopes[n] * (node_value / h);
        // ∂²N/∂a∂b = (±1)(±1) × the factor of the third axis.
        let sign = |axis: usize| if bit(axis) == 1 { 1.0 } else { -1.0 };
        let factor = |axis: usize| {
            if bit(axis) == 1 {
                local[axis]
            } else {
                1.0 - local[axis]
            }
        };
        for (a, b, c) in [(0, 1, 2), (0, 2, 1), (1, 2, 0)] {
            let mixed = sign(a) * sign(b) * factor(c) * node_value / (h * h);
            hessian[(a, b)] += mixed;
            hessian[(b, a)] += mixed;
        }
    }
    Some((value, gradient, hessian))
}

/// Value, gradient and second derivative at `point` (grid frame) of the
/// quadratic B-spline through the grid's node values, or `None` within half
/// a cell of the grid's boundary and beyond. Along each axis the three
/// nearest nodes are weighted by `½(½ − t)²`, `¾ − t²` and `½(½ + t)²`,
/// with `t` the distance from the middle one in grid spacings. The value
/// and gradient are continuous everywhere; the second derivative is
/// constant within each cell-sized box around a node.
pub fn smooth_interpolant(
    grid: &SignedDistanceGrid,
    point: &Vector3<f64>,
) -> Option<(f64, Vector3<f64>, Matrix3<f64>)> {
    let h = grid.spacing();
    let mut middle = [0_usize; 3];
    // Weights of the three nodes along each axis, with their first and
    // second derivatives with respect to position.
    let mut weights = [[0.0; 3]; 3];
    let mut slopes = [[0.0; 3]; 3];
    let curvatures = [1.0 / (h * h), -2.0 / (h * h), 1.0 / (h * h)];
    for axis in 0..3 {
        let last = grid.dimensions()[axis].checked_sub(1)?;
        let along = (point[axis] - grid.origin()[axis]) / h;
        // NaN fails this test and is refused with everything outside.
        if !(along >= 0.5 && along <= last as f64 - 0.5) {
            return None;
        }
        let nearest = (along.round() as usize).clamp(1, last.checked_sub(1)?);
        let t = along - nearest as f64;
        middle[axis] = nearest;
        weights[axis] = [
            0.5 * (0.5 - t) * (0.5 - t),
            0.75 - t * t,
            0.5 * (0.5 + t) * (0.5 + t),
        ];
        slopes[axis] = [-(0.5 - t) / h, -2.0 * t / h, (0.5 + t) / h];
    }
    let mut value = 0.0;
    let mut gradient = Vector3::zeros();
    let mut hessian = Matrix3::zeros();
    for c in 0..3 {
        for b in 0..3 {
            for a in 0..3 {
                let node_value =
                    grid.node_value([middle[0] + a - 1, middle[1] + b - 1, middle[2] + c - 1]);
                let (wx, wy, wz) = (weights[0][a], weights[1][b], weights[2][c]);
                let (sx, sy, sz) = (slopes[0][a], slopes[1][b], slopes[2][c]);
                value += wx * wy * wz * node_value;
                gradient += Vector3::new(sx * wy * wz, wx * sy * wz, wx * wy * sz) * node_value;
                hessian[(0, 0)] += curvatures[a] * wy * wz * node_value;
                hessian[(1, 1)] += wx * curvatures[b] * wz * node_value;
                hessian[(2, 2)] += wx * wy * curvatures[c] * node_value;
                let (xy, xz, yz) = (sx * sy * wz, sx * wy * sz, wx * sy * sz);
                hessian[(0, 1)] += xy * node_value;
                hessian[(1, 0)] += xy * node_value;
                hessian[(0, 2)] += xz * node_value;
                hessian[(2, 0)] += xz * node_value;
                hessian[(1, 2)] += yz * node_value;
                hessian[(2, 1)] += yz * node_value;
            }
        }
    }
    Some((value, gradient, hessian))
}

/// The distance read from `grid` at `point`: by [`smooth_interpolant`] when
/// `smooth`, by [`interpolant`] otherwise.
fn distance_in(
    grid: &SignedDistanceGrid,
    point: &Vector3<f64>,
    smooth: bool,
) -> Option<(f64, Vector3<f64>, Matrix3<f64>)> {
    if smooth {
        smooth_interpolant(grid, point)
    } else {
        interpolant(grid, point)
    }
}

/// A contact whose distance is read through [`smooth_interpolant`]; see the
/// module description. Wrap an [`ObstacleContact`] or a [`BodyContact`].
#[derive(Clone, Debug)]
pub struct Smooth<T>(pub T);

/// What a body does to an obstacle it touches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObstacleLoad {
    /// Total force the body exerts on the obstacle, in newtons, in world
    /// coordinates.
    pub force: Vector3<f64>,
    /// Total moment of those forces about `about`, in newton metres.
    pub moment: Vector3<f64>,
    /// The point the moment is taken about: the origin of the obstacle's
    /// frame, in world coordinates.
    pub about: Vector3<f64>,
    /// Deepest penetration of any surface point beyond the offset, in metres.
    pub deepest: f64,
    /// Number of surface points that penetrate.
    pub touching: usize,
}

/// Penalty contact between the surface points of a body and a rigid
/// obstacle; see the module description. An [`EnergyTerm`] of a
/// [`super::system::System`].
#[derive(Clone, Debug)]
pub struct ObstacleContact<'a> {
    pub surface: &'a ContactSurface,
    pub obstacle: RigidObstacle<'a>,
    pub settings: ContactSettings,
}

impl ObstacleContact<'_> {
    /// Signed gap `φ + offset` of each surface point (negative where it
    /// penetrates), with the gradient and second derivative of `φ`; `None`
    /// for a point outside the obstacle's grid.
    pub(super) fn gap(
        &self,
        point: &ContactPoint,
        x: &[Vector3<f64>],
        smooth: bool,
    ) -> Option<(f64, Vector3<f64>, Matrix3<f64>)> {
        let (value, gradient, hessian) = self.obstacle.distance_as(&point.position(x), smooth)?;
        Some((value + self.settings.offset, gradient, hessian))
    }

    /// The force and moment the body exerts on the obstacle when the
    /// system's nodes are at `x`: equal and opposite to the contact forces
    /// on the body's surface points.
    pub fn load(&self, x: &[Vector3<f64>]) -> ObstacleLoad {
        self.load_as(x, false, &[])
    }

    fn load_as(&self, x: &[Vector3<f64>], smooth: bool, multipliers: &[f64]) -> ObstacleLoad {
        let about = self.obstacle.translation;
        let mut load = ObstacleLoad {
            force: Vector3::zeros(),
            moment: Vector3::zeros(),
            about,
            deepest: 0.0,
            touching: 0,
        };
        for (index, point) in self.surface.points.iter().enumerate() {
            let Some((gap, gradient, _)) = self.gap(point, x, smooth) else {
                continue;
            };
            let pressure = contact_pressure(
                multipliers.get(index).copied().unwrap_or(0.0),
                self.settings.stiffness,
                gap,
            );
            if pressure > 0.0 {
                // Force on the obstacle: minus the force on the point.
                let force = gradient * (-pressure * point.area);
                load.force += force;
                load.moment += (point.position(x) - about).cross(&force);
            }
            if gap < 0.0 {
                load.deepest = load.deepest.max(-gap);
                load.touching += 1;
            }
        }
        load
    }

    /// Deepest penetration of any surface point into the obstacle itself
    /// (ignoring the offset), in metres: the offset to start from when the
    /// starting shape overlaps the obstacle.
    pub fn deepest_penetration(&self, x: &[Vector3<f64>]) -> f64 {
        self.deepest_penetration_as(x, false)
    }

    fn deepest_penetration_as(&self, x: &[Vector3<f64>], smooth: bool) -> f64 {
        self.surface
            .points
            .iter()
            .filter_map(|point| self.gap(point, x, smooth))
            .map(|(gap, _, _)| self.settings.offset - gap)
            .fold(0.0, f64::max)
    }
}

impl ObstacleContact<'_> {
    #[allow(clippy::too_many_arguments)]
    fn accumulate_as(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
        smooth: bool,
        multipliers: &[f64],
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        let k = self.settings.stiffness;
        if let Some(&node) = self
            .surface
            .points
            .iter()
            .flat_map(|point| &point.nodes)
            .find(|&&node| node >= x.len())
        {
            return Err(SolidError::WrongLength {
                expected: node + 1,
                found: x.len(),
            });
        }
        // Each point's gap is found apart from the others (on several
        // threads with the `parallel` feature); the points are then added
        // in their order, so every sum is the same bit for bit either way.
        let gap = |point: &ContactPoint| self.gap(point, x, smooth);
        #[cfg(feature = "parallel")]
        let gaps: Vec<Option<Gap>> = {
            use rayon::prelude::*;
            self.surface
                .points
                .par_iter()
                .with_min_len(POINTS_PER_TASK)
                .map(gap)
                .collect()
        };
        #[cfg(not(feature = "parallel"))]
        let gaps: Vec<Option<Gap>> = self.surface.points.iter().map(gap).collect();
        for ((index, point), found) in self.surface.points.iter().enumerate().zip(gaps) {
            let multiplier = multipliers.get(index).copied().unwrap_or(0.0);
            let Some((gap, normal, bend)) = found else {
                // Outside the grid nothing touches; a multiplier still
                // contributes its constant (see [`Augmented`]).
                energy -= 0.5 * point.area * multiplier * multiplier / k;
                continue;
            };
            let pressure = contact_pressure(multiplier, k, gap);
            energy += 0.5 * point.area * (pressure * pressure - multiplier * multiplier) / k;
            if pressure <= 0.0 {
                continue;
            }
            let pull = normal * (-pressure * point.area);
            for (node, weight) in point.nodes.iter().zip(&point.weights) {
                gradient[*node] += pull * *weight;
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                let mut block = normal * normal.transpose() * (k * point.area);
                if curvature == Curvature::Exact {
                    block -= bend * (pressure * point.area);
                }
                for (row, row_weight) in point.nodes.iter().zip(&point.weights) {
                    for (column, column_weight) in point.nodes.iter().zip(&point.weights) {
                        matrix.add(*row, *column, &(block * (row_weight * column_weight)));
                    }
                }
            }
        }
        Ok(energy)
    }
}

/// A contact point's gap beyond the offset, the distance's gradient and its
/// second derivative ([`ObstacleContact::gap`]).
type Gap = (f64, Vector3<f64>, Matrix3<f64>);

/// Contact points given to one task when their gaps are found on several
/// threads: a smooth distance takes a few microseconds.
#[cfg(feature = "parallel")]
const POINTS_PER_TASK: usize = 64;

impl EnergyTerm for ObstacleContact<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        self.accumulate_as(x, gradient, stiffness, curvature, false, &[])
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.surface
            .points
            .iter()
            .map(|point| point.nodes)
            .collect()
    }
}

impl Smooth<ObstacleContact<'_>> {
    /// As [`ObstacleContact::load`], with the smooth distance.
    pub fn load(&self, x: &[Vector3<f64>]) -> ObstacleLoad {
        self.0.load_as(x, true, &[])
    }

    /// As [`ObstacleContact::deepest_penetration`], with the smooth distance.
    pub fn deepest_penetration(&self, x: &[Vector3<f64>]) -> f64 {
        self.0.deepest_penetration_as(x, true)
    }
}

impl EnergyTerm for Smooth<ObstacleContact<'_>> {
    fn device_contact(&self) -> Option<super::system::DeviceContact<'_>> {
        Some(super::system::DeviceContact::Obstacle {
            contact: &self.0,
            multipliers: &[],
        })
    }

    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        self.0
            .accumulate_as(x, gradient, stiffness, curvature, true, &[])
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.0.couplings()
    }
}

/// Contact pressure at a point with multiplier `multiplier` (pascals),
/// penalty `stiffness` (pascals per metre) and signed gap `gap` (metres,
/// negative where the point penetrates): `max(0, λ − k g)`. With no
/// multiplier it is the penalty's `k d`.
pub fn contact_pressure(multiplier: f64, stiffness: f64, gap: f64) -> f64 {
    (multiplier - stiffness * gap).max(0.0)
}

/// A contact term whose penalty is augmented by a pressure at each surface
/// point: the augmented Lagrangian treatment of the contact constraint; see
/// the module description. `multipliers` holds one pressure per surface
/// point, in pascals; a point beyond its end has none.
#[derive(Clone, Debug)]
pub struct Augmented<'a, T> {
    pub contact: T,
    pub multipliers: &'a [f64],
}

impl Augmented<'_, Smooth<ObstacleContact<'_>>> {
    /// As [`ObstacleContact::load`], with the smooth distance and the
    /// multipliers.
    pub fn load(&self, x: &[Vector3<f64>]) -> ObstacleLoad {
        self.contact.0.load_as(x, true, self.multipliers)
    }

    /// As [`ObstacleContact::deepest_penetration`], with the smooth distance.
    pub fn deepest_penetration(&self, x: &[Vector3<f64>]) -> f64 {
        self.contact.0.deepest_penetration_as(x, true)
    }

    /// The signed gap of each surface point beyond the offset (negative
    /// where it penetrates), with the smooth distance; `None` for a point
    /// outside the obstacle's grid.
    pub fn gaps(&self, x: &[Vector3<f64>]) -> Vec<Option<f64>> {
        let gap = |point: &ContactPoint| self.contact.0.gap(point, x, true).map(|(gap, _, _)| gap);
        // Lane GPU8: each point apart (on several threads with the
        // `parallel` feature), in the points' order: the same list.
        #[cfg(feature = "parallel")]
        {
            use rayon::prelude::*;
            self.contact
                .0
                .surface
                .points
                .par_iter()
                .with_min_len(POINTS_PER_TASK)
                .map(gap)
                .collect()
        }
        #[cfg(not(feature = "parallel"))]
        {
            self.contact.0.surface.points.iter().map(gap).collect()
        }
    }

    /// The penalty stiffness, in pascals per metre.
    pub fn stiffness(&self) -> f64 {
        self.contact.0.settings.stiffness
    }
}

impl EnergyTerm for Augmented<'_, Smooth<ObstacleContact<'_>>> {
    fn device_contact(&self) -> Option<super::system::DeviceContact<'_>> {
        Some(super::system::DeviceContact::Obstacle {
            contact: &self.contact.0,
            multipliers: self.multipliers,
        })
    }

    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        self.contact
            .0
            .accumulate_as(x, gradient, stiffness, curvature, true, self.multipliers)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.contact.0.couplings()
    }
}

/// A point is taken to lie in a deformed cube when its position within the
/// cube is inside 0 to 1 along each axis by this margin, so that a point on
/// a face shared by two cubes, or on the lattice's outer faces, is not lost
/// to rounding.
const IN_CUBE_MARGIN: f64 = 1e-9;

/// Newton iterations allowed when inverting a cube's trilinear map; a cube
/// that is not badly distorted needs four or five.
const PULL_BACK_ITERATIONS: usize = 30;

/// The inversion has converged when the position within the cube changes by
/// less than this.
const PULL_BACK_TOLERANCE: f64 = 1e-13;

/// Edge of the search buckets, in lattice spacings: a deformed cube then
/// overlaps only a few buckets and a bucket holds only a few cubes.
const BUCKET_SPACINGS: f64 = 2.0;

/// A deformable body that the surface points of another body may not enter.
#[derive(Clone, Copy, Debug)]
pub struct BodyObstacle<'a> {
    /// The body's lattice.
    pub lattice: &'a Lattice,
    /// Index of the body's first node in the system's numbering.
    pub node_offset: usize,
    /// Signed distance to the body's surface in its reference shape, in the
    /// lattice's coordinates. It must cover the lattice's cubes: build it
    /// with a padding of at least one lattice spacing.
    pub distance: &'a SignedDistanceGrid,
}

/// The deformed cubes of a lattice sorted into buckets for point location.
struct CubeLocator {
    min: Vector3<f64>,
    bucket: f64,
    counts: [usize; 3],
    /// Start of each bucket's list in `cubes`.
    start: Vec<usize>,
    cubes: Vec<usize>,
}

impl CubeLocator {
    fn new(body: &BodyObstacle<'_>, x: &[Vector3<f64>]) -> Self {
        let bucket = BUCKET_SPACINGS * body.lattice.spacing();
        let count = body.lattice.nodes().len();
        let nodes = &x[body.node_offset..body.node_offset + count];
        let mut min = Vector3::repeat(f64::INFINITY);
        let mut max = Vector3::repeat(f64::NEG_INFINITY);
        for node in nodes {
            min = min.inf(node);
            max = max.sup(node);
        }
        let counts =
            [0, 1, 2].map(|axis| (((max[axis] - min[axis]) / bucket).floor() as usize) + 1);
        let mut locator = Self {
            min,
            bucket,
            counts,
            start: Vec::new(),
            cubes: Vec::new(),
        };
        // Buckets each cube's bounding box overlaps: count, then fill.
        let ranges: Vec<[[usize; 2]; 3]> = body
            .lattice
            .cells()
            .iter()
            .map(|cell| {
                let mut low = Vector3::repeat(f64::INFINITY);
                let mut high = Vector3::repeat(f64::NEG_INFINITY);
                for &node in &cell.nodes {
                    low = low.inf(&nodes[node]);
                    high = high.sup(&nodes[node]);
                }
                [0, 1, 2].map(|axis| {
                    [
                        locator.along(axis, low[axis]),
                        locator.along(axis, high[axis]),
                    ]
                })
            })
            .collect();
        let total = counts[0] * counts[1] * counts[2];
        let mut sizes = vec![0_usize; total];
        let each = |range: &[[usize; 2]; 3], visit: &mut dyn FnMut(usize)| {
            for k in range[2][0]..=range[2][1] {
                for j in range[1][0]..=range[1][1] {
                    for i in range[0][0]..=range[0][1] {
                        visit(i + counts[0] * (j + counts[1] * k));
                    }
                }
            }
        };
        for range in &ranges {
            each(range, &mut |slot| sizes[slot] += 1);
        }
        let mut start = Vec::with_capacity(total + 1);
        let mut running = 0;
        for size in &sizes {
            start.push(running);
            running += size;
        }
        start.push(running);
        let mut next = start.clone();
        let mut cubes = vec![0; running];
        for (cube, range) in ranges.iter().enumerate() {
            each(range, &mut |slot| {
                cubes[next[slot]] = cube;
                next[slot] += 1;
            });
        }
        locator.start = start;
        locator.cubes = cubes;
        locator
    }

    /// Index of the bucket that holds coordinate `value` along `axis`,
    /// clamped to the buckets that exist.
    fn along(&self, axis: usize, value: f64) -> usize {
        (((value - self.min[axis]) / self.bucket).floor().max(0.0) as usize)
            .min(self.counts[axis] - 1)
    }

    /// The cubes that may contain `point`: none if it lies outside the
    /// buckets altogether.
    fn candidates(&self, point: &Vector3<f64>) -> &[usize] {
        for axis in 0..3 {
            let along = (point[axis] - self.min[axis]) / self.bucket;
            if !(0.0..=self.counts[axis] as f64).contains(&along) {
                return &[];
            }
        }
        let slot = self.along(0, point.x)
            + self.counts[0] * (self.along(1, point.y) + self.counts[1] * self.along(2, point.z));
        &self.cubes[self.start[slot]..self.start[slot + 1]]
    }
}

/// Position within a deformed cube (0 to 1 along each axis) of the point
/// `target`, with the cube's Jacobian there, or `None` if the point is not
/// in the cube. `corners` are the cube's deformed corners.
fn pull_back(
    corners: &[Vector3<f64>; 8],
    target: &Vector3<f64>,
) -> Option<(Vector3<f64>, Matrix3<f64>)> {
    let mut local = Vector3::repeat(0.5);
    for _ in 0..PULL_BACK_ITERATIONS {
        let weights = trilinear_weights(&local);
        let slopes = trilinear_gradients(&local);
        let mut position = Vector3::zeros();
        let mut jacobian = Matrix3::zeros();
        for n in 0..8 {
            position += corners[n] * weights[n];
            jacobian += corners[n] * slopes[n].transpose();
        }
        let change = jacobian.try_inverse()? * (target - position);
        local += change;
        // Far outside the cube: not this one.
        if local.iter().any(|c| !(-1.0..=2.0).contains(c)) {
            return None;
        }
        if change.norm() < PULL_BACK_TOLERANCE {
            let inside = local
                .iter()
                .all(|c| (-IN_CUBE_MARGIN..=1.0 + IN_CUBE_MARGIN).contains(c));
            if !inside {
                return None;
            }
            // Jacobian at the converged position.
            let slopes = trilinear_gradients(&local);
            let mut jacobian = Matrix3::zeros();
            for n in 0..8 {
                jacobian += corners[n] * slopes[n].transpose();
            }
            return Some((local, jacobian));
        }
    }
    None
}

/// Second derivatives of the eight trilinear shape functions with respect
/// to the position within the cube (only mixed terms are non-zero).
fn trilinear_curvatures(local: &Vector3<f64>) -> [Matrix3<f64>; 8] {
    let mut out = [Matrix3::zeros(); 8];
    for (n, matrix) in out.iter_mut().enumerate() {
        let bit = |axis: usize| (n >> axis) & 1;
        let sign = |axis: usize| if bit(axis) == 1 { 1.0 } else { -1.0 };
        let factor = |axis: usize| {
            if bit(axis) == 1 {
                local[axis]
            } else {
                1.0 - local[axis]
            }
        };
        for (a, b, c) in [(0, 1, 2), (0, 2, 1), (1, 2, 0)] {
            let mixed = sign(a) * sign(b) * factor(c);
            matrix[(a, b)] = mixed;
            matrix[(b, a)] = mixed;
        }
    }
    out
}

/// One surface point of body A found inside body B.
struct Penetration {
    /// The sixteen nodes involved: the eight that carry A's point, then the
    /// eight corners of B's cube.
    nodes: [usize; 16],
    /// How much the pulled-back point moves, per unit motion of each node:
    /// A's weights, then minus the point's weights in B's cube.
    shares: [f64; 16],
    /// Signed gap `φ₀(X) + offset` (negative).
    gap: f64,
    /// Gradient of the gap with respect to the position of A's point.
    normal: Vector3<f64>,
    /// Second derivative of the gap with respect to the position of A's
    /// point at fixed corners of B's cube.
    bend: Matrix3<f64>,
    /// For each corner of B's cube, the spatial gradient of its shape
    /// function at the point.
    shape_gradients: [Vector3<f64>; 8],
}

/// What body A does to body B where they touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyLoad {
    /// Total force A's surface points exert on B, in newtons.
    pub force: Vector3<f64>,
    /// Deepest penetration of any of A's points into B beyond the offset,
    /// measured in B's reference shape, in metres.
    pub deepest: f64,
    /// Number of A's surface points inside B.
    pub touching: usize,
}

/// Penalty contact between the surface points of one deformable body and
/// the inside of another; see the module description. An [`EnergyTerm`] of
/// a [`super::system::System`] that holds both bodies.
#[derive(Clone, Debug)]
pub struct BodyContact<'a> {
    /// Surface points of the body that must stay out.
    pub surface: &'a ContactSurface,
    /// The body they must stay out of.
    pub other: BodyObstacle<'a>,
    pub settings: ContactSettings,
}

impl BodyContact<'_> {
    /// The surface points that are inside the other body in shape `x`.
    fn penetrations(
        &self,
        x: &[Vector3<f64>],
        smooth: bool,
    ) -> Result<Vec<(usize, Penetration)>, SolidError> {
        let lattice = self.other.lattice;
        let last = self.other.node_offset + lattice.nodes().len();
        let largest = self
            .surface
            .points
            .iter()
            .flat_map(|point| point.nodes)
            .max()
            .map_or(last, |node| (node + 1).max(last));
        if x.len() < largest {
            return Err(SolidError::WrongLength {
                expected: largest,
                found: x.len(),
            });
        }
        let h = lattice.spacing();
        let locator = CubeLocator::new(&self.other, x);
        let mut found = Vec::new();
        for (index, point) in self.surface.points.iter().enumerate() {
            let position = point.position(x);
            for &cube in locator.candidates(&position) {
                let cell = &lattice.cells()[cube];
                let nodes = cell.nodes.map(|node| node + self.other.node_offset);
                let corners = nodes.map(|node| x[node]);
                let Some((local, jacobian)) = pull_back(&corners, &position) else {
                    continue;
                };
                let reference = lattice.cell_corner(cube) + local * h;
                let Some((value, gradient, hessian)) =
                    distance_in(self.other.distance, &reference, smooth)
                else {
                    break;
                };
                let gap = value + self.settings.offset;
                if gap < 0.0 {
                    let Some(inverse) = jacobian.try_inverse() else {
                        break;
                    };
                    // In terms of the position within the cube, ξ: the
                    // distance has gradient h ∇φ₀ and Hessian h² ∇∇φ₀.
                    let normal = inverse.transpose() * gradient * h;
                    let weights = trilinear_weights(&local);
                    let slopes = trilinear_gradients(&local);
                    let curvatures = trilinear_curvatures(&local);
                    let mut bend = hessian * (h * h);
                    for n in 0..8 {
                        bend -= curvatures[n] * corners[n].dot(&normal);
                    }
                    let mut all_nodes = [0; 16];
                    let mut shares = [0.0; 16];
                    for n in 0..8 {
                        all_nodes[n] = point.nodes[n];
                        shares[n] = point.weights[n];
                        all_nodes[8 + n] = nodes[n];
                        shares[8 + n] = -weights[n];
                    }
                    found.push((
                        index,
                        Penetration {
                            nodes: all_nodes,
                            shares,
                            gap,
                            normal,
                            bend: inverse.transpose() * bend * inverse,
                            shape_gradients: slopes.map(|slope| inverse.transpose() * slope),
                        },
                    ));
                }
                // The point lies in this cube; no other needs looking at.
                break;
            }
        }
        Ok(found)
    }

    /// The total force the surface points exert on the other body when the
    /// system's nodes are at `x`, and how deep they are.
    pub fn load(&self, x: &[Vector3<f64>]) -> Result<BodyLoad, SolidError> {
        self.load_as(x, false)
    }

    fn load_as(&self, x: &[Vector3<f64>], smooth: bool) -> Result<BodyLoad, SolidError> {
        let mut load = BodyLoad {
            force: Vector3::zeros(),
            deepest: 0.0,
            touching: 0,
        };
        for (index, penetration) in self.penetrations(x, smooth)? {
            let scale = self.settings.stiffness * self.surface.points[index].area;
            load.force += penetration.normal * (scale * penetration.gap);
            load.deepest = load.deepest.max(-penetration.gap);
            load.touching += 1;
        }
        Ok(load)
    }

    /// Deepest penetration of any surface point into the other body itself
    /// (ignoring the offset), in metres: the offset to start from when the
    /// starting shapes overlap.
    pub fn deepest_penetration(&self, x: &[Vector3<f64>]) -> Result<f64, SolidError> {
        self.deepest_penetration_as(x, false)
    }

    fn deepest_penetration_as(&self, x: &[Vector3<f64>], smooth: bool) -> Result<f64, SolidError> {
        let unhindered = Self {
            settings: self.settings.with_offset(0.0),
            ..self.clone()
        };
        Ok(unhindered
            .penetrations(x, smooth)?
            .iter()
            .map(|(_, penetration)| -penetration.gap)
            .fold(0.0, f64::max))
    }
}

impl EnergyTerm for BodyContact<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        self.accumulate_as(x, gradient, stiffness, curvature, false)
    }
}

impl Smooth<BodyContact<'_>> {
    /// As [`BodyContact::load`], with the smooth distance.
    pub fn load(&self, x: &[Vector3<f64>]) -> Result<BodyLoad, SolidError> {
        self.0.load_as(x, true)
    }

    /// As [`BodyContact::deepest_penetration`], with the smooth distance.
    pub fn deepest_penetration(&self, x: &[Vector3<f64>]) -> Result<f64, SolidError> {
        self.0.deepest_penetration_as(x, true)
    }
}

impl EnergyTerm for Smooth<BodyContact<'_>> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        self.0
            .accumulate_as(x, gradient, stiffness, curvature, true)
    }
}

impl BodyContact<'_> {
    fn accumulate_as(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
        smooth: bool,
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        for (index, hit) in self.penetrations(x, smooth)? {
            let scale = self.settings.stiffness * self.surface.points[index].area;
            energy += 0.5 * scale * hit.gap * hit.gap;
            for (node, share) in hit.nodes.iter().zip(&hit.shares) {
                gradient[*node] += hit.normal * (scale * hit.gap * share);
            }
            let Some(matrix) = stiffness.as_deref_mut() else {
                continue;
            };
            let outer = hit.normal * hit.normal.transpose();
            for (r, (&row, &row_share)) in hit.nodes.iter().zip(&hit.shares).enumerate() {
                for (c, (&column, &column_share)) in hit.nodes.iter().zip(&hit.shares).enumerate() {
                    let mut block = outer * (row_share * column_share);
                    if curvature == Curvature::Exact {
                        // Second derivative of the gap between nodes i and j,
                        // with c the shares, n the gap's gradient, Q the
                        // bend and r_b the gradient of corner b's shape
                        // function:
                        //   c_i c_j Q − [i is corner b] c_j n r_bᵀ
                        //             − [j is corner b] c_i r_b nᵀ.
                        // The first term comes from the curvature of the
                        // distance and of the cube's map; the others from
                        // the point's shares in the cube changing as the
                        // pulled-back point moves.
                        let mut second = hit.bend * (row_share * column_share);
                        if r >= 8 {
                            second -=
                                hit.normal * hit.shape_gradients[r - 8].transpose() * column_share;
                        }
                        if c >= 8 {
                            second -=
                                hit.shape_gradients[c - 8] * hit.normal.transpose() * row_share;
                        }
                        block += second * hit.gap;
                    }
                    matrix.add(row, column, &(block * scale));
                }
            }
        }
        Ok(energy)
    }
}
