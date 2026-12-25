//! Shared pieces of the whole-arm labs: the model built from the anatomy
//! atlas, its muscle paths in a pose, and small constructors for view items.

use biomech::model::Tendon;
use biomech::multibody::{Kinematics, MultibodyError};
use biomech::path::PathState;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::{Arm, ArmError};
use nalgebra::{DVector, Rotation3, Unit, Vector3};

use crate::view::{
    Callout, Camera, Item, PlotSpec, Readout, Role, Series, SeriesKind, Source,
    FIELD_OF_VIEW_DEGREES,
};
use crate::LabError;

/// The coordinate every lab here bends the elbow with.
pub(super) const ELBOW: &str = "elbow_flexion";

pub(super) fn arm_error(error: ArmError) -> LabError {
    LabError::Model(error.to_string())
}

pub(super) fn skeleton_error(error: MultibodyError) -> LabError {
    LabError::Model(error.to_string())
}

/// The arm exactly as the model file describes it.
pub(super) fn atlas_arm() -> Result<Arm, LabError> {
    Arm::atlas(Tendon::Rigid).map_err(arm_error)
}

/// Index of a joint coordinate that the lab cannot do without.
pub(super) fn coordinate(arm: &Arm, name: &str) -> Result<usize, LabError> {
    arm.coordinate(name)
        .ok_or_else(|| LabError::Model(format!("the arm model has no coordinate `{name}`")))
}

/// A pose with the named coordinates set (degrees) and every other one zero.
pub(super) fn pose(arm: &Arm, degrees: &[(&str, f64)]) -> Result<DVector<f64>, LabError> {
    let mut q = DVector::zeros(arm.coordinates.len());
    for (name, value) in degrees {
        q[coordinate(arm, name)?] = value.to_radians();
    }
    Ok(q)
}

/// World position of a named landmark of the arm in the pose `kinematics`.
pub(super) fn landmark(
    arm: &Arm,
    name: &str,
    kinematics: &Kinematics,
) -> Result<Vector3<f64>, LabError> {
    let mark = arm
        .definition
        .landmarks
        .iter()
        .find(|mark| mark.name == name)
        .ok_or_else(|| LabError::Model(format!("the arm model has no landmark `{name}`")))?;
    let body = arm
        .body(&mark.body)
        .ok_or_else(|| LabError::Model(format!("landmark `{name}` is on an unknown body")))?;
    arm.carried(body, &Vector3::from(mark.at), kinematics)
        .map_err(arm_error)
}

/// Radius of the arc drawn for the elbow angle, in metres.
const ELBOW_ARC_RADIUS: f64 = 0.075;

/// The arc of the elbow angle (`angle` degrees), from the line of the upper
/// arm continued past the elbow round to the forearm, and the angle as a
/// label for [`callouts`] naming the middle of the arc. The arc carries no
/// label of its own: beside the elbow it would be drawn over the arm. `arm` must have the elbow as a
/// joint.
pub(super) fn elbow_arc(
    arm: &Arm,
    kinematics: &Kinematics,
    angle: f64,
) -> Result<(Item, Tag), LabError> {
    let shoulder = landmark(arm, "shoulder_centre", kinematics)?;
    let elbow = landmark(arm, "elbow_centre", kinematics)?;
    // The body the elbow turns; its link's joint is the elbow.
    let body = arm
        .definition
        .bodies
        .iter()
        .find(|body| body.joints.iter().any(|joint| joint.coordinate == ELBOW))
        .and_then(|body| arm.body(&body.name))
        .ok_or_else(|| LabError::Model("no body of the arm turns about the elbow".into()))?;
    let axis = arm
        .model
        .skeleton()
        .joint_axis(kinematics, body.link)
        .map_err(skeleton_error)?
        .ok_or_else(|| LabError::Model("the elbow is held and has no axis".into()))?;
    let start = elbow - shoulder;
    let middle = Rotation3::from_axis_angle(&Unit::new_normalize(axis), angle.to_radians() / 2.0)
        * start.normalize()
        * ELBOW_ARC_RADIUS;
    Ok((
        Item::Arc {
            center: point(&elbow),
            start: point(&start),
            axis: point(&axis),
            angle: angle.to_radians(),
            radius: ELBOW_ARC_RADIUS,
            label: String::new(),
        },
        Tag {
            text: format!("elbow {angle:.0}°"),
            names: elbow + middle,
        },
    ))
}

/// Points along the elbow's arc as [`elbow_arc`] draws it for `angle`
/// degrees, and its centre: the arc itself, not the ball round it, so that
/// a view fitted to them is not widened behind a bent elbow, where no arc is
/// drawn.
pub(super) fn elbow_arc_points(
    arm: &Arm,
    kinematics: &Kinematics,
    angle: f64,
) -> Option<Vec<Vector3<f64>>> {
    let (
        Item::Arc {
            center,
            start,
            axis,
            angle,
            radius,
            ..
        },
        _,
    ) = elbow_arc(arm, kinematics, angle).ok()?
    else {
        return None;
    };
    let (center, start) = (
        Vector3::from(center),
        Vector3::from(start).try_normalize(1e-12)?,
    );
    let axis = Unit::try_new(Vector3::from(axis), 1e-12)?;
    const SAMPLES: u32 = 24;
    let mut points = vec![center];
    for k in 0..=SAMPLES {
        let turn = angle * f64::from(k) / f64::from(SAMPLES);
        points.push(center + Rotation3::from_axis_angle(&axis, turn) * start * radius);
    }
    Some(points)
}

/// Points that mark out the elbow's arc: its centre and a ball of its radius.
pub(super) fn elbow_arc_bounds(arm: &Arm, kinematics: &Kinematics) -> Option<Vec<Vector3<f64>>> {
    let elbow = landmark(arm, "elbow_centre", kinematics).ok()?;
    Some(
        [Vector3::x(), Vector3::y(), Vector3::z()]
            .iter()
            .flat_map(|axis| {
                [
                    elbow + axis * ELBOW_ARC_RADIUS,
                    elbow - axis * ELBOW_ARC_RADIUS,
                ]
            })
            .collect(),
    )
}

/// The model file's name for a muscle or a coordinate as words:
/// `biceps_long` becomes "biceps long".
pub(super) fn words(name: &str) -> String {
    name.replace('_', " ")
}

/// What a joint coordinate does, in plain words, for a slider's label.
pub(super) fn coordinate_label(name: &str) -> String {
    match name {
        "shoulder_flexion" => "Shoulder: raise forward".into(),
        "shoulder_abduction" => "Shoulder: raise sideways".into(),
        "shoulder_rotation" => "Shoulder: turn inward".into(),
        "elbow_flexion" => "Elbow: bend".into(),
        "forearm_pronation" => "Forearm: turn the palm down".into(),
        "wrist_flexion" => "Wrist: bend toward the palm".into(),
        "wrist_deviation" => "Wrist: tilt toward the little finger".into(),
        other => words(other),
    }
}

/// Length, leverage and drawn line of every muscle in pose `q`, in model
/// order. A muscle whose path cannot be found in this pose carries the reason.
pub(super) fn muscle_paths(
    arm: &Arm,
    q: &DVector<f64>,
    kinematics: &Kinematics,
) -> Vec<Result<PathState, String>> {
    arm.model
        .muscles()
        .iter()
        .map(|muscle| {
            muscle
                .path
                .state_in(arm.model.skeleton(), q, kinematics)
                .map_err(|error| error.to_string())
        })
        .collect()
}

/// The muscles whose length changes with the coordinate `index` somewhere in
/// its range: those with a moment arm about it in at least one of nine evenly
/// spaced poses, the other coordinates being as in `q`.
pub(super) fn muscles_crossing(arm: &Arm, index: usize, q: &DVector<f64>) -> Vec<bool> {
    let mut crossing = vec![false; arm.model.muscles().len()];
    let Some(found) = arm.coordinates.get(index) else {
        return crossing;
    };
    let [low, high] = found.range;
    for step in 0..=8 {
        let mut sample = q.clone();
        sample[index] = low + (high - low) * f64::from(step) / 8.0;
        let Ok(kinematics) = arm.model.skeleton().kinematics(&sample) else {
            continue;
        };
        for (crosses, path) in crossing
            .iter_mut()
            .zip(muscle_paths(arm, &sample, &kinematics))
        {
            if let Ok(path) = path {
                *crosses |= path.moment_arms[index].abs() > 1e-9;
            }
        }
    }
    crossing
}

/// The definition with only the muscles marked in `keep`.
pub(super) fn with_muscles(mut definition: ArmDefinition, keep: &[bool]) -> ArmDefinition {
    let mut index = 0;
    definition.muscles.retain(|_| {
        let kept = keep.get(index).copied().unwrap_or(false);
        index += 1;
        kept
    });
    definition
}

pub(super) fn point(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

/// Room left round a fitted scene, as a fraction of its size.
const VIEW_MARGIN: f64 = 0.08;

/// Unit vectors to the right, up, and back towards the camera, as a camera
/// looking from the direction of `home` sees them: the same construction both
/// viewers use.
fn view_axes(home: &Camera) -> [Vector3<f64>; 3] {
    let (azimuth, elevation) = (home.azimuth.to_radians(), home.elevation.to_radians());
    let back = Vector3::new(
        elevation.cos() * azimuth.sin(),
        elevation.sin(),
        elevation.cos() * azimuth.cos(),
    );
    let right = Vector3::y().cross(&back).normalize();
    let up = back.cross(&right);
    [right, up, back]
}

/// The part of a scene that must stay in view, as a camera looking from a
/// lab's home direction sees it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Region {
    /// The middle of the region.
    pub(super) centre: Vector3<f64>,
    /// Unit vectors to the right, up, and back towards that camera.
    pub(super) right: Vector3<f64>,
    pub(super) up: Vector3<f64>,
    back: Vector3<f64>,
    /// Width and height of the square view that holds the whole region with
    /// the margin, at the depth of its middle.
    extent: f64,
}

impl Region {
    /// The region that `points` fill, seen from the direction of `home`.
    /// `None` when there are no points.
    pub(super) fn around(home: &Camera, points: &[Vector3<f64>]) -> Option<Self> {
        let [right, up, back] = view_axes(home);
        let seen = |found: &Vector3<f64>| {
            Vector3::new(found.dot(&right), found.dot(&up), found.dot(&back))
        };
        let mut low = Vector3::repeat(f64::INFINITY);
        let mut high = Vector3::repeat(f64::NEG_INFINITY);
        for found in points {
            low = low.inf(&seen(found));
            high = high.sup(&seen(found));
        }
        if points.is_empty() {
            return None;
        }
        let middle = (low + high) / 2.0;
        // A point `toward` metres nearer the camera than the middle, and
        // `aside` metres from it across or up the view, looks larger by the
        // camera's distance over its own. The camera stands back
        // `extent / (2 tan(field / 2))`, and the view is to hold such a
        // point within `extent / (2 (1 + margin))` of the middle; both hold
        // when half that inner size is at least `aside + toward / k`, with
        // k = (1 + margin) / tan(field / 2).
        let slope = (FIELD_OF_VIEW_DEGREES.to_radians() / 2.0).tan();
        let k = (1.0 + VIEW_MARGIN) / slope;
        let half = points
            .iter()
            .map(|found| {
                let offset = seen(found) - middle;
                offset.x.abs().max(offset.y.abs()) + offset.z / k
            })
            .fold(0.0, f64::max);
        Some(Self {
            centre: right * middle.x + up * middle.y + back * middle.z,
            right,
            up,
            back,
            extent: 2.0 * half * (1.0 + VIEW_MARGIN),
        })
    }

    /// The point `across` metres to the right of the region's middle and
    /// `above` metres above it, at the middle's depth.
    pub(super) fn at(&self, across: f64, above: f64) -> Vector3<f64> {
        self.centre + self.right * across + self.up * above
    }

    /// Width and height of the view that [`Self::camera`] asks for.
    pub(super) fn extent(&self) -> f64 {
        self.extent
    }

    /// How far to the left of the middle, at the middle's depth, the
    /// leftmost of `points` appears in the view [`Self::camera`] asks for:
    /// as far as it lies across the view, and further the nearer the camera
    /// it is, by the camera's distance over its own. Zero or less.
    fn leftmost(&self, points: &[Vector3<f64>]) -> f64 {
        let slope = (FIELD_OF_VIEW_DEGREES.to_radians() / 2.0).tan();
        let distance = self.extent / (2.0 * slope);
        points
            .iter()
            .map(|found| {
                let offset = found - self.centre;
                // Every point is well in front of the camera: the view holds it.
                offset.dot(&self.right) * distance / (distance - offset.dot(&self.back))
            })
            .fold(0.0, f64::min)
    }

    /// The camera that keeps the whole region in view with a margin, looking
    /// at the region's middle from the direction of `home`. The view is
    /// fitted to the region as seen from there, so the arm fills it; a
    /// reader who turns the view far round may need to zoom out.
    pub(super) fn camera(&self, home: &Camera) -> Camera {
        Camera {
            target: point(&self.centre),
            extent: [self.extent, self.extent],
            azimuth: home.azimuth,
            elevation: home.elevation,
        }
    }
}

/// One label of [`callouts`]: its text and the thing in the scene it names.
pub(super) struct Tag {
    pub(super) text: String,
    pub(super) names: Vector3<f64>,
}

/// The region that `points` fill with a strip added down its left side,
/// where the viewers set the column of labels of [`callouts`] when the scene
/// is seen from the lab's own direction. The strip is `share` of the
/// width of the view the region asks for: labels are as many pixels wide in
/// a view of any size, so they need the same share of it whether the scene
/// is a folded arm or an outstretched one. It starts where the leftmost
/// point appears, which for a hand held out towards the camera is well to
/// the left of where it lies across the view.
pub(super) fn region_with_label_column(
    home: &Camera,
    points: &[Vector3<f64>],
    share: f64,
) -> Option<Region> {
    let mut region = Region::around(home, points)?;
    // The strip widens the view that it is a share of, and the wider view
    // stands further back, where near points look less large; a few rounds
    // settle its width to well under a millimetre.
    for _ in 0..6 {
        let left = region.at(region.leftmost(points), 0.0);
        let mut all = points.to_vec();
        all.push(left - region.right * share * region.extent());
        region = Region::around(home, &all)?;
    }
    Some(region)
}

/// Where each path point of the muscles marked in `drawn` lies in the pose
/// `kinematics`: the attachments and the points the path is led through, but
/// not the arcs it takes round its wrapping surfaces. A path is never far
/// outside the space these points mark out, and finding them costs no search
/// for the path's wrapped shape. The exception is the shoulder's muscles,
/// whose paths bend round the ribs or the head of the humerus and can bulge
/// past those points: their wrapped shapes are found and counted.
pub(super) fn muscle_points(
    arm: &Arm,
    kinematics: &Kinematics,
    drawn: impl Fn(usize) -> bool,
) -> Result<Vec<Vector3<f64>>, LabError> {
    let mut points = Vec::new();
    for (index, muscle) in arm.muscle_definitions.iter().enumerate() {
        if !drawn(index) {
            continue;
        }
        // Own-mesh stage 10: with the points of the parts it draws (a fan's
        // other lines, a tendon network's branches; those taken back, with a
        // negative share, are not drawn).
        let drawn_parts = muscle
            .parts
            .iter()
            .filter(|part| part.share > 0.0)
            .flat_map(|part| &part.points);
        for found in muscle.points.iter().chain(drawn_parts) {
            let body = arm.body(&found.body).ok_or_else(|| {
                LabError::Model(format!(
                    "a point of {} is on the unknown body `{}`",
                    words(&muscle.name),
                    found.body
                ))
            })?;
            points.push(
                arm.carried(body, &Vector3::from(found.at), kinematics)
                    .map_err(arm_error)?,
            );
        }
        let bulges = !muscle.wraps.is_empty()
            && muscle
                .points
                .first()
                .is_some_and(|from| ["thorax", "clavicle", "scapula"].contains(&&*from.body));
        if let (true, Some(line)) = (bulges, arm.model.muscles().get(index)) {
            // The path's points are the pose's alone; the coordinates only
            // enter its moment arms, which are not read here. A path with no
            // solution in this pose is not drawn either.
            let unread = DVector::zeros(arm.coordinates.len());
            if let Ok(shape) = line
                .path
                .state_in(arm.model.skeleton(), &unread, kinematics)
            {
                points.extend(shape.points);
            }
        }
    }
    Ok(points)
}

/// Names each of `tags` with a label that the viewers set beside the
/// drawing, in a column on whichever side has room, with a thin line to
/// what it names ([`Item::Callouts`]); the labels stay clear of everything
/// within the space that `clear_of` marks out.
pub(super) fn callouts(scene: &mut Vec<Item>, tags: Vec<Tag>, clear_of: &[Vector3<f64>]) {
    scene.push(Item::Callouts {
        labels: tags
            .into_iter()
            .map(|tag| Callout {
                at: point(&tag.names),
                text: tag.text,
            })
            .collect(),
        clear_of: clear_of.iter().map(point).collect(),
    });
}

/// A muscle drawn along its path as a chain of round bars.
pub(super) fn tube(scene: &mut Vec<Item>, points: &[Vector3<f64>], radius: f64, role: Role) {
    for pair in points.windows(2) {
        if let [from, to] = pair {
            // A piece too short to see is skipped; its neighbours still meet.
            if (to - from).norm() > 1e-6 {
                scene.push(Item::Capsule {
                    from: point(from),
                    to: point(to),
                    radius,
                    role,
                });
            }
        }
    }
}

/// The point half way along a polyline.
pub(super) fn midpoint(points: &[Vector3<f64>]) -> Option<Vector3<f64>> {
    let pieces = || {
        points.windows(2).filter_map(|pair| match pair {
            [from, to] => Some((from, to - from)),
            _ => None,
        })
    };
    let total: f64 = pieces().map(|(_, step)| step.norm()).sum();
    let mut remaining = total / 2.0;
    for (from, step) in pieces() {
        let piece = step.norm();
        if piece >= remaining && piece > 0.0 {
            return Some(from + step * (remaining / piece));
        }
        remaining -= piece;
    }
    points.last().copied()
}

pub(super) fn sphere(center: &Vector3<f64>, radius: f64, role: Role) -> Item {
    Item::Sphere {
        center: point(center),
        radius,
        role,
    }
}

pub(super) fn label(at: &Vector3<f64>, text: impl Into<String>) -> Item {
    Item::Label {
        at: point(at),
        text: text.into(),
    }
}

pub(super) fn line(points: &[Vector3<f64>], role: Role) -> Item {
    Item::Line {
        points: points.iter().map(point).collect(),
        role,
    }
}

/// A rectangular bar lying along +x from `x0` to `x1`, centred on `(y, z)`.
pub(super) fn bar(x0: f64, x1: f64, y: f64, z: f64, half: f64, role: Role) -> Item {
    Item::Box {
        center: [0.5 * (x0 + x1), y, z],
        half_extents: [0.5 * (x1 - x0).abs().max(1e-6), half, half],
        axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        role,
    }
}

pub(super) fn readout(label: impl Into<String>, value: f64, unit: &str) -> Readout {
    Readout {
        label: label.into(),
        value,
        unit: unit.into(),
    }
}

pub(super) fn plot_spec(name: &str, title: &str, x_label: &str, y_label: &str) -> PlotSpec {
    PlotSpec {
        name: name.into(),
        title: title.into(),
        x_label: x_label.into(),
        y_label: y_label.into(),
    }
}

pub(super) fn source(id: &str, used_for: &str) -> Source {
    Source {
        id: id.into(),
        used_for: used_for.into(),
    }
}

/// Adds a source to a lab's list, or extends the entry already there.
pub(super) fn cite(sources: &mut Vec<Source>, id: &str, used_for: &str) {
    if id.is_empty() {
        return;
    }
    match sources.iter_mut().find(|known| known.id == id) {
        Some(known) => {
            if !known.used_for.contains(used_for) {
                known.used_for = format!("{} {used_for}", known.used_for);
            }
        }
        None => sources.push(source(id, used_for)),
    }
}

/// The sources the model file names for what it contains: bone and muscle
/// shapes, muscle properties, segment masses and joint ranges. Read from the
/// file, so a lab cites whatever the model is built on.
pub(super) fn model_sources(arm: &Arm) -> Vec<Source> {
    let definition = &arm.definition;
    let mut sources = Vec::new();
    // What each source supplies for the muscles, in the file's own words.
    let mut supplied: Vec<(String, Vec<String>)> = Vec::new();
    for entry in definition
        .muscles
        .iter()
        .flat_map(|muscle| &muscle.provenance)
    {
        if entry.source.is_empty() {
            continue;
        }
        let index = match supplied.iter().position(|(id, _)| *id == entry.source) {
            Some(index) => index,
            None => {
                supplied.push((entry.source.clone(), Vec::new()));
                supplied.len() - 1
            }
        };
        if let Some((_, quantities)) = supplied.get_mut(index) {
            for quantity in entry.of.split(',').map(|part| words(part.trim())) {
                if !quantities.contains(&quantity) {
                    quantities.push(quantity);
                }
            }
        }
    }
    for (id, quantities) in &supplied {
        cite(
            &mut sources,
            id,
            &format!("The muscles' {}.", quantities.join(", ")),
        );
    }
    for body in &definition.bodies {
        if body.mass > 0.0 {
            cite(
                &mut sources,
                &body.source,
                "Mass, centre of mass and rotational inertia of the arm's segments.",
            );
        }
        for joint in &body.joints {
            cite(
                &mut sources,
                &joint.source,
                &format!("Range of {}.", words(&joint.coordinate)),
            );
        }
    }
    sources
}

pub(super) fn model_series(label: impl Into<String>, points: Vec<[f64; 2]>) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Model,
        source: None,
    }
}

/// A curve given by a formula rather than computed by the model, drawn dashed.
pub(super) fn exact_series(label: impl Into<String>, points: Vec<[f64; 2]>) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Exact,
        source: None,
    }
}

pub(super) fn measured_series(
    label: impl Into<String>,
    points: Vec<[f64; 2]>,
    source: &str,
) -> Series {
    Series {
        label: label.into(),
        points,
        kind: SeriesKind::Measured,
        source: Some(source.into()),
    }
}

/// A slow back-and-forth sweep of one slider's value while a lab plays.
///
/// At time zero the value is `set`. It then rises to `high`, falls to `low`
/// and returns, taking `period` seconds for the round trip.
pub(super) fn sweep(set: f64, (low, high): (f64, f64), time: f64, period: f64) -> f64 {
    let span = high - low;
    if time <= 0.0 || span <= 0.0 {
        return set;
    }
    let start = ((set - low) / span).clamp(0.0, 1.0);
    let travelled = (start + 2.0 * time / period).rem_euclid(2.0);
    low + span
        * if travelled <= 1.0 {
            travelled
        } else {
            2.0 - travelled
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_starts_at_the_set_value_and_turns_at_both_ends() {
        let range = (0.0, 100.0);
        assert_eq!(sweep(30.0, range, 0.0, 8.0), 30.0);
        // A quarter of the period covers half the range: 30 → 80.
        assert!((sweep(30.0, range, 2.0, 8.0) - 80.0).abs() < 1e-12);
        // 2.8 s reaches the top (70 units at 25 per second), then it falls.
        assert!((sweep(30.0, range, 2.8, 8.0) - 100.0).abs() < 1e-9);
        assert!((sweep(30.0, range, 4.8, 8.0) - 50.0).abs() < 1e-9);
        // One whole period later it is back where it started, rising.
        assert!((sweep(30.0, range, 8.0, 8.0) - 30.0).abs() < 1e-9);
        for step in 0..200 {
            let value = sweep(30.0, range, f64::from(step) * 0.1, 8.0);
            assert!((0.0..=100.0).contains(&value));
        }
    }

    #[test]
    fn names_from_the_model_file_read_as_words() {
        assert_eq!(
            words("extensor_carpi_radialis_longus"),
            "extensor carpi radialis longus"
        );
        assert_eq!(coordinate_label("elbow_flexion"), "Elbow: bend");
        assert_eq!(coordinate_label("thumb_opposition"), "thumb opposition");
    }

    #[test]
    fn the_middle_of_a_path_is_half_way_along_it() {
        let path = [
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(1.0, 0.0, 0.0),
            Vector3::new(1.0, 3.0, 0.0),
        ];
        let middle = midpoint(&path);
        assert_eq!(middle, Some(Vector3::new(1.0, 1.0, 0.0)));
        assert_eq!(midpoint(&[]), None);
    }
}
