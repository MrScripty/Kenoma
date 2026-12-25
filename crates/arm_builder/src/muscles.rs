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
//! - **Held points** are where the centreline crosses a named level of the
//!   limb ([`levels`]): where a retinaculum or a tendon sheath keeps the
//!   tendon against the skeleton.
//! - A **wrapping surface** at a joint is as large as it can be without
//!   touching the centreline in the atlas pose, so the path passes the joint
//!   at the distance the atlas muscle does: a cylinder about the axis of a
//!   hinge (the elbow), a sphere about the centre of a joint with two axes
//!   (the wrist). No surface is larger than its distance from the path
//!   points on either side of it in any pose the joints between them allow.
//! - A **shaft** is a cylinder through the middle of a long bone where a
//!   muscle attaches to it, along the axis the bone turns about (the
//!   forearm's rotation axis, the humerus's long axis); the muscle winds
//!   round it as the bone turns.
//! - At the shoulder the surface is a **sphere** about the centre of the
//!   head of the humerus: the head itself, or larger where the atlas draws
//!   the muscle's centreline further out.
//! - A muscle the atlas does not draw takes its **path from another model**,
//!   laid on the atlas by bony landmarks (see `borrowed.rs`).
//! - **Peak force** is the specific tension times the muscle's
//!   cross-section, which is the volume its atlas surface encloses divided
//!   by its optimal fibre length.
//! - The **tendon slack length** is what is left of the path, in a stated
//!   pose, after the fibres at their stated length in that pose.

use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

use biomech::model::Tendon;
use biomech_arm::carpus::{PISIFORM, PROXIMAL_ROW};
use biomech_arm::definition::{
    ArmDefinition, MuscleDefinition, PointDefinition, Provenance, Surface as WrapSurface,
    WrapDefinition, WrapSense,
};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use crate::atlas::Atlas;
use crate::borrowed::Mapping;
use crate::skeleton::{round, Frames};
use crate::spec::{End, MuscleSpec, OperatingSpec, Region, Side, Spec, WrapKind};
use crate::surface::{Bone, Surface};
use crate::BuildError;

/// Width of the bands of muscle surface whose centres make the centreline.
const BAND: f64 = 0.010;
/// Length of the far end of a contact area that counts as a tendon's attachment.
const TENDON_END: f64 = 0.015;
/// A wrapping surface is this fraction of the largest size that clears the path.
const CLEARANCE: f64 = 0.98;
/// Half the length of bone measured to find a shaft's middle and thickness.
const SHAFT_SLAB: f64 = 0.010;
/// Steps each joint's range is divided into where a quantity is taken over
/// the ranges of several joints.
const RANGE_STEPS: usize = 8;
/// The shortest tendon a muscle is given when the middle-of-range rule
/// would leave it less; scaling to a person uses the same floor.
use biomech_arm::SHORTEST_TENDON;
/// The largest step of a joint, in radians, when the turn of a path round a
/// cylinder is followed from the atlas pose to the ends of the joint's range.
const TURN_STEP: f64 = 0.175;

/// A cylinder as long as a bone, fixed to a body, in the atlas pose.
#[derive(Clone)]
struct Cylinder {
    body: String,
    point: Vector3<f64>,
    axis: Vector3<f64>,
    radius: f64,
    /// How far the bone reaches along the axis either way from `point`.
    ends: (f64, f64),
}

/// What was measured on one muscle's surface.
struct Measured {
    origin: Vector3<f64>,
    insertion: Vector3<f64>,
    /// Surface points that make each attachment, with the area each stands
    /// for; empty for an attachment borrowed from another muscle.
    patches: BTreeMap<End, Vec<(Vector3<f64>, f64)>>,
    /// Centres of bands of the surface from the muscle's proximal end to
    /// its insertion, then the insertion.
    centreline: Vec<Vector3<f64>>,
    elbow_radius: Option<f64>,
    shafts: BTreeMap<End, Cylinder>,
    holds: Vec<PointDefinition>,
}

/// What the report says about one muscle's strength.
pub struct Strength {
    pub name: String,
    /// The atlas surface and the volume it encloses, in m³; `None` for a
    /// muscle the atlas does not draw.
    /// Since tissue round 14 the volume is the atlas's times `size_factor`.
    pub surface: Option<(String, f64)>,
    /// The volume factor of `spec.toml` (`size`), 1 without one.
    pub size_factor: f64,
    /// For a muscle the atlas does not draw: the volume stated for it in
    /// the specification, in m³, if its peak force is made from one.
    pub stated_volume: Option<f64>,
    pub optimal_fibre_length: f64,
    pub peak_force: f64,
    /// Abbreviation of the muscle in the published table of volumes.
    pub published_volume: Option<String>,
    /// Abbreviations of its compartments in the published model's table.
    pub published_force: Vec<String>,
}

/// Everything the muscle builder hands back.
pub struct Built {
    pub muscles: Vec<MuscleDefinition>,
    pub notes: Vec<String>,
    pub strengths: Vec<Strength>,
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

/// Where a polyline first crosses the plane through `point` perpendicular
/// to `direction`, going the way `direction` points.
pub(crate) fn at_level(
    line: &[Vector3<f64>],
    point: &Vector3<f64>,
    direction: &Vector3<f64>,
) -> Option<Vector3<f64>> {
    let height = |v: &Vector3<f64>| (v - point).dot(direction);
    line.windows(2).find_map(|pair| {
        let (before, after) = (height(&pair[0]), height(&pair[1]));
        (before < 0.0 && after >= 0.0)
            .then(|| pair[0] + (pair[1] - pair[0]) * (-before / (after - before)))
    })
}

/// Carpus round 4: the held point `at` moved round the forearm's axis into
/// the groove on the ulnar head that `groove` describes, keeping its level
/// along the axis. `axis` is a point on the forearm's axis and its unit
/// direction; `styloids` the ulnar and radial styloids' tips. Returns the
/// point and a note of how it was placed.
fn in_ulnar_groove(
    at: &Vector3<f64>,
    groove: &crate::spec::UlnarGrooveSpec,
    ulna: &Bone,
    axis: (&Vector3<f64>, &Vector3<f64>),
    styloids: (&Vector3<f64>, &Vector3<f64>),
) -> Result<(Vector3<f64>, String), String> {
    let (point, direction) = axis;
    let (ulnar, radial) = styloids;
    let height = |p: &Vector3<f64>| (p - point).dot(direction);
    let off_axis = |p: &Vector3<f64>| across(&(p - point), direction);
    let styloid = off_axis(ulnar).normalize();
    let towards_radius = across(&(radial - ulnar), direction).normalize();
    // Turned towards the radius: of the two senses, the one that brings the
    // direction nearer the radial styloid's.
    let turned = |sense: f64| {
        nalgebra::Rotation3::from_axis_angle(
            &nalgebra::Unit::new_normalize(*direction),
            sense * groove.degrees_from_styloid.to_radians(),
        ) * styloid
    };
    let way = if turned(1.0).dot(&towards_radius) >= turned(-1.0).dot(&towards_radius) {
        turned(1.0)
    } else {
        turned(-1.0)
    };
    // The floor: the outermost crossing of the ulna's surface along the ray
    // from the axis, at each level of the span that the ray meets the bone.
    let towards_elbow = if height(ulnar) > 0.0 { -1.0 } else { 1.0 };
    let [near, far] = groove.span_from_tip_mm;
    let mut floors = Vec::new();
    let levels = 11;
    for step in 0..levels {
        let back = near + (far - near) * step as f64 / (levels - 1) as f64;
        let origin = point + direction * (height(ulnar) + towards_elbow * back * 1e-3);
        let outside = |r: f64| ulna.signed_distance(&(origin + way * r)) > 0.0;
        let mut r = 0.025;
        let mut last_inside = None;
        while r > 0.0 {
            if !outside(r) {
                last_inside = Some(r);
                break;
            }
            r -= 0.0001;
        }
        let Some(mut low) = last_inside else { continue };
        let mut high = low + 0.0001;
        for _ in 0..40 {
            let middle = 0.5 * (low + high);
            if outside(middle) {
                high = middle;
            } else {
                low = middle;
            }
        }
        floors.push(0.5 * (low + high));
    }
    if floors.is_empty() {
        return Err("the ray into the ulnar groove meets no part of the ulna".into());
    }
    let floor = floors.iter().sum::<f64>() / floors.len() as f64;
    let reach = floor + groove.centre_above_floor_mm * 1e-3;
    let moved = point + direction * height(at) + way * reach;
    let before = off_axis(at);
    Ok((
        moved,
        format!(
            "in the groove on the ulnar head ({}): turned {:.1} degrees round the forearm's axis \
             from where the atlas draws it, which lies {:.1} degrees from the styloid's tip and \
             {:.1} mm from the axis, to {:.1} degrees from the tip towards the radius, at {:.1} \
             mm from the axis (the ulna's surface there {:.2} mm from the axis, averaged over {} \
             levels {near:.1} to {far:.1} mm proximal to the tip, plus {:.1} mm to the tendon's \
             centre): {}",
            groove.source,
            before.normalize().angle(&way).to_degrees(),
            before.normalize().angle(&styloid).to_degrees(),
            before.norm() * 1e3,
            groove.degrees_from_styloid,
            reach * 1e3,
            floor * 1e3,
            floors.len(),
            groove.centre_above_floor_mm,
            groove.note
        ),
    ))
}

fn length_of(line: &[Vector3<f64>]) -> f64 {
    line.windows(2).map(|pair| (pair[1] - pair[0]).norm()).sum()
}

fn spec_error(muscle: &MuscleSpec, message: impl std::fmt::Display) -> BuildError {
    BuildError::Spec(format!("muscle `{}`: {message}", muscle.name))
}

/// The part of `v` perpendicular to the unit vector `axis`.
fn across(v: &Vector3<f64>, axis: &Vector3<f64>) -> Vector3<f64> {
    v - axis * v.dot(axis)
}

/// A level of the limb: a point on it and the direction along the limb.
type Level = (Vector3<f64>, Vector3<f64>);

/// Named levels of the limb at which tendons are held: a point and the
/// direction along the limb, pointing away from the trunk.
///
/// - `pronator_quadratus`: the upper border of the atlas's pronator
///   quadratus. Above it the flexors of the wrist and fingers are bound
///   among their bellies to the forearm bones; below it their tendons lie
///   free on that muscle, under the fascia, as far as the wrist.
/// - `ulnar_head`: the head of the ulna, where the extensor retinaculum
///   keeps the extensor tendons against the ends of the radius and ulna.
/// - `flexor_retinaculum`: the middle of the atlas's flexor retinaculum,
///   the roof of the carpal tunnel.
/// - `knuckle`: the head of the third metacarpal, where the hoods of the
///   knuckles keep the finger extensors' tendons on the hand.
/// - `humeral_neck`: one radius of the head of the humerus below its
///   centre, where the head ends: there the long tendon of biceps lies in
///   its groove between the tubercles, and the deltoid closes round the
///   bone.
/// - `radial_styloid`, `ulnar_styloid` (carpus round 3): the tips of the
///   styloid processes, where the first compartment of the extensor
///   retinaculum lies on the radius and where the subsheath of extensor
///   carpi ulnaris ends on the ulna (shoap2024: 0.5 mm proximal to the tip).
/// - `wrist_centre` (carpus round 3): the plane through the wrist's centre
///   across the forearm, over the proximal row, where the extensor
///   retinaculum, fixed to the triquetrum and pisiform and not to the ulna,
///   holds the tendon of extensor carpi ulnaris to the carpus.
fn levels(
    frames: &Frames,
    bones: &BTreeMap<String, Bone>,
    head_radius: f64,
    styloids: (Vector3<f64>, Vector3<f64>),
) -> Result<BTreeMap<&'static str, Level>, BuildError> {
    let arm = (frames.elbow - frames.shoulder).normalize();
    let forearm = (frames.wrist - frames.elbow).normalize();
    let hand = (frames.knuckle - frames.wrist).normalize();
    let bone = |name: &str| {
        bones
            .get(name)
            .ok_or_else(|| BuildError::Spec(format!("no surface `{name}` to measure a level on")))
    };
    let retinaculum = bone("flexor_retinaculum")?
        .surface_centre()
        .ok_or_else(|| BuildError::Spec("the flexor retinaculum has no surface".into()))?;
    let (upper_border, _) = bone("pronator_quadratus")?.extent_along(&frames.wrist, &forearm);
    Ok(BTreeMap::from([
        (
            "pronator_quadratus",
            (frames.wrist + forearm * upper_border, forearm),
        ),
        ("ulnar_head", (frames.ulnar_head, forearm)),
        ("flexor_retinaculum", (retinaculum, hand)),
        ("knuckle", (frames.knuckle, hand)),
        ("humeral_neck", (frames.shoulder + arm * head_radius, arm)),
        ("radial_styloid", (styloids.0, forearm)),
        ("wrist_centre", (frames.wrist, forearm)),
        ("ulnar_styloid", (styloids.1, forearm)),
    ]))
}

/// Measures one muscle's attachments and centreline on its atlas surface.
/// Carpus round 3: the part of a contact area furthest from a joint's axis
/// (`elbow`: a point on it and its unit direction) whose centre lies at the
/// measured distance `band.distance_mm` from it: every vertex at least t
/// from the axis, t found by bisection. A broad attachment wraps round its
/// bone, so the centre of a band of vertices lies nearer the axis than they
/// do; cutting the area at t keeps the far part whole.
///
/// Where the attachment continues beyond the bone onto a septum that the
/// atlas does not draw (`band.beyond_bone`) and no part of the bone's area
/// reaches the distance, the whole area's centre is moved up the arm
/// (`elbow.2`, the unit direction towards the shoulder) until it does; the
/// point is then returned as well.
#[allow(clippy::type_complexity)]
fn within_band(
    muscle: &MuscleSpec,
    end: &str,
    surface: &Surface,
    vertices: &[usize],
    band: &crate::spec::AxisBandSpec,
    elbow: (&Vector3<f64>, &Vector3<f64>, &Vector3<f64>),
) -> Result<(Vec<usize>, Option<Vector3<f64>>, String), BuildError> {
    if band.joint != "elbow" {
        return Err(spec_error(
            muscle,
            format!(
                "`from_axis` measures from the elbow only, not `{}`",
                band.joint
            ),
        ));
    }
    let (point, axis, up) = elbow;
    let from_axis = |p: &Vector3<f64>| across(&(p - point), axis).norm() * 1e3;
    let distance = |v: usize| from_axis(&surface.mesh.vertices()[v]);
    let beyond = |t: f64| -> Vec<usize> {
        vertices
            .iter()
            .copied()
            .filter(|&v| distance(v) >= t)
            .collect()
    };
    let centre_at = |list: &[usize]| surface.centre_of(list).map(|c| from_axis(&c));
    let (least, most) = vertices
        .iter()
        .map(|&v| distance(v))
        .fold((f64::INFINITY, 0.0_f64), |(a, b), d| (a.min(d), b.max(d)));
    let whole = centre_at(vertices).unwrap_or(f64::NAN);
    let out_of_reach = || {
        spec_error(
            muscle,
            format!(
                "no part of its {end} area has its centre {:.1} mm from the elbow's axis (the \
                 area spans {least:.1} to {most:.1} mm, its centre {whole:.1} mm)",
                band.distance_mm
            ),
        )
    };
    let (mut low, mut high) = (least, most);
    if centre_at(&beyond(low)).ok_or_else(out_of_reach)? > band.distance_mm {
        return Err(out_of_reach());
    }
    for _ in 0..60 {
        let middle = 0.5 * (low + high);
        match centre_at(&beyond(middle)) {
            Some(found) if found < band.distance_mm => low = middle,
            _ => high = middle,
        }
    }
    let taken = beyond(low);
    let after = centre_at(&taken).ok_or_else(out_of_reach)?;
    if (after - band.distance_mm).abs() > 1.0 {
        // No part of the bone's area has its centre there.
        let Some(tissue) = &band.beyond_bone else {
            return Err(out_of_reach());
        };
        let centre = surface.centre_of(vertices).ok_or_else(out_of_reach)?;
        // |across(c - P + s up)| = d, the root with s >= 0.
        let (c, u) = (across(&(centre - point), axis), across(up, axis));
        let target = band.distance_mm * 1e-3;
        let (qa, qb, qc) = (u.dot(&u), 2.0 * c.dot(&u), c.dot(&c) - target * target);
        let root = (qb * qb - 4.0 * qa * qc).max(0.0).sqrt();
        let step = (-qb + root) / (2.0 * qa);
        if !(step >= 0.0 && step.is_finite()) {
            return Err(out_of_reach());
        }
        let moved = centre + up * step;
        return Ok((
            vertices.to_vec(),
            Some(moved),
            format!(
                "{end} at the measured distance from the elbow's axis ({}): the atlas contact \
                 area spans {least:.1} to {most:.1} mm from the axis, its centre {whole:.1} mm, \
                 and no far part of it has its centre there (the nearest {after:.1} mm); the \
                 attachment continues beyond the bone ({tissue}), so the area's centre is moved \
                 {:.1} mm up the arm, to {:.1} mm from the axis ({})",
                band.source,
                step * 1e3,
                from_axis(&moved),
                band.note
            ),
        ));
    }
    let area = |list: &[usize]| list.iter().map(|&v| surface.area[v]).sum::<f64>() * 1e4;
    Ok((
        taken.clone(),
        None,
        format!(
            "{end} at the measured distance from the elbow's axis ({}): the atlas contact area \
             spans {least:.1} to {most:.1} mm from the axis, its centre {whole:.1} mm; the part \
             at least {low:.1} mm from it, {:.1} of {:.1} cm², is taken, its centre {after:.1} \
             mm ({})",
            band.source,
            area(&taken),
            area(vertices),
            band.note
        ),
    ))
}

fn measure(
    muscle: &MuscleSpec,
    surface: &Surface,
    bones: &BTreeMap<String, Bone>,
    reach: f64,
    earlier: &BTreeMap<String, Measured>,
    elbow: (&Vector3<f64>, &Vector3<f64>, &Vector3<f64>),
) -> Result<(Measured, Vec<String>), BuildError> {
    let mut notes = Vec::new();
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
    let patch = |vertices: &[usize]| -> Vec<(Vector3<f64>, f64)> {
        vertices
            .iter()
            .map(|&v| (surface.mesh.vertices()[v], surface.area[v]))
            .collect()
    };
    let mut patches = BTreeMap::new();
    if muscle.insertion.from_axis.is_some()
        || (muscle.origin.from_axis.is_some() && muscle.origin.same_as.is_some())
    {
        return Err(spec_error(
            muscle,
            "`from_axis` is for an origin measured on its own surface",
        ));
    }

    let (origin, sources) = match &muscle.origin.same_as {
        Some(name) => (other(name)?.origin, Vec::new()),
        None => {
            let touching = surface.touching(bone(&muscle.origin.bone)?, reach);
            // The centreline still starts from the whole area; only the
            // attachment point moves to the measured part of it.
            let mut moved_to = None;
            let attached = match &muscle.origin.from_axis {
                None => touching.clone(),
                Some(band) => {
                    let (taken, point, note) =
                        within_band(muscle, "origin", surface, &touching, band, elbow)?;
                    notes.push(note);
                    moved_to = point;
                    taken
                }
            };
            let centre = moved_to
                .or_else(|| surface.centre_of(&attached))
                .ok_or_else(|| {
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
            patches.insert(End::Origin, patch(&attached));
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
            .filter(|(index, _)| surface.is_main(*index))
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

    let (insertion, limit, chosen_insertion) = match &muscle.insertion.same_as {
        Some(name) => (other(name)?.insertion, furthest, Vec::new()),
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
            patches.insert(End::Insertion, patch(&chosen));
            // The centreline stops where the insertion's contact area begins.
            let start = chosen
                .iter()
                .map(|&v| distance[v])
                .fold(f64::INFINITY, f64::min);
            (centre, start.min(furthest), chosen)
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
    // Shoulder round 3: one part of a broad muscle runs between its bands of
    // the origin and insertion areas; the centreline stays the whole
    // muscle's (it sets the shoulder sphere the muscle lies on).
    let (origin, insertion) = match &muscle.part {
        None => (origin, insertion),
        Some(part) => {
            let (Some(whole_origin), Some(_)) =
                (patches.get(&End::Origin), patches.get(&End::Insertion))
            else {
                return Err(spec_error(
                    muscle,
                    "a part needs its own origin and insertion areas",
                ));
            };
            // Shoulder round 4: a measured footprint in place of the atlas
            // tendon's far end; the line of pull then ends at its centre.
            let footprint = match &muscle.insertion.footprint {
                Some(spec) => Some(crate::muscle_parts::footprint(spec)?),
                None => None,
            };
            let pull_end =
                match &footprint {
                    Some(points) => {
                        let total: f64 = points.iter().map(|(_, a)| a).sum();
                        let centre =
                            points.iter().map(|(p, a)| p * *a).sum::<Vector3<f64>>() / total;
                        notes.push(format!(
                        "insertion from the measured footprint `{}` ({}): {:.1} cm², its centre \
                         {:.1} mm from the atlas tendon end's",
                        muscle.insertion.footprint.as_ref().map_or("", |f| f.name.as_str()),
                        muscle
                            .insertion
                            .footprint
                            .as_ref()
                            .map_or("", |f| f.source.as_str()),
                        total * 1e4,
                        (centre - insertion).norm() * 1e3
                    ));
                        centre
                    }
                    None => insertion,
                };
            let way = crate::muscle_parts::across(whole_origin, &(pull_end - origin))
                .ok_or_else(|| spec_error(muscle, "no direction across its origin area"))?;
            let (at, area) = (surface.mesh.vertices(), &surface.area);
            let mut ends = Vec::new();
            for (end, vertices) in [(End::Origin, &sources), (End::Insertion, &chosen_insertion)] {
                if let (End::Insertion, Some(points)) = (end, &footprint) {
                    let at: Vec<Vector3<f64>> = points.iter().map(|(p, _)| *p).collect();
                    let area: Vec<f64> = points.iter().map(|(_, a)| *a).collect();
                    let all: Vec<usize> = (0..points.len()).collect();
                    // Shoulder round 5: bands along the footprint's length,
                    // front first, where the spec asks.
                    let along = muscle
                        .insertion
                        .footprint
                        .as_ref()
                        .filter(|f| f.bands_along_length)
                        .map(|_| crate::muscle_parts::along_length(points))
                        .map(|w| w.ok_or_else(|| spec_error(muscle, "its footprint has no length")))
                        .transpose()?;
                    let chosen = crate::muscle_parts::band(
                        &all,
                        &at,
                        &area,
                        along.as_ref().unwrap_or(&way),
                        part,
                    );
                    let band_area: f64 = chosen.iter().map(|&v| area[v]).sum();
                    if band_area <= 0.0 {
                        return Err(spec_error(muscle, "an empty band of its footprint"));
                    }
                    let centre = chosen
                        .iter()
                        .map(|&v| at[v] * area[v])
                        .sum::<Vector3<f64>>()
                        / band_area;
                    notes.push(format!(
                        "part {} of {}: {:.1} cm² of the measured footprint, its centre {:.1} mm \
                         from the footprint's",
                        part.index + 1,
                        part.of,
                        band_area * 1e4,
                        (centre - pull_end).norm() * 1e3
                    ));
                    patches.insert(end, chosen.iter().map(|&v| (at[v], area[v])).collect());
                    ends.push(centre);
                    continue;
                }
                let chosen = crate::muscle_parts::band(vertices, at, area, &way, part);
                let centre = surface
                    .centre_of(&chosen)
                    .ok_or_else(|| spec_error(muscle, "an empty band"))?;
                let band_area: f64 = chosen.iter().map(|&v| area[v]).sum();
                notes.push(format!(
                    "part {} of {}: {:.1} cm² of the {} area, its centre {:.1} mm from the whole \
                     area's",
                    part.index + 1,
                    part.of,
                    band_area * 1e4,
                    match end {
                        End::Origin => "origin",
                        End::Insertion => "insertion",
                    },
                    (centre
                        - match end {
                            End::Origin => origin,
                            End::Insertion => insertion,
                        })
                    .norm()
                        * 1e3
                ));
                patches.insert(end, patch(&chosen));
                ends.push(centre);
            }
            (ends[0], ends[1])
        }
    };
    centreline.push(insertion);
    Ok((
        Measured {
            origin,
            insertion,
            patches,
            centreline,
            elbow_radius: None,
            shafts: BTreeMap::new(),
            holds: Vec::new(),
        },
        notes,
    ))
}

/// What one muscle's atlas surface (or borrowed path) gives for its ends,
/// before any measured site: the attachments, the centreline and the held
/// points, with notes for the build report.
#[allow(clippy::too_many_arguments)]
fn carried_ends(
    muscle: &MuscleSpec,
    surface: Option<&Surface>,
    bones: &BTreeMap<String, Bone>,
    reach: f64,
    measured: &BTreeMap<String, Measured>,
    frames: &Frames,
    mappings: &BTreeMap<String, Mapping>,
) -> Result<(Measured, Vec<String>), BuildError> {
    Ok(match (surface, &muscle.borrowed) {
        (Some(surface), None) => measure(
            muscle,
            surface,
            bones,
            reach,
            measured,
            (
                &frames.elbow,
                &frames.elbow_axis,
                &(frames.shoulder - frames.elbow).normalize(),
            ),
        )?,
        (None, Some(path)) => {
            let mapping = mappings
                .get(&path.model)
                .ok_or_else(|| spec_error(muscle, format!("no borrowed model `{}`", path.model)))?;
            let mut placed: Vec<(String, Vector3<f64>)> = path
                .points
                .iter()
                .map(|point| {
                    (
                        match point.frame {
                            crate::spec::FrameName::Thorax => "thorax".to_string(),
                            crate::spec::FrameName::Humerus => "humerus".to_string(),
                        },
                        mapping.place(point.frame, &point.at),
                    )
                })
                .collect();
            let mut described = vec![format!(
                "path of {} points taken from the model `{}`",
                placed.len(),
                path.model
            )];
            if let Some(extension) = path.extend_origin_m {
                // Move the first point back along the line from the
                // second through it; both lie on the same body.
                let (Some((first_body, first)), Some((second_body, second))) =
                    (placed.first(), placed.get(1))
                else {
                    return Err(spec_error(muscle, "an extended path needs two points"));
                };
                if first_body != second_body {
                    return Err(spec_error(
                        muscle,
                        "an extended path's first two points must be on one body",
                    ));
                }
                let along = (first - second).normalize();
                let moved = first + along * extension;
                if let Some(point) = placed.first_mut() {
                    point.1 = moved;
                }
                described.push(format!(
                    "its first point moved {:.1} mm back along its first segment",
                    extension * 1e3
                ));
            }
            let (Some(first), Some(last)) = (placed.first(), placed.last()) else {
                return Err(spec_error(muscle, "its borrowed path has no points"));
            };
            let middle = placed.len().saturating_sub(1).max(1);
            (
                Measured {
                    origin: first.1,
                    insertion: last.1,
                    patches: BTreeMap::new(),
                    centreline: placed.iter().map(|(_, at)| *at).collect(),
                    elbow_radius: None,
                    shafts: BTreeMap::new(),
                    holds: placed[1..middle]
                        .iter()
                        .map(|(body, at)| PointDefinition {
                            body: body.clone(),
                            at: list(at),
                        })
                        .collect(),
                },
                described,
            )
        }
        _ => {
            return Err(spec_error(
                muscle,
                "it needs either an atlas surface (`mesh`) or a borrowed path",
            ))
        }
    })
}

/// The skeleton without muscles, for asking where things are in other poses.
struct Rig {
    arm: Arm,
    /// Bodies in order from the trunk outward, each with its coordinates.
    chain: Vec<(String, Vec<usize>)>,
}

impl Rig {
    fn new(skeleton: &ArmDefinition) -> Result<Self, BuildError> {
        let arm = Arm::assemble_as_drawn(skeleton.clone(), Tendon::Rigid)?;
        let mut chain: Vec<(String, Vec<usize>)> = skeleton
            .bodies
            .iter()
            .map(|body| {
                let coordinates = body
                    .joints
                    .iter()
                    .filter_map(|joint| arm.coordinate(&joint.coordinate))
                    .collect();
                (body.name.clone(), coordinates)
            })
            .collect();
        // The carpus's driven bodies (carpus round 2) lie between the
        // radius and the hand and move with the wrist's coordinates.
        if let Some(carpus) = &skeleton.carpus {
            let wrist: Vec<usize> = [&carpus.flexion, &carpus.deviation]
                .iter()
                .filter_map(|name| arm.coordinate(name))
                .collect();
            if let Some(hand) = chain.iter().position(|(name, _)| name == "hand") {
                let mut carried = vec![(PROXIMAL_ROW.to_string(), wrist.clone())];
                if carpus.pisiform.is_some() {
                    carried.push((PISIFORM.to_string(), wrist));
                }
                for (offset, entry) in carried.into_iter().enumerate() {
                    chain.insert(hand + offset, entry);
                }
            }
        }
        Ok(Self { arm, chain })
    }

    /// Position of a body in the chain from the trunk outward.
    fn rank(&self, body: &str) -> Result<usize, BuildError> {
        self.chain
            .iter()
            .position(|(name, _)| name == body)
            .ok_or_else(|| BuildError::Spec(format!("unknown body `{body}`")))
    }

    /// The coordinates of the joints between two bodies.
    fn between(&self, a: &str, b: &str) -> Result<Vec<usize>, BuildError> {
        let (a, b) = (self.rank(a)?, self.rank(b)?);
        let mut found: Vec<usize> = self
            .chain
            .iter()
            .enumerate()
            .filter(|(rank, _)| *rank > a.min(b) && *rank <= a.max(b))
            .flat_map(|(_, (_, coordinates))| coordinates.iter().copied())
            .collect();
        // The carpus's bodies share the wrist's coordinates.
        let mut seen = std::collections::BTreeSet::new();
        found.retain(|coordinate| seen.insert(*coordinate));
        Ok(found)
    }

    /// Poses that cover the ranges of the given coordinates on a grid, every
    /// other coordinate at its atlas value.
    fn poses(&self, coordinates: &[usize]) -> Vec<DVector<f64>> {
        let mut poses = vec![self.arm.reference_pose()];
        for &coordinate in coordinates {
            let [low, high] = self.arm.coordinates[coordinate].range;
            poses = poses
                .iter()
                .flat_map(|pose| {
                    (0..=RANGE_STEPS).map(move |step| {
                        let mut next = pose.clone();
                        next[coordinate] = low + (high - low) * step as f64 / RANGE_STEPS as f64;
                        next
                    })
                })
                .collect();
        }
        poses
    }

    /// Where a point given in the atlas pose is in pose `q`, carried by `body`.
    fn carried(
        &self,
        body: &str,
        at: &Vector3<f64>,
        q: &DVector<f64>,
    ) -> Result<Vector3<f64>, BuildError> {
        let found = self
            .arm
            .body(body)
            .ok_or_else(|| BuildError::Spec(format!("unknown body `{body}`")))?;
        let kinematics = self
            .arm
            .model
            .skeleton()
            .kinematics(q)
            .map_err(|error| BuildError::Spec(error.to_string()))?;
        Ok(self.arm.carried(found, at, &kinematics)?)
    }

    /// The least distance, over the ranges of the joints between them, from
    /// a path point to a point (`axis` `None`) or a line (through `centre`
    /// along `axis`) fixed to `body`. With `ends`, only poses in which the
    /// path point is level with the part of the line between those heights
    /// count.
    fn least_distance(
        &self,
        body: &str,
        centre: &Vector3<f64>,
        axis: Option<&Vector3<f64>>,
        ends: Option<(f64, f64)>,
        point: &PointDefinition,
    ) -> Result<f64, BuildError> {
        let at = Vector3::from(point.at);
        let mut least = f64::INFINITY;
        for q in self.poses(&self.between(body, &point.body)?) {
            let r = self.carried(&point.body, &at, &q)? - self.carried(body, centre, &q)?;
            let distance = match axis {
                Some(axis) => {
                    let along = (self.carried(body, &(centre + axis), &q)?
                        - self.carried(body, centre, &q)?)
                    .normalize();
                    let height = r.dot(&along);
                    if ends.is_some_and(|(low, high)| height < low || height > high) {
                        continue;
                    }
                    across(&r, &along).norm()
                }
                None => r.norm(),
            };
            least = least.min(distance);
        }
        Ok(least)
    }
}

/// The heights below the head's centre, along the humerus's long axis and
/// in units of the head's radius, over which the neck's radius is taken
/// (shoulder round 6): where the shoulder's sphere passed inside the neck
/// and metaphysis, 17 to 21 mm below the centre of a 22.9 mm head (round
/// 5's deepest points; judgement).
const NECK_SLAB: (f64, f64) = (0.7, 1.0);

/// The head of the humerus joined to its neck for a path that crosses the
/// shoulder (shoulder round 6, `Obstacle::HeadAndNeck`): the sphere by the
/// shoulder's rule; the neck about the humerus's long axis through the
/// head's centre, its radius the atlas bone's mean distance from that axis
/// over [`NECK_SLAB`], less the clearance, and no more than lets the span's
/// end points lie outside it. With its note for the build report.
fn head_and_neck(
    rig: &Rig,
    humerus: &Bone,
    frames: &Frames,
    head_radius: f64,
    centreline: &[Vector3<f64>],
    ends: [&PointDefinition; 2],
) -> Result<(WrapSurface, String), BuildError> {
    let centre = frames.shoulder;
    let axis = (frames.elbow - frames.shoulder).normalize();
    let nearest = finely(centreline)
        .iter()
        .map(|point| (point - centre).norm())
        .fold(f64::INFINITY, f64::min);
    let mut radius = head_radius.max(CLEARANCE * nearest);
    for end in ends {
        radius = radius.min(CLEARANCE * rig.least_distance("humerus", &centre, None, None, end)?);
    }
    let (low, high) = (NECK_SLAB.0 * head_radius, NECK_SLAB.1 * head_radius);
    let (sum, count) = humerus
        .vertices()
        .filter(|v| {
            let height = (*v - centre).dot(&axis);
            height >= low && height <= high
        })
        .fold((0.0, 0_usize), |(sum, count), v| {
            (sum + across(&(v - centre), &axis).norm(), count + 1)
        });
    if count == 0 {
        return Err(BuildError::Spec(
            "the humerus has no surface level with its neck".into(),
        ));
    }
    let bone = sum / count as f64;
    let mut neck = CLEARANCE * bone;
    for end in ends {
        neck = neck.min(
            CLEARANCE
                * rig.least_distance(
                    "humerus",
                    &centre,
                    Some(&axis),
                    Some((0.0, f64::INFINITY)),
                    end,
                )?,
        );
    }
    let neck = neck.min(radius);
    let crease = (radius * radius - neck * neck).sqrt();
    let note = format!(
        "head and neck of the humerus: the head's sphere {:.1} mm (the head {:.1} mm; the \
         centreline passes its centre at {:.1} mm), the neck {:.1} mm about the humerus's long \
         axis (the atlas bone {:.1} mm from it on average, {:.0} to {:.0} mm below the head's \
         centre), meeting {:.1} mm below the centre",
        radius * 1e3,
        head_radius * 1e3,
        nearest * 1e3,
        neck * 1e3,
        bone * 1e3,
        low * 1e3,
        high * 1e3,
        crease * 1e3
    );
    Ok((
        WrapSurface::HeadAndNeck {
            centre: list(&centre),
            axis: list(&axis),
            radius: round(radius),
            neck_radius: round(neck),
        },
        note,
    ))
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

/// The shaft of a long bone under one of a muscle's attachments, and the
/// attachment put on the shaft's surface.
///
/// The cylinder runs through the middle of the bone at the level of the
/// attachment, along the axis the bone turns about: the forearm's rotation
/// axis for a forearm bone, the humerus's long axis for the humerus. The
/// centre of an attachment area that curves round the bone lies inside the
/// bone, so the attachment is put at the area's mean distance from the
/// cylinder's axis, in the direction of the area's centre; the cylinder is
/// a little thinner than that, so that the path leaves the attachment along
/// the bone's surface. An attachment with no measured area (one taken from
/// another model) is put on the bone's surface: at the mean distance of
/// the bone's own surface from the axis.
fn shaft(
    bone: &Bone,
    body: &str,
    attachment: &Vector3<f64>,
    area: &[(Vector3<f64>, f64)],
    frames: &Frames,
) -> Option<(Cylinder, Vector3<f64>, f64)> {
    let axis = if body == "humerus" {
        (frames.shoulder - frames.elbow).normalize()
    } else {
        frames.forearm_axis
    };
    let (centre, bone_radius) = bone.shaft_at(attachment, &axis, SHAFT_SLAB)?;
    let total: f64 = area.iter().map(|(_, weight)| weight).sum();
    let distance = if total > 0.0 {
        area.iter()
            .map(|(at, weight)| across(&(at - centre), &axis).norm() * weight)
            .sum::<f64>()
            / total
    } else {
        bone_radius
    };
    let towards = across(&(attachment - centre), &axis);
    let moved = centre + axis * (attachment - centre).dot(&axis) + towards.normalize() * distance;
    Some((
        Cylinder {
            body: body.to_string(),
            point: centre,
            axis,
            radius: CLEARANCE * distance,
            ends: bone.extent_along(&centre, &axis),
        },
        moved,
        bone_radius,
    ))
}

/// Where a line first crosses the plane through `centre` across `along`
/// (the joint line), interpolated between its points.
fn joint_line_crossing(
    line: &[Vector3<f64>],
    centre: &Vector3<f64>,
    along: &Vector3<f64>,
) -> Option<Vector3<f64>> {
    line.windows(2).find_map(|pair| {
        let (a, b) = ((pair[0] - centre).dot(along), (pair[1] - centre).dot(along));
        (a * b <= 0.0 && a != b).then(|| pair[0] + (pair[1] - pair[0]) * (a / (a - b)))
    })
}

/// How far the bone's surface reaches from the joint's axis (through
/// `centre` along `axis`) towards `at`, on the joint line, as the layer was
/// measured on MRI (tools/research/refit/brachialis_mri.py): over the middle
/// half of the condyle's width, in 1 mm stations along the axis, the
/// furthest vertex within 2 mm of the joint line's plane (across `along`)
/// and within 20° of `at`'s bearing round the axis; the median of the
/// stations.
fn bone_reach(
    bone: &Bone,
    centre: &Vector3<f64>,
    axis: &Vector3<f64>,
    along: &Vector3<f64>,
    at: &Vector3<f64>,
) -> Option<f64> {
    let toward = across(&(at - centre), axis).normalize();
    let slab: Vec<Vector3<f64>> = bone
        .vertices()
        .map(|vertex| vertex - centre)
        .filter(|r| r.dot(along).abs() <= 0.002)
        .collect();
    let (low, high) = slab
        .iter()
        .map(|r| r.dot(axis))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), s| {
            (low.min(s), high.max(s))
        });
    let quarter = 0.25 * (high - low);
    let stations = ((high - low - 2.0 * quarter) / 0.001).floor() as usize;
    let mut reach: Vec<f64> = (0..=stations)
        .filter_map(|k| {
            let station = low + quarter + 0.001 * k as f64;
            slab.iter()
                .filter(|r| {
                    let out = across(r, axis);
                    (r.dot(axis) - station).abs() <= 0.0005
                        && out.norm() > 0.0
                        && out.normalize().dot(&toward) >= 20.0_f64.to_radians().cos()
                })
                .map(|r| across(r, axis).norm())
                .reduce(f64::max)
        })
        .collect();
    reach.sort_by(f64::total_cmp);
    reach.get(reach.len() / 2).copied()
}

/// Points along a line no more than a millimetre apart, its own points among them.
fn finely(line: &[Vector3<f64>]) -> Vec<Vector3<f64>> {
    let mut points = Vec::new();
    for pair in line.windows(2) {
        let pieces = ((pair[1] - pair[0]).norm() / 0.001).ceil().max(1.0) as usize;
        points.extend(
            (0..pieces).map(|i| pair[0] + (pair[1] - pair[0]) * (i as f64 / pieces as f64)),
        );
    }
    points.extend(line.last());
    points
}

/// A cylinder and the path points on either side of it.
struct Wound<'a> {
    /// The body the cylinder is fixed to.
    body: &'a str,
    /// A point on the cylinder's axis and the axis, in the atlas pose.
    point: &'a Vector3<f64>,
    axis: &'a Vector3<f64>,
    /// The path points before and after the cylinder.
    ends: (&'a PointDefinition, &'a PointDefinition),
    /// The side of the axis the path passes between them: a direction in
    /// the atlas pose, carried by the cylinder's body.
    passed: &'a Vector3<f64>,
}

/// How a path winds round a cylinder as joints turn.
///
/// The turn about the cylinder's axis from the path point before it to the
/// one after it grows or shrinks as the joints move. A path that has
/// unwound (its far point has turned back past the near one) must stay
/// straight rather than count as wound a full turn the other way, so the
/// model is told which full turn the turn lies in: the one centred on the
/// middle of its range over the ranges of the joints.
struct Winding {
    /// +1 for a positive turn about the cylinder's axis, −1 for a negative one.
    way: f64,
    /// The turn, the way the path winds, in the atlas pose.
    in_atlas: f64,
    /// The least and greatest turn over the joints' ranges.
    range: (f64, f64),
    /// The turn the model counts from.
    least_turn: f64,
}

impl Winding {
    /// Follows the turn from the atlas pose out to both ends of the range
    /// of each of `coordinates` in steps of at most [`TURN_STEP`]. `way`
    /// fixes the way round; without it the path turns from the point before
    /// the cylinder towards the side passed, and `None` is returned when
    /// that point lies on that side already or opposite it.
    fn measure(
        rig: &Rig,
        wound: &Wound,
        way: Option<f64>,
        coordinates: &[usize],
    ) -> Result<Option<Self>, BuildError> {
        // In a pose: the axis, and across it the directions of the two path
        // points and of the side passed.
        let directions = |q: &DVector<f64>| -> Result<[Vector3<f64>; 4], BuildError> {
            let centre = rig.carried(wound.body, wound.point, q)?;
            let axis =
                (rig.carried(wound.body, &(wound.point + wound.axis), q)? - centre).normalize();
            let flat = |v: Vector3<f64>| across(&v, &axis).normalize();
            let (before, after) = wound.ends;
            Ok([
                axis,
                flat(rig.carried(&before.body, &Vector3::from(before.at), q)? - centre),
                flat(rig.carried(&after.body, &Vector3::from(after.at), q)? - centre),
                flat(rig.carried(wound.body, &(wound.point + wound.passed), q)? - centre),
            ])
        };
        let signed = |axis: &Vector3<f64>, u: &Vector3<f64>, v: &Vector3<f64>| {
            axis.dot(&u.cross(v)).atan2(u.dot(v))
        };
        let atlas = rig.arm.reference_pose();
        let [axis, before, after, passed] = directions(&atlas)?;
        let first = signed(&axis, &before, &passed);
        let way = match way {
            Some(way) => way,
            None if first.abs() < 0.2 || first.abs() > PI - 0.2 => return Ok(None),
            None => first.signum(),
        };
        let in_atlas = way * (first + signed(&axis, &passed, &after));
        let mut range = (in_atlas, in_atlas);
        let mut reached = vec![(atlas, in_atlas)];
        for &coordinate in coordinates {
            let mut next = Vec::new();
            for (pose, turn) in &reached {
                next.push((pose.clone(), *turn));
                for limit in rig.arm.coordinates[coordinate].range {
                    let span = limit - pose[coordinate];
                    let steps = (span.abs() / TURN_STEP).ceil().max(1.0) as usize;
                    let (mut at, mut current) = (pose.clone(), *turn);
                    for step in 1..=steps {
                        at[coordinate] = pose[coordinate] + span * step as f64 / steps as f64;
                        let [axis, before, after, _] = directions(&at)?;
                        // The same turn, in the full turn nearest the last value.
                        let raw = way * signed(&axis, &before, &after);
                        current = raw + TAU * ((current - raw) / TAU).round();
                        range = (range.0.min(current), range.1.max(current));
                        next.push((at.clone(), current));
                    }
                }
            }
            reached = next;
        }
        Ok(Some(Self {
            way,
            in_atlas,
            range,
            least_turn: (range.0 + range.1) / 2.0 - PI,
        }))
    }

    fn sense(&self) -> WrapSense {
        if self.way > 0.0 {
            WrapSense::Positive
        } else {
            WrapSense::Negative
        }
    }

    fn describe(&self, joints: &str) -> String {
        format!(
            "a {} turn of {:.0}° in the atlas pose and {:.0}° to {:.0}° over the range of \
             {joints}, counted from {:.0}°",
            if self.way > 0.0 {
                "positive"
            } else {
                "negative"
            },
            self.in_atlas.to_degrees(),
            self.range.0.to_degrees(),
            self.range.1.to_degrees(),
            self.least_turn.to_degrees()
        )
    }
}
/// Own-mesh stage 10: the muscle's fan, when its stage is on.
fn active_fan<'a>(muscle: &'a MuscleSpec, spec: &Spec) -> Option<&'a crate::spec::FanSpec> {
    muscle
        .fan
        .as_ref()
        .filter(|fan| spec.shoulder_stage(&fan.stage))
}

/// A fan's origins: each line's place from the jugular notch `ij` by the
/// thorax's breadth |IJ − AC| in the fan's frame (world axes: x forward,
/// y up, z right), put on the bone's nearest point; with how far that moved
/// it, metres.
fn fan_origins(
    fan: &crate::spec::FanSpec,
    ij: &Vector3<f64>,
    ac: &Vector3<f64>,
    bone: &Bone,
) -> Result<Vec<(Vector3<f64>, f64)>, String> {
    if fan.lines.is_empty() {
        return Err("a fan needs at least one line".into());
    }
    let breadth = (ac - ij).norm();
    let axes = match fan.frame {
        // Right, up, back.
        crate::spec::FanFrame::Thorax => [Vector3::z(), Vector3::y(), -Vector3::x()],
        // Along the notch to AC, up made square to it, back = along × up.
        crate::spec::FanFrame::Clavicle => {
            let along = (ac - ij).normalize();
            let up = (Vector3::y() - along * along.y).normalize();
            [along, up, along.cross(&up)]
        }
    };
    fan.lines
        .iter()
        .map(|line| {
            let wanted = ij + (axes[0] * line[0] + axes[1] * line[1] + axes[2] * line[2]) * breadth;
            let at = bone
                .closest(&wanted)
                .ok_or_else(|| format!("the {} has no surface", fan.bone))?;
            Ok((at, (at - wanted).norm()))
        })
        .collect()
}

/// The same cylinder passed the other way round: a path's span reversed
/// turns the same amount the other way about the axis, so its sense flips
/// and its turn is counted from the same value.
fn reversed_wrap(wrap: &WrapDefinition, least: Option<f64>) -> Result<WrapDefinition, String> {
    let mut wrap = wrap.clone();
    match &mut wrap.surface {
        WrapSurface::Cylinder {
            sense, least_turn, ..
        } => {
            *sense = match sense {
                WrapSense::Positive => WrapSense::Negative,
                WrapSense::Negative => WrapSense::Positive,
                WrapSense::Shortest => WrapSense::Shortest,
            };
            if let Some(least) = least {
                *least_turn = round(least);
            }
        }
        _ => return Err("a fan's path may pass round a cylinder only".into()),
    }
    Ok(wrap)
}

/// Own-mesh stage 10: the parts that make a path from `origins[main]` to the
/// insertion (`points`, `wraps`) the mean of the fan's lines, each line
/// taking an equal share of the force: the path's own line taken back by
/// all but its share, and each other line from the insertion back to its
/// origin, round the same shaft with the turn measured for that line over
/// the shoulder's rotation. The construction is checked: the path with its
/// parts is as long as the mean of the lines, drawn alone, in poses over
/// the shoulder's range.
fn fan_parts(
    muscle: &MuscleSpec,
    points: &[PointDefinition],
    wraps: &[WrapDefinition],
    origins: &[PointDefinition],
    main: usize,
    rig: &Rig,
) -> Result<Vec<biomech_arm::definition::PathPartDefinition>, BuildError> {
    use biomech_arm::definition::PathPartDefinition;
    let fail = |message: &str| spec_error(muscle, format!("its fan: {message}"));
    let [_, insertion] = points else {
        return Err(fail(
            "the path must run from the origin to the insertion alone",
        ));
    };
    let [shaft] = wraps else {
        return Err(fail("the path must pass round one shaft"));
    };
    let passes = muscle
        .wraps
        .iter()
        .find(|w| w.surface == WrapKind::Shaft && w.about == Some(End::Insertion))
        .and_then(|w| w.passes)
        .ok_or_else(|| fail("its shaft must be about the insertion"))?;
    let WrapSurface::Cylinder {
        point, axis, sense, ..
    } = &shaft.surface
    else {
        return Err(fail("the shaft must be a cylinder"));
    };
    let way = match sense {
        WrapSense::Positive => 1.0,
        WrapSense::Negative => -1.0,
        WrapSense::Shortest => return Err(fail("the shaft's sense must be set")),
    };
    let rotation = rig
        .arm
        .coordinate("shoulder_rotation")
        .ok_or_else(|| fail("no shoulder rotation"))?;
    let (point, axis) = (Vector3::from(*point), Vector3::from(*axis));
    let passed = side(passes);
    let share = 1.0 / origins.len() as f64;
    let mut parts = Vec::new();
    let mut lines = Vec::new();
    for (k, origin) in origins.iter().enumerate() {
        let winding = Winding::measure(
            rig,
            &Wound {
                body: &shaft.body,
                point: &point,
                axis: &axis,
                ends: (origin, insertion),
                passed: &passed,
            },
            Some(way),
            &[rotation],
        )?
        .ok_or_else(|| fail("no turn round the shaft"))?;
        let mut forward = shaft.clone();
        if let WrapSurface::Cylinder { least_turn, .. } = &mut forward.surface {
            *least_turn = round(winding.least_turn);
        }
        lines.push((vec![origin.clone(), insertion.clone()], forward));
        if k == main {
            parts.insert(
                0,
                PathPartDefinition {
                    share: -(1.0 - share),
                    offset: 0.0,
                    relative: false,
                    points: vec![insertion.clone(), origin.clone()],
                    wraps: vec![reversed_wrap(shaft, None).map_err(|m| fail(&m))?],
                    note: format!(
                        "the path's own line (fan line {}) taken back by all but its share",
                        k + 1
                    ),
                },
            );
        } else {
            parts.push(PathPartDefinition {
                share,
                offset: 0.0,
                relative: false,
                points: vec![insertion.clone(), origin.clone()],
                wraps: vec![reversed_wrap(shaft, Some(winding.least_turn)).map_err(|m| fail(&m))?],
                note: format!("fan line {}, from the insertion back to its origin", k + 1),
            });
        }
    }
    // The check: the fan against its lines drawn alone.
    let dummy = |name: String, points, wraps, parts| MuscleDefinition {
        name,
        peak_force: 1.0,
        optimal_fibre_length: 0.1,
        tendon_slack_length: 0.1,
        pennation: 0.0,
        tendon_strain_at_peak_force: 0.033,
        points,
        wraps,
        provenance: Vec::new(),
        parts,
        slack_end: None,
    };
    let mut trial = rig.arm.definition.clone();
    trial.muscles = vec![dummy(
        "fan".into(),
        points.to_vec(),
        wraps.to_vec(),
        parts.clone(),
    )];
    for (k, (line, wrap)) in lines.into_iter().enumerate() {
        trial
            .muscles
            .push(dummy(format!("line {k}"), line, vec![wrap], Vec::new()));
    }
    let arm = Arm::assemble_as_drawn(trial, Tendon::Rigid)?;
    let coordinate = |name: &str| arm.coordinate(name).ok_or_else(|| fail("no shoulder"));
    let (flexion, abduction) = (
        coordinate("shoulder_flexion")?,
        coordinate("shoulder_abduction")?,
    );
    for (f, a, r) in [
        (0.0, 0.0, 0.0),
        (0.0, 60.0, 0.0),
        (0.0, 120.0, 0.0),
        (60.0, 0.0, 0.0),
        (120.0, 0.0, 0.0),
        (30.0, 40.0, -60.0),
        (30.0, 40.0, 60.0),
    ] {
        let mut q = arm.reference_pose();
        for (index, degrees) in [(flexion, f), (abduction, a), (rotation, r)] {
            q[index] = f64::to_radians(degrees);
        }
        let length = |k: usize| -> Result<f64, BuildError> {
            Ok(arm.model.muscles()[k]
                .path
                .state(arm.model.skeleton(), &q)
                .map_err(|error| fail(&format!("{error}")))?
                .length)
        };
        let fan = length(0)?;
        let mut mean = 0.0;
        for k in 1..arm.model.muscles().len() {
            mean += length(k)? * share;
        }
        if (fan - mean).abs() > 1e-9 {
            return Err(fail(&format!(
                "{:.4} mm long against its lines' mean {:.4} mm at flexion {f}°, abduction {a}°, \
                 rotation {r}°",
                fan * 1e3,
                mean * 1e3
            )));
        }
    }
    Ok(parts)
}

/// The world direction of a side of the limb in the atlas pose.
fn side(side: Side) -> Vector3<f64> {
    match side {
        Side::Anterior => Vector3::x(),
        Side::Posterior => -Vector3::x(),
        Side::Medial => -Vector3::z(),
        Side::Lateral => Vector3::z(),
    }
}

/// Fibre length divided by optimal length, and the path length it is stated
/// for: in a pose, or at the middle of the path's range of length.
fn operating_length(
    muscle: &MuscleSpec,
    operating: &OperatingSpec,
    arm: &Arm,
    rig: &Rig,
    bodies: (&str, &str),
) -> Result<(f64, f64, String), BuildError> {
    let path = &arm.model.muscles()[0].path;
    let length_at = |q: &DVector<f64>| {
        path.state(arm.model.skeleton(), q)
            .map(|state| state.length)
            .map_err(|error| {
                spec_error(
                    muscle,
                    format!("{error} (in the operating pose {:?})", q.as_slice()),
                )
            })
    };
    match (operating.norm_fibre_length, operating.middle_of_range) {
        (Some(norm), None) => Ok((
            norm,
            length_at(&pose(arm, &operating.pose_deg)?)?,
            format!(
                "The path length in the stated pose less the fibres at {norm} of optimal length."
            ),
        )),
        (None, Some(norm)) => {
            let (mut shortest, mut longest) = (f64::INFINITY, 0.0_f64);
            for q in rig.poses(&rig.between(bodies.0, bodies.1)?) {
                let length = length_at(&q)?;
                shortest = shortest.min(length);
                longest = longest.max(length);
            }
            Ok((
                norm,
                (shortest + longest) / 2.0,
                format!(
                    "The path is {:.1} to {:.1} mm long over the ranges of the joints it crosses; \
                     the middle of that range less the fibres at {norm} of optimal length.",
                    shortest * 1e3,
                    longest * 1e3
                ),
            ))
        }
        _ => Err(spec_error(
            muscle,
            "its operating entry needs either `norm_fibre_length` or `middle_of_range`",
        )),
    }
}

/// Builds every muscle of the specification. `skeleton` is the definition
/// without muscles; `frames` its joint centres and axes.
pub fn build(
    atlas: &Atlas,
    spec: &Spec,
    skeleton: &ArmDefinition,
    frames: &Frames,
) -> Result<Built, BuildError> {
    let reach = spec.contact_reach_mm * 1e-3;
    let mut bones = BTreeMap::new();
    for (name, bone) in &spec.bones {
        let meshes = bone
            .files
            .iter()
            .map(|file| atlas.mesh(file))
            .collect::<Result<Vec<_>, _>>()?;
        bones.insert(name.clone(), Bone::new(name, meshes)?);
    }
    let body_of = |muscle: &MuscleSpec, bone: &str| {
        spec.bones
            .get(bone)
            .map(|found| found.body.clone())
            .ok_or_else(|| spec_error(muscle, format!("unknown bone `{bone}`")))
    };
    let rig = Rig::new(skeleton)?;
    let landmarks = spec
        .sites
        .as_ref()
        .map(|sites| crate::sites::Landmarks::read(sites, atlas))
        .transpose()?;
    let head_radius = atlas.fitted_radius("humeral_head")?;
    let (radial_styloid_tip, ulnar_styloid_tip) = (
        atlas.landmark("radial_styloid_tip")?,
        atlas.landmark("ulnar_styloid_tip")?,
    );
    let levels = levels(
        frames,
        &bones,
        head_radius,
        (radial_styloid_tip, ulnar_styloid_tip),
    )?;

    let mut report = Vec::new();
    if let (Some(sites), Some(found)) = (&spec.sites, &landmarks) {
        report.push(format!(
            "Measured attachment sites (own-mesh stage 4b) are placed by the landmarks of `{}`, \
             column `{}`: {}",
            sites.landmarks, found.column, sites.note
        ));
    }
    if let Some((fitted, carried_radius)) = atlas.head_refit() {
        report.push(format!(
            "Humeral head (own-mesh stage 8): its radius re-fitted on the humerus built on by the \
             head frame's rule (own-mesh stage 1's fit, R54a section 3.1), {:.2} mm, in place of \
             the atlas's carried by the map's local scale ({:.2} mm). The fitted sphere's centre \
             lies {:.2} mm from the carried joint centre, which is kept: moving it moves the \
             humerus's long axis, on which the elbow's seat and its fits were made.",
            head_radius * 1e3,
            carried_radius * 1e3,
            (atlas.landmark("humeral_head_centre")? - fitted).norm() * 1e3
        ));
    }
    for (name, (point, direction)) in &levels {
        let (centre, joint) = if *name == "humeral_neck" {
            (frames.shoulder, "shoulder")
        } else {
            (frames.wrist, "wrist")
        };
        report.push(format!(
            "Level `{name}`: {:.1} mm beyond the {joint} centre along the limb.",
            (point - centre).dot(direction) * 1e3
        ));
    }
    let mut mappings: BTreeMap<String, Mapping> = BTreeMap::new();
    for (name, model) in &spec.borrowed {
        let mapping = Mapping::new(atlas, frames, model)?;
        report.extend(mapping.notes.iter().cloned());
        mappings.insert(name.clone(), mapping);
    }

    // Own-mesh stage 7: the frames the shoulder's staged sites need.
    let head = if spec.shoulder_stage("head") {
        let (frame, _) = crate::sites::HeadFrame::of_model(atlas, spec)?;
        report.push(frame.describe());
        Some(frame)
    } else {
        None
    };
    let scapula = if spec.shoulder_stage("origins") || spec.shoulder_stage("arm_origins") {
        let bone = bones
            .get("scapula")
            .ok_or_else(|| BuildError::Spec("no bone `scapula` for the ISB frame".into()))?;
        let frame = crate::sites::ScapulaFrame::new(bone, &frames.shoulder)?;
        report.push(format!(
            "Scapular sites (own-mesh stage 7) are placed in the ISB scapula frame of the atlas \
             scapula from AA {}, |AA - TS| {:.1} mm (R18c's landmark rules).",
            crate::girdle::point_mm(&frame.aa),
            frame.width * 1e3
        ));
        Some(frame)
    } else {
        None
    };
    if let Some(shoulder) = &spec.shoulder_sites {
        for stage in &shoulder.on {
            if !crate::sites::STAGES.contains(&stage.as_str()) {
                return Err(BuildError::Spec(format!(
                    "[shoulder_sites]: no stage `{stage}` (stages: {})",
                    crate::sites::STAGES.join(", ")
                )));
            }
        }
        report.push(format!(
            "Shoulder sites (own-mesh stage 7, `[shoulder_sites]`): stages on: {}. The head frame's articular \
             margin {}° ({}). {}",
            if shoulder.on.is_empty() {
                "none (the committed attachments)".to_string()
            } else {
                shoulder.on.join(", ")
            },
            shoulder.margin_deg,
            shoulder.margin_source,
            shoulder.note
        ));
    }
    let site_frames = landmarks
        .as_ref()
        .map(|landmarks| crate::sites::SiteFrames {
            landmarks,
            head: head.as_ref(),
            scapula: scapula.as_ref(),
        });
    // Own-mesh stage 7: the parts of one measured muscle that share a site
    // (`group`) are measured ahead, so that one shift moves them all: the
    // site's place less the mean of their atlas attachments.
    let mut premeasured: BTreeMap<String, (Measured, Vec<String>)> = BTreeMap::new();
    let mut shifts: BTreeMap<(String, End), Vector3<f64>> = BTreeMap::new();
    {
        let mut groups: BTreeMap<(String, End), Vec<(&MuscleSpec, &crate::spec::SiteSpec)>> =
            BTreeMap::new();
        for muscle in &spec.muscles {
            for (end, attach) in [
                (End::Origin, &muscle.origin),
                (End::Insertion, &muscle.insertion),
            ] {
                if let Some(site) = attach.active_site(spec) {
                    if let Some(group) = &site.group {
                        groups
                            .entry((group.clone(), end))
                            .or_default()
                            .push((muscle, site));
                    }
                }
            }
        }
        let empty = BTreeMap::new();
        for ((group, end), members) in &groups {
            let frames_of = site_frames
                .as_ref()
                .ok_or_else(|| BuildError::Spec(format!("group `{group}` needs `[sites]`")))?;
            let (first_muscle, first) = members[0];
            let (target, _) = crate::sites::target(first, frames_of)
                .and_then(|t| t.ok_or_else(|| BuildError::Spec("no target".into())))
                .map_err(|error| spec_error(first_muscle, error))?;
            let mut sum = Vector3::zeros();
            for (muscle, site) in members {
                if crate::sites::target(site, frames_of)?.map(|(t, _)| t) != Some(target) {
                    return Err(spec_error(
                        muscle,
                        format!("its site differs from the rest of the group `{group}`"),
                    ));
                }
                if !premeasured.contains_key(&muscle.name) {
                    let surface = match &muscle.mesh {
                        Some(file) => Some(Surface::new(atlas.mesh(file)?)),
                        None => None,
                    };
                    let ahead = carried_ends(
                        muscle,
                        surface.as_ref(),
                        &bones,
                        reach,
                        &empty,
                        frames,
                        &mappings,
                    )?;
                    premeasured.insert(muscle.name.clone(), ahead);
                }
                let (ahead, _) = &premeasured[&muscle.name];
                sum += match end {
                    End::Origin => ahead.origin,
                    End::Insertion => ahead.insertion,
                };
            }
            let mean = sum / members.len() as f64;
            report.push(format!(
                "Group `{group}` ({}): the parts' atlas attachments' mean moved {:.1} mm onto the \
                 measured site (own-mesh stage 7).",
                members
                    .iter()
                    .map(|(m, _)| m.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                (target - mean).norm() * 1e3
            ));
            shifts.insert((group.clone(), *end), target - mean);
        }
    }

    // Own-mesh stage 10: the thorax frame the fans' origins are laid in.
    let notch = if spec.muscles.iter().any(|m| active_fan(m, spec).is_some()) {
        let girdle = spec.girdle.as_ref().ok_or_else(|| {
            BuildError::Spec("a fan needs `[girdle]` for its thorax frame".into())
        })?;
        let (ij, ac) = crate::girdle::notch_and_acromioclavicular(atlas, girdle, frames.shoulder)?;
        report.push(format!(
            "Fans (own-mesh stage 10, `trunk_origins`): origins laid from the jugular notch {} by \
             the thorax's breadth |IJ - AC| {:.1} mm (to the acromioclavicular centre {}), in a \
             fan's frame (thorax: the world's right, up and back; clavicle: along IJ to AC, up \
             made square to it, back), and put on the bone's nearest point.",
            crate::girdle::point_mm(&ij),
            (ac - ij).norm() * 1e3,
            crate::girdle::point_mm(&ac)
        ));
        Some((ij, ac))
    } else {
        None
    };

    let mut measured: BTreeMap<String, Measured> = BTreeMap::new();
    let mut muscles = Vec::new();
    let mut strengths = Vec::new();
    for muscle in &spec.muscles {
        let surface = match &muscle.mesh {
            Some(file) => Some((file.clone(), Surface::new(atlas.mesh(file)?))),
            None => None,
        };
        // Own-mesh stage 7: a muscle measured ahead for its group's shift.
        let (mut found, mut notes) = match premeasured.remove(&muscle.name) {
            Some(ahead) => ahead,
            None => carried_ends(
                muscle,
                surface.as_ref().map(|(_, s)| s),
                &bones,
                reach,
                &measured,
                frames,
                &mappings,
            )?,
        };

        // Own-mesh stage 4b: measured sites in place of the contact
        // centres (the centreline still runs from the whole contact area).
        for (end, attach) in [
            (End::Origin, &muscle.origin),
            (End::Insertion, &muscle.insertion),
        ] {
            let Some(site) = attach.active_site(spec) else {
                continue;
            };
            // A staged site may replace a measured footprint (the parts'
            // bands are then cut, but the site is the attachment).
            let staged = attach.site.as_ref().is_none_or(|s| !std::ptr::eq(s, site));
            if attach.same_as.is_some()
                || attach.from_axis.is_some()
                || (attach.footprint.is_some() && !staged)
            {
                return Err(spec_error(
                    muscle,
                    "a measured site replaces `same_as`, `from_axis` and `footprint`",
                ));
            }
            let site_frames = site_frames
                .as_ref()
                .ok_or_else(|| spec_error(muscle, "a measured site needs `[sites]`"))?;
            let bone = bones
                .get(&attach.bone)
                .ok_or_else(|| spec_error(muscle, format!("unknown bone `{}`", attach.bone)))?;
            let (name, carried) = match end {
                End::Origin => ("origin", found.origin),
                End::Insertion => ("insertion", found.insertion),
            };
            let shift = site
                .group
                .as_ref()
                .and_then(|group| shifts.get(&(group.clone(), end)));
            let placed = crate::sites::place(site, site_frames, bone, &carried, shift)
                .map_err(|error| spec_error(muscle, error))?;
            notes.push(format!(
                "{name} at the measured site ({}, {}; {}): {}; {:.1} mm from the atlas contact \
                 area's centre. {}",
                site.kind,
                site.source,
                site.subjects,
                placed.note,
                (placed.at - carried).norm() * 1e3,
                site.note
            ));
            found.patches.insert(end, vec![(placed.at, 1.0)]);
            match end {
                End::Origin => found.origin = placed.at,
                End::Insertion => {
                    found.insertion = placed.at;
                    if let Some(last) = found.centreline.last_mut() {
                        *last = placed.at;
                    }
                }
            }
        }

        // Own-mesh stage 10: a fan's origins; the middle line is the path's
        // own, the others are added as its parts (`fan_parts`).
        let fan = match active_fan(muscle, spec) {
            Some(fan) => {
                if muscle.origin.active_site(spec).is_some() {
                    return Err(spec_error(muscle, "a fan replaces a measured origin site"));
                }
                if body_of(muscle, &fan.bone)? != body_of(muscle, &muscle.origin.bone)? {
                    return Err(spec_error(
                        muscle,
                        "a fan's bone must be on the origin's body",
                    ));
                }
                let (ij, ac) =
                    notch.ok_or_else(|| spec_error(muscle, "no thorax frame for its fan"))?;
                let bone = bones
                    .get(&fan.bone)
                    .ok_or_else(|| spec_error(muscle, format!("unknown bone `{}`", fan.bone)))?;
                let placed = fan_origins(fan, &ij, &ac, bone)
                    .map_err(|message| spec_error(muscle, message))?;
                let main = fan.lines.len() / 2;
                notes.push(format!(
                    "origin a fan of {} lines sharing its force equally ({}, {}; {}): {}; the \
                     path's own is line {} ({:.1} mm from the atlas contact area's centre), the \
                     others its parts. {}",
                    fan.lines.len(),
                    fan.kind,
                    fan.source,
                    fan.subjects,
                    placed
                        .iter()
                        .zip(&fan.lines)
                        .enumerate()
                        .map(|(k, ((at, moved), line))| format!(
                            "line {} at ({:.3}, {:.3}, {:.3}) of |IJ - AC| in the {:?} frame, \
                             {} ({:.1} mm to the {})",
                            k + 1,
                            line[0],
                            line[1],
                            line[2],
                            fan.frame,
                            crate::girdle::point_mm(at),
                            moved * 1e3,
                            fan.bone
                        ))
                        .collect::<Vec<_>>()
                        .join("; "),
                    main + 1,
                    (placed[main].0 - found.origin).norm() * 1e3,
                    fan.note
                ));
                found.origin = placed[main].0;
                found
                    .patches
                    .insert(End::Origin, vec![(placed[main].0, 1.0)]);
                Some((fan, placed, main))
            }
            None => None,
        };

        // Shafts come first: they put the attachment on the bone's surface.
        for wrap in muscle.wraps.iter().filter(|w| w.surface == WrapKind::Shaft) {
            let (Some(bone_name), Some(about)) = (&wrap.bone, wrap.about) else {
                return Err(spec_error(muscle, "a shaft needs `bone` and `about`"));
            };
            let attach = match about {
                End::Origin => &muscle.origin,
                End::Insertion => &muscle.insertion,
            };
            let cylinder = match &attach.same_as {
                Some(name) => measured
                    .get(name)
                    .and_then(|other| other.shafts.get(&about))
                    .cloned()
                    .ok_or_else(|| {
                        spec_error(muscle, format!("`{name}` has no shaft to borrow"))
                    })?,
                None => {
                    let at = match about {
                        End::Origin => found.origin,
                        End::Insertion => found.insertion,
                    };
                    let area = found.patches.get(&about).cloned().unwrap_or_default();
                    let bone = bones
                        .get(bone_name)
                        .ok_or_else(|| spec_error(muscle, format!("unknown bone `{bone_name}`")))?;
                    let (cylinder, moved, bone_radius) =
                        shaft(bone, &body_of(muscle, bone_name)?, &at, &area, frames).ok_or_else(
                            || spec_error(muscle, format!("the {bone_name} has no shaft there")),
                        )?;
                    notes.push(format!(
                        "shaft of the {bone_name} under the {}: the bone's surface is {:.1} mm \
                         from its middle on average, the attachment area {:.1} mm, its centre \
                         {:.1} mm; the attachment is put {:.1} mm out and the cylinder has radius \
                         {:.1} mm",
                        match about {
                            End::Origin => "origin",
                            End::Insertion => "insertion",
                        },
                        bone_radius * 1e3,
                        cylinder.radius / CLEARANCE * 1e3,
                        across(&(at - cylinder.point), &cylinder.axis).norm() * 1e3,
                        (moved - at).norm() * 1e3,
                        cylinder.radius * 1e3
                    ));
                    match about {
                        End::Origin => found.origin = moved,
                        End::Insertion => {
                            found.insertion = moved;
                            if let Some(last) = found.centreline.last_mut() {
                                *last = moved;
                            }
                        }
                    }
                    cylinder
                }
            };
            found.shafts.insert(about, cylinder);
        }

        // Path points: origin, held points, insertion.
        let mut points = vec![PointDefinition {
            body: body_of(muscle, &muscle.origin.bone)?,
            at: list(&found.origin),
        }];
        if let Some(name) = &muscle.via_same_as {
            let other = measured
                .get(name)
                .ok_or_else(|| spec_error(muscle, format!("`{name}` must be listed before it")))?;
            found.holds = other.holds.clone();
            notes.push(format!("held where `{name}` is held"));
        }
        for via in &muscle.via {
            let at = match (via.from_proximal_end_mm, &via.level, &via.bicipital_groove) {
                (Some(along), None, None) => {
                    notes.push(format!(
                        "held on the {} {along:.0} mm along the centreline ({})",
                        via.bone, via.note
                    ));
                    at_length(&found.centreline, along * 1e-3)
                        .ok_or_else(|| spec_error(muscle, "its centreline is empty"))?
                }
                (None, Some(level), None) => {
                    let (point, direction) = levels
                        .get(level.as_str())
                        .ok_or_else(|| spec_error(muscle, format!("unknown level `{level}`")))?;
                    notes.push(format!(
                        "held on the {} at the level `{level}` ({})",
                        via.bone, via.note
                    ));
                    at_level(&found.centreline, point, direction).ok_or_else(|| {
                        spec_error(
                            muscle,
                            format!("its centreline does not cross the level `{level}`"),
                        )
                    })?
                }
                (None, None, Some(groove)) => {
                    let humerus = bones
                        .get(&via.bone)
                        .ok_or_else(|| spec_error(muscle, "no humerus to find its groove on"))?;
                    let found = crate::bicipital_groove::entrance(
                        groove,
                        &|from, direction| {
                            humerus
                                .outermost_on_ray(from, direction)
                                .map(|(_, reach)| reach)
                        },
                        &found.centreline,
                        (
                            &frames.shoulder,
                            head_radius,
                            &(frames.elbow - frames.shoulder).normalize(),
                        ),
                    )
                    .map_err(|message| spec_error(muscle, message))?;
                    notes.push(format!("{} ({})", found.note, via.note));
                    found.at
                }
                _ => {
                    return Err(spec_error(
                        muscle,
                        "a held point needs one of `from_proximal_end_mm`, `level` or \
                         `bicipital_groove`",
                    ))
                }
            };
            // Carpus round 3: the tendon where research places it in front
            // of or behind the wrist's flexion axis.
            let at = match &via.palmar_of_wrist_axis {
                None => at,
                Some(offset) => {
                    let forearm = (frames.wrist - frames.elbow).normalize();
                    let mut palmar = forearm.cross(&frames.wrist_flexion_axis).normalize();
                    // Forward in the atlas pose (palm forward) is +x.
                    if palmar.x < 0.0 {
                        palmar = -palmar;
                    }
                    let drawn = (at - frames.wrist).dot(&palmar);
                    notes.push(format!(
                        "the held point moved from {:.1} to {:.1} mm in front of the wrist's \
                         flexion axis ({}: {})",
                        drawn * 1e3,
                        offset.mm,
                        offset.source,
                        offset.note
                    ));
                    at + palmar * (offset.mm * 1e-3 - drawn)
                }
            };
            let at = match &via.ulnar_groove {
                None => at,
                Some(groove) => {
                    let ulna = bones
                        .get(&via.bone)
                        .ok_or_else(|| spec_error(muscle, "no ulna to find its groove on"))?;
                    let (moved, note) = in_ulnar_groove(
                        &at,
                        groove,
                        ulna,
                        (&frames.ulnar_head, &frames.forearm_axis),
                        (&ulnar_styloid_tip, &radial_styloid_tip),
                    )
                    .map_err(|message| spec_error(muscle, message))?;
                    notes.push(note);
                    moved
                }
            };
            found.holds.push(PointDefinition {
                body: body_of(muscle, &via.bone)?,
                at: list(&at),
            });
        }
        points.extend(found.holds.iter().cloned());
        points.push(PointDefinition {
            body: body_of(muscle, &muscle.insertion.bone)?,
            at: list(&found.insertion),
        });
        // A sesamoid with its own body (carpus round 2): the insertion lies
        // on it, and the path runs on from its distal pole along its
        // ligaments to the hand.
        let pisiform = skeleton
            .carpus
            .as_ref()
            .and_then(|carpus| carpus.pisiform.as_ref());
        if let (Some(sesamoid), Some(pisiform)) = (&muscle.sesamoid, pisiform) {
            let hand = points
                .last()
                .map(|point| point.body.clone())
                .unwrap_or_default();
            if let Some(last) = points.last_mut() {
                last.body = PISIFORM.into();
            }
            points.push(PointDefinition {
                body: PISIFORM.into(),
                at: pisiform.distal_pole,
            });
            points.push(PointDefinition {
                body: hand,
                at: pisiform.ligament_end,
            });
            notes.push(format!(
                "inserts on the pisiform as its own body, then runs on from its distal pole along the \
                 pisohamate and pisometacarpal ligaments to the hand ({sesamoid})"
            ));
        }

        // Wrapping surfaces.
        let ranks = points
            .iter()
            .map(|point| rig.rank(&point.body))
            .collect::<Result<Vec<_>, _>>()?;
        // The span that crosses the joint whose distal body has rank `joint`.
        let span = |joint: usize, what: &str| {
            ranks
                .windows(2)
                .position(|pair| pair[0] < joint && pair[1] >= joint)
                .ok_or_else(|| spec_error(muscle, format!("its path does not cross the {what}")))
        };
        let coordinate = |name: &str| {
            rig.arm
                .coordinate(name)
                .ok_or_else(|| BuildError::Spec(format!("no coordinate `{name}`")))
        };
        let mut wraps: Vec<WrapDefinition> = Vec::new();
        for wrap in &muscle.wraps {
            let definition = match wrap.surface {
                WrapKind::ElbowFront | WrapKind::ElbowBack => {
                    let after_point = span(rig.rank("ulna")?, "elbow")?;
                    let from_axis = |point: &Vector3<f64>| {
                        across(&(point - frames.elbow), &frames.elbow_axis).norm()
                    };
                    let nominal = match (&wrap.radius_from, &wrap.radius_of) {
                        (Some(name), _) => measured
                            .get(name)
                            .and_then(|other| other.elbow_radius)
                            .ok_or_else(|| {
                                spec_error(
                                    muscle,
                                    format!("`{name}` has no elbow radius to borrow"),
                                )
                            })?,
                        (None, Some(name)) => atlas.fitted_radius(name)?,
                        (None, None) => {
                            // Muscle refit round: the lever is taken where the
                            // muscle crosses the joint line (the plane through
                            // the axis across the humerus), not at its closest
                            // approach anywhere; with a measured layer, from
                            // the bone's surface there plus the gap and half
                            // the measured thickness.
                            let along = (frames.shoulder - frames.elbow).normalize();
                            let crossing = joint_line_crossing(
                                &finely(&found.centreline),
                                &frames.elbow,
                                &along,
                            );
                            match (&wrap.layer, crossing) {
                                (Some(layer), Some(at)) => {
                                    let humerus = bones.get("humerus").ok_or_else(|| {
                                        spec_error(muscle, "no humerus to measure a layer on")
                                    })?;
                                    let front = bone_reach(
                                        humerus,
                                        &frames.elbow,
                                        &frames.elbow_axis,
                                        &along,
                                        &at,
                                    )
                                    .ok_or_else(|| {
                                        spec_error(
                                            muscle,
                                            "no humerus surface where it crosses the joint line",
                                        )
                                    })?;
                                    let measured =
                                        front + 1e-3 * (layer.gap_mm + 0.5 * layer.thickness_mm);
                                    notes.push(format!(
                                        "elbow lever from its measured layer where it crosses the joint line: \
                                         the humerus's surface {:.1} mm from the axis, then {:.1} mm to the \
                                         muscle and half its {:.1} mm thickness ({}): {:.1} mm (the atlas \
                                         centreline crosses there {:.1} mm from the axis). {}",
                                        front * 1e3,
                                        layer.gap_mm,
                                        layer.thickness_mm,
                                        layer.source,
                                        measured * 1e3,
                                        from_axis(&at) * 1e3,
                                        layer.note
                                    ));
                                    match (layer.interim_radius_mm, layer.interim_sd_mm) {
                                        (Some(interim), Some(sd)) => {
                                            let interim = interim * 1e-3;
                                            if (measured - interim).abs() > sd * 1e-3 {
                                                return Err(spec_error(
                                                    muscle,
                                                    format!(
                                                        "its layer gives {:.1} mm, more than {sd} mm from \
                                                         the interim {:.1} mm",
                                                        measured * 1e3,
                                                        interim * 1e3
                                                    ),
                                                ));
                                            }
                                            notes.push(format!(
                                                "interim elbow lever {:.1} mm ({}), used until the layer rests \
                                                 on more arms; the layer's {:.1} mm is {:+.2} of its {sd} mm \
                                                 spread from it",
                                                interim * 1e3,
                                                layer.interim_source.as_deref().unwrap_or("unstated"),
                                                measured * 1e3,
                                                (measured - interim) * 1e3 / sd
                                            ));
                                            interim
                                        }
                                        _ => measured,
                                    }
                                }
                                (None, Some(at)) => {
                                    // Own-mesh stage 4b: the humerus's surface
                                    // there, so the atlas's layer over its own
                                    // bone is reported, and on other bones the
                                    // surface is that layer over theirs.
                                    let from_surface = CLEARANCE * from_axis(&at);
                                    let reach = bones.get("humerus").and_then(|humerus| {
                                        bone_reach(
                                            humerus,
                                            &frames.elbow,
                                            &frames.elbow_axis,
                                            &along,
                                            &at,
                                        )
                                    });
                                    match (reach, wrap.atlas_layer_mm, atlas.mean_bones()) {
                                        (Some(reach), Some(layer), Some(_)) => {
                                            let radius = reach + layer * 1e-3;
                                            notes.push(format!(
                                                "elbow surface from the bone (own-mesh stage 4b): \
                                                 the humerus's surface {:.1} mm from the axis where \
                                                 the muscle crosses the joint line, plus the atlas's \
                                                 {layer:.1} mm layer over its own bone: {:.1} mm (the \
                                                 atlas surface carried by the map gives {:.1} mm)",
                                                reach * 1e3,
                                                radius * 1e3,
                                                from_surface * 1e3
                                            ));
                                            radius
                                        }
                                        (Some(reach), _, _) => {
                                            notes.push(format!(
                                                "the humerus's surface {:.1} mm from the axis where \
                                                 the muscle crosses the joint line; the surface's \
                                                 layer over it {:.1} mm",
                                                reach * 1e3,
                                                (from_surface - reach) * 1e3
                                            ));
                                            from_surface
                                        }
                                        (None, _, _) => from_surface,
                                    }
                                }
                                (layer, None) => {
                                    let nearest = found
                                        .centreline
                                        .iter()
                                        .min_by(|a, b| from_axis(a).total_cmp(&from_axis(b)))
                                        .copied();
                                    let from_surface = CLEARANCE
                                        * nearest.map_or(f64::INFINITY, |p| from_axis(&p));
                                    // Own-mesh stage 4b: where the carried
                                    // centreline does not cross the joint line,
                                    // the bone's surface is taken towards its
                                    // nearest point.
                                    let reach = match (layer, nearest, bones.get("humerus")) {
                                        (None, Some(at), Some(humerus)) => bone_reach(
                                            humerus,
                                            &frames.elbow,
                                            &frames.elbow_axis,
                                            &along,
                                            &at,
                                        ),
                                        _ => None,
                                    };
                                    match (reach, wrap.atlas_layer_mm, atlas.mean_bones()) {
                                        (Some(reach), Some(layer), Some(_)) => {
                                            let radius = reach + layer * 1e-3;
                                            notes.push(format!(
                                                "elbow surface from the bone (own-mesh stage 4b): \
                                                 the humerus's surface {:.1} mm from the axis towards \
                                                 the muscle's nearest approach (its carried centreline \
                                                 does not cross the joint line), plus the atlas's \
                                                 {layer:.1} mm layer over its own bone: {:.1} mm (the \
                                                 atlas surface carried by the map gives {:.1} mm)",
                                                reach * 1e3,
                                                radius * 1e3,
                                                from_surface * 1e3
                                            ));
                                            radius
                                        }
                                        _ => from_surface,
                                    }
                                }
                            }
                        }
                    };
                    let ends = (&points[after_point], &points[after_point + 1]);
                    let mut radius = nominal;
                    for end in [ends.0, ends.1] {
                        radius = radius.min(
                            CLEARANCE
                                * rig.least_distance(
                                    "humerus",
                                    &frames.elbow,
                                    Some(&frames.elbow_axis),
                                    None,
                                    end,
                                )?,
                        );
                    }
                    found.elbow_radius = Some(radius);
                    // The axis points to the subject's right, so a path
                    // running down the arm in front of it turns negatively
                    // about it.
                    let (way, passed) = match wrap.surface {
                        WrapKind::ElbowFront => (-1.0, side(Side::Anterior)),
                        _ => (1.0, side(Side::Posterior)),
                    };
                    let winding = Winding::measure(
                        &rig,
                        &Wound {
                            body: "humerus",
                            point: &frames.elbow,
                            axis: &frames.elbow_axis,
                            ends,
                            passed: &passed,
                        },
                        Some(way),
                        &[coordinate("elbow_flexion")?],
                    )?
                    .ok_or_else(|| spec_error(muscle, "its turn about the elbow is undefined"))?;
                    notes.push(format!(
                        "elbow wrapping radius {:.1} mm ({})",
                        radius * 1e3,
                        winding.describe("elbow flexion")
                    ));
                    WrapDefinition {
                        after_point,
                        body: "humerus".into(),
                        surface: WrapSurface::Cylinder {
                            point: list(&frames.elbow),
                            axis: list(&frames.elbow_axis),
                            radius: round(radius),
                            sense: winding.sense(),
                            least_turn: round(winding.least_turn),
                            ends: None,
                            held: false,
                            rims: false,
                            friction: 0.0,
                            cam: None,
                        },
                    }
                }
                WrapKind::Olecranon => {
                    let after_point = span(rig.rank("ulna")?, "elbow")?;
                    let sizes = wrap.olecranon.as_ref().ok_or_else(|| {
                        spec_error(muscle, "an olecranon surface needs its measured sizes")
                    })?;
                    let ulna = bones
                        .get("ulna")
                        .ok_or_else(|| spec_error(muscle, "no ulna to read the olecranon from"))?;
                    let tip = landmarks
                        .as_ref()
                        .ok_or_else(|| spec_error(muscle, "the olecranon's tip needs `[sites]`"))?
                        .get("olecranon_tip")
                        .map_err(|error| spec_error(muscle, error))?;
                    let insertion = points
                        .get(after_point + 1)
                        .filter(|point| point.body == "ulna")
                        .map(|point| Vector3::from(point.at))
                        .ok_or_else(|| {
                            spec_error(
                                muscle,
                                "the olecranon's surface needs a point on the ulna after it",
                            )
                        })?;
                    let samples: Vec<Vector3<f64>> =
                        ulna.samples().into_iter().map(|(at, _)| at).collect();
                    let flexion = coordinate("elbow_flexion")?;
                    let along = (frames.shoulder - frames.elbow).normalize();
                    let behind = frames.elbow + frames.elbow_axis.cross(&along).normalize() * 0.02;
                    let trochlea = bones
                        .get("humerus")
                        .and_then(|humerus| {
                            bone_reach(humerus, &frames.elbow, &frames.elbow_axis, &along, &behind)
                        })
                        .ok_or_else(|| spec_error(muscle, "no humerus behind the elbow's axis"))?;
                    let fitted = crate::olecranon::fit(&crate::olecranon::Inputs {
                        samples: &samples,
                        elbow: frames.elbow,
                        axis: frames.elbow_axis,
                        along,
                        tip,
                        insertion,
                        flexion_in_atlas: rig.arm.reference_pose()[flexion],
                        range: (
                            rig.arm.coordinates[flexion].range[0],
                            rig.arm.coordinates[flexion].range[1],
                        ),
                        tendon_width: sizes.tendon_width_mm * 1e-3,
                        tendon_thickness: sizes.tendon_thickness_mm * 1e-3,
                        trochlea: trochlea + sizes.trochlea_cartilage_mm * 1e-3,
                    })
                    .map_err(|error| {
                        spec_error(muscle, format!("its olecranon surface: {error}"))
                    })?;
                    let ends = (&points[after_point], &points[after_point + 1]);
                    let winding = Winding::measure(
                        &rig,
                        &Wound {
                            body: "ulna",
                            point: &fitted.centre,
                            axis: &frames.elbow_axis,
                            ends,
                            passed: &side(Side::Posterior),
                        },
                        Some(1.0),
                        &[flexion],
                    )?
                    .ok_or_else(|| {
                        spec_error(muscle, "its turn about the olecranon is undefined")
                    })?;
                    let reach = fitted
                        .reach
                        .iter()
                        .map(|(deg, mm)| format!("{:.1} mm at {deg:.0}°", mm * 1e3))
                        .collect::<Vec<_>>()
                        .join(", ");
                    notes.push(format!(
                        "olecranon surface (elbow round E4), fixed to the ulna and read off its surface \
                         (olecranon.rs): the convex outline of the ulna within {:.2} mm of the insertion's \
                         level along the axis, from the olecranon's tip ({:.1} mm from the outline) over \
                         {} of its vertices to the insertion, or the back of the trochlea where that \
                         lies further ({:.1} mm from the axis on the bone, {:.2} mm of cartilage); that \
                         reach square to the humerus plus half the tendon's {:.1} mm, {reach}; the circle through the insertion that matches it \
                         best, {:.1} mm about an axis {:.1} mm from the flexion axis (at most {:.1} mm off \
                         the reach, at {:.0}°); ({}; {}); {}",
                        0.5 * sizes.tendon_width_mm,
                        fitted.tip_on_outline * 1e3,
                        fitted.vertices,
                        trochlea * 1e3,
                        sizes.trochlea_cartilage_mm,
                        sizes.tendon_thickness_mm,
                        fitted.radius * 1e3,
                        fitted.from_axis * 1e3,
                        fitted.misfit * 1e3,
                        fitted.misfit_at_deg,
                        sizes.source,
                        sizes.note,
                        winding.describe("elbow flexion")
                    ));
                    WrapDefinition {
                        after_point,
                        body: "ulna".into(),
                        surface: WrapSurface::Cylinder {
                            point: list(&fitted.centre),
                            axis: list(&frames.elbow_axis),
                            radius: round(fitted.radius),
                            sense: winding.sense(),
                            least_turn: round(winding.least_turn),
                            ends: None,
                            held: false,
                            rims: false,
                            friction: 0.0,
                            cam: None,
                        },
                    }
                }
                WrapKind::Shoulder => {
                    let after_point = span(rig.rank("humerus")?, "shoulder")?;
                    // The head of the humerus, or as far out as the
                    // centreline passes its centre if that is further.
                    let nearest = finely(&found.centreline)
                        .iter()
                        .map(|point| (point - frames.shoulder).norm())
                        .fold(f64::INFINITY, f64::min);
                    let mut radius = head_radius.max(CLEARANCE * nearest);
                    for end in [&points[after_point], &points[after_point + 1]] {
                        radius = radius.min(
                            CLEARANCE
                                * rig.least_distance(
                                    "humerus",
                                    &frames.shoulder,
                                    None,
                                    None,
                                    end,
                                )?,
                        );
                    }
                    notes.push(format!(
                        "shoulder wrapping radius {:.1} mm (the head of the humerus {:.1} mm; the centreline passes its centre at {:.1} mm)",
                        radius * 1e3,
                        head_radius * 1e3,
                        nearest * 1e3
                    ));
                    WrapDefinition {
                        after_point,
                        body: "humerus".into(),
                        surface: WrapSurface::Sphere {
                            centre: list(&frames.shoulder),
                            radius: round(radius),
                        },
                    }
                }
                WrapKind::HeadAndNeck => {
                    let after_point = span(rig.rank("humerus")?, "shoulder")?;
                    let humerus = bones
                        .get("humerus")
                        .ok_or_else(|| spec_error(muscle, "no humerus for its neck"))?;
                    let ends = [&points[after_point], &points[after_point + 1]];
                    let (surface, note) =
                        head_and_neck(&rig, humerus, frames, head_radius, &found.centreline, ends)?;
                    notes.push(note);
                    WrapDefinition {
                        after_point,
                        body: "humerus".into(),
                        surface,
                    }
                }
                WrapKind::Wrist | WrapKind::WristSide => {
                    let after_point = span(rig.rank("hand")?, "wrist")?;
                    // The cylinder lies along one of the wrist's two axes
                    // (as they are in the atlas pose) and reaches as far
                    // towards the tendon as the centreline comes to that
                    // axis.
                    let (axis, about) = match wrap.surface {
                        WrapKind::Wrist => (frames.wrist_flexion_axis, "flexion"),
                        _ => (frames.wrist_deviation_axis, "deviation"),
                    };
                    let hand = (frames.knuckle - frames.wrist).normalize();
                    let offset = finely(&found.centreline)
                        .iter()
                        .map(|point| across(&(point - frames.wrist), &axis))
                        .min_by(|a, b| a.norm().total_cmp(&b.norm()))
                        .ok_or_else(|| spec_error(muscle, "its centreline is empty"))?;
                    let ends = (&points[after_point], &points[after_point + 1]);
                    // In series (carpus round 2) the cylinder rides on the
                    // proximal row (`biomech_arm::carpus::carry_wraps`): it
                    // must clear the path's points as both joints turn.
                    // A cylinder with measured levers gets a cam (hand
                    // H2r, `finger_anchor.rs`) and stays on the radius, so
                    // it must clear them as the radius carries it (own-mesh
                    // stage 4b: sized for the row, the mean bones' FDS
                    // cylinder took in the retinaculum's point at full
                    // ulnar deviation).
                    let carrier = match &skeleton.carpus {
                        Some(carpus) if carpus.series && wrap.levers.is_none() => PROXIMAL_ROW,
                        _ => "radius",
                    };
                    let mut radius = CLEARANCE * offset.norm();
                    for end in [ends.0, ends.1] {
                        radius = radius.min(
                            CLEARANCE
                                * rig.least_distance(
                                    carrier,
                                    &frames.wrist,
                                    Some(&axis),
                                    None,
                                    end,
                                )?,
                        );
                    }
                    // From the forearm, over the side of the axis the
                    // tendon lies on, to the hand. The wrist's two turns
                    // move the far point about the axis; so does the
                    // forearm's when the near point is not on the radius.
                    let way = axis.dot(&offset.cross(&hand)).signum();
                    let mut joints =
                        vec![coordinate("wrist_flexion")?, coordinate("wrist_deviation")?];
                    if rig.rank(&ends.0.body)? < rig.rank("radius")? {
                        joints.push(coordinate("forearm_pronation")?);
                    }
                    let winding = Winding::measure(
                        &rig,
                        &Wound {
                            body: carrier,
                            point: &frames.wrist,
                            axis: &axis,
                            ends,
                            passed: &offset,
                        },
                        Some(way),
                        &joints,
                    )?
                    .ok_or_else(|| spec_error(muscle, "its turn about the wrist is undefined"))?;
                    let offset_side = [
                        (side(Side::Anterior), "front"),
                        (side(Side::Posterior), "back"),
                        (side(Side::Lateral), "radial side"),
                        (side(Side::Medial), "ulnar side"),
                    ]
                    .into_iter()
                    .max_by(|a, b| a.0.dot(&offset).total_cmp(&b.0.dot(&offset)))
                    .map_or("side", |(_, name)| name);
                    notes.push(format!(
                        "wrist wrapping radius {:.1} mm on the {offset_side} of the {about} axis ({})",
                        radius * 1e3,
                        winding.describe(if joints.len() > 2 {
                            "wrist flexion, wrist deviation and forearm rotation"
                        } else {
                            "wrist flexion and deviation"
                        })
                    ));
                    if let Some(held) = &wrap.held_by {
                        notes.push(format!(
                            "held on the wrist cylinder on both sides by the {}: {}",
                            held.structure, held.note
                        ));
                    }
                    WrapDefinition {
                        after_point,
                        body: "radius".into(),
                        surface: WrapSurface::Cylinder {
                            point: list(&frames.wrist),
                            axis: list(&axis),
                            radius: round(radius),
                            sense: winding.sense(),
                            least_turn: round(winding.least_turn),
                            ends: None,
                            held: wrap.held_by.is_some(),
                            rims: false,
                            friction: if wrap.held_by.is_some() {
                                spec.sheath_friction.synovial
                            } else {
                                0.0
                            },
                            cam: None,
                        },
                    }
                }
                WrapKind::Shaft => {
                    let (Some(about), Some(passes)) = (wrap.about, wrap.passes) else {
                        return Err(spec_error(muscle, "a shaft needs `about` and `passes`"));
                    };
                    let cylinder = found
                        .shafts
                        .get(&about)
                        .cloned()
                        .ok_or_else(|| spec_error(muscle, "its shaft was not measured"))?;
                    let after_point = match about {
                        End::Origin => 0,
                        End::Insertion => points.len() - 2,
                    };
                    let ends = (&points[after_point], &points[after_point + 1]);
                    let winding = Winding::measure(
                        &rig,
                        &Wound {
                            body: &cylinder.body,
                            point: &cylinder.point,
                            axis: &cylinder.axis,
                            ends,
                            passed: &side(passes),
                        },
                        None,
                        &[coordinate(if cylinder.body == "humerus" {
                            "shoulder_rotation"
                        } else {
                            "forearm_pronation"
                        })?],
                    )?
                    .ok_or_else(|| {
                        spec_error(
                            muscle,
                            "the path comes to the shaft from the side it is said to pass, or \
                             from opposite it; name the side the path turns towards",
                        )
                    })?;
                    let other_end = match about {
                        End::Origin => ends.1,
                        End::Insertion => ends.0,
                    };
                    // The shaft of the humerus ends where the ball at its
                    // top begins: below the shoulder's sphere, which the
                    // same path may pass round.
                    let mut reach = cylinder.ends;
                    if cylinder.body == "humerus" {
                        let ball = wraps
                            .iter()
                            .filter_map(|wrap| match wrap.surface {
                                WrapSurface::Sphere { radius, .. }
                                | WrapSurface::HeadAndNeck { radius, .. } => Some(radius),
                                WrapSurface::Cylinder { .. }
                                | WrapSurface::EllipticCylinder { .. } => None,
                            })
                            .fold(head_radius, f64::max);
                        let top = (frames.shoulder - cylinder.point).dot(&cylinder.axis) - ball;
                        reach.1 = reach.1.min(top);
                    }
                    // Own-mesh stage 4b: likewise the shaft of the radius
                    // ends where it would enter the elbow's cylinder that
                    // the same path passes round (the radial head lies in
                    // the joint, inside the annular ligament). Overlapping,
                    // the two left no path where the turn onto the elbow
                    // fell inside the shaft's continuation (the mean bones'
                    // biceps, pronated, with its measured insertion).
                    if cylinder.body == "radius" {
                        let elbow = wraps.iter().find_map(|wrap| match &wrap.surface {
                            WrapSurface::Cylinder {
                                point,
                                axis,
                                radius,
                                ..
                            } if wrap.body == "humerus" => Some((
                                Vector3::from(*point),
                                Vector3::from(*axis).normalize(),
                                *radius,
                            )),
                            _ => None,
                        });
                        if let Some((at, about, elbow_radius)) = elbow {
                            let towards_elbow =
                                cylinder.axis.dot(&(frames.elbow - cylinder.point)).signum();
                            let clear = |height: f64| {
                                let on_axis = cylinder.point + cylinder.axis * height;
                                across(&(on_axis - at), &about).norm()
                                    >= elbow_radius + cylinder.radius
                            };
                            let mut end = if towards_elbow > 0.0 {
                                reach.1
                            } else {
                                -reach.0
                            };
                            while end > 0.0 && !clear(towards_elbow * end) {
                                end -= 0.0005;
                            }
                            let end = end.max(0.0);
                            if towards_elbow > 0.0 {
                                reach.1 = reach.1.min(end);
                            } else {
                                reach.0 = reach.0.max(-end);
                            }
                        }
                    }
                    let radius = cylinder.radius.min(
                        CLEARANCE
                            * rig.least_distance(
                                &cylinder.body,
                                &cylinder.point,
                                Some(&cylinder.axis),
                                Some(reach),
                                other_end,
                            )?,
                    );
                    notes.push(format!(
                        "winds round the shaft, radius {:.1} mm, from {:.1} to {:.1} mm along \
                         it ({})",
                        radius * 1e3,
                        reach.0 * 1e3,
                        reach.1 * 1e3,
                        winding.describe(if cylinder.body == "humerus" {
                            "shoulder rotation"
                        } else {
                            "forearm rotation"
                        })
                    ));
                    if let Some(rims) = spec.shaft_rims.as_ref().filter(|r| r.on) {
                        notes.push(format!(
                            "past either end of the shaft the path passes over the end's rim \
                             ([shaft_rims]): {}",
                            rims.note
                        ));
                    }
                    WrapDefinition {
                        after_point,
                        body: cylinder.body.clone(),
                        surface: WrapSurface::Cylinder {
                            point: list(&cylinder.point),
                            axis: list(&cylinder.axis),
                            radius: round(radius),
                            sense: winding.sense(),
                            least_turn: round(winding.least_turn),
                            ends: Some([round(reach.0), round(reach.1)]),
                            held: false,
                            rims: spec.shaft_rims.as_ref().is_some_and(|r| r.on),
                            friction: 0.0,
                            cam: None,
                        },
                    }
                }
            };
            wraps.push(definition);
        }
        // Surfaces are passed in the order of the spans they lie in, and
        // within a span in the order listed.
        wraps.sort_by_key(|wrap| wrap.after_point);

        // Peak force from the volume the surface encloses.
        let fibres = &muscle.fibres;
        // Tissue round 14: a muscle of the atlas scaled to its measured
        // size keeps its fibre length, so its cross-section and peak force
        // scale with its volume (PCSA = V / L0, holzbaur2007vol).
        // Shoulder round 3: a part of a broad muscle takes its share of the
        // surface's volume (`muscle_parts.rs`).
        // Shoulder round 6: a part of a muscle drawn as several surfaces
        // takes its measured share of the muscle's cross-section.
        let measured_share = match &muscle.pcsa_share {
            Some(own) => {
                let mut parts = Vec::new();
                for other in spec
                    .muscles
                    .iter()
                    .filter(|m| m.pcsa_share.as_ref().is_some_and(|s| s.group == own.group))
                {
                    let file = other.mesh.as_ref().ok_or_else(|| {
                        spec_error(other, "a cross-section share needs an atlas surface")
                    })?;
                    let drawn = atlas.mesh_as_drawn(file)?.signed_volume().abs()
                        * other.size.as_ref().map_or(1.0, |size| size.volume_factor);
                    let share = other.pcsa_share.as_ref().map_or(0.0, |s| s.share);
                    parts.push((
                        other.name.clone(),
                        own.group.clone(),
                        share,
                        drawn,
                        other.fibres.optimal_fibre_length_m,
                    ));
                }
                let factors = crate::muscle_parts::cross_section_shares(&parts)
                    .map_err(|message| spec_error(muscle, message))?;
                let found = factors.get(&muscle.name).copied().unwrap_or(1.0);
                notes.push(format!(
                    "{:.1} per cent of the {} group's cross-section ({}): its volume times {found:.4}",
                    own.share * 100.0,
                    own.group,
                    own.source
                ));
                found
            }
            None => 1.0,
        };
        let factor = muscle.size.as_ref().map_or(1.0, |size| size.volume_factor)
            * crate::muscle_parts::share(muscle.part.as_ref())
            * measured_share;
        if muscle.size.is_some() && surface.is_none() {
            return Err(spec_error(
                muscle,
                "a size factor scales an atlas surface's volume, and this muscle has none",
            ));
        }
        // The volume of the surface as the atlas draws it: moving the
        // tendon with a seated hand (carpus round 2) does not change it.
        let atlas_volume = match &surface {
            Some((file, _)) => Some(atlas.mesh_as_drawn(file)?.signed_volume().abs()),
            None => None,
        };
        let volume = surface
            .as_ref()
            .zip(atlas_volume)
            .map(|((file, _), volume)| (file.clone(), volume * factor));
        let peak_force = match (
            volume.as_ref().map(|(_, v)| *v),
            fibres.peak_force_n,
            fibres.volume_m3,
        ) {
            (Some(volume), None, None) | (None, None, Some(volume)) => {
                spec.specific_tension.pa * volume / fibres.optimal_fibre_length_m
            }
            (None, Some(force), None) => force,
            _ => {
                return Err(spec_error(
                    muscle,
                    "its peak force comes from its atlas surface if it has one, and from \
                     `volume_m3` or `peak_force_n` if it has none",
                ))
            }
        };
        let tendon = spec
            .tendons
            .get(&muscle.tendon)
            .ok_or_else(|| spec_error(muscle, format!("no tendon entry `{}`", muscle.tendon)))?;
        strengths.push(Strength {
            name: muscle.name.clone(),
            surface: volume.clone(),
            size_factor: factor,
            stated_volume: fibres.volume_m3,
            optimal_fibre_length: fibres.optimal_fibre_length_m,
            peak_force,
            published_volume: muscle.published.volume.clone(),
            published_force: muscle.published.peak_force.clone(),
        });

        // Tendon slack length from the fibres' length in the operating pose.
        let operating = spec.operating.get(&muscle.operating).ok_or_else(|| {
            spec_error(muscle, format!("no operating entry `{}`", muscle.operating))
        })?;
        let ends = (
            points
                .first()
                .map(|point| point.body.clone())
                .unwrap_or_default(),
            points
                .last()
                .map(|point| point.body.clone())
                .unwrap_or_default(),
        );
        let parts = match &fan {
            Some((fan, placed, main)) => {
                let origins: Vec<PointDefinition> = placed
                    .iter()
                    .map(|(at, _)| {
                        Ok(PointDefinition {
                            body: body_of(muscle, &fan.bone)?,
                            at: list(at),
                        })
                    })
                    .collect::<Result<_, BuildError>>()?;
                let parts = fan_parts(muscle, &points, &wraps, &origins, *main, &rig)?;
                notes.push(format!(
                    "the fan's lines are the path's own taken {:.3} times and {} parts, each from \
                     the insertion back to its origin with the shaft's turn measured for it",
                    1.0 / origins.len() as f64,
                    origins.len() - 1
                ));
                parts
            }
            None => Vec::new(),
        };
        let mut definition = MuscleDefinition {
            parts,
            // Carpus round 7: the sesamoid's ligaments may go slack.
            slack_end: muscle
                .sesamoid
                .as_ref()
                .and(skeleton.carpus.as_ref())
                .and_then(|carpus| carpus.pisiform.as_ref())
                .and_then(|pisiform| pisiform.ligament_slack),
            name: muscle.name.clone(),
            peak_force: round(peak_force),
            optimal_fibre_length: fibres.optimal_fibre_length_m,
            tendon_slack_length: 1.0, // replaced below
            pennation: round(fibres.pennation_deg.to_radians()),
            tendon_strain_at_peak_force: tendon.strain_at_peak_force,
            points,
            wraps,
            provenance: Vec::new(),
        };
        let mut trial = skeleton.clone();
        trial.muscles = vec![definition.clone()];
        let arm = Arm::assemble_as_drawn(trial, Tendon::Rigid)?;
        let (norm, operating_length, rule) =
            operating_length(muscle, operating, &arm, &rig, (&ends.0, &ends.1))?;
        let fibre = norm * fibres.optimal_fibre_length_m;
        let height = fibres.optimal_fibre_length_m * fibres.pennation_deg.to_radians().sin();
        if fibre <= height {
            return Err(spec_error(
                muscle,
                "the fibres are shorter than pennation allows",
            ));
        }
        let mut slack = operating_length - (fibre * fibre - height * height).sqrt();
        let mut rule = rule;
        if slack < SHORTEST_TENDON && operating.middle_of_range.is_some() {
            // A muscle with almost no tendon whose path is shorter than the
            // rule needs: give it the shortest tendon, and say where that
            // leaves its fibres.
            slack = SHORTEST_TENDON;
            let along = operating_length - slack;
            if along <= 0.0 {
                return Err(spec_error(muscle, "its path is shorter than any tendon"));
            }
            rule = format!(
                "{rule} That would leave less than {:.0} mm of tendon, so the tendon is {:.0} mm \
                 and the fibres are at {:.2} of optimal length at the middle of the range.",
                SHORTEST_TENDON * 1e3,
                SHORTEST_TENDON * 1e3,
                along.hypot(height) / fibres.optimal_fibre_length_m
            );
            notes.push(format!(
                "path too short for its fibres at mid-range: tendon set to {:.0} mm, fibres at \
                 {:.2} of optimal length there",
                SHORTEST_TENDON * 1e3,
                along.hypot(height) / fibres.optimal_fibre_length_m
            ));
        }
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

        let reference_length = arm.model.muscles()[0]
            .path
            .state(arm.model.skeleton(), &arm.reference_pose())
            .map_err(|error| spec_error(muscle, format!("{error} (in the atlas pose)")))?
            .length;
        notes.push(format!(
            "path {:.1} mm in the atlas pose (centreline {:.1} mm); tendon slack length {:.1} mm",
            reference_length * 1e3,
            length_of(&found.centreline) * 1e3,
            slack * 1e3
        ));
        definition.provenance = vec![
            Provenance {
                of: "optimal_fibre_length, pennation".into(),
                kind: "measured".into(),
                source: fibres.source.clone(),
                note: fibres.locator.clone(),
            },
            match (&volume, &muscle.size) {
                (Some((file, volume)), Some(size)) => Provenance {
                    of: "peak_force".into(),
                    kind: "derived".into(),
                    source: spec.specific_tension.source.clone(),
                    note: format!(
                        "Specific tension {} N/cm² times the cross-section, which is the volume \
                         over the optimal fibre length. The volume is {:.1} cm³: the {:.1} cm³ \
                         enclosed by the atlas surface {file} (with whatever tendon the atlas \
                         draws as part of it) times {:.4}, its measured size (tissue round 14): \
                         {}",
                        (spec.specific_tension.pa * 1e-3).round() / 10.0,
                        volume * 1e6,
                        atlas_volume.unwrap_or_default() * 1e6,
                        size.volume_factor,
                        size.locator
                    ),
                },
                (Some((file, volume)), None) => Provenance {
                    of: "peak_force".into(),
                    kind: "derived".into(),
                    source: spec.specific_tension.source.clone(),
                    note: format!(
                        "Specific tension {} N/cm² times the cross-section, which is the volume \
                         enclosed by the atlas surface {file} ({:.1} cm³, with whatever tendon \
                         the atlas draws as part of it) divided by the optimal fibre length.",
                        (spec.specific_tension.pa * 1e-3).round() / 10.0,
                        volume * 1e6
                    ),
                },
                (None, _) if fibres.volume_m3.is_some() => Provenance {
                    of: "peak_force".into(),
                    kind: "derived".into(),
                    source: fibres.volume_source.clone().unwrap_or_default(),
                    note: format!(
                        "Specific tension {} N/cm² (source `{}`) times the cross-section, which \
                         is a volume of {:.1} cm³ divided by the optimal fibre length. The atlas \
                         does not draw this muscle; the volume is stated in the specification. {}",
                        (spec.specific_tension.pa * 1e-3).round() / 10.0,
                        spec.specific_tension.source,
                        fibres.volume_m3.unwrap_or_default() * 1e6,
                        fibres.volume_note.clone().unwrap_or_default()
                    ),
                },
                (None, _) => Provenance {
                    of: "peak_force".into(),
                    kind: "measured".into(),
                    source: fibres.source.clone(),
                    note: format!(
                        "{} The atlas does not draw this muscle, so there is no volume to \
                         derive a peak force from; it is the source's.",
                        fibres.locator
                    ),
                },
            },
            match (&volume, &muscle.borrowed) {
                (None, Some(path)) => Provenance {
                    of: "path".into(),
                    kind: "derived".into(),
                    source: spec
                        .borrowed
                        .get(&path.model)
                        .map(|model| model.source.clone())
                        .unwrap_or_default(),
                    note: format!(
                        "Not from the atlas: the path points of the model `{}`, laid on the \
                         atlas skeleton by bony landmarks. {}",
                        path.model, muscle.note
                    ),
                },
                (surface, _) => Provenance {
                    of: "path".into(),
                    kind: "derived".into(),
                    source: "bodyparts3d-2009".into(),
                    note: format!(
                        "Atlas surface {}. {}",
                        surface.as_ref().map_or("", |(file, _)| file.as_str()),
                        muscle.note
                    ),
                },
            },
            Provenance {
                of: "tendon_slack_length".into(),
                kind: operating.kind.clone(),
                source: operating.source.clone(),
                note: format!("{rule} {}", operating.note),
            },
            Provenance {
                of: "tendon_strain_at_peak_force".into(),
                kind: tendon.kind.clone(),
                source: tendon.source.clone(),
                note: tendon.note.clone(),
            },
        ];
        // Shoulder round 3: the part of a broad muscle this line stands for.
        if let Some(part) = &muscle.part {
            definition.provenance.push(Provenance {
                of: "path, peak_force: part".into(),
                kind: "derived".into(),
                source: part.source.clone(),
                note: format!(
                    "Part {} of {} of the atlas surface {}: from band {} of {} bands of equal area \
                     of its origin area to the same band of its insertion area, counted from the \
                     highest across its line of pull, with 1/{} of the surface's volume (the \
                     volume stated under peak_force is this part's). {}",
                    part.index + 1,
                    part.of,
                    muscle.mesh.as_deref().unwrap_or_default(),
                    part.index + 1,
                    part.of,
                    part.of,
                    part.note
                ),
            });
        }
        // Shoulder round 4: a measured footprint in place of the atlas
        // tendon's far end.
        if let Some(footprint) = &muscle.insertion.footprint {
            definition.provenance.push(Provenance {
                of: "path: insertion".into(),
                kind: "measured".into(),
                source: footprint.source.clone(),
                note: format!(
                    "The insertion band is cut from the measured footprint `{}` in {} in place of \
                     the atlas tendon's far end: van Beesel, Melillo and Vereecke's (2025) humeral \
                     patch of specimen 36 (Zenodo 10.5281/zenodo.14063538, CC BY 4.0), carried \
                     onto the atlas humerus by a similarity fit of the proximal humerus and \
                     scaled in its plane to the measured mean size (the file's `scaled_to`; \
                     tools/research/shoulder4/cuff_footprints.py).",
                    footprint.name, footprint.file
                ),
            });
        }
        // Tissue round 14: where the size factor comes from.
        if let Some(size) = &muscle.size {
            definition.provenance.push(Provenance {
                of: "peak_force: size".into(),
                kind: "derived".into(),
                source: size.source.clone(),
                note: format!("Volume factor {}: {}", size.volume_factor, size.locator),
            });
        }
        // Shoulder round 6: a part's measured share of its muscle's
        // cross-section.
        if let Some(share) = &muscle.pcsa_share {
            definition.provenance.push(Provenance {
                of: "peak_force: cross-section share".into(),
                kind: "derived".into(),
                source: share.source.clone(),
                note: format!(
                    "Cross-section factor {measured_share:.6}: {} of the {} group's \
                     cross-section. {}",
                    share.share, share.group, share.locator
                ),
            });
        }
        report.push(format!("**{}** — {}.", muscle.name, notes.join("; ")));
        measured.insert(muscle.name.clone(), found);
        muscles.push(definition);
    }
    Ok(Built {
        muscles,
        notes: report,
        strengths,
    })
}
