//! Renderer-independent description of a lab's interface and current picture.
//!
//! Lengths are metres, time is seconds. The world frame is right-handed with
//! +y up. Colours are named by role so each front end can apply its own theme.

use serde::Serialize;

/// Static description of a lab.
#[derive(Clone, Debug, Serialize)]
pub struct Description {
    pub name: String,
    pub title: String,
    /// One or two sentences: what the model is and what it leaves out.
    pub summary: String,
    pub controls: Vec<Control>,
    pub plots: Vec<PlotSpec>,
    /// Published sources for the lab's parameters and reference values.
    pub sources: Vec<Source>,
    pub camera: Camera,
    /// Suggested simulated seconds per rendered frame at normal speed.
    pub frame_seconds: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Control {
    pub name: String,
    pub label: String,
    pub unit: String,
    pub kind: ControlKind,
    pub default: f64,
    /// True when changing this control restarts the experiment from its initial state.
    pub restarts: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ControlKind {
    Range {
        min: f64,
        max: f64,
        step: f64,
    },
    /// The value is the index of the chosen option.
    Choice {
        options: Vec<String>,
    },
}

#[derive(Clone, Debug, Serialize)]
pub struct PlotSpec {
    pub name: String,
    pub title: String,
    pub x_label: String,
    pub y_label: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Source {
    /// Identifier resolved in the book's source list.
    pub id: String,
    /// What the lab takes from this source.
    pub used_for: String,
}

/// Vertical field of view, in degrees, of the perspective camera with which
/// both viewers draw a scene. A lab that fits its own view
/// ([`crate::Lab::view`]) needs it to allow for what lies nearer the camera
/// than the target, which looks larger.
pub const FIELD_OF_VIEW_DEGREES: f64 = 32.0;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Camera {
    /// The point the camera looks at.
    pub target: [f64; 3],
    /// Width and height, in metres, of the region around the target that must
    /// stay in view. The viewer picks the distance that fits both.
    pub extent: [f64; 2],
    /// Viewing direction angles in degrees: rotation about +y, then elevation.
    pub azimuth: f64,
    pub elevation: f64,
}

/// A triangle surface that a lab places in its scene by name.
///
/// A lab lists its assets once ([`crate::Lab::assets`]). Each frame then says
/// only where every asset is ([`Item::Asset`]), so a rigid surface such as a
/// bone reaches the viewer once however long the lab runs. A surface that
/// changes shape is sent whole in every frame instead, as an [`Item::Mesh`].
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MeshAsset {
    /// The name scene items refer to; unique within a lab.
    pub name: String,
    /// Corner positions in the asset's own frame, in metres.
    pub vertices: Vec<[f64; 3]>,
    /// Corner indices of each triangle.
    pub triangles: Vec<[u32; 3]>,
}

/// Why a [`MeshAsset`] cannot be drawn.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AssetError {
    #[error("an asset has no name")]
    Unnamed,
    #[error("asset `{0}` has no vertices or no triangles")]
    Empty(String),
    #[error("asset `{0}` has a vertex that is not a finite position")]
    NotFinite(String),
    #[error(
        "asset `{name}`: a triangle refers to vertex {index}, but there are {vertices} vertices"
    )]
    IndexOutOfRange {
        name: String,
        index: u32,
        vertices: usize,
    },
}

impl MeshAsset {
    /// Checks that the asset is a drawable surface: named, not empty, every
    /// position finite and every triangle corner an existing vertex.
    pub fn validate(&self) -> Result<(), AssetError> {
        if self.name.is_empty() {
            return Err(AssetError::Unnamed);
        }
        if self.vertices.is_empty() || self.triangles.is_empty() {
            return Err(AssetError::Empty(self.name.clone()));
        }
        if self
            .vertices
            .iter()
            .flatten()
            .any(|value| !value.is_finite())
        {
            return Err(AssetError::NotFinite(self.name.clone()));
        }
        let count = self.vertices.len();
        match self
            .triangles
            .iter()
            .flatten()
            .find(|index| **index as usize >= count)
        {
            Some(index) => Err(AssetError::IndexOutOfRange {
                name: self.name.clone(),
                index: *index,
                vertices: count,
            }),
            None => Ok(()),
        }
    }
}

/// Everything that changes as a lab runs.
#[derive(Clone, Debug, Serialize)]
pub struct Frame {
    pub time: f64,
    pub readouts: Vec<Readout>,
    pub scene: Vec<Item>,
    pub plots: Vec<PlotData>,
    /// A sentence when the model has stopped or left its valid range; otherwise empty.
    pub notice: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Readout {
    pub label: String,
    pub value: f64,
    pub unit: String,
}

/// What a scene item represents; front ends map roles to colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Bone,
    Muscle,
    Tendon,
    Ligament,
    Cartilage,
    Load,
    Force,
    Velocity,
    Reference,
    Guide,
    Accent,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Item {
    Sphere {
        center: [f64; 3],
        radius: f64,
        role: Role,
    },
    /// A round bar between two points.
    Capsule {
        from: [f64; 3],
        to: [f64; 3],
        radius: f64,
        role: Role,
    },
    /// A thin polyline.
    Line { points: Vec<[f64; 3]>, role: Role },
    /// A vector drawn from `from` to `to`, with an optional text label at its tip.
    Arrow {
        from: [f64; 3],
        to: [f64; 3],
        role: Role,
        label: String,
    },
    /// A rectangular block; `axes[i]` is the world direction of the block's local axis `i`.
    Box {
        center: [f64; 3],
        half_extents: [f64; 3],
        axes: [[f64; 3]; 3],
        role: Role,
    },
    /// A triangle surface given by its corners and index triples.
    Mesh {
        vertices: Vec<[f64; 3]>,
        triangles: Vec<[u32; 3]>,
        role: Role,
    },
    /// A triangle surface coloured vertex by vertex: a field such as a
    /// stress drawn on it. `colours` holds one sRGB colour (each component
    /// 0 to 1) per vertex, already taken through the lab's colour scale
    /// ([`ColourMap::colour`]); a viewer blends it across each triangle and
    /// lights it as any surface. The scale itself is shown by an
    /// [`Item::Legend`].
    Field {
        vertices: Vec<[f64; 3]>,
        triangles: Vec<[u32; 3]>,
        colours: Vec<[f64; 3]>,
    },
    /// The key to the colours of the [`Item::Field`] surfaces: a bar running
    /// from `min` at its foot to `max` at its head through `colours` (sRGB,
    /// evenly spaced), with the two ends and the middle labelled in `unit`,
    /// and `title` above it. Viewers draw it at the right-hand edge of the
    /// view, fixed on screen.
    Legend {
        title: String,
        unit: String,
        min: f64,
        max: f64,
        colours: Vec<[f64; 3]>,
    },
    /// A surface from the lab's asset list ([`MeshAsset`]), moved as a rigid
    /// body: the asset's origin is at `origin`, and `axes[i]` is the world
    /// direction (a unit vector) of the asset's local axis `i`. `scale`
    /// enlarges the surface about its origin; 1 draws it at its own size.
    Asset {
        name: String,
        origin: [f64; 3],
        axes: [[f64; 3]; 3],
        scale: f64,
        role: Role,
    },
    /// Text anchored at a point in the scene.
    Label { at: [f64; 3], text: String },
    /// Labels that name points of a drawing, set beside the drawing on
    /// screen rather than at a place fixed in the scene, each with a thin
    /// line (a leader) to the point it names.
    ///
    /// Any place fixed in the scene lies over the drawing when it is seen
    /// from some direction, so both viewers lay these labels out afresh, in
    /// pixels, every time they draw, by [`lay_out_callouts`]:
    ///
    /// 1. The drawing's box is the smallest upright rectangle on screen
    ///    round the points of `clear_of` that are in front of the camera
    ///    (round the named points if there are none), cut to the view.
    /// 2. The labels go in one column on the side of that box, left or
    ///    right, with more room between the box and the edge of the view; on
    ///    equal room, on the left. Each label ends [`CALLOUT_CLEARANCE`]
    ///    pixels from the box, so that the column's inner edge is straight,
    ///    but is moved inwards as far as needed to keep
    ///    [`CALLOUT_MARGIN`] pixels from the edge of the view. Only when the
    ///    room is narrower than a label does that label reach over the box.
    /// 3. Down the column, the labels are in the order in which the points
    ///    they name appear from top to bottom; labels whose points are level
    ///    keep the order given here. Each is level with its point when the
    ///    others allow, is moved down just enough to stay [`CALLOUT_GAP`]
    ///    pixels below the label above it, and the column is then moved up
    ///    as far as needed to end [`CALLOUT_MARGIN`] pixels above the foot of
    ///    the view, and down again, should that take its top out of the view,
    ///    to start that far below the top.
    /// 4. A leader runs from the middle of the label's inner edge, the edge
    ///    facing the box, to where its point appears. A label whose point is
    ///    behind the camera is not drawn.
    ///
    /// So the labels never cover what `clear_of` marks out while the view
    /// has room beside it for them, whichever way the view is turned; and
    /// their leaders cross one another only where the drawing makes them.
    /// A lab whose view is fitted to the drawing ([`crate::Lab::view`])
    /// keeps a strip beside it, as seen from its own direction, wide enough
    /// for the column.
    Callouts {
        labels: Vec<Callout>,
        /// Points that mark out what the labels must not cover, such as the
        /// corners of boxes round the surfaces drawn and the ends of the
        /// bars. A drawing that lies within the space these points enclose
        /// lies within their box on screen from every direction.
        clear_of: Vec<[f64; 3]>,
    },
    /// A ruler along one segment with `ticks` equal divisions. Every `major`-th
    /// tick is longer and labelled with its value, which runs linearly from
    /// `value_from` at `from` to `value_to` at `to`, in `unit`.
    ///
    /// Ticks and numbers lie across the ruler, in a direction fixed in the
    /// scene that both viewers find by one rule. Let `sight` be the
    /// horizontal direction in which the lab's own camera looks (its
    /// [`Camera::azimuth`], from the description or from
    /// [`crate::Lab::view`]); turning the view does not change it. The tick
    /// direction is the unit vector square to both the ruler and `sight`,
    /// taken to point up, or, when it is level (an upright ruler), to the
    /// right as the lab's camera sees it. Each tick is centred on the ruler
    /// along that direction, and each number is anchored 5 % of the ruler's
    /// length from the ruler on the other side. On screen the viewers then
    /// move the number sideways, away from the ruler, by the level share of
    /// the tick direction times half the number's width.
    ///
    /// So a level ruler, whichever way it runs and from whichever side it is
    /// seen, has upright ticks and its numbers centred below them. An upright
    /// ruler has level ticks that face the lab's camera and its numbers on
    /// the left, each level with its tick and ending at its anchor. A slanted
    /// ruler has its ticks square to it and its numbers on its lower side. A
    /// ruler that points straight toward or away from the lab's camera has no
    /// direction square to both; its ticks stand upright and its numbers sit
    /// below, as for a level ruler.
    Ruler {
        from: [f64; 3],
        to: [f64; 3],
        ticks: u32,
        major: u32,
        value_from: f64,
        value_to: f64,
        unit: String,
    },
    /// A circular arc showing an angle about `center`, starting along `start`
    /// and sweeping `angle` radians about `axis`.
    Arc {
        center: [f64; 3],
        start: [f64; 3],
        axis: [f64; 3],
        angle: f64,
        radius: f64,
        label: String,
    },
}

/// A colour scale for fields drawn on surfaces ([`Item::Field`]). Both are
/// perceptually uniform (equal steps of value look like equal steps of
/// colour) and readable with the common forms of colour blindness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourMap {
    /// Dark blue through green to yellow, for quantities of one sign:
    /// matplotlib's *viridis* (van der Walt & Smith 2015), sampled at nine
    /// points and interpolated.
    Viridis,
    /// Blue through grey to red, centred on zero, for quantities of both
    /// signs: Moreland's (2009) cool–warm diverging map, sampled at nine
    /// points and interpolated.
    CoolWarm,
}

/// sRGB samples of the colour maps at nine evenly spaced points.
const VIRIDIS: [u32; 9] = [
    0x440154, 0x472d7b, 0x3b528b, 0x2c728e, 0x21918c, 0x28ae80, 0x5ec962, 0xaddc30, 0xfde725,
];
const COOL_WARM: [u32; 9] = [
    0x3b4cc0, 0x6282ea, 0x8db0fe, 0xb8d0f9, 0xdddcdc, 0xf5c4ad, 0xf49a7b, 0xde604d, 0xb40426,
];

impl ColourMap {
    /// The colour at `t` from 0 (the scale's foot) to 1 (its head), sRGB
    /// components from 0 to 1. Values outside are held at the ends; a value
    /// that is not a number takes the middle.
    pub fn colour(self, t: f64) -> [f64; 3] {
        let table = match self {
            Self::Viridis => &VIRIDIS,
            Self::CoolWarm => &COOL_WARM,
        };
        let t = if t.is_nan() { 0.5 } else { t.clamp(0.0, 1.0) };
        let place = t * (table.len() - 1) as f64;
        let below = (place.floor() as usize).min(table.len() - 2);
        let share = place - below as f64;
        let channel = |hex: u32, shift: u32| f64::from((hex >> shift) & 0xff) / 255.0;
        let (a, b) = (table[below], table[below + 1]);
        [16, 8, 0].map(|shift| channel(a, shift) + (channel(b, shift) - channel(a, shift)) * share)
    }

    /// `count` colours evenly spaced from foot to head, for a legend.
    pub fn samples(self, count: usize) -> Vec<[f64; 3]> {
        let last = count.max(2) - 1;
        (0..=last)
            .map(|i| self.colour(i as f64 / last as f64))
            .collect()
    }
}

/// One label of an [`Item::Callouts`]: its text and the point it names.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Callout {
    pub at: [f64; 3],
    pub text: String,
}

/// Least distance, in pixels, between a label of [`Item::Callouts`] and the
/// edge of the view.
pub const CALLOUT_MARGIN: f64 = 4.0;
/// Least distance, in pixels, between two labels of one column.
pub const CALLOUT_GAP: f64 = 3.0;
/// Distance, in pixels, between the inner edge of the column of
/// [`Item::Callouts`] and the drawing's box, when the view has room for it.
pub const CALLOUT_CLEARANCE: f64 = 8.0;

/// A label of an [`Item::Callouts`] as a viewer has measured it: where its
/// point appears and how large its text is drawn with its padding, in
/// pixels, x to the right and y down from the top left of the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalloutBox {
    pub anchor: [f64; 2],
    pub size: [f64; 2],
}

/// Where a viewer draws one label of an [`Item::Callouts`], in pixels as in
/// [`CalloutBox`]: the centre of the label, and the ends of its leader, from
/// the label's inner edge to its point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedCallout {
    pub centre: [f64; 2],
    pub leader: [[f64; 2]; 2],
}

/// Lays out the labels of an [`Item::Callouts`] in a view `view` pixels
/// wide and high, beside the box round `drawing`, the points of its
/// `clear_of` as they appear in the view, by the rule given there. Returns
/// one placement for each of `labels`, in the same order.
pub fn lay_out_callouts(
    [width, height]: [f64; 2],
    drawing: &[[f64; 2]],
    labels: &[CalloutBox],
) -> Vec<PlacedCallout> {
    let anchors: Vec<[f64; 2]> = labels.iter().map(|label| label.anchor).collect();
    let marked = if drawing.is_empty() {
        &anchors[..]
    } else {
        drawing
    };
    let (mut left, mut right) = (f64::INFINITY, f64::NEG_INFINITY);
    for [x, _] in marked {
        left = left.min(*x);
        right = right.max(*x);
    }
    if left > right {
        return Vec::new();
    }
    let (left, right) = (left.clamp(0.0, width), right.clamp(0.0, width));
    let on_left = left >= width - right;
    let across = |size: [f64; 2]| {
        let half = size[0] / 2.0;
        if on_left {
            (left - CALLOUT_CLEARANCE - half).max(CALLOUT_MARGIN + half)
        } else {
            (right + CALLOUT_CLEARANCE + half).min(width - CALLOUT_MARGIN - half)
        }
    };
    // Top to bottom by the height of each label's point; a stable sort
    // keeps level points in the order given.
    let mut order: Vec<usize> = (0..labels.len()).collect();
    order.sort_by(|a, b| anchors[*a][1].total_cmp(&anchors[*b][1]));
    let half_height = |index: usize| labels[index].size[1] / 2.0;
    let mut heights: Vec<f64> = order.iter().map(|index| anchors[*index][1]).collect();
    let mut above: Option<(f64, f64)> = None;
    for (found, index) in heights.iter_mut().zip(&order) {
        if let Some((y, half)) = above {
            *found = found.max(y + half + CALLOUT_GAP + half_height(*index));
        }
        above = Some((*found, half_height(*index)));
    }
    let mut below: Option<(f64, f64)> = None;
    for (found, index) in heights.iter_mut().zip(&order).rev() {
        let half = half_height(*index);
        let lowest = match below {
            Some((y, other)) => y - other - CALLOUT_GAP - half,
            None => height - CALLOUT_MARGIN - half,
        };
        *found = found.min(lowest);
        below = Some((*found, half));
    }
    let mut above: Option<(f64, f64)> = None;
    for (found, index) in heights.iter_mut().zip(&order) {
        let half = half_height(*index);
        let highest = match above {
            Some((y, other)) => y + other + CALLOUT_GAP + half,
            None => CALLOUT_MARGIN + half,
        };
        *found = found.max(highest);
        above = Some((*found, half));
    }
    let mut placed = vec![
        PlacedCallout {
            centre: [0.0; 2],
            leader: [[0.0; 2]; 2],
        };
        labels.len()
    ];
    for (y, index) in heights.into_iter().zip(order) {
        let label = labels[index];
        let x = across(label.size);
        let edge = if on_left {
            x + label.size[0] / 2.0
        } else {
            x - label.size[0] / 2.0
        };
        placed[index] = PlacedCallout {
            centre: [x, y],
            leader: [[edge, y], label.anchor],
        };
    }
    placed
}

#[derive(Clone, Debug, Serialize)]
pub struct PlotData {
    /// Matches a [`PlotSpec::name`].
    pub name: String,
    pub series: Vec<Series>,
    /// Current-state marker on the plot, if any.
    pub cursor: Option<[f64; 2]>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Series {
    pub label: String,
    pub points: Vec<[f64; 2]>,
    pub kind: SeriesKind,
    /// Source id when the series is published data rather than model output.
    pub source: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SeriesKind {
    /// Model output drawn as a line.
    Model,
    /// An exact mathematical solution drawn as a dashed line.
    Exact,
    /// Published measurements drawn as markers.
    Measured,
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: [f64; 2] = [400.0, 300.0];

    /// Relative luminance of an sRGB colour (WCAG 2 definition).
    fn luminance(c: [f64; 3]) -> f64 {
        let linear = |v: f64| {
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2])
    }

    #[test]
    fn the_colour_maps_run_end_to_end_and_viridis_brightens_steadily() {
        let close = |a: [f64; 3], hex: u32| {
            let b = [16, 8, 0].map(|s| f64::from((hex >> s) & 0xff) / 255.0);
            a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-12)
        };
        assert!(close(ColourMap::Viridis.colour(0.0), 0x440154));
        assert!(close(ColourMap::Viridis.colour(1.0), 0xfde725));
        assert!(close(ColourMap::Viridis.colour(-3.0), 0x440154));
        assert!(close(ColourMap::CoolWarm.colour(0.5), 0xdddcdc));
        assert!(close(ColourMap::CoolWarm.colour(f64::NAN), 0xdddcdc));
        // A sequential map whose lightness only rises: read from dark to
        // light without a colour-only cue.
        let samples = ColourMap::Viridis.samples(101);
        assert!(samples
            .windows(2)
            .all(|pair| luminance(pair[1]) > luminance(pair[0])));
        // The diverging map is lightest in the middle and darker towards
        // both ends.
        let diverging = ColourMap::CoolWarm.samples(101);
        let middle = luminance(diverging[50]);
        assert!(luminance(diverging[0]) < middle && luminance(diverging[100]) < middle);
        assert_eq!(ColourMap::CoolWarm.samples(1).len(), 2);
    }

    fn label(anchor: [f64; 2], width: f64) -> CalloutBox {
        CalloutBox {
            anchor,
            size: [width, 20.0],
        }
    }

    fn close(a: [f64; 2], b: [f64; 2]) -> bool {
        (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
    }

    #[test]
    fn callouts_go_beside_the_drawing_on_the_side_with_more_room() {
        // The drawing spans 150 to 300 pixels across: 150 to its left, 100
        // to its right. Each label ends 8 pixels short of it, level with its
        // point, and its leader runs from the middle of that edge.
        let drawing = [[150.0, 50.0], [300.0, 250.0]];
        let labels = [label([200.0, 100.0], 60.0), label([250.0, 200.0], 80.0)];
        let placed = lay_out_callouts(VIEW, &drawing, &labels);
        assert!(close(placed[0].centre, [150.0 - 8.0 - 30.0, 100.0]));
        assert!(close(placed[1].centre, [150.0 - 8.0 - 40.0, 200.0]));
        assert!(close(placed[0].leader[0], [142.0, 100.0]));
        assert!(close(placed[0].leader[1], [200.0, 100.0]));

        // Moved the other way, the drawing leaves more room on the right.
        let drawing = [[100.0, 50.0], [250.0, 250.0]];
        let placed = lay_out_callouts(VIEW, &drawing, &labels);
        assert!(close(placed[0].centre, [250.0 + 8.0 + 30.0, 100.0]));
        assert!(close(placed[0].leader[0], [258.0, 100.0]));
        // With equal room, the left.
        let drawing = [[100.0, 50.0], [300.0, 250.0]];
        let placed = lay_out_callouts(VIEW, &drawing, &labels);
        assert!(placed[0].centre[0] < 100.0);
    }

    #[test]
    fn callouts_short_of_room_stay_in_the_view() {
        // 40 pixels left of the drawing, for a label 100 wide: it keeps 4
        // pixels from the view's edge and reaches over the drawing.
        let placed = lay_out_callouts(
            VIEW,
            &[[40.0, 0.0], [380.0, 300.0]],
            &[label([200.0, 150.0], 100.0)],
        );
        assert!(close(placed[0].centre, [4.0 + 50.0, 150.0]));
        // A drawing wider than the view is cut to it: no room either side,
        // so the column is on the left.
        let placed = lay_out_callouts(
            VIEW,
            &[[-50.0, 0.0], [450.0, 300.0]],
            &[label([200.0, 150.0], 100.0)],
        );
        assert!(close(placed[0].centre, [54.0, 150.0]));
    }

    #[test]
    fn callouts_are_stacked_in_the_order_of_their_points() {
        // Three points close together, given bottom first, and a fourth near
        // the foot of the view. Labels 20 high are kept 3 apart, top to
        // bottom by the height of their points, and the lowest above the
        // view's margin.
        let drawing = [[200.0, 0.0], [300.0, 300.0]];
        let labels = [
            label([250.0, 110.0], 50.0),
            label([250.0, 100.0], 50.0),
            label([250.0, 105.0], 50.0),
            label([250.0, 299.0], 50.0),
        ];
        let placed = lay_out_callouts(VIEW, &drawing, &labels);
        let heights: Vec<f64> = placed.iter().map(|found| found.centre[1]).collect();
        assert_eq!(heights, [146.0, 100.0, 123.0, 300.0 - 4.0 - 10.0]);
        // Labels whose points are level keep the order given.
        let level = [label([250.0, 100.0], 50.0), label([250.0, 100.0], 50.0)];
        let placed = lay_out_callouts(VIEW, &drawing, &level);
        assert!(placed[0].centre[1] < placed[1].centre[1]);
    }

    #[test]
    fn a_column_too_low_is_pushed_up_and_one_too_high_down() {
        let drawing = [[200.0, 0.0], [300.0, 300.0]];
        // Two points at the foot: the column ends 4 pixels above it.
        let placed = lay_out_callouts(
            VIEW,
            &drawing,
            &[label([250.0, 295.0], 50.0), label([250.0, 296.0], 50.0)],
        );
        assert_eq!(placed[1].centre[1], 286.0);
        assert_eq!(placed[0].centre[1], 263.0);
        // Two points above the view: the column starts 4 pixels below its top.
        let placed = lay_out_callouts(
            VIEW,
            &drawing,
            &[label([250.0, -40.0], 50.0), label([250.0, -30.0], 50.0)],
        );
        assert_eq!(placed[0].centre[1], 14.0);
        assert_eq!(placed[1].centre[1], 37.0);
    }

    #[test]
    fn callouts_without_a_drawing_keep_clear_of_their_points() {
        let placed = lay_out_callouts(
            VIEW,
            &[],
            &[label([300.0, 100.0], 60.0), label([320.0, 200.0], 60.0)],
        );
        assert!(close(placed[0].centre, [300.0 - 8.0 - 30.0, 100.0]));
        assert!(lay_out_callouts(VIEW, &[], &[]).is_empty());
    }
}
