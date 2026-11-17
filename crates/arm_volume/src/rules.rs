//! The hand-written rules the volume is built from
//! (`models/arm/volume/volume-rules.toml`): which atlas bodies are labelled,
//! which real tissue fills each kind of space between them, by what rule and
//! with what measured amount, and the layers outside the deep fascia.
//!
//! Every value names a registry source (`reference/sources/*.toml`) or says
//! that it is a judgement, so that later research can replace it.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub schema: u32,
    pub grid: GridRules,
    pub choices: Choices,
    pub landmarks: Landmarks,
    pub overlap: Overlap,
    pub envelope: Envelope,
    pub surface: SurfaceRules,
    pub levels: Levels,
    #[serde(rename = "body")]
    pub bodies: Vec<BodyRule>,
    #[serde(rename = "gap")]
    pub gaps: Vec<GapRule>,
    #[serde(rename = "layer")]
    pub layers: Vec<LayerRule>,
    #[serde(rename = "composite")]
    pub composite: Vec<CompositeTarget>,
    pub output: OutputRules,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridRules {
    /// The side of the labelling voxels, in mm.
    pub voxel_mm: f64,
    /// The side of the cells the surfaces are drawn on, in mm: a whole
    /// multiple of the voxel.
    pub surface_cell_mm: f64,
    /// Room left round the bodies named in `box_from` for the layers outside
    /// the fascia, in mm.
    pub margin_mm: f64,
    /// The atlas z range of the volume, in mm.
    pub z_mm: [f64; 2],
    /// The bodies whose bounds, with the margin, set the volume's x and y.
    pub box_from: Vec<String>,
}

/// The owner's open choices (2026-11-17), each selectable.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choices {
    pub filler: FillerChoice,
    pub build: BuildChoice,
}

/// How much of the space the atlas leaves between muscles is filler.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FillerChoice {
    /// Grow the muscles into the space until only the measured filler is
    /// left (R14f's recommendation along the shaft).
    Anatomy,
    /// Fill the whole space the atlas leaves with filler.
    Atlas,
}

/// Whose muscular build the muscles have.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum BuildChoice {
    /// The atlas subject's, as drawn.
    Atlas,
    /// Each muscle with a measured largest cross-section shrunk or grown
    /// across its length to it, about its centre in each section.
    Composite,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Landmarks {
    /// Atlas landmarks (`landmarks.json`) whose mean is each end of the
    /// arm's two segments.
    pub shoulder: Vec<String>,
    pub elbow: Vec<String>,
    pub wrist: Vec<String>,
}

/// How a muscle's tendon keeps its course where the atlas draws it inside
/// a bone.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overlap {
    /// A muscle voxel whose muscle is no thicker than this (its deepest
    /// point within `window_mm`, as the radius of the largest ball inside
    /// it) keeps the voxel against a bone, in mm.
    pub tendon_mm: Value,
    pub window_mm: Value,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    /// Radius of the closing that makes the deep fascia's envelope from the
    /// union of muscles and bones, in mm.
    pub closing_mm: Value,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceRules {
    /// Rounds of constrained smoothing.
    pub smoothing_rounds: usize,
    /// How far a surface vertex may move from its grid corner, as a fraction
    /// of the cell, along each axis.
    pub cell_clamp: f64,
}

/// Where the measured levels of the two segments lie.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Levels {
    pub upper_arm: BTreeMap<String, f64>,
    pub forearm: BTreeMap<String, f64>,
    pub source: String,
    pub note: String,
}

/// A value with its kind, source and note.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Value {
    pub value: f64,
    pub unit: String,
    pub kind: String,
    pub source: String,
    #[serde(default)]
    pub low: Option<f64>,
    #[serde(default)]
    pub high: Option<f64>,
    pub note: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Bone,
    Cartilage,
    Ligament,
    Muscle,
    Filler,
    Fat,
    Fascia,
    Skin,
    /// Outside the arm (label 0; not used in the rules).
    Outside,
}

impl Kind {
    /// The order in which a voxel claimed by two bodies is given to one:
    /// lower first (R13c 6.4: bone over tendon over muscle).
    pub fn priority(self) -> u8 {
        match self {
            Kind::Bone => 0,
            Kind::Cartilage => 1,
            Kind::Ligament => 2,
            Kind::Muscle => 3,
            Kind::Filler | Kind::Fat => 4,
            Kind::Fascia => 5,
            Kind::Skin => 6,
            Kind::Outside => 7,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Bone => "bone",
            Kind::Cartilage => "cartilage",
            Kind::Ligament => "ligament",
            Kind::Muscle => "muscle",
            Kind::Filler => "filler",
            Kind::Fat => "fat",
            Kind::Fascia => "fascia",
            Kind::Skin => "skin",
            Kind::Outside => "outside",
        }
    }
}

/// A body drawn by the atlas or constructed by the arm's builder.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyRule {
    pub name: String,
    pub kind: Kind,
    pub structure: String,
    /// An atlas surface (`original/release4.0_isa_obj99/<id>.obj`).
    #[serde(default)]
    pub atlas: Option<String>,
    /// Or hexahedral elements in a built file of `models/arm`: `file` and
    /// the `part` named in it.
    #[serde(default)]
    pub elements: Option<Elements>,
    /// The registry source of an atlas body ...
    #[serde(default)]
    pub source: Option<String>,
    /// ... or the build report of a constructed one.
    #[serde(default)]
    pub built: Option<String>,
}

impl BodyRule {
    /// The source as the label table gives it.
    pub fn provenance(&self) -> String {
        match (&self.source, &self.built) {
            (Some(source), _) => source.clone(),
            (None, Some(report)) => format!("built ({report})"),
            (None, None) => String::new(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Elements {
    pub file: String,
    pub part: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Placement {
    /// All the space in the levels.
    Fill,
    /// The space within `reach_mm` of `bone`, in front of or behind it.
    NearBone,
    /// The space the muscles do not grow into (see [`FillerChoice`]).
    GrowToBudget,
}

/// A real tissue that fills space inside the deep fascia.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GapRule {
    pub name: String,
    pub kind: Kind,
    pub tissue: String,
    pub placement: Placement,
    /// Ranges of the arm's level (0 at the shoulder, 1 at the elbow, 2 at
    /// the wrist) the rule applies in.
    pub levels: Vec<[f64; 2]>,
    #[serde(default)]
    pub bone: Option<String>,
    #[serde(default)]
    pub reach_mm: Option<Value>,
    /// For `grow-to-budget`: the share of the space inside the fascia, in
    /// each section, that the real filler takes.
    #[serde(default)]
    pub budget: Option<Value>,
    pub source: String,
    pub note: String,
}

/// A layer outside the deep fascia's envelope, by thickness.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerRule {
    pub name: String,
    pub kind: Kind,
    pub tissue: String,
    /// Thicknesses in mm by segment (`upper_arm`, `forearm`) and side
    /// (`anterior`, `lateral`, `posterior`, `medial`), the same at every
    /// level ...
    #[serde(default)]
    pub thickness: Option<BTreeMap<String, BTreeMap<String, f64>>>,
    /// ... or read by site from a table of `reference/measurements`.
    #[serde(default)]
    pub table: Option<Table>,
    pub source: String,
    pub note: String,
}

/// Rows of a measurement table, one per segment, side and level.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub file: String,
    pub quantity: String,
    /// The `group` column with `{segment}` (`upper arm`, `forearm`),
    /// `{side}` and `{level}` to fill.
    pub group: String,
}

/// A measured largest cross-section a muscle (or a group of muscles taken
/// together) is scaled to in the composite build.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompositeTarget {
    pub muscles: Vec<String>,
    pub peak_section: Value,
    /// Where along the muscle the largest section lies, as a share of its
    /// length from its proximal end (a check, not an input).
    pub peak_place: Value,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputRules {
    /// The bodies the tissue builder reads, each by the name it has there.
    pub builder_bodies: Vec<String>,
}

pub const SIDES: [&str; 4] = ["anterior", "lateral", "posterior", "medial"];
pub const LEVEL_NAMES: [&str; 3] = ["proximal", "central", "distal"];
pub const SEGMENTS: [&str; 2] = ["upper_arm", "forearm"];
