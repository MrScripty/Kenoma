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
use crate::wrap::{wrap, wrap_sequence, Obstacle, WrapError};

/// A point of a muscle path, fixed to a link.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathPoint {
    pub link: usize,
    /// Position in the link's frame, in metres.
    pub location: Vector3<f64>,
}

/// An obstacle the path must pass around between two consecutive points.
/// Several obstacles between the same two points are passed in the order
/// they are listed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathWrap {
    /// The obstacle lies between path points `after_point` and `after_point + 1`.
    pub after_point: usize,
    /// The link the obstacle is fixed to.
    pub link: usize,
    /// The obstacle in that link's frame.
    pub obstacle: Obstacle,
}

/// A muscle path through fixed points, from origin to insertion, passing
/// around any obstacles on the way.
#[derive(Clone, Debug, PartialEq)]
pub struct MusclePath {
    points: Vec<PathPoint>,
    wraps: Vec<PathWrap>,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum PathError {
    #[error("a muscle path needs at least two points")]
    TooFewPoints,
    #[error(
        "two consecutive path points coincide, so the pull direction between them is undefined"
    )]
    CoincidentPoints,
    #[error(
        "a wrap refers to the span after point {after_point}, but the path has {points} points"
    )]
    WrapOutOfRange { after_point: usize, points: usize },
    #[error(transparent)]
    Wrap(#[from] WrapError),
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
}

/// What unit tension in a path does: its length, the world positions of its
/// points, and the spatial force on every link.
#[derive(Clone, Debug)]
pub struct UnitTension {
    /// Path length, in metres.
    pub length: f64,
    /// The path as a polyline in world coordinates.
    pub points: Vec<Vector3<f64>>,
    /// Spatial force on every link, in link coordinates, per unit tension.
    pub forces: Vec<Vector6<f64>>,
}

/// Length and leverage of a path in one skeleton pose.
#[derive(Clone, Debug)]
pub struct PathState {
    /// Path length, in metres.
    pub length: f64,
    /// Moment arm about each joint coordinate (metres for rotations,
    /// dimensionless for translations): joint force per unit tension.
    pub moment_arms: DVector<f64>,
    /// The path as a polyline in world coordinates, including points along
    /// any part that lies on an obstacle.
    pub points: Vec<Vector3<f64>>,
}

impl MusclePath {
    pub fn new(points: Vec<PathPoint>) -> Result<Self, PathError> {
        Self::with_wraps(points, Vec::new())
    }

    /// A path with obstacles. The obstacles between two consecutive points
    /// are passed in the order they are listed in `wraps`.
    pub fn with_wraps(points: Vec<PathPoint>, wraps: Vec<PathWrap>) -> Result<Self, PathError> {
        if points.len() < 2 {
            return Err(PathError::TooFewPoints);
        }
        for item in &wraps {
            if item.after_point + 1 >= points.len() {
                return Err(PathError::WrapOutOfRange {
                    after_point: item.after_point,
                    points: points.len(),
                });
            }
        }
        Ok(Self { points, wraps })
    }

    pub fn wraps(&self) -> &[PathWrap] {
        &self.wraps
    }

    /// The obstacle of a wrap in world coordinates.
    fn world_obstacle(item: &PathWrap, kinematics: &Kinematics) -> Result<Obstacle, PathError> {
        let rotation = kinematics.rotation(item.link)?;
        Ok(match item.obstacle {
            Obstacle::Sphere { center, radius } => Obstacle::Sphere {
                center: kinematics.point(item.link, &center)?,
                radius,
            },
            Obstacle::Cylinder {
                point,
                axis,
                radius,
                sense,
            } => Obstacle::Cylinder {
                point: kinematics.point(item.link, &point)?,
                axis: rotation * axis,
                radius,
                sense,
            },
            Obstacle::Spool {
                point,
                axis,
                radius,
                sense,
                least_turn,
                ends,
                held,
            } => Obstacle::Spool {
                point: kinematics.point(item.link, &point)?,
                axis: rotation * axis,
                radius,
                sense,
                least_turn,
                ends,
                held,
            },
        })
    }

    pub fn points(&self) -> &[PathPoint] {
        &self.points
    }

    /// The spatial force on every link produced by unit tension in the path.
    pub fn unit_tension_forces(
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
        let mut polyline = vec![world[0]];
        // A straight piece from `from` (on link `a`) to `to` (on link `b`):
        // unit tension pulls each end towards the other.
        let mut straight = |from: &Vector3<f64>,
                            a: usize,
                            to: &Vector3<f64>,
                            b: usize|
         -> Result<f64, PathError> {
            let span = to - from;
            let distance = span.norm();
            if distance <= f64::EPSILON {
                return Err(PathError::CoincidentPoints);
            }
            let towards = span / distance;
            forces[a] += kinematics.force_on_link(a, &towards, from)?;
            forces[b] += kinematics.force_on_link(b, &(-towards), to)?;
            Ok(distance)
        };
        for index in 0..world.len() - 1 {
            let (a, b) = (self.points[index].link, self.points[index + 1].link);
            let (from, to) = (world[index], world[index + 1]);
            let mut here = self.wraps.iter().filter(|item| item.after_point == index);
            let wrapped: Vec<_> = match (here.next(), here.next()) {
                (None, _) => Vec::new(),
                (Some(item), None) => wrap(&from, &to, &Self::world_obstacle(item, kinematics)?)?
                    .map(|found| (item.link, found))
                    .into_iter()
                    .collect(),
                (Some(_), Some(_)) => {
                    let items: Vec<&PathWrap> = self
                        .wraps
                        .iter()
                        .filter(|item| item.after_point == index)
                        .collect();
                    let obstacles = items
                        .iter()
                        .map(|item| Self::world_obstacle(item, kinematics))
                        .collect::<Result<Vec<_>, _>>()?;
                    items
                        .iter()
                        .zip(wrap_sequence(&from, &to, &obstacles)?)
                        .filter_map(|(item, found)| found.map(|found| (item.link, found)))
                        .collect()
                }
            };
            // Each surface carries the path between its two tangent points;
            // the obstacle's link feels the two tangent pulls.
            let (mut at, mut link) = (from, a);
            for (surface_link, found) in wrapped {
                length += straight(&at, link, &found.first, surface_link)?;
                length += found.arc_length;
                polyline.extend(found.arc);
                (at, link) = (found.second, surface_link);
            }
            length += straight(&at, link, &to, b)?;
            polyline.push(to);
        }
        Ok(UnitTension {
            length,
            points: polyline,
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
