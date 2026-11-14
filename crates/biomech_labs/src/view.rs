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
