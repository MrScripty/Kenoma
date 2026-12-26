//! The hand-written specification (`models/arm/spec.toml`): everything about
//! the arm that is not measured from the atlas surfaces.

use std::collections::BTreeMap;
use std::path::Path;

use nalgebra::Vector3;
use serde::Deserialize;

use crate::BuildError;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub name: String,
    /// The shoulder girdle as moving bones (`crate::girdle`).
    #[serde(default)]
    pub girdle: Option<crate::girdle::GirdleSpec>,
    pub subject: Subject,
    pub activation: Activation,
    pub fibre_dynamics: FibreDynamics,
    /// Tendon strain at peak force, by name; each muscle names the one that
    /// applies to it.
    pub tendons: BTreeMap<String, TendonSpec>,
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
    pub specific_tension: SpecificTension,
    /// The lumped grasp (stage H1 of R18e).
    #[serde(default)]
    pub grasp: Option<GraspSpec>,
    /// The individual digits (hand stage H2, `crate::hand`).
    #[serde(default)]
    pub hand: Option<crate::hand::HandSpec>,
    /// The two-row wrist (carpus round 1, `crate::carpus`).
    #[serde(default)]
    pub carpus: Option<crate::carpus::CarpusSpec>,
    /// The ulna shortened to the measured ulnar variance (joint round 13,
    /// `crate::ulna_length`).
    #[serde(default)]
    pub ulna: Option<crate::ulna_length::UlnaSpec>,
    /// Own-mesh stage 3: the bones the model is built on (unset: the
    /// atlas's; `multis-mean`: the measured mean bones, staged by the
    /// variant `mean-bones`, `crate::mean_bones`).
    #[serde(default)]
    pub bone_geometry: Option<crate::mean_bones::BoneGeometrySpec>,
    /// Joint round J28 (staged): the atlas ulna's shaft turned to the
    /// measured angle against the elbow's axis (`crate::ulna_shape`).
    #[serde(default)]
    pub ulna_shape: Option<crate::ulna_shape::UlnaShapeSpec>,
    /// Own-mesh stage 6 (staged): whether a path past an end of a bone's
    /// shaft wrap passes over the end's rim (`rims` of the wrap) instead of
    /// being left straight.
    #[serde(default)]
    pub shaft_rims: Option<ShaftRimsSpec>,
    /// Friction where tendons slide in sheaths (R18g), written on the
    /// surfaces that hold them; used only when asked for.
    pub sheath_friction: SheathFriction,
    /// Own-mesh stage 4b: where the landmarks of the measured attachment
    /// sites come from (`crate::sites`).
    #[serde(default)]
    pub sites: Option<SitesSpec>,
    /// Own-mesh stage 7 (staged): the shoulder's measured attachment sites
    /// and the capsule's humeral ends, built in the stages it turns on.
    #[serde(default)]
    pub shoulder_sites: Option<ShoulderSitesSpec>,
    /// Statements of the fibres' length in one posture, by name; each muscle
    /// names the one that applies to it.
    #[serde(default)]
    pub operating: BTreeMap<String, OperatingSpec>,
    /// Other models that muscle paths are borrowed from, by name.
    #[serde(default)]
    pub borrowed: BTreeMap<String, BorrowedModel>,
    #[serde(default)]
    pub muscles: Vec<MuscleSpec>,
    /// What a reader should know about how the built model compares with
    /// measurements, for the build report. Each statement is held by a test
    /// of the `biomech_arm` crate, so that it cannot go stale unnoticed.
    #[serde(default)]
    pub findings: Vec<String>,
}

/// The landmarks measured attachment sites are placed by (own-mesh stage
/// 4b): own-mesh stage 1's landmarks, measured by the same rules on the
/// atlas bones as drawn and on the mean bones (`atlas_map.json`), so that
/// the frames are R44a's on either.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SitesSpec {
    /// From the repository root.
    pub landmarks: String,
    pub note: String,
}

/// `[shoulder_sites]` (own-mesh stage 7, research lane R54a): which staged
/// shoulder sites are built, and the head frame's articular margin.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShoulderSitesSpec {
    /// The stages built (`crate::sites::STAGES`); empty builds the
    /// committed model's attachments. A variant may turn stages on.
    pub on: Vec<String>,
    /// The head's articular margin: its angle from the articular axis,
    /// degrees (the head frame's, `crate::sites::HeadFrame`).
    pub margin_deg: f64,
    pub margin_source: String,
    pub note: String,
}

impl ShoulderSitesSpec {
    /// Whether `stage` is built.
    pub fn is_on(&self, stage: &str) -> bool {
        self.on.iter().any(|s| s == stage)
    }
}

impl Spec {
    /// Reads `spec.toml` and the files it names for the lines of muscles that
    /// are not the atlas's.
    pub fn read(arm_directory: &Path) -> Result<Self, BuildError> {
        let mut spec: Self = toml::from_str(&crate::read(&arm_directory.join("spec.toml"))?)?;
        for muscle in &mut spec.muscles {
            let Some(path) = &mut muscle.borrowed else {
                continue;
            };
            let file = arm_directory.join(&path.trunk);
            let built: BuiltMuscles =
                serde_json::from_str(&crate::read(&file)?).map_err(|source| BuildError::Json {
                    path: file.clone(),
                    source,
                })?;
            let mut lines = built.bodies.into_iter().flat_map(|body| body.lines);
            let line = lines.find(|line| line.unit == muscle.name).ok_or_else(|| {
                BuildError::Spec(format!("{}: no line for {}", file.display(), muscle.name))
            })?;
            path.trunk_points = (line.points_mm.iter())
                .map(|at| crate::atlas::world_point(&at.map(|mm| mm * 1e-3)))
                .collect();
        }
        Ok(spec)
    }

    /// Whether the shoulder's staged sites of `stage` are built.
    pub fn shoulder_stage(&self, stage: &str) -> bool {
        self.shoulder_sites.as_ref().is_some_and(|s| s.is_on(stage))
    }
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
    pub note: String,
}

/// The fibres' force–velocity curve, as the Hill curvature it is fitted to.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FibreDynamics {
    /// Hill's `a/F₀` that the shortening side of the curve is fitted to.
    pub hill_curvature: f64,
    pub source: String,
    pub note: String,
    /// The fibres' passive force–length curve, the same for every muscle.
    pub passive: PassiveSpec,
}

/// The passive force–length curve's shape and strain at peak force
/// (`biomech::muscle::curves::PassiveForceLength`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassiveSpec {
    pub shape: f64,
    pub strain_at_peak_force: f64,
    /// `measured`, `derived` from measurements by the rule in the note, or
    /// `assumed` by the source named.
    pub kind: String,
    pub source: String,
    pub note: String,
    /// The longest normalised fibre length the source measured the curve at
    /// (passive round M2); beyond it the curve is extrapolated.
    #[serde(default)]
    pub measured_to: Option<f64>,
    #[serde(default)]
    pub measured_to_note: String,
}

/// The strain of a group of tendons when they carry the muscle's peak force.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TendonSpec {
    pub strain_at_peak_force: f64,
    /// `measured`, `constructed` from measurements by the rule in the note,
    /// or `assumed` by the source named.
    pub kind: String,
    pub source: String,
    pub note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Segments {
    /// Registry id of the body-segment proportions used.
    pub source: String,
    /// Centre of mass of the upper arm, as a fraction of the shoulder-to-elbow
    /// joint-centre length from the shoulder, in place of the source's.
    pub upper_arm_com_fraction: f64,
    pub upper_arm_com_note: String,
    /// Centre of mass of the forearm, as a fraction of the elbow-to-wrist
    /// joint-centre length from the elbow, in place of the source's.
    pub forearm_com_fraction: f64,
    pub forearm_com_note: String,
    /// Density of muscle, in kg/m³, at which the atlas muscles' tissue in
    /// the forearm is weighed to divide the soft tissue between the ulna and
    /// radius bodies (`crate::forearm_soft`).
    pub muscle_density_kg_m3: f64,
    /// Skin's and subcutaneous fat's shares of the forearm segment's mass,
    /// reported beside the division (they are divided as the rest of the
    /// tissue outside the muscles is).
    pub forearm_skin_share: f64,
    pub forearm_fat_share: f64,
    pub forearm_soft_note: String,
    /// The masses of the ulna and radius bones themselves, in kilograms,
    /// which each body carries at its atlas bone's centroid with its
    /// inertia; the rest of the forearm segment is soft tissue.
    pub ulna_bone_mass_kg: f64,
    pub radius_bone_mass_kg: f64,
    pub forearm_bones_note: String,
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

/// One or more atlas surfaces that muscles attach to, and the body they
/// belong to.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoneSpec {
    pub files: Vec<String>,
    pub body: String,
}

/// The force a muscle's fibres give per unit of cross-section.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecificTension {
    pub pa: f64,
    pub source: String,
    pub note: String,
}

/// Coulomb friction coefficients of tendons sliding in their sheaths.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SheathFriction {
    /// A tendon in a synovial sheath or under a pulley.
    pub synovial: f64,
    /// A tendon covered by paratenon sliding on bone or a pulley.
    pub paratenon: f64,
    pub note: String,
}

/// The lumped grasp: the four fingers as one body on the knuckles.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraspSpec {
    /// Atlas files of the second to fifth metacarpals, whose heads place
    /// the grasp's axis.
    pub metacarpals: Vec<String>,
    /// Atlas files of the fingers' phalanges (second to fifth digits).
    pub phalanges: Vec<String>,
    /// Of those, the proximal phalanges (they give the knuckles' angle as
    /// drawn).
    pub proximal_phalanges: Vec<String>,
    pub mass_note: String,
    /// Flexion at the knuckles, degrees: the range and where the fingers
    /// meet the handle.
    pub range_deg: [f64; 2],
    pub range_note: String,
    pub closure_deg: f64,
    pub closure_note: String,
    /// Where the long tendons end on the fingers, along the fingers from
    /// the knuckles' axis, in metres.
    pub tendon_end_m: f64,
    /// A long tendon's first point on the hand is lifted on its side to this
    /// far outside its pulley at the knuckles, in metres, if the atlas puts
    /// it within.
    pub tendon_clear_m: f64,
    pub tendons: Vec<GraspTendonSpec>,
    pub intrinsic: IntrinsicSpec,
    pub handle_diameter_m: f64,
    pub handle_note: String,
    pub friction: f64,
    pub friction_note: String,
    /// The whole hand's wrap round the handle, as a factor on the two
    /// contacts' friction capacity.
    pub wrap: f64,
    pub wrap_note: String,
    /// Normal stiffness of the handle contact, N/m.
    pub contact_stiffness: f64,
    pub contact_note: String,
    /// Hand round H2r: when present, each long tendon's slack length also
    /// takes up the PIP and DIP's excursion that the one turn at the
    /// knuckles leaves out, from the hand with its digits in the measured
    /// grip posture (`finger_anchor.rs`); the note says why.
    #[serde(default)]
    pub interphalangeal_note: Option<String>,
}

/// One long tendon's moment arm at the knuckles.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraspTendonSpec {
    pub muscle: String,
    pub moment_arm_m: f64,
    /// True for a flexor (it passes in front of the knuckles).
    pub closes: bool,
    pub source: String,
    pub note: String,
}

/// The intrinsic muscles of the fingers lumped into one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntrinsicSpec {
    pub name: String,
    pub pcsa_m2: f64,
    pub optimal_fibre_length_m: f64,
    pub moment_arm_m: f64,
    /// Where it arises, before the knuckles' axis along the hand, and where
    /// it ends on the fingers, in metres.
    pub origin_m: f64,
    pub insertion_m: f64,
    pub tendon: String,
    pub source: String,
    pub note: String,
}

/// Another model's bony landmarks, in the frames of its thorax and humerus,
/// by which its path points are laid on the atlas (see `borrowed.rs`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BorrowedModel {
    /// Registry id of the model.
    pub source: String,
    pub note: String,
    pub thorax: ThoraxLandmarks,
    pub humerus: HumerusLandmarks,
}

/// Metres, in the other model's thorax frame.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThoraxLandmarks {
    /// Jugular notch.
    pub ij: [f64; 3],
    /// Spine of the seventh cervical vertebra.
    pub c7: [f64; 3],
    /// Spine of the eighth thoracic vertebra.
    pub t8: [f64; 3],
    /// Xiphoid process.
    pub px: [f64; 3],
}

/// Metres, in the other model's humerus frame.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HumerusLandmarks {
    pub head_centre: [f64; 3],
    pub lateral_epicondyle: [f64; 3],
    pub medial_epicondyle: [f64; 3],
}

/// A body frame of another model.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FrameName {
    Thorax,
    Humerus,
}

/// A path copied from another model: its points from origin to insertion,
/// each in one of that model's body frames.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BorrowedPath {
    /// Name of the entry of `[borrowed]`.
    pub model: String,
    pub points: Vec<BorrowedPoint>,
    /// The file, in `models/arm/`, that has this muscle's line on the trunk
    /// under its name: the path starts with those points, on the thorax.
    pub trunk: String,
    /// Registry id of the measurements that place that line first of all;
    /// the file names the others.
    pub trunk_source: String,
    /// The points of that line, on the atlas in metres ([`Spec::read`]).
    #[serde(skip)]
    pub trunk_points: Vec<Vector3<f64>>,
}

/// A muscle built from measurements for want of an atlas surface, with the
/// lines its parts pull along on the trunk
/// (`models/arm/muscles/latissimus.json`).
#[derive(Debug, Deserialize)]
struct BuiltMuscles {
    bodies: Vec<BuiltMuscle>,
}

#[derive(Debug, Deserialize)]
struct BuiltMuscle {
    lines: Vec<TrunkLine>,
}

#[derive(Debug, Deserialize)]
struct TrunkLine {
    unit: String,
    points_mm: Vec<[f64; 3]>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BorrowedPoint {
    pub frame: FrameName,
    /// Metres, in that frame.
    pub at: [f64; 3],
}

/// One muscle–tendon unit: which atlas surface it is, where it attaches,
/// what it passes around, and its fibre properties.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MuscleSpec {
    pub name: String,
    /// Atlas file of the muscle's surface. A muscle the atlas does not draw
    /// has none, and takes its path from `borrowed` and its peak force
    /// from its fibre entry.
    #[serde(default)]
    pub mesh: Option<String>,
    /// For a muscle the atlas does not draw: its path in another model.
    #[serde(default)]
    pub borrowed: Option<BorrowedPath>,
    pub origin: AttachSpec,
    pub insertion: AttachSpec,
    #[serde(default)]
    pub via: Vec<ViaSpec>,
    /// Use the held points of this other muscle (for a head whose tendon the
    /// atlas draws as part of the other head).
    #[serde(default)]
    pub via_same_as: Option<String>,
    /// Surfaces the path passes around, in order from origin to insertion.
    #[serde(default)]
    pub wraps: Vec<WrapSpec>,
    pub fibres: FibreSpec,
    /// Name of the entry of `[operating]` that fixes the tendon slack length.
    pub operating: String,
    /// Name of the entry of `[tendons]` that gives the tendon's strain at
    /// peak force.
    pub tendon: String,
    /// The rows of the published tables this muscle is compared with in the
    /// build report.
    #[serde(default)]
    pub published: Published,
    /// Tissue round 14: the factor the atlas surface's volume is scaled by
    /// to a measured size, for the line muscle's peak force and the tissue
    /// body's surface alike. `None` keeps the atlas's size.
    #[serde(default)]
    pub size: Option<SizeSpec>,
    /// Carpus round 2: the insertion is a sesamoid with its own body (the
    /// pisiform, `crate::pisiform`); the path runs on through it along its
    /// ligaments to the hand. Without the pisiform body in `[carpus]` the
    /// muscle inserts on the sesamoid as on the hand.
    #[serde(default)]
    pub sesamoid: Option<String>,
    /// Shoulder round 3: this line is one part of a broad muscle drawn as
    /// one atlas surface (`muscle_parts.rs`). `None` is the whole muscle.
    #[serde(default)]
    pub part: Option<PartSpec>,
    /// Own-mesh stage 10: the part arises along a line of origins on the
    /// trunk, drawn as several lines that share its force (a fan), each
    /// from a measured origin to the one insertion. Built only when its
    /// `[shoulder_sites]` stage is on; it replaces the origin.
    #[serde(default)]
    pub fan: Option<FanSpec>,
    /// Shoulder round 6: this muscle is one of several drawn as separate
    /// atlas surfaces that make up one measured muscle (the deltoid's three
    /// parts), and takes its measured share of their cross-section
    /// (`muscle_parts::cross_section_shares`).
    #[serde(default)]
    pub pcsa_share: Option<PcsaShareSpec>,
    /// Elbow round E4: a part of the anatomy not yet validated, built only
    /// by the variants that name it (`variants.toml`, `muscles`), with the
    /// reason it is staged. Anatomy is not optional: a staged part becomes
    /// default once it is validated against measurements.
    #[serde(default)]
    pub staged: Option<String>,
    /// The anatomy the entries above encode, in words.
    pub note: String,
}

impl Spec {
    /// Drops the staged muscles except those named in `keep`, which are
    /// built as any other; `Err` names one of `keep` that is not staged.
    pub fn stage(&mut self, keep: &[String]) -> Result<(), String> {
        for name in keep {
            let found = self.muscles.iter_mut().find(|m| &m.name == name);
            match found {
                Some(muscle) if muscle.staged.is_some() => muscle.staged = None,
                _ => return Err(format!("spec.toml has no staged muscle `{name}`")),
            }
        }
        self.muscles.retain(|m| m.staged.is_none());
        Ok(())
    }
}

/// Own-mesh stage 10: a muscle part's origins as several lines from the
/// trunk to its insertion (`MuscleSpec::fan`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FanSpec {
    /// The `[shoulder_sites]` stage that builds the fan.
    pub stage: String,
    /// The bone the origins lie on (`[bones]`).
    pub bone: String,
    /// The frame the lines' origins are given in.
    pub frame: FanFrame,
    /// Each line's origin from the jugular notch, as shares of the thorax's
    /// breadth |IJ − AC| along the frame's three axes. The lines share the
    /// force equally.
    pub lines: Vec<[f64; 3]>,
    /// `measured`, `derived` or `judged`.
    pub kind: String,
    /// Registry ids.
    pub source: String,
    /// The subjects: number, sex (always), age and method.
    pub subjects: String,
    pub note: String,
}

/// The frames a fan's origins are given in, both from the jugular notch IJ
/// and scaled by |IJ − AC| (`tools/research/ownmesh10/pect_fan.py`).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FanFrame {
    /// The deposit's thorax axes (`veeger2024-4tu`): right, up, back, laid
    /// on the world's axes (the atlas stands upright, as the specimens did).
    Thorax,
    /// Along the line from IJ to the acromioclavicular centre; up, the
    /// world's up made square to it; back, square to both (along × up). It
    /// carries origins on the clavicle across shoulders held higher or lower.
    Clavicle,
}

/// One part of a broad muscle drawn as one atlas surface (shoulder round
/// 3): the origin and insertion areas are each cut into `of` bands of
/// equal area across the muscle's line of pull, highest first, and this
/// line runs from band `index` of the one to band `index` of the other,
/// with `1 / of` of the surface's volume.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartSpec {
    pub index: usize,
    pub of: usize,
    /// Registry id of the source the division follows.
    pub source: String,
    pub note: String,
}

/// A part's measured share of a muscle's cross-section (shoulder round 6).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PcsaShareSpec {
    /// The muscles that share, by a common name (every muscle with the same
    /// `group` is one measured muscle).
    pub group: String,
    /// This part's share of the group's cross-section, 0 to 1; the group's
    /// shares add to 1.
    pub share: f64,
    /// Registry id or proposed id.
    pub source: String,
    /// How the share was derived.
    pub locator: String,
}

/// A muscle's volume relative to its atlas surface's, and where it comes
/// from (tissue round 14).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SizeSpec {
    pub volume_factor: f64,
    /// Registry id.
    pub source: String,
    /// How the factor was derived.
    pub locator: String,
}

/// Each sized muscle's volume factor, by name.
pub fn sizes(spec: &Spec) -> std::collections::BTreeMap<String, f64> {
    spec.muscles
        .iter()
        .filter_map(|m| m.size.as_ref().map(|s| (m.name.clone(), s.volume_factor)))
        .collect()
}

/// Where a muscle appears in the published tables of muscle volume
/// (Holzbaur et al. 2007) and of model peak force (Holzbaur et al. 2005).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Published {
    /// Abbreviation of the muscle in the volume table.
    #[serde(default)]
    pub volume: Option<String>,
    /// Abbreviations of its compartments in the model's table.
    #[serde(default)]
    pub peak_force: Vec<String>,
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
    /// Carpus round 3: where research places the attachment at another
    /// distance from a joint's axis than the centre of the atlas's contact
    /// area, the attachment is the part of that area at the measured
    /// distance.
    #[serde(default)]
    pub from_axis: Option<AxisBandSpec>,
    /// Shoulder round 4: a measured footprint carried onto the atlas bone
    /// (`muscle_parts::footprint`), whose bands a part's insertion takes in
    /// place of the atlas surface's contact area.
    #[serde(default)]
    pub footprint: Option<FootprintSpec>,
    /// Own-mesh stage 4b: the attachment placed where a measurement puts
    /// it relative to the bone's landmarks (`crate::sites`), in place of
    /// the centre of the atlas surface's contact area.
    #[serde(default)]
    pub site: Option<SiteSpec>,
    /// Own-mesh stage 7 (staged): a measured site built only when its
    /// `stage` is on (`[shoulder_sites]`); it then replaces `site`,
    /// `footprint` and the atlas contact area.
    #[serde(default)]
    pub staged_site: Option<SiteSpec>,
}

impl AttachSpec {
    /// The measured site built for this attachment, if any: the staged one
    /// where its stage is on, else `site`.
    pub fn active_site<'a>(&'a self, spec: &Spec) -> Option<&'a SiteSpec> {
        match &self.staged_site {
            Some(staged)
                if staged
                    .stage
                    .as_deref()
                    .is_some_and(|stage| spec.shoulder_stage(stage)) =>
            {
                Some(staged)
            }
            _ => self.site.as_ref(),
        }
    }
}

/// The bone frame a measured site is given in (own-mesh stage 4b,
/// R44a section 1).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SiteFrame {
    /// From an epicondyle (`from`: `EL` or `EM`): superior from the
    /// epicondyles' midpoint to the head's centre, lateral from the medial
    /// to the lateral epicondyle made square to it, anterior = superior ×
    /// lateral; `proximal_mm`, `anterior_mm`, `lateral_mm`. The site is
    /// the humerus's surface point nearest to that place. Own-mesh stage 7:
    /// `from` may be `GH`, and `proximal_fraction` (of |GH − mid(EL, EM)|)
    /// may stand for `proximal_mm`.
    Humerus,
    /// Own-mesh stage 7 (R54a section 3.3): on the humeral head, by the
    /// head frame (`crate::sites::HeadFrame`: the head's sphere, its
    /// articular axis and margin, a clock with 12 superior and 3 anterior):
    /// `clock_h` round the articular axis and `beyond_margin_mm` beyond the
    /// articular margin, along the bone. The site is the outermost point of
    /// the bone on the ray from the head's centre in that direction.
    Head,
    /// Own-mesh stage 7 (R54a section 2.2): the ISB scapula frame from the
    /// acromial angle AA (forward, up, lateral from the root of the spine TS
    /// to AA; wu-isb-upper-limb-2005), `forward_mm`, `up_mm` and
    /// `lateral_fraction` of |AA − TS|. The site is the bone's surface
    /// point nearest to that place.
    Scapula,
    /// Along the radius from the head's top centre to the distal centre,
    /// `distal_mm`, and about that axis from the radial styloid's
    /// direction, `angle_deg` (R44a's sign: anterior with the forearm
    /// supinated is −90°, medial ±180°). The site is R44a's: the point of
    /// the bone's surface within 6° of the bearing and 1 mm of the level
    /// furthest from the slice's centroid.
    Radius,
    /// The ulna's surface point `distance_mm` from the olecranon's tip
    /// nearest to the atlas's contact centre: the attachment slid over the
    /// bone to the measured distance from the tip.
    Olecranon,
}

/// A measured attachment site (own-mesh stage 4b).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteSpec {
    pub frame: SiteFrame,
    /// The landmark the offsets start from (humerus: `EL` or `EM`).
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub proximal_mm: Option<f64>,
    #[serde(default)]
    pub anterior_mm: Option<f64>,
    #[serde(default)]
    pub lateral_mm: Option<f64>,
    #[serde(default)]
    pub distal_mm: Option<f64>,
    #[serde(default)]
    pub angle_deg: Option<f64>,
    #[serde(default)]
    pub distance_mm: Option<f64>,
    /// Own-mesh stage 7: the proximal offset as a share of the humerus's
    /// length, |GH − mid(EL, EM)| (humerus frame).
    #[serde(default)]
    pub proximal_fraction: Option<f64>,
    /// Own-mesh stage 7: the head frame's clock position, hours.
    #[serde(default)]
    pub clock_h: Option<f64>,
    /// Own-mesh stage 7: the distance beyond the articular margin along the
    /// bone, mm (head frame).
    #[serde(default)]
    pub beyond_margin_mm: Option<f64>,
    /// Own-mesh stage 7: offsets in the ISB scapula frame (scapula frame).
    #[serde(default)]
    pub forward_mm: Option<f64>,
    #[serde(default)]
    pub up_mm: Option<f64>,
    #[serde(default)]
    pub lateral_fraction: Option<f64>,
    /// Own-mesh stage 7: the parts of one measured muscle share one site
    /// (the whole muscle's centroid): every attachment naming the same
    /// group is moved by one shift, so that the mean of the parts' atlas
    /// attachments lands on the site and the parts keep their spacing.
    #[serde(default)]
    pub group: Option<String>,
    /// Own-mesh stage 7: the `[shoulder_sites]` stage that builds a
    /// `staged_site`.
    #[serde(default)]
    pub stage: Option<String>,
    /// `measured`, `derived` or `judged`.
    pub kind: String,
    /// Registry ids.
    pub source: String,
    /// The subjects: number, sex (always), age and method.
    pub subjects: String,
    pub note: String,
}

/// The part of an attachment's contact area furthest from a joint's axis
/// whose centre lies `distance_mm` from it (carpus round 3).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AxisBandSpec {
    /// The joint whose axis the distance is measured from; only `elbow`.
    pub joint: String,
    /// Perpendicular distance of the attachment from the axis, in mm.
    pub distance_mm: f64,
    /// Registry id of the measurement the distance comes from.
    pub source: String,
    /// The tissue the attachment continues onto beyond the bone (a septum
    /// the atlas does not draw), if no part of the bone's area reaches the
    /// distance.
    #[serde(default)]
    pub beyond_bone: Option<String>,
    pub note: String,
}

/// A measured attachment area committed as points on an atlas bone.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FootprintSpec {
    /// Path of the footprint file, from the repository root.
    pub file: String,
    /// The footprint's name in that file.
    pub name: String,
    /// Registry id of the measurement.
    pub source: String,
    /// Shoulder round 5: cut the parts' bands along the footprint's own
    /// length (its longest spread, front end first) in place of the
    /// direction across the muscle.
    #[serde(default)]
    pub bands_along_length: bool,
}

/// A point the path is held at, on the muscle's centreline.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViaSpec {
    pub bone: String,
    /// Distance from the muscle's proximal end along its centreline, in millimetres.
    #[serde(default)]
    pub from_proximal_end_mm: Option<f64>,
    /// Or: where the centreline crosses this named level of the limb (see
    /// `muscles::levels`).
    #[serde(default)]
    pub level: Option<String>,
    /// Or (issue I54): where the centreline enters the groove between the
    /// tubercles of the humerus, found on the bone (`bicipital_groove.rs`).
    #[serde(default)]
    pub bicipital_groove: Option<BicipitalGrooveSpec>,
    /// Carpus round 3: where research places the tendon at another distance
    /// in front of (positive) or behind the wrist's flexion axis than the
    /// atlas draws it, the held point is moved square to the forearm and to
    /// that axis to the measured distance.
    #[serde(default)]
    pub palmar_of_wrist_axis: Option<MeasuredOffset>,
    /// Carpus round 4: the tendon lies in a groove on the ulnar head at a
    /// measured angle from the styloid; the held point keeps its level and
    /// is moved round the forearm's axis into the groove.
    #[serde(default)]
    pub ulnar_groove: Option<UlnarGrooveSpec>,
    pub note: String,
}

/// The measured size of the groove between the tubercles of the humerus,
/// with which its upper end is found on the model's own bone (issue I54).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BicipitalGrooveSpec {
    pub width_mm: f64,
    pub depth_mm: f64,
    /// The standard deviation of the depth between bones.
    pub depth_sd_mm: f64,
    /// Registry ids.
    pub source: String,
    pub note: String,
}

/// Where a tendon lies in its groove on the head of the ulna (carpus round
/// 4): the direction from the forearm's axis to the styloid's tip, turned
/// towards the radius over the back of the head by `degrees_from_styloid`;
/// the groove's floor is the ulna's surface in that direction, averaged over
/// the levels `span_from_tip_mm` proximal to the styloid's tip; the
/// tendon's centre lies `centre_above_floor_mm` beyond the floor.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UlnarGrooveSpec {
    pub degrees_from_styloid: f64,
    pub span_from_tip_mm: [f64; 2],
    pub centre_above_floor_mm: f64,
    /// Registry ids.
    pub source: String,
    pub note: String,
}

/// A measured distance, in mm, with its source (carpus round 3).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasuredOffset {
    pub mm: f64,
    /// Registry id.
    pub source: String,
    pub note: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WrapKind {
    /// A cylinder about the elbow's axis that the path passes in front of.
    ElbowFront,
    /// A cylinder about the elbow's axis that the path passes behind.
    ElbowBack,
    /// A cylinder about the wrist's flexion axis, on the side of it (front
    /// or back) on which the tendon lies in the atlas.
    Wrist,
    /// A cylinder about the wrist's deviation axis, on the side of it
    /// (radial or ulnar) on which the tendon lies in the atlas: for a tendon
    /// that lies beside the wrist, almost on its flexion axis.
    WristSide,
    /// A cylinder through the shaft of a long bone at the level of an
    /// attachment on that bone, along the axis the bone turns about: the
    /// forearm's rotation axis for the radius and ulna, the humerus's long
    /// axis for the humerus.
    Shaft,
    /// A sphere about the centre of the head of the humerus.
    Shoulder,
    /// The head of the humerus joined to its neck (shoulder round 6): the
    /// shoulder's sphere, and below the circle where it meets the neck, a
    /// cylinder about the humerus's long axis through the head's centre,
    /// of the neck's radius (`muscles::head_and_neck`).
    HeadAndNeck,
    /// Elbow round E4: a cylinder along the elbow's axis, fixed to the
    /// ulna over the olecranon's posterior-proximal corner and read off the
    /// ulna's own surface (`olecranon.rs`), that the path passes behind;
    /// listed after the muscle's `elbow_back` surface.
    Olecranon,
}

/// Elbow round E4: the measured sizes the olecranon's surface is read with.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OlecranonSpec {
    /// The tendon's thickness at its insertion, in mm.
    pub tendon_thickness_mm: f64,
    /// The tendon's width, in mm: the ulna's surface within half of it of
    /// the insertion's level along the axis is read.
    pub tendon_width_mm: f64,
    /// The cartilage on the back of the trochlea, in mm: in deep flexion
    /// the tendon lies on the humerus there (the bone mesh has no cartilage).
    pub trochlea_cartilage_mm: f64,
    /// Registry ids.
    pub source: String,
    pub note: String,
}

/// The two ends of a muscle.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum End {
    Origin,
    Insertion,
}

/// A side of the limb in the atlas pose (arm hanging, palm forward).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Anterior,
    Posterior,
    Medial,
    Lateral,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WrapSpec {
    pub surface: WrapKind,
    /// Take the radius measured on this other muscle's centreline.
    #[serde(default)]
    pub radius_from: Option<String>,
    /// Take the radius of this fitted surface of the atlas (a landmark of
    /// `landmarks.json` that records the radius of its fit).
    #[serde(default)]
    pub radius_of: Option<String>,
    /// For a shaft: the bone.
    #[serde(default)]
    pub bone: Option<String>,
    /// For a shaft: the attachment the cylinder lies under.
    #[serde(default)]
    pub about: Option<End>,
    /// For a shaft: the side of the bone the path passes on its way from the
    /// span's first point, which fixes the way it winds.
    #[serde(default)]
    pub passes: Option<Side>,
    /// For the wrist: the structure that holds the tendon against the bones
    /// on both sides of the joint (the extensor retinaculum, the flexor
    /// retinaculum, a fibro-osseous tunnel), with its sources. The path is
    /// then held on the cylinder and does not bowstring.
    #[serde(default)]
    pub held_by: Option<HeldBy>,
    /// Hand round H2r: for a held wrist surface, the tendon's measured mean
    /// wrist levers, one each side of neutral; a cam on the cylinder makes
    /// the path's excursion give them (`finger_anchor.rs`).
    #[serde(default)]
    pub levers: Option<LeversSpec>,
    /// For an elbow surface: the muscle's layer over the bone where it
    /// crosses the joint line, measured in living or whole arms. The radius
    /// is then the bone's surface there, from the axis, plus the gap and
    /// half the muscle's thickness (muscle refit round), in place of the
    /// atlas surface's own thickness.
    #[serde(default)]
    pub layer: Option<LayerSpec>,
    /// Own-mesh stage 4b: for an elbow surface without a measured layer,
    /// the atlas's own soft tissue between the humerus and the surface
    /// where the muscle crosses the joint line, in mm (the atlas build
    /// reports it). On other bones (the mean bones) the radius is the
    /// bone's surface there plus this layer, in place of the atlas muscle
    /// surface carried by the map; on the atlas it is not used.
    #[serde(default)]
    pub atlas_layer_mm: Option<f64>,
    /// Elbow round E4: for the olecranon's surface, the measured sizes it
    /// is read with.
    #[serde(default)]
    pub olecranon: Option<OlecranonSpec>,
}

/// A tendon's mean wrist levers from 0 to 40° of flexion and from 0 to 40°
/// of extension, by excursion (hand round H2r).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeversSpec {
    pub flexion_mm: f64,
    pub extension_mm: f64,
    /// Either side of neutral the lever changes linearly over this many
    /// degrees, and is constant beyond (judged).
    pub blend_deg: f64,
    pub source: String,
    pub note: String,
}

/// A muscle's measured layer over a bone at a joint line.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerSpec {
    /// Thickness of the muscle where it crosses the joint line, in mm.
    pub thickness_mm: f64,
    /// Cartilage, capsule and fat between the bone and the muscle, in mm.
    pub gap_mm: f64,
    pub source: String,
    pub note: String,
    /// An interim radius, in mm, used in place of the layer's while the
    /// layer rests on too few measurements; the layer's is reported beside
    /// it and must agree within `interim_sd_mm`.
    #[serde(default)]
    pub interim_radius_mm: Option<f64>,
    #[serde(default)]
    pub interim_sd_mm: Option<f64>,
    #[serde(default)]
    pub interim_source: Option<String>,
}

/// What holds a tendon on its wrapping surface, and the evidence for it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeldBy {
    pub structure: String,
    pub note: String,
}

/// Fibre properties copied from a published table.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FibreSpec {
    /// Only for a muscle with no atlas surface to measure a volume on:
    /// its peak force as its source gives it.
    #[serde(default)]
    pub peak_force_n: Option<f64>,
    /// Or, for such a muscle: its volume in cubic metres, measured elsewhere,
    /// from which its peak force is made by the same rule as the others'.
    #[serde(default)]
    pub volume_m3: Option<f64>,
    /// Registry id and description of where `volume_m3` comes from.
    #[serde(default)]
    pub volume_source: Option<String>,
    #[serde(default)]
    pub volume_note: Option<String>,
    pub optimal_fibre_length_m: f64,
    pub pennation_deg: f64,
    pub source: String,
    pub locator: String,
}

/// A statement of the fibres' length in one posture; it fixes the tendon
/// slack length.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperatingSpec {
    /// Joint coordinates of the posture, in degrees; any not listed are zero.
    #[serde(default)]
    pub pose_deg: BTreeMap<String, f64>,
    /// Fibre length in that posture divided by optimal fibre length.
    #[serde(default)]
    pub norm_fibre_length: Option<f64>,
    /// Or: fibre length divided by optimal fibre length when the path is at
    /// the middle of its range of length over the ranges of the joints it
    /// crosses.
    #[serde(default)]
    pub middle_of_range: Option<f64>,
    /// Hand round H2r: the posture's digits straight, as the hand with its
    /// digits (H2) has them at zero, rather than as the atlas draws them;
    /// the builder sets such a slack length once the digits are built
    /// (`finger_anchor.rs`).
    #[serde(default)]
    pub digits_straight: bool,
    /// Issue I54: the posture was a living person's, whose shoulder blade
    /// turned with the raised arm, so the slack length is set with the
    /// girdle moving, and with the girdle fixed to give the fibres the same
    /// length at the side (`girdle::living_poses`).
    #[serde(default)]
    pub girdle_moves: bool,
    /// The activation at which `norm_fibre_length` holds, with the tendon
    /// stretched in balance with the fibres; absent, the tendon is at its
    /// slack length (only with `digits_straight`).
    #[serde(default)]
    pub activation: Option<f64>,
    /// Where that length comes from: `measured` in that posture, `assumed`
    /// by the source named, `calibrated` against the measurement named, or
    /// `chosen`.
    pub kind: String,
    pub source: String,
    pub note: String,
}

/// `[shaft_rims]` of `spec.toml` (own-mesh stage 6).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShaftRimsSpec {
    pub on: bool,
    pub note: String,
}
