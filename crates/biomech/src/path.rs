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

/// A held pulley whose moment arm follows a measured curve of the joint
/// angle (hand H2b: `franko2011`'s angle-dependent finger flexor moment
/// arms). A held spool's own moment arm about its axis is its radius; the
/// cam adds `Δr(θ) = extra[0] + extra[1] θ + extra[2] θ²` (metres, θ in
/// radians, clamped to `range` and held at the end values beyond it), so
/// that the moment arm is the measured curve. θ is the turn, about the
/// spool's axis and in the parent's frame, of the path's point after the
/// spool from `zero`, the direction it points in when the joint angle is
/// zero. The path gains the length `−∫ Δr dθ` (from `range[0]`) and the
/// tension the matching pull, `T Δr ∇θ` on the point after the spool and its
/// opposite on the spool's link at the same point, so that the moment arm
/// stays `−∂L/∂q` and the pull has no net force or moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cam {
    /// The wrap (its index among the path's wraps) whose spool this shapes.
    pub wrap: usize,
    /// In the wrap's link frame, perpendicular to the spool's axis.
    pub zero: Vector3<f64>,
    pub extra: [f64; 3],
    pub range: [f64; 2],
}

impl Cam {
    /// The moment arm the cam adds at joint angle `angle`, metres.
    pub fn extra_arm(&self, angle: f64) -> f64 {
        let x = angle.clamp(self.range[0], self.range[1]);
        self.extra[0] + self.extra[1] * x + self.extra[2] * x * x
    }

    /// The length the cam adds at joint angle `angle`: `−∫ Δr` from
    /// `range[0]`, continued at the end values beyond the range.
    pub fn extra_length(&self, angle: f64) -> f64 {
        let [low, high] = self.range;
        let integral = |x: f64| {
            self.extra[0] * x + self.extra[1] * x * x / 2.0 + self.extra[2] * x * x * x / 3.0
        };
        let x = angle.clamp(low, high);
        let inside = integral(x) - integral(low);
        let beyond = (angle - x) * self.extra_arm(angle);
        -(inside + beyond)
    }
}

/// Another path whose length counts `share` times (plus `offset`) in this
/// one's, its pull `share` times the tension (hand H2b). A branch of a
/// tendon network starts at the path's last point and takes that share of
/// its tension (the rest ends on that point's link); with a negative share
/// a path's origin rides on another tendon (a lumbrical on its profundus
/// tendon: the part is the profundus's path from the origin to its
/// insertion, taken once negatively).
#[derive(Clone, Debug, PartialEq)]
pub struct PathPart {
    pub share: f64,
    /// Metres.
    pub offset: f64,
    pub path: MusclePath,
}

/// A muscle path through fixed points, from origin to insertion, passing
/// around any obstacles on the way.
#[derive(Clone, Debug, PartialEq)]
pub struct MusclePath {
    points: Vec<PathPoint>,
    wraps: Vec<PathWrap>,
    cams: Vec<Cam>,
    parts: Vec<PathPart>,
    /// The last span is a ligament of this length (metres) that goes slack
    /// when its ends come closer ([`Self::with_slack_end`]).
    slack_end: Option<f64>,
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
    #[error("a cam refers to wrap {wrap}, which is not a held spool of the path")]
    CamWithoutSpool { wrap: usize },
    #[error(
        "a slack end needs a positive length and a straight last span (no wrap after point {after_point})"
    )]
    SlackEnd { after_point: usize },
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

/// What a cam does in one pose, per unit tension ([`MusclePath::cam_pull`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CamPull {
    /// The cam's angle in the pose, radians.
    pub angle: f64,
    pub length: f64,
    pub force: Vector3<f64>,
    pub point: Vector3<f64>,
    pub child: usize,
    pub parent: usize,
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
        Ok(Self {
            points,
            wraps,
            cams: Vec::new(),
            parts: Vec::new(),
            slack_end: None,
        })
    }

    /// The same path with cams on its held spools ([`Cam`]).
    pub fn with_cams(mut self, cams: Vec<Cam>) -> Result<Self, PathError> {
        for cam in &cams {
            let held = matches!(
                self.wraps.get(cam.wrap).map(|item| item.obstacle),
                Some(Obstacle::Spool { held: true, .. })
            );
            if !held {
                return Err(PathError::CamWithoutSpool { wrap: cam.wrap });
            }
        }
        self.cams = cams;
        Ok(self)
    }

    /// The same path with its last span a ligament that goes slack (carpus
    /// round 7: the pisohamate and pisometacarpal ligaments, flexor carpi
    /// ulnaris's continuation beyond the pisiform). While the span is at
    /// least `length` long it is part of the tendon, as any span. When its
    /// ends come closer the ligament is slack: the path's length counts
    /// `length` for it, so that the length stays continuous, and the span
    /// pulls on neither end, so that the tension ends at the last-but-one
    /// point. The moment arm stays `−∂L/∂q` on either side (with a corner at
    /// the switch). The ligament is inextensible, as the tendon of a
    /// rigid-tendon path. The last span must be straight (no wrap).
    pub fn with_slack_end(mut self, length: f64) -> Result<Self, PathError> {
        let after_point = self.points.len() - 2;
        if !(length > 0.0 && length.is_finite())
            || self
                .wraps
                .iter()
                .any(|item| item.after_point == after_point)
        {
            return Err(PathError::SlackEnd { after_point });
        }
        self.slack_end = Some(length);
        Ok(self)
    }

    /// The slack end's length, if the path has one ([`Self::with_slack_end`]).
    pub fn slack_end(&self) -> Option<f64> {
        self.slack_end
    }

    /// The same path with parts added ([`PathPart`]).
    pub fn with_parts(mut self, parts: Vec<PathPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn wraps(&self) -> &[PathWrap] {
        &self.wraps
    }

    pub fn cams(&self) -> &[Cam] {
        &self.cams
    }

    /// A cam's angle in the pose whose link poses are `kinematics`
    /// (radians; see [`Cam`]): with [`Cam::extra_arm`], the moment arm its
    /// spool has about its own axis there (hand H2s: the held-tendon checks
    /// compare a cammed tendon's lever with its cam's radius at the angle).
    pub fn cam_angle(&self, cam: &Cam, kinematics: &Kinematics) -> Result<f64, PathError> {
        Ok(self.cam_pull(cam, kinematics)?.angle)
    }

    pub fn parts(&self) -> &[PathPart] {
        &self.parts
    }

    /// A cam's turn, length and pull per unit tension in a pose: the joint
    /// angle, the length it adds, and the force on the point after its
    /// spool (world), with that point's link and position and the spool's
    /// link, which feels the opposite force there.
    pub(crate) fn cam_pull(
        &self,
        cam: &Cam,
        kinematics: &Kinematics,
    ) -> Result<CamPull, PathError> {
        let item = self
            .wraps
            .get(cam.wrap)
            .ok_or(PathError::CamWithoutSpool { wrap: cam.wrap })?;
        let Obstacle::Spool { point, axis, .. } = Self::world_obstacle(item, kinematics)? else {
            return Err(PathError::CamWithoutSpool { wrap: cam.wrap });
        };
        let after = self
            .points
            .get(item.after_point + 1)
            .ok_or(PathError::WrapOutOfRange {
                after_point: item.after_point,
                points: self.points.len(),
            })?;
        let at = kinematics.point(after.link, &after.location)?;
        let zero = kinematics.rotation(item.link)? * cam.zero;
        let radial = (at - point) - axis * axis.dot(&(at - point));
        let reach = radial.norm_squared();
        if reach <= f64::EPSILON {
            return Err(PathError::CoincidentPoints);
        }
        let angle = axis.dot(&zero.cross(&radial)).atan2(zero.dot(&radial));
        Ok(CamPull {
            angle,
            length: cam.extra_length(angle),
            force: axis.cross(&radial) * (cam.extra_arm(angle) / reach),
            point: at,
            child: after.link,
            parent: item.link,
        })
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
                rims,
            } => Obstacle::Spool {
                point: kinematics.point(item.link, &point)?,
                axis: rotation * axis,
                radius,
                sense,
                least_turn,
                ends,
                held,
                rims,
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
        let mut cam_forces: Vec<(usize, Vector6<f64>)> = Vec::new();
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
            // A slack ligament at the end counts its length and pulls on
            // nothing (`with_slack_end` refuses a wrap on this span).
            if let Some(slack) = self.slack_end {
                if index + 2 == world.len() && (to - from).norm() < slack {
                    length += slack;
                    polyline.push(to);
                    continue;
                }
            }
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
            for cam in self
                .cams
                .iter()
                .filter(|cam| self.wraps.get(cam.wrap).map(|w| w.after_point) == Some(index))
            {
                let pull = self.cam_pull(cam, kinematics)?;
                length += pull.length;
                let force = pull.force * tension;
                cam_forces.push((
                    pull.child,
                    kinematics.force_on_link(pull.child, &force, &pull.point)?,
                ));
                cam_forces.push((
                    pull.parent,
                    kinematics.force_on_link(pull.parent, &(-force), &pull.point)?,
                ));
            }
        }
        for (link, add) in cam_forces {
            if let Some(total) = forces.get_mut(link) {
                *total += add;
            }
        }
        // The parts: their lengths and pulls in their shares; a branch's
        // polyline is drawn out and back from the node. Their own surfaces
        // are frictionless (`sliding` numbers this path's wraps only).
        for part in &self.parts {
            let inner = part.path.tension_forces(links, kinematics, None)?;
            length += part.share * inner.length + part.offset;
            let scale = part.share * tension;
            for (total, add) in forces.iter_mut().zip(&inner.forces) {
                *total += add * scale;
            }
            if part.share > 0.0 {
                polyline.extend(inner.points.iter().copied());
                polyline.extend(inner.points.iter().rev().skip(1).copied());
            }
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
