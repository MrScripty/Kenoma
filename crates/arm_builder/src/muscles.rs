//! Muscle paths measured from the atlas's muscle surfaces.
//!
//! A muscle's path is a taut string from its origin to its insertion that
//! bends only where anatomy makes it bend: at points where it is held
//! against a bone, and around the bone and tissue it lies on at a joint.
//!
//! - **Attachments** are where the muscle's surface lies on the bone it
//!   attaches to (within `contact_reach_mm`): the centre of that whole area
//!   for a fleshy attachment, or of its far end for a tendon.
//! - The **centreline** is the line of centres of bands of the muscle's
//!   surface at equal distance, along the surface, from the origin.
//! - A **wrapping cylinder** about a joint's axis is as large as it can be
//!   without touching the centreline in the atlas pose, so the path passes
//!   the joint at the distance the atlas muscle does.
//! - The **tendon slack length** is what is left of the path, in a stated
//!   pose, after the fibres at their published length in that pose.

use std::collections::BTreeMap;

use biomech::model::Tendon;
use biomech_arm::definition::{
    ArmDefinition, MuscleDefinition, PointDefinition, Provenance, Surface as WrapSurface,
    WrapDefinition, WrapSense,
};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use crate::atlas::Atlas;
use crate::skeleton::{round, Frames};
use crate::spec::{MuscleSpec, Region, Spec, WrapKind};
use crate::surface::{Bone, Surface};
use crate::BuildError;

/// Width of the bands of muscle surface whose centres make the centreline.
const BAND: f64 = 0.010;
/// Length of the far end of a contact area that counts as a tendon's attachment.
const TENDON_END: f64 = 0.015;
/// A wrapping surface is this fraction of the largest size that clears the path.
const CLEARANCE: f64 = 0.98;

/// What was measured on one muscle's surface.
struct Measured {
    origin: Vector3<f64>,
    insertion: Vector3<f64>,
    /// Centres of bands of the surface from the muscle's proximal end to
    /// its insertion, then the insertion.
    centreline: Vec<Vector3<f64>>,
    elbow_radius: Option<f64>,
}

fn list(v: &Vector3<f64>) -> [f64; 3] {
    [round(v.x), round(v.y), round(v.z)]
}

/// The point at arc length `along` on a polyline (its last point if it is shorter).
fn at_length(line: &[Vector3<f64>], along: f64) -> Option<Vector3<f64>> {
    let mut remaining = along;
    for pair in line.windows(2) {
        let step = (pair[1] - pair[0]).norm();
        if remaining <= step && step > 0.0 {
            return Some(pair[0] + (pair[1] - pair[0]) * (remaining / step));
        }
        remaining -= step;
    }
    line.last().copied()
}

fn length_of(line: &[Vector3<f64>]) -> f64 {
    line.windows(2).map(|pair| (pair[1] - pair[0]).norm()).sum()
}

fn spec_error(muscle: &MuscleSpec, message: impl std::fmt::Display) -> BuildError {
    BuildError::Spec(format!("muscle `{}`: {message}", muscle.name))
}

/// Measures one muscle's attachments and centreline on its atlas surface.
fn measure(
    muscle: &MuscleSpec,
    atlas: &Atlas,
    bones: &BTreeMap<String, Bone>,
    reach: f64,
    earlier: &BTreeMap<String, Measured>,
) -> Result<(Measured, Vec<String>), BuildError> {
    let mut notes = Vec::new();
    let surface = Surface::new(atlas.mesh(&muscle.mesh)?);
    let bone = |name: &str| {
        bones
            .get(name)
            .ok_or_else(|| spec_error(muscle, format!("unknown bone `{name}`")))
    };
    let other = |name: &str| {
        earlier
            .get(name)
            .ok_or_else(|| spec_error(muscle, format!("`{name}` must be listed before it")))
    };

    let (origin, sources) = match &muscle.origin.same_as {
        Some(name) => (other(name)?.origin, Vec::new()),
        None => {
            let touching = surface.touching(bone(&muscle.origin.bone)?, reach);
            let centre = surface.centre_of(&touching).ok_or_else(|| {
                spec_error(
                    muscle,
                    format!("its surface does not touch the {}", muscle.origin.bone),
                )
            })?;
            let area: f64 = touching.iter().map(|&v| surface.area[v]).sum();
            notes.push(format!(
                "origin: {:.1} cm² of surface on the {}",
                area * 1e4,
                muscle.origin.bone
            ));
            (centre, touching)
        }
    };
    // Distance along the surface from the origin area, or, when the origin
    // is borrowed, from the surface's vertex nearest to it.
    let sources = if sources.is_empty() {
        let nearest = surface
            .mesh
            .vertices()
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1 - origin).norm().total_cmp(&(b.1 - origin).norm()))
            .map(|(index, _)| vec![index])
            .unwrap_or_default();
        nearest
    } else {
        sources
    };
    let distance = surface.distance_along_surface(&sources);
    let reachable = |v: &usize| distance[*v].is_finite();
    let furthest = distance
        .iter()
        .copied()
        .filter(|d| d.is_finite())
        .fold(0.0, f64::max);

    let (insertion, limit) = match &muscle.insertion.same_as {
        Some(name) => (other(name)?.insertion, furthest),
        None => {
            let touching: Vec<usize> = surface
                .touching(bone(&muscle.insertion.bone)?, reach)
                .into_iter()
                .filter(reachable)
                .collect();
            let far = touching.iter().map(|&v| distance[v]).fold(0.0, f64::max);
            let chosen: Vec<usize> = match muscle.insertion.region {
                Region::Footprint => touching,
                Region::End => touching
                    .into_iter()
                    .filter(|&v| distance[v] >= far - TENDON_END)
                    .collect(),
            };
            let centre = surface.centre_of(&chosen).ok_or_else(|| {
                spec_error(
                    muscle,
                    format!("its surface does not touch the {}", muscle.insertion.bone),
                )
            })?;
            let area: f64 = chosen.iter().map(|&v| surface.area[v]).sum();
            notes.push(format!(
                "insertion: {:.1} cm² of surface on the {} ({})",
                area * 1e4,
                muscle.insertion.bone,
                match muscle.insertion.region {
                    Region::Footprint => "whole contact area",
                    Region::End => "far end of the contact area",
                }
            ));
            // The centreline stops where the insertion's contact area begins.
            let start = chosen
                .iter()
                .map(|&v| distance[v])
                .fold(f64::INFINITY, f64::min);
            (centre, start.min(furthest))
        }
    };

    // The centreline runs the whole length of the muscle, so it is measured
    // from the muscle's proximal end: the point of the surface furthest from
    // the insertion, among those the first measurement started from.
    let tip = sources
        .iter()
        .copied()
        .max_by(|&a, &b| {
            let from_insertion = |v: usize| (surface.mesh.vertices()[v] - insertion).norm();
            from_insertion(a).total_cmp(&from_insertion(b))
        })
        .ok_or_else(|| spec_error(muscle, "its surface has no vertices"))?;
    let from_tip = surface.distance_along_surface(&[tip]);
    let end = from_tip
        .iter()
        .zip(&distance)
        .filter(|(along, first)| along.is_finite() && **first <= limit)
        .map(|(along, _)| *along)
        .fold(0.0, f64::max);
    let mut centreline = surface.centreline(&from_tip, BAND, end);
    centreline.push(insertion);
    Ok((
        Measured {
            origin,
            insertion,
            centreline,
            elbow_radius: None,
        },
        notes,
    ))
}

/// Distance of a point from the elbow's axis.
fn from_elbow_axis(frames: &Frames, point: &Vector3<f64>) -> f64 {
    let r = point - frames.elbow;
    (r - frames.elbow_axis * r.dot(&frames.elbow_axis)).norm()
}

/// Pose with the named coordinates (degrees) set and every other one zero.
fn pose(arm: &Arm, degrees: &BTreeMap<String, f64>) -> Result<DVector<f64>, BuildError> {
    let mut q = DVector::zeros(arm.coordinates.len());
    for (name, value) in degrees {
        let index = arm
            .coordinate(name)
            .ok_or_else(|| BuildError::Spec(format!("unknown coordinate `{name}` in a pose")))?;
        q[index] = value.to_radians();
    }
    Ok(q)
}

/// Builds every muscle of the specification. `skeleton` is the definition
/// without muscles; `frames` its joint centres and axes.
pub fn build(
    atlas: &Atlas,
    spec: &Spec,
    skeleton: &ArmDefinition,
    frames: &Frames,
) -> Result<(Vec<MuscleDefinition>, Vec<String>), BuildError> {
    let reach = spec.contact_reach_mm * 1e-3;
    let mut bones = BTreeMap::new();
    for (name, bone) in &spec.bones {
        bones.insert(name.clone(), Bone::new(name, &atlas.mesh(&bone.file)?)?);
    }
    let body_of = |muscle: &MuscleSpec, bone: &str| {
        spec.bones
            .get(bone)
            .map(|found| found.body.clone())
            .ok_or_else(|| spec_error(muscle, format!("unknown bone `{bone}`")))
    };
    let proximal = |body: &str| body == "thorax" || body == "humerus";

    let mut measured: BTreeMap<String, Measured> = BTreeMap::new();
    let mut muscles = Vec::new();
    let mut report = Vec::new();
    for muscle in &spec.muscles {
        let (mut found, mut notes) = measure(muscle, atlas, &bones, reach, &measured)?;

        // Path points: origin, held points, insertion.
        let mut points = vec![PointDefinition {
            body: body_of(muscle, &muscle.origin.bone)?,
            at: list(&found.origin),
        }];
        for via in &muscle.via {
            let at = at_length(&found.centreline, via.from_proximal_end_mm * 1e-3)
                .ok_or_else(|| spec_error(muscle, "its centreline is empty"))?;
            points.push(PointDefinition {
                body: body_of(muscle, &via.bone)?,
                at: list(&at),
            });
            notes.push(format!(
                "held on the {} {:.0} mm along the centreline ({})",
                via.bone, via.from_proximal_end_mm, via.note
            ));
        }
        points.push(PointDefinition {
            body: body_of(muscle, &muscle.insertion.bone)?,
            at: list(&found.insertion),
        });

        // Wrapping surfaces.
        let mut wraps = Vec::new();
        for wrap in &muscle.wraps {
            let after_point = points
                .windows(2)
                .position(|pair| proximal(&pair[0].body) && !proximal(&pair[1].body))
                .ok_or_else(|| spec_error(muscle, "its path does not cross the elbow"))?;
            let ends = [&points[after_point], &points[after_point + 1]]
                .map(|point| from_elbow_axis(frames, &Vector3::from(point.at)));
            let radius = match &wrap.radius_from {
                Some(name) => measured
                    .get(name)
                    .and_then(|other| other.elbow_radius)
                    .ok_or_else(|| {
                        spec_error(muscle, format!("`{name}` has no elbow radius to borrow"))
                    })?,
                None => {
                    let nearest = found
                        .centreline
                        .iter()
                        .map(|point| from_elbow_axis(frames, point))
                        .fold(f64::INFINITY, f64::min);
                    CLEARANCE * nearest
                }
            }
            .min(CLEARANCE * ends[0])
            .min(CLEARANCE * ends[1]);
            found.elbow_radius = Some(radius);
            notes.push(format!("elbow wrapping radius {:.1} mm", radius * 1e3));
            wraps.push(WrapDefinition {
                after_point,
                body: "humerus".into(),
                surface: WrapSurface::Cylinder {
                    point: list(&frames.elbow),
                    axis: list(&frames.elbow_axis),
                    radius: round(radius),
                    sense: match wrap.surface {
                        // The axis points to the subject's right, so a path
                        // running down the arm in front of it turns
                        // negatively about it.
                        WrapKind::ElbowFront => WrapSense::Negative,
                        WrapKind::ElbowBack => WrapSense::Positive,
                    },
                },
            });
        }

        // Tendon slack length from the fibres' length in the operating pose.
        let fibres = &muscle.fibres;
        let mut definition = MuscleDefinition {
            name: muscle.name.clone(),
            peak_force: fibres.peak_force_n,
            optimal_fibre_length: fibres.optimal_fibre_length_m,
            tendon_slack_length: 1.0, // replaced below
            pennation: round(fibres.pennation_deg.to_radians()),
            points,
            wraps,
            provenance: Vec::new(),
        };
        let mut trial = skeleton.clone();
        trial.muscles = vec![definition.clone()];
        let arm = Arm::assemble(trial, Tendon::Rigid)?;
        let path = &arm.model.muscles()[0].path;
        let length_at = |q: &DVector<f64>| {
            path.state(arm.model.skeleton(), q)
                .map(|state| state.length)
                .map_err(|error| spec_error(muscle, error))
        };
        let operating_length = length_at(&pose(&arm, &muscle.operating.pose_deg)?)?;
        let fibre = muscle.operating.norm_fibre_length * fibres.optimal_fibre_length_m;
        let height = fibres.optimal_fibre_length_m * fibres.pennation_deg.to_radians().sin();
        if fibre <= height {
            return Err(spec_error(
                muscle,
                "the fibres are shorter than pennation allows",
            ));
        }
        let slack = operating_length - (fibre * fibre - height * height).sqrt();
        if slack <= 0.0 {
            return Err(spec_error(
                muscle,
                format!(
                    "the path is {:.1} mm long in the operating pose, shorter than its fibres",
                    operating_length * 1e3
                ),
            ));
        }
        definition.tendon_slack_length = round(slack);

        let reference_length = length_at(&arm.reference_pose())?;
        notes.push(format!(
            "path {:.1} mm in the atlas pose (centreline {:.1} mm); tendon slack length {:.1} mm",
            reference_length * 1e3,
            length_of(&found.centreline) * 1e3,
            slack * 1e3
        ));
        definition.provenance = vec![
            Provenance {
                of: "peak_force, optimal_fibre_length, pennation".into(),
                kind: "measured".into(),
                source: fibres.source.clone(),
                note: fibres.locator.clone(),
            },
            Provenance {
                of: "path".into(),
                kind: "derived".into(),
                source: "bodyparts3d-2009".into(),
                note: format!("Atlas surface {}. {}", muscle.mesh, muscle.note),
            },
            Provenance {
                of: "tendon_slack_length".into(),
                kind: muscle.operating.kind.clone(),
                source: muscle.operating.source.clone(),
                note: format!(
                    "The path length in the stated pose less the fibres at {} of optimal length. {}",
                    muscle.operating.norm_fibre_length, muscle.operating.note
                ),
            },
        ];
        report.push(format!("**{}** — {}.", muscle.name, notes.join("; ")));
        measured.insert(muscle.name.clone(), found);
        muscles.push(definition);
    }
    Ok((muscles, report))
}
