//! What a viewer would show of a lab's scene, worked out without a viewer:
//! where each point appears in a view of a given size, and where and how
//! large each label is drawn. Shared by the tests of labs whose layout is
//! checked in views of several sizes.

// Each test file uses some of these helpers and not others.
#![allow(dead_code)]

use biomech_labs::view::{lay_out_callouts, CalloutBox, Camera, Frame, Item, MeshAsset};
use biomech_labs::Lab;
use nalgebra::{Rotation3, Unit, Vector3};

pub type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Vertical field of view of both viewers, in degrees.
pub const FIELD_OF_VIEW: f64 = biomech_labs::view::FIELD_OF_VIEW_DEGREES;
/// A label's text in a viewer: the browser draws it at 0.8 of the page's
/// 16 px text with a line 1.5 times that high and 0.3 of it as padding at
/// each end. A letter of such text is rather less than 0.6 of its size wide;
/// that is taken here, so that labels are judged a little wider than they are.
pub const LABEL_TEXT: f64 = 0.8 * 16.0;
pub const LABEL_HEIGHT: f64 = 1.5 * LABEL_TEXT;
pub const LETTER_WIDTH: f64 = 0.6 * LABEL_TEXT;
pub const LABEL_PADDING: f64 = 0.3 * LABEL_TEXT;
/// The width of a letter of label text as the viewers draw it, on average
/// over a label: some 5.3 pixels in the browser and 5.6 on the desktop
/// (measured on "fixed to the trunk", a label since reworded). 0.46 of the text size is taken, a
/// little more, to judge whether a column of labels has room beside the arm.
pub const TYPICAL_LETTER_WIDTH: f64 = 0.46 * LABEL_TEXT;

/// Where a viewer whose view is `aspect` times as wide as it is high shows a
/// point: across and up the view, each from -1 to 1. This is the camera both
/// viewers build from a lab's `Camera`: it looks at the target from the
/// given direction, from the distance at which the extent just fits.
pub fn on_screen(camera: &Camera, aspect: f64, at: &Vector3<f64>) -> [f64; 2] {
    seen(camera, aspect, at).0
}

/// [`on_screen`], and how far in front of the camera the point is, in
/// metres: not in front at all when it is zero or less.
pub fn seen(camera: &Camera, aspect: f64, at: &Vector3<f64>) -> ([f64; 2], f64) {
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
pub fn in_pixels(
    camera: &Camera,
    [width, height]: [f64; 2],
    at: &Vector3<f64>,
) -> Option<[f64; 2]> {
    let ([across, up], depth) = seen(camera, width / height, at);
    (depth > 0.0).then(|| [(across + 1.0) / 2.0 * width, (1.0 - up) / 2.0 * height])
}

/// The view a lab asks for now: its own, or else its description's.
pub fn view_of(lab: &dyn Lab) -> Camera {
    lab.view().unwrap_or_else(|| lab.describe().camera)
}

/// Every point of a frame's scene that a viewer draws: the ends of bars and
/// lines, the far sides of balls, the anchors of labels and every corner of
/// every placed surface.
pub fn drawn_points(frame: &Frame, assets: &[MeshAsset]) -> Vec<Vector3<f64>> {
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
pub struct ShownLabel {
    pub text: String,
    /// Left, top, right and bottom edges.
    pub edges: [f64; 4],
}

/// How large a viewer draws a label with this text, in pixels, if its
/// letters are `letter` pixels wide.
pub fn label_size(text: &str, letter: f64) -> [f64; 2] {
    [
        text.chars().count() as f64 * letter + 2.0 * LABEL_PADDING,
        LABEL_HEIGHT,
    ]
}

/// The labels a frame anchors in the scene as a viewer `width` by `height`
/// pixels shows them: each centred on where its anchor appears, then moved
/// the least distance that keeps it inside the view with a margin of two
/// pixels. Labels come from label items and from the arc of an angle.
pub fn anchored_labels(
    frame: &Frame,
    camera: &Camera,
    [width, height]: [f64; 2],
) -> Vec<ShownLabel> {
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
pub fn callout_labels(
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
pub fn bounding_box(points: &[[f64; 2]]) -> Option<[f64; 4]> {
    let first = points.first()?;
    Some(points.iter().fold(
        [first[0], first[1], first[0], first[1]],
        |[left, top, right, bottom], [x, y]| {
            [left.min(*x), top.min(*y), right.max(*x), bottom.max(*y)]
        },
    ))
}

/// Whether two rectangles, given as left, top, right and bottom edges, overlap.
pub fn overlap(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Every label of a frame as a viewer of this size shows it, each judged a
/// little wider than it is (see [`LETTER_WIDTH`]).
pub fn shown_labels(frame: &Frame, camera: &Camera, size: [f64; 2]) -> Vec<ShownLabel> {
    let mut shown = anchored_labels(frame, camera, size);
    for (labels, _) in callout_labels(frame, camera, size, LETTER_WIDTH) {
        shown.extend(labels);
    }
    shown
}

/// The first two labels of a frame that would be drawn over one another in
/// a view of this size, if any are.
pub fn overlapping_labels(frame: &Frame, camera: &Camera, size: [f64; 2]) -> Option<String> {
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

/// Checks one state of a lab in views of the given sizes, in pixels:
/// every point drawn, as [`drawn_points`] lists them, lies inside the view
/// the lab asks for with room to spare, and no two labels are drawn over
/// one another.
pub fn check_view_in(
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

/// The widths, in CSS pixels, of a lab's 3D view on phones, from the
/// narrowest the book allows to the widest: each narrower than the 400
/// pixels below which the labs with a narrow layout use it.
pub const PHONE_VIEW_WIDTHS: [f64; 4] = [266.0, 300.0, 340.0, 390.0];

/// The size of a phone's view, `width` pixels wide, of a lab asking for
/// `camera`: as tall as `viewShape` in book/src/labs/lab.js makes it, at
/// most twice as tall as it is wide.
pub fn phone_view(camera: &Camera, width: f64) -> [f64; 2] {
    let shape = (camera.extent[0] / camera.extent[1]).clamp(0.5, 2.4);
    [width, width / shape]
}

/// The labels of a frame's label items as a viewer `width` by `height`
/// pixels shows them if their letters are `letter` pixels wide, each
/// centred on where its anchor appears and not moved into the view, so
/// that a label that does not fit is seen to reach past the edge. Labels
/// whose anchors are behind the camera are left out.
pub fn label_items(frame: &Frame, camera: &Camera, size: [f64; 2], letter: f64) -> Vec<ShownLabel> {
    frame
        .scene
        .iter()
        .filter_map(|item| match item {
            Item::Label { at, text } => {
                let [x, y] = in_pixels(camera, size, &Vector3::from(*at))?;
                let [width, height] = label_size(text, letter);
                Some(ShownLabel {
                    text: text.clone(),
                    edges: [
                        x - width / 2.0,
                        y - height / 2.0,
                        x + width / 2.0,
                        y + height / 2.0,
                    ],
                })
            }
            _ => None,
        })
        .collect()
}

/// A ruler's number as the viewers write it: its value to three decimals
/// at most, without trailing zeros, then its unit.
fn ruler_number(value: f64, unit: &str) -> String {
    let fixed = format!("{value:.3}");
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    let number = if trimmed == "-0" { "0" } else { trimmed };
    format!("{number} {unit}").trim().to_owned()
}

/// The numbers of a frame's rulers as a viewer `width` by `height` pixels
/// shows them, looking with `camera`, if their letters are `letter` pixels
/// wide, by the rule stated on [`Item::Ruler`]: each anchored 5 % of its
/// ruler's length from the ruler, across it, then moved sideways on screen
/// by the level share of the tick direction times half its width.
/// `azimuth` is that of the lab's own camera, which fixes the tick
/// direction however the view is turned.
pub fn ruler_labels(
    frame: &Frame,
    camera: &Camera,
    azimuth: f64,
    size: [f64; 2],
    letter: f64,
) -> Vec<ShownLabel> {
    let angle = azimuth.to_radians();
    let sight = Vector3::new(-angle.sin(), 0.0, -angle.cos());
    let up = Vector3::y();
    let mut shown = Vec::new();
    for item in &frame.scene {
        let Item::Ruler {
            from,
            to,
            ticks,
            major,
            value_from,
            value_to,
            unit,
        } = item
        else {
            continue;
        };
        let (start, end) = (Vector3::from(*from), Vector3::from(*to));
        let along = end - start;
        let length = along.norm();
        let mut across = along.cross(&sight);
        if across.norm() <= 1e-6 * length {
            across = up;
        } else {
            across = across.normalize();
            if across.y.abs() > 1e-6 {
                across *= across.y.signum();
            } else if across.dot(&sight.cross(&up)) < 0.0 {
                across = -across;
            }
        }
        let share = (1.0 - across.y * across.y).max(0.0).sqrt();
        for tick in 0..=*ticks {
            if *major == 0 || tick % major != 0 {
                continue;
            }
            let part = f64::from(tick) / f64::from(*ticks);
            let point = start + along * part;
            let text = ruler_number(value_from + (value_to - value_from) * part, unit);
            let anchor = point - across * (0.05 * length);
            let (Some([x, y]), Some([px, py])) = (
                in_pixels(camera, size, &anchor),
                in_pixels(camera, size, &point),
            ) else {
                continue;
            };
            let [width, height] = label_size(&text, letter);
            let distance = (x - px).hypot(y - py);
            let aside = if share > 0.0 && distance >= 1.0 {
                share * (x - px) / distance * width / 2.0
            } else {
                0.0
            };
            let x = x + aside;
            shown.push(ShownLabel {
                text,
                edges: [
                    x - width / 2.0,
                    y - height / 2.0,
                    x + width / 2.0,
                    y + height / 2.0,
                ],
            });
        }
    }
    shown
}

/// The smallest convex polygon round `points`, its corners in turn.
pub fn convex_hull(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let turn = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut hull: Vec<[f64; 2]> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        let points: Box<dyn Iterator<Item = &[f64; 2]>> = if pass == 0 {
            Box::new(sorted.iter())
        } else {
            Box::new(sorted.iter().rev())
        };
        for point in points {
            while hull.len() >= start + 2
                && turn(hull[hull.len() - 2], hull[hull.len() - 1], *point) <= 0.0
            {
                hull.pop();
            }
            hull.push(*point);
        }
        hull.pop();
    }
    hull
}

/// Whether a rectangle, given as left, top, right and bottom edges, and a
/// convex polygon overlap: whether no line along a side of either parts
/// them.
pub fn overlaps_polygon(rectangle: [f64; 4], polygon: &[[f64; 2]]) -> bool {
    let [left, top, right, bottom] = rectangle;
    let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
    let mut directions = vec![[1.0, 0.0], [0.0, 1.0]];
    for (index, a) in polygon.iter().enumerate() {
        let b = polygon[(index + 1) % polygon.len()];
        directions.push([b[1] - a[1], a[0] - b[0]]);
    }
    directions.iter().all(|direction| {
        let span = |points: &[[f64; 2]]| {
            points
                .iter()
                .map(|p| p[0] * direction[0] + p[1] * direction[1])
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
                    (low.min(value), high.max(value))
                })
        };
        let (a, b) = (span(&corners), span(polygon));
        a.0 < b.1 && b.0 < a.1
    })
}

/// Checks that each of `labels` lies inside a view `width` by `height`
/// pixels, two pixels from its edges, as the viewers keep a label, and
/// that no two of them overlap.
pub fn check_labels_fit(
    labels: &[ShownLabel],
    [width, height]: [f64; 2],
    state: &str,
) -> TestResult {
    for (index, label) in labels.iter().enumerate() {
        let [left, top, right, bottom] = label.edges;
        if left < 2.0 || top < 2.0 || right > width - 2.0 || bottom > height - 2.0 {
            return Err(format!(
                "{state}: `{}` reaches from {left:.0} to {right:.0} pixels across and {top:.0} \
                 to {bottom:.0} down, outside a view of {width} by {height} pixels",
                label.text
            )
            .into());
        }
        for other in labels.iter().skip(index + 1) {
            if overlap(label.edges, other.edges) {
                return Err(format!(
                    "{state}: `{}` and `{}` overlap in a view of {width} by {height} pixels",
                    label.text, other.text
                )
                .into());
            }
        }
    }
    Ok(())
}
