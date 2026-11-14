//! Contact: keeping the surface of a body out of a rigid obstacle.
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
        let local = self.rotation.transpose() * (point - self.translation);
        let (value, gradient, hessian) = interpolant(self.distance, &local)?;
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
    fn gap(
        &self,
        point: &ContactPoint,
        x: &[Vector3<f64>],
    ) -> Option<(f64, Vector3<f64>, Matrix3<f64>)> {
        let (value, gradient, hessian) = self.obstacle.distance_at(&point.position(x))?;
        Some((value + self.settings.offset, gradient, hessian))
    }

    /// The force and moment the body exerts on the obstacle when the
    /// system's nodes are at `x`: equal and opposite to the contact forces
    /// on the body's surface points.
    pub fn load(&self, x: &[Vector3<f64>]) -> ObstacleLoad {
        let about = self.obstacle.translation;
        let mut load = ObstacleLoad {
            force: Vector3::zeros(),
            moment: Vector3::zeros(),
            about,
            deepest: 0.0,
            touching: 0,
        };
        for point in &self.surface.points {
            let Some((gap, gradient, _)) = self.gap(point, x) else {
                continue;
            };
            if gap < 0.0 {
                // Force on the obstacle: minus the force on the point.
                let force = gradient * (self.settings.stiffness * point.area * gap);
                load.force += force;
                load.moment += (point.position(x) - about).cross(&force);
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
        self.surface
            .points
            .iter()
            .filter_map(|point| self.gap(point, x))
            .map(|(gap, _, _)| self.settings.offset - gap)
            .fold(0.0, f64::max)
    }
}

impl EnergyTerm for ObstacleContact<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        for point in &self.surface.points {
            if let Some(&node) = point.nodes.iter().find(|&&node| node >= x.len()) {
                return Err(SolidError::WrongLength {
                    expected: node + 1,
                    found: x.len(),
                });
            }
            let Some((gap, normal, bend)) = self.gap(point, x) else {
                continue;
            };
            if gap >= 0.0 {
                continue;
            }
            let scale = self.settings.stiffness * point.area;
            energy += 0.5 * scale * gap * gap;
            let pull = normal * (scale * gap);
            for (node, weight) in point.nodes.iter().zip(&point.weights) {
                gradient[*node] += pull * *weight;
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                let mut block = normal * normal.transpose() * scale;
                if curvature == Curvature::Exact {
                    block += bend * (scale * gap);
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

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.surface
            .points
            .iter()
            .map(|point| point.nodes)
            .collect()
    }
}
