//! The whole-arm labs: the model built from the anatomy atlas, read through
//! each lab's controls, readouts and plots.
//!
//! Nothing here types in a force, torque or energy of the model. Expected
//! values are worked out from the model file with `biomech_arm`, or come
//! from the tables of published measurements in `reference/measurements`.
//! The one exception holds the numbers a chapter quotes from a lab's runs,
//! which are typed as the chapter prints them (`Quotes`).

#![allow(clippy::indexing_slicing)] // see the biomech crate root

// The helpers the arm model's own tests use to read the measurement tables
// and to evaluate the model.
#[path = "../../biomech_arm/tests/common/mod.rs"]
mod common;

use std::collections::HashMap;

use biomech::integrate::{tr_bdf2, Tolerance};
use biomech::model::{ModelError, Tendon};
use biomech::muscle::curves::{active_force_length, passive_force_length};
use biomech::task::{Target, Tracking};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use biomech_labs::view::{
    lay_out_callouts, CalloutBox, Camera, ControlKind, Frame, Item, MeshAsset, PlotData, Role,
    Series, SeriesKind, CALLOUT_CLEARANCE, CALLOUT_MARGIN,
};
use biomech_labs::{create, Lab};
use common::{measurements, moment_arm, number, path_length, pose, row, TestResult};
use nalgebra::{DVector, Rotation3, Unit, Vector3};

type Failure = Box<dyn std::error::Error>;

fn readout(frame: &Frame, label: &str) -> Result<f64, Failure> {
    frame
        .readouts
        .iter()
        .find(|readout| readout.label == label)
        .map(|readout| readout.value)
        .ok_or_else(|| format!("no readout `{label}`").into())
}

fn plot<'a>(frame: &'a Frame, name: &str) -> Result<&'a PlotData, Failure> {
    frame
        .plots
        .iter()
        .find(|plot| plot.name == name)
        .ok_or_else(|| format!("no plot `{name}`").into())
}

/// The value of a plotted curve at `x`, which must be one of its points.
fn at(series: &Series, x: f64) -> Result<f64, Failure> {
    series
        .points
        .iter()
        .find(|point| (point[0] - x).abs() < 1e-9)
        .map(|point| point[1])
        .ok_or_else(|| format!("`{}` has no point at {x}", series.label).into())
}

/// The options of a lab's choice control.
fn options(lab: &dyn Lab, control: &str) -> Result<Vec<String>, Failure> {
    lab.describe()
        .controls
        .into_iter()
        .find(|found| found.name == control)
        .and_then(|found| match found.kind {
            ControlKind::Choice { options } => Some(options),
            ControlKind::Range { .. } => None,
        })
        .ok_or_else(|| format!("no choice control `{control}`").into())
}

/// The text of every label of a frame: those anchored in the scene and
/// those the viewers set beside the drawing.
fn labels(frame: &Frame) -> Vec<&str> {
    frame
        .scene
        .iter()
        .flat_map(|item| match item {
            Item::Label { text, .. } => vec![text.as_str()],
            Item::Callouts { labels, .. } => {
                labels.iter().map(|label| label.text.as_str()).collect()
            }
            _ => Vec::new(),
        })
        .collect()
}

fn atlas_definition() -> Result<ArmDefinition, Failure> {
    Ok(serde_json::from_str(ATLAS_ARM_JSON)?)
}

/// Sets a choice control to the option with this text.
fn choose(lab: &mut dyn Lab, control: &str, option: &str) -> TestResult {
    let index = options(lab, control)?
        .iter()
        .position(|found| found == option)
        .ok_or_else(|| format!("`{control}` has no option `{option}`"))?;
    lab.set(control, index as f64)?;
    Ok(())
}

// ------------------------------------------------- what a viewer would show

/// Vertical field of view of both viewers, in degrees.
const FIELD_OF_VIEW: f64 = biomech_labs::view::FIELD_OF_VIEW_DEGREES;
/// A label's text in a viewer: the browser draws it at 0.8 of the page's
/// 16 px text with a line 1.5 times that high and 0.3 of it as padding at
/// each end. A letter of such text is rather less than 0.6 of its size wide;
/// that is taken here, so that labels are judged a little wider than they are.
const LABEL_TEXT: f64 = 0.8 * 16.0;
const LABEL_HEIGHT: f64 = 1.5 * LABEL_TEXT;
const LETTER_WIDTH: f64 = 0.6 * LABEL_TEXT;
const LABEL_PADDING: f64 = 0.3 * LABEL_TEXT;
/// The width of a letter of label text as the viewers draw it, on average
/// over a label: some 5.3 pixels in the browser and 5.6 on the desktop
/// (measured on "fixed to the trunk"). 0.46 of the text size is taken, a
/// little more, to judge whether a column of labels has room beside the arm.
const TYPICAL_LETTER_WIDTH: f64 = 0.46 * LABEL_TEXT;

/// Where a viewer whose view is `aspect` times as wide as it is high shows a
/// point: across and up the view, each from -1 to 1. This is the camera both
/// viewers build from a lab's `Camera`: it looks at the target from the
/// given direction, from the distance at which the extent just fits.
fn on_screen(camera: &Camera, aspect: f64, at: &Vector3<f64>) -> [f64; 2] {
    seen(camera, aspect, at).0
}

/// [`on_screen`], and how far in front of the camera the point is, in
/// metres: not in front at all when it is zero or less.
fn seen(camera: &Camera, aspect: f64, at: &Vector3<f64>) -> ([f64; 2], f64) {
    let half = (FIELD_OF_VIEW.to_radians() / 2.0).tan();
    let distance = (camera.extent[1] / (2.0 * half)).max(camera.extent[0] / (2.0 * half * aspect));
    let (azimuth, elevation) = (camera.azimuth.to_radians(), camera.elevation.to_radians());
    let back = Vector3::new(
        elevation.cos() * azimuth.sin(),
        elevation.sin(),
        elevation.cos() * azimuth.cos(),
    );
    let right = Vector3::y().cross(&back).normalize();
    let up = back.cross(&right);
    let from_eye = at - (Vector3::from(camera.target) + back * distance);
    let depth = -from_eye.dot(&back);
    (
        [
            from_eye.dot(&right) / (depth * half * aspect),
            from_eye.dot(&up) / (depth * half),
        ],
        depth,
    )
}

/// Where a point in front of the camera appears in a view `width` by
/// `height` pixels, x to the right and y down from the top left; `None` for
/// a point level with or behind the camera.
fn in_pixels(camera: &Camera, [width, height]: [f64; 2], at: &Vector3<f64>) -> Option<[f64; 2]> {
    let ([across, up], depth) = seen(camera, width / height, at);
    (depth > 0.0).then(|| [(across + 1.0) / 2.0 * width, (1.0 - up) / 2.0 * height])
}

/// The view a lab asks for now: its own, or else its description's.
fn view_of(lab: &dyn Lab) -> Camera {
    lab.view().unwrap_or_else(|| lab.describe().camera)
}

/// Every point of a frame's scene that a viewer draws: the ends of bars and
/// lines, the far sides of balls, the anchors of labels and every corner of
/// every placed surface.
fn drawn_points(frame: &Frame, assets: &[MeshAsset]) -> Vec<Vector3<f64>> {
    let mut points = Vec::new();
    for item in &frame.scene {
        match item {
            Item::Capsule { from, to, .. } => {
                points.push(Vector3::from(*from));
                points.push(Vector3::from(*to));
            }
            Item::Line { points: line, .. } => {
                points.extend(line.iter().map(|point| Vector3::from(*point)));
            }
            Item::Sphere { center, radius, .. } => {
                for axis in [Vector3::x(), Vector3::y(), Vector3::z()] {
                    points.push(Vector3::from(*center) + axis * *radius);
                    points.push(Vector3::from(*center) - axis * *radius);
                }
            }
            Item::Label { at, .. } => points.push(Vector3::from(*at)),
            Item::Callouts { labels, .. } => {
                points.extend(labels.iter().map(|label| Vector3::from(label.at)));
            }
            Item::Asset {
                name,
                origin,
                axes,
                scale,
                ..
            } => {
                let Some(asset) = assets.iter().find(|asset| asset.name == *name) else {
                    continue;
                };
                let [x, y, z] = axes.map(Vector3::from);
                for vertex in &asset.vertices {
                    points.push(
                        Vector3::from(*origin)
                            + (x * vertex[0] + y * vertex[1] + z * vertex[2]) * *scale,
                    );
                }
            }
            _ => {}
        }
    }
    points
}

/// A label as a viewer draws it: its text and the rectangle it covers, in
/// pixels from the top left of a view `width` by `height` pixels.
struct ShownLabel {
    text: String,
    /// Left, top, right and bottom edges.
    edges: [f64; 4],
}

/// How large a viewer draws a label with this text, in pixels, if its
/// letters are `letter` pixels wide.
fn label_size(text: &str, letter: f64) -> [f64; 2] {
    [
        text.chars().count() as f64 * letter + 2.0 * LABEL_PADDING,
        LABEL_HEIGHT,
    ]
}

/// The labels a frame anchors in the scene as a viewer `width` by `height`
/// pixels shows them: each centred on where its anchor appears, then moved
/// the least distance that keeps it inside the view with a margin of two
/// pixels. Labels come from label items and from the arc of an angle.
fn anchored_labels(frame: &Frame, camera: &Camera, [width, height]: [f64; 2]) -> Vec<ShownLabel> {
    let mut anchored: Vec<(Vector3<f64>, String)> = Vec::new();
    for item in &frame.scene {
        match item {
            Item::Label { at, text } => anchored.push((Vector3::from(*at), text.clone())),
            Item::Arc {
                center,
                start,
                axis,
                angle,
                radius,
                label,
            } if !label.is_empty() => {
                // Half way round the arc and 1.45 times as far out.
                let turn = Rotation3::from_axis_angle(
                    &Unit::new_normalize(Vector3::from(*axis)),
                    *angle / 2.0,
                );
                let out = turn * Vector3::from(*start).normalize() * (*radius * 1.45);
                anchored.push((Vector3::from(*center) + out, label.clone()));
            }
            _ => {}
        }
    }
    anchored
        .into_iter()
        .map(|(at, text)| {
            let [across, up] = on_screen(camera, width / height, &at);
            let [label_width, label_height] = label_size(&text, LETTER_WIDTH);
            let half_width = label_width / 2.0 + 2.0;
            let half_height = label_height / 2.0 + 2.0;
            // As the browser does it: a label wider or taller than the view
            // is put against its left or top edge.
            let x = ((across + 1.0) / 2.0 * width)
                .min(width - half_width)
                .max(half_width);
            let y = ((1.0 - up) / 2.0 * height)
                .min(height - half_height)
                .max(half_height);
            ShownLabel {
                text,
                edges: [
                    x - half_width + 2.0,
                    y - half_height + 2.0,
                    x + half_width - 2.0,
                    y + half_height - 2.0,
                ],
            }
        })
        .collect()
}

/// The labels of a frame's [`Item::Callouts`] as a viewer `width` by
/// `height` pixels shows them if their letters are `letter` pixels wide,
/// laid out by the rule both viewers follow ([`lay_out_callouts`]), with the
/// box round the points the labels must stay clear of, as left, top, right
/// and bottom edges in pixels. Labels whose points are behind the camera are
/// left out.
fn callout_labels(
    frame: &Frame,
    camera: &Camera,
    size: [f64; 2],
    letter: f64,
) -> Vec<(Vec<ShownLabel>, Option<[f64; 4]>)> {
    let mut groups = Vec::new();
    for item in &frame.scene {
        let Item::Callouts { labels, clear_of } = item else {
            continue;
        };
        let drawing: Vec<[f64; 2]> = clear_of
            .iter()
            .filter_map(|at| in_pixels(camera, size, &Vector3::from(*at)))
            .collect();
        let mut texts = Vec::new();
        let mut boxes = Vec::new();
        for label in labels {
            if let Some(anchor) = in_pixels(camera, size, &Vector3::from(label.at)) {
                texts.push(label.text.clone());
                boxes.push(CalloutBox {
                    anchor,
                    size: label_size(&label.text, letter),
                });
            }
        }
        let shown = lay_out_callouts(size, &drawing, &boxes)
            .into_iter()
            .zip(boxes.iter().zip(texts))
            .map(|(placed, (found, text))| {
                let [x, y] = placed.centre;
                let [w, h] = found.size;
                ShownLabel {
                    text,
                    edges: [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0],
                }
            })
            .collect();
        groups.push((shown, bounding_box(&drawing)));
    }
    groups
}

/// The smallest box round `points`, as left, top, right and bottom edges.
fn bounding_box(points: &[[f64; 2]]) -> Option<[f64; 4]> {
    let first = points.first()?;
    Some(points.iter().fold(
        [first[0], first[1], first[0], first[1]],
        |[left, top, right, bottom], [x, y]| {
            [left.min(*x), top.min(*y), right.max(*x), bottom.max(*y)]
        },
    ))
}

/// Whether two rectangles, given as left, top, right and bottom edges, overlap.
fn overlap(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Every label of a frame as a viewer of this size shows it, each judged a
/// little wider than it is (see [`LETTER_WIDTH`]).
fn shown_labels(frame: &Frame, camera: &Camera, size: [f64; 2]) -> Vec<ShownLabel> {
    let mut shown = anchored_labels(frame, camera, size);
    for (labels, _) in callout_labels(frame, camera, size, LETTER_WIDTH) {
        shown.extend(labels);
    }
    shown
}

/// The first two labels of a frame that would be drawn over one another in
/// a view of this size, if any are.
fn overlapping_labels(frame: &Frame, camera: &Camera, size: [f64; 2]) -> Option<String> {
    let labels = shown_labels(frame, camera, size);
    for (index, first) in labels.iter().enumerate() {
        for second in labels.iter().skip(index + 1) {
            if overlap(first.edges, second.edges) {
                return Some(format!(
                    "`{}` and `{}` overlap in a view of {} by {} pixels",
                    first.text, second.text, size[0], size[1]
                ));
            }
        }
    }
    None
}

/// The sizes, in pixels, of the 3D view as the book lays it out beside the
/// controls on a wide page and above them on a narrow one, and of the
/// desktop application's view in a window of its default size.
const VIEW_SIZES: [[f64; 2]; 3] = [[460.0, 438.0], [340.0, 324.0], [700.0, 420.0]];
/// Of those, the views in which a column of labels has room beside the arm
/// seen from the lab's own direction: all but the phone's, where the
/// longest labels reach a little over the arm.
const ROOMY_VIEW_SIZES: [[f64; 2]; 2] = [[460.0, 438.0], [700.0, 420.0]];
/// Directions, as azimuth and elevation in degrees added to the lab's own,
/// from which a reader may turn to look: from the other three sides, from
/// well above, from below and from a slant.
const TURNED: [[f64; 2]; 6] = [
    [90.0, 0.0],
    [180.0, 0.0],
    [-90.0, 0.0],
    [30.0, 70.0],
    [140.0, -55.0],
    [-135.0, 25.0],
];

/// Controls to set, by name, and the value to give each.
type Settings = &'static [(&'static str, f64)];

/// Checks one state of a lab: everything drawn is inside the view the lab
/// asks for, with room to spare, and no two labels are drawn over one
/// another; and, seen from the lab's own direction and turned far from it,
/// its callouts keep clear of the arm (see [`check_callouts`]).
fn check_view(lab: &dyn Lab, assets: &[MeshAsset], state: &str) -> TestResult {
    check_view_in(lab, assets, state, &VIEW_SIZES)?;
    check_callouts(lab, assets, state)
}

/// Everything a frame draws apart from its labels, as points in a view of
/// this size: the arm, as seen from in front of the camera.
fn drawing_in_pixels(
    frame: &Frame,
    assets: &[MeshAsset],
    camera: &Camera,
    size: [f64; 2],
) -> Vec<[f64; 2]> {
    let mut drawn = frame.clone();
    drawn
        .scene
        .retain(|item| !matches!(item, Item::Label { .. } | Item::Callouts { .. }));
    drawn_points(&drawn, assets)
        .iter()
        .filter_map(|at| in_pixels(camera, size, at))
        .collect()
}

/// Checks the callouts of one state of a lab, in every size of view, seen
/// from the lab's own direction and from each of [`TURNED`]: no label is
/// drawn over another, the callouts lie inside the view, and the points they
/// keep clear of mark out everything drawn, to within a pixel and a half
/// (a muscle's path bends round its wrapping surfaces a little outside the
/// points that lead it). Wherever the side of the drawing the column goes
/// on has room for the widest label as the viewers draw it, no label covers
/// the box round what is drawn; seen from the lab's own direction, except
/// in a phone's view, there is that room.
fn check_callouts(lab: &dyn Lab, assets: &[MeshAsset], state: &str) -> TestResult {
    let frame = lab.frame();
    let own = view_of(lab);
    let directions = std::iter::once([0.0, 0.0]).chain(TURNED);
    for [azimuth, elevation] in directions {
        let camera = Camera {
            azimuth: own.azimuth + azimuth,
            elevation: own.elevation + elevation,
            ..own
        };
        let turned = format!(
            "{state}, seen from {azimuth:+}° round and {elevation:+}° up from the lab's own view"
        );
        for size in VIEW_SIZES {
            let [width, height] = size;
            let in_view = format!("{turned}, in a view of {width} by {height} pixels");
            if let Some(found) = overlapping_labels(&frame, &camera, size) {
                return Err(format!("{turned}: {found}").into());
            }
            let drawing = drawing_in_pixels(&frame, assets, &camera, size);
            for (labels, marked) in callout_labels(&frame, &camera, size, TYPICAL_LETTER_WIDTH) {
                for label in &labels {
                    let [left, top, right, bottom] = label.edges;
                    assert!(
                        left >= CALLOUT_MARGIN - 1e-9
                            && top >= CALLOUT_MARGIN - 1e-9
                            && right <= width - CALLOUT_MARGIN + 1e-9
                            && bottom <= height - CALLOUT_MARGIN + 1e-9,
                        "{in_view}: `{}` is not inside the view",
                        label.text
                    );
                }
                let (Some(drawn), Some(marked)) = (bounding_box(&drawing), marked) else {
                    continue;
                };
                assert!(
                    drawn[0] >= marked[0] - 1.5 && drawn[2] <= marked[2] + 1.5,
                    "{in_view}: the drawing reaches from {:.1} to {:.1} pixels across, the \
                     points the labels keep clear of from {:.1} to {:.1}",
                    drawn[0],
                    drawn[2],
                    marked[0],
                    marked[2]
                );
                // The box as the viewers cut it to the view.
                let (left, right) = (marked[0].clamp(0.0, width), marked[2].clamp(0.0, width));
                let room = left.max(width - right);
                let widest = labels
                    .iter()
                    .map(|label| label.edges[2] - label.edges[0])
                    .fold(0.0, f64::max);
                let roomy = room >= widest + CALLOUT_CLEARANCE + CALLOUT_MARGIN;
                if azimuth == 0.0 && elevation == 0.0 && ROOMY_VIEW_SIZES.contains(&size) {
                    assert!(
                        roomy,
                        "{in_view}: {room:.0} pixels beside the arm, too few for the labels"
                    );
                }
                if roomy {
                    let clear = [drawn[0], f64::NEG_INFINITY, drawn[2], f64::INFINITY];
                    for label in &labels {
                        assert!(
                            !overlap(label.edges, clear),
                            "{in_view}: `{}` is drawn over the arm",
                            label.text
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

/// [`check_view`] in views of the given sizes, in pixels.
fn check_view_in(
    lab: &dyn Lab,
    assets: &[MeshAsset],
    state: &str,
    sizes: &[[f64; 2]],
) -> TestResult {
    let frame = lab.frame();
    let camera = view_of(lab);
    for &size in sizes {
        let aspect = size[0] / size[1];
        for at in drawn_points(&frame, assets) {
            let [across, up] = on_screen(&camera, aspect, &at);
            assert!(
                across.abs() <= 0.97 && up.abs() <= 0.97,
                "{state}: something is drawn at ({across:.2}, {up:.2}), at or beyond the edge of \
                 a view of {} by {} pixels",
                size[0],
                size[1]
            );
        }
        if let Some(found) = overlapping_labels(&frame, &camera, size) {
            return Err(format!("{state}: {found}").into());
        }
    }
    Ok(())
}

/// The least share of the smaller side of a view that an arm should span,
/// across the view or up it.
const LEAST_FILL: f64 = 0.6;

/// Checks that the arm, with whatever is drawn with it but without the
/// labels and the lines that lead to them, spans at least [`LEAST_FILL`] of
/// the smaller side of each view.
fn check_fill(lab: &dyn Lab, assets: &[MeshAsset], state: &str) -> TestResult {
    let mut frame = lab.frame();
    frame.scene.retain(|item| {
        !matches!(
            item,
            Item::Label { .. }
                | Item::Callouts { .. }
                | Item::Line {
                    role: Role::Guide,
                    ..
                }
        )
    });
    let camera = view_of(lab);
    for [width, height] in VIEW_SIZES {
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for at in drawn_points(&frame, assets) {
            let shown = on_screen(&camera, width / height, &at);
            for axis in 0..2 {
                low[axis] = low[axis].min(shown[axis]);
                high[axis] = high[axis].max(shown[axis]);
            }
        }
        // From the range -1 to 1 of each axis to pixels.
        let across = (high[0] - low[0]) / 2.0 * width;
        let up = (high[1] - low[1]) / 2.0 * height;
        let fill = across.max(up) / width.min(height);
        if fill < LEAST_FILL {
            return Err(format!(
                "{state}: the arm spans {:.0} % of a view of {width} by {height} pixels",
                100.0 * fill
            )
            .into());
        }
    }
    Ok(())
}

#[test]
fn every_arm_lab_draws_each_bone_of_the_model_file_once() -> TestResult {
    // The bones are the surfaces the model file lists for its bodies. Each is
    // an asset named by its atlas file id, sent once and placed in every frame.
    let listed: Vec<String> = atlas_definition()?
        .bodies
        .into_iter()
        .flat_map(|body| body.meshes)
        .collect();
    assert!(listed.len() >= 30, "the arm and hand have dozens of bones");
    for name in ["whole-arm", "elbow-strength", "weight-curl"] {
        let mut lab = create(name)?;
        let assets: Vec<String> = lab.assets().into_iter().map(|asset| asset.name).collect();
        assert_eq!(assets, listed, "{name}");
        for _ in 0..3 {
            let placed: Vec<String> = lab
                .frame()
                .scene
                .into_iter()
                .filter_map(|item| match item {
                    Item::Asset { name, .. } => Some(name),
                    _ => None,
                })
                .collect();
            assert_eq!(placed, listed, "{name}");
            lab.advance(0.1)?;
        }
        // The frames carry no bone geometry of their own.
        assert!(!lab
            .frame()
            .scene
            .iter()
            .any(|item| matches!(item, Item::Mesh { .. })));
    }
    Ok(())
}

// ---------------------------------------------------------------- whole-arm

#[test]
fn whole_arm_offers_every_coordinate_and_every_muscle_of_the_model_file() -> TestResult {
    let lab = create("whole-arm")?;
    let definition = atlas_definition()?;
    let description = lab.describe();
    let joints: Vec<_> = definition
        .bodies
        .iter()
        .flat_map(|body| &body.joints)
        .collect();
    assert!(joints.len() >= 7);
    for joint in &joints {
        let control = description
            .controls
            .iter()
            .find(|control| control.name == joint.coordinate)
            .ok_or_else(|| format!("no slider for {}", joint.coordinate))?;
        let ControlKind::Range { min, max, .. } = control.kind else {
            return Err("a joint coordinate is not a slider".into());
        };
        // The slider stays inside the joint's range and uses all but the
        // last fraction of a degree of it.
        let [low, high] = joint.range.map(f64::to_degrees);
        assert!(min >= low && max <= high, "{}", joint.coordinate);
        assert!(min - low < 1.0 && high - max < 1.0, "{}", joint.coordinate);
    }
    let muscles: Vec<String> = definition
        .muscles
        .iter()
        .map(|muscle| muscle.name.replace('_', " "))
        .collect();
    assert_eq!(options(lab.as_ref(), "muscle")?, muscles);
    assert!(description
        .summary
        .contains(&format!("{} muscle paths", muscles.len())));
    // Every muscle of the model file is drawn: each is at least one round bar.
    let bars = lab
        .frame()
        .scene
        .iter()
        .filter(|item| matches!(item, Item::Capsule { .. }))
        .count();
    assert!(bars >= muscles.len());
    Ok(())
}

/// How many round bars of each kind a frame draws: those of the chosen
/// muscle and those of the other muscles, which are drawn pale behind it.
fn muscle_bars(frame: &Frame) -> (usize, usize) {
    let count = |wanted: Role| {
        frame
            .scene
            .iter()
            .filter(|item| matches!(item, Item::Capsule { role, .. } if *role == wanted))
            .count()
    };
    (count(Role::Accent), count(Role::Reference))
}

#[test]
fn whole_arm_draws_the_chosen_muscle_and_the_group_asked_for() -> TestResult {
    let mut lab = create("whole-arm")?;
    // The option texts are the ones the chapter tells the reader to pick.
    let groups = options(lab.as_ref(), "shown")?;
    assert_eq!(
        groups,
        [
            "all",
            "shoulder",
            "elbow",
            "forearm and wrist",
            "fingers and thumb",
            "none"
        ]
    );
    let arm = Arm::atlas(Tendon::Rigid)?;
    let count = arm.model.muscles().len();

    // With every muscle drawn there is at least one bar for each of the
    // others, all thinner than the chosen one's.
    let (chosen, others) = muscle_bars(&lab.frame());
    assert!(chosen >= 1 && others >= count - 1);
    let radius = |frame: &Frame, wanted: Role| {
        frame
            .scene
            .iter()
            .find_map(|item| match item {
                Item::Capsule { radius, role, .. } if *role == wanted => Some(*radius),
                _ => None,
            })
            .unwrap_or(f64::NAN)
    };
    let frame = lab.frame();
    assert!(radius(&frame, Role::Reference) < 0.5 * radius(&frame, Role::Accent));

    // Each smaller group draws fewer, and the chosen muscle always.
    let mut drawn = Vec::new();
    for group in &groups {
        choose(lab.as_mut(), "shown", group)?;
        let (chosen, others) = muscle_bars(&lab.frame());
        assert!(chosen >= 1, "{group}: the chosen muscle is not drawn");
        drawn.push(others);
    }
    let [all, shoulder, elbow, forearm, hand, only] = drawn[..] else {
        return Err("six groups".into());
    };
    assert_eq!(only, 0);
    for some in [shoulder, elbow, forearm, hand] {
        assert!(some > 0 && some < all);
    }

    // A muscle outside the group asked for is drawn all the same when it is
    // the chosen one: deltoid among the muscles of the fingers and thumb.
    choose(lab.as_mut(), "shown", &groups[4])?;
    choose(lab.as_mut(), "muscle", "deltoid acromial")?;
    let (chosen, others) = muscle_bars(&lab.frame());
    assert!(chosen >= 1);
    assert_eq!(others, hand);
    Ok(())
}

#[test]
fn whole_arm_groups_follow_the_joints_each_muscle_crosses() -> TestResult {
    // The groups are found from the model, not typed in: a muscle is among
    // those of the elbow when its length changes as the elbow bends. With
    // only the elbow's group drawn, the bars drawn must be those of the
    // muscles that have a moment arm about the elbow somewhere in its range.
    let arm = Arm::atlas(Tendon::Rigid)?;
    let mut expected = 0;
    for muscle in arm.model.muscles() {
        let mut crosses = false;
        for angle in [5.0, 30.0, 60.0, 90.0, 120.0, 140.0] {
            let q = pose(&arm, &[("elbow_flexion", angle)])?;
            crosses |= moment_arm(&arm, &muscle.name, "elbow_flexion", &q)?.abs() > 1e-9;
        }
        if crosses && muscle.name != "biceps_long" {
            expected += 1;
        }
    }
    assert!(expected >= 10, "{expected} muscles cross the elbow");

    let mut lab = create("whole-arm")?;
    choose(lab.as_mut(), "shown", "elbow")?;
    // Count muscles, not bars: a path of several pieces is several bars, so
    // count the paths that start a new chain of bars.
    let frame = lab.frame();
    let mut chains = 0;
    let mut last_end: Option<[f64; 3]> = None;
    for item in &frame.scene {
        if let Item::Capsule { from, to, role, .. } = item {
            if *role != Role::Reference {
                continue;
            }
            if last_end != Some(*from) {
                chains += 1;
            }
            last_end = Some(*to);
        }
    }
    assert_eq!(chains, expected);
    Ok(())
}

#[test]
fn whole_arm_stays_in_view_with_its_labels_apart_in_every_pose_of_the_chapter() -> TestResult {
    let mut lab = create("whole-arm")?;
    let assets = lab.assets();
    check_view(lab.as_ref(), &assets, "the default pose")?;
    check_fill(lab.as_ref(), &assets, "the default pose")?;

    // The steps of the chapter, in order.
    let steps: [(&str, Settings, Option<&str>); 9] = [
        ("elbow at 30°", &[("elbow_flexion", 30.0)], None),
        (
            "palm up",
            &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
            None,
        ),
        (
            "shoulder raised forward 60°",
            &[("forearm_pronation", 0.0), ("shoulder_flexion", 60.0)],
            None,
        ),
        (
            "triceps long",
            &[("shoulder_flexion", 0.0)],
            Some("triceps long"),
        ),
        ("brachioradialis", &[], Some("brachioradialis")),
        ("flexor carpi radialis", &[], Some("flexor carpi radialis")),
        (
            "extensor carpi ulnaris, palm up",
            &[("forearm_pronation", -75.0)],
            Some("extensor carpi ulnaris"),
        ),
        (
            "deltoid clavicular",
            &[("forearm_pronation", 0.0)],
            Some("deltoid clavicular"),
        ),
        (
            "shoulder raised forward 120°",
            &[("shoulder_flexion", 120.0)],
            None,
        ),
    ];
    for (state, settings, muscle) in steps {
        for (control, value) in settings {
            lab.set(control, *value)?;
        }
        if let Some(muscle) = muscle {
            choose(lab.as_mut(), "muscle", muscle)?;
        }
        check_view(lab.as_ref(), &assets, state)?;
        check_fill(lab.as_ref(), &assets, state)?;
    }

    // Poses far from the default: the arm straight up, out to the side,
    // behind the trunk, and every joint at one end of its range.
    let far: [(&str, Settings); 4] = [
        (
            "arm straight up",
            &[("shoulder_flexion", 168.0), ("elbow_flexion", 0.0)],
        ),
        (
            "arm out to the side",
            &[("shoulder_flexion", 0.0), ("shoulder_abduction", 90.0)],
        ),
        (
            "arm behind the trunk",
            &[
                ("shoulder_abduction", 0.0),
                ("shoulder_flexion", -65.0),
                ("elbow_flexion", 144.0),
            ],
        ),
        (
            "wrist bent and turned",
            &[
                ("shoulder_flexion", 0.0),
                ("elbow_flexion", 90.0),
                ("forearm_pronation", 76.0),
                ("wrist_flexion", 86.0),
                ("wrist_deviation", 28.0),
            ],
        ),
    ];
    for (state, settings) in far {
        for (control, value) in settings {
            lab.set(control, *value)?;
        }
        check_view(lab.as_ref(), &assets, state)?;
        check_fill(lab.as_ref(), &assets, state)?;
    }
    // Every group of muscles, and the chosen one alone.
    for group in options(lab.as_ref(), "shown")? {
        choose(lab.as_mut(), "shown", &group)?;
        let state = format!("muscles drawn: {group}");
        check_view(lab.as_ref(), &assets, &state)?;
        check_fill(lab.as_ref(), &assets, &state)?;
    }
    Ok(())
}

#[test]
fn whole_arm_view_follows_the_pose_and_moves_only_a_little_at_a_time_while_playing() -> TestResult {
    let mut lab = create("whole-arm")?;
    let assets = lab.assets();
    let at_rest = view_of(lab.as_ref());
    // The view looks from the lab's own direction.
    let described = lab.describe().camera;
    assert_eq!(at_rest.azimuth, described.azimuth);
    assert_eq!(at_rest.elevation, described.elevation);

    // Raising the arm forward carries the hand up, and the view with it.
    lab.set("shoulder_flexion", 90.0)?;
    let raised = view_of(lab.as_ref());
    assert!(raised.target[1] > at_rest.target[1] + 0.05);
    lab.set("shoulder_flexion", 0.0)?;
    let back = view_of(lab.as_ref());
    assert_eq!(back.target, at_rest.target);
    assert_eq!(back.extent, at_rest.extent);

    // While the lab plays, the elbow goes up and down its whole range and
    // the view is fitted to each pose in turn, so that a folded arm fills
    // it as an outstretched one does. The viewers glide from one view to
    // the next; for that to look like following and not like jumping, a
    // quarter of a second moves the view's middle by less than a tenth of
    // its size and changes its size by less than a tenth.
    let mut last = view_of(lab.as_ref());
    let mut extents = Vec::new();
    for _ in 0..60 {
        lab.advance(0.25)?;
        let now = view_of(lab.as_ref());
        let size = now.extent[1];
        let moved = (Vector3::from(now.target) - Vector3::from(last.target)).norm();
        assert!(moved < 0.1 * size, "the view's middle moved {moved:.3} m");
        assert!(
            (size / last.extent[1] - 1.0).abs() < 0.1,
            "the view went from {:.3} m to {size:.3} m",
            last.extent[1]
        );
        assert_eq!(
            (now.azimuth, now.elevation),
            (at_rest.azimuth, at_rest.elevation)
        );
        check_view(lab.as_ref(), &assets, "while playing")?;
        check_fill(lab.as_ref(), &assets, "while playing")?;
        extents.push(size);
        last = now;
    }
    // A folded arm is shown closer than an outstretched one.
    let (smallest, largest) = extents
        .iter()
        .fold((f64::INFINITY, 0.0_f64), |(low, high), size| {
            (low.min(*size), high.max(*size))
        });
    assert!(smallest < 0.9 * largest, "{smallest} {largest}");
    // Reset returns to the view of the pose the sliders set.
    lab.reset();
    assert_eq!(view_of(lab.as_ref()).target, at_rest.target);
    Ok(())
}

#[test]
fn whole_arm_defaults_reproduce_the_worked_example() -> TestResult {
    // The chapter's example: the long head of biceps with the elbow at 90°
    // and every other joint at zero.
    let lab = create("whole-arm")?;
    let frame = lab.frame();
    let arm = Arm::atlas(Tendon::Rigid)?;
    let q = pose(&arm, &[("elbow_flexion", 90.0)])?;
    assert_eq!(readout(&frame, "Elbow angle")?, 90.0);
    assert_eq!(
        options(lab.as_ref(), "muscle")?.get(arm.muscle("biceps_long").ok_or("no biceps")?),
        Some(&"biceps long".to_string())
    );

    let length = path_length(&arm, "biceps_long", &q)?;
    assert!((readout(&frame, "Path length")? - 1e3 * length).abs() < 1e-9);
    let lever = moment_arm(&arm, "biceps_long", "elbow_flexion", &q)?;
    assert!((readout(&frame, "Moment arm: elbow flexion")? - 1e3 * lever).abs() < 1e-9);

    // By hand, as the chapter does it: the tendon keeps its slack length, so
    // the fibres have what is left of the path, and their length is read as a
    // fraction of the optimal length. (This muscle's fibres lie along it.)
    let muscle = atlas_definition()?
        .muscles
        .into_iter()
        .find(|muscle| muscle.name == "biceps_long")
        .ok_or("no biceps")?;
    assert_eq!(muscle.pennation, 0.0);
    let by_hand = (length - muscle.tendon_slack_length) / muscle.optimal_fibre_length;
    assert!((readout(&frame, "Fibre length ÷ optimal length")? - by_hand).abs() < 1e-9);
    // The lab shows the three numbers of the model file that go into this.
    assert!(
        (readout(&frame, "Tendon slack length")? - 1e3 * muscle.tendon_slack_length).abs() < 1e-9
    );
    assert!(
        (readout(&frame, "Optimal fibre length")? - 1e3 * muscle.optimal_fibre_length).abs() < 1e-9
    );
    assert_eq!(
        readout(&frame, "Maximum isometric force")?,
        muscle.peak_force
    );
    // Fully active and held still, the fibres give their maximum isometric
    // force times the length factor, plus the passive factor (the fibre
    // model of the earlier chapters); that force times the moment arm is the
    // torque about the elbow.
    let force =
        muscle.peak_force * (active_force_length(by_hand).0 + passive_force_length(by_hand, 0.6).0);
    assert!((readout(&frame, "Force when fully active, held still")? - force).abs() < 1e-9 * force);
    assert!(
        (readout(&frame, "Its torque about the elbow")? - force * lever).abs()
            < 1e-9 * force * lever
    );

    // The plot's cursor is the same moment arm, and lies on the curve.
    let leverage = plot(&frame, "moment-arm")?;
    assert_eq!(leverage.cursor, Some([90.0, 1e3 * lever]));
    assert!((at(&leverage.series[0], 90.0)? - 1e3 * lever).abs() < 1e-9);
    assert_eq!(leverage.series[0].kind, SeriesKind::Model);
    // The chosen muscle's length is written in the scene, and each of its
    // three wrapping surfaces has its radius: the ball at the shoulder and
    // the cylinders at the elbow and round the radius.
    let written = labels(&frame);
    assert!(written.contains(&format!("path {:.1} mm", 1e3 * length).as_str()));
    let radii: Vec<&&str> = written
        .iter()
        .filter(|text| text.starts_with("radius "))
        .collect();
    assert_eq!(radii.len(), muscle.wraps.len());
    assert_eq!(radii.len(), 3);
    Ok(())
}

#[test]
fn every_moment_arm_is_the_rate_at_which_the_path_shortens() -> TestResult {
    // A muscle's moment arm about a joint is minus the change of its path
    // length per radian of that joint (An et al. 1984). The lab reports both,
    // so the law is checked through its readouts alone: move the elbow one
    // degree either side and compare the change in length with the readout.
    let mut lab = create("whole-arm")?;
    let muscles = options(lab.as_ref(), "muscle")?;
    let degree = 1.0_f64.to_radians();
    for (index, muscle) in muscles.iter().enumerate() {
        lab.set("muscle", index as f64)?;
        for (elbow, turn) in [(30.0, 0.0), (75.0, -40.0), (120.0, 35.0)] {
            lab.set("forearm_pronation", turn)?;
            let mut lengths = [0.0; 2];
            for (slot, offset) in lengths.iter_mut().zip([-1.0, 1.0]) {
                lab.set("elbow_flexion", elbow + offset)?;
                *slot = readout(&lab.frame(), "Path length")?;
            }
            lab.set("elbow_flexion", elbow)?;
            let frame = lab.frame();
            let reported = readout(&frame, "Moment arm: elbow flexion")?;
            let slope = -(lengths[1] - lengths[0]) / (2.0 * degree);
            // Where the path leaves or meets its wrapping surface the moment
            // arm has a corner, and a two-degree chord rounds it.
            assert!(
                (reported - slope).abs() < 0.5,
                "{muscle} at {elbow}°: moment arm {reported} mm, path slope {slope} mm"
            );
            // The plotted curve passes through the readout.
            let curve = &plot(&frame, "moment-arm")?.series[0];
            if let Ok(plotted) = at(curve, elbow) {
                assert!((plotted - reported).abs() < 1e-9, "{muscle} at {elbow}°");
            }
        }
    }
    Ok(())
}

/// The row of Murray et al. (2002), Table 3, for a muscle of the model: the
/// study measured biceps and triceps as whole muscles.
fn murray_row<'a>(
    table: &'a [HashMap<String, String>],
    model_muscle: &str,
) -> Option<&'a HashMap<String, String>> {
    let name = match model_muscle.split(' ').next() {
        Some("biceps") => "biceps brachii".to_string(),
        Some("triceps") => "triceps brachii".to_string(),
        _ => model_muscle.to_string(),
    };
    row(table, "muscle", &name).ok()
}

#[test]
fn whole_arm_marks_the_peaks_measured_by_murray_2002() -> TestResult {
    let table = measurements("a_murray2002_table3_peak_moment_arms.csv")?;
    let mut lab = create("whole-arm")?;
    let mut measured_muscles = 0;
    for (index, muscle) in options(lab.as_ref(), "muscle")?.iter().enumerate() {
        lab.set("muscle", index as f64)?;
        let frame = lab.frame();
        let measured: Vec<&Series> = plot(&frame, "moment-arm")?
            .series
            .iter()
            .filter(|series| series.kind == SeriesKind::Measured)
            .collect();
        let Some(found) = murray_row(&table, muscle) else {
            assert!(measured.is_empty(), "{muscle} was not measured");
            continue;
        };
        measured_muscles += 1;
        assert_eq!(measured.len(), 2, "{muscle}");
        for series in &measured {
            assert_eq!(series.source.as_deref(), Some("murray2002"));
        }
        let millimetres = |column: &str| number(found, column).map(|metres| 1e3 * metres);
        // The mean peak at the mean angle of the peak.
        let mean = [
            number(found, "angle_of_peak_mean_orig")?,
            millimetres("peak_moment_arm_mean_m")?,
        ];
        assert_eq!(measured[0].points.len(), 1);
        for (plotted, expected) in measured[0].points[0].iter().zip(mean) {
            assert!((plotted - expected).abs() < 1e-9, "{muscle}: mean peak");
        }
        assert!(measured[0]
            .label
            .contains(&format!("{} arms", number(found, "n_specimens")?)));
        // The corners of the range of peak size and of peak angle.
        let sizes = [
            millimetres("peak_moment_arm_range_from_m")?,
            millimetres("peak_moment_arm_range_to_m")?,
        ];
        let angles = [
            number(found, "angle_of_peak_min_orig")?,
            number(found, "angle_of_peak_max_orig")?,
        ];
        assert_eq!(measured[1].points.len(), 4, "{muscle}");
        for angle in angles {
            for size in sizes {
                assert!(
                    measured[1]
                        .points
                        .iter()
                        .any(|p| (p[0] - angle).abs() < 1e-9 && (p[1] - size).abs() < 1e-9),
                    "{muscle}: no corner at {angle}°, {size} mm"
                );
            }
        }
        // Model and measurement agree on which way the muscle turns the elbow.
        let peak = plot(&frame, "moment-arm")?.series[0]
            .points
            .iter()
            .map(|point| point[1])
            .fold(0.0, |peak: f64, value| {
                if value.abs() > peak.abs() {
                    value
                } else {
                    peak
                }
            });
        assert_eq!(peak > 0.0, mean[1] > 0.0, "{muscle}");
    }
    // The six muscles of the study are nine muscles of the model.
    assert!(measured_muscles >= 9);
    Ok(())
}

// ----------------------------------------------------------- elbow-strength

/// Largest isometric elbow flexion and extension torque in pose `q`, as the
/// arm model's own comparison with measurement computes it: the muscles on
/// one side fully active, the others at rest, each tendon in balance.
fn elbow_strength(arm: &Arm, q: &DVector<f64>) -> Result<(f64, f64), Failure> {
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let kinematics = arm.model.skeleton().kinematics(q)?;
    let (mut flexion, mut extension) = (0.0, 0.0);
    for muscle in arm.model.muscles() {
        let path = muscle.path.state_in(arm.model.skeleton(), q, &kinematics)?;
        let lever = path.moment_arms[elbow];
        if lever == 0.0 {
            continue;
        }
        let pull = |activation: f64| {
            muscle
                .parameters
                .equilibrium(path.length, 0.0, activation)
                .map(|state| state.tendon_force)
        };
        let (active, resting) = (lever * pull(1.0)?, lever * pull(0.01)?);
        if lever > 0.0 {
            flexion += active;
            extension += resting;
        } else {
            extension += active;
            flexion += resting;
        }
    }
    Ok((flexion, -extension))
}

/// The posture Frey-Law et al. measured in, with the elbow at `angle` degrees.
fn measured_posture(arm: &Arm, angle: f64) -> Result<DVector<f64>, Failure> {
    pose(
        arm,
        &[
            ("shoulder_flexion", 25.0),
            ("elbow_flexion", angle),
            ("forearm_pronation", -75.0),
        ],
    )
}

/// Mean stature (m) and body mass (kg) of the men Frey-Law et al. measured.
fn measured_men() -> Result<(f64, f64), Failure> {
    let subjects = measurements("c_freylaw2012_table1_subjects.csv")?;
    let men = row(&subjects, "group", "men")?;
    Ok((
        number(men, "height_mean_m")?,
        number(men, "body_mass_mean_kg")?,
    ))
}

/// Frey-Law's isometric torques of men in one direction: angle (°), mean, SD.
fn measured_torques(direction: &str) -> Result<Vec<(f64, f64, f64)>, Failure> {
    measurements("c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv")?
        .iter()
        .filter(|row| {
            row.get("direction").map(String::as_str) == Some(direction)
                && row.get("contraction").map(String::as_str) == Some("isometric")
                && row.get("sex").map(String::as_str) == Some("male")
        })
        .map(|row| {
            Ok((
                number(row, "elbow_angle_orig")?,
                number(row, "peak_torque_mean_Nm")?,
                number(row, "peak_torque_sd_Nm")?,
            ))
        })
        .collect()
}

#[test]
fn elbow_strength_starts_at_the_size_of_the_measured_men() -> TestResult {
    let lab = create("elbow-strength")?;
    let (stature, mass) = measured_men()?;
    let description = lab.describe();
    let default = |name: &str| {
        description
            .controls
            .iter()
            .find(|control| control.name == name)
            .map(|control| control.default)
    };
    assert_eq!(default("stature"), Some(stature));
    assert_eq!(default("mass"), Some(mass));
    // The readouts say how much larger that is than the model's own subject.
    let subject = atlas_definition()?.subject;
    let frame = lab.frame();
    assert!(
        (readout(&frame, "Stature ÷ the model's own")? - stature / subject.stature_m).abs() < 1e-12
    );
    assert!(
        (readout(&frame, "Body mass ÷ the model's own")? - mass / subject.body_mass_kg).abs()
            < 1e-12
    );
    Ok(())
}

#[test]
fn elbow_strength_plots_the_models_strength_at_both_sizes() -> TestResult {
    let mut lab = create("elbow-strength")?;
    let (stature, mass) = measured_men()?;
    let own = Arm::atlas(Tendon::Rigid)?;
    let scaled = Arm::assemble(atlas_definition()?.scaled(stature, mass)?, Tendon::Rigid)?;
    let ratio = mass / own.definition.subject.body_mass_kg;
    for (angle, _, _) in measured_torques("flexion")? {
        lab.set("elbow", angle)?;
        let frame = lab.frame();
        let (flexion, extension) = elbow_strength(&scaled, &measured_posture(&scaled, angle)?)?;
        let (own_flexion, own_extension) = elbow_strength(&own, &measured_posture(&own, angle)?)?;
        for (name, direction, model, model_own) in [
            ("flexion", "Bending", flexion, own_flexion),
            ("extension", "Straightening", extension, own_extension),
        ] {
            let close = |found: f64, expected: f64| (found - expected).abs() < 1e-9 * expected;
            // Readouts and both plotted curves are the model's own numbers.
            assert!(close(
                readout(&frame, &format!("{direction}: largest torque"))?,
                model
            ));
            assert!(close(
                readout(&frame, &format!("{direction}: at the model's own size"))?,
                model_own
            ));
            let plotted = plot(&frame, name)?;
            assert!(
                close(at(&plotted.series[0], angle)?, model),
                "{name} {angle}°"
            );
            assert!(close(at(&plotted.series[1], angle)?, model_own));
            let cursor = plotted.cursor.ok_or("the strength plot has no cursor")?;
            assert!(
                cursor[0] == angle && close(cursor[1], model),
                "{name} {angle}°"
            );
            // Scaled in proportion, joint strength grows with body mass alone.
            assert!((model / model_own - ratio).abs() < 1e-9, "{name} {angle}°");
        }
    }
    // Stature alone does not change strength; body mass alone changes it in proportion.
    lab.set("elbow", 90.0)?;
    let before = readout(&lab.frame(), "Bending: largest torque")?;
    lab.set("stature", 1.6)?;
    assert!((readout(&lab.frame(), "Bending: largest torque")? - before).abs() < 1e-9 * before);
    lab.set("mass", 0.75 * mass)?;
    assert!(
        (readout(&lab.frame(), "Bending: largest torque")? - 0.75 * before).abs() < 1e-9 * before
    );
    // At the model's own stature and body mass the two curves coincide.
    let subject = &own.definition.subject;
    lab.set("stature", subject.stature_m)?;
    lab.set("mass", subject.body_mass_kg)?;
    let frame = lab.frame();
    assert!(
        (readout(&frame, "Bending: largest torque")?
            - readout(&frame, "Bending: at the model's own size")?)
        .abs()
            < 1e-9 * before
    );
    Ok(())
}

#[test]
fn elbow_strength_plots_frey_laws_means_and_standard_deviations() -> TestResult {
    let mut lab = create("elbow-strength")?;
    for (name, direction, words) in [
        ("flexion", "flexion", "Bending"),
        ("extension", "extension", "Straightening"),
    ] {
        let table = measured_torques(direction)?;
        assert_eq!(table.len(), 5);
        let frame = lab.frame();
        let measured: Vec<&Series> = plot(&frame, name)?
            .series
            .iter()
            .filter(|series| series.kind == SeriesKind::Measured)
            .collect();
        assert_eq!(measured.len(), 2);
        for series in &measured {
            assert_eq!(series.source.as_deref(), Some("freylaw2012"));
        }
        assert_eq!(measured[0].points.len(), table.len());
        assert_eq!(measured[1].points.len(), 2 * table.len());
        for (angle, mean, deviation) in &table {
            assert!((at(measured[0], *angle)? - mean).abs() < 1e-9);
            for bound in [mean - deviation, mean + deviation] {
                assert!(measured[1]
                    .points
                    .iter()
                    .any(|p| (p[0] - angle).abs() < 1e-9 && (p[1] - bound).abs() < 1e-9));
            }
            // At a measured angle the readouts set the model against the mean.
            lab.set("elbow", *angle)?;
            let frame = lab.frame();
            let model = readout(&frame, &format!("{words}: largest torque"))?;
            assert_eq!(readout(&frame, &format!("{words}: measured mean"))?, *mean);
            let apart = readout(&frame, &format!("{words}: model above the mean by"))?;
            assert!((apart - (model - mean) / deviation).abs() < 1e-12);
        }
        lab.set("elbow", 90.0)?;
    }
    Ok(())
}

/// The widths, in CSS pixels, of the elbow-strength lab's view on phones
/// from the narrowest the book allows to the widest: narrower than
/// `NARROW_VIEW_PIXELS` of the lab, so each gets the narrow chart.
const PHONE_VIEW_WIDTHS: [f64; 4] = [266.0, 300.0, 340.0, 390.0];

/// The size of a phone's view, `width` pixels wide, of a lab asking for
/// `camera`: as tall as `viewShape` in book/src/labs/lab.js makes it, at
/// most twice as tall as it is wide.
fn phone_view(camera: &Camera, width: f64) -> [f64; 2] {
    let shape = (camera.extent[0] / camera.extent[1]).clamp(0.5, 2.4);
    [width, width / shape]
}

#[test]
fn elbow_strength_bars_add_up_to_the_strength() -> TestResult {
    // Each bar's label reads "… N·m, … %", after the muscle's name in the
    // narrow chart. The bars under a heading add up to what the heading says
    // those muscles supply, to the rounding of the labels; and that, less
    // what the resting muscles on the other side hold back, is the strength.
    // So it is in the chart for the book's width and in the one for a phone.
    let mut lab = create("elbow-strength")?;
    for width in [460.0, 300.0] {
        lab.set_view_width(width);
        for angle in [15.0, 65.0, 110.0] {
            lab.set("elbow", angle)?;
            check_bars(&lab.frame(), angle)?;
        }
    }
    Ok(())
}

/// Checks that the bars of the elbow-strength lab's frame add up as
/// [`elbow_strength_bars_add_up_to_the_strength`] says.
fn check_bars(frame: &Frame, angle: f64) -> TestResult {
    // The number just before " N·m", and the one after its ", ".
    let value = |text: &str| -> Option<f64> {
        let (before, _) = text.split_once(" N·m")?;
        before.rsplit(' ').next()?.parse().ok()
    };
    let share = |text: &str| -> Option<f64> {
        let (_, after) = text.split_once(" N·m, ")?;
        after.split(' ').next()?.parse().ok()
    };
    let mut groups: Vec<(f64, f64, f64, usize)> = Vec::new();
    for text in labels(frame) {
        if text.ends_with('%') {
            let found = value(text).ok_or("a bar without its value")?;
            let part = share(text).ok_or("a bar without its share")?;
            let group = groups.last_mut().ok_or("a bar before any heading")?;
            group.1 += found;
            group.2 += part;
            group.3 += 1;
        } else if let Some(supplied) = value(text) {
            groups.push((supplied, 0.0, 0.0, 0));
        }
    }
    assert_eq!(groups.len(), 2, "one group for each direction");
    {
        for (direction, (supplied, sum, shares, bars)) in
            ["Bending", "Straightening"].iter().zip(&groups)
        {
            assert!(*bars >= 2, "{direction} at {angle}°");
            let rounding = 0.05 * (*bars as f64 + 1.0);
            assert!(
                (supplied - sum).abs() <= rounding,
                "{direction} at {angle}°: bars add up to {sum}, heading says {supplied}"
            );
            assert!(
                (shares - 100.0).abs() <= 0.5 * *bars as f64,
                "{direction}: {shares} %"
            );
            let strength = readout(frame, &format!("{direction}: largest torque"))?;
            let held_back = readout(frame, &format!("{direction}: lost to resting muscles"))?;
            // Stretched muscles at rest pull against the active ones a
            // little: more than nothing, and far less than the active ones.
            assert!(held_back >= 0.0 && held_back < 0.2 * supplied);
            assert!((supplied - held_back - strength).abs() <= 0.051);
        }
    }
    Ok(())
}

// -------------------------------------------------------------- weight-curl

/// Runs a lab until its clock stops, in steps of one displayed frame.
fn run_to_the_end(lab: &mut dyn Lab) -> Result<Frame, Failure> {
    let mut last = -1.0;
    for _ in 0..2000 {
        let time = lab.frame().time;
        if time == last {
            return Ok(lab.frame());
        }
        last = time;
        lab.advance(1.0 / 60.0)?;
    }
    Err("the lab never stopped".into())
}

#[test]
fn weight_curl_defaults_reproduce_the_worked_example() -> TestResult {
    // A 2 kg weight raised from 20° to 110° of elbow flexion in one second.
    let mut lab = create("weight-curl")?;
    let start = lab.frame();
    assert_eq!(start.time, 0.0);
    assert!((readout(&start, "Elbow angle")? - 20.0).abs() < 1e-9);
    assert_eq!(readout(&start, "Work done by the active fibres")?, 0.0);
    assert!(start.notice.is_empty());
    assert!(labels(&start).contains(&"2 kg"));

    let end = run_to_the_end(lab.as_mut())?;
    // The move takes one second and is followed by a half-second hold.
    assert!((end.time - 1.5).abs() < 1e-9, "stopped at {}", end.time);
    assert!(end.notice.contains("Reset"), "{}", end.notice);
    assert!((readout(&end, "Elbow angle")? - 110.0).abs() < 0.5);
    assert!((readout(&end, "Target angle")? - 110.0).abs() < 1e-9);
    assert!(readout(&end, "Largest distance from the target so far")? < 2.0);

    // The energy account closes: what the active fibres did is what the arm
    // and weight gained plus what joint damping took.
    let work = readout(&end, "Work done by the active fibres")?;
    let gained = readout(&end, "Energy gained by the arm and the weight")?;
    let lost = readout(&end, "Energy lost to joint damping")?;
    assert!(work > 0.0 && lost > 0.0 && lost < work);
    assert!(
        (work - gained - lost).abs() < 1e-4 * work,
        "work {work} J, gained {gained} J, lost {lost} J"
    );
    assert!(
        (readout(&end, "Work − energy gained − energy lost")? - (work - gained - lost)).abs()
            < 1e-12
    );
    // The energy gained is shown in its three parts, which add up to it. At
    // the end of the hold the arm is at rest, so none of it is motion.
    let height = readout(&end, "Gained as height")?;
    let motion = readout(&end, "Gained as motion")?;
    let stretch = readout(&end, "Gained as stretch of fibres and tendons")?;
    assert!((height + motion + stretch - gained).abs() < 1e-12);
    assert!(motion.abs() < 1e-3, "still moving: {motion} J");
    // By hand: raising the weight alone takes its mass times gravity times
    // the height gained. The arm's own forearm and hand rise as well, but by
    // less than the weight does, so the energy of height gained lies between
    // that and the same again for their mass.
    let raised = readout(&end, "Weight raised by")?;
    let definition = atlas_definition()?;
    let gravity = -definition.gravity[1];
    let below_elbow: f64 = definition
        .bodies
        .iter()
        .filter(|body| ["ulna", "radius", "hand"].contains(&body.name.as_str()))
        .map(|body| body.mass)
        .sum();
    assert!(raised > 0.2 && raised < 0.5, "raised {raised} m");
    let weight_alone = 2.0 * gravity * raised;
    assert!(
        height > weight_alone && height < weight_alone + below_elbow * gravity * raised,
        "height gained {height} J; the weight alone needs {weight_alone} J"
    );

    // The plots end where the readouts do.
    let energy = plot(&end, "energy")?;
    assert_eq!(energy.series.len(), 3);
    let last = |series: &Series| series.points.last().map(|point| point[1]);
    assert_eq!(last(&energy.series[0]), Some(work));
    assert_eq!(last(&energy.series[1]), Some(gained));
    let accounted = last(&energy.series[2]).ok_or("no points")?;
    assert!((accounted - work).abs() < 1e-4 * work);
    let angle = plot(&end, "angle")?;
    assert_eq!(angle.series[1].kind, SeriesKind::Exact);
    assert!((at(&angle.series[1], 1.5)? - 110.0).abs() < 1e-9);
    // Up to four muscles are plotted, and each was active at some time.
    let activation = plot(&end, "activation")?;
    assert!(!activation.series.is_empty() && activation.series.len() <= 4);
    for series in &activation.series {
        let peak = series.points.iter().map(|p| p[1]).fold(0.0, f64::max);
        assert!(peak > 0.02 && peak <= 1.0, "{}: peak {peak}", series.label);
    }
    Ok(())
}

#[test]
fn weight_curl_agrees_with_the_adaptive_integrator() -> TestResult {
    // The lab steps the rigid-tendon model with a fixed step. The same
    // experiment integrated here with the adaptive implicit method, to a
    // tolerance of 1e-8, must end in the same place.
    let mut lab = create("weight-curl")?;
    let end = run_to_the_end(lab.as_mut())?;

    let whole = Arm::atlas(Tendon::Rigid)?;
    let held: Vec<&str> = whole
        .coordinates
        .iter()
        .map(|coordinate| coordinate.name.as_str())
        .filter(|name| *name != "elbow_flexion")
        .collect();
    let definition = atlas_definition()?.holding(&held).carrying("grip", 2.0)?;
    let arm = Arm::assemble(definition, Tendon::Rigid)?;
    let model = arm.model.with_damping(DVector::from_element(1, 0.2))?;
    let from = DVector::from_element(1, 20.0_f64.to_radians());
    let to = DVector::from_element(1, 110.0_f64.to_radians());
    let tracking = Tracking::critically_damped(20.0, 0.02);
    let count = model.muscles().len();
    let guess = model.pack(&from, &DVector::zeros(1), &vec![0.02; count], &[])?;
    let still = Target::hold(from.clone());
    let holding = model
        .track_ahead(&guess, &still, &still, tracking)?
        .wanted_activations;
    let start = model.pack(&from, &DVector::zeros(1), &holding, &[])?;
    let n = start.len();
    let mut state = DVector::zeros(n + 2);
    state.rows_mut(0, n).copy_from(&start);
    let mut rate = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let now = y.rows(0, n).into_owned();
        let target = Target::minimum_jerk(&from, &to, 1.0, t);
        let ahead = Target::minimum_jerk(&from, &to, 1.0, t + tracking.activation_horizon);
        let command = model.track_ahead(&now, &target, &ahead, tracking)?;
        let evaluation = model.evaluate(&now, &command.excitations)?;
        let mut dy = DVector::zeros(n + 2);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.active_power;
        dy[n + 1] = evaluation.damping_power;
        Ok(dy)
    };
    let tolerance = Tolerance {
        absolute: 1e-8,
        relative: 1e-8,
    };
    let (reference, _) = tr_bdf2(&mut rate, 0.0, 1.5, &state, tolerance, &mut |_, _| {})?;

    let angle = readout(&end, "Elbow angle")?;
    let work = readout(&end, "Work done by the active fibres")?;
    let lost = readout(&end, "Energy lost to joint damping")?;
    println!(
        "fixed step against adaptive: angle {:.2e}°, work {:.2e} J, damping loss {:.2e} J",
        angle - reference[0].to_degrees(),
        work - reference[n],
        lost - reference[n + 1]
    );
    // The chapter says: within a millionth of a degree of the same angle
    // and within 0.00001 J of the same work.
    assert!((angle - reference[0].to_degrees()).abs() < 1e-6);
    assert!((work - reference[n]).abs() < 1e-5);
    assert!((lost - reference[n + 1]).abs() < 1e-3 * reference[n + 1]);
    Ok(())
}

#[test]
fn weight_curl_raises_its_heaviest_weight_with_muscles_at_full_activation() -> TestResult {
    // The heaviest weight the control allows is within the model's strength
    // for the default move, but only just: muscles reach full activation on
    // the way. The run must still finish, follow its target and keep its
    // energy account.
    let mut lab = create("weight-curl")?;
    lab.set("weight", 10.0)?;
    let end = run_to_the_end(lab.as_mut())?;
    assert!((end.time - 1.5).abs() < 1e-9, "{}", end.notice);
    assert!(end.notice.contains("Reset"), "{}", end.notice);
    assert!((readout(&end, "Elbow angle")? - 110.0).abs() < 0.5);
    assert!(readout(&end, "Largest distance from the target so far")? < 2.0);
    let activation = plot(&end, "activation")?;
    let peak = activation
        .series
        .iter()
        .flat_map(|series| series.points.iter().map(|point| point[1]))
        .fold(0.0, f64::max);
    assert!(peak > 0.999 && peak <= 1.0, "peak activation {peak}");
    let work = readout(&end, "Work done by the active fibres")?;
    let gained = readout(&end, "Energy gained by the arm and the weight")?;
    let lost = readout(&end, "Energy lost to joint damping")?;
    assert!(
        (work - gained - lost).abs() < 1e-4 * work,
        "work {work} J, gained {gained} J, lost {lost} J"
    );

    // Asked to do it in half the shortest time, the muscles fall short at
    // the start, and the lab says so.
    lab.set("duration", 0.5)?;
    let end = run_to_the_end(lab.as_mut())?;
    assert!(end.time < 0.1, "stopped at {}", end.time);
    assert!(end.notice.contains("cannot supply"), "{}", end.notice);
    Ok(())
}

#[test]
fn weight_curl_stays_in_view_with_its_labels_apart_through_the_run() -> TestResult {
    for (weight, from, to) in [(2.0, 20.0, 110.0), (10.0, 5.0, 130.0), (0.0, 60.0, 65.0)] {
        let mut lab = create("weight-curl")?;
        lab.set("weight", weight)?;
        lab.set("from", from)?;
        lab.set("to", to)?;
        let assets = lab.assets();
        let mut last = view_of(lab.as_ref());
        let state = format!("{weight} kg from {from}° to {to}°");
        check_view(lab.as_ref(), &assets, &state)?;
        check_fill(lab.as_ref(), &assets, &state)?;
        // The same things are named for the whole run: the four most active
        // muscles and the elbow's angle. The viewers set them in order of
        // height (see `check_callouts`).
        let named = |frame: &Frame| -> Vec<String> {
            labels(frame)
                .iter()
                .filter(|text| !text.ends_with(" kg"))
                .filter_map(|text| text.rsplit_once(' ').map(|(name, _)| name.to_owned()))
                .collect()
        };
        let first = named(&lab.frame());
        assert!(first.contains(&"elbow".to_owned()), "{first:?}");
        assert!(first.len() >= 2 && first.len() <= 5, "{first:?}");
        for _ in 0..30 {
            lab.advance(0.05)?;
            check_view(lab.as_ref(), &assets, &state)?;
            check_fill(lab.as_ref(), &assets, &state)?;
            assert_eq!(named(&lab.frame()), first, "{state}");
            // The view is fitted to each pose in turn. Even at the fastest
            // point of the move it changes so little in a twentieth of a
            // second that the viewers' glide shows it as following.
            let now = view_of(lab.as_ref());
            let size = now.extent[1];
            let moved = (Vector3::from(now.target) - Vector3::from(last.target)).norm();
            assert!(
                moved < 0.1 * size,
                "{state}: the view's middle moved {moved:.3} m"
            );
            assert!(
                (size / last.extent[1] - 1.0).abs() < 0.1,
                "{state}: the view went from {:.3} m to {size:.3} m",
                last.extent[1]
            );
            last = now;
        }
    }
    Ok(())
}

#[test]
fn elbow_strength_labels_stay_apart_at_every_angle_of_the_chapter() -> TestResult {
    // In the book's view and the desktop's the chart has its names in a
    // column beside the bars; in a phone's, each bar its name and value
    // above it, in a view up to twice as tall as it is wide. Every label is
    // in view and apart from the others at every angle the chapter visits,
    // at the measured men's size, the model's own and the extremes of the
    // stature slider, where the small figure of the arm is largest.
    let mut lab = create("elbow-strength")?;
    let assets = lab.assets();
    let wide = [[460.0, 438.0], [700.0, 420.0]];
    for width in [700.0, 460.0].into_iter().chain(PHONE_VIEW_WIDTHS) {
        lab.set_view_width(width);
        let camera = view_of(lab.as_ref());
        let sizes = if width >= 400.0 {
            wide.to_vec()
        } else {
            vec![phone_view(&camera, width)]
        };
        for (mass, stature) in [(81.5, 1.801), (65.0, 1.72), (110.0, 2.0), (45.0, 1.5)] {
            lab.set("mass", mass)?;
            lab.set("stature", stature)?;
            for angle in [15.0, 40.0, 65.0, 90.0, 110.0] {
                lab.set("elbow", angle)?;
                let state = format!("{width} px wide, {stature} m, {mass} kg, elbow at {angle}°");
                check_view_in(lab.as_ref(), &assets, &state, &sizes)?;
            }
        }
    }
    Ok(())
}

/// The numbers a chapter quotes from a lab's runs, each set beside what the
/// lab shows, rounded to the digits quoted. Every number is printed, and
/// every one that differs is reported together.
#[derive(Default)]
struct Quotes {
    differ: Vec<String>,
}

impl Quotes {
    fn check(&mut self, what: &str, found: f64, quoted: f64, decimals: usize) {
        let finer = decimals + 2;
        println!("{what}: {found:.finer$} (quoted {quoted:.decimals$})");
        let (found, said) = (
            format!("{found:.decimals$}"),
            format!("{quoted:.decimals$}"),
        );
        if found != said {
            self.differ.push(format!("{what}: {found} against {said}"));
        }
    }

    fn result(self) -> TestResult {
        if self.differ.is_empty() {
            Ok(())
        } else {
            Err(self.differ.join("; ").into())
        }
    }
}

/// The activation curve of one muscle in the `activation` plot.
fn activation_of<'a>(frame: &'a Frame, muscle: &str) -> Result<&'a Series, Failure> {
    plot(frame, "activation")?
        .series
        .iter()
        .find(|series| series.label == muscle)
        .ok_or_else(|| format!("`{muscle}` is not plotted").into())
}

/// The largest value of a curve from `from` to `to` seconds.
fn peak(series: &Series, from: f64, to: f64) -> f64 {
    series
        .points
        .iter()
        .filter(|point| point[0] >= from - 1e-9 && point[0] <= to + 1e-9)
        .map(|point| point[1])
        .fold(f64::NEG_INFINITY, f64::max)
}

/// The value of a curve at its first and at its last point.
fn ends(series: &Series) -> Result<(f64, f64), Failure> {
    match (series.points.first(), series.points.last()) {
        (Some(first), Some(last)) => Ok((first[1], last[1])),
        _ => Err(format!("`{}` has no points", series.label).into()),
    }
}

/// Runs a lab to its end and prints how far the arm strayed from its
/// target motion and how far from its target it ended.
fn reported_run(lab: &mut dyn Lab) -> Result<Frame, Failure> {
    let end = run_to_the_end(lab)?;
    println!(
        "{}: strayed {:.4}° at most, ended {:.4}° from the target",
        lab.describe().name,
        readout(&end, "Largest distance from the target so far")?,
        readout(&end, "Elbow angle")? - readout(&end, "Target angle")?
    );
    Ok(end)
}

#[test]
fn weight_curl_gives_the_numbers_its_chapter_quotes() -> TestResult {
    // The steps of "Try it: raising a weight" in "Stage 3: the whole arm in
    // one dimension", run as a reader runs them.
    let mut quotes = Quotes::default();
    let mut lab = create("weight-curl")?;

    // Steps 1 to 3: the worked example.
    let end = reported_run(lab.as_mut())?;
    quotes.check(
        "weight raised, m",
        readout(&end, "Weight raised by")?,
        0.383,
        3,
    );
    quotes.check(
        "elbow at the end, °",
        readout(&end, "Elbow angle")?,
        110.0,
        1,
    );
    let strayed = readout(&end, "Largest distance from the target so far")?;
    quotes.check("largest distance from the target, °", strayed, 0.01, 2);
    quotes.check("height, J", readout(&end, "Gained as height")?, 10.54, 2);
    let work = readout(&end, "Work done by the active fibres")?;
    quotes.check("fibre work, J", work, 9.51, 2);
    let stretch = readout(&end, "Gained as stretch of fibres and tendons")?;
    quotes.check("stretch, J", stretch, -1.74, 2);
    let gained = readout(&end, "Energy gained by the arm and the weight")?;
    quotes.check("energy gained, J", gained, 8.80, 2);
    let lost = readout(&end, "Energy lost to joint damping")?;
    quotes.check("damping loss, J", lost, 0.71, 2);
    // The account, by the section "Check: the energy account".
    assert!(
        (work - gained - lost).abs() < 1e-5,
        "{}",
        work - gained - lost
    );
    let biceps = activation_of(&end, "biceps long")?;
    let brachioradialis = activation_of(&end, "brachioradialis")?;
    let brachialis = activation_of(&end, "brachialis")?;
    let (biceps_start, biceps_end) = ends(biceps)?;
    quotes.check("biceps long at 20°", biceps_start, 0.12, 2);
    for series in &plot(&end, "activation")?.series {
        if series.label != "biceps long" {
            assert!(ends(series)?.0 < biceps_start, "{}", series.label);
        }
    }
    quotes.check("biceps long in the lift", peak(biceps, 0.0, 1.0), 0.29, 2);
    let radial = peak(brachioradialis, 0.0, 1.0);
    quotes.check("brachioradialis in the lift", radial, 0.28, 2);
    quotes.check("brachioradialis at 110°", ends(brachioradialis)?.1, 0.28, 2);
    quotes.check("brachialis at 110°", ends(brachialis)?.1, 0.22, 2);
    quotes.check("biceps long at 110°", biceps_end, 0.09, 2);

    // Step 4: no weight.
    lab.set("weight", 0.0)?;
    let end = reported_run(lab.as_mut())?;
    let work = readout(&end, "Work done by the active fibres")?;
    quotes.check("no weight: fibre work, J", work, 2.00, 2);
    let height = readout(&end, "Gained as height")?;
    quotes.check("no weight: height, J", height, 3.04, 2);
    let stretch = readout(&end, "Gained as stretch of fibres and tendons")?;
    quotes.check("no weight: stretch, J", stretch, -1.74, 2);
    let lost = readout(&end, "Energy lost to joint damping")?;
    quotes.check("no weight: damping loss, J", lost, 0.70, 2);

    // Step 5: faster.
    lab.set("weight", 2.0)?;
    lab.set("duration", 0.5)?;
    let end = reported_run(lab.as_mut())?;
    let work = readout(&end, "Work done by the active fibres")?;
    quotes.check("fast: fibre work, J", work, 10.22, 2);
    let lost = readout(&end, "Energy lost to joint damping")?;
    quotes.check("fast: damping loss, J", lost, 1.42, 2);
    let strayed = readout(&end, "Largest distance from the target so far")?;
    quotes.check("fast: largest distance, °", strayed, 0.16, 2);
    let biceps = peak(activation_of(&end, "biceps long")?, 0.0, 1.0);
    quotes.check("fast: biceps long", biceps, 0.71, 2);

    // Step 6: stretching tendons.
    lab.set("duration", 1.0)?;
    choose(lab.as_mut(), "tendon", "stretching")?;
    let end = reported_run(lab.as_mut())?;
    let strayed = readout(&end, "Largest distance from the target so far")?;
    quotes.check("stretching: largest distance, °", strayed, 0.06, 2);
    let work = readout(&end, "Work done by the active fibres")?;
    quotes.check("stretching: fibre work, J", work, 9.61, 2);
    let gained = readout(&end, "Energy gained by the arm and the weight")?;
    quotes.check("stretching: energy gained, J", gained, 8.91, 2);

    // Step 7: the limit.
    choose(lab.as_mut(), "tendon", "rigid")?;
    lab.set("weight", 10.0)?;
    let end = reported_run(lab.as_mut())?;
    let work = readout(&end, "Work done by the active fibres")?;
    quotes.check("10 kg: fibre work, J", work, 39.52, 2);
    // The long head of biceps is fully on for a third of the lift, and
    // brachioradialis for most of the hold, to its end.
    let full = |series: &Series, from: f64, to: f64| -> f64 {
        series
            .points
            .windows(2)
            .filter(|pair| pair[0][0] >= from - 1e-9 && pair[1][0] <= to + 1e-9)
            .filter(|pair| pair[0][1] > 0.999 && pair[1][1] > 0.999)
            .map(|pair| pair[1][0] - pair[0][0])
            .sum()
    };
    let biceps = full(activation_of(&end, "biceps long")?, 0.0, 1.0);
    println!("10 kg: biceps long fully on for {biceps:.3} s of the lift");
    assert!((biceps - 1.0 / 3.0).abs() < 0.05, "{biceps} s");
    let held = full(activation_of(&end, "brachioradialis")?, 1.0, 1.5);
    println!("10 kg: brachioradialis fully on for {held:.3} s of the hold");
    assert!(held > 0.4, "{held} s");
    let (_, last) = ends(activation_of(&end, "brachioradialis")?)?;
    assert!(last > 0.999, "{last}");
    lab.set("duration", 0.5)?;
    let end = reported_run(lab.as_mut())?;
    println!("10 kg in 0.5 s: {}", end.notice);
    assert!(end.time < 0.1, "stopped at {}", end.time);
    assert!(end.notice.contains("fall 9.0 N·m short"), "{}", end.notice);
    quotes.result()
}

#[test]
fn weight_curl_with_stretching_tendons_follows_the_same_motion() -> TestResult {
    let mut lab = create("weight-curl")?;
    let rigid = run_to_the_end(lab.as_mut())?;
    lab.set("tendon", 1.0)?;
    assert_eq!(
        lab.frame().time,
        0.0,
        "changing the tendons restarts the run"
    );
    let end = reported_run(lab.as_mut())?;
    assert!((end.time - 1.5).abs() < 1e-9, "{}", end.notice);
    assert!((readout(&end, "Elbow angle")? - 110.0).abs() < 0.5);
    assert!(readout(&end, "Largest distance from the target so far")? < 2.0);
    let work = readout(&end, "Work done by the active fibres")?;
    let gained = readout(&end, "Energy gained by the arm and the weight")?;
    let lost = readout(&end, "Energy lost to joint damping")?;
    // The implicit integrator works to a tolerance of 1e-5, so the account
    // closes less tightly than with the fixed step, though still to a
    // thousandth of the work.
    assert!(
        (work - gained - lost).abs() < 1e-3 * work,
        "work {work} J, gained {gained} J, lost {lost} J"
    );
    // The weight ends at the same height, so much the same energy is gained;
    // stretched tendons hold a little more.
    let rigid_gained = readout(&rigid, "Energy gained by the arm and the weight")?;
    assert!((gained - rigid_gained).abs() < 0.05 * rigid_gained);
    Ok(())
}

#[test]
fn weight_curl_ends_with_a_reason_in_every_corner_of_its_controls() -> TestResult {
    let mut lab = create("weight-curl")?;
    let limits: Vec<(String, f64, f64)> = lab
        .describe()
        .controls
        .iter()
        .filter_map(|control| match control.kind {
            ControlKind::Range { min, max, .. } => Some((control.name.clone(), min, max)),
            ControlKind::Choice { .. } => None,
        })
        .collect();
    assert_eq!(limits.len(), 4);
    for corner in 0..(1 << limits.len()) {
        let mut wanted = HashMap::new();
        for (bit, (name, low, high)) in limits.iter().enumerate() {
            let value = if corner >> bit & 1 == 0 { *low } else { *high };
            lab.set(name, value)?;
            wanted.insert(name.as_str(), value);
        }
        let end = run_to_the_end(lab.as_mut())?;
        let describe = format!("{wanted:?}");
        assert!(
            !end.notice.is_empty(),
            "{describe}: stopped without a reason"
        );
        assert!(
            end.readouts.iter().all(|readout| readout.value.is_finite()),
            "{describe}"
        );
        let full_time = wanted["duration"] + 0.5;
        if end.notice.contains("Reset") {
            // The run reached its end: the elbow is where it was sent.
            assert!((end.time - full_time).abs() < 1e-9, "{describe}");
            assert!(
                (readout(&end, "Elbow angle")? - wanted["to"]).abs() < 1.0,
                "{describe}: ended at {}°",
                readout(&end, "Elbow angle")?
            );
        } else {
            // It stopped early, and says that the muscles were not strong enough.
            assert!(end.time < full_time, "{describe}");
            assert!(end.notice.contains("cannot supply"), "{}", end.notice);
        }
    }
    Ok(())
}
