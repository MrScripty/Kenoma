//! The shoulder girdle moved by a shoulder rhythm (issue I21).
//!
//! The collar bone (clavicle) turns about the sternoclavicular centre and the
//! shoulder blade (scapula) about the acromioclavicular centre, which the
//! collar bone carries. Each bone's orientation against the thorax is given
//! by its three ISB angles (Y–X′–Z″; Wu et al. 2005), and each angle is a
//! straight-line function of how far the humerus is raised from the trunk:
//!
//! ```text
//! angle = rest + rhythm · (E(e) − E(e₀)),   e = acos(cos f · cos a)
//! ```
//!
//! with `f` and `a` the arm's flexion and abduction coordinates (the
//! elevation formula of report R6, exact for this model's axes) and `e₀` the
//! rest elevation. `E(e) = e − e_b/2` above `e_b` and `e²/(2 e_b)` below it,
//! so that the rhythm is smooth where the arm hangs, and flexion below zero
//! counts as `f·exp(f/δ)` so that the girdle stays near rest when the arm is
//! taken backwards (R6's chosen rule, made smooth). The head of the humerus
//! is carried by the shoulder blade: its centre moves with the girdle while
//! the humerus keeps its orientation against the thorax, so the three
//! shoulder coordinates still measure the humerus against the trunk.
//!
//! In the skeleton the girdle is massless and its joints are driven
//! ([`biomech::drive`]): the clavicle by three turns about the thorax's ISB
//! axes through the sternoclavicular centre, the scapula by three slides
//! that carry the acromioclavicular centre with the clavicle and three turns
//! about it, and the humerus by three slides that carry the head's centre
//! with the scapula. The muscles that cross the shoulder therefore also do
//! the girdle's work of lifting the arm, as in every rhythm-driven model,
//! and so do the girdle's own muscles (trapezius, serratus anterior, the
//! rhomboids, levator scapulae, pectoralis minor; shoulder round 2), which
//! the definition's girdle carries and which are in the arm only here: a
//! driven joint passes their pull on the scapula to the arm's elevation.

use std::sync::Arc;

use biomech::drive::{Drive, Driven};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::spatial::skew;
use nalgebra::{DVector, Matrix3, Vector3};

use crate::capsule::CapsuleLine;
use crate::definition::{
    ArmDefinition, GirdleBoneDefinition, GirdleDefinition, MuscleDefinition, PointDefinition,
    Surface, WrapDefinition,
};
use crate::{path_on, ArmError, Body, Coordinate};

/// The capsule's lines as force elements on the assembled skeleton.
pub fn capsule_lines(
    girdle: &GirdleDefinition,
    bodies: &[Body],
) -> Result<Vec<CapsuleLine>, ArmError> {
    girdle
        .capsule
        .iter()
        .map(|line| {
            let path = path_on(
                &line.name,
                &[
                    PointDefinition {
                        body: "scapula".into(),
                        at: line.glenoid,
                    },
                    PointDefinition {
                        body: "humerus".into(),
                        at: line.humerus,
                    },
                ],
                &[WrapDefinition {
                    after_point: 0,
                    body: "humerus".into(),
                    surface: Surface::Sphere {
                        centre: line.head_centre,
                        radius: line.head_radius,
                    },
                }],
                bodies,
            )?;
            Ok(CapsuleLine {
                name: line.name.clone(),
                path,
                zero_load_length: line.zero_load_length,
                law: line.law.clone(),
            })
        })
        .collect()
}

/// How the arm's shoulder girdle is assembled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Girdle {
    /// Collar bone and shoulder blade fixed to the thorax as drawn in the
    /// atlas: for work on the atlas's own shapes, and for arms whose
    /// shoulder is held.
    Fixed,
    /// Collar bone and shoulder blade moved by the definition's rhythm from
    /// their measured resting posture.
    Rhythm,
}

impl Girdle {
    /// How an arm is assembled unless asked otherwise: the girdle moves
    /// (since 2026-12-24) wherever the arm has one and a shoulder for it to
    /// follow. An arm whose shoulder is held in the atlas's pose keeps the
    /// girdle there too.
    pub fn of(definition: &ArmDefinition) -> Self {
        let follows = |girdle: &GirdleDefinition| {
            let mut joints = definition.bodies.iter().flat_map(|body| &body.joints);
            joints.any(|joint| joint.coordinate == girdle.flexion)
        };
        if definition.girdle.as_ref().is_some_and(follows) {
            Self::Rhythm
        } else {
            Self::Fixed
        }
    }
}

fn ry(a: f64) -> Matrix3<f64> {
    let (s, c) = a.sin_cos();
    Matrix3::new(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c)
}

fn rx(a: f64) -> Matrix3<f64> {
    let (s, c) = a.sin_cos();
    Matrix3::new(1.0, 0.0, 0.0, 0.0, c, -s, 0.0, s, c)
}

fn rz(a: f64) -> Matrix3<f64> {
    let (s, c) = a.sin_cos();
    Matrix3::new(c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0)
}

/// `Ry(a) Rx(b) Rz(c)`: a bone's axes in thorax axes from its ISB angles.
pub fn isb_rotation(angles: &[f64; 3]) -> Matrix3<f64> {
    ry(angles[0]) * rx(angles[1]) * rz(angles[2])
}

/// The ISB Y–X′–Z″ angles of a rotation (its columns a bone's axes in
/// thorax axes).
pub fn isb_angles(r: &Matrix3<f64>) -> [f64; 3] {
    let b = (-r[(1, 2)]).clamp(-1.0, 1.0).asin();
    let a = r[(0, 2)].atan2(r[(2, 2)]);
    let c = r[(1, 0)].atan2(r[(1, 1)]);
    [a, b, c]
}

/// `R = Ry Rx Rz` and its first two derivatives when each angle changes at a
/// constant rate per unit of the variable.
fn euler_and_rates(angles: &[f64; 3], rates: &[f64; 3]) -> [Matrix3<f64>; 3] {
    let (ky, kx, kz) = (
        skew(&Vector3::y()),
        skew(&Vector3::x()),
        skew(&Vector3::z()),
    );
    let (a, b, c) = (ry(angles[0]), rx(angles[1]), rz(angles[2]));
    let (a1, b1, c1) = (ky * a * rates[0], kx * b * rates[1], kz * c * rates[2]);
    let (a2, b2, c2) = (
        ky * ky * a * rates[0].powi(2),
        kx * kx * b * rates[1].powi(2),
        kz * kz * c * rates[2].powi(2),
    );
    [
        a * b * c,
        a1 * b * c + a * b1 * c + a * b * c1,
        a2 * b * c + a * b2 * c + a * b * c2 + (a1 * b1 * c + a1 * b * c1 + a * b1 * c1) * 2.0,
    ]
}

/// One girdle bone's rhythm.
#[derive(Clone, Debug)]
struct BoneRhythm {
    /// The atlas bone's axes in thorax axes, transposed.
    atlas_inverse: Matrix3<f64>,
    rest: [f64; 3],
    rhythm: [f64; 3],
}

impl BoneRhythm {
    fn new(bone: &GirdleBoneDefinition) -> Self {
        Self {
            atlas_inverse: isb_rotation(&bone.atlas_angles).transpose(),
            rest: bone.rest_angles,
            rhythm: bone.rhythm,
        }
    }
}

/// The girdle's rhythm: its geometry and the functions of elevation.
#[derive(Clone, Debug)]
pub struct Rhythm {
    /// Columns: the thorax's ISB axes in the world.
    thorax: Matrix3<f64>,
    sternoclavicular: Vector3<f64>,
    acromioclavicular: Vector3<f64>,
    glenohumeral: Vector3<f64>,
    clavicle: BoneRhythm,
    scapula: BoneRhythm,
    /// Indices of the flexion and abduction coordinates among the free
    /// coordinates, or `None` when held at rest.
    flexion: Option<usize>,
    abduction: Option<usize>,
    rest_flexion: f64,
    rest_abduction: f64,
    linear_from: f64,
    extension_scale: f64,
    /// `E(e₀)`.
    rest: f64,
}

/// A girdle bone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bone {
    Clavicle,
    Scapula,
}

impl Rhythm {
    /// The rhythm of `definition` for a humerus whose head centre is
    /// `glenohumeral` (world, atlas pose); `flexion` and `abduction` are the
    /// coordinates' indices, `None` when held.
    pub fn new(
        definition: &GirdleDefinition,
        glenohumeral: Vector3<f64>,
        flexion: Option<usize>,
        abduction: Option<usize>,
    ) -> Self {
        let axes = definition
            .thorax_axes
            .map(|v| Vector3::new(v[0], v[1], v[2]));
        // Restore an exact rotation from axes written with limited digits.
        let x = axes[0].normalize();
        let z = x.cross(&axes[1]).normalize();
        let y = z.cross(&x);
        let thorax = Matrix3::from_columns(&[x, y, z]);
        let mut rhythm = Self {
            thorax,
            sternoclavicular: Vector3::from(definition.sternoclavicular_centre),
            acromioclavicular: Vector3::from(definition.acromioclavicular_centre),
            glenohumeral,
            clavicle: BoneRhythm::new(&definition.clavicle),
            scapula: BoneRhythm::new(&definition.scapula),
            flexion,
            abduction,
            rest_flexion: definition.rest_flexion,
            rest_abduction: definition.rest_abduction,
            linear_from: definition.linear_from,
            extension_scale: definition.extension_scale,
            rest: 0.0,
        };
        let (rest, _, _) = rhythm.measure(definition.rest_flexion, definition.rest_abduction);
        rhythm.rest = rest;
        rhythm
    }

    /// The thorax's ISB axes (columns) in the world.
    pub fn thorax_axes(&self) -> &Matrix3<f64> {
        &self.thorax
    }

    /// The humerus's elevation from the trunk, `acos(cos f · cos a)`, in
    /// radians, at flexion `f` and abduction `a`.
    pub fn elevation(flexion: f64, abduction: f64) -> f64 {
        (flexion.cos() * abduction.cos()).clamp(-1.0, 1.0).acos()
    }

    /// Flexion as the rhythm counts it, with its first two derivatives.
    fn counted_flexion(&self, f: f64) -> [f64; 3] {
        if f >= 0.0 {
            return [f, 1.0, 0.0];
        }
        let d = self.extension_scale;
        let g = (f / d).exp();
        [f * g, (1.0 + f / d) * g, (2.0 / d + f / (d * d)) * g]
    }

    /// `E(c)` with `c = cos e`, and its first two derivatives in `c`.
    fn measure_of_cosine(&self, c: f64) -> [f64; 3] {
        let c = c.clamp(-1.0, 1.0);
        let e = c.acos();
        let b = self.linear_from;
        if e < b {
            // E = acos(c)²/(2b); near c = 1 by its series in s = 1 − c.
            let s = 1.0 - c;
            let (g1, g2) = if e < 1e-3 {
                (
                    -(2.0 + 2.0 * s / 3.0 + 8.0 * s * s / 15.0),
                    2.0 / 3.0 + 16.0 * s / 15.0,
                )
            } else {
                let sin = e.sin();
                (
                    -2.0 * e / sin,
                    2.0 / (sin * sin) - 2.0 * e * c / sin.powi(3),
                )
            };
            [e * e / (2.0 * b), g1 / (2.0 * b), g2 / (2.0 * b)]
        } else {
            let sin = e.sin().max(1e-6);
            [e - b / 2.0, -1.0 / sin, -c / sin.powi(3)]
        }
    }

    /// `E` at flexion `f` and abduction `a`, with its gradient in `(f, a)`
    /// and Hessian.
    fn measure(&self, f: f64, a: f64) -> (f64, [f64; 2], [[f64; 3]; 1]) {
        let [fe, fe1, fe2] = self.counted_flexion(f);
        let (sf, cf, sa, ca) = (fe.sin(), fe.cos(), a.sin(), a.cos());
        let c = cf * ca;
        let gradient = [-sf * ca * fe1, -cf * sa];
        // Hessian of c: ff, fa, aa.
        let hessian = [
            -cf * ca * fe1 * fe1 - sf * ca * fe2,
            sf * sa * fe1,
            -cf * ca,
        ];
        let [e, e1, e2] = self.measure_of_cosine(c);
        // Chain rule: ∇E = E′∇c, ∇²E = E″∇c∇cᵀ + E′∇²c.
        let g = [e1 * gradient[0], e1 * gradient[1]];
        let h = [
            e2 * gradient[0] * gradient[0] + e1 * hessian[0],
            e2 * gradient[0] * gradient[1] + e1 * hessian[1],
            e2 * gradient[1] * gradient[1] + e1 * hessian[2],
        ];
        (e, g, [h])
    }

    /// `E` at free coordinates `q`, its gradient, and `q̇ᵀ∇²E q̇`.
    fn elevation_at(&self, q: &DVector<f64>, qd: &DVector<f64>) -> (f64, DVector<f64>, f64) {
        let value = |index: Option<usize>, rest: f64| index.map_or(rest, |i| q[i]);
        let rate = |index: Option<usize>| index.map_or(0.0, |i| qd[i]);
        let (e, g, [h]) = self.measure(
            value(self.flexion, self.rest_flexion),
            value(self.abduction, self.rest_abduction),
        );
        let mut gradient = DVector::zeros(q.len());
        if let Some(i) = self.flexion {
            gradient[i] += g[0];
        }
        if let Some(i) = self.abduction {
            gradient[i] += g[1];
        }
        let (rf, ra) = (rate(self.flexion), rate(self.abduction));
        let curvature = h[0] * rf * rf + 2.0 * h[1] * rf * ra + h[2] * ra * ra;
        (e, gradient, curvature)
    }

    /// The rhythm's measure of elevation `E` at the free coordinates `q`.
    pub fn measure_at(&self, q: &DVector<f64>) -> f64 {
        self.elevation_at(q, &DVector::zeros(q.len())).0
    }

    /// A bone's ISB angles against the thorax at measure `e`.
    pub fn angles(&self, bone: Bone, e: f64) -> [f64; 3] {
        let rhythm = self.bone(bone);
        [0, 1, 2].map(|k| rhythm.rest[k] + rhythm.rhythm[k] * (e - self.rest))
    }

    fn bone(&self, bone: Bone) -> &BoneRhythm {
        match bone {
            Bone::Clavicle => &self.clavicle,
            Bone::Scapula => &self.scapula,
        }
    }

    /// A bone's rotation from its atlas pose, in world axes, and its first
    /// two derivatives in `E`.
    fn turn(&self, bone: Bone, e: f64) -> [Matrix3<f64>; 3] {
        let rhythm = self.bone(bone);
        let t = self.thorax;
        euler_and_rates(&self.angles(bone, e), &rhythm.rhythm)
            .map(|r| t * r * rhythm.atlas_inverse * t.transpose())
    }

    /// The displacement from the atlas pose of the acromioclavicular and the
    /// glenohumeral centres at measure `e`, each with its first two
    /// derivatives in `E`.
    fn displacements(&self, e: f64) -> ([Vector3<f64>; 3], [Vector3<f64>; 3]) {
        let clavicle = self.turn(Bone::Clavicle, e);
        let scapula = self.turn(Bone::Scapula, e);
        let lever = self.acromioclavicular - self.sternoclavicular;
        let head = self.glenohumeral - self.acromioclavicular;
        let ac = [
            clavicle[0] * lever - lever,
            clavicle[1] * lever,
            clavicle[2] * lever,
        ];
        let gh = [
            ac[0] + scapula[0] * head - head,
            ac[1] + scapula[1] * head,
            ac[2] + scapula[2] * head,
        ];
        (ac, gh)
    }

    /// Where the humerus's head centre is at measure `e`.
    pub fn glenohumeral_centre(&self, e: f64) -> Vector3<f64> {
        self.glenohumeral + self.displacements(e).1[0]
    }

    /// Where the acromioclavicular centre is at measure `e`.
    pub fn acromioclavicular_centre(&self, e: f64) -> Vector3<f64> {
        self.acromioclavicular + self.displacements(e).0[0]
    }

    /// A component's value and first two derivatives in `E`.
    fn component(&self, component: Component, e: f64) -> [f64; 3] {
        match component {
            Component::Angle(bone, k) => {
                let rhythm = self.bone(bone);
                [self.angles(bone, e)[k], rhythm.rhythm[k], 0.0]
            }
            Component::Acromioclavicular(k) => {
                let (ac, _) = self.displacements(e);
                [ac[0][k], ac[1][k], ac[2][k]]
            }
            Component::Glenohumeral(k) => {
                let (_, gh) = self.displacements(e);
                [gh[0][k], gh[1][k], gh[2][k]]
            }
        }
    }
}

/// What a driven girdle joint follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component {
    /// One of a bone's ISB angles.
    Angle(Bone, usize),
    /// One world component of the acromioclavicular centre's displacement.
    Acromioclavicular(usize),
    /// One world component of the humeral head centre's displacement.
    Glenohumeral(usize),
}

/// A girdle joint driven by the rhythm.
#[derive(Clone, Debug)]
pub struct GirdleDrive {
    pub rhythm: Arc<Rhythm>,
    pub component: Component,
}

impl Drive for GirdleDrive {
    fn drive(&self, q: &DVector<f64>, qd: &DVector<f64>) -> Driven {
        let (e, gradient, curvature) = self.rhythm.elevation_at(q, qd);
        let [value, first, second] = self.rhythm.component(self.component, e);
        let rate = gradient.dot(qd);
        Driven {
            value,
            curvature: second * rate * rate + first * curvature,
            gradient: gradient * first,
        }
    }
}

/// A massless link of the girdle.
pub(crate) fn girdle_link(
    name: String,
    parent: usize,
    joint: Joint,
    rotation: Matrix3<f64>,
    origin: Vector3<f64>,
) -> LinkSpec {
    LinkSpec {
        name,
        parent: Some(parent),
        joint,
        rotation_in_parent: rotation,
        origin_in_parent: origin,
        mass: 0.0,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::zeros(),
    }
}

/// Where a girdle bone's turns are attached.
struct Placed<'a> {
    name: &'a str,
    parent: usize,
    /// In the parent's frame.
    origin: Vector3<f64>,
    bone: Bone,
    thorax: &'a Matrix3<f64>,
    atlas: &'a [f64; 3],
}

/// Appends three driven turns about the thorax's ISB axes through `origin`
/// (in the parent's frame), then a fixed link that undoes the atlas bone's
/// own frame so that the bone's points keep their atlas offsets. Returns
/// the bone's link.
fn turns(
    links: &mut Vec<LinkSpec>,
    drive: &mut impl FnMut(usize, Component),
    placed: Placed<'_>,
) -> usize {
    let Placed {
        name,
        parent,
        origin,
        bone,
        thorax,
        atlas,
    } = placed;
    for (k, axis) in [Vector3::y(), Vector3::x(), Vector3::z()]
        .iter()
        .enumerate()
    {
        let parent_link = if k == 0 { parent } else { links.len() - 1 };
        drive(links.len(), Component::Angle(bone, k));
        links.push(girdle_link(
            format!("{name}:{k}"),
            parent_link,
            Joint::Revolute { axis: *axis },
            if k == 0 { *thorax } else { Matrix3::identity() },
            if k == 0 { origin } else { Vector3::zeros() },
        ));
    }
    let parent_link = links.len() - 1;
    links.push(girdle_link(
        name.to_string(),
        parent_link,
        Joint::Fixed,
        isb_rotation(atlas).transpose() * thorax.transpose(),
        Vector3::zeros(),
    ));
    links.len() - 1
}

/// The skeleton `links` with the clavicle and scapula added and every
/// girdle joint driven. `head_slides` are the three links that carry the
/// humeral head centre `head`; `bodies` gains the two bones.
pub(crate) fn girdle_skeleton(
    girdle: &GirdleDefinition,
    links: &[LinkSpec],
    head_slides: &[usize],
    head: Vector3<f64>,
    coordinates: &[Coordinate],
    bodies: &mut Vec<Body>,
    gravity: Vector3<f64>,
) -> Result<Multibody, ArmError> {
    let index = |name: &str| coordinates.iter().position(|c| c.name == name);
    let rhythm = Arc::new(Rhythm::new(
        girdle,
        head,
        index(&girdle.flexion),
        index(&girdle.abduction),
    ));
    let thorax = bodies
        .iter()
        .find(|body| body.name == "thorax")
        .ok_or_else(|| ArmError::Girdle("no thorax body".into()))?
        .clone();
    let t = *rhythm.thorax_axes();
    let mut links = links.to_vec();
    let mut drives: Vec<(usize, Arc<dyn Drive>)> = Vec::new();
    let mut drive = |link: usize, component: Component| {
        drives.push((
            link,
            Arc::new(GirdleDrive {
                rhythm: rhythm.clone(),
                component,
            }),
        ));
    };
    for (k, &link) in head_slides.iter().enumerate() {
        drive(link, Component::Glenohumeral(k));
    }
    let sternoclavicular = Vector3::from(girdle.sternoclavicular_centre);
    let acromioclavicular = Vector3::from(girdle.acromioclavicular_centre);
    let clavicle = turns(
        &mut links,
        &mut drive,
        Placed {
            name: "clavicle",
            parent: thorax.link,
            origin: sternoclavicular - thorax.reference_origin,
            bone: Bone::Clavicle,
            thorax: &t,
            atlas: &girdle.clavicle.atlas_angles,
        },
    );
    // The scapula: three slides carrying the acromioclavicular centre with
    // the clavicle, then its turns about that centre.
    let mut parent = thorax.link;
    for (k, axis) in [Vector3::x(), Vector3::y(), Vector3::z()]
        .into_iter()
        .enumerate()
    {
        drive(links.len(), Component::Acromioclavicular(k));
        links.push(girdle_link(
            format!("scapula:acromioclavicular:{k}"),
            parent,
            Joint::Prismatic { axis },
            Matrix3::identity(),
            if k == 0 {
                acromioclavicular - thorax.reference_origin
            } else {
                Vector3::zeros()
            },
        ));
        parent = links.len() - 1;
    }
    let scapula = turns(
        &mut links,
        &mut drive,
        Placed {
            name: "scapula",
            parent,
            origin: Vector3::zeros(),
            bone: Bone::Scapula,
            thorax: &t,
            atlas: &girdle.scapula.atlas_angles,
        },
    );
    // The trunk no longer has the bones that now move on it.
    for body in bodies.iter_mut() {
        body.meshes.retain(|mesh| {
            !girdle.clavicle.meshes.contains(mesh) && !girdle.scapula.meshes.contains(mesh)
        });
    }
    // Listed just after the trunk, so that the bodies' meshes keep the model
    // file's order.
    let after = bodies
        .iter()
        .position(|body| body.name == "thorax")
        .map_or(bodies.len(), |at| at + 1);
    bodies.splice(
        after..after,
        [
            Body {
                name: "clavicle".into(),
                link: clavicle,
                reference_origin: sternoclavicular,
                meshes: girdle.clavicle.meshes.clone(),
            },
            Body {
                name: "scapula".into(),
                link: scapula,
                reference_origin: acromioclavicular,
                meshes: girdle.scapula.meshes.clone(),
            },
        ],
    );
    Ok(Multibody::new(&links, gravity)?.with_drives(drives)?)
}

/// Moves the path points the girdle carries onto its bones and sets the
/// tendon slack lengths calibrated with the girdle at rest.
pub(crate) fn carry_on_girdle(
    girdle: &GirdleDefinition,
    muscles: &mut [MuscleDefinition],
) -> Result<(), ArmError> {
    for carried in &girdle.carried {
        if !matches!(carried.bone.as_str(), "clavicle" | "scapula") {
            return Err(ArmError::Girdle(format!(
                "unknown girdle bone `{}`",
                carried.bone
            )));
        }
        let point = muscles
            .iter_mut()
            .find(|m| m.name == carried.muscle)
            .and_then(|m| match carried.part {
                None => m.points.get_mut(carried.point),
                Some(part) => m
                    .parts
                    .get_mut(part)
                    .and_then(|p| p.points.get_mut(carried.point)),
            })
            .ok_or_else(|| {
                ArmError::Girdle(format!(
                    "no point {} of `{}`{}",
                    carried.point,
                    carried.muscle,
                    carried
                        .part
                        .map(|part| format!(" (part {part})"))
                        .unwrap_or_default()
                ))
            })?;
        point.body = carried.bone.clone();
    }
    for wrap in &girdle.wraps {
        let muscle = muscles
            .iter_mut()
            .find(|m| m.name == wrap.muscle)
            .ok_or_else(|| ArmError::Girdle(format!("no muscle `{}`", wrap.muscle)))?;
        let before = muscle
            .wraps
            .iter()
            .position(|w| w.after_point >= wrap.after_point)
            .unwrap_or(muscle.wraps.len());
        muscle.wraps.insert(
            before,
            WrapDefinition {
                after_point: wrap.after_point,
                body: "scapula".into(),
                surface: wrap.surface.clone(),
            },
        );
    }
    for tendon in &girdle.tendon_slack_lengths {
        let muscle = muscles
            .iter_mut()
            .find(|m| m.name == tendon.muscle)
            .ok_or_else(|| ArmError::Girdle(format!("no muscle `{}`", tendon.muscle)))?;
        muscle.tendon_slack_length = tendon.tendon_slack_length;
    }
    Ok(())
}
