//! The hand-written specification (`models/arm/spec.toml`): everything about
//! the arm that is not measured from the atlas surfaces.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub name: String,
    pub subject: Subject,
    pub activation: Activation,
    pub segments: Segments,
    /// Joint coordinates by name.
    pub coordinates: BTreeMap<String, CoordinateSpec>,
    /// Atlas files drawn with each body.
    pub meshes: BTreeMap<String, Vec<String>>,
    /// Bones that muscles attach to, by name.
    pub bones: BTreeMap<String, BoneSpec>,
    /// How close a muscle's surface must come to a bone to count as lying on
    /// it, in millimetres.
    pub contact_reach_mm: f64,
    #[serde(default)]
    pub muscles: Vec<MuscleSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    pub stature_m: f64,
    pub body_mass_kg: f64,
    pub description: String,
    pub source: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activation {
    pub activation_time_s: f64,
    pub deactivation_time_s: f64,
    pub smoothing: f64,
    pub source: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Segments {
    /// Registry id of the body-segment proportions used.
    pub source: String,
    /// Share of the forearm segment's mass carried by the radius (the part
    /// that turns in pronation); the rest is carried by the ulna.
    pub radius_share_of_forearm: f64,
    pub radius_share_note: String,
    /// How far the centre of a held object sits in front of the palm, in metres.
    pub grip_offset_m: f64,
    pub grip_note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoordinateSpec {
    /// Smallest and largest value, in degrees.
    pub range_deg: [f64; 2],
    pub source: String,
    #[serde(default)]
    pub note: String,
}

/// A bone surface of the atlas and the body it belongs to.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoneSpec {
    pub file: String,
    pub body: String,
}

/// One muscle–tendon unit: which atlas surface it is, where it attaches,
/// what it passes around, and its fibre properties.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MuscleSpec {
    pub name: String,
    /// Atlas file of the muscle's surface.
    pub mesh: String,
    pub origin: AttachSpec,
    pub insertion: AttachSpec,
    #[serde(default)]
    pub via: Vec<ViaSpec>,
    #[serde(default)]
    pub wraps: Vec<WrapSpec>,
    pub fibres: FibreSpec,
    pub operating: OperatingSpec,
    /// The anatomy the entries above encode, in words.
    pub note: String,
}

/// Which part of the contact between a muscle and a bone is the attachment.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    /// The whole area where the muscle's surface lies on the bone: a broad,
    /// fleshy attachment.
    #[default]
    Footprint,
    /// Only the far end of that area: a tendon that runs along the bone
    /// before it attaches.
    End,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttachSpec {
    pub bone: String,
    #[serde(default)]
    pub region: Region,
    /// Use the attachment point of this other muscle (for heads that join a
    /// common tendon which the atlas draws as part of the other head).
    #[serde(default)]
    pub same_as: Option<String>,
}

/// A point the path is held at, on the muscle's centreline.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViaSpec {
    pub bone: String,
    /// Distance from the muscle's proximal end along its centreline, in millimetres.
    pub from_proximal_end_mm: f64,
    pub note: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WrapKind {
    /// A cylinder about the elbow's axis that the path passes in front of.
    ElbowFront,
    /// A cylinder about the elbow's axis that the path passes behind.
    ElbowBack,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WrapSpec {
    pub surface: WrapKind,
    /// Take the radius measured on this other muscle's centreline.
    #[serde(default)]
    pub radius_from: Option<String>,
}

/// Fibre properties copied from a published table.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FibreSpec {
    pub peak_force_n: f64,
    pub optimal_fibre_length_m: f64,
    pub pennation_deg: f64,
    pub source: String,
    pub locator: String,
}

/// The pose in which the fibres have a known length; it fixes the tendon
/// slack length.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperatingSpec {
    /// Joint coordinates of that pose, in degrees; any not listed are zero.
    #[serde(default)]
    pub pose_deg: BTreeMap<String, f64>,
    /// Fibre length in that pose divided by optimal fibre length.
    pub norm_fibre_length: f64,
    /// Where that length comes from: `measured` in that pose, `assumed` by
    /// the source named, or `calibrated` against the measurement named.
    pub kind: String,
    pub source: String,
    pub note: String,
}
