//! How far each muscle's path passes inside a bone, why, and in which poses
//! the model can stand for a living arm.
//!
//! The depth of a path inside a bone is sampled over a grid of joint poses.
//! Where it is deep, the report says where along the path the deepest point
//! is, which of the path's wrapping surfaces it lies on in that pose, how
//! far the point is from each surface's centre or axis, and from that which
//! of a few causes it has. The shoulder's three coordinates are combined
//! freely on the grid, but the model's shoulder is the joint between the
//! humerus and a shoulder blade fixed to the trunk; so the depths are also
//! given over the poses such a shoulder can take.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use biomech::multibody::Kinematics;
use biomech::path::{MusclePath, PathWrap};
use biomech::wrap::{wrap, wrap_sequence, Obstacle};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use crate::atlas::Atlas;
use crate::report::{crossed, describe, grid};
use crate::spec::Spec;
use crate::surface::Bone;
use crate::BuildError;

/// Steps each joint's range is divided into.
const STEPS: usize = 3;
/// Spacing of the points along a path that are tested against the bones.
const SPACING: f64 = 0.004;
/// Path points this close to one of the path's own points on a bone are not
/// tested against that bone: a path ends on the bone it attaches to.
const NEAR_ATTACHMENT: f64 = 0.012;
/// Paths deeper than this are explained point by point.
const EXPLAINED: f64 = 0.004;
/// A wrapping surface counts as being where the path passes a point when
/// the point is closer to its centre or axis than this many times its
/// radius.
const NEAR: f64 = 2.0;
/// The largest elevation of the humerus from the side, in degrees, that a
/// shoulder blade fixed to the trunk can stand for. Ackland et al. 2008
/// (registry id `ackland2008`) moved the shoulder blade with the arm in a
/// ratio of 2 : 1 of glenohumeral to scapular rotation beyond 30 degrees of
/// abduction; at the 180 degrees of whole-arm abduction measured by
/// Moromizato et al. 2016 (`moromizato2016`) that leaves
/// 30 + (180 - 30) * 2 / 3 = 130 degrees at the glenohumeral joint.
const GLENOHUMERAL_ELEVATION_DEG: f64 = 130.0;
/// A humerus whose surface reaches more than this far into the shoulder
/// blade or collar bone stands where a living shoulder's bones would not:
/// chosen as the spacing of the atlas's bone surfaces, about 2 mm.
const OVERLAP: f64 = 0.002;

/// A bone tested against the paths: the body that carries it, its atlas
/// file, its name in the specification, and its surface.
struct Tested {
    body: String,
    file: String,
    name: String,
    bone: Bone,
}

/// The surfaces of the bones, and the shoulder blade and collar bone the
/// humerus is tested against.
pub struct Bones {
    tested: Vec<Tested>,
    blade: Vec<Bone>,
    humerus: Vec<Vector3<f64>>,
}

impl Bones {
    pub fn new(atlas: &Atlas, spec: &Spec) -> Result<Self, BuildError> {
        let mut tested = Vec::new();
        for (body, files) in &spec.meshes {
            for file in files {
                let name = spec
                    .bones
                    .iter()
                    .find(|(_, bone)| bone.files.len() == 1 && bone.files.contains(file))
                    .map_or_else(|| file.clone(), |(name, _)| name.clone());
                tested.push(Tested {
                    body: body.clone(),
                    file: file.clone(),
                    name,
                    bone: Bone::new(file, vec![atlas.mesh(file)?])?,
                });
            }
        }
        let bone = |name: &str| -> Result<Bone, BuildError> {
            let found = spec
                .bones
                .get(name)
                .ok_or_else(|| BuildError::Spec(format!("no bone `{name}`")))?;
            let meshes = found
                .files
                .iter()
                .map(|file| atlas.mesh(file))
                .collect::<Result<Vec<_>, _>>()?;
            Bone::new(name, meshes)
        };
        let humerus_files = &spec
            .bones
            .get("humerus")
            .ok_or_else(|| BuildError::Spec("no bone `humerus`".into()))?
            .files;
        let mut humerus = Vec::new();
        for file in humerus_files {
            humerus.extend(atlas.mesh(file)?.vertices().iter().copied());
        }
        Ok(Self {
            tested,
            blade: vec![bone("scapula")?, bone("clavicle")?],
            humerus,
        })
    }
}

/// What the shoulder's coordinates make of the humerus: its elevation from
/// where it hangs with every coordinate at zero, and how far its surface
/// reaches into the shoulder blade or collar bone.
#[derive(Clone, Copy)]
struct Shoulder {
    elevation_deg: f64,
    overlap: f64,
}

impl Shoulder {
    fn representable(&self) -> bool {
        self.elevation_deg <= GLENOHUMERAL_ELEVATION_DEG && self.overlap <= OVERLAP
    }

    fn describe(&self) -> String {
        let mut reasons = Vec::new();
        if self.elevation_deg > GLENOHUMERAL_ELEVATION_DEG {
            reasons.push(format!(
                "the humerus is raised {:.0}° from the side",
                self.elevation_deg
            ));
        }
        if self.overlap > OVERLAP {
            reasons.push(format!(
                "the humerus reaches {:.1} mm into the shoulder blade or collar bone",
                self.overlap * 1e3
            ));
        }
        reasons.join(" and ")
    }
}

fn spec_error(error: impl std::fmt::Display) -> BuildError {
    BuildError::Spec(error.to_string())
}

/// Where a point on body `body` (in atlas coordinates) is in the world.
fn placed(
    arm: &Arm,
    kinematics: &Kinematics,
    body: &str,
    at: &Vector3<f64>,
) -> Result<Vector3<f64>, BuildError> {
    let found = arm
        .body(body)
        .ok_or_else(|| BuildError::Spec(format!("no body `{body}`")))?;
    let rotation = kinematics.rotation(found.link).map_err(spec_error)?;
    let origin = kinematics.origin(found.link).map_err(spec_error)?;
    Ok(rotation * (at - found.reference_origin) + origin)
}

/// Where a world point is on body `body`, in atlas coordinates.
fn on_body(
    arm: &Arm,
    kinematics: &Kinematics,
    body: &str,
    world: &Vector3<f64>,
) -> Result<Vector3<f64>, BuildError> {
    let found = arm
        .body(body)
        .ok_or_else(|| BuildError::Spec(format!("no body `{body}`")))?;
    let rotation = kinematics.rotation(found.link).map_err(spec_error)?;
    let origin = kinematics.origin(found.link).map_err(spec_error)?;
    Ok(rotation.transpose() * (world - origin) + found.reference_origin)
}

fn shoulder(arm: &Arm, bones: &Bones, q: &DVector<f64>) -> Result<Shoulder, BuildError> {
    let skeleton = arm.model.skeleton();
    let axis = |q: &DVector<f64>| -> Result<Vector3<f64>, BuildError> {
        let kinematics = skeleton.kinematics(q).map_err(spec_error)?;
        let link = |name: &str| {
            arm.body(name)
                .map(|body| body.link)
                .ok_or_else(|| BuildError::Spec(format!("no body `{name}`")))
        };
        let top = kinematics.origin(link("humerus")?).map_err(spec_error)?;
        let bottom = kinematics.origin(link("ulna")?).map_err(spec_error)?;
        Ok((bottom - top).normalize())
    };
    let hanging = axis(&DVector::zeros(q.len()))?;
    let elevation_deg = hanging.dot(&axis(q)?).clamp(-1.0, 1.0).acos().to_degrees();
    let kinematics = skeleton.kinematics(q).map_err(spec_error)?;
    let mut overlap: f64 = 0.0;
    for vertex in &bones.humerus {
        let world = placed(arm, &kinematics, "humerus", vertex)?;
        let at = on_body(arm, &kinematics, "thorax", &world)?;
        for blade in &bones.blade {
            overlap = overlap.max(blade.depth(&at));
        }
    }
    Ok(Shoulder {
        elevation_deg,
        overlap,
    })
}

/// A wrapping surface of a path in one pose.
struct Surface {
    /// The span of the path, between its points `span` and `span + 1`, it
    /// lies on.
    span: usize,
    body: String,
    obstacle: Obstacle,
    /// Whether the path lies on it in this pose.
    engaged: bool,
}

impl Surface {
    fn radius(&self) -> f64 {
        match self.obstacle {
            Obstacle::Sphere { radius, .. }
            | Obstacle::HeadAndNeck { radius, .. }
            | Obstacle::Cylinder { radius, .. }
            | Obstacle::Spool { radius, .. } => radius,
            // Measured in units of the major radius (see `distance`).
            Obstacle::EllipticCylinder { radii, .. } => radii.0,
        }
    }

    /// Distance of `point` from the sphere's centre or the cylinder's axis.
    fn distance(&self, point: &Vector3<f64>) -> f64 {
        match self.obstacle {
            Obstacle::Sphere { center, .. } | Obstacle::HeadAndNeck { center, .. } => {
                (point - center).norm()
            }
            Obstacle::Cylinder {
                point: on_axis,
                axis,
                ..
            }
            | Obstacle::Spool {
                point: on_axis,
                axis,
                ..
            } => {
                let r = point - on_axis;
                (r - axis * r.dot(&axis)).norm()
            }
            // The major radius times how far out the point is in units of
            // the ellipse (1 on its surface).
            Obstacle::EllipticCylinder {
                point: on_axis,
                axis,
                major,
                radii,
            } => {
                let r = point - on_axis;
                let minor = axis.cross(&major);
                radii.0 * (r.dot(&major) / radii.0).hypot(r.dot(&minor) / radii.1)
            }
        }
    }

    fn kind(&self) -> &'static str {
        match self.obstacle {
            Obstacle::Sphere { .. } => "sphere",
            Obstacle::HeadAndNeck { .. } => "head and neck",
            _ => "cylinder",
        }
    }

    /// Whether `point` lies beyond an end of a cylinder of finite length.
    fn beyond_an_end(&self, point: &Vector3<f64>) -> bool {
        match self.obstacle {
            Obstacle::Spool {
                point: on_axis,
                axis,
                ends: Some((low, high)),
                ..
            } => {
                let height = (point - on_axis).dot(&axis);
                height < low || height > high
            }
            _ => false,
        }
    }
}

fn world_obstacle(item: &PathWrap, kinematics: &Kinematics) -> Result<Obstacle, BuildError> {
    let rotation = kinematics.rotation(item.link).map_err(spec_error)?;
    let point = |at: &Vector3<f64>| kinematics.point(item.link, at).map_err(spec_error);
    Ok(match item.obstacle {
        Obstacle::Sphere { center, radius } => Obstacle::Sphere {
            center: point(&center)?,
            radius,
        },
        Obstacle::Cylinder {
            point: on_axis,
            axis,
            radius,
            sense,
        } => Obstacle::Cylinder {
            point: point(&on_axis)?,
            axis: rotation * axis,
            radius,
            sense,
        },
        Obstacle::Spool {
            point: on_axis,
            axis,
            radius,
            sense,
            least_turn,
            ends,
            held,
            rims,
        } => Obstacle::Spool {
            point: point(&on_axis)?,
            axis: rotation * axis,
            radius,
            sense,
            least_turn,
            ends,
            held,
            rims,
        },
        Obstacle::EllipticCylinder {
            point: on_axis,
            axis,
            major,
            radii,
        } => Obstacle::EllipticCylinder {
            point: point(&on_axis)?,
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
            center: point(&center)?,
            axis: rotation * axis,
            radius,
            neck_radius,
        },
    })
}

/// A path in one pose: points every few millimetres, each with its span and
/// its distance along the path from the origin, the path's length, and its
/// wrapping surfaces.
struct Laid {
    samples: Vec<(Vector3<f64>, usize, f64)>,
    length: f64,
    surfaces: Vec<Surface>,
}

/// Which path is laid, for an error: the muscle's name and the pose.
struct Laying<'a> {
    muscle: &'a str,
    pose: String,
}

impl<'a> Laying<'a> {
    fn new(arm: &'a Arm, index: usize, q: &DVector<f64>) -> Self {
        let pose = arm
            .coordinates
            .iter()
            .enumerate()
            .filter(|(c, _)| q[*c] != 0.0)
            .map(|(c, coordinate)| format!("{} {:.1}°", coordinate.name, q[c].to_degrees()))
            .collect::<Vec<_>>();
        Laying {
            muscle: &arm.definition.muscles[index].name,
            pose: if pose.is_empty() {
                "with every coordinate at zero".into()
            } else {
                pose.join(", ")
            },
        }
    }
}

/// How far `at` lies from an obstacle's centre or axis, against its size,
/// in millimetres.
fn obstacle_distance(obstacle: &Obstacle, at: &Vector3<f64>) -> String {
    let off_axis = |point: &Vector3<f64>, axis: &Vector3<f64>| {
        let d = at - point;
        (d - axis * axis.dot(&d)).norm() * 1e3
    };
    match obstacle {
        Obstacle::Sphere { center, radius } => format!(
            "{:.2} mm from the centre of a sphere of radius {:.2} mm",
            (at - center).norm() * 1e3,
            radius * 1e3
        ),
        Obstacle::Cylinder {
            point,
            axis,
            radius,
            ..
        } => format!(
            "{:.2} mm from the axis of a cylinder of radius {:.2} mm",
            off_axis(point, axis),
            radius * 1e3
        ),
        Obstacle::Spool {
            point,
            axis,
            radius,
            ends,
            held,
            ..
        } => format!(
            "{:.2} mm from the axis of a {}spool of radius {:.2} mm{}",
            off_axis(point, axis),
            if *held { "held " } else { "" },
            radius * 1e3,
            match ends {
                Some((low, high)) => format!(
                    " (ends {:.1} to {:.1} mm along it; the point at {:.1} mm)",
                    low * 1e3,
                    high * 1e3,
                    axis.dot(&(at - point)) * 1e3
                ),
                None => String::new(),
            }
        ),
        Obstacle::EllipticCylinder {
            point,
            axis,
            major,
            radii,
        } => {
            let d = at - point;
            let across = d - axis * axis.dot(&d);
            let minor = axis.cross(major);
            format!(
                "at ({:.2}, {:.2}) mm in the section of an elliptic cylinder of semi-axes \
                 {:.2} and {:.2} mm",
                across.dot(major) * 1e3,
                across.dot(&minor) * 1e3,
                radii.0 * 1e3,
                radii.1 * 1e3
            )
        }
        Obstacle::HeadAndNeck {
            center,
            axis,
            radius,
            neck_radius,
        } => format!(
            "{:.2} mm from the centre and {:.2} mm from the axis of a head of radius {:.2} mm \
             with a neck of radius {:.2} mm",
            (at - center).norm() * 1e3,
            off_axis(center, axis),
            radius * 1e3,
            neck_radius * 1e3
        ),
    }
}

/// The error of a span that cannot be wrapped: the muscle, the pose, the
/// span's two points, and each point's distance from the centre or axis of
/// every surface on the span.
fn wrap_failure(
    laying: &Laying,
    span: usize,
    items: &[&PathWrap],
    ends_and_obstacles: (&[Vector3<f64>], &[Obstacle]),
    body_of_link: &BTreeMap<usize, String>,
    error: impl std::fmt::Display,
) -> String {
    let (pair, obstacles) = ends_and_obstacles;
    let surfaces = items
        .iter()
        .zip(obstacles)
        .map(|(item, obstacle)| {
            let body = body_of_link
                .get(&item.link)
                .map_or("unnamed body", String::as_str);
            format!(
                "the surface on the {body}: point {span} is {}; point {} is {}",
                obstacle_distance(obstacle, &pair[0]),
                span + 1,
                obstacle_distance(obstacle, &pair[1])
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    format!(
        "muscle `{}`, in the pose {}: {error}, on the span from path point {span} to point {}; \
         {surfaces}",
        laying.muscle,
        laying.pose,
        span + 1
    )
}

/// Lays the path as `MusclePath` does, keeping what each span passes; the
/// inner error says why a span cannot be wrapped in this pose (the path
/// has none there, as `MusclePath` would find).
fn lay(
    path: &MusclePath,
    kinematics: &Kinematics,
    body_of_link: &BTreeMap<usize, String>,
    laying: &Laying,
) -> Result<Result<Laid, String>, BuildError> {
    let world: Vec<Vector3<f64>> = path
        .points()
        .iter()
        .map(|point| kinematics.point(point.link, &point.location))
        .collect::<Result<_, _>>()
        .map_err(spec_error)?;
    let mut surfaces = Vec::new();
    let mut polyline: Vec<(Vector3<f64>, usize)> = Vec::new();
    for (span, pair) in world.windows(2).enumerate() {
        let items: Vec<&PathWrap> = path
            .wraps()
            .iter()
            .filter(|item| item.after_point == span)
            .collect();
        let obstacles = items
            .iter()
            .map(|item| world_obstacle(item, kinematics))
            .collect::<Result<Vec<_>, _>>()?;
        let failed = |error| {
            wrap_failure(
                laying,
                span,
                &items,
                (pair, &obstacles),
                body_of_link,
                error,
            )
        };
        let found = match obstacles.as_slice() {
            [] => Ok(Vec::new()),
            [one] => wrap(&pair[0], &pair[1], one).map(|found| vec![found]),
            several => wrap_sequence(&pair[0], &pair[1], several),
        };
        let found = match found {
            Ok(found) => found,
            Err(error) => return Ok(Err(failed(error))),
        };
        polyline.push((pair[0], span));
        for ((item, obstacle), wrapped) in items.iter().zip(obstacles).zip(found) {
            if let Some(wrapped) = &wrapped {
                polyline.extend(wrapped.arc.iter().map(|at| (*at, span)));
            }
            surfaces.push(Surface {
                span,
                body: body_of_link.get(&item.link).cloned().unwrap_or_default(),
                obstacle,
                engaged: wrapped.is_some(),
            });
        }
    }
    if let Some(last) = world.last() {
        polyline.push((*last, world.len().saturating_sub(2)));
    }
    let mut samples = Vec::new();
    let mut along = 0.0;
    for pair in polyline.windows(2) {
        let (from, to) = (pair[0].0, pair[1].0);
        let step = (to - from).norm();
        let pieces = (step / SPACING).ceil().max(1.0) as usize;
        for piece in 0..pieces {
            let share = piece as f64 / pieces as f64;
            samples.push((from + (to - from) * share, pair[0].1, along + step * share));
        }
        along += step;
    }
    Ok(Ok(Laid {
        samples,
        length: along,
        surfaces,
    }))
}

/// The deepest point of a path in one pose.
#[derive(Clone)]
struct Deepest {
    depth: f64,
    tested: usize,
    q: DVector<f64>,
    /// The point, its span and its distance from the origin along the path.
    point: Vector3<f64>,
    span: usize,
    along: f64,
}

/// The deepest point of muscle `index`'s path in pose `q`, if any point is
/// inside a bone; the inner error, when the path cannot be laid there.
fn deepest_in(
    arm: &Arm,
    bones: &Bones,
    index: usize,
    q: &DVector<f64>,
    body_of_link: &BTreeMap<usize, String>,
) -> Result<Result<(Option<Deepest>, Laid), String>, BuildError> {
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(q).map_err(spec_error)?;
    let muscle = &arm.model.muscles()[index];
    let definition = &arm.definition.muscles[index];
    let laid = match lay(
        &muscle.path,
        &kinematics,
        body_of_link,
        &Laying::new(arm, index, q),
    )? {
        Ok(laid) => laid,
        Err(why) => return Ok(Err(why)),
    };
    let mut worst: Option<Deepest> = None;
    for (tested_index, tested) in bones.tested.iter().enumerate() {
        // The path's own points on this body, in the atlas pose.
        let own: Vec<Vector3<f64>> = definition
            .points
            .iter()
            .filter(|point| point.body == tested.body)
            .map(|point| Vector3::from(point.at))
            .collect();
        for (sample, span, along) in &laid.samples {
            let at = on_body(arm, &kinematics, &tested.body, sample)?;
            if own
                .iter()
                .any(|point| (point - at).norm() < NEAR_ATTACHMENT)
            {
                continue;
            }
            let depth = tested.bone.depth(&at);
            if depth > worst.as_ref().map_or(0.0, |worst| worst.depth) {
                worst = Some(Deepest {
                    depth,
                    tested: tested_index,
                    q: q.clone(),
                    point: *sample,
                    span: *span,
                    along: *along,
                });
            }
        }
    }
    Ok(Ok((worst, laid)))
}

/// Why a path lies inside a bone at its deepest point.
fn cause(bones: &Bones, deepest: &Deepest, laid: &Laid, shoulder: Option<Shoulder>) -> String {
    if let Some(shoulder) = shoulder.filter(|shoulder| !shoulder.representable()) {
        return format!(
            "1: a pose a fixed shoulder blade cannot stand for ({})",
            shoulder.describe()
        );
    }
    let tested = &bones.tested[deepest.tested];
    // The surfaces on the bone's body, on the stretch of the path the point
    // is on, and near the point: closer to it than twice their radius.
    let here: Vec<&Surface> = laid
        .surfaces
        .iter()
        .filter(|surface| {
            surface.body == tested.body
                && surface.span == deepest.span
                && surface.distance(&deepest.point) < NEAR * surface.radius()
        })
        .collect();
    let Some(nearest) = here.iter().min_by(|a, b| {
        (a.distance(&deepest.point) - a.radius())
            .total_cmp(&(b.distance(&deepest.point) - b.radius()))
    }) else {
        return format!(
            "3: no surface near this point of the {} on this stretch of the path",
            tested.name
        );
    };
    let (distance, radius) = (nearest.distance(&deepest.point), nearest.radius());
    if nearest.engaged || distance > radius {
        format!(
            "2: the bone stands {:.1} mm beyond the {} where the path passes",
            (distance - radius + deepest.depth) * 1e3,
            nearest.kind()
        )
    } else if nearest.beyond_an_end(&deepest.point) {
        format!(
            "4: the {} ends before the point, so the path is left straight",
            nearest.kind()
        )
    } else {
        format!(
            "4: the path passes through the {} without lying on it (its rule for the turn \
             leaves the path straight in this pose)",
            nearest.kind()
        )
    }
}

/// The surfaces of the path in a pose, in words, with the deepest point's
/// distance from each.
fn surfaces_in_words(laid: &Laid, point: &Vector3<f64>) -> String {
    if laid.surfaces.is_empty() {
        return "none".into();
    }
    laid.surfaces
        .iter()
        .map(|surface| {
            format!(
                "{} on the {} (radius {:.1} mm, {}; the point {:.1} mm from its {})",
                surface.kind(),
                surface.body,
                surface.radius() * 1e3,
                if surface.engaged {
                    "engaged"
                } else {
                    "not engaged"
                },
                surface.distance(point) * 1e3,
                if surface.kind() == "sphere" {
                    "centre"
                } else {
                    "axis"
                }
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// One counting of a muscle's depths: the deepest point and why.
struct Counted {
    deepest: Option<Deepest>,
    cause: String,
    details: String,
}

/// The section of the build report on paths and bones.
pub fn report(arm: &Arm, atlas: &Atlas, spec: &Spec) -> Result<String, BuildError> {
    let bones = Bones::new(atlas, spec)?;
    let skeleton = arm.model.skeleton();
    let body_of_link: BTreeMap<usize, String> = arm
        .definition
        .bodies
        .iter()
        .filter_map(|body| {
            arm.body(&body.name)
                .map(|found| (found.link, body.name.clone()))
        })
        .collect();
    let shoulder_coordinates: Vec<usize> = [
        "shoulder_flexion",
        "shoulder_abduction",
        "shoulder_rotation",
    ]
    .iter()
    .filter_map(|name| arm.coordinate(name))
    .collect();
    // The shoulder's state for each combination of its coordinates on the
    // grid, by the indices of their grid values.
    let mut shoulders: BTreeMap<Vec<u64>, Shoulder> = BTreeMap::new();
    let key = |q: &DVector<f64>| -> Vec<u64> {
        shoulder_coordinates
            .iter()
            .map(|&c| q[c].to_bits())
            .collect()
    };

    let mut table = String::new();
    let mut explained = String::new();
    // Own-mesh stage 4b: poses where a path cannot be laid, by muscle: how
    // many, and the first, in words.
    let mut unlaid: Vec<(String, usize, String)> = Vec::new();
    let (mut all_poses, mut representable_poses) = (0_usize, 0_usize);
    for (index, muscle) in arm.model.muscles().iter().enumerate() {
        let coordinates = crossed(arm, index);
        let crosses_shoulder = coordinates.iter().any(|c| shoulder_coordinates.contains(c));
        let mut overall: Option<(Deepest, Option<Shoulder>)> = None;
        let mut within: Option<(Deepest, Option<Shoulder>)> = None;
        for q in grid(arm, &coordinates, STEPS) {
            let state = if crosses_shoulder {
                let shoulder_key = key(&q);
                let found = match shoulders.get(&shoulder_key) {
                    Some(found) => *found,
                    None => {
                        let found = shoulder(arm, &bones, &q)?;
                        shoulders.insert(shoulder_key, found);
                        found
                    }
                };
                Some(found)
            } else {
                None
            };
            let representable = state.is_none_or(|state| state.representable());
            all_poses += 1;
            representable_poses += usize::from(representable);
            let (deepest, _) = match deepest_in(arm, &bones, index, &q, &body_of_link)? {
                Ok(found) => found,
                Err(why) => {
                    match unlaid.last_mut() {
                        Some((name, count, _)) if *name == muscle.name => *count += 1,
                        _ => unlaid.push((muscle.name.clone(), 1, why)),
                    }
                    continue;
                }
            };
            let Some(deepest) = deepest else {
                continue;
            };
            if overall
                .as_ref()
                .is_none_or(|(worst, _)| deepest.depth > worst.depth)
            {
                overall = Some((deepest.clone(), state));
            }
            if representable
                && within
                    .as_ref()
                    .is_none_or(|(worst, _)| deepest.depth > worst.depth)
            {
                within = Some((deepest, state));
            }
        }
        let count = |found: Option<(Deepest, Option<Shoulder>)>| -> Result<Counted, BuildError> {
            let Some((deepest, state)) = found else {
                return Ok(Counted {
                    deepest: None,
                    cause: String::new(),
                    details: String::new(),
                });
            };
            if deepest.depth <= EXPLAINED {
                return Ok(Counted {
                    deepest: Some(deepest),
                    cause: String::new(),
                    details: String::new(),
                });
            }
            let kinematics = skeleton.kinematics(&deepest.q).map_err(spec_error)?;
            let laid = lay(
                &muscle.path,
                &kinematics,
                &body_of_link,
                &Laying::new(arm, index, &deepest.q),
            )?
            .map_err(BuildError::Spec)?;
            let cause = cause(&bones, &deepest, &laid, state);
            let tested = &bones.tested[deepest.tested];
            let details = format!(
                "{:.1} mm in the {} ({}), {:.0} mm along the path from the origin and {:.0} mm \
                 from the insertion (path {:.0} mm), on the stretch after path point {}{}. \
                 Surfaces: {}.",
                deepest.depth * 1e3,
                tested.name,
                tested.file,
                deepest.along * 1e3,
                (laid.length - deepest.along) * 1e3,
                laid.length * 1e3,
                deepest.span,
                state.map_or(String::new(), |state| format!(
                    "; the humerus raised {:.0}° from the side, reaching {:.1} mm into the \
                     shoulder blade or collar bone",
                    state.elevation_deg,
                    state.overlap * 1e3
                )),
                surfaces_in_words(&laid, &deepest.point),
            );
            Ok(Counted {
                deepest: Some(deepest),
                cause,
                details,
            })
        };
        let overall = count(overall)?;
        let within = if crosses_shoulder {
            count(within)?
        } else {
            Counted {
                deepest: overall.deepest.clone(),
                cause: overall.cause.clone(),
                details: String::new(),
            }
        };
        let cells = |counted: &Counted| match &counted.deepest {
            Some(deepest) => format!(
                "{:.1} | {} | {} | {}",
                deepest.depth * 1e3,
                bones.tested[deepest.tested].file,
                describe(arm, &coordinates, &deepest.q),
                counted.cause.split(':').next().unwrap_or_default()
            ),
            None => "0.0 |  |  | ".into(),
        };
        let _ = writeln!(
            table,
            "| {} | {} | {} |",
            muscle.name,
            cells(&overall),
            if crosses_shoulder {
                cells(&within)
            } else {
                "same |  |  | ".into()
            }
        );
        let same_pose = matches!(
            (&overall.deepest, &within.deepest),
            (Some(a), Some(b)) if a.q == b.q
        );
        for (counted, label) in [
            (
                &overall,
                if same_pose {
                    "over the whole grid and where a fixed shoulder blade can stand"
                } else {
                    "over the whole grid"
                },
            ),
            (&within, "where a fixed shoulder blade can stand"),
        ] {
            if counted.details.is_empty() || (same_pose && std::ptr::eq(counted, &within)) {
                continue;
            }
            let Some(deepest) = &counted.deepest else {
                continue;
            };
            let _ = writeln!(
                explained,
                "- **{}**, deepest {label}, at {}: {} Cause {}.",
                muscle.name,
                describe(arm, &coordinates, &deepest.q),
                counted.details,
                counted.cause
            );
        }
    }

    let mut text = format!(
        "\n## Paths and bones\n\nThe deepest any point of each path lies inside a bone, over a \
         grid of {} values of each joint the muscle crosses (other joints at zero). Points \
         within {:.0} mm of one of the path's own points on that bone's body are left out, \
         because a path ends on the bone it attaches to. Bones are named by atlas file.\n\n\
         The grid combines the shoulder's three coordinates freely over ranges measured for \
         the whole shoulder, but the model's shoulder is the joint between the humerus and a \
         shoulder blade fixed to the trunk. The second counting keeps only the poses such a \
         shoulder can take: the humerus raised no more than {:.0}° from where it hangs with \
         every coordinate at zero (in a living shoulder the blade turns with the arm, 1° for \
         every 2° of the joint beyond 30° of abduction (registry id ackland2008), which leaves \
         the joint 130° of the 180° of whole-arm abduction measured (registry id \
         moromizato2016)), and its surface no more than {:.0} mm inside the shoulder blade or \
         collar bone. Of the {all_poses} poses tested over all muscles, {representable_poses} \
         are kept.\n\n\
         The cause is one of: 1, a pose a fixed shoulder blade cannot stand for; 2, a \
         wrapping surface smaller than the bone where the path passes it (the bone stands \
         beyond the surface); 3, no wrapping surface on that bone on that stretch of the \
         path, a surface counting as there when the point is closer to its centre or axis \
         than {NEAR:.0} times its radius; 4, a surface there that the path does not lie on in \
         that pose. It is given for paths deeper than {:.0} mm and explained in the list after \
         the table.\n\n\
         | muscle | deepest (mm) | bone | at | cause | deepest where a fixed blade can stand \
         (mm) | bone | at | cause |\n|---|---|---|---|---|---|---|---|---|\n",
        STEPS + 1,
        NEAR_ATTACHMENT * 1e3,
        GLENOHUMERAL_ELEVATION_DEG,
        OVERLAP * 1e3,
        EXPLAINED * 1e3,
    );
    text.push_str(&table);
    if !unlaid.is_empty() {
        text.push_str(
            "\nPoses of the grid where a path cannot be laid (a path point inside one of its \
             wrapping surfaces, or a row of surfaces that does not settle): the model has no \
             path there, and they are left out of the table.\n\n",
        );
        for (name, count, why) in &unlaid {
            let _ = writeln!(text, "- **{name}**: {count} poses; the first: {why}.");
        }
    }
    if !explained.is_empty() {
        text.push_str("\nWhere the deepest points lie, for paths deeper than ");
        let _ = write!(text, "{:.0} mm:\n\n", EXPLAINED * 1e3);
        text.push_str(&explained);
    }
    text.push_str(&attachments(arm, spec, atlas)?);
    Ok(text)
}

/// How far each path's ends lie from the surface of the bone they attach
/// to, for those more than a millimetre inside it.
fn attachments(arm: &Arm, spec: &Spec, atlas: &Atlas) -> Result<String, BuildError> {
    let mut cache: BTreeMap<String, Bone> = BTreeMap::new();
    let mut lines = String::new();
    for (definition, muscle) in arm.definition.muscles.iter().zip(&spec.muscles) {
        let ends = [
            ("origin", definition.points.first(), &muscle.origin.bone),
            (
                "insertion",
                definition.points.last(),
                &muscle.insertion.bone,
            ),
        ];
        for (which, point, bone_name) in ends {
            let Some(point) = point else {
                continue;
            };
            let Some(found) = spec.bones.get(bone_name) else {
                continue;
            };
            if !cache.contains_key(bone_name) {
                let meshes = found
                    .files
                    .iter()
                    .map(|file| atlas.mesh(file))
                    .collect::<Result<Vec<_>, _>>()?;
                cache.insert(bone_name.clone(), Bone::new(bone_name, meshes)?);
            }
            let Some(bone) = cache.get(bone_name) else {
                continue;
            };
            let at = Vector3::from(point.at);
            let signed = bone.signed_distance(&at);
            if signed >= -0.001 && !(muscle.name.starts_with("infraspinatus") && which == "origin")
            {
                continue;
            }
            let _ = writeln!(
                lines,
                "- {} {which}: {:.1} mm {} the surface of the {bone_name}{}.",
                muscle.name,
                signed.abs() * 1e3,
                if signed < 0.0 { "inside" } else { "outside" },
                through(bone, &at).map_or(String::new(), |(back, front)| format!(
                    "; on the line from back to front through it the bone runs from {:.1} to \
                     {:.1} mm (negative behind the point)",
                    back * 1e3,
                    front * 1e3
                ))
            );
        }
    }
    if lines.is_empty() {
        return Ok(String::new());
    }
    Ok(format!(
        "\nAttachments more than 1 mm inside their bone, and the origin of infraspinatus, \
         which lies on the thin blade of the shoulder blade:\n\n{lines}"
    ))
}

/// Where the bone lies along the front-to-back line through `at` (the
/// atlas's x axis points forward): the stretch of the line inside the bone
/// nearest to `at`, from its back to its front, in metres from `at`,
/// negative behind it. `None` if the line misses the bone within 30 mm.
fn through(bone: &Bone, at: &Vector3<f64>) -> Option<(f64, f64)> {
    const STEP: f64 = 0.0001;
    const REACH: f64 = 0.03;
    let forward = Vector3::x();
    let steps = (REACH / STEP) as i64;
    let inside: Vec<i64> = (-steps..=steps)
        .filter(|k| bone.depth(&(at + forward * (*k as f64 * STEP))) > 0.0)
        .collect();
    let nearest = *inside.iter().min_by_key(|k| k.abs())?;
    let (mut low, mut high) = (nearest, nearest);
    while inside.contains(&(low - 1)) {
        low -= 1;
    }
    while inside.contains(&(high + 1)) {
        high += 1;
    }
    Some((low as f64 * STEP, high as f64 * STEP))
}
