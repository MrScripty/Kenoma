//! The arm with its real elbow as the labs use it: every joint but the
//! elbow held in the atlas pose, and the pieces of the joint drawn from the
//! simulator's own description of them.
//!
//! The bone surfaces are the three atlas bones the skeleton labs draw
//! (`crates/biomech_labs/assets/README.md`). The arm model's world frame is
//! the atlas's own in metres with x forward, y up and z to the subject's
//! right, so a bone vertex is placed by converting units and axes and then
//! following the link that carries the bone.

use biomech::joint::contact::{ContactState, Profile};
use biomech::joint::statics::{StaticIterate, StaticSettings, StaticsError};
use biomech::model::Tendon;
use biomech::multibody::Kinematics;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::real_elbow::{
    ElbowDefinition, ElbowError, ElbowOptions, ElbowState, Loads, RealElbow, ATLAS_ELBOW_JSON,
};
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use nalgebra::{DVector, Vector3};

use super::kit::{arrow, capsule, label, model_error, point, trimmed};
use crate::view::{Item, Role};
use crate::LabError;

const HUMERUS_OBJ: &str = include_str!("../../../assets/bones/humerus.obj");
const RADIUS_OBJ: &str = include_str!("../../../assets/bones/radius.obj");
/// The ulna as the model has it (joint round 14), not the atlas's.
const ULNA_OBJ: &str = biomech_arm::bone_surfaces::ULNA_OBJ;

/// Every joint but the elbow is held in the atlas pose: upper arm hanging,
/// forearm with the palm forward.
const HELD: [&str; 6] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "forearm_pronation",
    "wrist_flexion",
    "wrist_deviation",
];

/// The two definition files of the atlas arm, read once.
pub(super) struct Definitions {
    arm: ArmDefinition,
    pub(super) elbow: ElbowDefinition,
}

impl Definitions {
    pub(super) fn load() -> Result<Self, LabError> {
        Ok(Self {
            arm: serde_json::from_str(ATLAS_ARM_JSON).map_err(model_error)?,
            elbow: serde_json::from_str(ATLAS_ELBOW_JSON).map_err(model_error)?,
        })
    }

    /// The arm with its real elbow, with or without gravity, carrying
    /// `carried` kilograms in the hand.
    pub(super) fn assemble(
        &self,
        options: &ElbowOptions,
        gravity: bool,
        carried: f64,
    ) -> Result<RealElbow, LabError> {
        let mut arm = self.arm.clone();
        if !gravity {
            arm.gravity = [0.0; 3];
        }
        let mut arm = arm.holding(&HELD);
        if carried > 0.0 {
            arm = arm.carrying("grip", carried).map_err(model_error)?;
        }
        RealElbow::assemble(arm, self.elbow.clone(), Tendon::Rigid, options).map_err(model_error)
    }

    /// The same arm with its elbow as a hinge about `axis` through `point`
    /// (world frame, reference pose), for following the ligaments' paths on
    /// a forearm that turns about one fixed line.
    pub(super) fn hinged_about(
        &self,
        point: &Vector3<f64>,
        axis: &Vector3<f64>,
    ) -> Result<Arm, LabError> {
        let mut arm = self.arm.clone().holding(&HELD);
        let ulna = arm
            .bodies
            .iter_mut()
            .find(|body| body.name == self.elbow.ulna)
            .ok_or_else(|| model_error("the arm has no ulna"))?;
        ulna.joint_centre = [point.x, point.y, point.z];
        let axis = axis.normalize();
        for joint in &mut ulna.joints {
            joint.axis = [axis.x, axis.y, axis.z];
        }
        Arm::assemble(arm, Tendon::Rigid).map_err(model_error)
    }
}

impl Definitions {
    /// Where the wrist is in the reference pose, in the world frame.
    pub(super) fn wrist(&self) -> Result<Vector3<f64>, LabError> {
        self.arm
            .landmarks
            .iter()
            .find(|mark| mark.name == "wrist_centre")
            .map(|mark| Vector3::from(mark.at))
            .ok_or_else(|| model_error("the arm has no wrist landmark"))
    }

    /// The forearm's long axis in the reference pose, pointing from the
    /// wrist towards the elbow: the axis the radius turns about.
    pub(super) fn forearm_axis(&self) -> Result<Vector3<f64>, LabError> {
        self.arm
            .bodies
            .iter()
            .find(|body| body.name == self.elbow.radius)
            .and_then(|body| body.joints.first())
            .map(|joint| Vector3::from(joint.axis).normalize())
            .ok_or_else(|| model_error("the radius has no rotation axis"))
    }
}

/// Where a point of `body`, given in the reference pose, is in pose `q`.
pub(super) fn carried(
    elbow: &RealElbow,
    body: &str,
    reference_position: &Vector3<f64>,
    q: &DVector<f64>,
) -> Result<Vector3<f64>, LabError> {
    let arm = &elbow.arm;
    let body = arm
        .body(body)
        .ok_or_else(|| model_error(format!("the arm has no body `{body}`")))?;
    let kinematics = arm.model.skeleton().kinematics(q).map_err(model_error)?;
    arm.carried(body, reference_position, &kinematics)
        .map_err(model_error)
}

/// The whole joint in pose `q`: the three bones, the cartilage surfaces of
/// the humerus, every ligament bundle coloured by its strain and labelled
/// with it, and the push of the forearm on the humerus through each pair of
/// joint surfaces. `force_scale` sets the length of the force arrows (see
/// [`contact_arrow`]).
pub(super) fn joint_scene(
    drawing: &Drawing,
    elbow: &RealElbow,
    q: &DVector<f64>,
    state: &ElbowState,
    failure: f64,
    force_scale: f64,
) -> Result<Vec<Item>, LabError> {
    let kinematics = elbow
        .arm
        .model
        .skeleton()
        .kinematics(q)
        .map_err(model_error)?;
    let mut scene = drawing.bones(&kinematics)?;
    scene.extend(drawing.cartilage(&kinematics)?);
    scene.extend(ligament_items(state, failure, true));
    for (contact, name) in [
        (Some(&state.humeroulnar), "ulna pushes"),
        (state.humeroradial.as_ref(), "radius pushes"),
    ] {
        if let Some(contact) = contact {
            scene.extend(contact_arrow(contact, &drawing.centre, force_scale, name));
        }
    }
    Ok(scene)
}

/// One element of a joint-coordinate vector, zero when out of range.
pub(super) fn coordinate(q: &DVector<f64>, index: usize) -> f64 {
    q.get(index).copied().unwrap_or(0.0)
}

pub(super) fn set_coordinate(q: &mut DVector<f64>, index: usize, value: f64) {
    if let Some(slot) = q.get_mut(index) {
        *slot = value;
    }
}

/// The pose with the elbow flexed to `degrees` and its other five freedoms at zero.
pub(super) fn hinge_pose(elbow: &RealElbow, degrees: f64) -> DVector<f64> {
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    set_coordinate(&mut q, elbow.coordinates.flexion, degrees.to_radians());
    q
}

/// A search for the pose in which the elbow's five loose freedoms balance.
pub(super) struct Search {
    /// The balance pose, when there is one.
    pub(super) balance: Option<DVector<f64>>,
    /// The starting pose and the pose after every accepted step.
    pub(super) path: Vec<StaticIterate>,
}

/// A search that runs out of steps is still taken to have found balance
/// when what is left out of balance is below this, in joules. Measured over
/// the solver's steps of 1 mm and 0.05 rad it is a force of a thousandth of
/// a newton or a moment of 0.00002 N·m. A joint whose ligaments and
/// cartilage are all slack has nothing to pull it to one exact pose, and
/// its search ends this way.
const NEARLY_BALANCED: f64 = 1e-6;

/// Steps a search may take. A held joint settles in about ten; a joint
/// that is opening without limit is given up on after this many.
const MOST_STEPS: usize = 120;

/// Searches for the pose in which the elbow's five loose freedoms balance
/// under `loads`, starting from `start`. There is no balance when the joint
/// opens until the search gives up or until a ligament's path would run
/// through the bone it passes round.
pub(super) fn search(
    elbow: &RealElbow,
    start: &DVector<f64>,
    loads: &Loads,
) -> Result<Search, LabError> {
    let mut path = Vec::new();
    let settings = StaticSettings {
        max_iterations: MOST_STEPS,
        ..StaticSettings::default()
    };
    let found = elbow.settle_observed(
        start,
        &elbow.coordinates.loose(),
        loads,
        settings,
        &mut |iterate| path.push(iterate.clone()),
    );
    match found {
        Ok(found) => Ok(Search {
            balance: Some(found.q),
            path,
        }),
        Err(ElbowError::Statics(
            StaticsError::NotConverged { .. } | StaticsError::Element(_) | StaticsError::Applied(_),
        )) => Ok(Search {
            balance: path
                .last()
                .filter(|last| last.imbalance <= NEARLY_BALANCED)
                .map(|last| last.q.clone()),
            path,
        }),
        Err(error) => Err(model_error(error)),
    }
}

/// The balance pose of [`search`], or `None` when there is none.
pub(super) fn settle(
    elbow: &RealElbow,
    start: &DVector<f64>,
    loads: &Loads,
) -> Result<Option<DVector<f64>>, LabError> {
    Ok(search(elbow, start, loads)?.balance)
}

/// Atlas millimetres (x left, y back, z up) to world metres (x forward, y up, z right).
fn to_world(atlas: [f64; 3]) -> Vector3<f64> {
    let [x, y, z] = atlas;
    Vector3::new(-y, z, -x) * 1e-3
}

/// One bone surface in the frame of the link that carries it.
struct Bone {
    link: usize,
    vertices: Vec<Vector3<f64>>,
    triangles: Vec<[u32; 3]>,
}

impl Bone {
    /// Reads an atlas surface and keeps the triangles that lie wholly within
    /// `reach` metres of `centre` (world frame, reference pose).
    fn parse(
        text: &str,
        link: usize,
        origin: &Vector3<f64>,
        centre: &Vector3<f64>,
        reach: f64,
    ) -> Result<Self, LabError> {
        let malformed = || LabError::Model("a bone surface file is malformed".into());
        let (mut all, mut faces) = (Vec::new(), Vec::new());
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            match parts.next() {
                Some("v") => {
                    let mut atlas = [0.0; 3];
                    for value in &mut atlas {
                        *value = parts
                            .next()
                            .and_then(|token| token.parse().ok())
                            .ok_or_else(malformed)?;
                    }
                    all.push(to_world(atlas));
                }
                Some("f") => {
                    let mut corners = [0_usize; 3];
                    for corner in &mut corners {
                        // "12", "12/3" and "12//7" all start with the vertex number.
                        let index: usize = parts
                            .next()
                            .and_then(|token| token.split('/').next())
                            .and_then(|token| token.parse().ok())
                            .ok_or_else(malformed)?;
                        *corner = index.checked_sub(1).ok_or_else(malformed)?;
                    }
                    faces.push(corners);
                }
                _ => {}
            }
        }
        // Keep the near triangles and renumber the vertices they use.
        let mut renumbered: Vec<Option<u32>> = vec![None; all.len()];
        let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
        for corners in faces {
            let mut near = [Vector3::zeros(); 3];
            for (slot, index) in near.iter_mut().zip(corners) {
                *slot = *all.get(index).ok_or_else(malformed)?;
            }
            if near.iter().any(|p| (p - centre).norm() > reach) {
                continue;
            }
            let mut triangle = [0_u32; 3];
            for ((slot, index), position) in triangle.iter_mut().zip(corners).zip(near) {
                let entry = renumbered.get_mut(index).ok_or_else(malformed)?;
                *slot = match entry {
                    Some(number) => *number,
                    None => {
                        let number = vertices.len() as u32;
                        vertices.push(position - origin);
                        *entry = Some(number);
                        number
                    }
                };
            }
            triangles.push(triangle);
        }
        if triangles.is_empty() {
            return Err(malformed());
        }
        Ok(Self {
            link,
            vertices,
            triangles,
        })
    }

    fn item(&self, kinematics: &Kinematics) -> Result<Item, LabError> {
        // A hundredth of a millimetre is finer than any screen and keeps the frame small.
        let round = |value: f64| (value * 1e5).round() / 1e5;
        let mut vertices = Vec::with_capacity(self.vertices.len());
        for local in &self.vertices {
            let world = kinematics.point(self.link, local).map_err(model_error)?;
            vertices.push([round(world.x), round(world.y), round(world.z)]);
        }
        Ok(Item::Mesh {
            vertices,
            triangles: self.triangles.clone(),
            role: Role::Bone,
        })
    }
}

/// The parts of the three atlas bones near the elbow, and the smooth
/// cartilage surfaces of the humerus, ready to be drawn in any pose.
pub(super) struct Drawing {
    bones: Vec<Bone>,
    /// The cartilage surface of the trochlea as a mesh in the humerus's frame.
    trochlea: Bone,
    /// Centre (humerus frame) and radius of the capitellum's cartilage surface.
    capitellum: (Vector3<f64>, f64),
    humerus: usize,
    /// Elbow centre of the hinged arm in the world frame, reference pose.
    pub(super) centre: Vector3<f64>,
}

impl Drawing {
    /// The drawing for `arm`, whose elbow is described by `definition`.
    /// `reach` is how far from the elbow centre the bones are drawn, in metres.
    pub(super) fn load(
        arm: &Arm,
        definition: &ElbowDefinition,
        reach: f64,
    ) -> Result<Self, LabError> {
        let body = |name: &str| {
            arm.body(name)
                .map(|body| (body.link, body.reference_origin))
                .ok_or_else(|| model_error(format!("the arm has no body `{name}`")))
        };
        let (humerus, humerus_origin) = body(&definition.humerus)?;
        let (ulna, ulna_origin) = body(&definition.ulna)?;
        let (radius, radius_origin) = body(&definition.radius)?;
        // The elbow centre of the hinged arm: the point every axis of the
        // elbow's joints passes through.
        let centre = arm
            .definition
            .landmarks
            .iter()
            .find(|mark| mark.name == "elbow_centre")
            .map_or(ulna_origin, |mark| Vector3::from(mark.at));
        let bones = vec![
            Bone::parse(HUMERUS_OBJ, humerus, &humerus_origin, &centre, reach)?,
            Bone::parse(ULNA_OBJ, ulna, &ulna_origin, &centre, reach)?,
            Bone::parse(RADIUS_OBJ, radius, &radius_origin, &centre, reach)?,
        ];
        // The trochlea's cartilage surface: rings of its profile turned about its axis.
        let pair = &definition.humeroulnar;
        let (point, axis) = (
            Vector3::from(pair.axis_point) - humerus_origin,
            Vector3::from(pair.axis).normalize(),
        );
        let profile = Profile {
            centre: pair.profile_centre,
            half_width: pair.profile_half_width,
            coefficients: pair.profile_coefficients.clone(),
            ramp: pair.profile_ramp.unwrap_or(0.0),
        };
        let (first, last) = profile.range();
        let helper = if axis.x.abs() < 0.9 {
            Vector3::x()
        } else {
            Vector3::y()
        };
        let across = axis.cross(&helper).normalize();
        let side = axis.cross(&across);
        const ALONG: u32 = 16;
        const AROUND: u32 = 32;
        let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
        for i in 0..=ALONG {
            let s = first + (last - first) * f64::from(i) / f64::from(ALONG);
            let (r, _, _) = profile.at(s);
            for j in 0..AROUND {
                let angle = std::f64::consts::TAU * f64::from(j) / f64::from(AROUND);
                vertices.push(point + axis * s + (across * angle.cos() + side * angle.sin()) * r);
            }
        }
        for i in 0..ALONG {
            for j in 0..AROUND {
                let next = (j + 1) % AROUND;
                let (a, b) = (i * AROUND + j, i * AROUND + next);
                let (c, d) = ((i + 1) * AROUND + j, (i + 1) * AROUND + next);
                triangles.push([a, b, d]);
                triangles.push([a, d, c]);
            }
        }
        let ball = &definition.humeroradial;
        Ok(Self {
            bones,
            trochlea: Bone {
                link: humerus,
                vertices,
                triangles,
            },
            capitellum: (Vector3::from(ball.centre) - humerus_origin, ball.radius),
            humerus,
            centre,
        })
    }

    /// The three bones in the pose `kinematics`.
    pub(super) fn bones(&self, kinematics: &Kinematics) -> Result<Vec<Item>, LabError> {
        self.bones
            .iter()
            .map(|bone| bone.item(kinematics))
            .collect()
    }

    /// The cartilage surfaces of the humerus: the trochlea and the capitellum.
    pub(super) fn cartilage(&self, kinematics: &Kinematics) -> Result<Vec<Item>, LabError> {
        let mut trochlea = self.trochlea.item(kinematics)?;
        if let Item::Mesh { role, .. } = &mut trochlea {
            *role = Role::Cartilage;
        }
        let centre = kinematics
            .point(self.humerus, &self.capitellum.0)
            .map_err(model_error)?;
        Ok(vec![
            trochlea,
            Item::Sphere {
                center: point(&centre),
                radius: self.capitellum.1,
                role: Role::Cartilage,
            },
        ])
    }
}

/// The name a ligament bundle goes by in the book.
pub(super) fn bundle_name(name: &str) -> &'static str {
    match name {
        "mcl_anterior_bundle_anterior_band" => "anterior band",
        "mcl_anterior_bundle_posterior_band" => "posterior band",
        "mcl_posterior_bundle" => "posterior bundle",
        "lcl_radial" => "radial collateral",
        "lcl_lateral_ulnar" => "lateral ulnar collateral",
        _ => "ligament",
    }
}

/// The role a bundle is drawn in: slack, taut, or stretched past the strain
/// at which the anterior bundle has been measured to fail.
pub(super) fn bundle_role(strain: f64, failure: f64) -> Role {
    if strain <= 0.0 {
        Role::Reference
    } else if strain < failure {
        Role::Ligament
    } else {
        Role::Force
    }
}

/// Every ligament bundle as a cord between its attachments, coloured by its
/// strain; with `labelled`, each bundle under tension is named with its strain.
pub(super) fn ligament_items(state: &ElbowState, failure: f64, labelled: bool) -> Vec<Item> {
    let mut items = Vec::new();
    for (name, bundle) in &state.ligaments {
        let role = bundle_role(bundle.strain, failure);
        let radius = if bundle.strain > 0.0 { 0.0011 } else { 0.0006 };
        for pair in bundle.points.windows(2) {
            if let [from, to] = pair {
                items.push(capsule(from, to, radius, role));
            }
        }
        // Only the bundles that carry load are named, to keep the picture
        // readable; a slack bundle is a thin grey line.
        if labelled && bundle.tension > 0.0 {
            if let (Some(first), Some(last)) = (bundle.points.first(), bundle.points.last()) {
                let text = format!(
                    "{} {} %",
                    bundle_name(name),
                    trimmed(100.0 * bundle.strain, 1)
                );
                items.push(label(&((first + last) * 0.5), text));
            }
        }
    }
    items
}

/// The push of the forearm on the humerus through one pair of joint
/// surfaces, drawn on its line of action with its tip where that line
/// passes nearest `near` and named at its tail. The arrow's length is `scale` metres times the
/// square root of the force in newtons, so that a push of a few newtons and
/// one of a few hundred can both be seen coming out of the bone.
pub(super) fn contact_arrow(
    contact: &ContactState,
    near: &Vector3<f64>,
    scale: f64,
    name: &str,
) -> Vec<Item> {
    let force = contact.force_on_surface;
    let size = force.norm();
    if size < 1e-6 {
        return Vec::new();
    }
    // The point of the line of action nearest the origin, then slid along
    // the line to the point nearest `near`.
    let foot = force.cross(&contact.moment_on_surface) / (size * size);
    let direction = force / size;
    let at = foot + direction * (near - foot).dot(&direction);
    // The arrow is named at its tail, clear of the crowded joint.
    let tail = at - direction * (size.sqrt() * scale);
    vec![
        arrow(&tail, &at, Role::Force, ""),
        label(&tail, format!("{name} {} N", trimmed(size, 0))),
    ]
}
