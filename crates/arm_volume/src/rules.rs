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
    /// Muscles that keep their own insertion next to the bone where the
    /// atlas draws other bodies over it (round V2).
    #[serde(default, rename = "insertion")]
    pub insertions: Vec<InsertionRule>,
    /// Tendons several muscles share, labelled as one (round V2).
    #[serde(default, rename = "tendon")]
    pub tendons: Vec<TendonRule>,
    /// Muscles grown (or given up) to their measured share of a group
    /// (round V2).
    #[serde(default, rename = "share")]
    pub shares: Vec<ShareRule>,
    /// Soft tissues the solver treats as rigid obstacles carried by a bone
    /// (round V2).
    #[serde(default, rename = "obstacle")]
    pub obstacles: Vec<ObstacleRule>,
    pub output: OutputRules,
}

/// A muscle's own insertion next to its bone: where the atlas draws other
/// bodies (a ligament, another muscle's tendon) over the voxels within
/// `depth_mm` of the bone, the muscle keeps them.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InsertionRule {
    pub muscle: String,
    pub bone: String,
    /// The labels (bodies or common tendons) the muscle keeps its voxels
    /// against near the bone.
    pub over: Vec<String>,
    /// The labels it keeps its voxels against wherever the atlas draws the
    /// two overlapping (a ligament its deep fibres insert into).
    #[serde(default)]
    pub against: Vec<String>,
    pub depth_mm: Value,
    /// How far along the bone, from a landmark toward another, the
    /// muscle's own insertion reaches.
    pub along: Along,
    pub source: String,
    pub note: String,
}

/// A reach along a bone's axis: from the atlas landmark `from` toward `to`,
/// up to `stop_mm`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Along {
    pub from: String,
    pub to: String,
    pub stop_mm: Value,
}

/// A tendon shared by several muscles, labelled as one: the voxels of any
/// of `muscles` that are tendon by the tendon rule and lie at or below
/// `from_level` of the arm.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TendonRule {
    pub name: String,
    pub structure: String,
    pub muscles: Vec<String>,
    pub from_level: Value,
    /// The tissue body that carries the tendon in the builder (the solver
    /// has no tendon bodies), and the muscles that end on it there.
    pub carried_by: String,
    pub ending_on_it: Vec<String>,
    pub source: String,
    pub note: String,
}

/// How a share group's targets are set.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ShareBasis {
    /// Each member's share of the members' atlas-surface volumes: members
    /// above it give voxels to members below it, members below it grow.
    Atlas,
    /// Each member's share of the members' voxels plus the space they may
    /// grow into in `levels`: members below it grow up to it, no member
    /// gives voxels.
    Space,
}

/// A group of muscles whose measured volumes set each member's share.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareRule {
    pub name: String,
    pub basis: ShareBasis,
    /// For `space`: the levels whose growable space counts.
    #[serde(default)]
    pub levels: Vec<[f64; 2]>,
    pub source: String,
    pub note: String,
    #[serde(rename = "member")]
    pub members: Vec<ShareMember>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareMember {
    pub labels: Vec<String>,
    /// The measured amount whose share of the group's sum is the target
    /// (a volume fraction or a volume; one kind per group).
    pub measured: Value,
    /// Kept as drawn: counted in the group's total, neither grown nor
    /// given up.
    #[serde(default)]
    pub fixed: bool,
}

/// A soft tissue the solver cannot yet hold as a body, given to it as a
/// rigid obstacle carried by `bone`: in each layer of `levels`, the space
/// inside the convex hull of the bone's section (with `with`) that the bone
/// does not fill (a fossa, filled to its rims), within `reach_mm` of the
/// bone, on its `side`, less the muscles and `clearance_mm` round them.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObstacleRule {
    pub name: String,
    pub tissue: String,
    pub bone: String,
    /// The bodies taken with the bone before the closing (its cartilage).
    #[serde(default)]
    pub with: Vec<String>,
    /// The arm body the obstacle moves with in the solver.
    pub carried_by: String,
    pub side: String,
    pub levels: Vec<[f64; 2]>,
    pub reach_mm: Value,
    pub clearance_mm: Value,
    pub source: String,
    pub note: String,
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
    /// Round V2: how the muscles take the space they grow into.
    #[serde(default)]
    pub growth: GrowthChoice,
}

/// How the muscles grow into the gap (with `filler = "anatomy"`).
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum GrowthChoice {
    /// The nearest muscle takes the gap (round P13).
    Distance,
    /// Each muscle with a `[[share]]` grows toward its measured share of
    /// its group, the nearest such muscle first; muscles above their share
    /// of an `atlas` group give voxels to those below it (round V2).
    #[default]
    Share,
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
    /// Vessels known to run under the deep fascia, which it is drawn round
    /// as well.
    #[serde(default)]
    pub deep_vessels: Option<DeepVessels>,
}

/// The vessels the deep fascia covers.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeepVessels {
    /// Their files in `vessels_interim/centrelines.json`.
    pub vessels: Vec<String>,
    /// The loose tissue between a vessel and the fascia over it.
    pub sheath_mm: Value,
    pub source: String,
    pub note: String,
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
    /// Tissue round 17: the space within each of `bundles` (a vessel or
    /// nerve of the arm, by its centreline and diameter) and a sheath of
    /// `sheath_mm` round it, which the muscles never grow into; it counts
    /// toward the grow-to-budget filler's share of its section.
    AroundBundles,
}

/// One vessel or nerve whose space the filler keeps (tissue round 17).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BundleRule {
    pub name: String,
    /// A vessel: its file in `vessels_interim/centrelines.json` (points and
    /// the measured diameters of its own surface's sections).
    #[serde(default)]
    pub vessel: Option<String>,
    /// A nerve (nerves round 3): the name of its line in
    /// `models/arm/nerves/nerves.json`, whose course in the arm's reference
    /// pose (`biomech_arm::nerves::NerveSet::reference_course`) is the
    /// bundle's centreline, with its measured cross-sectional area in the
    /// upper arm and the forearm.
    #[serde(default)]
    pub nerve: Option<String>,
    #[serde(default)]
    pub area_upper_arm_mm2: Option<Value>,
    #[serde(default)]
    pub area_forearm_mm2: Option<Value>,
    /// Tissue round 18: `false` keeps this bundle from displacing muscle
    /// under its rule's `displace` (its course inside the fascia not
    /// checked); with `displace_note` saying why.
    #[serde(default)]
    pub displaces: Option<bool>,
    #[serde(default)]
    pub displace_note: Option<String>,
    pub note: String,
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
    /// For `around-bundles`: the bundles and the sheath kept round each.
    #[serde(default, rename = "bundle")]
    pub bundles: Vec<BundleRule>,
    #[serde(default)]
    pub sheath_mm: Option<Value>,
    /// For `around-bundles` (tissue round 18): which of the bundles also
    /// take the muscle voxels the atlas draws over them. Absent, or with
    /// `bundles = "none"`, only the space no body claims is kept.
    #[serde(default)]
    pub displace: Option<DisplaceRule>,
    pub source: String,
    pub note: String,
}

/// Which bundles displace muscle (tissue round 18).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Displacing {
    /// None: the rule keeps only empty space (tissue round 17).
    None,
    /// The vessels, from the repaired centrelines.
    Vessels,
    /// The vessels and the nerves.
    All,
}

/// How an around-bundles rule's bundles displace the muscles the atlas
/// draws over them (tissue round 18): every muscle voxel within a chosen
/// bundle's tube, where the bundle's centreline runs inside the deep
/// fascia's envelope, in `levels`, becomes the rule's filler and counts
/// toward the budget's share of its section; the share growth then gives
/// the muscles their measured volumes back elsewhere.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisplaceRule {
    pub bundles: Displacing,
    /// Ranges of the arm's level where they displace; the rule's own levels
    /// when empty.
    #[serde(default)]
    pub levels: Vec<[f64; 2]>,
    /// Leave the voxels the tendon rule makes tendon (a tendon keeps its
    /// course to its bone).
    #[serde(default = "yes")]
    pub keep_tendons: bool,
    pub source: String,
    pub note: String,
}

fn yes() -> bool {
    true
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
