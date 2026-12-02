//! Hand stage H2's geometry and research values (`[hand]` of `spec.toml`;
//! R22c section 7): the digits laid on the atlas hand from the CT joint table
//! (`models/ct/andreassen2026/digit_joints_h2.json`, written by
//! `tools/research/hand2/digit_joints.py`). What it builds is turned into
//! bodies, joints and muscles by `biomech_arm::hand` when the arm is
//! assembled with the hand (`ArmDefinition::with_hand`).
//!
//! **How the CT is laid on the atlas.** Each atlas metacarpal (seated with
//! the hand, `crate::hand_seat`) gets the frame the CT script gives its CT
//! counterpart: the long axis (the principal axis of least inertia, pointed
//! distally), the volar direction (the hand's palmar direction made
//! perpendicular to it) and their cross product. Its base is the proximal
//! end along the long axis. The CT's mean joint centres, axes and lengths
//! (in bone frames, millimetres) are scaled by the atlas third metacarpal's
//! length over the CT's and laid out from the base with every phalanx
//! straight along its metacarpal (each phalanx's CT frame put on the
//! metacarpal's): that is the zero of every coordinate. The reference pose
//! is the posture the atlas draws: each joint turned by the angle between the
//! atlas bones' long axes about the joint's axis. The atlas surfaces are
//! drawn as they are.

use std::collections::BTreeMap;
use std::path::Path;

use biomech::geometry::mesh::TriangleMesh;
use biomech::spatial::rotation_about;
use biomech_arm::definition::{
    ArmDefinition, BodyDefinition, CamDefinition, JointDefinition, JointKind, LandmarkDefinition,
    MuscleDefinition, PathPartDefinition, PointDefinition, Provenance, Surface, WrapDefinition,
    WrapSense,
};
use biomech_arm::hand::{
    phalanx, CmcAngles, Coupling, GripFinger, GripPosture, HandDefinition, HandMuscle, HandTendon,
    JcsAngle, JcsArgument, JointMomentDefinition, PassiveLaw, THUMB_CMC, THUMB_CMC_ABDUCTED,
    THUMB_DISTAL, THUMB_METACARPAL, THUMB_PROXIMAL,
};
use nalgebra::{Matrix3, Vector3};
use serde::Deserialize;
use serde_json::Value;

use crate::atlas::Atlas;
use crate::forearm_mass::solid;
use crate::skeleton::{across, Frames};
use crate::spec::Spec;
use crate::BuildError;

const MM: f64 = 1e-3;

/// A path over a digit's pulleys: its points, its pulleys and what was used.
type Laid = (Vec<PointDefinition>, Vec<WrapDefinition>, Vec<String>);

fn hand_error(message: impl Into<String>) -> BuildError {
    BuildError::Spec(format!("hand: {}", message.into()))
}

fn round(value: f64) -> f64 {
    (value * 1e10).round() / 1e10
}

fn list(v: &Vector3<f64>) -> [f64; 3] {
    [round(v.x), round(v.y), round(v.z)]
}

// ---------------------------------------------------------------- the spec

/// `[hand]`: the individual digits (stage H2).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandSpec {
    /// The CT joint table, from the repository's root.
    pub table: String,
    pub table_note: String,
    /// The finger whose metacarpal scales the CT to the atlas.
    pub scale_by: String,
    pub scale_note: String,
    pub mass_note: String,
    pub pose_note: String,
    /// A tendon's points beside a pulley lie this far outside it, metres.
    pub tendon_clear_m: f64,
    /// How far before and after a joint a tendon's points beside its pulley
    /// lie, along the bone, metres: at the knuckles (on the hand; on the
    /// phalanx) and at the other joints.
    pub knuckle_lead_m: [f64; 2],
    pub joint_lead_m: f64,
    /// The volar soft tissue between a phalanx's bone line and a handle
    /// (hand H2b), metres, and why.
    pub handle_pad_m: f64,
    pub handle_pad_note: String,
    /// A long tendon's first point on the hand is kept where it lies no
    /// further than this share of the way from the wrist to the knuckle;
    /// otherwise a point on the line to it at that share takes its place, so
    /// that the tendon keeps its line across the wrist.
    pub held_share: f64,
    pub range_note: String,
    pub path_note: String,
    pub fingers: BTreeMap<String, FingerSpec>,
    pub thumb: ThumbSpec,
    /// The fingers' measured posture in a power grip on cylinders (hand
    /// H2c), from which the grip's posture on the grasp's handle is
    /// interpolated.
    pub grip_posture: GripPostureSpec,
    /// The fingers' measured shares of a maximal power grip's force on
    /// cylinders (hand H2f), from which the grip law's steering on the
    /// handle is interpolated.
    pub grip_shares: GripSharesSpec,
    pub tendons: Vec<HandTendonSpec>,
    pub intrinsics: Vec<IntrinsicSpec>,
    pub passive: Vec<PassiveSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FingerSpec {
    pub metacarpal: String,
    pub proximal: String,
    pub middle: String,
    pub distal: String,
    /// Ranges in degrees, flexion (or radial deviation) positive.
    pub mcp_flexion_deg: [f64; 2],
    pub mcp_deviation_deg: [f64; 2],
    pub pip_flexion_deg: [f64; 2],
    pub dip_flexion_deg: [f64; 2],
}

/// `[hand.grip_posture]`: measured flexion of each finger's three joints
/// while gripping cylinders of several diameters, mean and SD per diameter.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GripPostureSpec {
    pub source: String,
    /// The subjects and the method (the data policy's metadata).
    pub subjects: String,
    /// The cylinders' diameters, rising.
    pub diameters_mm: Vec<f64>,
    /// Per finger: `[mean, sd]` degrees at each diameter, for the MCP, PIP
    /// and DIP.
    pub fingers: BTreeMap<String, GripFingerSpec>,
    pub note: String,
    /// Hand round H2u (staged): the strength tests solve the fingers'
    /// posture on the handle under load in place of the measured one.
    #[serde(default)]
    pub under_load: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GripFingerSpec {
    pub mcp_deg: Vec<[f64; 2]>,
    pub pip_deg: Vec<[f64; 2]>,
    pub dip_deg: Vec<[f64; 2]>,
}

/// `[hand.grip_shares]`: each finger's measured share of the four fingers'
/// summed normal force in a maximal power grip on cylinders of several
/// diameters (hand H2f).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GripSharesSpec {
    pub source: String,
    /// The subjects and the method (the data policy's metadata).
    pub subjects: String,
    /// The cylinders' diameters, rising.
    pub diameters_mm: Vec<f64>,
    /// Per finger: its share at each diameter, per cent.
    pub fingers: BTreeMap<String, Vec<f64>>,
    pub note: String,
}

/// Where `diameter_mm` lies between the two of `d` (rising) that bracket
/// it: the lower one's index and the fraction of the way to the next.
fn bracket(d: &[f64], diameter_mm: f64, what: &str) -> Result<(usize, f64), BuildError> {
    let upper = d
        .iter()
        .position(|&x| x >= diameter_mm)
        .filter(|&k| k > 0)
        .ok_or_else(|| {
            hand_error(format!(
                "the {what}'s cylinders do not bracket the handle's {diameter_mm} mm"
            ))
        })?;
    Ok((
        upper - 1,
        (diameter_mm - d[upper - 1]) / (d[upper] - d[upper - 1]),
    ))
}

/// The measured shares interpolated to a handle `diameter_mm` across,
/// linearly in the diameter between the two measured cylinders that
/// bracket it, and normalised to sum to 1 (derived), written into
/// `fingers`.
fn grip_shares(
    spec: &GripSharesSpec,
    diameter_mm: f64,
    fingers: &mut [GripFinger],
) -> Result<(), BuildError> {
    let d = &spec.diameters_mm;
    let (low, t) = bracket(d, diameter_mm, "grip shares")?;
    if spec.fingers.values().any(|v| v.len() != d.len()) {
        return Err(hand_error("a grip share row has the wrong length"));
    }
    let at = |values: &[f64]| values[low] + t * (values[low + 1] - values[low]);
    let mut shares = Vec::new();
    for finger in fingers.iter() {
        let found = spec
            .fingers
            .get(&finger.finger)
            .ok_or_else(|| hand_error(format!("no grip share for the {} finger", finger.finger)))?;
        shares.push(at(found));
    }
    let total: f64 = shares.iter().sum();
    if total <= 0.0 {
        return Err(hand_error("the grip shares sum to nothing"));
    }
    for (finger, share) in fingers.iter_mut().zip(shares) {
        finger.share = Some(round(share / total));
    }
    Ok(())
}

/// The measured means interpolated to a handle `diameter_mm` across:
/// linearly in the diameter between the two measured cylinders that
/// bracket it (derived).
fn grip_posture(spec: &GripPostureSpec, diameter_mm: f64) -> Result<Vec<GripFinger>, BuildError> {
    let d = &spec.diameters_mm;
    let (low, t) = bracket(d, diameter_mm, "grip posture")?;
    let high = low + 1;
    let at = |values: &[[f64; 2]]| -> Result<f64, BuildError> {
        if values.len() != d.len() {
            return Err(hand_error("a grip posture row has the wrong length"));
        }
        Ok(round(
            (values[low][0] + t * (values[high][0] - values[low][0])).to_radians(),
        ))
    };
    let mut out = Vec::new();
    for finger in ["index", "middle", "ring", "little"] {
        let found = spec
            .fingers
            .get(finger)
            .ok_or_else(|| hand_error(format!("no grip posture for the {finger} finger")))?;
        out.push(GripFinger {
            finger: finger.into(),
            mcp_flexion: at(&found.mcp_deg)?,
            pip_flexion: at(&found.pip_deg)?,
            dip_flexion: at(&found.dip_deg)?,
            share: None,
        });
    }
    Ok(out)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThumbSpec {
    pub metacarpal: String,
    pub proximal: String,
    pub distal: String,
    pub trapezium: String,
    pub second_metacarpal: String,
    /// Hand H2i: crisco2015's trapezial frame and CMC axes carried onto
    /// the atlas trapezium (`thumb_cmc_on_atlas_trapezium.json`, written by
    /// `tools/research/h2i/h2i_cmc_axes.py`), in the trapezium file's own
    /// atlas millimetres: what is fixed in the trapezium is laid on it.
    pub cmc_axes: String,
    pub cmc_axes_note: String,
    pub cmc_flexion_deg: [f64; 2],
    pub cmc_abduction_deg: [f64; 2],
    /// The CMC's axial rotation (hand H2d), internal rotation (pronation)
    /// positive.
    pub cmc_rotation_deg: [f64; 2],
    pub cmc_rotation_note: String,
    pub mcp_flexion_deg: [f64; 2],
    pub mcp_abduction_deg: [f64; 2],
    pub ip_flexion_deg: [f64; 2],
}

/// A long tendon to a digit.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandTendonSpec {
    pub name: String,
    pub from: String,
    pub digit: String,
    /// The bone it ends on: `proximal`, `middle`, `distal` or `metacarpal`
    /// (the thumb's).
    pub ends: String,
    /// Its share of `from` is this over the sum of the same muscle's
    /// tendons' (Holzbaur's per-compartment forces, N).
    pub weight: f64,
    /// Moment arms by joint, mm, positive flexing (abducting; deviating
    /// radially): `mcp_flexion`, `mcp_deviation` (`mcp_abduction` on the
    /// thumb), `pip_flexion`, `dip_flexion`, `cmc_flexion`,
    /// `cmc_abduction`, `ip_flexion`.
    pub arms_mm: BTreeMap<String, f64>,
    /// Joints whose pulley lies on the CT's dorsal bony floor plus this band
    /// (mm), in place of a moment arm (the extensor's hood, R22c section 4).
    #[serde(default)]
    pub on_floor: Vec<String>,
    #[serde(default)]
    pub band_mm: f64,
    /// Measured moment-arm curves by joint (`franko2011` Table 2), which the
    /// pulley there follows through a cam (hand H2b).
    #[serde(default)]
    pub curves: BTreeMap<String, CurveSpec>,
    /// With a network the tendon ends in the extensor hood over the
    /// proximal phalanx and its tension divides there (hand H2b).
    #[serde(default)]
    pub network: Option<NetworkSpec>,
    /// Its measured line across the thumb CMC's axial rotation (hand H2g).
    #[serde(default)]
    pub measured: Option<MeasuredLineSpec>,
    /// Where its sheath's pulleys hold it either side of a joint, by joint
    /// (hand H2l), in place of the joint's leads.
    #[serde(default)]
    pub held: BTreeMap<String, HeldSpec>,
    pub source: String,
    pub note: String,
}

/// Where a flexor's sheath holds it either side of a joint (hand H2l): its
/// path's points beside the joint's pulley. The held pulley stands for the
/// sheath's pulleys together; its points must lie far enough apart that
/// the turn the joint's range gives never carries one past the other (the
/// thumb's MCP, with the 4 mm leads, did so at 28° of flexion).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeldSpec {
    /// The point before the joint, mm along the bone from the joint's
    /// centre (the joint's lead when absent).
    #[serde(default)]
    pub before_mm: Option<f64>,
    /// The point after it, as a share of the next bone's length (joint
    /// centre to joint centre) from the joint's centre.
    pub after_share: f64,
}

/// A thumb muscle's measured line (hand H2g; `mirakhorlo2016data`, mapped by
/// `tools/research/h2g/h2g_thenar_map.py`): points in frames fixed to the
/// bones, divided by the bone's length.
///
/// - `origin`: the origin, fixed to the hand, in the third metacarpal's
///   frame (base; long axis distal; towards the second metacarpal's base,
///   square to it; their cross product): the path's first point.
/// - `proximal`, `distal`: two points of the measured line in the first
///   metacarpal's frame (base; long axis distal; the thumb MCP's flexion
///   axis square to it; their cross product). `distal` is fixed to the
///   metacarpal; `proximal` is laid, at the CMC's zero, on the link before
///   the axial rotation, so that the line across that rotation is the
///   measured one. The CMC's flexion and abduction stay on their pulleys
///   (smutz1998's moment arms); a muscle that ends on the metacarpal ends
///   at `distal`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasuredLineSpec {
    #[serde(default)]
    pub origin: Option<[f64; 3]>,
    pub proximal: [f64; 3],
    pub distal: [f64; 3],
    /// The measured line's lever about the first metacarpal's long axis,
    /// internal rotation positive, in the measured bone (mm): reported.
    pub rotation_mm: f64,
    pub source: String,
    pub note: String,
}

/// A measured line laid on the model (hand H2g): world points in the
/// reference pose.
struct Line {
    origin: Option<Vector3<f64>>,
    /// On the link before the CMC's axial rotation.
    proximal: Vector3<f64>,
    /// On the first metacarpal.
    distal: Vector3<f64>,
    /// The donor's lever about the axial rotation, mm (reported).
    rotation_mm: f64,
}

/// A moment arm against joint angle: `a θ² + b θ + c` mm, θ in radians over
/// the fitted range.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurveSpec {
    pub arm_mm: [f64; 3],
    pub range_rad: [f64; 2],
}

/// The minimal extensor network a tendon feeds (R22c section 4, hand H2b):
/// from the hood over the proximal phalanx, `central` of its tension runs
/// on as the central slip over the PIP's dorsal pulley to the middle
/// phalanx, `terminal` as the lateral bands, past the PIP on its axis and
/// over the DIP's dorsal pulley to the distal phalanx as the terminal
/// tendon; the rest ends on the proximal phalanx.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkSpec {
    pub central: f64,
    pub terminal: f64,
    /// The bands lie this far outside the CT's dorsal bony floor, mm.
    pub band_mm: f64,
    pub source: String,
    pub note: String,
}

/// An intrinsic muscle: a line from the hand to a digit over the same
/// pulleys as the long tendons.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntrinsicSpec {
    pub name: String,
    pub digit: String,
    pub ends: String,
    pub pcsa_cm2: f64,
    pub optimal_fibre_mm: f64,
    /// Where it arises: this far before its first joint along the bone, mm
    /// (chosen), unless its origin is `measured`.
    #[serde(default)]
    pub origin_mm: Option<f64>,
    pub arms_mm: BTreeMap<String, f64>,
    /// The coordinate over whose range its operating length is set.
    pub sweep: String,
    pub tendon: String,
    #[serde(default)]
    pub network: Option<NetworkSpec>,
    /// The long tendon its origin rides on (a lumbrical on its profundus
    /// slip): the origin lies on that tendon's line in the palm, and moves
    /// with it (hand H2b).
    #[serde(default)]
    pub rides_on: Option<String>,
    /// Its measured attachments and line (hand H2g).
    #[serde(default)]
    pub measured: Option<MeasuredLineSpec>,
    /// Where the tissue holds it either side of a joint, by joint, in place
    /// of the joint's leads (hand H2q: flexor pollicis brevis's insertion
    /// past the thumb's MCP, as hand H2l held the long flexors).
    #[serde(default)]
    pub held: BTreeMap<String, HeldSpec>,
    pub source: String,
    pub note: String,
}

/// A joint's own passive moment.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassiveSpec {
    /// The joint, as in a tendon's `arms_mm`, and the digits it is for.
    pub joint: String,
    pub digits: Vec<String>,
    /// Double-exponential fits (`shi2020`'s form, degrees, N·m), averaged.
    #[serde(default)]
    pub fits: Vec<[f64; 6]>,
    /// Otherwise linear: stiffness, rest, and walls (at the coordinate's
    /// range unless given) of a further stiffness.
    #[serde(default)]
    pub stiffness_nm_per_deg: f64,
    #[serde(default)]
    pub rest_deg: f64,
    #[serde(default)]
    pub walls_deg: Option<[f64; 2]>,
    #[serde(default)]
    pub wall_nm_per_deg: f64,
    /// A two-sided law (hand H2d): under the rest this stiffness and wall,
    /// `stiffness_nm_per_deg` and `wall_nm_per_deg` over it.
    #[serde(default)]
    pub below_nm_per_deg: Option<f64>,
    #[serde(default)]
    pub wall_below_nm_per_deg: Option<f64>,
    /// The joints of the same digit the rest follows, and how far per
    /// degree (hand H2d).
    #[serde(default)]
    pub coupled: Vec<CouplingSpec>,
    /// Hand H2q: the law (rest, walls and stiffness) is of the thumb CMC's
    /// measured angle of the same name ([`CmcAngles`]), in which
    /// `kalshoven2024` measured it, not of the coordinate.
    #[serde(default)]
    pub jcs: bool,
    pub source: String,
    pub note: String,
}

/// One joint a passive law's rest follows.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CouplingSpec {
    pub joint: String,
    /// Degrees of rest per degree of that joint.
    pub slope: f64,
}

// ---------------------------------------------------------------- geometry

/// A rigid motion `x ↦ r x + t`.
#[derive(Clone, Copy, Debug)]
struct Motion {
    r: Matrix3<f64>,
    t: Vector3<f64>,
}

impl Motion {
    fn identity() -> Self {
        Self {
            r: Matrix3::identity(),
            t: Vector3::zeros(),
        }
    }

    /// The turn by `angle` about `axis` through `centre`.
    fn about(centre: &Vector3<f64>, axis: &Vector3<f64>, angle: f64) -> Self {
        let r = rotation_about(&axis.normalize(), angle);
        Self {
            r,
            t: centre - r * centre,
        }
    }

    /// `self ∘ other`: `other` first.
    fn then_inner(&self, other: &Motion) -> Self {
        Self {
            r: self.r * other.r,
            t: self.r * other.t + self.t,
        }
    }

    fn point(&self, x: &Vector3<f64>) -> Vector3<f64> {
        self.r * x + self.t
    }

    fn direction(&self, v: &Vector3<f64>) -> Vector3<f64> {
        self.r * v
    }
}

/// An atlas bone: volume, centroid, unit inertia, long axis and its reach.
struct Bone {
    mesh: TriangleMesh,
    centroid: Vector3<f64>,
    unit_inertia: Matrix3<f64>,
    long: Vector3<f64>,
    low: f64,
}

/// The bone in `file`, its long axis pointed away from `from`.
fn bone(atlas: &Atlas, file: &str, from: &Vector3<f64>) -> Result<Bone, BuildError> {
    let mesh = atlas.mesh(file)?;
    let (volume, centroid, inertia) = solid(&mesh)?;
    let eigen = inertia.symmetric_eigen();
    let least = (0..3)
        .min_by(|&a, &b| eigen.eigenvalues[a].total_cmp(&eigen.eigenvalues[b]))
        .unwrap_or(0);
    let mut long: Vector3<f64> = eigen.eigenvectors.column(least).into_owned().normalize();
    if long.dot(&(centroid - from)) < 0.0 {
        long = -long;
    }
    let low = mesh
        .vertices()
        .iter()
        .map(|v| (v - centroid).dot(&long))
        .fold(f64::INFINITY, f64::min);
    Ok(Bone {
        mesh,

        centroid,
        unit_inertia: inertia / volume,
        long,
        low,
    })
}

/// A least-squares sphere through `points`: centre and radius.
fn sphere(points: &[Vector3<f64>]) -> Option<(Vector3<f64>, f64)> {
    let mut normal = nalgebra::Matrix4::<f64>::zeros();
    let mut right = nalgebra::Vector4::<f64>::zeros();
    for p in points {
        let row = nalgebra::Vector4::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z, 1.0);
        normal += row * row.transpose();
        right += row * p.norm_squared();
    }
    let s = normal.lu().solve(&right)?;
    let centre = Vector3::new(s[0], s[1], s[2]);
    Some((centre, (s[3] + centre.norm_squared()).sqrt()))
}

/// The atlas metacarpal head's sphere centre (R22c's method: the vertices
/// within 8 mm of the distal end whose normals face distally), a check on
/// the CT-placed centre.
fn head_centre(bone: &Bone) -> Option<Vector3<f64>> {
    let normals = bone.mesh.vertex_normals();
    let high = bone
        .mesh
        .vertices()
        .iter()
        .map(|v| (v - bone.centroid).dot(&bone.long))
        .fold(f64::NEG_INFINITY, f64::max);
    let chosen: Vec<Vector3<f64>> = bone
        .mesh
        .vertices()
        .iter()
        .zip(&normals)
        .filter(|(v, n)| {
            (*v - bone.centroid).dot(&bone.long) > high - 0.008 && n.dot(&bone.long) > 0.0
        })
        .map(|(v, _)| *v)
        .collect();
    sphere(&chosen).map(|(centre, _)| centre)
}

/// The table's numbers.
struct Table(Value);

impl Table {
    fn read(root: &Path, path: &str) -> Result<Self, BuildError> {
        let file = root.join(path);
        let text = std::fs::read_to_string(&file).map_err(|source| BuildError::Read {
            path: file.clone(),
            source,
        })?;
        serde_json::from_str(&text)
            .map(Table)
            .map_err(|source| BuildError::Json { path: file, source })
    }

    fn at(&self, path: &[&str]) -> Result<&Value, BuildError> {
        let mut here = self
            .0
            .get("mean")
            .ok_or_else(|| hand_error("the table has no mean"))?;
        for key in path {
            here = here
                .get(*key)
                .ok_or_else(|| hand_error(format!("the table has no {}", path.join("."))))?;
        }
        Ok(here)
    }

    fn number(&self, path: &[&str]) -> Result<f64, BuildError> {
        self.at(path)?
            .as_f64()
            .ok_or_else(|| hand_error(format!("{} is not a number", path.join("."))))
    }

    /// A vector in a bone frame (`frame` columns: long, volar, their cross).
    fn vector(&self, path: &[&str], frame: &Matrix3<f64>) -> Result<Vector3<f64>, BuildError> {
        let found = self.at(path)?;
        let get = |i: usize| {
            found
                .get(i)
                .and_then(Value::as_f64)
                .ok_or_else(|| hand_error(format!("{} is not a vector", path.join("."))))
        };
        Ok(frame * Vector3::new(get(0)?, get(1)?, get(2)?))
    }

    fn volume(&self, bone: &str) -> Result<f64, BuildError> {
        self.number(&["volume_mm3", bone])
    }
}

/// Hand H2i: the thumb CMC's trapezial frame and axes in the atlas
/// trapezium's own millimetres (the table's `mean`), laid where the
/// trapezium is: through its carpal seat, when the hand is seated, and the
/// atlas's world transform.
struct CmcOnTrapezium {
    table: Table,
    rotation: Matrix3<f64>,
    translation: Vector3<f64>,
    /// The hand's rigid move onto the mean radius (own-mesh stage 3;
    /// identity on the atlas bones).
    hand_rotation: Matrix3<f64>,
    hand_translation: Vector3<f64>,
}

impl CmcOnTrapezium {
    fn read(root: &Path, path: &str, atlas: &Atlas, trapezium: &str) -> Result<Self, BuildError> {
        let table = Table::read(root, path)?;
        let (rotation, translation) = atlas
            .seat()
            .and_then(|seat| seat.placements().get(trapezium).copied())
            .unwrap_or((Matrix3::identity(), Vector3::zeros()));
        Ok(Self {
            table,
            rotation,
            translation,
            hand_rotation: atlas.hand_rotation(),
            hand_translation: atlas.on_hand(&Vector3::zeros()),
        })
    }

    fn raw(&self, key: &str) -> Result<Vector3<f64>, BuildError> {
        self.table.vector(&[key], &Matrix3::identity())
    }

    /// A point of the table, in the world frame (metres).
    fn point(&self, key: &str) -> Result<Vector3<f64>, BuildError> {
        let seated = self.rotation * self.raw(key)? + self.translation;
        // On the mean bones the hand's rigid move follows the seat.
        Ok(self.hand_point(&(crate::atlas::to_world_axes() * seated * MM)))
    }

    /// A direction of the table, in the world frame.
    fn direction(&self, key: &str) -> Result<Vector3<f64>, BuildError> {
        Ok(
            (self.hand_rotation * crate::atlas::to_world_axes() * self.rotation * self.raw(key)?)
                .normalize(),
        )
    }

    fn hand_point(&self, x: &Vector3<f64>) -> Vector3<f64> {
        self.hand_rotation * x + self.hand_translation
    }
}

/// One joint of a digit in its zero pose.
#[derive(Clone)]
struct Joint {
    coordinate: String,
    centre: Vector3<f64>,
    axis: Vector3<f64>,
    angle: f64,
    range: [f64; 2],
}

impl Joint {
    fn turn(&self) -> Motion {
        Motion::about(&self.centre, &self.axis, self.angle)
    }
}

/// One crossing of a joint by a tendon: the pulley on `parent`, from
/// `parent` to `child`.
struct Crossing<'a> {
    parent: String,
    child: String,
    joint: &'a Joint,
    /// The parent's and child's motions from the zero pose to the
    /// reference pose.
    on_parent: Motion,
    on_child: Motion,
    /// The tendon's direction past the joint (zero pose).
    along: Vector3<f64>,
    /// A sideways offset's axis and moment arm (the knuckle's deviation).
    side: Option<(Vector3<f64>, f64)>,
    lead: [f64; 2],
}

/// The points either side of a pulley and the pulley, for a moment arm `arm`
/// (metres, positive turning the child the coordinate's positive way).
fn cross(
    crossing: &Crossing<'_>,
    arm: f64,
    clear: f64,
    friction: f64,
    curve: Option<(&CurveSpec, &str)>,
) -> Result<(PointDefinition, WrapDefinition, PointDefinition), BuildError> {
    let joint = crossing.joint;
    let a = joint.axis.normalize();
    let t = across(&crossing.along, &a);
    let radius = arm.abs();
    if radius < 1e-5 {
        return Err(hand_error(format!(
            "a moment arm of {:.2} mm at {} is too small for a pulley",
            arm / MM,
            joint.coordinate
        )));
    }
    // The tendon pulls the child back along `t` from the side `n`: the moment
    // −(n × t) per unit tension, along `a` for a flexing arm.
    let n = a.cross(&t).normalize() * arm.signum();
    let sideways = crossing
        .side
        .map(|(axis, side_arm)| axis.normalize().cross(&t) * side_arm)
        .unwrap_or_else(Vector3::zeros);
    let off = n * (radius + clear) + sideways;
    let before = joint.centre - t * crossing.lead[0] + off;
    let after = joint.centre + t * crossing.lead[1] + off;
    let way = a.dot(&n.cross(&t));
    // The turn from the point before to the point after, about the axis in
    // the pulley's sense, at the coordinate's range ends: the child turns
    // with the coordinate from its zero pose.
    let e1 = across(&(before - joint.centre), &a);
    let e2 = a.cross(&e1);
    let angle = |p: &Vector3<f64>| {
        let flat = p - joint.centre;
        flat.dot(&e2).atan2(flat.dot(&e1))
    };
    let mut straight = way * angle(&after);
    while straight <= -std::f64::consts::PI {
        straight += 2.0 * std::f64::consts::PI;
    }
    while straight > std::f64::consts::PI {
        straight -= 2.0 * std::f64::consts::PI;
    }
    let turn = |q: f64| straight + way * q;
    let (low, high) = (turn(joint.range[0]), turn(joint.range[1]));
    let least_turn = (low.min(high) + low.max(high)) / 2.0 - std::f64::consts::PI;
    let parent = &crossing.on_parent;
    // A measured curve: the cam's zero is where the point after the pulley
    // lies with the joint at zero, the child turned as the parent.
    let cam = curve.map(|(found, source)| CamDefinition {
        moment_arm: found.arm_mm.map(|c| round(c * MM)),
        range: found.range_rad,
        pulley: round(arm),
        zero: list(&across(
            &parent.direction(&(after - joint.centre)),
            &parent.direction(&a),
        )),
        source: source.to_string(),
    });
    Ok((
        PointDefinition {
            body: crossing.parent.clone(),
            at: list(&parent.point(&before)),
        },
        WrapDefinition {
            after_point: 0,
            body: crossing.parent.clone(),
            surface: Surface::Cylinder {
                point: list(&parent.point(&joint.centre)),
                axis: list(&parent.direction(&a)),
                radius: round(radius),
                sense: if way > 0.0 {
                    WrapSense::Positive
                } else {
                    WrapSense::Negative
                },
                least_turn: round(least_turn),
                ends: None,
                held: true,
                rims: false,
                friction,
                cam,
            },
        },
        PointDefinition {
            body: crossing.child.clone(),
            at: list(&crossing.on_child.point(&after)),
        },
    ))
}

/// A digit laid out: its joints in order from the hand, each joint's child
/// body, the motions of the bodies to the reference pose, and its long axis
/// in the zero pose.
struct Digit {
    joints: Vec<Joint>,
    /// `(name, the index of its last joint, motion to the reference pose)`.
    bodies: Vec<(String, usize, Motion)>,
    along: Vector3<f64>,
}

impl Digit {
    fn motion(&self, body: &str) -> Motion {
        self.bodies
            .iter()
            .find(|(name, _, _)| name == body)
            .map(|found| found.2)
            .unwrap_or_else(Motion::identity)
    }

    fn joint(&self, coordinate: &str) -> Option<&Joint> {
        self.joints.iter().find(|j| j.coordinate == coordinate)
    }
}

/// The signed angle about `axis` from `from` to `to`.
fn angle_about(axis: &Vector3<f64>, from: &Vector3<f64>, to: &Vector3<f64>) -> f64 {
    let (a, b) = (across(from, axis), across(to, axis));
    axis.dot(&a.cross(&b)).atan2(a.dot(&b))
}

fn degrees(range: [f64; 2]) -> [f64; 2] {
    range.map(f64::to_radians)
}

/// Checks that a drawn angle lies in its range.
fn within(coordinate: &str, angle: f64, range: [f64; 2]) -> Result<(), BuildError> {
    if (range[0]..=range[1]).contains(&angle) {
        Ok(())
    } else {
        Err(hand_error(format!(
            "the atlas draws {coordinate} at {:.1}°, outside its range {:.1}° to {:.1}°",
            angle.to_degrees(),
            range[0].to_degrees(),
            range[1].to_degrees()
        )))
    }
}

/// The hand, or `None` when the specification has none.
pub fn build(
    atlas: &Atlas,
    spec: &Spec,
    root: &Path,
    definition: &ArmDefinition,
    frames: &Frames,
    notes: &mut Vec<String>,
) -> Result<Option<HandDefinition>, BuildError> {
    let Some(hand) = &spec.hand else {
        return Ok(None);
    };
    let table = Table::read(root, &hand.table)?;
    let landmark = |name: &str| {
        definition
            .landmarks
            .iter()
            .find(|mark| mark.name == name)
            .map(|mark| Vector3::new(mark.at[0], mark.at[1], mark.at[2]))
            .ok_or_else(|| hand_error(format!("no landmark {name}")))
    };
    let grip = landmark("grip")?;
    let along = (frames.knuckle - frames.wrist).normalize();
    let palmar = across(&(grip - (frames.wrist + frames.knuckle) / 2.0), &along);
    let palm = definition
        .bodies
        .iter()
        .find(|body| body.name == "hand")
        .ok_or_else(|| hand_error("no hand"))?;
    let capitate = atlas.mesh("FJ3361").and_then(|mesh| solid(&mesh))?.1;

    // The scale: the atlas third metacarpal's length, base to the
    // CT-placed head centre, over the CT's.
    let scale_spec = hand
        .fingers
        .get(&hand.scale_by)
        .ok_or_else(|| hand_error(format!("no finger {}", hand.scale_by)))?;
    let third = bone(atlas, &scale_spec.metacarpal, &capitate)?;
    let ct_third = table.number(&["fingers", &hand.scale_by, "metacarpal", "length"])?;
    let atlas_head =
        head_centre(&third).ok_or_else(|| hand_error("no head on the third metacarpal"))?;
    let base_third = third.centroid + third.long * third.low;
    let atlas_length = (atlas_head - base_third).norm();
    let scale = atlas_length / (ct_third * MM);
    notes.push(format!(
        "Hand (H2): the atlas third metacarpal is {:.1} mm from its base to its head's sphere centre against the CT hands' {:.1} mm, so every CT length is scaled by {:.4}. {}",
        atlas_length / MM,
        ct_third,
        scale,
        hand.scale_note
    ));

    // Masses: the hand segment's mass shared as the CT hands' bone volumes.
    let all_bones = table
        .at(&["volume_mm3"])?
        .as_object()
        .ok_or_else(|| hand_error("no volumes"))?
        .values()
        .filter_map(Value::as_f64)
        .sum::<f64>();
    let share =
        |ct_bone: &str| -> Result<f64, BuildError> { Ok(table.volume(ct_bone)? / all_bones) };

    let mut bodies: Vec<BodyDefinition> = Vec::new();
    let mut landmarks = Vec::new();
    let mut digits: BTreeMap<String, Digit> = BTreeMap::new();
    let mut radial_check = Vec::new();
    let ct_index = ["index", "middle", "ring", "little"];
    for (number, finger) in ct_index.iter().enumerate() {
        let found = hand
            .fingers
            .get(*finger)
            .ok_or_else(|| hand_error(format!("no finger {finger}")))?;
        let digit_number = number + 2;
        let metacarpal = bone(atlas, &found.metacarpal, &capitate)?;
        let frame = metacarpal_frame(&metacarpal, &palmar);
        let (e1, e2, e3) = (
            frame.column(0).into_owned(),
            frame.column(1).into_owned(),
            frame.column(2).into_owned(),
        );
        let base = metacarpal.centroid + metacarpal.long * metacarpal.low;
        let path = |bone: &'static str, key: &'static str| ["fingers", *finger, bone, key];
        let mcp = base + table.vector(&path("metacarpal", "base_to_mcp"), &frame)? * (scale * MM);
        if let Some(atlas_mcp) = head_centre(&metacarpal) {
            notes.push(format!(
                "Hand (H2): {finger} MCP centre laid {:.2} mm from the atlas head's sphere centre.",
                (mcp - atlas_mcp).norm() / MM
            ));
        }
        radial_check.push((mcp, e3));
        let pip = mcp + table.vector(&path("proximal", "to_next"), &frame)? * (scale * MM);
        let pip_axis = table
            .vector(&path("proximal", "next_axis"), &frame)?
            .normalize();
        let dip = pip + table.vector(&path("middle", "to_next"), &frame)? * (scale * MM);
        let dip_axis = table
            .vector(&path("middle", "next_axis"), &frame)?
            .normalize();
        let tip = dip + table.vector(&path("distal", "to_next"), &frame)? * (scale * MM);
        let coms = [
            mcp + table.vector(&path("proximal", "centroid"), &frame)? * (scale * MM),
            pip + table.vector(&path("middle", "centroid"), &frame)? * (scale * MM),
            dip + table.vector(&path("distal", "centroid"), &frame)? * (scale * MM),
        ];
        // The atlas phalanges' long axes give the drawn posture.
        let proximal = bone(atlas, &found.proximal, &metacarpal.centroid)?;
        let middle = bone(atlas, &found.middle, &proximal.centroid)?;
        let distal = bone(atlas, &found.distal, &middle.centroid)?;
        let flexion = proximal.long.dot(&e2).atan2(proximal.long.dot(&e1));
        let deviation = proximal.long.dot(&e3).clamp(-1.0, 1.0).asin();
        let deviation_axis = e1.cross(&e3);
        let name = |what: &str| format!("{finger}_{what}");
        let mut joints = vec![
            Joint {
                coordinate: name("mcp_flexion"),
                centre: mcp,
                axis: e3,
                angle: flexion,
                range: degrees(found.mcp_flexion_deg),
            },
            Joint {
                coordinate: name("mcp_deviation"),
                centre: mcp,
                axis: deviation_axis,
                angle: deviation,
                range: degrees(found.mcp_deviation_deg),
            },
        ];
        let first = joints[0].turn().then_inner(&joints[1].turn());
        let pip_flexion = angle_about(
            &first.direction(&pip_axis),
            &first.direction(&e1),
            &middle.long,
        );
        joints.push(Joint {
            coordinate: name("pip_flexion"),
            centre: pip,
            axis: pip_axis,
            angle: pip_flexion,
            range: degrees(found.pip_flexion_deg),
        });
        let second = first.then_inner(&joints[2].turn());
        let dip_flexion = angle_about(
            &second.direction(&dip_axis),
            &second.direction(&e1),
            &distal.long,
        );
        joints.push(Joint {
            coordinate: name("dip_flexion"),
            centre: dip,
            axis: dip_axis,
            angle: dip_flexion,
            range: degrees(found.dip_flexion_deg),
        });
        let third_motion = second.then_inner(&joints[3].turn());
        for joint in &joints {
            within(&joint.coordinate, joint.angle, joint.range)?;
        }
        notes.push(format!(
            "Hand (H2): {finger} drawn at MCP {:.1}° flexion, {:.1}° radial deviation, PIP {:.1}°, DIP {:.1}°; links {:.1}, {:.1}, {:.1} mm (MCP to PIP, PIP to DIP, DIP to the tip).",
            flexion.to_degrees(),
            deviation.to_degrees(),
            pip_flexion.to_degrees(),
            dip_flexion.to_degrees(),
            (pip - mcp).norm() / MM,
            (dip - pip).norm() / MM,
            (tip - dip).norm() / MM
        ));
        let motions = [first, second, third_motion];
        let parts = [
            (
                phalanx(finger, "proximal"),
                "hand".to_string(),
                &proximal,
                vec![0usize, 1],
                format!("Fp{digit_number}"),
                found.proximal.clone(),
                0usize,
            ),
            (
                phalanx(finger, "middle"),
                phalanx(finger, "proximal"),
                &middle,
                vec![2],
                format!("Sp{digit_number}"),
                found.middle.clone(),
                1,
            ),
            (
                phalanx(finger, "distal"),
                phalanx(finger, "middle"),
                &distal,
                vec![3],
                format!("Tp{digit_number}"),
                found.distal.clone(),
                2,
            ),
        ];
        let mut digit_bodies = Vec::new();
        for (body_name, parent, atlas_bone, joint_list, ct_bone, mesh, k) in parts {
            let parent_motion = if k == 0 {
                Motion::identity()
            } else {
                motions[k - 1]
            };
            let first_joint = &joints[joint_list[0]];
            let mut body_joints = Vec::new();
            let mut inner = parent_motion;
            for &j in &joint_list {
                let joint = &joints[j];
                body_joints.push(JointDefinition {
                    coordinate: joint.coordinate.clone(),
                    kind: JointKind::default(),
                    axis: list(&inner.direction(&joint.axis).normalize()),
                    reference_angle: round(joint.angle),
                    range: [round(joint.range[0]), round(joint.range[1])],
                    source: "andreassen2026data".into(),
                });
                inner = inner.then_inner(&joint.turn());
            }
            // The CT bone's share of the segment; the atlas bone's shape at
            // uniform density, scaled to that mass (judgement, as H1: the
            // soft tissue's spread is left out).
            let mass = palm.mass * share(&ct_bone)?;
            let inertia = atlas_bone.unit_inertia * mass;
            bodies.push(BodyDefinition {
                name: body_name.clone(),
                parent: Some(parent),
                joint_centre: list(&parent_motion.point(&first_joint.centre)),
                joints: body_joints,
                mass: round(mass),
                centre_of_mass: list(&motions[k].point(&coms[k])),
                inertia: [0, 1, 2].map(|r| [0, 1, 2].map(|c| round(inertia[(r, c)]))),
                meshes: vec![mesh],
                source: "andreassen2026data".into(),
            });
            digit_bodies.push((body_name, *joint_list.last().unwrap_or(&0), motions[k]));
        }
        landmarks.push(LandmarkDefinition {
            name: format!("{finger}_tip"),
            body: phalanx(finger, "distal"),
            at: list(&third_motion.point(&tip)),
        });
        digits.insert(
            finger.to_string(),
            Digit {
                joints,
                bodies: digit_bodies,
                along: e1,
            },
        );
    }
    // The fingers' radial side: e3 must point from the little finger to the
    // index, as the CT's does for a right hand.
    let radial = (radial_check[0].0 - radial_check[3].0).normalize();
    if radial_check.iter().any(|(_, e3)| e3.dot(&radial) <= 0.0) {
        return Err(hand_error(
            "the metacarpals' frames do not point radially as the CT's",
        ));
    }

    // The thumb.
    let thumb = &hand.thumb;
    let trapezium = bone(atlas, &thumb.trapezium, &capitate)?;
    let second = bone(atlas, &thumb.second_metacarpal, &capitate)?;
    let first_mc = bone(atlas, &thumb.metacarpal, &trapezium.centroid)?;
    let e1 = first_mc.long;
    let reference = across(
        &(palmar + (second.centroid - first_mc.centroid).normalize()),
        &e1,
    );
    let turn = table
        .number(&["thumb", "metacarpal", "head_volar_turn_deg"])?
        .to_radians();
    let e2 = rotation_about(&e1, turn) * reference;
    let e3 = e1.cross(&e2);
    let frame = Matrix3::from_columns(&[e1, e2, e3]);
    let base = first_mc.centroid + e1 * first_mc.low;
    let t = |bone: &str, key: &str| table.vector(&["thumb", bone, key], &frame);
    let place = |v: Vector3<f64>| base + v * (scale * MM);
    // Hand H2c: what is fixed in the trapezium (the CMC's FE axis and the
    // trapezium's frame) is laid on the hand, from the CT's second
    // metacarpal, and what is fixed in the first metacarpal on the atlas's
    // first metacarpal. Before, both were laid on the first metacarpal, which
    // the atlas draws farther from the second than the CT hands lie
    // (reported in the build notes), so the trapezium turned with it.
    let second_frame = metacarpal_frame(&second, &palmar);
    let second_base = second.centroid + second.long * second.low;
    let on_second =
        |key: &str| table.vector(&["thumb", "metacarpal", "in_second", key], &second_frame);
    // Hand H2i: the trapezial frame and crisco2015's axes are laid on the
    // atlas trapezium itself, carried from the three CT trapezia by a
    // similarity registration of each CT bone onto the atlas bone
    // (`thumb.cmc_axes`), and they follow the trapezium's carpal seat. Laid
    // from the CT's second metacarpal (hand H2c to H2h) the FE axis missed
    // the trapezium and ran through the first metacarpal's base, 8 mm volar
    // and distal of where crisco2015 puts it on this trapezium; the build
    // note reports how far the old placement lies from the new.
    let on_trapezium = CmcOnTrapezium::read(root, &thumb.cmc_axes, atlas, &thumb.trapezium)?;
    let old_fe_point = second_base + on_second("fe_point")? * (scale * MM);
    let old_fe_axis = on_second("fe_axis")?.normalize();
    let fe_point = on_trapezium.point("fe_point")?;
    let fe_axis = on_trapezium.direction("fe_axis")?;
    {
        let off = old_fe_point - fe_point;
        notes.push(format!(
            "Hand (H2i): the thumb CMC's frame and axes are crisco2015's laid on the three CT trapezia and carried onto the atlas trapezium by registering each CT bone onto it ({}); laid from the CT's second metacarpal, as until hand H2h, the FE axis lay {:.1}° and {:.1} mm from where it lies on the trapezium.",
            thumb.cmc_axes_note,
            old_fe_axis.angle(&fe_axis).to_degrees(),
            (off - fe_axis * off.dot(&fe_axis)).norm() / MM
        ));
    }
    let ct_first = on_second("first_long_axis")?.normalize();
    notes.push(format!(
        "Hand (H2c): the atlas draws its first metacarpal {:.1}° from its second (long axes); the CT hands' mean lies {:.1}° from it, and the atlas's first metacarpal is {:.1}° from where the CT's would lie on the atlas's second.",
        e1.angle(&second.long).to_degrees(),
        ct_first.angle(&second.long).to_degrees(),
        e1.angle(&ct_first).to_degrees()
    ));
    let mcp = place(t("metacarpal", "base_to_mcp")?);
    let mcp_axis = t("metacarpal", "mcp_axis")?.normalize();
    let ip = mcp + t("proximal", "to_next")? * (scale * MM);
    let ip_axis = t("proximal", "next_axis")?.normalize();
    let tip = ip + t("distal", "to_next")? * (scale * MM);
    // Abduction at the MCP: about the axis across the flexion axis and the
    // bone, positive moving the tip away from the index (judgement:
    // Hollister 1995's axis is unread).
    let away = -(second.centroid - first_mc.centroid).normalize();
    let mut mcp_abduction_axis = mcp_axis.cross(&e1).normalize();
    if mcp_abduction_axis.cross(&e1).dot(&away) < 0.0 {
        mcp_abduction_axis = -mcp_abduction_axis;
    }
    let proximal = bone(atlas, &thumb.proximal, &first_mc.centroid)?;
    let distal = bone(atlas, &thumb.distal, &proximal.centroid)?;
    let mcp_flexion = angle_about(&mcp_axis, &e1, &proximal.long);
    let tilted = Motion::about(&mcp, &mcp_axis, mcp_flexion);
    let mcp_abduction = angle_about(
        &tilted.direction(&mcp_abduction_axis),
        &tilted.direction(&e1),
        &proximal.long,
    );
    // Hand H2c: the CMC's zero is the anatomical neutral of the ISB
    // (wu-isb-upper-limb-2005): the first metacarpal's frame aligned with the
    // trapezium's (`halilaj2013`'s frame, in which crisco2015's axes are
    // laid). Two turns can align the metacarpal's long axis with the
    // trapezium's proximal axis; the turn about it that is left is reported.
    let trapezium_y = on_trapezium.direction("trapezium_y_axis")?;
    // Hand H2e: crisco2015's AA axis is a line in the trapezial frame, so
    // it is laid where it lies with the metacarpal at the CMC's neutral (on
    // the trapezium since hand H2i, as the FE axis), and
    // carried back to the posture the atlas draws by the flexion that
    // neutral needs. Before, it was laid through the CT scan's first
    // metacarpal on the atlas's, which the atlas draws 17.6° from where the
    // CT's would lie, and its conjunct rotation came out 0.63 rather than
    // the 0.42 its 25° elevation carries.
    let aa_at_neutral = on_trapezium.direction("aa_axis_at_neutral")?;
    let aa_point_at_neutral = on_trapezium.point("aa_point_at_neutral")?;
    let (fe_to_neutral, aa_to_neutral) =
        cmc_neutral(&fe_axis, &aa_at_neutral, &(-e1), &trapezium_y)?;
    let back = rotation_about(&fe_axis, -fe_to_neutral);
    let aa_axis = back * aa_at_neutral;
    let aa_point = fe_point + back * (aa_point_at_neutral - fe_point);
    let at_neutral =
        rotation_about(&fe_axis, fe_to_neutral) * rotation_about(&aa_axis, aa_to_neutral);
    // The metacarpal's own volar direction: its base's concave direction
    // (the saddle's AA direction), as halilaj2013 builds the frame (X of
    // the first metacarpal along its i, the AA axis). Hand H2e: it is
    // aligned with the trapezium's x; before the table's trapezial frame
    // was corrected it was aligned with its z, which then lay where x lies.
    let trapezium_x = on_trapezium.direction("trapezium_x_axis")?;
    let mut volar_mc = t("metacarpal", "saddle_aa_axis")?.normalize();
    if volar_mc.dot(&trapezium_x) < 0.0 {
        volar_mc = -volar_mc;
    }
    let volar_left = angle_about(&trapezium_y, &(at_neutral * volar_mc), &trapezium_x);
    notes.push(format!(
        "Hand (H2c): the thumb's CMC is zero at the ISB's neutral (wu-isb-upper-limb-2005: the first metacarpal's frame aligned with the trapezium's): from the posture the atlas draws, {:.1}° of flexion and {:.1}° of abduction bring the metacarpal's long axis onto the trapezium's (to {:.2}°); the turn about it left between the metacarpal base's volar direction (its saddle's concave direction) and the trapezium's is {:.1}° (two axes cannot take it out). The atlas's posture is therefore at CMC flexion {:.1}° and abduction {:.1}°.",
        fe_to_neutral.to_degrees(),
        aa_to_neutral.to_degrees(),
        (at_neutral * (-e1)).angle(&trapezium_y).to_degrees(),
        volar_left.to_degrees(),
        -fe_to_neutral.to_degrees(),
        -aa_to_neutral.to_degrees()
    ));
    // Hand H2d: the CMC's third freedom, the metacarpal's axial rotation
    // about its own long axis (the ISB's third axis of the first CMC, fixed
    // in the metacarpal, wu-isb-upper-limb-2005), internal rotation
    // (pronation, as in opposition: the thumbnail, which faces radially at
    // rest, turned towards the palm's side) positive. Its zero takes out the
    // turn the two other axes leave, so that the CMC's zero is the full
    // neutral.
    let nail = -e2;
    let rotation_axis = if e1.cross(&nail).dot(&palmar) >= 0.0 {
        e1
    } else {
        -e1
    };
    let rotation_to_neutral = angle_about(
        &(at_neutral * rotation_axis),
        &(at_neutral * volar_mc),
        &trapezium_x,
    );
    let full_neutral = at_neutral * rotation_about(&rotation_axis, rotation_to_neutral);
    notes.push(format!(
        "Hand (H2d): the thumb's CMC rotates about the metacarpal's long axis, internal rotation (pronation) positive; {:.1}° of it takes out the turn the two axes leave, so that at the CMC's zero the metacarpal's long axis lies on the trapezium's to {:.2}° and its volar direction on the trapezium's to {:.2}°. The atlas's posture is therefore at CMC rotation {:.1}°.",
        rotation_to_neutral.to_degrees(),
        (full_neutral * (-e1)).angle(&trapezium_y).to_degrees(),
        angle_about(&trapezium_y, &(full_neutral * volar_mc), &trapezium_x)
            .abs()
            .to_degrees(),
        -rotation_to_neutral.to_degrees()
    ));
    // Hand H2q: the CMC's measured angles (`kalshoven2024`'s ranges and
    // stiffness, `cooney1981`'s postures) are Euler angles in the trapezial
    // frame (`CmcAngles`), not turns about crisco2015's axes. The axes in
    // that frame at the CMC's zero define them; a law marked `jcs` is of
    // its angle, and its coordinate's range is where that coordinate, moved
    // alone, brings the angle to its measured ends.
    let trapezial = Matrix3::from_rows(&[
        trapezium_x.transpose(),
        trapezium_y.transpose(),
        on_trapezium.direction("trapezium_z_axis")?.transpose(),
    ]);
    let rotation_in = trapezial * (full_neutral * rotation_axis);
    if rotation_in.y < 0.999 {
        return Err(hand_error(format!(
            "the CMC's axial rotation at its zero is not about the trapezium's +Y ({rotation_in:?})"
        )));
    }
    let fe_in = list(&(trapezial * fe_axis).normalize());
    let aa_in = list(&(trapezial * aa_at_neutral).normalize());
    let cmc_angles = CmcAngles::new(fe_in, aa_in);
    let jcs_law = |joint: &str| {
        hand.passive
            .iter()
            .any(|p| p.jcs && p.joint == joint && p.digits.iter().any(|d| d == "thumb"))
    };
    let mut cmc_range = |joint: &str, which: JcsAngle, measured: [f64; 2]| {
        let measured = degrees(measured);
        if !jcs_law(joint) {
            return Ok(measured);
        }
        let end = |angle: f64| {
            cmc_angles.alone(which, angle).ok_or_else(|| {
                hand_error(format!("thumb_{joint}: no coordinate reaches {angle} rad"))
            })
        };
        let range = [end(measured[0])?, end(measured[1])?];
        notes.push(format!(
            "Hand (H2q): thumb_{joint}'s law is of the CMC's measured {which:?} angle (kalshoven2024's joint coordinate system), whose measured range {:.2}° to {:.2}° the coordinate, moved alone, reaches at {:.2}° and {:.2}°: its range.",
            measured[0].to_degrees(),
            measured[1].to_degrees(),
            range[0].to_degrees(),
            range[1].to_degrees()
        ));
        Ok::<[f64; 2], BuildError>(range)
    };
    let flexion_range = cmc_range("cmc_flexion", JcsAngle::Flexion, thumb.cmc_flexion_deg)?;
    let abduction_range = cmc_range(
        "cmc_abduction",
        JcsAngle::Abduction,
        thumb.cmc_abduction_deg,
    )?;
    let mut joints = vec![
        Joint {
            coordinate: "thumb_cmc_flexion".into(),
            centre: fe_point,
            axis: fe_axis,
            angle: -fe_to_neutral,
            range: flexion_range,
        },
        Joint {
            coordinate: "thumb_cmc_abduction".into(),
            centre: aa_point,
            axis: aa_axis,
            angle: -aa_to_neutral,
            range: abduction_range,
        },
        Joint {
            coordinate: "thumb_mcp_flexion".into(),
            centre: mcp,
            axis: mcp_axis,
            angle: mcp_flexion,
            range: degrees(thumb.mcp_flexion_deg),
        },
        Joint {
            coordinate: "thumb_mcp_abduction".into(),
            centre: mcp,
            axis: mcp_abduction_axis,
            angle: mcp_abduction,
            range: degrees(thumb.mcp_abduction_deg),
        },
    ];
    let at_proximal = joints[2].turn().then_inner(&joints[3].turn());
    let ip_flexion = angle_about(
        &at_proximal.direction(&ip_axis),
        &at_proximal.direction(&e1),
        &distal.long,
    );
    joints.push(Joint {
        coordinate: "thumb_ip_flexion".into(),
        centre: ip,
        axis: ip_axis,
        angle: ip_flexion,
        range: degrees(thumb.ip_flexion_deg),
    });
    joints.push(Joint {
        coordinate: "thumb_cmc_rotation".into(),
        centre: first_mc.centroid,
        axis: rotation_axis,
        angle: -rotation_to_neutral,
        range: degrees(thumb.cmc_rotation_deg),
    });
    for joint in &joints {
        within(&joint.coordinate, joint.angle, joint.range)?;
    }
    let at_distal = at_proximal.then_inner(&joints[4].turn());
    let angle_between = fe_axis.angle(&aa_axis).to_degrees();
    let normal = fe_axis.cross(&aa_axis).normalize();
    notes.push(format!(
        "Hand (H2): thumb CMC axes (crisco2015's mean axes, since hand H2i carried from the CT trapezia onto the atlas trapezium: the FE axis fixed in it, the AA axis where it lies at the CMC's neutral) {:.1}° apart and {:.1} mm apart at their closest; FE flexion moves the metacarpal's head ({:.2}, {:.2}, {:.2}) per radian in the hand's (distal, palmar, radial) axes and AA abduction ({:.2}, {:.2}, {:.2}); drawn at MCP {:.1}° flexion and {:.1}° abduction, IP {:.1}°; links {:.1} (FE axis to MCP), {:.1}, {:.1} mm.",
        angle_between,
        (aa_point - fe_point).dot(&normal).abs() / MM,
        fe_axis.cross(&(mcp - fe_point)).dot(&along) / MM,
        fe_axis.cross(&(mcp - fe_point)).dot(&palmar) / MM,
        fe_axis.cross(&(mcp - fe_point)).dot(&radial) / MM,
        aa_axis.cross(&(mcp - aa_point)).dot(&along) / MM,
        aa_axis.cross(&(mcp - aa_point)).dot(&palmar) / MM,
        aa_axis.cross(&(mcp - aa_point)).dot(&radial) / MM,
        mcp_flexion.to_degrees(),
        mcp_abduction.to_degrees(),
        ip_flexion.to_degrees(),
        (mcp - fe_point).norm() / MM,
        (ip - mcp).norm() / MM,
        (tip - ip).norm() / MM
    ));
    // Hand H2e: the check of the CMC's senses against crisco2015's and the
    // ISB's definitions, at the CMC's zero: flexion turns the metacarpal's
    // long axis towards the trapezium's +x (volar), abduction towards its +z
    // (radial, the hand's palmar side), and each turn's own part about the
    // long axis is the conjunct rotation its axis's elevation carries.
    let long_n = at_neutral * e1;
    let aa_n = aa_at_neutral;
    let internal_n = full_neutral * rotation_axis;
    let in_trapezium = |v: Vector3<f64>| {
        [
            v.dot(&trapezium_x),
            v.dot(&trapezium_y),
            v.dot(&trapezium_x.cross(&trapezium_y)),
        ]
    };
    let fe_turn = in_trapezium(fe_axis.cross(&long_n));
    let aa_turn = in_trapezium(aa_n.cross(&long_n));
    notes.push(format!(
        "Hand (H2e): at the CMC's zero, flexion turns the first metacarpal's long axis ({:.2}, {:.2}, {:.2}) per radian in the trapezium's (volar, proximal, radial) axes and abduction ({:.2}, {:.2}, {:.2}); the axes carry {:.3} and {:.3} of internal rotation per unit of flexion and abduction (crisco2015's elevations: sin 21° = 0.358 and sin 25° = 0.423, internal with flexion and with abduction).",
        fe_turn[0],
        fe_turn[1],
        fe_turn[2],
        aa_turn[0],
        aa_turn[1],
        aa_turn[2],
        fe_axis.dot(&internal_n),
        aa_n.dot(&internal_n)
    ));
    let com = |bone: &str, from: &Vector3<f64>| -> Result<Vector3<f64>, BuildError> {
        Ok(from + t(bone, "centroid")? * (scale * MM))
    };
    let thumb_parts = [
        (
            THUMB_CMC,
            "hand",
            None,
            vec![0usize],
            Motion::identity(),
            Motion::identity(),
            fe_point,
            None,
        ),
        (
            THUMB_CMC_ABDUCTED,
            THUMB_CMC,
            None,
            vec![1],
            Motion::identity(),
            Motion::identity(),
            aa_point,
            None,
        ),
        (
            THUMB_METACARPAL,
            THUMB_CMC_ABDUCTED,
            Some(("Mc1", &first_mc)),
            vec![5],
            Motion::identity(),
            Motion::identity(),
            com("metacarpal", &base)?,
            Some(thumb.metacarpal.clone()),
        ),
        (
            THUMB_PROXIMAL,
            THUMB_METACARPAL,
            Some(("Fp1", &proximal)),
            vec![2, 3],
            Motion::identity(),
            at_proximal,
            com("proximal", &mcp)?,
            Some(thumb.proximal.clone()),
        ),
        (
            THUMB_DISTAL,
            THUMB_PROXIMAL,
            Some(("Tp1", &distal)),
            vec![4],
            at_proximal,
            at_distal,
            com("distal", &ip)?,
            Some(thumb.distal.clone()),
        ),
    ];
    let mut thumb_bodies = Vec::new();
    for (body_name, parent, mass_of, joint_list, parent_motion, own, centre, mesh) in thumb_parts {
        let mut body_joints = Vec::new();
        let mut inner = parent_motion;
        for &j in &joint_list {
            let joint = &joints[j];
            body_joints.push(JointDefinition {
                coordinate: joint.coordinate.clone(),
                kind: JointKind::default(),
                axis: list(&inner.direction(&joint.axis).normalize()),
                reference_angle: round(joint.angle),
                range: [round(joint.range[0]), round(joint.range[1])],
                source: if joint.coordinate.starts_with("thumb_cmc") {
                    "crisco2015".into()
                } else {
                    "andreassen2026data".into()
                },
            });
            inner = inner.then_inner(&joint.turn());
        }
        let (mass, inertia) = match mass_of {
            Some((ct_bone, atlas_bone)) => {
                let mass = palm.mass * share(ct_bone)?;
                (mass, atlas_bone.unit_inertia * mass)
            }
            None => (0.0, Matrix3::zeros()),
        };
        bodies.push(BodyDefinition {
            name: body_name.into(),
            parent: Some(parent.into()),
            joint_centre: list(&parent_motion.point(&joints[joint_list[0]].centre)),
            joints: body_joints,
            mass: round(mass),
            centre_of_mass: list(&own.point(&centre)),
            inertia: [0, 1, 2].map(|r| [0, 1, 2].map(|c| round(inertia[(r, c)]))),
            meshes: mesh.into_iter().collect(),
            source: "andreassen2026data".into(),
        });
        thumb_bodies.push((body_name.to_string(), *joint_list.last().unwrap_or(&0), own));
    }
    landmarks.push(LandmarkDefinition {
        name: "thumb_tip".into(),
        body: THUMB_DISTAL.into(),
        at: list(&at_distal.point(&tip)),
    });
    // Hand H2g: the measured lines (`MeasuredLineSpec`), laid by the bones'
    // frames as `h2g_thenar_map.py` reads them on mirakhorlo2016's: the
    // first metacarpal's from its base along its long axis, with the thumb
    // MCP's flexion axis square to it, and its length its extent along that
    // axis; the hand's from the third metacarpal's base the same way, with
    // the second metacarpal's base for the radial direction.
    let extent = |found: &Bone| {
        found
            .mesh
            .vertices()
            .iter()
            .map(|v| (v - found.centroid).dot(&found.long))
            .fold(f64::NEG_INFINITY, f64::max)
            - found.low
    };
    let mc1_length = extent(&first_mc);
    let mc1_x = across(&mcp_axis, &e1);
    let mc1_frame = Matrix3::from_columns(&[mc1_x, e1, mc1_x.cross(&e1)]);
    let third_length = extent(&third);
    let mc3_x = across(&(second_base - base_third), &third.long);
    let mc3_frame = Matrix3::from_columns(&[mc3_x, third.long, mc3_x.cross(&third.long)]);
    let to_mc1 = |u: &[f64; 3]| base + mc1_frame * Vector3::from(*u) * mc1_length;
    // At the CMC's zero the link before the rotation and the metacarpal are
    // as the frame sees them; in the reference pose the metacarpal is turned
    // by the rotation's reference angle from there, so a point fixed to that
    // link lies turned back by it.
    let rotation_reference = Motion::about(&first_mc.centroid, &rotation_axis, rotation_to_neutral);
    let line_of = |measured: &MeasuredLineSpec| Line {
        origin: measured
            .origin
            .map(|u| base_third + mc3_frame * Vector3::from(u) * third_length),
        proximal: rotation_reference.point(&to_mc1(&measured.proximal)),
        distal: to_mc1(&measured.distal),
        rotation_mm: measured.rotation_mm,
    };
    notes.push(format!(
        "Hand (H2g): the measured thumb lines (mirakhorlo2016data) are laid on the atlas first metacarpal ({:.1} mm along its long axis; the donor's 44.5 mm) and third ({:.1} mm; the donor's 54.0 mm).",
        mc1_length / MM,
        third_length / MM
    ));
    digits.insert(
        "thumb".into(),
        Digit {
            joints,
            bodies: thumb_bodies,
            along: e1,
        },
    );
    // The tendons and intrinsic muscles.
    let friction = &spec.sheath_friction;
    let crossings_of = |digit_name: &str,
                        ends: &str,
                        from: &str,
                        lead_first: Option<f64>|
     -> Result<Vec<(String, Crossing<'_>)>, BuildError> {
        let digit = digits
            .get(digit_name)
            .ok_or_else(|| hand_error(format!("no digit {digit_name}")))?;
        let joint = |c: &str| {
            digit
                .joint(c)
                .ok_or_else(|| hand_error(format!("no joint {c}")))
        };
        let mut out = Vec::new();
        if digit_name == "thumb" {
            let stops: &[&str] = match ends {
                "metacarpal" => &["cmc"],
                "proximal" => &["cmc", "mcp"],
                "distal" => &["cmc", "mcp", "ip"],
                other => return Err(hand_error(format!("the thumb has no {other}"))),
            };
            for stop in stops {
                match *stop {
                    "cmc" => {
                        out.push((
                            "cmc_flexion".to_string(),
                            Crossing {
                                parent: "hand".into(),
                                child: THUMB_CMC.into(),
                                joint: joint("thumb_cmc_flexion")?,
                                on_parent: Motion::identity(),
                                on_child: Motion::identity(),
                                along: digit.along,
                                side: None,
                                lead: [
                                    lead_first.unwrap_or(hand.knuckle_lead_m[0]),
                                    hand.joint_lead_m,
                                ],
                            },
                        ));
                        // Hand H2e: the pulley's far point rides on the
                        // link the abduction turns, not on the metacarpal,
                        // which the CMC's axial rotation (hand H2d) turns
                        // further about another axis: there the point
                        // swung into the pulley (abductor pollicis brevis
                        // and extensor pollicis brevis in the pinches,
                        // adductor pollicis at the ranges' ends). The
                        // tendon's leverage about the axial rotation is
                        // then its line's, from that point to the next (a
                        // muscle that ends on the metacarpal gets its end
                        // there, past the pulley: see `lay`).
                        out.push((
                            "cmc_abduction".to_string(),
                            Crossing {
                                parent: THUMB_CMC.into(),
                                child: THUMB_CMC_ABDUCTED.into(),
                                joint: joint("thumb_cmc_abduction")?,
                                on_parent: Motion::identity(),
                                on_child: Motion::identity(),
                                along: digit.along,
                                side: None,
                                lead: [hand.joint_lead_m, hand.joint_lead_m],
                            },
                        ));
                    }
                    "mcp" => out.push((
                        "mcp_flexion".to_string(),
                        Crossing {
                            parent: THUMB_METACARPAL.into(),
                            child: THUMB_PROXIMAL.into(),
                            joint: joint("thumb_mcp_flexion")?,
                            on_parent: Motion::identity(),
                            on_child: digit.motion(THUMB_PROXIMAL),
                            along: digit.along,
                            side: joint("thumb_mcp_abduction").ok().map(|j| (j.axis, 0.0)),
                            lead: [hand.joint_lead_m, hand.joint_lead_m],
                        },
                    )),
                    _ => out.push((
                        "ip_flexion".to_string(),
                        Crossing {
                            parent: THUMB_PROXIMAL.into(),
                            child: THUMB_DISTAL.into(),
                            joint: joint("thumb_ip_flexion")?,
                            on_parent: digit.motion(THUMB_PROXIMAL),
                            on_child: digit.motion(THUMB_DISTAL),
                            along: digit.along,
                            side: None,
                            lead: [hand.joint_lead_m, hand.joint_lead_m],
                        },
                    )),
                }
            }
            return Ok(out);
        }
        let stops: &[&str] = match ends {
            "proximal" => &["mcp"],
            "middle" => &["mcp", "pip"],
            "distal" => &["mcp", "pip", "dip"],
            other => return Err(hand_error(format!("a finger has no {other}"))),
        };
        let start = stops.iter().position(|stop| *stop == from).unwrap_or(0);
        let stops = &stops[start..];
        let prox = phalanx(digit_name, "proximal");
        let mid = phalanx(digit_name, "middle");
        let dist = phalanx(digit_name, "distal");
        for stop in stops {
            let c = |what: &str| format!("{digit_name}_{what}");
            match *stop {
                "mcp" => out.push((
                    "mcp_flexion".to_string(),
                    Crossing {
                        parent: "hand".into(),
                        child: prox.clone(),
                        joint: joint(&c("mcp_flexion"))?,
                        on_parent: Motion::identity(),
                        on_child: digit.motion(&prox),
                        along: digit.along,
                        side: joint(&c("mcp_deviation")).ok().map(|j| (j.axis, 0.0)),
                        lead: [
                            lead_first.unwrap_or(hand.knuckle_lead_m[0]),
                            hand.knuckle_lead_m[1],
                        ],
                    },
                )),
                "pip" => out.push((
                    "pip_flexion".to_string(),
                    Crossing {
                        parent: prox.clone(),
                        child: mid.clone(),
                        joint: joint(&c("pip_flexion"))?,
                        on_parent: digit.motion(&prox),
                        on_child: digit.motion(&mid),
                        along: digit.along,
                        side: None,
                        lead: [hand.joint_lead_m, hand.joint_lead_m],
                    },
                )),
                _ => out.push((
                    "dip_flexion".to_string(),
                    Crossing {
                        parent: mid.clone(),
                        child: dist.clone(),
                        joint: joint(&c("dip_flexion"))?,
                        on_parent: digit.motion(&mid),
                        on_child: digit.motion(&dist),
                        along: digit.along,
                        side: None,
                        lead: [hand.joint_lead_m, hand.joint_lead_m],
                    },
                )),
            }
        }
        Ok(out)
    };
    // A path over a digit's pulleys: the points either side of each, the
    // pulleys between them (after_point counted from the first point given).
    let floors = |digit: &str, joint: &str| -> Result<f64, BuildError> {
        let key = match joint {
            "pip_flexion" => "pip_dorsal",
            "dip_flexion" => "dip_dorsal",
            "mcp_flexion" => "mcp_dorsal",
            other => return Err(hand_error(format!("no bony floor for {other}"))),
        };
        table.number(&["fingers", digit, "metacarpal", "floors", key])
    };
    let no_curves = BTreeMap::new();
    let no_held = BTreeMap::new();
    let lay = |digit: &str,
               ends: &str,
               from: &str,
               arms: &BTreeMap<String, f64>,
               on_floor: &[String],
               band: f64,
               lead_first: Option<f64>,
               sheath: f64,
               curves: &BTreeMap<String, CurveSpec>,
               held: &BTreeMap<String, HeldSpec>,
               source: &str,
               line: Option<&Line>|
     -> Result<Laid, BuildError> {
        let mut points = Vec::new();
        let mut wraps = Vec::new();
        let mut used = Vec::new();
        for (kind, mut crossing) in crossings_of(digit, ends, from, lead_first)? {
            if let Some(found) = held.get(&kind) {
                // Hand H2l: the sheath's measured holds, the next bone's
                // length from this joint's centre to the next joint's.
                let joints = &digits
                    .get(digit)
                    .ok_or_else(|| hand_error(format!("no digit {digit}")))?
                    .joints;
                let centre = crossing.joint.centre;
                let next = joints
                    .iter()
                    .skip_while(|j| j.coordinate != crossing.joint.coordinate)
                    .find(|j| (j.centre - centre).norm() > MM)
                    .ok_or_else(|| {
                        hand_error(format!(
                            "{kind} on {digit}: no joint beyond it for its hold"
                        ))
                    })?;
                let length = (next.centre - centre).norm();
                if let Some(before) = found.before_mm {
                    crossing.lead[0] = before * MM;
                }
                crossing.lead[1] = found.after_share * length;
                used.push(format!(
                    "held at {kind} {:.2} mm before the joint and {:.2} mm after it ({:.3} of the next bone's {:.2} mm)",
                    crossing.lead[0] / MM,
                    crossing.lead[1] / MM,
                    found.after_share,
                    length / MM
                ));
            }
            let arm = if on_floor.contains(&kind) {
                -(floors(digit, &kind)? * scale + band) * MM
            } else {
                arms.get(&kind)
                    .copied()
                    .ok_or_else(|| hand_error(format!("no moment arm at {kind} on {digit}")))?
                    * MM
            };
            let side_kind = if digit == "thumb" {
                "mcp_abduction"
            } else {
                "mcp_deviation"
            };
            if let Some((axis, _)) = crossing.side {
                let side_arm = arms.get(side_kind).copied().unwrap_or(0.0) * MM;
                crossing.side = Some((axis, side_arm));
                used.push(format!("{side_kind} {:.2} mm (offset)", side_arm / MM));
            }
            let curve = curves.get(&kind).map(|found| (found, source));
            let (before, mut wrap, after) =
                cross(&crossing, arm, hand.tendon_clear_m, sheath, curve)?;
            match curve {
                Some((found, _)) => used.push(format!(
                    "{kind} {:.2} mm, with a cam to {} θ² {:+} θ {:+} mm over {:.2}-{:.2} rad",
                    arm / MM,
                    found.arm_mm[0],
                    found.arm_mm[1],
                    found.arm_mm[2],
                    found.range_rad[0],
                    found.range_rad[1]
                )),
                None => used.push(format!("{kind} {:.2} mm", arm / MM)),
            }
            wrap.after_point = points.len();
            points.push(before);
            wraps.push(wrap);
            points.push(after);
            // Hand H2g: past the CMC's pulleys, the measured line across
            // the axial rotation (`MeasuredLineSpec`).
            if let (Some(found), "cmc_abduction") = (line, kind.as_str()) {
                points.push(PointDefinition {
                    body: THUMB_CMC_ABDUCTED.into(),
                    at: list(&found.proximal),
                });
                points.push(PointDefinition {
                    body: THUMB_METACARPAL.into(),
                    at: list(&found.distal),
                });
                used.push(format!(
                    "the measured line across the CMC's axial rotation (mirakhorlo2016data; its lever about the donor's first metacarpal's long axis {:+.2} mm, internal rotation positive)",
                    found.rotation_mm
                ));
            }
        }
        // Hand H2e: a thumb muscle that ends on the metacarpal (abductor
        // pollicis longus, opponens) ends on it a joint's lead further along
        // the bone from the abduction pulley's far point, which rides on the
        // link before the axial rotation (judgement: the lead the other
        // joints' points keep; the attachments' measured places are not in
        // the model), so that it crosses the rotation and turns the bone.
        if digit == "thumb" && ends == "metacarpal" && line.is_none() {
            let along = digits
                .get("thumb")
                .ok_or_else(|| hand_error("no thumb"))?
                .along;
            let last = points
                .last()
                .ok_or_else(|| hand_error("the thumb's path has no point"))?;
            let at = Vector3::new(last.at[0], last.at[1], last.at[2]) + along * hand.joint_lead_m;
            points.push(PointDefinition {
                body: THUMB_METACARPAL.into(),
                at: list(&at),
            });
        }
        Ok((points, wraps, used))
    };
    // The minimal extensor network's branches from the hood node `node` on
    // the proximal phalanx (R22c section 4; NetworkSpec).
    let no_arms = BTreeMap::new();
    let network_parts = |node: &PointDefinition,
                         digit_name: &str,
                         network: &NetworkSpec,
                         used: &mut Vec<String>|
     -> Result<Vec<PathPartDefinition>, BuildError> {
        if node.body != phalanx(digit_name, "proximal") {
            return Err(hand_error(format!(
                "a network on {digit_name} must leave the proximal phalanx"
            )));
        }
        let digit = digits
            .get(digit_name)
            .ok_or_else(|| hand_error(format!("no digit {digit_name}")))?;
        let floor = ["pip_flexion".to_string(), "dip_flexion".to_string()];
        let shifted = |wraps: Vec<WrapDefinition>, by: usize| -> Vec<WrapDefinition> {
            wraps
                .into_iter()
                .map(|w| WrapDefinition {
                    after_point: w.after_point + by,
                    ..w
                })
                .collect()
        };
        // The central slip: over the PIP's dorsal pulley to the middle phalanx.
        let (slip, slip_wraps, slip_used) = lay(
            digit_name,
            "middle",
            "pip",
            &no_arms,
            &floor,
            network.band_mm,
            None,
            friction.paratenon,
            &no_curves,
            &no_held,
            &network.source,
            None,
        )?;
        let mut central = vec![node.clone()];
        central.extend(slip);
        // The lateral bands: past the PIP on its axis (no moment arm there,
        // as valerocuevas1998's network), then over the DIP's dorsal pulley
        // to the distal phalanx as the terminal tendon.
        let middle = phalanx(digit_name, "middle");
        let pip = digit
            .joint(&format!("{digit_name}_pip_flexion"))
            .ok_or_else(|| hand_error(format!("no PIP on {digit_name}")))?;
        let (end, end_wraps, end_used) = lay(
            digit_name,
            "distal",
            "dip",
            &no_arms,
            &floor,
            network.band_mm,
            None,
            friction.paratenon,
            &no_curves,
            &no_held,
            &network.source,
            None,
        )?;
        let mut terminal = vec![
            node.clone(),
            PointDefinition {
                body: middle.clone(),
                at: list(&digit.motion(&middle).point(&pip.centre)),
            },
        ];
        terminal.extend(end);
        used.push(format!(
            "into the hood over the proximal phalanx: {:.4} of the tension on as the central slip ({}), {:.4} as the lateral bands past the PIP on its axis and the terminal tendon ({}); the rest ends on the proximal phalanx",
            network.central,
            slip_used.join(", "),
            network.terminal,
            end_used.join(", ")
        ));
        Ok(vec![
            PathPartDefinition {
                share: network.central,
                offset: 0.0,
                relative: false,
                points: central,
                wraps: shifted(slip_wraps, 1),
                note: format!("Central slip. {} {}", network.source, network.note),
            },
            PathPartDefinition {
                share: network.terminal,
                offset: 0.0,
                relative: false,
                points: terminal,
                wraps: shifted(end_wraps, 2),
                note: format!(
                    "Lateral bands and terminal tendon. {} {}",
                    network.source, network.note
                ),
            },
        ])
    };

    let mut tendons = Vec::new();
    let mut weights: BTreeMap<String, f64> = BTreeMap::new();
    for tendon in &hand.tendons {
        *weights.entry(tendon.from.clone()).or_default() += tendon.weight;
    }
    for tendon in &hand.tendons {
        let source = definition
            .muscles
            .iter()
            .find(|m| m.name == tendon.from)
            .ok_or_else(|| hand_error(format!("no muscle {}", tendon.from)))?;
        let kept = source
            .points
            .iter()
            .position(|p| p.body == "hand")
            .ok_or_else(|| hand_error(format!("{} does not reach the hand", tendon.from)))?;
        if kept == 0 {
            return Err(hand_error(format!("{} starts on the hand", tendon.from)));
        }
        // The first point on the hand, or a point on the line to it.
        let last = Vector3::from(source.points[kept - 1].at);
        let first = Vector3::from(source.points[kept].at);
        let reach = (frames.knuckle - frames.wrist).norm() * hand.held_share;
        let at = |p: &Vector3<f64>| (p - frames.wrist).dot(&along);
        let held = if at(&first) <= reach {
            first
        } else {
            let share = ((reach - at(&last)) / (at(&first) - at(&last))).clamp(0.0, 1.0);
            last + (first - last) * share
        };
        // Flexors (every flexion moment arm positive) run in synovial
        // sheaths and pulleys, extensors on paratenon; a sideways moment
        // arm's sign says nothing about which (hand H2b: FDP's index slip,
        // whose deviation arm is negative, had been given paratenon).
        let flexor = tendon
            .arms_mm
            .iter()
            .filter(|(joint, _)| joint.ends_with("flexion"))
            .all(|(_, arm)| *arm >= 0.0);
        let sheath = if tendon.on_floor.is_empty() && tendon.network.is_none() && flexor {
            friction.synovial
        } else {
            friction.paratenon
        };
        // With a network the tendon itself ends in the hood over the
        // proximal phalanx, and its branches go on.
        let ends = if tendon.network.is_some() {
            "proximal"
        } else {
            tendon.ends.as_str()
        };
        let (mut points, wraps, mut used) = lay(
            &tendon.digit,
            ends,
            "",
            &tendon.arms_mm,
            &tendon.on_floor,
            tendon.band_mm,
            None,
            sheath,
            &tendon.curves,
            &tendon.held,
            &tendon.source,
            tendon.measured.as_ref().map(&line_of).as_ref(),
        )?;
        let parts = match &tendon.network {
            Some(network) => {
                let node = points
                    .last()
                    .cloned()
                    .ok_or_else(|| hand_error(format!("{} has no path", tendon.name)))?;
                network_parts(&node, &tendon.digit, network, &mut used)?
            }
            None => Vec::new(),
        };
        points.insert(
            0,
            PointDefinition {
                body: "hand".into(),
                at: list(&held),
            },
        );
        let wraps = wraps
            .into_iter()
            .map(|w| WrapDefinition {
                after_point: w.after_point + 1,
                ..w
            })
            .collect();
        let share = tendon.weight / weights[&tendon.from];
        tendons.push(HandTendon {
            name: tendon.name.clone(),
            from: tendon.from.clone(),
            share: round(share),
            points,
            wraps,
            parts,
            provenance: vec![Provenance {
                of: "path in the hand".into(),
                kind: "derived".into(),
                source: tendon.source.clone(),
                note: format!(
                    "{:.3} of {}'s peak force (weight {} of {}). Held on a pulley at each joint it crosses, of radius its moment arm: {}. {}{} {}",
                    share,
                    tendon.from,
                    tendon.weight,
                    weights[&tendon.from],
                    used.join(", "),
                    tendon.note,
                    tendon
                        .measured
                        .as_ref()
                        .map(|m| format!(" Measured line ({}): {}", m.source, m.note))
                        .unwrap_or_default(),
                    hand.path_note
                ),
            }],
        });
    }
    // Shares are rounded: make each muscle's sum exactly 1 on its last tendon.
    let mut sums: BTreeMap<String, f64> = BTreeMap::new();
    for tendon in &tendons {
        *sums.entry(tendon.from.clone()).or_default() += tendon.share;
    }
    for (from, sum) in sums {
        if let Some(last) = tendons.iter_mut().rev().find(|t| t.from == from) {
            last.share += 1.0 - sum;
        }
    }

    let mut muscles = Vec::new();
    for intrinsic in &hand.intrinsics {
        let strain = spec
            .tendons
            .get(&intrinsic.tendon)
            .ok_or_else(|| hand_error(format!("no tendon entry {}", intrinsic.tendon)))?;
        let line = intrinsic.measured.as_ref().map(&line_of);
        let origin = line.as_ref().and_then(|found| found.origin);
        let origin_mm = match (intrinsic.origin_mm, origin) {
            (Some(mm), None) => mm,
            (None, Some(_)) => hand.knuckle_lead_m[0] / MM,
            _ => {
                return Err(hand_error(format!(
                    "{} needs one origin: origin_mm or a measured origin",
                    intrinsic.name
                )))
            }
        };
        let (mut points, mut wraps, mut used) = lay(
            &intrinsic.digit,
            &intrinsic.ends,
            "",
            &intrinsic.arms_mm,
            &[],
            0.0,
            Some(origin_mm * MM),
            0.0,
            &no_curves,
            &intrinsic.held,
            &intrinsic.source,
            line.as_ref(),
        )?;
        // Hand H2g: a measured origin is the path's first point, on the
        // hand; the first pulley's point before it lies a knuckle's lead
        // before the joint, as a long tendon's.
        if let Some(at) = origin {
            if intrinsic.rides_on.is_some() || intrinsic.network.is_some() {
                return Err(hand_error(format!(
                    "{}: a measured origin is laid only for a muscle without a network or a carrier",
                    intrinsic.name
                )));
            }
            points.insert(
                0,
                PointDefinition {
                    body: "hand".into(),
                    at: list(&at),
                },
            );
            for wrap in &mut wraps {
                wrap.after_point += 1;
            }
            used.insert(0, "from its measured origin (mirakhorlo2016data)".into());
        }
        let mut parts = match &intrinsic.network {
            Some(network) => {
                let node = points
                    .last()
                    .cloned()
                    .ok_or_else(|| hand_error(format!("{} has no path", intrinsic.name)))?;
                network_parts(&node, &intrinsic.digit, network, &mut used)?
            }
            None => Vec::new(),
        };
        // An origin riding on a long tendon: the origin moved onto that
        // tendon's line in the palm, and the tendon's path from there to its
        // insertion counted once negatively, relative to the reference
        // pose (`ArmDefinition::with_hand` sets the offset).
        if let Some(carrier) = &intrinsic.rides_on {
            let found = tendons
                .iter()
                .find(|t| &t.name == carrier)
                .ok_or_else(|| hand_error(format!("no tendon {carrier}")))?;
            let (Some(held), Some(entry)) = (found.points.first(), found.points.get(1)) else {
                return Err(hand_error(format!("{carrier} has no line in the palm")));
            };
            if held.body != "hand" || entry.body != "hand" {
                return Err(hand_error(format!("{carrier} has no line in the palm")));
            }
            let (a, b) = (Vector3::from(held.at), Vector3::from(entry.at));
            let digit = digits
                .get(&intrinsic.digit)
                .ok_or_else(|| hand_error(format!("no digit {}", intrinsic.digit)))?;
            let knuckle = digit
                .joints
                .first()
                .map(|j| j.centre)
                .ok_or_else(|| hand_error("a digit has no joints"))?;
            let t = digit.along;
            let from_knuckle = |p: &Vector3<f64>| (knuckle - p).dot(&t);
            let share = ((from_knuckle(&a) - origin_mm * MM)
                / (from_knuckle(&a) - from_knuckle(&b)))
            .clamp(0.0, 1.0);
            let origin = a + (b - a) * share;
            used.push(format!(
                "origin on {carrier}'s line in the palm, {:.1} mm before the knuckle, riding on it",
                from_knuckle(&origin) / MM
            ));
            if let Some(first) = points.first_mut() {
                first.at = list(&origin);
            }
            let mut carried = found.points.clone();
            carried[0].at = list(&origin);
            parts.push(PathPartDefinition {
                share: -1.0,
                offset: 0.0,
                relative: true,
                points: carried,
                wraps: found.wraps.clone(),
                note: format!(
                    "The origin rides on {carrier} (wang2014-lumbrical): its path from the origin to its insertion, counted once negatively, so that the origin moves with that tendon and pulls it."
                ),
            });
        }
        let peak_force = intrinsic.pcsa_cm2 * 1e-4 * spec.specific_tension.pa;
        muscles.push(HandMuscle {
            muscle: MuscleDefinition {
                name: intrinsic.name.clone(),
                peak_force: round(peak_force),
                optimal_fibre_length: round(intrinsic.optimal_fibre_mm * MM),
                tendon_slack_length: round(intrinsic.optimal_fibre_mm * MM),
                pennation: 0.0,
                tendon_strain_at_peak_force: strain.strain_at_peak_force,
                points,
                wraps,
                parts,
                slack_end: None,
                provenance: vec![
                    Provenance {
                        of: "peak_force".into(),
                        kind: "derived".into(),
                        source: intrinsic.source.clone(),
                        note: format!(
                            "Cadaver PCSA {:.3} cm² times {} N/cm² ({}) = {:.1} N (R22c section 5 used 50.8 N/cm², saul2015: {:.1} N). {}",
                            intrinsic.pcsa_cm2,
                            spec.specific_tension.pa * 1e-4,
                            spec.specific_tension.source,
                            peak_force,
                            intrinsic.pcsa_cm2 * 50.8,
                            intrinsic.note
                        ),
                    },
                    Provenance {
                        of: "path".into(),
                        kind: "derived".into(),
                        source: intrinsic.source.clone(),
                        note: match &intrinsic.measured {
                            Some(measured) => format!(
                                "Held on a pulley at each joint it crosses: {}. Measured line ({}): {} {}",
                                used.join(", "),
                                measured.source,
                                measured.note,
                                hand.path_note
                            ),
                            None => format!(
                                "From {:.0} mm before its first joint, held on a pulley at each joint it crosses: {}. {}",
                                origin_mm,
                                used.join(", "),
                                hand.path_note
                            ),
                        },
                    },
                ],
            },
            sweep: intrinsic.sweep.clone(),
        });
    }

    let mut passive = Vec::new();
    for entry in &hand.passive {
        for digit in &entry.digits {
            let coordinate = if digit == "thumb" {
                format!("thumb_{}", entry.joint)
            } else {
                format!("{digit}_{}", entry.joint)
            };
            let range = bodies
                .iter()
                .flat_map(|b| &b.joints)
                .find(|j| j.coordinate == coordinate)
                .map(|j| j.range)
                .ok_or_else(|| hand_error(format!("no coordinate {coordinate}")))?;
            let law = if let (true, Some(below)) = (entry.fits.is_empty(), entry.below_nm_per_deg) {
                let walls = entry.walls_deg.map(degrees).unwrap_or(range);
                PassiveLaw::TwoSided {
                    rest: round(entry.rest_deg.to_radians()),
                    below: round(below.to_degrees()),
                    above: round(entry.stiffness_nm_per_deg.to_degrees()),
                    low: round(walls[0]),
                    high: round(walls[1]),
                    wall_below: round(
                        entry
                            .wall_below_nm_per_deg
                            .unwrap_or(entry.wall_nm_per_deg)
                            .to_degrees(),
                    ),
                    wall_above: round(entry.wall_nm_per_deg.to_degrees()),
                }
            } else if entry.fits.is_empty() {
                let walls = entry.walls_deg.map(degrees).unwrap_or(range);
                PassiveLaw::Linear {
                    stiffness: round(entry.stiffness_nm_per_deg.to_degrees()),
                    rest: round(entry.rest_deg.to_radians()),
                    low: round(walls[0]),
                    high: round(walls[1]),
                    wall: round(entry.wall_nm_per_deg.to_degrees()),
                }
            } else {
                PassiveLaw::DoubleExponentials {
                    fits: entry.fits.clone(),
                    shift_deg: 0.0,
                }
            };
            let mut coupled = Vec::new();
            for coupling in &entry.coupled {
                let name = if digit == "thumb" {
                    format!("thumb_{}", coupling.joint)
                } else {
                    format!("{digit}_{}", coupling.joint)
                };
                if !bodies
                    .iter()
                    .flat_map(|b| &b.joints)
                    .any(|j| j.coordinate == name)
                {
                    return Err(hand_error(format!("no coordinate {name} to couple to")));
                }
                coupled.push(Coupling {
                    coordinate: name,
                    slope: round(coupling.slope),
                });
            }
            let jcs = if entry.jcs {
                let (angle, measured) = match (digit.as_str(), entry.joint.as_str()) {
                    ("thumb", "cmc_flexion") => (JcsAngle::Flexion, thumb.cmc_flexion_deg),
                    ("thumb", "cmc_abduction") => (JcsAngle::Abduction, thumb.cmc_abduction_deg),
                    ("thumb", "cmc_rotation") => (JcsAngle::Rotation, thumb.cmc_rotation_deg),
                    (d, j) => {
                        return Err(hand_error(format!(
                            "{d}_{j}: only the thumb CMC's laws can be of its measured angles"
                        )))
                    }
                };
                if !coupled.is_empty() {
                    return Err(hand_error(format!(
                        "{coordinate}: a law of a CMC angle cannot be coupled as well"
                    )));
                }
                Some(JcsArgument {
                    angle,
                    coordinates: [
                        "thumb_cmc_flexion".into(),
                        "thumb_cmc_abduction".into(),
                        "thumb_cmc_rotation".into(),
                    ],
                    fe_axis: fe_in.map(round),
                    aa_axis: aa_in.map(round),
                    range: degrees(measured).map(round),
                })
            } else {
                None
            };
            passive.push(JointMomentDefinition {
                coordinate,
                law,
                coupled,
                jcs,
                source: entry.source.clone(),
                note: entry.note.clone(),
            });
        }
    }

    let ligaments = Vec::new();

    // Every digit body's mass is its CT bone's share; the hand keeps the
    // rest when the digits are added.
    let moved: f64 = bodies.iter().map(|b| b.mass).sum();
    notes.push(format!(
        "Hand (H2): the digits take {:.4} kg of the hand segment's {:.4} kg, their CT bones' share of the hand's bone volume (27 bones). {}",
        moved,
        palm.mass,
        hand.mass_note
    ));
    // The grip's measured posture on the grasp's handle (hand H2c).
    let handle_diameter_mm = definition
        .grasp
        .as_ref()
        .ok_or_else(|| hand_error("the hand's grip posture needs the grasp's handle"))?
        .handle
        .radius
        * 2.0
        / MM;
    let grip = &hand.grip_posture;
    let mut grip_fingers = grip_posture(grip, handle_diameter_mm)?;
    let shares = &hand.grip_shares;
    grip_shares(shares, handle_diameter_mm, &mut grip_fingers)?;
    notes.push(format!(
        "Hand (H2c): the grip posture on the {:.0} mm handle, interpolated from {} ({}): {}.",
        handle_diameter_mm,
        grip.source,
        grip.subjects,
        grip_fingers
            .iter()
            .map(|f| format!(
                "{} MCP {:.1}°, PIP {:.1}°, DIP {:.1}°",
                f.finger,
                f.mcp_flexion.to_degrees(),
                f.pip_flexion.to_degrees(),
                f.dip_flexion.to_degrees()
            ))
            .collect::<Vec<_>>()
            .join("; ")
    ));
    notes.push(format!(
        "Hand (H2f): the fingers' shares of the grip on the {:.0} mm handle, interpolated from {} ({}): {}.",
        handle_diameter_mm,
        shares.source,
        shares.subjects,
        grip_fingers
            .iter()
            .map(|f| format!(
                "{} {:.1} per cent",
                f.finger,
                f.share.unwrap_or(f64::NAN) * 100.0
            ))
            .collect::<Vec<_>>()
            .join("; ")
    ));
    Ok(Some(HandDefinition {
        scale: round(scale),
        bodies,
        tendons,
        muscles,
        passive,
        landmarks,
        handle_pad: hand.handle_pad_m,
        grip_posture: Some(GripPosture {
            diameter: round(handle_diameter_mm * MM),
            fingers: grip_fingers,
            under_load: grip.under_load,
        }),
        ligaments,
        provenance: vec![
            Provenance {
                of: "grip_posture".into(),
                kind: "derived".into(),
                source: grip.source.clone(),
                note: format!("{} Subjects: {}.", grip.note, grip.subjects),
            },
            Provenance {
                of: "grip_shares".into(),
                kind: "derived".into(),
                source: shares.source.clone(),
                note: format!("{} Subjects: {}.", shares.note, shares.subjects),
            },
            Provenance {
                of: "handle_pad".into(),
                kind: "chosen".into(),
                source: String::new(),
                note: hand.handle_pad_note.clone(),
            },
            Provenance {
                of: "joints".into(),
                kind: "measured".into(),
                source: "andreassen2026data".into(),
                note: hand.table_note.clone(),
            },
            Provenance {
                of: "pose".into(),
                kind: "derived".into(),
                source: "bodyparts3d-2009".into(),
                note: hand.pose_note.clone(),
            },
            Provenance {
                of: "mass".into(),
                kind: "derived".into(),
                source: "deleva1996".into(),
                note: hand.mass_note.clone(),
            },
            Provenance {
                of: "range".into(),
                kind: "measured".into(),
                source: "bk2024".into(),
                note: hand.range_note.clone(),
            },
            Provenance {
                of: "thumb_cmc_rotation".into(),
                kind: "measured".into(),
                source: "kalshoven2024".into(),
                note: hand.thumb.cmc_rotation_note.clone(),
            },
        ],
    }))
}

/// The turns about the thumb CMC's flexion axis (fixed in the trapezium)
/// and abduction axis (carried by the flexion; `aa_at_neutral` is where it
/// lies once the flexion is done, hand H2e) that bring `long` (the
/// metacarpal's proximal long axis) onto `target`: Gauss–Newton from no
/// turn (hand H2c); where they cannot bring it exactly, the nearest (the
/// build report gives the angle left). A turn about the carried axis after
/// the flexion is the same as one about where it then lies, done last.
fn cmc_neutral(
    fe_axis: &Vector3<f64>,
    aa_at_neutral: &Vector3<f64>,
    long: &Vector3<f64>,
    target: &Vector3<f64>,
) -> Result<(f64, f64), BuildError> {
    let turned =
        |a: f64, b: f64| rotation_about(aa_at_neutral, b) * rotation_about(fe_axis, a) * long;
    let (mut a, mut b) = (0.0, 0.0);
    for _ in 0..100 {
        let miss = turned(a, b) - target;
        if miss.norm() < 1e-12 {
            break;
        }
        let h = 1e-7;
        let ja = (turned(a + h, b) - turned(a, b)) / h;
        let jb = (turned(a, b + h) - turned(a, b)) / h;
        let jac = nalgebra::Matrix3x2::from_columns(&[ja, jb]);
        let step = (jac.transpose() * jac)
            .try_inverse()
            .ok_or_else(|| hand_error("the thumb's CMC axes cannot reach its neutral"))?
            * (jac.transpose() * -miss);
        a += step[0];
        b += step[1];
    }
    Ok((a, b))
}

/// A finger metacarpal's frame: long axis, palmar made perpendicular to it,
/// and their cross product (columns).
fn metacarpal_frame(bone: &Bone, palmar: &Vector3<f64>) -> Matrix3<f64> {
    let e1 = bone.long;
    let e2 = across(palmar, &e1);
    Matrix3::from_columns(&[e1, e2, e1.cross(&e2)])
}
