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

/// Friction where a tendon slides in its sheaths (R18g; an option, off
/// unless asked for): see [`MusclePath::unit_tension_forces_sliding`].
#[derive(Clone, Copy, Debug)]
pub struct Sliding<'a> {
    /// Coulomb friction coefficient of each wrap, in the order of the
    /// path's wraps; a missing entry is frictionless.
    pub friction: &'a [f64],
    /// Direction of sliding in [−1, 1]: +1 for the tendon sliding towards
    /// the origin (shortening), −1 away from it (lengthening).
    pub direction: f64,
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
    pub(crate) fn world_obstacle(
        item: &PathWrap,
        kinematics: &Kinematics,
    ) -> Result<Obstacle, PathError> {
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
            Obstacle::EllipticCylinder {
                point,
                axis,
                major,
                radii,
            } => Obstacle::EllipticCylinder {
                point: kinematics.point(item.link, &point)?,
                axis: rotation * axis,
                major: rotation * major,
                radii,
            },
            Obstacle::HeadAndNeck {
                center,
                axis,
                radius,
                neck_radius,
            } => Obstacle::HeadAndNeck {
                center: kinematics.point(item.link, &center)?,
                axis: rotation * axis,
                radius,
                neck_radius,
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
        self.unit_tension_forces_sliding(skeleton, kinematics, None)
    }

    /// As [`Self::unit_tension_forces`], with the tension at the origin's
    /// end of the path (the muscle's) and friction where the path turns
    /// round a sheathed surface: past each wrap the tension is multiplied
    /// by `exp(−μ θ s)`, with μ the wrap's friction coefficient, θ the
    /// angle the path turns through there and `s` in [−1, 1] the direction
    /// of sliding, positive when the tendon slides towards the origin (the
    /// muscle shortening; the capstan relation, R18g). The forces are then
    /// no longer the derivative of the length: friction takes work.
    /// `None`, or every μ zero, gives [`Self::unit_tension_forces`] exactly.
    pub fn unit_tension_forces_sliding(
        &self,
        skeleton: &Multibody,
        kinematics: &Kinematics,
        sliding: Option<Sliding<'_>>,
    ) -> Result<UnitTension, PathError> {
        self.tension_forces(skeleton.link_count(), kinematics, sliding)
    }

    /// The path's length in the pose `kinematics` (lane T, stage F0: the
    /// part of a tendon beyond a body's cut end,
    /// [`crate::tissue::tendon_line`], read where only the pose is at hand).
    pub fn length_in(&self, kinematics: &Kinematics) -> Result<f64, PathError> {
        Ok(self
            .tension_forces(kinematics.link_count(), kinematics, None)?
            .length)
    }

    /// [`Self::unit_tension_forces`] for the links of the pose `kinematics`.
    pub fn unit_tension_forces_in(
        &self,
        kinematics: &Kinematics,
    ) -> Result<UnitTension, PathError> {
        self.tension_forces(kinematics.link_count(), kinematics, None)
    }

    /// [`Self::unit_tension_forces_sliding`] over `links` links.
    fn tension_forces(
        &self,
        links: usize,
        kinematics: &Kinematics,
        sliding: Option<Sliding<'_>>,
    ) -> Result<UnitTension, PathError> {
        let world: Vec<Vector3<f64>> = self
            .points
            .iter()
            .map(|point| kinematics.point(point.link, &point.location))
            .collect::<Result<_, _>>()?;
        let mut forces = vec![Vector6::zeros(); links];
        let mut length = 0.0;
        let mut polyline = vec![world[0]];
        // A straight piece from `from` (on link `a`) to `to` (on link `b`):
        // unit tension pulls each end towards the other.
        let mut tension = 1.0;
        let mut straight = |from: &Vector3<f64>,
                            a: usize,
                            to: &Vector3<f64>,
                            b: usize,
                            tension: f64|
         -> Result<f64, PathError> {
            let span = to - from;
            let distance = span.norm();
            if distance <= f64::EPSILON {
                return Err(PathError::CoincidentPoints);
            }
            let towards = span / distance;
            let pull = if tension == 1.0 {
                towards
            } else {
                towards * tension
            };
            forces[a] += kinematics.force_on_link(a, &pull, from)?;
            forces[b] += kinematics.force_on_link(b, &(-pull), to)?;
            Ok(distance)
        };
        for index in 0..world.len() - 1 {
            let (a, b) = (self.points[index].link, self.points[index + 1].link);
            let (from, to) = (world[index], world[index + 1]);
            let items: Vec<(usize, &PathWrap)> = self
                .wraps
                .iter()
                .enumerate()
                .filter(|(_, item)| item.after_point == index)
                .collect();
            let wrapped: Vec<_> = match items.as_slice() {
                [] => Vec::new(),
                [(number, item)] => wrap(&from, &to, &Self::world_obstacle(item, kinematics)?)?
                    .map(|found| (*number, item.link, found))
                    .into_iter()
                    .collect(),
                several => {
                    let obstacles = several
                        .iter()
                        .map(|(_, item)| Self::world_obstacle(item, kinematics))
                        .collect::<Result<Vec<_>, _>>()?;
                    several
                        .iter()
                        .zip(wrap_sequence(&from, &to, &obstacles)?)
                        .filter_map(|((number, item), found)| {
                            found.map(|found| (*number, item.link, found))
                        })
                        .collect()
                }
            };
            // Each surface carries the path between its two tangent points;
            // the obstacle's link feels the two tangent pulls.
            let (mut at, mut link) = (from, a);
            for (position, (number, surface_link, found)) in wrapped.iter().enumerate() {
                length += straight(&at, link, &found.first, *surface_link, tension)?;
                length += found.arc_length;
                if let Some(sliding) = &sliding {
                    let friction = sliding.friction.get(*number).copied().unwrap_or(0.0);
                    if friction != 0.0 {
                        let next = wrapped
                            .get(position + 1)
                            .map_or(to, |(_, _, after)| after.first);
                        let (into, out) = (
                            (found.first - at).normalize(),
                            (next - found.second).normalize(),
                        );
                        let turn = into.dot(&out).clamp(-1.0, 1.0).acos();
                        tension *= (-friction * turn * sliding.direction).exp();
                    }
                }
                polyline.extend(found.arc.iter().copied());
                (at, link) = (found.second, *surface_link);
            }
            length += straight(&at, link, &to, b, tension)?;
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
