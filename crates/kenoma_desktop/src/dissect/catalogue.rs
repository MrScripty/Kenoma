//! Every structure the dissection view can show.
//!
//! Bones, muscles, membranes and vessels come from the BodyParts3D atlas
//! (packed by the build script); the ulna and the bones of the wrist are
//! drawn as the model reshapes and seats them. The elbow's ligaments,
//! capsule and cartilage are the solids the project built, since the atlas
//! has none. Nerves are tubes round the model's nerve lines. The skin, the
//! fat and the deep fascia are the layers `arm_volume` lays over the muscles
//! at measured thicknesses. All positions are in the model's world frame (metres; x forward, y up, z to the body's
//! right) in the atlas pose.

use std::collections::{BTreeMap, HashMap};

use arm_volume::bundles::vessels_in;
use arm_volume::sources::{atlas_to_world, world_to_atlas};
use arm_volume::superficial::Layers;
use arm_volume::voxels::{VoxelFile, VoxelLabel};
use biomech::geometry::obj::parse_obj;
use biomech::model::Tendon;
use biomech::tissue::outer_faces;
use biomech_arm::cartilage_layers::CartilageLayersDefinition;
use biomech_arm::definition::{MuscleDefinition, Provenance};
use biomech_arm::ligament_solids::LigamentSolidsDefinition;
use biomech_arm::nerves::{NerveFile, NerveSet};
use biomech_arm::Arm;
use glam::{Mat3, Vec3};
use nalgebra::{DVector, Matrix3, Vector3};
use serde::Deserialize;

use super::drape::Drape;
use super::motion::shared_out;
use super::peel;
use super::seat::Seat;

const PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/atlas.bin"));
const INDEX: &str = include_str!(concat!(env!("OUT_DIR"), "/atlas.json"));

/// The labelled volume the skin, fat and fascia are drawn from.
const VOXELS: &str = include_str!("../../../../models/arm/volume/arm-voxels.json");

/// The fingers' skin, fat and fascia, which that volume does not hold.
const FINGERS: &str = include_str!("../../../../models/arm/volume/finger-voxels.json");
/// The same for the back, the neck, the side of the chest and the armpit.
const BACK: &str = include_str!("../../../../models/arm/volume/back-voxels.json");

/// The vessels' centrelines, by which the superficial veins are seated.
const CENTRELINES: &str =
    include_str!("../../../../models/atlas/bodyparts3d/vessels_interim/centrelines.json");

/// The veins that run in the fat under the skin, and how far up the arm they
/// do, as a share of the way from the elbow to the shoulder. The basilic
/// goes deep "a little below the middle of the arm"; in the upper third the
/// cephalic enters the groove between the deltoid and pectoralis major
/// (`gray1918`). Then how thick each is as a share of its width: the mean
/// least over the mean greatest diameter at the elbow, without a tourniquet
/// (`mukai2020`, 20 healthy adults). It was measured there only and is used
/// along the whole vein; the median antebrachial was not measured and has
/// the mean of the three.
const SUPERFICIAL_VEINS: [(&str, Option<f64>, f64); 4] = [
    ("FJ2270_basilic_vein", Some(0.45), 1.7 / 2.5),
    ("FJ2272_cephalic_vein", Some(2.0 / 3.0), 1.7 / 2.7),
    ("FJ2286_median_antebrachial_vein", None, 0.61),
    ("FJ2287_median_cubital_vein", None, 2.3 / 4.4),
];

/// The atlas file of the middle finger's last bone, which ends the line the
/// structures are spread away from.
const MIDDLE_FINGER_TIP: &str = "FJ3196";
/// The bones whose moves the soft tissue of the hand takes: the capitate,
/// which carries the hand, and the thumb's metacarpal.
const SEATED: [&str; 2] = ["FJ3361", "FJ3350"];
/// Structures the seat moves by less than this are left alone, metres.
const LEAST_SEATED: f32 = 0.0002;
/// Sides of the tube drawn round a nerve's line.
pub(super) const TUBE_SIDES: u32 = 12;
/// Radius of the tube of a nerve whose cross-section is not registered,
/// metres. A drawing width, said to be one wherever the nerve is described.
const UNMEASURED_NERVE_RADIUS: f64 = 0.001;
/// The same for a nerve's branch.
const UNMEASURED_BRANCH_RADIUS: f64 = 0.0007;
/// Where a nerve divides. The model carries one line on, to a fingertip or
/// straight through the neck of the humerus to the deltoid's front; from here
/// on the nerve's branches are drawn instead.
const DIVIDES_AT: [(&str, &str); 3] = [
    ("median", "carpal tunnel, distal (division in the palm)"),
    ("ulnar", "bifurcation in Guyon's canal"),
    ("axillary", "quadrangular space, round the surgical neck"),
];
/// Levers shorter than this are left out of a muscle's description, metres.
pub const LEAST_LEVER: f64 = 0.002;

#[derive(Debug, thiserror::Error)]
pub enum CatalogueError {
    #[error("the packed atlas is malformed: {0}")]
    Packed(String),
    #[error("the arm model could not be read: {0}")]
    Model(String),
}

fn model(error: impl std::fmt::Display) -> CatalogueError {
    CatalogueError::Model(error.to_string())
}

/// What kind of tissue a structure is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum System {
    Skin,
    Fat,
    Fascia,
    Muscle,
    Vein,
    Artery,
    Nerve,
    /// The slippery tunnels that tendons run in, and the sacs that let layers
    /// glide over each other.
    Sheath,
    Ligament,
    Cartilage,
    Bone,
}

impl System {
    pub const ALL: [Self; 11] = [
        Self::Skin,
        Self::Fat,
        Self::Fascia,
        Self::Muscle,
        Self::Vein,
        Self::Artery,
        Self::Nerve,
        Self::Sheath,
        Self::Ligament,
        Self::Cartilage,
        Self::Bone,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Skin => "Skin and nails",
            Self::Fat => "Fat",
            Self::Fascia => "Fascia",
            Self::Muscle => "Muscles and their tendons",
            Self::Vein => "Veins",
            Self::Artery => "Arteries",
            Self::Nerve => "Nerves",
            Self::Sheath => "Tendon sheaths and bursae",
            Self::Ligament => "Ligaments, capsule and membranes",
            Self::Cartilage => "Cartilage",
            Self::Bone => "Bones",
        }
    }
}

/// Where in the limb a structure belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Region {
    Shoulder,
    UpperArm,
    Elbow,
    Forearm,
    Hand,
    /// Runs along the limb: the vessels and nerves.
    Along,
    /// Ribs, spine and breastbone, and the muscles from them to the
    /// shoulder blade: not the arm, but what it hangs from.
    Trunk,
}

impl Region {
    pub const ALL: [Self; 7] = [
        Self::Shoulder,
        Self::UpperArm,
        Self::Elbow,
        Self::Forearm,
        Self::Hand,
        Self::Along,
        Self::Trunk,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Shoulder => "shoulder",
            Self::UpperArm => "upper arm",
            Self::Elbow => "elbow",
            Self::Forearm => "forearm",
            Self::Hand => "wrist and hand",
            Self::Along => "along the arm",
            Self::Trunk => "trunk",
        }
    }
}

/// Which way a muscle turns a joint, and the length of its lever there.
#[derive(Clone, Debug, PartialEq)]
pub struct Lever {
    pub action: &'static str,
    /// Metres, always positive.
    pub length: f64,
}

/// One of the model's muscle units: the line a muscle, or a part of a broad
/// one, pulls along.
#[derive(Clone, Debug)]
pub struct Unit {
    pub name: String,
    /// The model's name for it.
    pub muscle: String,
    /// What its path starts and ends on, in words.
    pub ends: [String; 2],
    /// Newtons.
    pub peak_force: f64,
    /// Metres.
    pub fibre_length: f64,
    /// Metres.
    pub tendon_length: f64,
    /// Radians.
    pub pennation: f64,
    /// The joints it turns in the atlas pose, longest lever first; `None`
    /// for a muscle of the shoulder blade, which the fixed-blade model
    /// leaves out.
    pub levers: Option<Vec<Lever>>,
    pub provenance: Vec<Provenance>,
}

/// A nerve that drives a muscle.
#[derive(Clone, Debug, Deserialize)]
pub struct Driver {
    /// Its name today.
    pub name: String,
    /// The model's nerve line, where it has one.
    pub line: Option<String>,
    /// What the source calls it, where that differs.
    pub called: Option<String>,
    /// The spinal nerves the source traces its fibres to.
    pub roots: Vec<String>,
    pub note: Option<String>,
}

/// What drives a muscle, and the passage that says so.
#[derive(Clone, Debug)]
pub struct Supply {
    pub nerves: Vec<Driver>,
    /// The source's id in the registry, the page and its words.
    pub source: String,
    pub page: u32,
    pub text: String,
}

/// `models/arm/nerves/muscle-supply.toml`, which says how it was read.
#[derive(Deserialize)]
struct SupplyFile {
    source: String,
    passage: Vec<Passage>,
}

#[derive(Deserialize)]
struct Passage {
    page: u32,
    text: String,
    supply: Vec<Supplied>,
}

#[derive(Deserialize)]
struct Supplied {
    surfaces: Vec<String>,
    nerves: Vec<Driver>,
}

/// The id of the structure drawn for one of the model's nerve lines.
fn nerve_id(line: &str) -> String {
    format!("{line}_nerve")
}

/// Where a nerve of the shoulder leaves the plexus.
#[derive(Clone, Debug)]
pub struct Leaving {
    /// The place, in words.
    pub from: String,
    /// The id of the nerve whose line is drawn through it.
    pub line: Option<String>,
}

/// One piece of the arm.
#[derive(Clone, Debug)]
pub struct Structure {
    pub id: String,
    pub name: String,
    pub system: System,
    pub region: Region,
    /// Id in the Foundational Model of Anatomy, where the atlas gives one.
    pub concept: Option<String>,
    /// Where the shape comes from, for the reader.
    pub evidence: String,
    pub positions: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
    /// Centre of its surface.
    pub centre: Vec3,
    pub low: Vec3,
    pub high: Vec3,
    pub units: Vec<Unit>,
    /// What drives it, for a muscle.
    pub supply: Option<Supply>,
    /// The id of the nerve it branches from, for a nerve's branch.
    pub parent: Option<String>,
    /// The muscles it ends in, for a nerve's branch, by their surfaces.
    pub into: Vec<String>,
    /// Where it leaves the plexus, for a nerve that is no branch of another
    /// one shown.
    pub leaves: Option<Leaving>,
    /// Where it brings feeling from, for a nerve's branch.
    pub feels: Option<String>,
    /// What a ligament of the shoulder joins.
    pub joins: Option<Joins>,
    /// The surfaces of the muscles and bones that a bursa lies on and goes
    /// with; empty for everything else.
    pub lies_on: Vec<String>,
    /// Whether it is known to run under the deep fascia all its way, so that
    /// it is not carried by the fascia.
    pub deep: bool,
    /// What each value of a shape the project built rests on.
    pub provenance: Vec<Provenance>,
}

impl Structure {
    /// Whether the nerve `id` is one of those that drive this muscle.
    pub fn driven_by(&self, id: &str) -> bool {
        let nerves = self.supply.iter().flat_map(|supply| &supply.nerves);
        nerves
            .filter_map(|nerve| nerve.line.as_deref())
            .any(|line| nerve_id(line) == id)
    }

    /// The volume its surface encloses, cubic metres; `None` for a surface
    /// that is not closed.
    pub fn volume(&self) -> Option<f64> {
        let vertices = self
            .positions
            .iter()
            .map(|p| Vector3::from(p.map(f64::from)))
            .collect();
        let mesh =
            biomech::geometry::mesh::TriangleMesh::new(vertices, self.triangles.clone()).ok()?;
        mesh.topology()
            .is_closed_and_oriented()
            .then(|| mesh.signed_volume().abs())
    }
}

/// A registered source, as the registry cites it.
#[derive(Clone, Debug, Deserialize)]
pub struct Citation {
    pub citation: Option<String>,
    pub doi: Option<String>,
    /// How much of it was read (`full`, `abstract`, ...).
    pub read: Option<String>,
}

pub struct Catalogue {
    pub structures: Vec<Structure>,
    /// The line through the limb that structures are spread away from:
    /// shoulder, elbow, wrist and the tip of the middle finger.
    pub axis: Vec<Vec3>,
    pub sources: HashMap<String, Citation>,
    /// Muscles of the model that have no surface to show.
    pub unseen_muscles: Vec<String>,
}

#[derive(Deserialize)]
struct Index {
    surfaces: Vec<Packed>,
    muscles: Vec<MuscleMesh>,
    sources: HashMap<String, Citation>,
    supply: SupplyFile,
    branches: Vec<Branch>,
    joined: Vec<Joined>,
    built: Vec<BuiltMuscle>,
}

/// A muscle that the atlas lacks, of `models/arm/muscles/latissimus.json`.
#[derive(Deserialize)]
struct BuiltMuscle {
    id: String,
    name: String,
    points_mm: Vec<[f64; 3]>,
    triangles: Vec<[u32; 3]>,
    provenance: Vec<Provenance>,
}

/// A ligament, pulley, sheath, capsule or labrum of
/// `models/arm/ligaments/shoulder-ligaments.json`, `hand-ligaments.json`,
/// `extensor-hoods.json`, `finger-flexors.json` or `wrist-ligaments.json`.
#[derive(Deserialize)]
struct Joined {
    id: String,
    name: String,
    bones: [String; 2],
    points_mm: Vec<[f64; 3]>,
    triangles: Vec<[u32; 3]>,
    /// How far along its strand each point is, from the first bone (0) to
    /// the second (1); empty if both are the same bone, or if it lies across
    /// a joint and does not go from the one to the other.
    along: Vec<f32>,
    /// Absent for a ligament of the shoulder.
    #[serde(default)]
    kind: JoinedKind,
    /// The surfaces of the tendons that a sheath crossing the wrist holds.
    #[serde(default)]
    wraps: Vec<String>,
    /// The surfaces that a bursa lies on.
    #[serde(default)]
    lies_on: Vec<String>,
    /// Whether it is laid on the hand as the model seats it, and not as the
    /// atlas draws it.
    #[serde(default)]
    seated: bool,
    provenance: Vec<Provenance>,
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum JoinedKind {
    #[default]
    Ligament,
    Sheath,
    Cartilage,
    /// A sac between two layers, which goes with what it lies on.
    Bursa,
    /// A finger's nail, which goes with the skin.
    Nail,
}

/// The bodies of the model that a ligament goes from and to.
#[derive(Clone, Debug)]
pub struct Joins {
    pub bones: [String; 2],
    /// How far each of its points is from the first (0) to the second (1);
    /// empty if both are the same bone, or if it lies across a joint and does
    /// not go from the one to the other.
    pub along: Vec<f32>,
    /// The tendons that a sheath goes with, by their surfaces; empty for
    /// what goes with bones.
    pub wraps: Vec<String>,
}

/// A nerve of `branches.json`, `shoulder-nerves.json` or
/// `muscle-nerves.json` in `models/arm/nerves`.
#[derive(Deserialize)]
struct Branch {
    id: String,
    name: String,
    parent: Option<String>,
    leaves: Option<String>,
    from: Option<String>,
    feels: Option<String>,
    /// The surfaces of the muscles it ends in.
    #[serde(default)]
    into: Vec<String>,
    deep: bool,
    diameter_mm: Option<f64>,
    points_mm: Vec<[f64; 3]>,
    provenance: Vec<Provenance>,
}

#[derive(Deserialize)]
struct Packed {
    id: String,
    name: String,
    concept: Option<String>,
    kind: String,
    part: String,
    #[serde(default)]
    generated: bool,
    vertices: usize,
    triangles: usize,
    /// Where and why `extensor-hoods.json` or `finger-flexors.json` lays it
    /// anew on the fingers.
    #[serde(default)]
    reshaped: Vec<Provenance>,
}

#[derive(Deserialize)]
struct MuscleMesh {
    muscle: String,
    mesh: String,
}

/// Reads the packed surfaces one after another.
struct Reader(&'static [u8]);

impl Reader {
    fn words(&mut self, count: usize) -> Result<Vec<[u8; 4]>, CatalogueError> {
        let short = || CatalogueError::Packed("it ends early".into());
        let (taken, rest) = self
            .0
            .split_at_checked(count.checked_mul(4).ok_or_else(short)?)
            .ok_or_else(short)?;
        self.0 = rest;
        Ok(bytemuck::pod_collect_to_vec(taken))
    }
}

/// Groups a flat list in threes.
fn threes<T: Copy>(flat: &[T]) -> Vec<[T; 3]> {
    flat.chunks_exact(3)
        .filter_map(|c| <[T; 3]>::try_from(c).ok())
        .collect()
}

/// Atlas millimetres to world metres (as `biomech_labs` places the bones).
fn to_world(atlas: [f64; 3]) -> Vector3<f64> {
    Vector3::new(-atlas[1], atlas[2], -atlas[0]) * 1e-3
}

/// `text` with underscores as spaces, no "right" in front, and a capital.
fn titled(text: &str) -> String {
    let text = text.replace('_', " ");
    let text = ["Right ", "right "]
        .iter()
        .find_map(|side| text.strip_prefix(side))
        .unwrap_or(&text);
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

fn system_and_region(entry: &Packed) -> Result<(System, Region), CatalogueError> {
    let unknown = || {
        CatalogueError::Packed(format!(
            "{} is a `{}` of `{}`, which the view does not know",
            entry.id, entry.kind, entry.part
        ))
    };
    let region = match entry.part.as_str() {
        "girdle and long bones" => match entry.name.as_str() {
            "clavicle" | "scapula" => Region::Shoulder,
            "humerus" => Region::UpperArm,
            "radius" | "ulna" => Region::Forearm,
            _ => return Err(unknown()),
        },
        "carpals" | "metacarpals" | "phalanges" | "intrinsic hand" => Region::Hand,
        "shoulder" => Region::Shoulder,
        "arm" => Region::UpperArm,
        "forearm" => Region::Forearm,
        "sternum" | "axial origins" | "scapular" => Region::Trunk,
        "membrane and retinaculum" if entry.name.contains("wrist") => Region::Hand,
        "membrane and retinaculum" => Region::Forearm,
        "vessels" => Region::Along,
        _ => return Err(unknown()),
    };
    let system = match (entry.kind.as_str(), entry.part.as_str()) {
        ("bone", _) => System::Bone,
        ("muscle", _) => System::Muscle,
        ("artery", _) => System::Artery,
        ("vein", _) => System::Vein,
        ("other", "membrane and retinaculum") => System::Ligament,
        ("other", "axial origins") => System::Cartilage,
        _ => return Err(unknown()),
    };
    Ok((system, region))
}

/// A shape before it is described: its vertices (world metres) and triangles.
type Shape = (Vec<Vector3<f64>>, Vec<[u32; 3]>);

impl Structure {
    fn new(
        id: String,
        name: String,
        system: System,
        region: Region,
        evidence: String,
        (vertices, triangles): Shape,
    ) -> Self {
        let positions: Vec<[f32; 3]> = vertices
            .iter()
            .map(|v| [v.x as f32, v.y as f32, v.z as f32])
            .collect();
        let mut structure = Self {
            id,
            name,
            system,
            region,
            concept: None,
            evidence,
            positions,
            triangles,
            centre: Vec3::ZERO,
            low: Vec3::ZERO,
            high: Vec3::ZERO,
            units: Vec::new(),
            supply: None,
            parent: None,
            into: Vec::new(),
            leaves: None,
            joins: None,
            lies_on: Vec::new(),
            feels: None,
            deep: false,
            provenance: Vec::new(),
        };
        structure.measure();
        structure
    }

    /// Gives it the same surface in another shape.
    pub(super) fn reshape(&mut self, positions: Vec<[f32; 3]>) {
        self.positions = positions;
        self.measure();
    }

    /// Works out its box and its centre.
    fn measure(&mut self) {
        let (low, high) = self
            .positions
            .iter()
            .map(|p| Vec3::from_array(*p))
            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), p| {
                (low.min(p), high.max(p))
            });
        // The mean of the triangles' centres, each weighted by its area.
        let (mut sum, mut area) = (Vec3::ZERO, 0.0_f32);
        for triangle in &self.triangles {
            let [a, b, c] = triangle.map(|i| {
                self.positions
                    .get(i as usize)
                    .map_or(Vec3::ZERO, |p| Vec3::from_array(*p))
            });
            let weight = (b - a).cross(c - a).length();
            sum += (a + b + c) / 3.0 * weight;
            area += weight;
        }
        self.centre = if area > 0.0 {
            sum / area
        } else {
            (low + high) * 0.5
        };
        (self.low, self.high) = (low, high);
    }
}

/// The outer surface of a solid made of bricks, without its inner nodes.
fn brick_surface(
    nodes: &[[f64; 3]],
    bricks: &[[usize; 8]],
    name: &str,
) -> Result<Shape, CatalogueError> {
    let mut kept: BTreeMap<usize, u32> = BTreeMap::new();
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for corners in outer_faces::triangles(&outer_faces::outer_faces(bricks)) {
        let mut triangle = [0_u32; 3];
        for (slot, node) in triangle.iter_mut().zip(corners) {
            *slot = match kept.get(&node) {
                Some(index) => *index,
                None => {
                    let at = nodes
                        .get(node)
                        .ok_or_else(|| model(format!("{name} has no node {node}")))?;
                    let index = vertices.len() as u32;
                    vertices.push(Vector3::from(*at));
                    kept.insert(node, index);
                    index
                }
            };
        }
        triangles.push(triangle);
    }
    Ok((vertices, triangles))
}

/// How far apart the rings of a tube are at most, metres. The model's nerves
/// run straight between places up to 80 mm apart, and only its rings follow
/// what a tube lies on when the joints move.
const RINGS_APART: f64 = 0.005;

/// A closed tube of `radius` round the line through `course`.
fn tube(course: &[Vector3<f64>], radius: f64) -> Shape {
    let mut line: Vec<Vector3<f64>> = Vec::with_capacity(course.len());
    for point in course {
        let Some(last) = line.last().copied() else {
            line.push(*point);
            continue;
        };
        let span = point - last;
        if span.norm() > 1e-6 {
            let steps = (span.norm() / RINGS_APART).ceil();
            let between = (1..=steps as u32).map(|k| last + span * (f64::from(k) / steps));
            line.extend(between);
        }
    }
    let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
    let mut side = Vector3::zeros();
    for (index, here) in line.iter().enumerate() {
        let before = index.checked_sub(1).and_then(|i| line.get(i));
        let along = (line.get(index + 1).unwrap_or(here) - before.unwrap_or(here)).normalize();
        // The ring is carried along the line with as little twist as it
        // can: the last ring's side, made square to the line here.
        side -= along * side.dot(&along);
        if side.norm() < 1e-9 {
            let least = if along.x.abs() < 0.7 {
                Vector3::x()
            } else {
                Vector3::y()
            };
            side = along.cross(&least);
        }
        side = side.normalize();
        let up = along.cross(&side);
        for k in 0..TUBE_SIDES {
            let angle = std::f64::consts::TAU * f64::from(k) / f64::from(TUBE_SIDES);
            vertices.push(here + (side * angle.cos() + up * angle.sin()) * radius);
        }
    }
    let rings = line.len() as u32;
    for ring in 1..rings {
        for k in 0..TUBE_SIDES {
            let next = (k + 1) % TUBE_SIDES;
            let (low, high) = ((ring - 1) * TUBE_SIDES, ring * TUBE_SIDES);
            triangles.push([low + k, low + next, high + next]);
            triangles.push([low + k, high + next, high + k]);
        }
    }
    if rings > 1 {
        let last = (rings - 1) * TUBE_SIDES;
        for k in 1..TUBE_SIDES - 1 {
            triangles.push([0, k + 1, k]);
            triangles.push([last, last + k, last + k + 1]);
        }
    }
    (vertices, triangles)
}

/// What the model's joint coordinates mean: what a pull that increases the
/// coordinate does, and what one that decreases it does.
fn actions(coordinate: &str) -> Option<[&'static str; 2]> {
    Some(match coordinate {
        "shoulder_flexion" => ["raises the arm forwards", "draws the arm back"],
        "shoulder_abduction" => ["raises the arm sideways", "draws the arm to the side"],
        "shoulder_rotation" => ["turns the arm inwards", "turns the arm outwards"],
        "elbow_flexion" => ["bends the elbow", "straightens the elbow"],
        "forearm_pronation" => ["turns the palm down", "turns the palm up"],
        "wrist_flexion" => ["bends the wrist towards the palm", "bends the wrist back"],
        "wrist_deviation" => [
            "tilts the hand to the little finger's side",
            "tilts the hand to the thumb's side",
        ],
        _ => return None,
    })
}

/// The levers of the arm's muscles with its joints at `pose`, by muscle
/// name.
pub(super) fn levers(
    arm: &Arm,
    pose: &DVector<f64>,
) -> Result<HashMap<String, Vec<Lever>>, CatalogueError> {
    let mut found = HashMap::new();
    for muscle in arm.model.muscles() {
        let state = muscle
            .path
            .state(arm.model.skeleton(), pose)
            .map_err(model)?;
        let mut levers: Vec<Lever> = arm
            .coordinates
            .iter()
            .zip(state.moment_arms.iter())
            .filter(|(_, arm)| arm.abs() >= LEAST_LEVER)
            .filter_map(|(coordinate, arm)| {
                let [up, down] = actions(&coordinate.name)?;
                Some(Lever {
                    action: if *arm > 0.0 { up } else { down },
                    length: arm.abs(),
                })
            })
            .collect();
        levers.sort_by(|a, b| b.length.total_cmp(&a.length));
        found.insert(muscle.name.clone(), levers);
    }
    Ok(found)
}

/// What a muscle's first or last path point is fixed to. With the shoulder
/// blade held still, the model's muscles start from the `thorax` body;
/// the girdle's list says which of those points ride on which bone.
fn end(arm: &Arm, definition: &MuscleDefinition, point: usize) -> String {
    let carried = arm.definition.girdle.iter().flat_map(|g| &g.carried);
    let bone = carried
        .filter(|c| c.muscle == definition.name && c.point == point && c.part.is_none())
        .map(|c| c.bone.as_str())
        .next();
    let body = definition.points.get(point).map(|p| p.body.as_str());
    match (bone, body) {
        (Some(bone), _) => bone.to_owned(),
        (None, Some("thorax")) => "trunk (spine, ribs or breastbone)".to_owned(),
        (None, body) => body.unwrap_or_default().replace('_', " "),
    }
}

fn unit(arm: &Arm, definition: &MuscleDefinition, levers: Option<Vec<Lever>>) -> Unit {
    Unit {
        name: titled(&definition.name),
        muscle: definition.name.clone(),
        ends: [0, definition.points.len().saturating_sub(1)]
            .map(|point| end(arm, definition, point)),
        peak_force: definition.peak_force,
        fibre_length: definition.optimal_fibre_length,
        tendon_length: definition.tendon_slack_length,
        pennation: definition.pennation,
        levers,
        provenance: definition.provenance.clone(),
    }
}

fn ligament_name(name: &str) -> String {
    match name {
        "annular" => "Annular ligament".into(),
        "mcl_anterior_bundle" => "Medial collateral ligament: anterior bundle".into(),
        "mcl_posterior_bundle" => "Medial collateral ligament: posterior bundle".into(),
        "lcl_radial" => "Radial collateral ligament".into(),
        "lcl_lateral_ulnar" => "Lateral ulnar collateral ligament".into(),
        "capsule_anterior" => "Elbow capsule: front".into(),
        "capsule_posterior" => "Elbow capsule: back".into(),
        other => titled(other),
    }
}

fn cartilage_name(name: &str) -> String {
    match name {
        "cartilage_trochlea" => "Cartilage of the trochlea (humerus)".into(),
        "cartilage_capitellum" => "Cartilage of the capitellum (humerus)".into(),
        "cartilage_notch" => "Cartilage of the trochlear notch (ulna)".into(),
        "cartilage_dish" => "Cartilage of the radial head (radius)".into(),
        other => titled(other),
    }
}

impl Structure {
    /// Whether it can be lifted off. The skeleton stays: the bones, and the
    /// rib cartilages that join the ribs to the breastbone.
    pub fn lifts(&self) -> bool {
        self.system != System::Bone
            && !(self.system == System::Cartilage && self.region == Region::Trunk)
    }

    /// Whether it covers what lies under it, as every structure does but the
    /// fat packed into the armpit and the elbow.
    fn covers(&self) -> bool {
        self.system != System::Fat || self.region == Region::Along
    }
}

impl Catalogue {
    /// The order in which the structures can be lifted off, outermost first
    /// ([`peel::order`]).
    pub fn peel_order(&self) -> Result<Vec<peel::Step>, CatalogueError> {
        let pieces: Vec<peel::Piece<'_>> = self
            .structures
            .iter()
            .map(|s| peel::Piece {
                positions: &s.positions,
                triangles: &s.triangles,
                lifts: s.lifts(),
                covers: s.covers(),
            })
            .collect();
        peel::order(&pieces).ok_or_else(|| {
            CatalogueError::Packed(format!("it has more than {} structures", peel::MOST))
        })
    }

    /// Reads and describes every structure.
    pub fn load() -> Result<Self, CatalogueError> {
        // The shapes lie on the arm as drawn; the numbers are the model's,
        // whose shoulder blade moves.
        let arm = Arm::atlas_as_drawn(Tendon::Rigid).map_err(model)?;
        let moving = Arm::atlas(Tendon::Rigid).map_err(model)?;
        let index: Index =
            serde_json::from_str(INDEX).map_err(|e| CatalogueError::Packed(e.to_string()))?;
        let voxels = VoxelFile::from_json(VOXELS).map_err(model)?;
        let mut structures = Self::atlas(&arm, &index)?;
        Self::seat_veins(&arm, &voxels, &mut structures)?;
        structures.extend(Self::built(&index));
        structures.extend(Self::ligaments()?);
        structures.extend(Self::joined(&index, false));
        structures.extend(Self::cartilage()?);
        structures.extend(Self::branches(&index));
        let fingers = VoxelFile::from_json(FINGERS).map_err(model)?;
        let back = VoxelFile::from_json(BACK).map_err(model)?;
        structures.extend(Self::coverings(
            &voxels,
            &[(&fingers, "fingers"), (&back, "back")],
        )?);
        Self::seat_soft(&arm, &mut structures);
        // The wrist's ligaments, the drawn cartilage and the model's nerve
        // lines are laid on its
        // own seated hand.
        structures.extend(Self::joined(&index, true));
        structures.extend(Self::nerves(&arm)?);
        if let Some(drape) = Drape::of(&structures) {
            drape.settle(&mut structures);
        }

        let unseen_muscles = Self::describe_muscles(&moving, &index, &mut structures)?;
        Self::join_nerves(&index.supply, &mut structures)?;
        let joint = |name: &str| {
            arm.body(name)
                .map(|body| {
                    let at = body.reference_origin;
                    Vec3::new(at.x as f32, at.y as f32, at.z as f32)
                })
                .ok_or_else(|| model(format!("the arm has no body `{name}`")))
        };
        let tip = structures
            .iter()
            .find(|s| s.id == MIDDLE_FINGER_TIP)
            .map(|s| s.centre)
            .ok_or_else(|| CatalogueError::Packed(format!("no surface {MIDDLE_FINGER_TIP}")))?;
        Ok(Self {
            axis: vec![joint("humerus")?, joint("ulna")?, joint("hand")?, tip],
            structures,
            sources: index.sources,
            unseen_muscles,
        })
    }

    fn atlas(arm: &Arm, index: &Index) -> Result<Vec<Structure>, CatalogueError> {
        let mut reader = Reader(PACKED);
        let mut structures = Vec::with_capacity(index.surfaces.len());
        for entry in &index.surfaces {
            let (system, region) = system_and_region(entry)?;
            let coordinates: Vec<f64> = reader
                .words(entry.vertices * 3)?
                .into_iter()
                .map(|word| f64::from(f32::from_le_bytes(word)))
                .collect();
            let corners: Vec<u32> = reader
                .words(entry.triangles * 3)?
                .into_iter()
                .map(u32::from_le_bytes)
                .collect();
            let mut evidence = if entry.generated {
                "Generated beside its artery's course in BodyParts3D 4.0: the atlas draws only \
                 one of the pair."
                    .to_owned()
            } else if entry.part == "vessels" {
                "BodyParts3D 4.0, repaired into a closed surface; some vessels are resized to \
                 their measured calibre."
                    .to_owned()
            } else {
                "BodyParts3D 4.0, as the atlas has it.".to_owned()
            };
            let mut shape: Shape = (
                threes(&coordinates).into_iter().map(to_world).collect(),
                threes(&corners),
            );
            if let Some(text) = biomech_arm::bone_surfaces::reshaped(&entry.id) {
                let turn = Matrix3::new(0.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0) * 1e-3;
                let mesh = parse_obj(text)
                    .map_err(model)?
                    .transformed(&turn, &Vector3::zeros())
                    .map_err(model)?
                    .welded();
                shape = (mesh.vertices().to_vec(), mesh.triangles().to_vec());
                evidence = "BodyParts3D 4.0, reshaped by the model to measured proportions \
                            (models/arm/build-report.md)."
                    .into();
            }
            let carpus = arm.definition.carpus.as_ref();
            if let Some((turn, shift)) = carpus.and_then(|carpus| carpus.placement(&entry.id)) {
                for vertex in &mut shape.0 {
                    *vertex = turn * *vertex + shift;
                }
                evidence = "BodyParts3D 4.0, moved by the model to seat it in its joints \
                            (models/arm/build-report.md)."
                    .into();
            }
            let mut structure = Structure::new(
                entry.id.clone(),
                titled(&entry.name),
                system,
                region,
                evidence,
                shape,
            );
            structure.concept.clone_from(&entry.concept);
            if !entry.reshaped.is_empty() {
                structure.evidence.push_str(
                    " On the fingers, where the atlas's cords lie wrong, it is laid anew to measured \
                     places and thicknesses.",
                );
                structure.provenance.clone_from(&entry.reshaped);
            }
            structures.push(structure);
        }
        if !reader.0.is_empty() {
            return Err(CatalogueError::Packed("it holds more than it lists".into()));
        }
        Ok(structures)
    }

    /// The muscles built from measurements because the atlas has none.
    fn built(index: &Index) -> impl Iterator<Item = Structure> + '_ {
        index.built.iter().map(|body| {
            let points = body.points_mm.iter().map(|&p| to_world(p)).collect();
            let mut structure = Structure::new(
                body.id.clone(),
                titled(&body.name),
                System::Muscle,
                Region::Trunk,
                "Built by this project from published attachments, dimensions and volume, laid \
                 over the atlas's trunk and shoulder; the atlas has none."
                    .into(),
                (points, body.triangles.clone()),
            );
            structure.provenance.clone_from(&body.provenance);
            structure
        })
    }

    /// Moves the superficial veins into the fat under the skin
    /// ([`arm_volume::superficial`]).
    fn seat_veins(
        arm: &Arm,
        voxels: &VoxelFile,
        structures: &mut [Structure],
    ) -> Result<(), CatalogueError> {
        let height = |name: &str| {
            let body = arm.body(name);
            body.map(|b| world_to_atlas(b.reference_origin.into())[2])
                .ok_or_else(|| model(format!("the arm has no body `{name}`")))
        };
        let (shoulder, elbow) = (height("humerus")?, height("ulna")?);
        let layers = Layers::of(voxels).map_err(model)?;
        for (id, share, flatness) in SUPERFICIAL_VEINS {
            let vein = structures
                .iter_mut()
                .find(|s| s.id == id)
                .ok_or_else(|| CatalogueError::Packed(format!("no surface {id}")))?;
            let below = share.map(|share| elbow + share * (shoulder - elbow));
            let found = vessels_in(CENTRELINES, &[format!("{id}.obj")]).map_err(model)?;
            for line in found {
                let seated = layers.seated(&line.points, &line.radii, flatness, below);
                let moved = vein.positions.iter().map(|p| {
                    let world = seated.moved(world_to_atlas(p.map(f64::from)));
                    atlas_to_world(world).map(|x| x as f32)
                });
                let moved = moved.collect();
                vein.reshape(moved);
            }
            vein.evidence.push_str(
                " Moved in or out to rest on the deep fascia at the foot of the fat, where \
                 dissection finds it, and flattened as measured at the elbow of resting arms; \
                 its course round the limb and its calibre are the atlas's.",
            );
        }
        Ok(())
    }

    /// Carries the soft tissue of the hand with the bones the model seats
    /// ([`Seat`]).
    fn seat_soft(arm: &Arm, structures: &mut [Structure]) {
        let Some(carpus) = arm.definition.carpus.as_ref() else {
            return;
        };
        let placed = |structure: &Structure| {
            let (turn, shift) = carpus.placement(&structure.id)?;
            let [x, y, z]: [[f64; 3]; 3] = turn.into();
            let column = |c: [f64; 3]| Vec3::from_array(c.map(|x| x as f32));
            let turn = Mat3::from_cols(column(x), column(y), column(z));
            Some((turn, Vec3::from_array(shift.map(|x| x as f32).into())))
        };
        let all = |s: &Structure| s.positions.iter().map(|&p| Vec3::from(p)).collect();
        let mut still: Vec<Vec3> = Vec::new();
        let mut groups = Vec::new();
        for leader in SEATED {
            let Some((turn, shift)) = structures.iter().find(|s| s.id == leader).and_then(placed)
            else {
                return;
            };
            groups.push((Vec::new(), turn, shift));
        }
        for structure in structures.iter().filter(|s| s.system == System::Bone) {
            let Some((turn, shift)) = placed(structure) else {
                still.extend::<Vec<Vec3>>(all(structure));
                continue;
            };
            // The bones that move just as a leader does; the others of the
            // wrist are re-posed one by one inside the soft tissue.
            let same = |of: &(Vec<Vec3>, Mat3, Vec3)| {
                of.1.abs_diff_eq(turn, 1e-5) && of.2.abs_diff_eq(shift, 1e-5)
            };
            if let Some(group) = groups.iter_mut().find(|group| same(group)) {
                let back = turn.transpose();
                let was = structure.positions.iter();
                group.0.extend(was.map(|&p| back * (Vec3::from(p) - shift)));
            }
        }
        let seat = Seat::new(std::iter::once((still, Mat3::IDENTITY, Vec3::ZERO)).chain(groups));
        let elbow = arm.body("ulna");
        let elbow = elbow.map_or(f32::MAX, |body| body.reference_origin.y as f32);
        let soft: Vec<&mut Structure> = structures
            .iter_mut()
            .filter(|s| s.low.y < elbow)
            .filter(|s| !matches!(s.system, System::Bone | System::Cartilage))
            .filter(|s| carpus.placement(&s.id).is_none())
            .collect();
        let moved = shared_out(soft.len(), |k| {
            let was = soft.get(k).map_or(&[][..], |s| &s.positions);
            was.iter()
                .map(|&p| seat.carried(p.into()).to_array())
                .collect::<Vec<_>>()
        });
        for (structure, moved) in soft.into_iter().zip(moved) {
            let far = |(&was, &is): (&[f32; 3], &[f32; 3])| Vec3::from(was).distance(is.into());
            let furthest = structure.positions.iter().zip(&moved).map(far);
            if furthest.fold(0.0, f32::max) > LEAST_SEATED {
                structure.reshape(moved);
                structure.evidence.push_str(
                    " Near the wrist and in the hand it is carried with the bones the model \
                     seats there.",
                );
            }
        }
    }

    /// The ligaments, capsule and labrum of the shoulder and the ligaments,
    /// pulleys and sheaths of the wrist and hand, and the nails, which the
    /// model does not carry.
    fn joined(index: &Index, seated: bool) -> impl Iterator<Item = Structure> + '_ {
        let bodies = index.joined.iter().filter(move |b| b.seated == seated);
        bodies.map(|body| {
            let points = body.points_mm.iter().map(|&p| to_world(p)).collect();
            let system = if body.id == "glenoid_labrum" || body.kind == JoinedKind::Cartilage {
                System::Cartilage
            } else if matches!(body.kind, JoinedKind::Sheath | JoinedKind::Bursa) {
                System::Sheath
            } else if body.kind == JoinedKind::Nail {
                System::Skin
            } else {
                System::Ligament
            };
            let mut structure = Structure::new(
                body.id.clone(),
                body.name.clone(),
                system,
                match body.bones[1].as_str() {
                    "radius" if body.kind == JoinedKind::Bursa => Region::Elbow,
                    "hand" | "proximal_row" | "pisiform" | "ulna" | "radius" => Region::Hand,
                    _ => Region::Shoulder,
                },
                if body.kind == JoinedKind::Nail {
                    "Drawn, not simulated: laid in the skin of the finger to published \
                     dimensions; the atlas has no nails."
                } else {
                    "Drawn, not simulated: laid on the atlas's bones and tendons from published \
                     attachments and dimensions; the atlas has none of its own."
                }
                .into(),
                (points, body.triangles.clone()),
            );
            structure.joins =
                (!matches!(body.kind, JoinedKind::Bursa | JoinedKind::Nail)).then(|| Joins {
                    bones: body.bones.clone(),
                    along: body.along.clone(),
                    wraps: body.wraps.clone(),
                });
            structure.lies_on.clone_from(&body.lies_on);
            structure.provenance.clone_from(&body.provenance);
            structure
        })
    }

    fn ligaments() -> Result<Vec<Structure>, CatalogueError> {
        let definition = LigamentSolidsDefinition::atlas().map_err(model)?;
        definition
            .structures
            .iter()
            .map(|body| {
                let bricks: Vec<[usize; 8]> = body.elements.iter().map(|e| e.nodes).collect();
                let mut structure = Structure::new(
                    body.name.clone(),
                    ligament_name(&body.name),
                    System::Ligament,
                    Region::Elbow,
                    "Built by this project from published attachments and dimensions; the atlas \
                     has no ligaments."
                        .into(),
                    brick_surface(&body.nodes, &bricks, &body.name)?,
                );
                structure.provenance.clone_from(&body.provenance);
                Ok(structure)
            })
            .collect()
    }

    fn cartilage() -> Result<Vec<Structure>, CatalogueError> {
        let definition = CartilageLayersDefinition::atlas().map_err(model)?;
        definition
            .layers
            .iter()
            .map(|layer| {
                let mut structure = Structure::new(
                    layer.name.clone(),
                    cartilage_name(&layer.name),
                    System::Cartilage,
                    Region::Elbow,
                    "Built by this project on the joint surfaces at published thicknesses; the \
                     atlas has no joint cartilage."
                        .into(),
                    brick_surface(&layer.nodes, &layer.elements, &layer.name)?,
                );
                structure.provenance.clone_from(&definition.provenance);
                Ok(structure)
            })
            .collect()
    }

    /// The skin, the fat and the deep fascia. The volume's fillers (loose
    /// tissue between the muscles and round the vessels and nerves) are left
    /// out: they are what is left between the volume's muscles, whose sizes
    /// it corrects, and would not fit the atlas's, which the view shows.
    fn coverings(
        arm: &VoxelFile,
        patches: &[(&VoxelFile, &str)],
    ) -> Result<Vec<Structure>, CatalogueError> {
        let mut whole = None;
        for (patch, _) in patches {
            let under = whole.as_ref().unwrap_or(arm);
            whole = Some(under.overlaid(patch).map_err(model)?);
        }
        let voxels = whole.as_ref().unwrap_or(arm);
        let kinds = [
            ("skin", "Skin", System::Skin, Region::Along),
            (
                "subcutaneous_fat",
                "Fat under the skin",
                System::Fat,
                Region::Along,
            ),
            ("deep_fascia", "Deep fascia", System::Fascia, Region::Along),
            (
                "axillary_fat",
                "Fat of the armpit",
                System::Fat,
                Region::Shoulder,
            ),
            (
                "elbow_fat_pads",
                "Fat pads of the elbow joint",
                System::Fat,
                Region::Elbow,
            ),
            (
                "elbow_fat",
                "Fat in the crook of the elbow",
                System::Fat,
                Region::Elbow,
            ),
        ];
        let build = &|(id, name, system, region): (&str, &str, System, Region)| {
            let label = voxels
                .label(id)
                .ok_or_else(|| model(format!("arm-voxels.json has no label `{id}`")))?;
            // A layer is what lies between the surface round it and the
            // surface round what it covers; the rest are bodies of their own.
            let layers = ["outside", "skin", "subcutaneous_fat", "deep_fascia"];
            let (vertices, triangles) = match layers.iter().position(|layer| *layer == id) {
                Some(depth) => {
                    let (over, with) = layers.split_at(depth);
                    let with = with.first();
                    voxels.between(
                        |l| !over.contains(&l.name.as_str()),
                        |l| !over.contains(&l.name.as_str()) && Some(&l.name.as_str()) != with,
                    )
                }
                None => voxels.between(|l| l.name == id, |_| false),
            };
            let mut structure = Structure::new(
                id.into(),
                name.into(),
                system,
                region,
                "Built by this project, which lays it over the atlas's muscles and bones; the \
                 atlas has none. Its surface is smoothed over about 2 mm, on the fingers over 1."
                    .into(),
                (vertices.into_iter().map(Vector3::from).collect(), triangles),
            );
            let laid = |of: &str, label: &VoxelLabel, rules: &str| Provenance {
                of: of.into(),
                kind: "derived".into(),
                source: label.source.clone(),
                note: format!("{}. Its rule is in {rules}.", titled(&label.tissue)),
            };
            structure.provenance = vec![laid("layer", label, &arm.rules)];
            for (patch, place) in patches {
                if let Some(label) = patch.label(id) {
                    let part = laid(&format!("layer on the {place}"), label, &patch.rules);
                    structure.provenance.push(part);
                }
            }
            Ok(structure)
        };
        // Each takes a second or so, so they are drawn side by side.
        std::thread::scope(|scope| {
            let workers = kinds.map(|kind| scope.spawn(move || build(kind)));
            workers
                .into_iter()
                .map(|worker| match worker.join() {
                    Ok(structure) => structure,
                    // A panic in a worker is a panic here.
                    Err(panic) => std::panic::resume_unwind(panic),
                })
                .collect()
        })
    }

    fn nerves(arm: &Arm) -> Result<Vec<Structure>, CatalogueError> {
        let file = NerveFile::atlas().map_err(model)?;
        let set = NerveSet::on(arm, &file).map_err(model)?;
        file.lines
            .iter()
            .map(|line| {
                let mut course = set
                    .reference_course(arm, &line.name)
                    .ok_or_else(|| model(format!("no nerve line `{}`", line.name)))?
                    .map_err(model)?;
                if let Some((_, end)) = DIVIDES_AT.iter().find(|(name, _)| *name == line.name) {
                    let station = line.stations.iter().find(|s| s.name == *end);
                    let end = station
                        .map(|s| Vector3::from(s.at))
                        .ok_or_else(|| model(format!("no station `{end}` on {}", line.name)))?;
                    let nearest = course
                        .iter()
                        .enumerate()
                        .min_by(|(_, a), (_, b)| (*a - end).norm().total_cmp(&(*b - end).norm()));
                    let kept = nearest.map_or(course.len(), |(index, _)| index + 1);
                    course.truncate(kept);
                }
                let area = line.area.as_ref().and_then(|key| file.areas_m2.get(key));
                let radius = area.map_or(UNMEASURED_NERVE_RADIUS, |area| {
                    (area / std::f64::consts::PI).sqrt()
                });
                let width = if area.is_some() {
                    "drawn as a round tube of its trunk's measured cross-section"
                } else {
                    "its cross-section is not registered, so its width here is only a drawing \
                     width"
                };
                let mut nerve = Structure::new(
                    nerve_id(&line.name),
                    format!("{} nerve", titled(&line.name)),
                    System::Nerve,
                    Region::Along,
                    format!(
                        "The model's nerve line, on landmarks annotated in AnatomicMaps \
                         human-nerves (Apache-2.0); {width}."
                    ),
                    tube(&course, radius),
                );
                nerve.parent = match line.name.as_str() {
                    "anterior_interosseous" => Some(nerve_id("median")),
                    "posterior_interosseous" | "superficial_radial" => Some(nerve_id("radial")),
                    _ => None,
                };
                Ok(nerve)
            })
            .collect()
    }

    /// The nerves' branches, which the model does not carry.
    fn branches(index: &Index) -> impl Iterator<Item = Structure> + '_ {
        index.branches.iter().map(|branch| {
            let course: Vec<_> = branch.points_mm.iter().map(|&p| to_world(p)).collect();
            let radius = branch
                .diameter_mm
                .map_or(UNMEASURED_BRANCH_RADIUS, |across| across / 2000.0);
            let width = if branch.diameter_mm.is_some() {
                "Its thickness is measured."
            } else {
                "Its thickness is only a drawing width."
            };
            let mut structure = Structure::new(
                nerve_id(&branch.id),
                branch.name.clone(),
                System::Nerve,
                Region::Along,
                format!(
                    "Drawn, not simulated: laid through the tissue its sources say it runs in, by \
                     the easiest way between the places they give. {width}"
                ),
                tube(&course, radius),
            );
            structure.parent = branch.parent.as_deref().map(nerve_id);
            structure.leaves = branch.from.clone().map(|from| Leaving {
                from,
                line: branch.leaves.as_deref().map(nerve_id),
            });
            structure.feels.clone_from(&branch.feels);
            structure.into.clone_from(&branch.into);
            structure.deep = branch.deep;
            structure.provenance.clone_from(&branch.provenance);
            structure
        })
    }

    /// The nerve a branch comes from.
    pub fn trunk(&self, index: usize) -> Option<usize> {
        let id = self.structures.get(index)?.parent.as_ref()?;
        self.structures.iter().position(|s| &s.id == id)
    }

    /// The nerve whose line is drawn through the place another leaves the
    /// plexus from. It is no trunk: what the one drives, the other does not.
    pub fn leaves(&self, index: usize) -> Option<usize> {
        let leaving = self.structures.get(index)?.leaves.as_ref()?;
        let line = leaving.line.as_ref()?;
        self.structures.iter().position(|s| &s.id == line)
    }

    /// The branches a nerve gives off, in the catalogue's order.
    pub fn branches_of(&self, index: usize) -> Vec<usize> {
        let id = self.structures.get(index).map(|s| &s.id);
        let structures = self.structures.iter().enumerate();
        structures
            .filter(|(_, s)| s.parent.is_some() && s.parent.as_ref() == id)
            .map(|(branch, _)| branch)
            .collect()
    }

    /// Tells each muscle what drives it.
    fn join_nerves(file: &SupplyFile, structures: &mut [Structure]) -> Result<(), CatalogueError> {
        let lines: Vec<String> = structures
            .iter()
            .filter(|s| s.system == System::Nerve)
            .map(|s| s.id.clone())
            .collect();
        for passage in &file.passage {
            for supplied in &passage.supply {
                for line in supplied.nerves.iter().filter_map(|n| n.line.as_deref()) {
                    if !lines.contains(&nerve_id(line)) {
                        return Err(model(format!("no nerve line `{line}` to drive a muscle")));
                    }
                }
                for id in &supplied.surfaces {
                    let muscle = structures
                        .iter_mut()
                        .find(|s| s.system == System::Muscle && &s.id == id)
                        .ok_or_else(|| CatalogueError::Packed(format!("no muscle {id}")))?;
                    muscle.supply = Some(Supply {
                        nerves: supplied.nerves.clone(),
                        source: file.source.clone(),
                        page: passage.page,
                        text: passage.text.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    /// The structure drawn for a nerve that drives a muscle, if there is one.
    pub fn drawn(&self, nerve: &Driver) -> Option<usize> {
        let id = nerve_id(nerve.line.as_deref()?);
        self.structures.iter().position(|s| s.id == id)
    }

    /// The branches drawn into a muscle.
    pub fn enter(&self, muscle: &str) -> Vec<usize> {
        let structures = self.structures.iter().enumerate();
        structures
            .filter(|(_, s)| s.into.iter().any(|id| id == muscle))
            .map(|(index, _)| index)
            .collect()
    }

    /// What a structure works with, in the catalogue's order: the drawn
    /// nerves that drive a muscle, with those they branch from, or the
    /// muscles a nerve drives, its branches' included.
    pub fn partners(&self, index: usize) -> Vec<usize> {
        let drives = |muscle: &Structure, nerve: usize| {
            let nerves = muscle.supply.iter().flat_map(|supply| &supply.nerves);
            let named = nerves.filter_map(|n| self.drawn(n));
            named.chain(self.enter(&muscle.id)).any(|drawn| {
                std::iter::successors(Some(drawn), |&n| self.trunk(n)).any(|n| n == nerve)
            })
        };
        let Some(chosen) = self.structures.get(index) else {
            return Vec::new();
        };
        self.structures
            .iter()
            .enumerate()
            .filter(|&(other, structure)| match chosen.system {
                System::Muscle => drives(chosen, other),
                System::Nerve => drives(structure, index),
                _ => false,
            })
            .map(|(other, _)| other)
            .collect()
    }

    /// Gives each muscle's surface the units measured from it, and returns
    /// the names of the units that have no surface.
    fn describe_muscles(
        arm: &Arm,
        index: &Index,
        structures: &mut [Structure],
    ) -> Result<Vec<String>, CatalogueError> {
        let mut levers = levers(arm, &arm.reference_pose())?;
        let mut unseen = Vec::new();
        for definition in &arm.muscle_definitions {
            let unit = unit(arm, definition, levers.remove(&definition.name));
            let mesh = index
                .muscles
                .iter()
                .find(|entry| entry.muscle == definition.name)
                .map(|entry| &entry.mesh);
            match structures.iter_mut().find(|s| Some(&s.id) == mesh) {
                Some(structure) => structure.units.push(unit),
                None => unseen.push(unit.name),
            }
        }
        Ok(unseen)
    }
}
