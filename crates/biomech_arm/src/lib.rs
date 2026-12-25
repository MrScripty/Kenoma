//! The arm model: a definition file and the skeleton with muscles built from it.
//!
//! The definition ([`definition::ArmDefinition`]) describes the arm in one
//! reference pose. [`Arm::assemble`] turns it into a [`biomech::model::Model`]
//! whose joint coordinates are anatomical angles, so that setting every
//! coordinate to its reference angle reproduces the reference pose exactly.

// See the `biomech` crate root: element access on vectors and matrices is the
// basic operation of this code, and sizes are checked where data enters.
#![allow(clippy::indexing_slicing)]

pub mod bone_strain;
pub mod bone_surfaces;
pub mod capsule;
pub mod capsule_membrane;
pub mod carpus;
pub mod cartilage_layers;
pub mod definition;
pub mod druj_contact;
pub mod druj_laxity;
pub mod elbow_incongruity;
pub mod elbow_layers;
pub mod elbow_seating;
pub mod forearm_paths;
pub mod girdle;
pub mod grasp;
pub mod hand;
pub mod ligament_solids;
pub mod nerves;
pub mod olecranon_stop;
pub mod passive_range;
pub mod radial_play;
pub mod real_elbow;
mod scaling;
pub mod scapular_posture;
pub mod strength;
pub mod tendon_friction;
pub mod tissue_arm;
pub mod tissue_binding;
pub mod tissue_damping;
pub mod tissue_defaults;
pub mod tissue_definition;
pub mod tissue_elbow;
pub mod tissue_fascia;
pub mod tissue_fat_pads;
pub mod tissue_mass;
pub mod tissue_recording;
pub mod tissue_soft;
pub mod tissue_stress;
pub mod tissue_surfaces;
pub mod tissue_viscoelastic;
pub mod veins;

pub use girdle::Girdle;
use girdle::{carry_on_girdle, girdle_link, girdle_skeleton};
pub use scaling::SHORTEST_TENDON;

use biomech::model::{Model, Muscle, Tendon};
use biomech::multibody::{Joint, Kinematics, LinkSpec, Multibody, MultibodyError};
use biomech::muscle::curves::ForceVelocity;
use biomech::muscle::unit::MuscleParameters;
use biomech::path::{Cam, MusclePath, PathError, PathPart, PathPoint, PathWrap};
use biomech::spatial::rotation_about;
use biomech::wrap::{Obstacle, Sense};
use nalgebra::{DVector, Matrix3, Vector3};

use definition::{
    ArmDefinition, BodyDefinition, JointKind, MuscleDefinition, PointDefinition, Surface,
    WrapDefinition, WrapSense, SCHEMA,
};

/// The arm built from the anatomy atlas, as written to `models/arm/arm.json`
/// by the `arm_builder` tool.
pub const ATLAS_ARM_JSON: &str = include_str!("../../../models/arm/arm.json");

#[derive(Debug, thiserror::Error)]
pub enum ArmError {
    #[error("the arm definition is not valid JSON for schema {SCHEMA}: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("the definition is schema {found}; this build reads schema {SCHEMA}")]
    Schema { found: u32 },
    #[error("body `{body}` names the parent `{parent}`, which is not defined before it")]
    UnknownParent { body: String, parent: String },
    #[error("`{name}` is defined twice")]
    Duplicate { name: String },
    #[error("`{owner}` refers to the body `{body}`, which is not defined")]
    UnknownBody { owner: String, body: String },
    #[error("joint `{coordinate}`: the axis must be a unit vector, but its length is {length}")]
    AxisNotUnit { coordinate: String, length: f64 },
    #[error("joint `{coordinate}`: the range {low} to {high} does not contain the reference angle {reference}")]
    ReferenceOutsideRange {
        coordinate: String,
        low: f64,
        high: f64,
        reference: f64,
    },
    #[error("`{owner}`: {quantity} must be positive and finite, but is {value}")]
    NotPositive {
        owner: String,
        quantity: &'static str,
        value: f64,
    },
    #[error("muscle `{muscle}`: {source}")]
    Path { muscle: String, source: PathError },
    #[error("the arm has no landmark `{0}`")]
    UnknownLandmark(String),
    #[error("grasp: {0}")]
    Grasp(String),
    #[error("hand: {0}")]
    Hand(String),
    #[error("the arm has no muscle `{0}`")]
    UnknownMuscle(String),
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
    #[error("the girdle: {0}")]
    Girdle(String),
    #[error("the carpus: {0}")]
    Carpus(String),
}

/// A joint coordinate of the arm.
#[derive(Clone, Debug, PartialEq)]
pub struct Coordinate {
    pub name: String,
    /// Value in the reference pose, in radians.
    pub reference: f64,
    /// Smallest and largest value the joint reaches, in radians.
    pub range: [f64; 2],
}

/// A body of the arm and where to find it in the skeleton.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub name: String,
    /// Index of the skeleton link that carries the body's mass and geometry.
    pub link: usize,
    /// World position of the link's origin in the reference pose.
    pub reference_origin: Vector3<f64>,
    /// Atlas files drawn with this body.
    pub meshes: Vec<String>,
}

/// The assembled arm.
#[derive(Clone, Debug)]
pub struct Arm {
    pub model: Model,
    /// In the order of the model's joint coordinates.
    pub coordinates: Vec<Coordinate>,
    pub bodies: Vec<Body>,
    pub definition: ArmDefinition,
    /// The muscles as assembled, in the order of the model's: with a moving
    /// girdle ([`Girdle::Rhythm`]) the definition's muscles as the girdle
    /// carries them, then the girdle's own.
    pub muscle_definitions: Vec<MuscleDefinition>,
    /// How its shoulder girdle was assembled. Only with it fixed does the
    /// reference pose put every bone where the atlas draws it.
    pub girdle: Girdle,
}

fn vector(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

fn positive(owner: &str, quantity: &'static str, value: f64) -> Result<f64, ArmError> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(ArmError::NotPositive {
            owner: owner.into(),
            quantity,
            value,
        })
    }
}

/// The skeleton links of one body: one link per joint turn, the last carrying
/// the mass. Every link's frame is parallel to the world frame in the
/// reference pose and has its origin at the joint centre.
fn body_links(
    body: &BodyDefinition,
    parent: Option<(usize, Vector3<f64>)>,
    first_index: usize,
    coordinates: &mut Vec<Coordinate>,
) -> Result<Vec<LinkSpec>, ArmError> {
    let centre = vector(&body.joint_centre);
    let (parent_link, parent_origin) = match parent {
        Some((link, origin)) => (Some(link), origin),
        None => (None, Vector3::zeros()),
    };
    let com = vector(&body.centre_of_mass) - centre;
    let inertia = Matrix3::from_fn(|row, column| body.inertia[row][column]);
    let massless = |name: String, parent, joint, rotation, origin| LinkSpec {
        name,
        parent,
        joint,
        rotation_in_parent: rotation,
        origin_in_parent: origin,
        mass: 0.0,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::zeros(),
    };
    let mut links = Vec::with_capacity(body.joints.len().max(1));
    if body.joints.is_empty() {
        links.push(massless(
            body.name.clone(),
            parent_link,
            Joint::Fixed,
            Matrix3::identity(),
            centre - parent_origin,
        ));
    }
    for (step, joint) in body.joints.iter().enumerate() {
        // Axes are written with a limited number of digits, so allow for
        // that and restore unit length exactly.
        let written = vector(&joint.axis);
        if (written.norm() - 1.0).abs() > 1e-6 {
            return Err(ArmError::AxisNotUnit {
                coordinate: joint.coordinate.clone(),
                length: written.norm(),
            });
        }
        let axis = written.normalize();
        let [low, high] = joint.range;
        if !(low <= joint.reference_angle && joint.reference_angle <= high) {
            return Err(ArmError::ReferenceOutsideRange {
                coordinate: joint.coordinate.clone(),
                low,
                high,
                reference: joint.reference_angle,
            });
        }
        if coordinates.iter().any(|c| c.name == joint.coordinate) {
            return Err(ArmError::Duplicate {
                name: joint.coordinate.clone(),
            });
        }
        coordinates.push(Coordinate {
            name: joint.coordinate.clone(),
            reference: joint.reference_angle,
            range: joint.range,
        });
        let last = step + 1 == body.joints.len();
        let name = if last {
            body.name.clone()
        } else {
            format!("{}:{}", body.name, joint.coordinate)
        };
        // Turning (or sliding) back by the reference value puts the link
        // parallel to the world, at the joint centre, again when the
        // coordinate equals its reference value.
        let start = if step == 0 {
            centre - parent_origin
        } else {
            Vector3::zeros()
        };
        let (joint_type, rotation, origin) = match joint.kind {
            JointKind::Turn => (
                Joint::Revolute { axis },
                rotation_about(&axis, -joint.reference_angle),
                start,
            ),
            JointKind::Slide => (
                Joint::Prismatic { axis },
                Matrix3::identity(),
                start - axis * joint.reference_angle,
            ),
        };
        links.push(massless(
            name,
            if step == 0 {
                parent_link
            } else {
                Some(first_index + step - 1)
            },
            joint_type,
            rotation,
            origin,
        ));
    }
    if let Some(carrier) = links.last_mut() {
        carrier.mass = body.mass;
        carrier.com = com;
        carrier.inertia_about_com = inertia;
    }
    Ok(links)
}

fn muscle_path(muscle: &MuscleDefinition, bodies: &[Body]) -> Result<MusclePath, ArmError> {
    let path = path_on(&muscle.name, &muscle.points, &muscle.wraps, bodies)?;
    let path = match muscle.slack_end {
        None => path,
        Some(length) => path
            .with_slack_end(length)
            .map_err(|source| ArmError::Path {
                muscle: muscle.name.clone(),
                source,
            })?,
    };
    if muscle.parts.is_empty() {
        return Ok(path);
    }
    let parts = muscle
        .parts
        .iter()
        .map(|part| {
            Ok(PathPart {
                share: part.share,
                offset: part.offset,
                path: path_on(&muscle.name, &part.points, &part.wraps, bodies)?,
            })
        })
        .collect::<Result<Vec<_>, ArmError>>()?;
    Ok(path.with_parts(parts))
}

/// A path over the skeleton from points and wrapping surfaces given in the
/// reference pose. `owner` names the muscle or ligament in error messages.
pub fn path_on(
    owner: &str,
    path_points: &[PointDefinition],
    path_wraps: &[WrapDefinition],
    bodies: &[Body],
) -> Result<MusclePath, ArmError> {
    let find = |name: &str| {
        bodies
            .iter()
            .find(|body| body.name == name)
            .ok_or_else(|| ArmError::UnknownBody {
                owner: owner.into(),
                body: name.into(),
            })
    };
    let mut points = Vec::with_capacity(path_points.len());
    for point in path_points {
        let body = find(&point.body)?;
        points.push(PathPoint {
            link: body.link,
            location: vector(&point.at) - body.reference_origin,
        });
    }
    let turn = |sense: &WrapSense| match sense {
        WrapSense::Positive => Sense::Positive,
        WrapSense::Negative => Sense::Negative,
        WrapSense::Shortest => Sense::Shortest,
    };
    let mut wraps = Vec::with_capacity(path_wraps.len());
    let mut cams = Vec::new();
    for wrap in path_wraps {
        let body = find(&wrap.body)?;
        let obstacle = match &wrap.surface {
            Surface::Sphere { centre, radius } => Obstacle::Sphere {
                center: vector(centre) - body.reference_origin,
                radius: positive(owner, "a wrapping sphere's radius", *radius)?,
            },
            Surface::Cylinder {
                point,
                axis,
                radius,
                sense,
                least_turn,
                ends,
                held,
                rims,
                friction: _,
                cam,
            } => {
                if let Some(found) = cam {
                    let [a, b, c] = found.moment_arm;
                    cams.push(Cam {
                        wrap: wraps.len(),
                        zero: vector(&found.zero).normalize(),
                        extra: [c - found.pulley, b, a],
                        range: found.range,
                    });
                }
                let point = vector(point) - body.reference_origin;
                let axis = vector(axis).normalize();
                let radius = positive(owner, "a wrapping cylinder's radius", *radius)?;
                if *least_turn == 0.0 && ends.is_none() && !*held && !*rims {
                    Obstacle::Cylinder {
                        point,
                        axis,
                        radius,
                        sense: turn(sense),
                    }
                } else {
                    Obstacle::Spool {
                        point,
                        axis,
                        radius,
                        sense: turn(sense),
                        least_turn: *least_turn,
                        ends: ends.map(|[low, high]| (low, high)),
                        held: *held,
                        rims: *rims,
                    }
                }
            }
            Surface::EllipticCylinder {
                point,
                axis,
                major,
                radii,
            } => {
                let axis = vector(axis).normalize();
                // The major direction made exactly perpendicular to the axis.
                let major = vector(major);
                let major = (major - axis * axis.dot(&major)).normalize();
                Obstacle::EllipticCylinder {
                    point: vector(point) - body.reference_origin,
                    axis,
                    major,
                    radii: (
                        positive(owner, "an elliptic cylinder's radius", radii[0])?,
                        positive(owner, "an elliptic cylinder's radius", radii[1])?,
                    ),
                }
            }
            Surface::HeadAndNeck {
                centre,
                axis,
                radius,
                neck_radius,
            } => {
                let radius = positive(owner, "a head's radius", *radius)?;
                let neck_radius = positive(owner, "a neck's radius", *neck_radius)?;
                if neck_radius > radius {
                    return Err(ArmError::NotPositive {
                        owner: owner.into(),
                        quantity: "the head's radius less its neck's",
                        value: radius - neck_radius,
                    });
                }
                Obstacle::HeadAndNeck {
                    center: vector(centre) - body.reference_origin,
                    axis: vector(axis).normalize(),
                    radius,
                    neck_radius,
                }
            }
        };
        wraps.push(PathWrap {
            after_point: wrap.after_point,
            link: body.link,
            obstacle,
        });
    }
    MusclePath::with_wraps(points, wraps)
        .and_then(|path| path.with_cams(cams))
        .map_err(|source| ArmError::Path {
            muscle: owner.into(),
            source,
        })
}

impl ArmDefinition {
    /// The same arm with the named joint coordinates held at their
    /// reference angles, so that they are no longer coordinates.
    pub fn holding(mut self, coordinates: &[&str]) -> Self {
        for body in &mut self.bodies {
            body.joints
                .retain(|joint| !coordinates.contains(&joint.coordinate.as_str()));
        }
        self
    }

    /// The same arm with a point mass (kilograms) fixed at a landmark, for
    /// example a weight held at `grip`.
    pub fn carrying(self, landmark: &str, mass: f64) -> Result<Self, ArmError> {
        let mark = self
            .landmarks
            .iter()
            .find(|mark| mark.name == landmark)
            .ok_or_else(|| ArmError::UnknownLandmark(landmark.into()))?;
        let (owner, at) = (mark.body.clone(), vector(&mark.at));
        self.carrying_at(&owner, &at, mass)
    }

    /// The same arm with a point mass (kilograms) fixed to `owner` at `at`
    /// (reference pose, world).
    pub fn carrying_at(
        mut self,
        owner: &str,
        at: &Vector3<f64>,
        mass: f64,
    ) -> Result<Self, ArmError> {
        let at = *at;
        let landmark = owner;
        let body = self
            .bodies
            .iter_mut()
            .find(|body| body.name == owner)
            .ok_or_else(|| ArmError::UnknownBody {
                owner: landmark.into(),
                body: owner.into(),
            })?;
        let load = positive(landmark, "the carried mass", mass)?;
        let total = body.mass + load;
        let old_centre = vector(&body.centre_of_mass);
        let centre = (old_centre * body.mass + at * load) / total;
        // Parallel-axis theorem: move both parts' inertia to the new centre.
        let about = |mass: f64, offset: Vector3<f64>| {
            (Matrix3::identity() * offset.norm_squared() - offset * offset.transpose()) * mass
        };
        let inertia = Matrix3::from_fn(|row, column| body.inertia[row][column])
            + about(body.mass, old_centre - centre)
            + about(load, at - centre);
        body.mass = total;
        body.centre_of_mass = [centre.x, centre.y, centre.z];
        body.inertia = [0, 1, 2].map(|row| [0, 1, 2].map(|column| inertia[(row, column)]));
        Ok(self)
    }
}

impl Arm {
    /// Reads a definition from JSON text and assembles it.
    pub fn from_json(text: &str, tendon: Tendon) -> Result<Self, ArmError> {
        Self::assemble(serde_json::from_str(text)?, tendon)
    }

    /// The arm built from the anatomy atlas.
    pub fn atlas(tendon: Tendon) -> Result<Self, ArmError> {
        Self::from_json(ATLAS_ARM_JSON, tendon)
    }

    /// Builds the skeleton and its muscles from a definition, with the
    /// collar bone and shoulder blade moving where they can
    /// ([`Girdle::of`]).
    pub fn assemble(definition: ArmDefinition, tendon: Tendon) -> Result<Self, ArmError> {
        let girdle = Girdle::of(&definition);
        Self::assemble_with(definition, tendon, girdle)
    }

    /// As [`Self::assemble`], but with every bone where the atlas draws it
    /// in the reference pose, the collar bone and shoulder blade fixed: for
    /// work on the atlas's shapes.
    pub fn assemble_as_drawn(definition: ArmDefinition, tendon: Tendon) -> Result<Self, ArmError> {
        Self::assemble_with(definition, tendon, Girdle::Fixed)
    }

    /// The arm built from the anatomy atlas, with every bone where the atlas
    /// draws it ([`Self::assemble_as_drawn`]).
    pub fn atlas_as_drawn(tendon: Tendon) -> Result<Self, ArmError> {
        Self::atlas_with(tendon, Girdle::Fixed)
    }

    /// The arm built from the anatomy atlas with its shoulder girdle
    /// assembled as `girdle` says.
    pub fn atlas_with(tendon: Tendon, girdle: Girdle) -> Result<Self, ArmError> {
        Self::assemble_with(serde_json::from_str(ATLAS_ARM_JSON)?, tendon, girdle)
    }

    /// Builds the skeleton and its muscles from a definition, with the
    /// shoulder girdle assembled as `girdle` says ([`girdle`]).
    pub fn assemble_with(
        definition: ArmDefinition,
        tendon: Tendon,
        girdle: Girdle,
    ) -> Result<Self, ArmError> {
        let moving = match (girdle, &definition.girdle) {
            (Girdle::Fixed, _) => None,
            (Girdle::Rhythm, Some(found)) => Some(found.clone()),
            (Girdle::Rhythm, None) => {
                return Err(ArmError::Girdle("the definition has no girdle".into()))
            }
        };
        if definition.schema != SCHEMA {
            return Err(ArmError::Schema {
                found: definition.schema,
            });
        }
        let mut links: Vec<LinkSpec> = Vec::new();
        let mut bodies: Vec<Body> = Vec::new();
        let mut coordinates = Vec::new();
        let mut head_slides: Vec<usize> = Vec::new();
        let mut head_centre: Option<Vector3<f64>> = None;
        let mut carpus_drives: Vec<(usize, std::sync::Arc<dyn biomech::drive::Drive>)> = Vec::new();
        let mut row_parent: Option<String> = None;
        for body in &definition.bodies {
            if bodies.iter().any(|known| known.name == body.name) {
                return Err(ArmError::Duplicate {
                    name: body.name.clone(),
                });
            }
            let parent = match &body.parent {
                Some(name) => {
                    let found =
                        bodies
                            .iter()
                            .find(|known| &known.name == name)
                            .ok_or_else(|| ArmError::UnknownParent {
                                body: body.name.clone(),
                                parent: name.clone(),
                            })?;
                    Some((found.link, found.reference_origin))
                }
                None => None,
            };
            if body.mass < 0.0 || !body.mass.is_finite() {
                return Err(ArmError::NotPositive {
                    owner: body.name.clone(),
                    quantity: "mass",
                    value: body.mass,
                });
            }
            let parent = match (&moving, parent) {
                (Some(found), Some((link, origin)))
                    if body.joints.iter().any(|j| j.coordinate == found.flexion) =>
                {
                    // The head of the humerus rides on the shoulder blade:
                    // three driven slides carry the joint centre.
                    let centre = vector(&body.joint_centre);
                    for (step, axis) in [Vector3::x(), Vector3::y(), Vector3::z()]
                        .into_iter()
                        .enumerate()
                    {
                        head_slides.push(links.len());
                        links.push(girdle_link(
                            format!("{}:glenohumeral:{step}", body.name),
                            if step == 0 { link } else { links.len() - 1 },
                            Joint::Prismatic { axis },
                            Matrix3::identity(),
                            if step == 0 {
                                centre - origin
                            } else {
                                Vector3::zeros()
                            },
                        ));
                    }
                    head_centre = Some(centre);
                    Some((links.len() - 1, centre))
                }
                (_, parent) => parent,
            };
            // The two-row wrist in series (an option, [`carpus`]): the
            // proximal row's driven turns come between the radius and the
            // hand, which then turns about the midcarpal centre.
            let mut row: Option<Body> = None;
            let mut moved: Option<BodyDefinition> = None;
            let mut parent = parent;
            if let (Some(found), Some(on)) = (&definition.carpus, parent) {
                if found.series && row_parent.is_none() && carpus::carries_wrist(found, body) {
                    let free = carpus::wrist_indices(found, body, coordinates.len());
                    let rows = carpus::row_links(found, on, free, &mut links)?;
                    carpus_drives.extend(rows.drives);
                    let (hand_link, centre) = rows.hand_parent.ok_or_else(|| {
                        ArmError::Carpus("the series wrist built no midcarpal joint".into())
                    })?;
                    let mut hand = body.clone();
                    hand.joint_centre = [centre.x, centre.y, centre.z];
                    hand.meshes.retain(|mesh| !found.row_meshes.contains(mesh));
                    moved = Some(hand);
                    parent = Some((hand_link, centre));
                    row = Some(Body {
                        name: carpus::PROXIMAL_ROW.into(),
                        link: rows.row_link,
                        reference_origin: vector(&found.radiocarpal_centre),
                        meshes: found.row_meshes.clone(),
                    });
                    row_parent = Some(body.parent.clone().unwrap_or_default());
                }
            }
            let body = moved.as_ref().unwrap_or(body);
            links.extend(body_links(body, parent, links.len(), &mut coordinates)?);
            // The row is listed before the hand (as beside it, after its
            // parent), so that the bodies' meshes keep the model file's order.
            bodies.extend(row);
            bodies.push(Body {
                name: body.name.clone(),
                link: links.len() - 1,
                reference_origin: vector(&body.joint_centre),
                meshes: body.meshes.clone(),
            });
        }
        // The two-row wrist as measured (the default, [`carpus`]): the hand
        // keeps turning on the radius about its own centre, and the
        // proximal row's driven turns hang from the radius after every
        // other link, so that no other link changes.
        if let Some(found) = definition.carpus.as_ref().filter(|found| !found.series) {
            let hand = definition
                .bodies
                .iter()
                .find(|body| body.parent.is_some() && carpus::carries_wrist(found, body));
            if let Some(hand) = hand {
                let parent_name = hand.parent.clone().unwrap_or_default();
                let on = bodies
                    .iter()
                    .find(|known| known.name == parent_name)
                    .map(|known| (known.link, known.reference_origin))
                    .ok_or_else(|| ArmError::Carpus(format!("no body `{parent_name}`")))?;
                let free = (
                    coordinates.iter().position(|c| c.name == found.flexion),
                    coordinates.iter().position(|c| c.name == found.deviation),
                );
                let rows = carpus::row_links(found, on, free, &mut links)?;
                carpus_drives.extend(rows.drives);
                if let Some(known) = bodies.iter_mut().find(|known| known.name == hand.name) {
                    known.meshes.retain(|mesh| !found.row_meshes.contains(mesh));
                }
                // Listed just after its parent, so that the bodies' meshes
                // keep the model file's order.
                let at = bodies
                    .iter()
                    .position(|known| known.name == parent_name)
                    .map_or(bodies.len(), |i| i + 1);
                bodies.insert(
                    at,
                    Body {
                        name: carpus::PROXIMAL_ROW.into(),
                        link: rows.row_link,
                        reference_origin: vector(&found.radiocarpal_centre),
                        meshes: found.row_meshes.clone(),
                    },
                );
            }
        }
        // The pisiform as its own body (carpus round 2): two driven turns
        // from the hand's parent (the radius), after every other link,
        // listed just after the proximal row.
        if let Some((found, pisiform)) = definition
            .carpus
            .as_ref()
            .and_then(|found| found.pisiform.as_ref().map(|p| (found, p)))
        {
            // The body that carries the wrist, or, with both wrist
            // coordinates held, the hand (its turns are then constant).
            let hand = definition
                .bodies
                .iter()
                .find(|body| body.parent.is_some() && carpus::carries_wrist(found, body))
                .or_else(|| definition.bodies.iter().find(|body| body.name == "hand"))
                .ok_or_else(|| ArmError::Carpus("no body carries the wrist".into()))?;
            let parent_name = hand.parent.clone().unwrap_or_default();
            let on = bodies
                .iter()
                .find(|known| known.name == parent_name)
                .map(|known| (known.link, known.reference_origin))
                .ok_or_else(|| ArmError::Carpus(format!("no body `{parent_name}`")))?;
            let free = (
                coordinates.iter().position(|c| c.name == found.flexion),
                coordinates.iter().position(|c| c.name == found.deviation),
            );
            if let Some((drives, link)) = carpus::pisiform_links(found, on, free, &mut links)? {
                carpus_drives.extend(drives);
                for known in &mut bodies {
                    known.meshes.retain(|mesh| *mesh != pisiform.mesh);
                }
                let at = bodies
                    .iter()
                    .position(|known| known.name == carpus::PROXIMAL_ROW)
                    .map_or(bodies.len(), |i| i + 1);
                bodies.insert(
                    at,
                    Body {
                        name: carpus::PISIFORM.into(),
                        link,
                        reference_origin: vector(&pisiform.centre),
                        meshes: vec![pisiform.mesh.clone()],
                    },
                );
            }
        }
        let mut skeleton = Multibody::new(&links, vector(&definition.gravity))?;
        let mut muscle_definitions = definition.muscles.clone();
        // Carpus round 3: a point held on the proximal row (extensor carpi
        // ulnaris over the triquetrum) rides with the hand where the arm has
        // no row: with both wrist coordinates held at their reference angles
        // the row and the hand stand still together on the radius.
        if !bodies
            .iter()
            .any(|known| known.name == carpus::PROXIMAL_ROW)
        {
            for point in muscle_definitions
                .iter_mut()
                .flat_map(|muscle| muscle.points.iter_mut())
            {
                if point.body == carpus::PROXIMAL_ROW {
                    point.body = "hand".into();
                }
            }
        }
        if let Some(found) = &moving {
            let centre = head_centre.ok_or_else(|| {
                ArmError::Girdle(format!(
                    "no body carries the coordinate `{}`",
                    found.flexion
                ))
            })?;
            skeleton = girdle_skeleton(
                found,
                &links,
                &head_slides,
                centre,
                &coordinates,
                &mut bodies,
                vector(&definition.gravity),
            )?;
            carry_on_girdle(found, &mut muscle_definitions)?;
            muscle_definitions.extend(found.muscles.iter().cloned());
        }
        if let (Some(found), Some(parent)) = (&definition.carpus, &row_parent) {
            carpus::carry_wraps(found, parent, &mut muscle_definitions);
        }
        if !carpus_drives.is_empty() {
            skeleton = skeleton.with_drives(carpus_drives)?;
        }

        if let Some(to) = definition.fibres.passive.measured_to {
            positive("fibres", "passive curve's measured range", to)?;
        }
        let activation = &definition.activation;
        let mut muscles = Vec::with_capacity(muscle_definitions.len());
        for muscle in &muscle_definitions {
            if muscles
                .iter()
                .any(|known: &Muscle| known.name == muscle.name)
            {
                return Err(ArmError::Duplicate {
                    name: muscle.name.clone(),
                });
            }
            let name = &muscle.name;
            let parameters = MuscleParameters {
                tendon_strain_at_one_norm_force: positive(
                    name,
                    "tendon strain at peak force",
                    muscle.tendon_strain_at_peak_force,
                )?,
                force_velocity: ForceVelocity {
                    constants: definition.fibres.force_velocity,
                },
                passive_force_length: biomech::muscle::curves::PassiveForceLength {
                    shape: positive(name, "passive curve shape", definition.fibres.passive.shape)?,
                    strain_at_one: positive(
                        name,
                        "passive strain at peak force",
                        definition.fibres.passive.strain_at_peak_force,
                    )?,
                },
                ..MuscleParameters::new(
                    positive(name, "peak force", muscle.peak_force)?,
                    positive(name, "optimal fibre length", muscle.optimal_fibre_length)?,
                    positive(name, "tendon slack length", muscle.tendon_slack_length)?,
                    muscle.pennation,
                )
            };
            muscles.push(Muscle {
                name: name.clone(),
                parameters,
                path: muscle_path(muscle, &bodies)?,
                activation_time: positive(name, "activation time", activation.activation_time_s)?,
                deactivation_time: positive(
                    name,
                    "deactivation time",
                    activation.deactivation_time_s,
                )?,
                activation_smoothing: activation.smoothing,
            });
        }
        let mut model = Model::new(skeleton, muscles, tendon);
        if let Some(found) = &moving {
            let mut lines = girdle::capsule_lines(found, &bodies)?;
            // Capsule round C1: the membrane, when on, in place of the lines
            // it replaces (staged: off in the committed model).
            let membrane = match &found.capsule_membrane {
                Some(definition) if definition.on => {
                    lines.retain(|line| !definition.replaces.contains(&line.name));
                    Some(capsule_membrane::CapsuleMembrane::new(
                        definition,
                        &bodies,
                        model.skeleton().link_count(),
                    )?)
                }
                _ => None,
            };
            let mut elements: Vec<std::sync::Arc<dyn biomech::joint::ForceElement>> = lines
                .into_iter()
                .map(|line| {
                    std::sync::Arc::new(line) as std::sync::Arc<dyn biomech::joint::ForceElement>
                })
                .collect();
            if let Some(membrane) = membrane {
                elements.push(std::sync::Arc::new(membrane));
            }
            if !elements.is_empty() {
                model = model.with_elements(elements);
            }
        }
        let mut arm = Self {
            model,
            coordinates,
            bodies,
            definition,
            muscle_definitions,
            girdle,
        };
        // An object held in the handle (`ArmDefinition::grasping`).
        let held = grasp::held_elements(&arm)?;
        if !held.is_empty() {
            arm.model = arm.model.with_elements(held);
        }
        // The digits' own joint moments (hand stage H2, `ArmDefinition::with_hand`).
        let capsules = hand::passive_elements(&arm)?;
        if !capsules.is_empty() {
            arm.model = arm.model.with_elements(capsules);
        }
        Ok(arm)
    }

    /// The joint coordinates of the reference pose.
    pub fn reference_pose(&self) -> DVector<f64> {
        DVector::from_iterator(
            self.coordinates.len(),
            self.coordinates.iter().map(|c| c.reference),
        )
    }

    /// Index of a joint coordinate by name.
    pub fn coordinate(&self, name: &str) -> Option<usize> {
        self.coordinates.iter().position(|c| c.name == name)
    }

    pub fn body(&self, name: &str) -> Option<&Body> {
        self.bodies.iter().find(|body| body.name == name)
    }

    /// Index of a muscle by name.
    pub fn muscle(&self, name: &str) -> Option<usize> {
        self.model.muscles().iter().position(|m| m.name == name)
    }

    /// The radius of the curve `muscle`'s first held cylinder holds it on,
    /// as coordinate `coordinate` turns the joint in pose `q`, metres, or
    /// `None` when the muscle has no held cylinder (hand H2s). A held
    /// spool's own lever is its radius; where a cam shapes the tendon's
    /// measured levers (hand H2r: FDS and FDP at the wrist), the cam adds
    /// [`Cam::extra_arm`] at its angle in the pose, times the turn of that
    /// angle per radian of the coordinate (a central difference over
    /// ±0.5°), since the cam's angle follows the path's point after the
    /// spool, which need not turn as fast as the coordinate. This is the
    /// construction's own radius, for the held-tendon checks; it is not a
    /// measurement.
    pub fn held_radius(
        &self,
        muscle: &str,
        coordinate: usize,
        q: &DVector<f64>,
    ) -> Result<Option<f64>, ArmError> {
        let Some(definition) = self.muscle_definitions.iter().find(|m| m.name == muscle) else {
            return Err(ArmError::UnknownMuscle(muscle.into()));
        };
        let Some((wrap, radius)) =
            definition
                .wraps
                .iter()
                .enumerate()
                .find_map(|(k, wrap)| match wrap.surface {
                    Surface::Cylinder {
                        radius, held: true, ..
                    } => Some((k, radius)),
                    _ => None,
                })
        else {
            return Ok(None);
        };
        let path = &self
            .model
            .muscles()
            .iter()
            .find(|m| m.name == muscle)
            .ok_or_else(|| ArmError::UnknownMuscle(muscle.into()))?
            .path;
        let Some(cam) = path.cams().iter().find(|cam| cam.wrap == wrap) else {
            return Ok(Some(radius));
        };
        let skeleton = self.model.skeleton();
        let angle = |q: &DVector<f64>| -> Result<f64, ArmError> {
            path.cam_angle(cam, &skeleton.kinematics(q)?)
                .map_err(|source| ArmError::Path {
                    muscle: muscle.into(),
                    source,
                })
        };
        let step = 0.5_f64.to_radians();
        let mut before = q.clone();
        let mut after = q.clone();
        before[coordinate] -= step;
        after[coordinate] += step;
        let rate = (angle(&after)? - angle(&before)?) / (2.0 * step);
        Ok(Some(radius + cam.extra_arm(angle(q)?) * rate.abs()))
    }

    /// Where a point given in the reference pose is when the skeleton is in
    /// the pose `kinematics`, for a point that moves with `body`.
    pub fn carried(
        &self,
        body: &Body,
        reference_position: &Vector3<f64>,
        kinematics: &Kinematics,
    ) -> Result<Vector3<f64>, ArmError> {
        Ok(kinematics.point(body.link, &(reference_position - body.reference_origin))?)
    }
}
