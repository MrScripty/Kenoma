//! The tissue input file (`models/arm/tissue.json`).
//!
//! The arm definition ([`crate::definition`]) describes each muscle as a
//! line. This file holds what the three-dimensional muscles need besides:
//! the atlas surface of each muscle that is modelled as a deformable body,
//! which of its vertices lie on the bones (or on another muscle) it is
//! attached to, the surfaces of the bones the bodies press on, and the
//! tissue's material constants with their sources.
//!
//! It is written by the `arm_builder` tool from the anatomy atlas and the
//! hand-written `models/arm/tissue-spec.toml`, in the same world frame and
//! pose as the arm definition (metres; x forward, y up, z to the subject's
//! right; the atlas pose). The bodies themselves (lattice, fibre directions,
//! tendon regions) are built from it when they are needed
//! ([`crate::tissue_arm`]), at whatever lattice spacing is asked for.
//!
//! The file is generated and versioned with the code that reads it, so a
//! file of another schema is refused, not converted.

use biomech::geometry::mesh::{MeshError, TriangleMesh};
use nalgebra::Vector3;
use serde::{Deserialize, Serialize};

/// The file format version this crate reads.
pub const TISSUE_SCHEMA: u32 = 1;

/// The tissue inputs built from the anatomy atlas, as written to
/// `models/arm/tissue.json` by the `arm_builder` tool: the elbow's nine
/// bodies, relaxed together.
pub const ATLAS_TISSUE_JSON: &str = include_str!("../../../models/arm/tissue.json");

/// The forearm bodies built beside `tissue.json`
/// (`models/arm/tissue-forearm.json`, lane T stage F0), each pushed out of
/// the nine committed bodies; those it names
/// [`StagedBodies::on_by_default`] are part of [`TissueDefinition::atlas`].
pub const ATLAS_FOREARM_JSON: &str = include_str!("../../../models/arm/tissue-forearm.json");

#[derive(Debug, thiserror::Error)]
pub enum TissueDefinitionError {
    #[error("the tissue definition is not valid JSON for schema {TISSUE_SCHEMA}: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("the tissue definition is schema {found}; this build reads schema {TISSUE_SCHEMA}")]
    Schema { found: u32 },
    #[error("`{owner}`: {quantity} must be positive and finite, but is {value}")]
    NotPositive {
        owner: String,
        quantity: &'static str,
        value: f64,
    },
    #[error("`{owner}`: its surface is not a usable mesh: {source}")]
    Surface { owner: String, source: MeshError },
    #[error("`{owner}`: its surface encloses {volume} m³; it must be closed and face outwards")]
    NotClosed { owner: String, volume: f64 },
    #[error("`{owner}`: its {end} names vertex {vertex}, but the surface has {count} vertices")]
    UnknownVertex {
        owner: String,
        end: &'static str,
        vertex: u32,
        count: usize,
    },
    #[error("`{owner}`: its {end} has no vertices")]
    EmptyAttachment { owner: String, end: &'static str },
    #[error("`{name}` is defined twice")]
    Duplicate { name: String },
    #[error("`{owner}` is attached to the muscle `{muscle}`, which is not defined")]
    UnknownMuscle { owner: String, muscle: String },
    #[error("`{owner}` names the bone `{bone}`, which is not defined")]
    UnknownBone { owner: String, bone: String },
    #[error("the tissue definition cannot be read: {0}")]
    Unreadable(String),
}

/// A constant with its unit and where it comes from.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Constant {
    pub value: f64,
    /// SI unit of `value`.
    pub unit: String,
    /// `measured` (copied from the source), `assumed` (an assumption made by
    /// the source) or `chosen` (set for this model; the note gives the reason).
    pub kind: String,
    /// Registry id of the source; empty for a chosen value without one.
    #[serde(default)]
    pub source: String,
    pub note: String,
}

/// Material constants shared by all bodies.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TissueConstants {
    /// Greatest isometric force per unit of physiological cross-section
    /// (muscle volume over optimal fibre length), in pascals.
    pub specific_tension: Constant,
    /// Shear modulus of muscle's ground substance, in pascals.
    pub muscle_shear_modulus: Constant,
    /// Bulk modulus of muscle, in pascals.
    pub muscle_bulk_modulus: Constant,
    /// Shear modulus of tendon's ground substance, in pascals.
    pub tendon_shear_modulus: Constant,
    /// Bulk modulus of tendon, in pascals.
    pub tendon_bulk_modulus: Constant,
    /// Cross-fibre over along-fibre shear modulus of relaxed muscle's
    /// ground substance, for the muscles that state none of their own
    /// ([`TissueMuscleDefinition::matrix_transverse_ratio`]; round P17).
    /// Read only by the transversely isotropic matrix law
    /// (`biomech_arm::tissue_viscoelastic`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matrix_transverse_ratio: Option<Constant>,
    /// Tissue round T27: the linear-region modulus of tendon tissue, in
    /// pascals (`biomech::tissue::fibre::ToeLinearTendon`), read by the
    /// measured tendon law (`crate::tissue_arm::TendonTissueLaw`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tendon_modulus: Option<Constant>,
    /// Tissue round T27: the strain at which tendon tissue's toe region
    /// ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tendon_toe_strain: Option<Constant>,
    /// Tissue round T27: the shape of tendon tissue's toe region (its slope
    /// rises by `e^shape` over it; dimensionless).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tendon_toe_shape: Option<Constant>,
}

/// A closed triangle surface in the world frame, in metres.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SurfaceDefinition {
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
}

impl SurfaceDefinition {
    /// The surface as a mesh.
    pub fn mesh(&self) -> Result<TriangleMesh, MeshError> {
        TriangleMesh::new(
            self.vertices
                .iter()
                .map(|v| Vector3::new(v[0], v[1], v[2]))
                .collect(),
            self.triangles.clone(),
        )
    }
}

/// What a muscle's surface lies on at one of its ends.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AttachedTo {
    /// A bone, which moves with a body of the arm definition.
    Bone { bone: String, body: String },
    /// Another muscle of this file, which it joins.
    Muscle { muscle: String },
    /// Lane T, stage F0: the body's end cut square at its musculotendinous
    /// junction, whose tendon runs on as a line
    /// ([`TissueMuscleDefinition::tendon_line`]) to the bone named, which
    /// moves with the body of the arm definition named. The vertices are
    /// the cut face's; nothing binds them.
    TendonLine { bone: String, body: String },
}

/// Where a muscle's surface lies on what it is attached to.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AttachmentDefinition {
    pub on: AttachedTo,
    /// Indices of the surface's vertices that lie on it.
    pub vertices: Vec<u32>,
    /// Area of surface those vertices stand for, in square metres.
    pub area: f64,
    /// The rule that chose them.
    pub rule: String,
    /// Tissue round 17: whether the end is a tendon held to the bone at its
    /// enthesis, the footprint's surface, rather than through the whole
    /// cubes that hold the footprint
    /// ([`crate::tissue_arm::BodySettings::bind_reach`]). Written by the
    /// builder from the footprint's `enthesis` (`models/arm/tissue-spec.toml`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enthesis: bool,
}

/// One muscle modelled as a deformable body.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TissueMuscleDefinition {
    /// The muscle's name in the arm definition.
    pub name: String,
    /// Atlas file of its surface.
    pub atlas_file: String,
    /// Volume enclosed by the surface, in cubic metres.
    pub volume: f64,
    pub surface: SurfaceDefinition,
    pub origin: AttachmentDefinition,
    pub insertion: AttachmentDefinition,
    /// Other places where the surface is bound to a bone it lies on, which
    /// are not ends of the muscle (its fibres do not start or stop there).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<AttachmentDefinition>,
    /// Round P18: whether `held` binds only the tendon of origin (the
    /// tendon cubes on the origin's side of the belly), as the rule behind
    /// it means (the long head's tendon in the groove of the humerus),
    /// instead of every tendon cube it touches. Written by the builder for
    /// every muscle with a held area, on both surfaces (round P18 for the
    /// labelled volume's, on which the long head's distal and internal
    /// tendons touch the humerus too; tissue round 13 for the atlas's, on
    /// which the rule bound 6 nodes of the belly's first station).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub held_tendon_of_origin_only: bool,
    /// The tendon that runs on from the insertion into the belly (an
    /// aponeurosis or internal tendon), onto which the fibres from the
    /// origin insert; `None` where none is described, and the fibres then
    /// run from origin to insertion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub internal_tendon: Option<InternalTendonDefinition>,
    /// This muscle's own cross-fibre over along-fibre shear modulus of the
    /// ground substance, where one is measured or derived for it (round
    /// P17); `None` takes [`TissueConstants::matrix_transverse_ratio`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matrix_transverse_ratio: Option<Constant>,
    /// The deep fascia over the muscle's free surface, bonded to it (tissue
    /// round 11, R14b rank 3; a variant's option, absent from the committed
    /// definition): see [`FasciaDefinition`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fascia: Option<FasciaDefinition>,
    /// Lane T, stage F0: the tendon that runs on from the body's cut end as
    /// a line to the insertion; `None` for a body that reaches its
    /// insertion itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tendon_line: Option<TendonLineDefinition>,
    /// Lane T, stage F0: the edge of this body's own cubes, in metres, for
    /// a body thinner than the arm's cubes (`tests/tissue_thin_bodies.rs`
    /// in `biomech`); `None` takes the arm's
    /// ([`crate::tissue_arm::BodySettings::spacing_for`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cube_edge: Option<f64>,
    /// Lane T, round 20: a tendon of origin from a measured place on the
    /// origin's bone to the body, which then is not bound to that bone;
    /// `None` binds the origin's vertices.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_tendon: Option<OriginTendonDefinition>,
}

/// Lane T, round 20: a body's tendon of origin, a line from a place on the
/// origin's bone to the origin's vertices (their centre by area), with the
/// line muscle's tendon curve ([`biomech::tissue::tendon_line`]). A muscle
/// that arises by a tendon from a small footprint cannot hold the body's
/// end in place as binding the body over its drawn contact does.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OriginTendonDefinition {
    /// Where the tendon is attached, in the world frame of the atlas pose,
    /// in metres.
    pub at: [f64; 3],
    /// Registry id of the measured place.
    pub source: String,
    pub note: String,
}

/// Lane T, stage F0: a body's tendon carried on as a line from its cut end
/// ([`biomech::tissue::tendon_line`]).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TendonLineDefinition {
    /// The point of the line muscle's path (its index in the arm
    /// definition) that the tendon runs to from the cut end; it and the
    /// points after it, with the wraps after it, are the tendon's path.
    pub first_point: usize,
    /// How far along the line muscle's path from its insertion, in the
    /// atlas pose, the body was cut, in metres.
    pub from_insertion: f64,
    /// Registry id of the measured length.
    pub source: String,
    pub note: String,
}

/// Lane T, stage F0: the interface law of one pair of neighbouring bodies
/// (report R22b section 4.2).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PairLaw {
    /// Kept apart by contact, as the elbow's bodies are.
    Contact,
    /// Bonded (R22b's B).
    Bonded,
    /// Sliding without friction on a tied normal (S T0).
    Sliding,
    /// Sliding on a tied normal with loose tissue's saturating shear (S T1,
    /// R14i: k_t 2e6 Pa/m, τ_max 300 Pa).
    SlidingLoose,
    /// Frictionless contact that may lift off.
    Touching,
    /// Soft-tissue round ST1: kept apart by contact, as [`Self::Contact`],
    /// and tethered by loose tissue's saturating shear (R14i's S T1 law
    /// without its tied normal; `biomech::tissue::interface::InterfaceLaw::
    /// Tethered`): the intermuscular filler on surfaces the atlas draws
    /// apart or overlapping (report R25a section 3.1).
    LooseTether,
}

/// Lane T, stage F0: the law of the interface between two bodies, from
/// `models/arm/tissue-interfaces.toml`.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PairLawDefinition {
    /// The pair: the first body's surface points are held against the
    /// second's surface.
    pub first: String,
    pub second: String,
    pub law: PairLaw,
    /// When set, the first body's points within this distance (metres) of
    /// its own origin are bonded (the shared origin's tendinous septa) and
    /// `law` holds beyond.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bonded_near_origin: Option<f64>,
    /// Registry ids and the reading behind the law.
    pub source: String,
    pub note: String,
}

/// Lane T, stage F0: the forearm's bodies, built beside `tissue.json`, and
/// the interface laws of their pairs (`models/arm/tissue-forearm.json`,
/// written by `arm_builder`). The owner's rule: a part is staged (built
/// only when a run asks for it) until it is validated against
/// measurements, then on by default; those on by default are named in
/// [`StagedBodies::on_by_default`].
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StagedBodies {
    pub schema: u32,
    pub arm: String,
    pub muscles: Vec<TissueMuscleDefinition>,
    pub interfaces: Vec<PairLawDefinition>,
    /// The bodies validated and so part of the default tissue arm
    /// ([`TissueDefinition::atlas`]); the others stay staged. Since tissue
    /// round 24: extensor carpi radialis brevis (its curl met every check
    /// in tissue round 22).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_by_default: Vec<String>,
}

impl StagedBodies {
    /// Reads a staged file from JSON text.
    pub fn from_json(text: &str) -> Result<Self, TissueDefinitionError> {
        let staged: Self = serde_json::from_str(text)?;
        if staged.schema != TISSUE_SCHEMA {
            return Err(TissueDefinitionError::Schema {
                found: staged.schema,
            });
        }
        Ok(staged)
    }
}

impl TissueMuscleDefinition {
    /// The cross-fibre ratio of this muscle's ground substance: its own, or
    /// the definition's for every muscle; `None` when neither is stated.
    pub fn transverse_ratio(&self, constants: &TissueConstants) -> Option<f64> {
        self.matrix_transverse_ratio
            .as_ref()
            .or(constants.matrix_transverse_ratio.as_ref())
            .map(|constant| constant.value)
    }
}

/// The brachial fascia over a muscle (tissue round 11): a membrane embedded
/// in the triangles of the muscle's surface that lie on no other muscle and
/// no bone, the deep fascia's share of that surface. The sleeve is bonded
/// to each muscle where it lies on it; its continuity from one muscle to the
/// next and its sliding over them are not built. Its fibres are two crossed
/// families at `±crossed_angle` to the humerus's axis, except within
/// `distal_reach` above the elbow's centre, where one runs along the axis
/// and one round it, with `distal_shares` of the fibre modulus (R14g2
/// section 1.3, after `macchi2014`).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FasciaDefinition {
    /// The triangles of the muscle's surface the fascia covers.
    pub triangles: Vec<u32>,
    /// Thickness, in metres.
    pub thickness: f64,
    /// Matrix constant `C₁`, in pascals.
    pub matrix_c1: f64,
    /// Modulus of the straightened fibres, all families together, pascals.
    pub fibre_modulus: f64,
    /// Angle of each crossed family to the humerus's axis, in radians.
    pub crossed_angle: f64,
    /// How far above the elbow's centre the longitudinal and circumferential
    /// families take over, in metres.
    pub distal_reach: f64,
    /// Shares of the fibre modulus along and round the axis there.
    pub distal_shares: [f64; 2],
    pub source: String,
    pub note: String,
}

/// Where a muscle's internal tendon lies inside its body.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct InternalTendonDefinition {
    /// How far it reaches from the insertion end of the body, along the
    /// body's length from origin to insertion, in metres.
    pub from_insertion: f64,
    pub face: InternalTendonFace,
    /// Sources of the values and how they were chosen.
    pub source: String,
    pub note: String,
    /// A thin aponeurosis in place of the layer of tendon cubes (tissue
    /// round 11, R14b; a variant's option, absent from the committed
    /// definition): see [`AponeurosisDefinition`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aponeurosis: Option<AponeurosisDefinition>,
}

/// How a superficial aponeurosis ([`InternalTendonFace::AwayFromBone`]) is
/// built when it is not the default slab of tendon cubes (tissue round 11,
/// `reports/tissue-round11-transverse.md`). The measured sheet is about
/// 0.5 mm thick, about 200 MPa along its fibres and about 1 MPa across
/// (`shan2019`, `grega2020`; R14b section 2); a lattice of 8 mm cubes
/// cannot hold it as cubes, so it is either the thinnest layer of cubes
/// with the sheet's stiffness across it spread over the layer, or an
/// embedded membrane.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AponeurosisDefinition {
    /// Depth of the band of cubes the fibres end on, in cubes (the default
    /// slab is 1.5: the outer layer of cut cubes and the whole cubes under
    /// it; 0.5 keeps the outermost layer only).
    pub depth_cubes: f64,
    /// Half the angle round the body, about the direction away from the
    /// bone, that the band covers, in radians (the default slab's is 45°,
    /// `AWAY_HALF_ANGLE`); `None` keeps that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub half_angle: Option<f64>,
    /// The sheet's thickness, in metres.
    pub thickness: f64,
    /// Its modulus along its fibres (along the muscle), in pascals.
    pub along_modulus: f64,
    /// Its modulus across them, in its plane, in pascals.
    pub across_modulus: f64,
    /// `false`: the band's cubes keep the tendon law along the muscle, and
    /// their ground substance carries the sheet's stiffness across, spread
    /// over the layer (shear modulus `E_across t / (3 h)`). `true`: the
    /// band's cubes are muscle ground substance without fibres, and the
    /// sheet is an incompressible membrane embedded in the body's surface
    /// over the band and the tendon of insertion
    /// ([`biomech::tissue::embedded_sheet`]).
    pub membrane: bool,
    pub source: String,
    pub note: String,
}

/// Which part of the body's cross-section an internal tendon takes.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum InternalTendonFace {
    /// A band through the middle of each cross-section, `width` metres
    /// across (and at least the cube nearest the middle).
    Core { width: f64 },
    /// The outer layer of the body on the side of each cross-section away
    /// from the bone named.
    AwayFromBone { bone: String },
}

/// A bone the bodies are kept out of.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TissueBoneDefinition {
    pub name: String,
    /// The body of the arm definition it moves with.
    pub body: String,
    pub atlas_file: String,
    pub surface: SurfaceDefinition,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TissueDefinition {
    pub schema: u32,
    /// Name of the arm definition these bodies belong to.
    pub arm: String,
    /// How close a muscle's surface must come to a bone (or to the muscle it
    /// joins) to count as lying on it, in metres: the rule the attachments
    /// below were found with.
    pub contact_reach: f64,
    pub constants: TissueConstants,
    pub muscles: Vec<TissueMuscleDefinition>,
    /// Bones that act as obstacles.
    pub bones: Vec<TissueBoneDefinition>,
    /// Sheets carried rigidly by a bone that muscles arise from, as the
    /// intermuscular septa of the arm: the muscles' vertices bound to them
    /// are part of their origins. Not obstacles.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub septa: Vec<TissueSeptumDefinition>,
    /// Places where two muscles are bonded to each other without either
    /// ending there: the heads of triceps through the tendon sheets they
    /// share (tissue round 12, R14a). Empty in the committed definition; a
    /// variant built with `cargo run -p arm_builder -- --variants` may have
    /// them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ties: Vec<TissueTieDefinition>,
    /// Lane T, stage F0: pairs of bodies with an interface law of their own
    /// ([`PairLawDefinition`]); a pair not listed is kept apart by contact.
    /// Empty in `tissue.json`: the elbow's nine bodies keep their contact,
    /// and the forearm bodies bring their own ([`StagedBodies`]; in the
    /// default arm since tissue round 24, ECRB's with ECRL).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub interfaces: Vec<PairLawDefinition>,
    /// Soft-tissue round ST1 (report R25a section 3.1): the intermuscular
    /// filler between the definition's own bodies, as the laws of their
    /// pairs (`models/arm/tissue-interfaces.toml`'s rows whose two bodies
    /// are both here), applied when
    /// [`crate::tissue_arm::BodySettings::filler`] is on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filler: Vec<PairLawDefinition>,
    /// Vessels round 4: the walls of the deep veins' channels on the
    /// bodies' surfaces (the labelled volume's `vein_channel` faces, so
    /// only in `tissue-volume.json`), by vein station
    /// ([`crate::veins::VeinBinding::from_walls`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channel_walls: Vec<ChannelWallDefinition>,
}

/// The part of one muscle's surface that is the wall of one deep vein's
/// channel at one of its stations (vessels round 4): the surface's
/// triangles that face the volume's `vein_channel` label and lie nearest
/// that station of that vein's centreline.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ChannelWallDefinition {
    /// The muscle whose surface it is.
    pub muscle: String,
    /// The vein's file in the repaired vessel set
    /// (`models/atlas/bodyparts3d/vessels_interim/centrelines.json`).
    pub vein: String,
    /// The station of that vein, counted from 0 along its centreline.
    pub station: usize,
    /// Indices of the muscle surface's triangles.
    pub triangles: Vec<u32>,
}

/// Part of one muscle's surface bonded to the material of another muscle
/// that lies against it, where both are attached to one sheet of tendon.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TissueTieDefinition {
    /// The muscle whose surface vertices are tied.
    pub from: String,
    /// The muscle they are tied into.
    pub into: String,
    /// Indices of `from`'s surface vertices that are tied.
    pub vertices: Vec<u32>,
    /// Area of surface those vertices stand for, in square metres.
    pub area: f64,
    /// The rule that chose them, with its sources.
    pub rule: String,
}

/// A sheet carried rigidly by a bone, from which muscles arise (an
/// intermuscular septum): an open triangle surface in the world frame, in
/// metres, in the atlas pose.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TissueSeptumDefinition {
    pub name: String,
    /// The bone it is fixed to, and the body of the arm definition that
    /// bone moves with.
    pub bone: String,
    pub body: String,
    pub surface: SurfaceDefinition,
    /// How it was constructed and from what.
    pub note: String,
}

impl TissueDefinition {
    /// Reads and checks a definition from JSON text.
    pub fn from_json(text: &str) -> Result<Self, TissueDefinitionError> {
        let definition: Self = serde_json::from_str(text)?;
        definition.check()?;
        Ok(definition)
    }

    /// The default tissue arm built from the anatomy atlas: the elbow's
    /// nine bodies (`tissue.json`) with the forearm bodies on by default
    /// (`tissue-forearm.json`'s [`StagedBodies::on_by_default`], since
    /// tissue round 24 extensor carpi radialis brevis) and their pairs'
    /// interface laws.
    pub fn atlas() -> Result<Self, TissueDefinitionError> {
        let forearm = StagedBodies::from_json(ATLAS_FOREARM_JSON)?;
        let names: Vec<&str> = forearm.on_by_default.iter().map(String::as_str).collect();
        Self::from_json(ATLAS_TISSUE_JSON)?.with_staged(&forearm, &names)
    }

    pub fn muscle(&self, name: &str) -> Option<&TissueMuscleDefinition> {
        self.muscles.iter().find(|muscle| muscle.name == name)
    }

    /// Lane T, stage F0: this definition with the staged bodies `names`
    /// of `staged` added, and the interface laws of the staged file whose
    /// two bodies are then both in it. Checked as a whole. A body already
    /// in the definition (one on by default) is replaced by the staged
    /// file's, in its place, and a pair's law by the staged file's law for
    /// that pair, so asking again for a default body changes nothing and a
    /// run that names another staged file measures that file's body.
    pub fn with_staged(
        &self,
        staged: &StagedBodies,
        names: &[&str],
    ) -> Result<Self, TissueDefinitionError> {
        let mut definition = self.clone();
        for name in names {
            let muscle = staged
                .muscles
                .iter()
                .find(|muscle| muscle.name == *name)
                .ok_or_else(|| TissueDefinitionError::UnknownMuscle {
                    owner: "the staged bodies".into(),
                    muscle: (*name).into(),
                })?;
            match definition.muscles.iter_mut().find(|m| m.name == *name) {
                Some(present) => *present = muscle.clone(),
                None => definition.muscles.push(muscle.clone()),
            }
        }
        for law in &staged.interfaces {
            if definition.muscle(&law.first).is_some() && definition.muscle(&law.second).is_some() {
                let same_pair = |other: &PairLawDefinition| {
                    (other.first == law.first && other.second == law.second)
                        || (other.first == law.second && other.second == law.first)
                };
                match definition.interfaces.iter_mut().find(|o| same_pair(o)) {
                    Some(present) => *present = law.clone(),
                    None => definition.interfaces.push(law.clone()),
                }
            }
        }
        definition.check()?;
        Ok(definition)
    }

    /// Checks everything a reader relies on: the schema, positive constants,
    /// closed outward surfaces, and attachments that name existing vertices
    /// and muscles.
    pub fn check(&self) -> Result<(), TissueDefinitionError> {
        if self.schema != TISSUE_SCHEMA {
            return Err(TissueDefinitionError::Schema { found: self.schema });
        }
        let positive = |owner: &str, quantity: &'static str, value: f64| {
            if value.is_finite() && value > 0.0 {
                Ok(())
            } else {
                Err(TissueDefinitionError::NotPositive {
                    owner: owner.into(),
                    quantity,
                    value,
                })
            }
        };
        positive("the definition", "the contact reach", self.contact_reach)?;
        let constants = &self.constants;
        for (quantity, constant) in [
            ("the specific tension", &constants.specific_tension),
            (
                "the shear modulus of muscle",
                &constants.muscle_shear_modulus,
            ),
            ("the bulk modulus of muscle", &constants.muscle_bulk_modulus),
            (
                "the shear modulus of tendon",
                &constants.tendon_shear_modulus,
            ),
            ("the bulk modulus of tendon", &constants.tendon_bulk_modulus),
        ] {
            positive("constants", quantity, constant.value)?;
        }
        for (quantity, constant) in [
            ("the modulus of tendon", &constants.tendon_modulus),
            ("tendon's toe strain", &constants.tendon_toe_strain),
            ("the shape of tendon's toe", &constants.tendon_toe_shape),
        ] {
            if let Some(constant) = constant {
                positive("constants", quantity, constant.value)?;
            }
        }
        let closed = |owner: &str, surface: &SurfaceDefinition| {
            let mesh = surface
                .mesh()
                .map_err(|source| TissueDefinitionError::Surface {
                    owner: owner.into(),
                    source,
                })?;
            let volume = mesh.signed_volume();
            if volume.is_nan() || volume <= 0.0 || !mesh.topology().is_closed_and_oriented() {
                return Err(TissueDefinitionError::NotClosed {
                    owner: owner.into(),
                    volume,
                });
            }
            Ok(())
        };
        for (index, muscle) in self.muscles.iter().enumerate() {
            if self.muscles[..index]
                .iter()
                .any(|earlier| earlier.name == muscle.name)
            {
                return Err(TissueDefinitionError::Duplicate {
                    name: muscle.name.clone(),
                });
            }
            positive(&muscle.name, "the volume", muscle.volume)?;
            closed(&muscle.name, &muscle.surface)?;
            let ends = [("origin", &muscle.origin), ("insertion", &muscle.insertion)];
            let held = muscle
                .held
                .iter()
                .map(|attachment| ("held area", attachment));
            for (end, attachment) in ends.into_iter().chain(held) {
                if attachment.vertices.is_empty() {
                    return Err(TissueDefinitionError::EmptyAttachment {
                        owner: muscle.name.clone(),
                        end,
                    });
                }
                let count = muscle.surface.vertices.len();
                if let Some(&vertex) = attachment
                    .vertices
                    .iter()
                    .find(|&&vertex| vertex as usize >= count)
                {
                    return Err(TissueDefinitionError::UnknownVertex {
                        owner: muscle.name.clone(),
                        end,
                        vertex,
                        count,
                    });
                }
                if let AttachedTo::Muscle { muscle: other } = &attachment.on {
                    if other == &muscle.name || self.muscle(other).is_none() {
                        return Err(TissueDefinitionError::UnknownMuscle {
                            owner: muscle.name.clone(),
                            muscle: other.clone(),
                        });
                    }
                }
            }
            let cut = matches!(muscle.insertion.on, AttachedTo::TendonLine { .. });
            if cut != muscle.tendon_line.is_some() {
                return Err(TissueDefinitionError::UnknownMuscle {
                    owner: muscle.name.clone(),
                    muscle: "a tendon line for a cut end, and only for one".into(),
                });
            }
            if let Some(edge) = muscle.cube_edge {
                positive(&muscle.name, "the cube edge", edge)?;
            }
            if muscle.origin_tendon.is_some()
                && !matches!(muscle.origin.on, AttachedTo::Bone { .. })
            {
                return Err(TissueDefinitionError::UnknownMuscle {
                    owner: muscle.name.clone(),
                    muscle: "a tendon of origin for an origin on bone, and only for one".into(),
                });
            }
            if let Some(tendon) = &muscle.internal_tendon {
                positive(
                    &muscle.name,
                    "the internal tendon's reach",
                    tendon.from_insertion,
                )?;
                match &tendon.face {
                    InternalTendonFace::Core { width } => {
                        positive(&muscle.name, "the internal tendon's width", *width)?;
                    }
                    InternalTendonFace::AwayFromBone { bone } => {
                        if self.bones.iter().all(|known| &known.name != bone) {
                            return Err(TissueDefinitionError::UnknownBone {
                                owner: muscle.name.clone(),
                                bone: bone.clone(),
                            });
                        }
                    }
                }
            }
        }
        for (index, bone) in self.bones.iter().enumerate() {
            if self.bones[..index]
                .iter()
                .any(|earlier| earlier.name == bone.name)
            {
                return Err(TissueDefinitionError::Duplicate {
                    name: bone.name.clone(),
                });
            }
            closed(&bone.name, &bone.surface)?;
        }
        for law in &self.filler {
            for name in [&law.first, &law.second] {
                if self.muscle(name).is_none() || law.first == law.second {
                    return Err(TissueDefinitionError::UnknownMuscle {
                        owner: "the filler".into(),
                        muscle: name.clone(),
                    });
                }
            }
        }
        for tie in &self.ties {
            let from =
                self.muscle(&tie.from)
                    .ok_or_else(|| TissueDefinitionError::UnknownMuscle {
                        owner: "a tie".into(),
                        muscle: tie.from.clone(),
                    })?;
            if tie.into == tie.from || self.muscle(&tie.into).is_none() {
                return Err(TissueDefinitionError::UnknownMuscle {
                    owner: tie.from.clone(),
                    muscle: tie.into.clone(),
                });
            }
            if tie.vertices.is_empty() {
                return Err(TissueDefinitionError::EmptyAttachment {
                    owner: tie.from.clone(),
                    end: "tie",
                });
            }
            let count = from.surface.vertices.len();
            if let Some(&vertex) = tie.vertices.iter().find(|&&v| v as usize >= count) {
                return Err(TissueDefinitionError::UnknownVertex {
                    owner: tie.from.clone(),
                    end: "tie",
                    vertex,
                    count,
                });
            }
        }
        for wall in &self.channel_walls {
            let muscle =
                self.muscle(&wall.muscle)
                    .ok_or_else(|| TissueDefinitionError::UnknownMuscle {
                        owner: format!("the channel wall of `{}`", wall.vein),
                        muscle: wall.muscle.clone(),
                    })?;
            let count = muscle.surface.triangles.len();
            if wall.triangles.is_empty() {
                return Err(TissueDefinitionError::EmptyAttachment {
                    owner: wall.muscle.clone(),
                    end: "channel wall",
                });
            }
            if let Some(&triangle) = wall.triangles.iter().find(|&&t| t as usize >= count) {
                return Err(TissueDefinitionError::UnknownVertex {
                    owner: wall.muscle.clone(),
                    end: "channel wall (a triangle)",
                    vertex: triangle,
                    count,
                });
            }
        }
        Ok(())
    }
}
