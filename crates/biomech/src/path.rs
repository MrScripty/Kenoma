//! The path of a muscle–tendon unit over the skeleton.
//!
//! A path is a chain of points, each fixed to one link. The unit's length is
//! the summed distance between consecutive points. A tension `T` in the unit
//! pulls each point towards its neighbours, so a point with neighbours on
//! both sides feels `T (u₊ + u₋)` with `u` the unit vectors towards them.
//!
//! The **moment arm** of the unit about a joint coordinate is the joint force
//! it produces per unit tension. By virtual work this equals minus the rate of
//! change of path length with that coordinate, `r = −∂L/∂q` (An et al. 1984,
//! *J. Biomech. Eng.* 106:280–282), so the unit's lengthening velocity is
//! `−Σ r_j q̇_j`.

use nalgebra::{DVector, Vector3, Vector6};

use crate::multibody::{Kinematics, Multibody, MultibodyError};

/// A point of a muscle path, fixed to a link.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathPoint {
    pub link: usize,
    /// Position in the link's frame, in metres.
    pub location: Vector3<f64>,
}

/// A muscle path through fixed points, from origin to insertion.
#[derive(Clone, Debug, PartialEq)]
pub struct MusclePath {
    points: Vec<PathPoint>,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum PathError {
    #[error("a muscle path needs at least two points")]
    TooFewPoints,
    #[error(
        "two consecutive path points coincide, so the pull direction between them is undefined"
    )]
    CoincidentPoints,
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
}

/// What unit tension in a path does: its length, the world positions of its
/// points, and the spatial force on every link.
struct UnitTension {
    length: f64,
    points: Vec<Vector3<f64>>,
    forces: Vec<Vector6<f64>>,
}

/// Length and leverage of a path in one skeleton pose.
#[derive(Clone, Debug)]
pub struct PathState {
    /// Path length, in metres.
    pub length: f64,
    /// Moment arm about each joint coordinate (metres for rotations,
    /// dimensionless for translations): joint force per unit tension.
    pub moment_arms: DVector<f64>,
    /// World positions of the path points.
    pub points: Vec<Vector3<f64>>,
}

impl MusclePath {
    pub fn new(points: Vec<PathPoint>) -> Result<Self, PathError> {
        if points.len() < 2 {
            return Err(PathError::TooFewPoints);
        }
        Ok(Self { points })
    }

    pub fn points(&self) -> &[PathPoint] {
        &self.points
    }

    /// The spatial force on every link produced by unit tension in the path.
    fn unit_tension_forces(
        &self,
        skeleton: &Multibody,
        kinematics: &Kinematics,
    ) -> Result<UnitTension, PathError> {
        let world: Vec<Vector3<f64>> = self
            .points
            .iter()
            .map(|point| kinematics.point(point.link, &point.location))
            .collect::<Result<_, _>>()?;
        let mut forces = vec![Vector6::zeros(); skeleton.link_count()];
        let mut length = 0.0;
        for index in 0..world.len() - 1 {
            let span = world[index + 1] - world[index];
            let distance = span.norm();
            if distance <= f64::EPSILON {
                return Err(PathError::CoincidentPoints);
            }
            length += distance;
            let towards_next = span / distance;
            let (a, b) = (&self.points[index], &self.points[index + 1]);
            forces[a.link] += kinematics.force_on_link(a.link, &towards_next, &world[index])?;
            forces[b.link] +=
                kinematics.force_on_link(b.link, &(-towards_next), &world[index + 1])?;
        }
        Ok(UnitTension {
            length,
            points: world,
            forces,
        })
    }

    /// Length and moment arms of the path at configuration `q`.
    pub fn state(&self, skeleton: &Multibody, q: &DVector<f64>) -> Result<PathState, PathError> {
        self.state_in(skeleton, q, &skeleton.kinematics(q)?)
    }

    /// As [`Self::state`], reusing link poses already computed for `q`.
    pub fn state_in(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        kinematics: &Kinematics,
    ) -> Result<PathState, PathError> {
        let UnitTension {
            length,
            points,
            forces,
        } = self.unit_tension_forces(skeleton, kinematics)?;
        let moment_arms = skeleton.generalized_force(q, &forces)?;
        Ok(PathState {
            length,
            moment_arms,
            points,
        })
    }
}
