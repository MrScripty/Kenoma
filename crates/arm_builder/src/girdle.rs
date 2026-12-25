//! The shoulder girdle's entry of the arm definition (issue I21; reports
//! R6, R14m, R18c and shoulder round 1).
//!
//! From the atlas surfaces: the thorax's ISB frame (the builder's rule in
//! `borrowed.rs`), the ISB landmarks of the scapula (AI, TS, AA) and of the
//! clavicle, the sternoclavicular and acromioclavicular centres (centroids of
//! the clavicle's vertices that lie within a stated distance of the
//! manubrium and of the scapula, R6's patch rule), and the atlas bones' ISB
//! angles. The bones' resting posture is the measured composite of the
//! specification moved as little as the specification's spreads allow
//! while the scapula's inferior angle (AI) and the root of its spine (TS)
//! keep the atlas's distances from the ribs (the scapula lies on the rib
//! cage, which the angles alone do not ensure). The muscles' origins on the
//! two bones are found by distance, and the tendon slack lengths whose
//! calibration pose or range the girdle changes are set again with the
//! girdle moving.

use std::collections::BTreeMap;
use std::f64::consts::FRAC_1_SQRT_2;

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::model::Tendon;
use biomech_arm::definition::{
    ArmDefinition, CapsuleLaw, CapsuleLineDefinition, CapsuleMembraneDefinition,
    CarriedPointDefinition, GirdleBoneDefinition, GirdleDefinition, GirdleTendonDefinition,
    GirdleWrapDefinition, GlenoidFrameDefinition, GlidingSurfaceDefinition, PointDefinition,
    Provenance, Surface as WrapSurface, WrapDefinition, WrapSense,
};
use biomech_arm::girdle::{isb_angles, isb_rotation, Rhythm};
use biomech_arm::{Arm, Girdle};
use nalgebra::{DVector, Matrix3, Vector3};
use serde::Deserialize;

use crate::atlas::Atlas;
use crate::borrowed::{
    thorax_frame, EIGHTH_THORACIC, MANUBRIUM, MIDLINE, SEVENTH_CERVICAL, XIPHOID,
};
use crate::skeleton::round;
use crate::spec::Spec;
use crate::BuildError;

/// One measured resting angle: the composite and its spread.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RestAngle {
    /// Degrees.
    pub mean: f64,
    /// Degrees: the between-person standard deviation the fit weighs by.
    pub sd: f64,
    pub note: String,
}

/// The measured resting posture of the girdle, ISB angles against the
/// thorax, in degrees.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RestSpec {
    pub scapula_protraction: RestAngle,
    pub scapula_upward_rotation: RestAngle,
    pub scapula_posterior_tilt: RestAngle,
    pub clavicle_retraction: RestAngle,
    pub clavicle_elevation: RestAngle,
}

/// Degrees of each angle per degree of humeral elevation.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RhythmSpec {
    pub scapula_protraction: f64,
    pub scapula_upward_rotation: f64,
    pub scapula_posterior_tilt: f64,
    pub clavicle_retraction: f64,
    pub clavicle_elevation: f64,
    pub clavicle_posterior_rotation: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProvenanceSpec {
    pub of: String,
    pub kind: String,
    #[serde(default)]
    pub source: String,
    pub note: String,
}

/// `[girdle]` of the specification.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GirdleSpec {
    pub clavicle_mesh: String,
    pub scapula_mesh: String,
    /// The right ribs the scapula lies on.
    pub ribs: Vec<String>,
    /// Clavicle vertices this close to the manubrium or the scapula make
    /// up a joint's patch, in millimetres.
    pub joint_contact_mm: f64,
    /// A muscle's origin this close to a girdle bone moves with it, in
    /// millimetres.
    pub carried_reach_mm: f64,
    /// Weight of a millimetre of AI's or TS's distance from the ribs against
    /// one standard deviation of an angle, in the fit of the resting pose.
    pub rib_weight_per_mm2: f64,
    pub flexion: String,
    pub abduction: String,
    pub linear_from_deg: f64,
    pub extension_scale_deg: f64,
    pub rest: RestSpec,
    pub rhythm: RhythmSpec,
    /// Radius of the arch's cylinder, in millimetres.
    pub arch_radius_mm: f64,
    /// The muscles whose lines pass under the arch.
    pub arch_muscles: Vec<String>,
    /// How far from the head's articular centre the capsule meets the
    /// humerus (the articular margin), in degrees of arc.
    pub articular_margin_deg: f64,
    pub capsule: Vec<CapsuleSpec>,
    /// The capsule's measured restraint that sets the strain at which the
    /// lines marked `end_of_stretch` are fully taut (shoulder round 2).
    #[serde(default)]
    pub capsule_fit: Option<CapsuleFitSpec>,
    /// The capsule as one membrane (capsule round C1), staged.
    #[serde(default)]
    pub capsule_membrane: Option<crate::capsule_membrane::MembraneSpec>,
    /// The girdle's own muscles (shoulder round 2).
    #[serde(default)]
    pub muscles: Vec<crate::girdle_muscles::GirdleMuscleSpec>,
    pub provenance: Vec<ProvenanceSpec>,
}

/// A measured capsule torque: at `abduction_deg` of glenohumeral abduction
/// and `external_deg` of external rotation (both against the scapula), the
/// capsule's lines hold `torque_nm` against further external rotation.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapsuleFitSpec {
    pub abduction_deg: f64,
    pub external_deg: f64,
    pub torque_nm: f64,
    pub source: String,
    pub note: String,
}

/// The Veronda–Westmann law of a capsule line.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerondaWestmannSpec {
    pub c1_mpa: f64,
    pub c2: f64,
    pub width_mm: f64,
    pub thickness_mm: f64,
}

/// One line of the glenohumeral capsule.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapsuleSpec {
    pub name: String,
    /// Clock position on the glenoid's rim (12 superior, 3 anterior), or
    /// none for a line from the base of the coracoid.
    #[serde(default)]
    pub glenoid_clock: Option<f64>,
    pub humerus_clock: f64,
    /// Postures (degrees; coordinates not listed are zero) in which the line
    /// becomes taut; its zero-load length is the shortest of its lengths in them.
    #[serde(default)]
    pub taut_deg: Vec<BTreeMap<String, f64>>,
    #[serde(default)]
    pub veronda_westmann: Option<VerondaWestmannSpec>,
    #[serde(default)]
    pub stiffness_n_per_mm: Option<f64>,
    #[serde(default)]
    pub toe_strain: Option<f64>,
    /// The band's measured (or derived) length in its first taut posture,
    /// in millimetres; it places the humeral end (with the `capsule` stage
    /// of `[shoulder_sites]` on it is a check, not a fit).
    #[serde(default)]
    pub length_mm: Option<f64>,
    /// Own-mesh stage 7 (staged, the `capsule` stage of `[shoulder_sites]`):
    /// the centre of the band's humeral attachment, mm beyond the head's
    /// own articular margin at `humerus_clock` (the head frame,
    /// `crate::sites::HeadFrame`), in place of the rule from the glenoid's
    /// facing direction.
    #[serde(default)]
    pub beyond_margin_mm: Option<f64>,
    /// Postures against the scapula (degrees): `abduction` of the humerus
    /// from the glenoid's long axis, `rotation` of its epicondylar axis
    /// from the glenoid's normal about its long axis, internal positive.
    /// They are found on the moving girdle and added to `taut_deg`.
    #[serde(default)]
    pub taut_gh: Vec<BTreeMap<String, f64>>,
    /// The taut postures are where the line stops stretching (fully taut,
    /// nourissat2024), not where it starts: its zero-load length is its
    /// shortest taut length over one plus the fitted full-stretch strain.
    #[serde(default)]
    pub end_of_stretch: bool,
    /// The posture against the scapula (as `taut_gh`) at which the line is
    /// at zero strain, where measured (moore2010's inflated reference).
    #[serde(default)]
    pub strain_free_gh: Option<BTreeMap<String, f64>>,
    /// Postures (model coordinates, as `taut_deg`) in which the line was
    /// measured to carry no strain: its zero-load length is at least its
    /// length in each.
    #[serde(default)]
    pub slack_deg: Vec<BTreeMap<String, f64>>,
    pub provenance: Vec<ProvenanceSpec>,
}

/// A bone's surface with its search tree.
struct Surface {
    mesh: TriangleMesh,
    tree: Bvh,
}

impl Surface {
    fn new(mesh: TriangleMesh) -> Result<Self, BuildError> {
        let tree = Bvh::build(&mesh).map_err(|error| BuildError::Atlas(format!("{error:?}")))?;
        Ok(Self { mesh, tree })
    }

    fn of(atlas: &Atlas, files: &[String]) -> Result<Self, BuildError> {
        let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
        for file in files {
            let mesh = atlas.mesh(file)?;
            let offset = vertices.len() as u32;
            vertices.extend_from_slice(mesh.vertices());
            triangles.extend(mesh.triangles().iter().map(|t| t.map(|i| i + offset)));
        }
        Self::new(
            TriangleMesh::new(vertices, triangles)
                .map_err(|error| BuildError::Atlas(format!("{error:?}")))?,
        )
    }

    fn distance(&self, point: &Vector3<f64>) -> f64 {
        self.tree.closest_point(point).distance
    }
}

/// The girdle's atlas geometry.
struct AtlasGirdle {
    /// Columns: the thorax's forward, up and right axes.
    thorax: Matrix3<f64>,
    ij: Vector3<f64>,
    sternoclavicular: Vector3<f64>,
    acromioclavicular: Vector3<f64>,
    glenohumeral: Vector3<f64>,
    ai: Vector3<f64>,
    ts: Vector3<f64>,
    aa: Vector3<f64>,
    clavicle_angles: [f64; 3],
    scapula_angles: [f64; 3],
    scapula: Surface,
    clavicle: Surface,
    ribs: Surface,
}

fn extreme(
    vertices: &[Vector3<f64>],
    score: impl Fn(&Vector3<f64>) -> f64,
) -> Result<Vector3<f64>, BuildError> {
    vertices
        .iter()
        .copied()
        .filter(|v| score(v).is_finite())
        .max_by(|a, b| score(a).total_cmp(&score(b)))
        .ok_or_else(|| BuildError::Atlas("a landmark rule found no vertex".into()))
}

fn centroid(points: &[Vector3<f64>]) -> Result<Vector3<f64>, BuildError> {
    if points.is_empty() {
        return Err(BuildError::Atlas("a joint patch has no vertices".into()));
    }
    Ok(points.iter().sum::<Vector3<f64>>() / points.len() as f64)
}

/// The scapula's ISB landmarks AI, TS and AA by R18c's rules (world: x
/// forward, y up, z right), from the atlas scapula's vertices and the
/// humeral head's centre.
pub(crate) fn isb_scapula_landmarks(
    sv: &[Vector3<f64>],
    glenohumeral: &Vector3<f64>,
) -> Result<[Vector3<f64>; 3], BuildError> {
    let ai = extreme(sv, |v| -v.y)?;
    let top = sv.iter().map(|v| v.y).fold(f64::NEG_INFINITY, f64::max);
    let cut = ai.y + 0.55 * (top - ai.y);
    let ts = extreme(sv, |v| if v.y > cut { -v.z } else { f64::NEG_INFINITY })?;
    let aa = extreme(sv, |v| {
        if v.y > glenohumeral.y {
            (v.z - v.x) * FRAC_1_SQRT_2
        } else {
            f64::NEG_INFINITY
        }
    })?;
    Ok([ai, ts, aa])
}

/// The ISB scapula frame (columns: forward, up, lateral) from AI, TS, AA.
pub(crate) fn scapula_frame(
    ai: &Vector3<f64>,
    ts: &Vector3<f64>,
    aa: &Vector3<f64>,
) -> Matrix3<f64> {
    let z = (aa - ts).normalize();
    let mut x = (ai - aa).cross(&(ts - aa)).normalize();
    if x.x < 0.0 {
        x = -x;
    }
    Matrix3::from_columns(&[x, z.cross(&x), z])
}

/// The ISB clavicle frame from its two ends and the thorax's up axis.
fn clavicle_frame(sc: &Vector3<f64>, ac: &Vector3<f64>, up: &Vector3<f64>) -> Matrix3<f64> {
    let z = (ac - sc).normalize();
    let x = up.cross(&z).normalize();
    Matrix3::from_columns(&[x, z.cross(&x), z])
}

/// Own-mesh stage 10: the jugular notch and the acromioclavicular joint's
/// centre on the atlas, by the girdle's rules (world, metres): the thorax
/// frame pectoralis major's measured origins are laid in
/// (`muscles::fan_origins`).
pub(crate) fn notch_and_acromioclavicular(
    atlas: &Atlas,
    girdle: &GirdleSpec,
    glenohumeral: Vector3<f64>,
) -> Result<(Vector3<f64>, Vector3<f64>), BuildError> {
    let g = AtlasGirdle::measure(atlas, girdle, glenohumeral)?;
    Ok((g.ij, g.acromioclavicular))
}

impl AtlasGirdle {
    fn measure(
        atlas: &Atlas,
        spec: &GirdleSpec,
        glenohumeral: Vector3<f64>,
    ) -> Result<Self, BuildError> {
        let pick = |file: &str, score: &dyn Fn(&Vector3<f64>) -> f64| {
            atlas
                .mesh(file)
                .and_then(|mesh| extreme(mesh.vertices(), score))
        };
        let ij = pick(MANUBRIUM, &|v| {
            if v.z.abs() <= MIDLINE {
                v.y
            } else {
                f64::NEG_INFINITY
            }
        })?;
        let px = pick(XIPHOID, &|v| -v.y)?;
        let c7 = pick(SEVENTH_CERVICAL, &|v| -v.x)?;
        let t8 = pick(EIGHTH_THORACIC, &|v| -v.x)?;
        let thorax = thorax_frame(&ij, &c7, &t8, &px).axes;
        let scapula = Surface::of(atlas, std::slice::from_ref(&spec.scapula_mesh))?;
        let clavicle = Surface::of(atlas, std::slice::from_ref(&spec.clavicle_mesh))?;
        let manubrium = Surface::of(atlas, &[MANUBRIUM.to_string()])?;
        let ribs = Surface::of(atlas, &spec.ribs)?;
        let [ai, ts, aa] = isb_scapula_landmarks(scapula.mesh.vertices(), &glenohumeral)?;
        let cv = clavicle.mesh.vertices();
        let medial = extreme(cv, |v| -v.z)?;
        let lateral = extreme(cv, |v| v.z)?;
        // Joint centres: R6's patch rule.
        let contact = spec.joint_contact_mm * 1e-3;
        let middle = (medial.z + lateral.z) / 2.0;
        let sc_patch: Vec<_> = cv
            .iter()
            .copied()
            .filter(|v| v.z < middle && manubrium.distance(v) < contact)
            .collect();
        let ac_patch: Vec<_> = cv
            .iter()
            .copied()
            .filter(|v| v.z > middle && scapula.distance(v) < contact)
            .collect();
        let sternoclavicular = centroid(&sc_patch)?;
        let acromioclavicular = centroid(&ac_patch)?;
        let up = thorax.column(1).into_owned();
        let clavicle_angles =
            isb_angles(&(thorax.transpose() * clavicle_frame(&medial, &lateral, &up)));
        let scapula_angles = isb_angles(&(thorax.transpose() * scapula_frame(&ai, &ts, &aa)));
        Ok(Self {
            thorax,
            ij,
            sternoclavicular,
            acromioclavicular,
            glenohumeral,
            ai,
            ts,
            aa,
            clavicle_angles,
            scapula_angles,
            scapula,
            clavicle,
            ribs,
        })
    }

    /// The world rotation that takes a bone from its atlas angles to `angles`.
    fn turn(&self, atlas: &[f64; 3], angles: &[f64; 3]) -> Matrix3<f64> {
        self.thorax
            * isb_rotation(angles)
            * isb_rotation(atlas).transpose()
            * self.thorax.transpose()
    }

    /// The girdle re-posed: where a scapula point (atlas pose) goes, and the
    /// clavicle's and scapula's turns.
    fn reposed(&self, clavicle: &[f64; 3], scapula: &[f64; 3]) -> Posed {
        let rc = self.turn(&self.clavicle_angles, clavicle);
        let rs = self.turn(&self.scapula_angles, scapula);
        let ac = self.sternoclavicular + rc * (self.acromioclavicular - self.sternoclavicular);
        Posed {
            rc,
            rs,
            ac,
            atlas_ac: self.acromioclavicular,
            sc: self.sternoclavicular,
        }
    }

    /// Distance of a point from the ribs, negative when it lies inside the
    /// rib cage (on the thorax's axis side of the nearest rib surface).
    fn rib_distance(&self, point: &Vector3<f64>) -> f64 {
        let near = self.ribs.tree.closest_point(point);
        let up = self.thorax.column(1).into_owned();
        let out = near.point - self.ij;
        let radial = (out - up * up.dot(&out)).normalize();
        let sign = if (point - near.point).dot(&radial) < 0.0 {
            -1.0
        } else {
            1.0
        };
        sign * near.distance
    }
}

/// A re-posed girdle.
struct Posed {
    rc: Matrix3<f64>,
    rs: Matrix3<f64>,
    ac: Vector3<f64>,
    atlas_ac: Vector3<f64>,
    sc: Vector3<f64>,
}

impl Posed {
    fn scapula_point(&self, v: &Vector3<f64>) -> Vector3<f64> {
        self.ac + self.rs * (v - self.atlas_ac)
    }

    fn clavicle_point(&self, v: &Vector3<f64>) -> Vector3<f64> {
        self.sc + self.rc * (v - self.sc)
    }

    /// A world point back in the scapula's atlas pose.
    fn back_in_scapula(&self, world: &Vector3<f64>) -> Vector3<f64> {
        self.atlas_ac + self.rs.transpose() * (world - self.ac)
    }
}

/// ISB angles from the measured names: clavicle (−retraction, −elevation,
/// axial rotation), scapula (protraction, −upward rotation, posterior tilt),
/// in radians, from degrees.
fn clavicle_isb(retraction: f64, elevation: f64, axial: f64) -> [f64; 3] {
    [-retraction.to_radians(), -elevation.to_radians(), axial]
}

fn scapula_isb(protraction: f64, upward: f64, tilt: f64) -> [f64; 3] {
    [
        protraction.to_radians(),
        -upward.to_radians(),
        tilt.to_radians(),
    ]
}

/// Nelder–Mead minimisation (Nelder & Mead 1965), standard coefficients.
fn nelder_mead(
    cost: impl Fn(&[f64]) -> f64,
    start: &[f64],
    step: &[f64],
    iterations: usize,
) -> Vec<f64> {
    let n = start.len();
    let mut points: Vec<Vec<f64>> = vec![start.to_vec()];
    for i in 0..n {
        let mut p = start.to_vec();
        p[i] += step[i];
        points.push(p);
    }
    let mut values: Vec<f64> = points.iter().map(|p| cost(p)).collect();
    for _ in 0..iterations {
        let mut order: Vec<usize> = (0..=n).collect();
        order.sort_by(|a, b| values[*a].total_cmp(&values[*b]));
        points = order.iter().map(|&i| points[i].clone()).collect();
        values = order.iter().map(|&i| values[i]).collect();
        let centre: Vec<f64> = (0..n)
            .map(|j| points[..n].iter().map(|p| p[j]).sum::<f64>() / n as f64)
            .collect();
        let along = |t: f64| -> Vec<f64> {
            (0..n)
                .map(|j| centre[j] + t * (centre[j] - points[n][j]))
                .collect()
        };
        let reflected = along(1.0);
        let fr = cost(&reflected);
        if fr < values[0] {
            let expanded = along(2.0);
            let fe = cost(&expanded);
            (points[n], values[n]) = if fe < fr {
                (expanded, fe)
            } else {
                (reflected, fr)
            };
        } else if fr < values[n - 1] {
            (points[n], values[n]) = (reflected, fr);
        } else {
            let contracted = along(-0.5);
            let fc = cost(&contracted);
            if fc < values[n] {
                (points[n], values[n]) = (contracted, fc);
            } else {
                for i in 1..=n {
                    points[i] = (0..n)
                        .map(|j| points[0][j] + 0.5 * (points[i][j] - points[0][j]))
                        .collect();
                    values[i] = cost(&points[i]);
                }
            }
        }
    }
    let best = (0..=n)
        .min_by(|a, b| values[*a].total_cmp(&values[*b]))
        .unwrap_or(0);
    points[best].clone()
}

fn degrees(v: f64) -> String {
    format!("{:.1}°", v.to_degrees())
}

fn mm(v: f64) -> String {
    format!("{:.1} mm", v * 1e3)
}

pub(crate) fn point_mm(v: &Vector3<f64>) -> String {
    format!("({:.1}, {:.1}, {:.1}) mm", v.x * 1e3, v.y * 1e3, v.z * 1e3)
}

/// The measured names of a posture: scapula protraction, upward rotation,
/// posterior tilt; clavicle retraction, elevation (degrees).
fn named(clavicle: &[f64; 3], scapula: &[f64; 3]) -> [f64; 5] {
    [
        scapula[0].to_degrees(),
        -scapula[1].to_degrees(),
        scapula[2].to_degrees(),
        -clavicle[0].to_degrees(),
        -clavicle[1].to_degrees(),
    ]
}

/// Issue I54: the tendon slack lengths of the muscles whose operating length
/// was measured in living people with the arm raised
/// (`OperatingSpec::girdle_moves`), for the model with the girdle fixed.
///
/// A living shoulder blade turns with the raised arm, so the pose is the
/// moving girdle's, and the slack length is the one set there. Set in the
/// same pose of the fixed girdle, which puts all the raising into the
/// glenohumeral joint, it would give the fibres another length at the side,
/// where the two girdles stand alike. The fixed girdle's slack length is
/// therefore the moving one's, changed by what little the path itself
/// differs with the arm at the side, so that the fibres there are as long.
pub fn living_poses(
    spec: &Spec,
    definition: &mut ArmDefinition,
    notes: &mut Vec<String>,
) -> Result<(), BuildError> {
    let Some(girdle) = &spec.girdle else {
        return Ok(());
    };
    let fixed = Arm::assemble_as_drawn(definition.clone(), Tendon::Rigid)?;
    let moving = Arm::assemble_with(definition.clone(), Tendon::Rigid, Girdle::Rhythm)?;
    let raising: Vec<&str> = definition
        .bodies
        .iter()
        .find(|body| body.joints.iter().any(|j| j.coordinate == girdle.flexion))
        .ok_or_else(|| BuildError::Spec(format!("no body has `{}`", girdle.flexion)))?
        .joints
        .iter()
        .map(|joint| joint.coordinate.as_str())
        .collect();
    let mut set = Vec::new();
    for muscle in &spec.muscles {
        let operating = spec.operating.get(&muscle.operating).ok_or_else(|| {
            BuildError::Spec(format!("no operating entry `{}`", muscle.operating))
        })?;
        if !operating.girdle_moves {
            continue;
        }
        let norm = operating.norm_fibre_length.ok_or_else(|| {
            BuildError::Spec(format!(
                "`{}`: `girdle_moves` needs a pose and its `norm_fibre_length`",
                muscle.operating
            ))
        })?;
        let mut side = operating.pose_deg.clone();
        side.retain(|name, _| !raising.contains(&name.as_str()));
        let length = |arm: &Arm| -> Result<f64, BuildError> {
            let index = arm
                .muscle(&muscle.name)
                .ok_or_else(|| BuildError::Spec(format!("no muscle `{}`", muscle.name)))?;
            arm.model.muscles()[index]
                .path
                .state(arm.model.skeleton(), &stated_pose(arm, &side)?)
                .map(|state| state.length)
                .map_err(|error| BuildError::Spec(format!("{}: {error}", muscle.name)))
        };
        let slack = definition
            .girdle
            .iter()
            .flat_map(|g| &g.tendon_slack_lengths)
            .find(|t| t.muscle == muscle.name)
            .map(|t| t.tendon_slack_length)
            .ok_or_else(|| {
                BuildError::Spec(format!(
                    "`{}` has no slack length with the girdle moving",
                    muscle.name
                ))
            })?;
        set.push((
            &muscle.name,
            operating,
            norm,
            slack,
            length(&fixed)? - length(&moving)?,
        ));
    }
    for (name, operating, norm, moving_slack, change) in set {
        let found = definition
            .muscles
            .iter_mut()
            .find(|m| m.name == *name)
            .ok_or_else(|| BuildError::Spec(format!("no muscle `{name}`")))?;
        let before = found.tendon_slack_length;
        found.tendon_slack_length = round(moving_slack + change);
        let rule = format!(
            "The path length in the stated pose, the shoulder blade turning with the arm as a \
             living one does (the moving girdle), less the fibres at {norm} of optimal length: \
             {:.1} mm; with the girdle fixed {:.1} mm, which gives the fibres the same length with \
             the arm at the side, where the path differs by {:+.1} mm (set in the raised pose of \
             the fixed girdle it would be {:.1} mm).",
            moving_slack * 1e3,
            found.tendon_slack_length * 1e3,
            change * 1e3,
            before * 1e3
        );
        if let Some(entry) = found
            .provenance
            .iter_mut()
            .find(|entry| entry.of == "tendon_slack_length")
        {
            entry.note = format!("{rule} {}", operating.note);
        }
        if let Some(entry) = definition
            .girdle
            .iter_mut()
            .flat_map(|g| &mut g.tendon_slack_lengths)
            .find(|t| t.muscle == *name)
        {
            entry.note.clone_from(&rule);
        }
        notes.push(format!(
            "**{name}**, tendon slack length (issue I54). {rule}"
        ));
    }
    Ok(())
}

/// The girdle's entry and lines for the build report.
pub fn build(
    atlas: &Atlas,
    spec: &Spec,
    girdle: &GirdleSpec,
    definition: &ArmDefinition,
) -> Result<(GirdleDefinition, Vec<String>), BuildError> {
    let humerus = definition
        .bodies
        .iter()
        .find(|body| body.joints.iter().any(|j| j.coordinate == girdle.flexion))
        .ok_or_else(|| BuildError::Spec(format!("no body has `{}`", girdle.flexion)))?;
    let reference = |name: &str| {
        humerus
            .joints
            .iter()
            .find(|j| j.coordinate == name)
            .map(|j| j.reference_angle)
            .ok_or_else(|| BuildError::Spec(format!("no coordinate `{name}`")))
    };
    let glenohumeral = Vector3::from(humerus.joint_centre);
    let g = AtlasGirdle::measure(atlas, girdle, glenohumeral)?;
    let mut notes = vec![format!(
        "Shoulder girdle (report `shoulder-round1-girdle.md`): ISB landmarks of the atlas \
         scapula AI {}, TS {}, AA {}; sternoclavicular centre {} and acromioclavicular centre {} \
         (centroids of the clavicle's vertices within {} mm of the manubrium and of the \
         scapula); humeral head centre {}.",
        point_mm(&g.ai),
        point_mm(&g.ts),
        point_mm(&g.aa),
        point_mm(&g.sternoclavicular),
        point_mm(&g.acromioclavicular),
        girdle.joint_contact_mm,
        point_mm(&g.glenohumeral)
    )];
    let atlas_named = named(&g.clavicle_angles, &g.scapula_angles);

    // The measured composite, and the fit that keeps the scapula on the ribs.
    let r = &girdle.rest;
    let targets = [
        &r.scapula_protraction,
        &r.scapula_upward_rotation,
        &r.scapula_posterior_tilt,
        &r.clavicle_retraction,
        &r.clavicle_elevation,
    ];
    let posture = |x: &[f64]| {
        (
            clavicle_isb(x[3], x[4], g.clavicle_angles[2]),
            scapula_isb(x[0], x[1], x[2]),
        )
    };
    let (ai_atlas, ts_atlas) = (g.rib_distance(&g.ai), g.rib_distance(&g.ts));
    let clearances = |x: &[f64]| {
        let (c, s) = posture(x);
        let posed = g.reposed(&c, &s);
        (
            g.rib_distance(&posed.scapula_point(&g.ai)),
            g.rib_distance(&posed.scapula_point(&g.ts)),
        )
    };
    let cost = |x: &[f64]| {
        let angles: f64 = targets
            .iter()
            .zip(x)
            .map(|(t, v)| ((v - t.mean) / t.sd).powi(2))
            .sum();
        let (ai, ts) = clearances(x);
        angles
            + girdle.rib_weight_per_mm2
                * (((ai - ai_atlas) * 1e3).powi(2) + ((ts - ts_atlas) * 1e3).powi(2))
    };
    let composite: Vec<f64> = targets.iter().map(|t| t.mean).collect();
    // From the atlas posture, which lies on the ribs: a start at the
    // composite can pass through the cage.
    let fitted = nelder_mead(cost, &atlas_named, &[5.0, 5.0, 5.0, 3.0, 2.0], 600);
    let fitted: Vec<f64> = fitted.iter().map(|v| (v * 10.0).round() / 10.0).collect();
    let (ai_composite, ts_composite) = clearances(&composite);
    let (ai_fit, ts_fit) = clearances(&fitted);
    let names = [
        "scapular protraction",
        "scapular upward rotation",
        "scapular posterior tilt",
        "clavicle retraction",
        "clavicle elevation",
    ];
    let mut table = String::from(
        "Resting posture, ISB angles against the atlas's thorax frame (degrees): angle | atlas | \
         measured composite (SD) | adopted (z)",
    );
    for (k, name) in names.iter().enumerate() {
        table.push_str(&format!(
            "; {name} | {:.1} | {:.1} ({:.1}) | {:.1} ({:+.2})",
            atlas_named[k],
            targets[k].mean,
            targets[k].sd,
            fitted[k],
            (fitted[k] - targets[k].mean) / targets[k].sd
        ));
    }
    notes.push(table + ".");
    notes.push(format!(
        "The scapula on the ribs (signed distance, negative inside the cage): AI {} and TS {} \
         in the atlas; {} and {} with the composite angles applied as they are (the scapula \
         would stand off the ribs); {} and {} as adopted. The adopted posture is the one \
         nearest the composite, in standard deviations, at which AI and TS keep their atlas \
         distances (weight {} per mm²).",
        mm(ai_atlas),
        mm(ts_atlas),
        mm(ai_composite),
        mm(ts_composite),
        mm(ai_fit),
        mm(ts_fit),
        girdle.rib_weight_per_mm2
    ));
    let (clavicle_rest, scapula_rest) = posture(&fitted);
    let posed = g.reposed(&clavicle_rest, &scapula_rest);
    let head_rest = posed.scapula_point(&g.glenohumeral);
    notes.push(format!(
        "At rest the acromioclavicular centre moves {} and the humeral head centre {} \
         ({} in all) from the atlas pose.",
        point_mm(&(posed.ac - g.acromioclavicular)),
        point_mm(&(head_rest - g.glenohumeral)),
        mm((head_rest - g.glenohumeral).norm())
    ));
    // Checks at rest: the scapula's vertices inside the cage, the clavicle
    // against the scapula at the AC joint, the humerus against the ribs.
    let inside_cage = |p: &Posed| {
        g.scapula
            .mesh
            .vertices()
            .iter()
            .filter(|v| g.rib_distance(&p.scapula_point(v)) < 0.0)
            .count()
    };
    let inside = inside_cage(&posed);
    // How deep the vertices inside the cage lie, and where.
    let mut depths: Vec<(f64, Vector3<f64>)> = g
        .scapula
        .mesh
        .vertices()
        .iter()
        .filter_map(|v| {
            let d = g.rib_distance(&posed.scapula_point(v));
            (d < 0.0).then_some((-d, *v))
        })
        .collect();
    depths.sort_by(|a, b| b.0.total_cmp(&a.0));
    if let Some((deepest, at)) = depths.first() {
        let mean = depths.iter().map(|(d, _)| d).sum::<f64>() / depths.len() as f64;
        let over = |limit: f64| depths.iter().filter(|(d, _)| *d > limit).count();
        notes.push(format!(
            "Of the scapula's vertices inside the rib cage at rest, the deepest lies {} inside \
             (atlas-pose position {}, {:.0} % of the way from the inferior angle to the top), the \
             mean {}; {} lie more than 2 mm and {} more than 5 mm inside.",
            mm(*deepest),
            point_mm(at),
            100.0 * (at.y - g.ai.y)
                / (g.scapula
                    .mesh
                    .vertices()
                    .iter()
                    .map(|v| v.y)
                    .fold(f64::NEG_INFINITY, f64::max)
                    - g.ai.y),
            mm(mean),
            over(0.002),
            over(0.005)
        ));
    }
    let ac_gap = |p: &Posed| {
        g.clavicle
            .mesh
            .vertices()
            .iter()
            .filter(|v| v.z > g.acromioclavicular.z - 0.03)
            .map(|v| g.scapula.distance(&p.back_in_scapula(&p.clavicle_point(v))))
            .fold(f64::INFINITY, f64::min)
    };
    let atlas_posed = g.reposed(&g.clavicle_angles, &g.scapula_angles);
    notes.push(format!(
        "At rest {inside} of the scapula's {} vertices lie inside the rib cage by the signed \
         rule above ({} in the atlas pose); the least distance from the clavicle's lateral end \
         to the scapula is {} ({} in the atlas).",
        g.scapula.mesh.vertices().len(),
        inside_cage(&atlas_posed),
        mm(ac_gap(&posed)),
        mm(ac_gap(&atlas_posed))
    ));

    let rhythm = &girdle.rhythm;
    let mut definition_girdle = GirdleDefinition {
        thorax_axes: [0, 1, 2].map(|k| {
            let c = g.thorax.column(k);
            [round(c[0]), round(c[1]), round(c[2])]
        }),
        sternoclavicular_centre: g.sternoclavicular.map(round).into(),
        acromioclavicular_centre: g.acromioclavicular.map(round).into(),
        clavicle: GirdleBoneDefinition {
            meshes: vec![girdle.clavicle_mesh.clone()],
            atlas_angles: g.clavicle_angles.map(round),
            rest_angles: clavicle_rest.map(round),
            rhythm: [
                -rhythm.clavicle_retraction,
                -rhythm.clavicle_elevation,
                rhythm.clavicle_posterior_rotation,
            ],
        },
        scapula: GirdleBoneDefinition {
            meshes: vec![girdle.scapula_mesh.clone()],
            atlas_angles: g.scapula_angles.map(round),
            rest_angles: scapula_rest.map(round),
            rhythm: [
                rhythm.scapula_protraction,
                -rhythm.scapula_upward_rotation,
                rhythm.scapula_posterior_tilt,
            ],
        },
        flexion: girdle.flexion.clone(),
        abduction: girdle.abduction.clone(),
        rest_flexion: reference(&girdle.flexion)?,
        rest_abduction: reference(&girdle.abduction)?,
        linear_from: round(girdle.linear_from_deg.to_radians()),
        extension_scale: round(girdle.extension_scale_deg.to_radians()),
        carried: Vec::new(),
        tendon_slack_lengths: Vec::new(),
        wraps: Vec::new(),
        capsule: Vec::new(),
        glenoid: None,
        capsule_membrane: None,
        capsule_fibre_membrane: None,
        muscles: Vec::new(),
        scapulothoracic: None,
        provenance: girdle
            .provenance
            .iter()
            .map(|p| Provenance {
                of: p.of.clone(),
                kind: p.kind.clone(),
                source: p.source.clone(),
                note: p.note.clone(),
            })
            .collect(),
    };
    for (k, name) in names.iter().enumerate() {
        definition_girdle.provenance.push(Provenance {
            of: format!("rest {name}"),
            kind: "derived".into(),
            source: String::new(),
            note: format!(
                "Atlas {:.1}°; measured composite {:.1}° (SD {:.1}): {}; adopted {:.1}°, the \
                 posture nearest the composite at which the scapula's AI and TS keep their atlas \
                 distances from the ribs.",
                atlas_named[k], targets[k].mean, targets[k].sd, targets[k].note, fitted[k]
            ),
        });
    }

    // The origins the girdle carries.
    let reach = girdle.carried_reach_mm * 1e-3;
    let mut carried_note = Vec::new();
    for muscle in &definition.muscles {
        // The origin, and (own-mesh stage 10) every point of the muscle's
        // parts that lies on the trunk: a fan's lines and the share of its
        // first line taken back (`muscles::fan_parts`).
        let mut points: Vec<(Option<usize>, usize, &[f64; 3])> = Vec::new();
        if let Some(origin) = muscle.points.first().filter(|p| p.body == "thorax") {
            points.push((None, 0, &origin.at));
        }
        for (k, part) in muscle.parts.iter().enumerate() {
            for (i, point) in part.points.iter().enumerate() {
                if point.body == "thorax" {
                    points.push((Some(k), i, &point.at));
                }
            }
        }
        for (part, point, at) in points {
            let at = Vector3::from(*at);
            let (ds, dc) = (g.scapula.distance(&at), g.clavicle.distance(&at));
            let bone = if ds.min(dc) > reach {
                continue;
            } else if ds <= dc {
                "scapula"
            } else {
                "clavicle"
            };
            definition_girdle.carried.push(CarriedPointDefinition {
                muscle: muscle.name.clone(),
                point,
                part,
                bone: bone.into(),
            });
            carried_note.push(match part {
                None => format!("{} ({bone}, {})", muscle.name, mm(ds.min(dc))),
                Some(k) => format!(
                    "{} part {k} point {point} ({bone}, {})",
                    muscle.name,
                    mm(ds.min(dc))
                ),
            });
        }
    }
    notes.push(format!(
        "Origins carried by the girdle (within {} mm of the bone): {}.",
        girdle.carried_reach_mm,
        carried_note.join(", ")
    ));

    // The coracoacromial arch: a finite cylinder in the scapula from the
    // back of the acromion's underside to the coracoid's tip, its lower
    // surface through the point of the underside nearest the head.
    let head_radius = atlas.fitted_radius("humeral_head")?;
    let arch = Arch::measure(&g, head_radius, girdle.arch_radius_mm * 1e-3)?;
    notes.push(arch.describe(&g));
    for muscle in &girdle.arch_muscles {
        definition_girdle.wraps.push(GirdleWrapDefinition {
            muscle: muscle.clone(),
            after_point: 0,
            surface: WrapSurface::Cylinder {
                point: arch.point.map(round).into(),
                axis: arch.axis.map(round).into(),
                radius: round(arch.radius),
                sense: WrapSense::Shortest,
                least_turn: 0.0,
                ends: Some([0.0, round(arch.length)]),
                held: false,
                rims: false,
                friction: 0.0,
                cam: None,
            },
        });
    }

    // Tendon slack lengths set again with the girdle moving.
    let mut moving = definition.clone();
    moving.girdle = Some(definition_girdle.clone());
    let fixed_arm = Arm::assemble_as_drawn(definition.clone(), Tendon::Rigid)?;
    let moving_arm = Arm::assemble_with(moving.clone(), Tendon::Rigid, Girdle::Rhythm)?;
    let shoulder: Vec<usize> = humerus
        .joints
        .iter()
        .filter_map(|j| fixed_arm.coordinate(&j.coordinate))
        .collect();
    let mut changed = Vec::new();
    for (index, muscle) in definition.muscles.iter().enumerate() {
        if muscle.points.first().map(|p| p.body.as_str()) != Some("thorax") {
            continue;
        }
        let muscle_spec = spec
            .muscles
            .iter()
            .find(|m| m.name == muscle.name)
            .ok_or_else(|| BuildError::Spec(format!("no muscle `{}`", muscle.name)))?;
        let operating = spec.operating.get(&muscle_spec.operating).ok_or_else(|| {
            BuildError::Spec(format!("no operating entry `{}`", muscle_spec.operating))
        })?;
        let length = |arm: &Arm, q: &DVector<f64>| -> Result<f64, BuildError> {
            arm.model.muscles()[index]
                .path
                .state(arm.model.skeleton(), q)
                .map(|state| state.length)
                .map_err(|error| BuildError::Spec(format!("{}: {error}", muscle.name)))
        };
        let (change, rule) = if operating.middle_of_range.is_some() {
            let middle = |arm: &Arm| -> Result<f64, BuildError> {
                let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
                for q in shoulder_grid(arm, &shoulder) {
                    let l = length(arm, &q)?;
                    low = low.min(l);
                    high = high.max(l);
                }
                Ok((low + high) / 2.0)
            };
            (
                middle(&moving_arm)? - middle(&fixed_arm)?,
                "the middle of its range of length over the shoulder's ranges",
            )
        } else {
            let q = stated_pose(&fixed_arm, &operating.pose_deg)?;
            (
                length(&moving_arm, &q)? - length(&fixed_arm, &q)?,
                "its length in the calibration pose",
            )
        };
        let value = round(muscle.tendon_slack_length + change);
        definition_girdle
            .tendon_slack_lengths
            .push(GirdleTendonDefinition {
                muscle: muscle.name.clone(),
                tendon_slack_length: value,
                note: format!(
                "The fixed-girdle value {:.1} mm changed by the change the moving girdle makes to \
                 {rule} ({:+.1} mm), so that the fibres keep the operating length of the \
                 calibration (`{}`).",
                muscle.tendon_slack_length * 1e3,
                change * 1e3,
                muscle_spec.operating
            ),
            });
        changed.push(format!("{} {:+.1}", muscle.name, change * 1e3));
    }
    notes.push(format!(
        "Tendon slack lengths with the girdle moving, change from the length the fixed girdle \
         gives in the same pose (mm): {}.",
        changed.join(", ")
    ));
    // The capsule's lines.
    let glenoid = Glenoid::measure(&g, head_radius)?;
    notes.push(format!(
        "Glenoid (R18c's patch rule): centre {}, {} high and {} wide; capsule lines leave its \
         rim at the clock positions of the specification (12 superior, 3 anterior) and reach \
         the head {}° from its articular centre.",
        point_mm(&glenoid.centre),
        mm(glenoid.height),
        mm(glenoid.width),
        girdle.articular_margin_deg
    ));
    let mut capsule_notes = Vec::new();
    definition_girdle.glenoid = Some(glenoid.frame());
    let scapular = Scapular::new(&glenoid, definition)?;
    let mut taut_lengths = Vec::new();
    // Own-mesh stage 7 (staged): the humeral ends from the head's own
    // articular margin (R54a section 3), not from the glenoid's facing
    // direction; the measured lengths are then checks.
    let head_frame = if spec.shoulder_stage("capsule") {
        let (frame, humerus) = crate::sites::HeadFrame::of_model(atlas, spec)?;
        notes.push(format!(
            "Capsule (own-mesh stage 7): humeral ends by the head frame, each the outermost bone \
             on the ray from the head's centre at its clock, its band's centre beyond the \
             articular margin, and at least 1 mm outside the head's sphere about the joint's \
             centre ({}). {}",
            mm(head_radius + 0.001),
            frame.describe()
        ));
        Some((frame, humerus))
    } else {
        None
    };
    for line in &girdle.capsule {
        let start = match line.glenoid_clock {
            Some(clock) => glenoid.rim(clock),
            None => glenoid.coracoid_base(&g)?,
        };
        let end = glenoid.on_head(line.humerus_clock, girdle.articular_margin_deg, head_radius);
        let measured_end = match (&head_frame, line.beyond_margin_mm) {
            (Some((frame, humerus)), Some(beyond)) => Some(capsule_end(
                frame,
                humerus,
                line.humerus_clock,
                beyond * 1e-3,
                &g.glenohumeral,
                head_radius + 0.001,
            )?),
            (Some(_), None) => {
                return Err(BuildError::Spec(format!(
                    "capsule line `{}` needs `beyond_margin_mm` with the capsule stage on",
                    line.name
                )))
            }
            _ => None,
        };
        let end = measured_end.as_ref().map_or(end, |found| found.at);
        let mut defined = CapsuleLineDefinition {
            name: line.name.clone(),
            glenoid: start.map(round).into(),
            humerus: end.map(round).into(),
            head_centre: g.glenohumeral.map(round).into(),
            head_radius: round(head_radius),
            zero_load_length: 1.0,
            law: match (&line.veronda_westmann, line.stiffness_n_per_mm) {
                (Some(vw), None) => CapsuleLaw::VerondaWestmann {
                    c1: vw.c1_mpa * 1e6,
                    c2: vw.c2,
                    area: vw.width_mm * vw.thickness_mm * 1e-6,
                },
                (None, Some(k)) => CapsuleLaw::Linear {
                    stiffness: k * 1e3,
                    toe_strain: line.toe_strain.unwrap_or(0.03),
                },
                _ => {
                    return Err(BuildError::Spec(format!(
                        "capsule line `{}` needs one law",
                        line.name
                    )))
                }
            },
            provenance: line
                .provenance
                .iter()
                .map(|p| Provenance {
                    of: p.of.clone(),
                    kind: p.kind.clone(),
                    source: p.source.clone(),
                    note: p.note.clone(),
                })
                .collect(),
        };
        // The line's length in pose `q` with its humeral end at `end`.
        let length_with = |end: &Vector3<f64>, q: &DVector<f64>| -> Result<f64, BuildError> {
            let bundle = biomech_arm::path_on(
                &line.name,
                &[
                    PointDefinition {
                        body: "scapula".into(),
                        at: defined.glenoid,
                    },
                    PointDefinition {
                        body: "humerus".into(),
                        at: (*end).into(),
                    },
                ],
                &[WrapDefinition {
                    after_point: 0,
                    body: "humerus".into(),
                    surface: WrapSurface::Sphere {
                        centre: defined.head_centre,
                        radius: defined.head_radius,
                    },
                }],
                &moving_arm.bodies,
            )?;
            Ok(bundle
                .state(moving_arm.model.skeleton(), q)
                .map_err(|error| BuildError::Spec(format!("{}: {error}", line.name)))?
                .length)
        };
        // With its humeral end `margin` degrees from the head's articular
        // centre facing the glenoid (the committed rule).
        let on_head = |margin: f64| glenoid.on_head(line.humerus_clock, margin, head_radius);
        let mut postures = line
            .taut_deg
            .iter()
            .map(|posture| stated_pose(&moving_arm, posture))
            .collect::<Result<Vec<_>, _>>()?;
        for posture in &line.taut_gh {
            let wanted = |name: &str| posture.get(name).copied().unwrap_or(0.0).to_radians();
            postures.push(scapular.pose(&moving_arm, wanted("abduction"), wanted("rotation"))?);
        }
        let first = postures
            .first()
            .ok_or_else(|| BuildError::Spec(format!("`{}` has no taut posture", line.name)))?;
        // Where a band's length was measured, its humeral end is placed
        // along the head so that the band has that length in its first
        // taut posture (bisection; the length grows with the arc).
        // With the head frame (own-mesh stage 7) the end is measured and the
        // length is a check.
        let (end, placed) = match &measured_end {
            Some(found) => {
                let first_length = length_with(&found.at, first)?;
                // The check, where the length was measured, in the line's
                // provenance (read by biomech_arm's shoulder_sites test).
                defined.provenance.push(Provenance {
                    of: "length in its first taut posture".into(),
                    kind: "derived".into(),
                    source: "momma2018".into(),
                    note: format!(
                        "{:.2} mm: the line's length in its first taut posture with its humeral end \
                         by the head frame (own-mesh stage 7: {:.2} h, {:.2} mm beyond the head's \
                         margin, momma2018's band; clock dekker2020, abstract){}.",
                        first_length * 1e3,
                        line.humerus_clock,
                        line.beyond_margin_mm.unwrap_or_default(),
                        line.length_mm.map_or(String::new(), |l| format!(
                            "; the spec's {l} mm is now a check, not fitted"
                        ))
                    ),
                });
                (
                    found.at,
                    format!(
                        "humeral end at {:.2} h, {:.2} mm beyond the head's margin, {:.1}° from \
                         its articular axis ({}); {} in its first taut posture{}",
                        line.humerus_clock,
                        line.beyond_margin_mm.unwrap_or_default(),
                        found.from_axis_deg,
                        if found.moved > 0.0 {
                            format!("the bone {} inside the sphere, moved out", mm(found.moved))
                        } else {
                            format!("on the bone, {} outside the sphere", mm(found.outside))
                        },
                        mm(first_length),
                        line.length_mm.map_or(String::new(), |l| format!(
                            " against the measured {l} mm (a check, not fitted)"
                        ))
                    ),
                )
            }
            None => {
                let margin = match line.length_mm {
                    Some(wanted) => {
                        let (mut low, mut high) = (40.0_f64, 110.0_f64);
                        for _ in 0..50 {
                            let middle = 0.5 * (low + high);
                            if length_with(&on_head(middle), first)? < wanted * 1e-3 {
                                low = middle;
                            } else {
                                high = middle;
                            }
                        }
                        0.5 * (low + high)
                    }
                    None => girdle.articular_margin_deg,
                };
                (
                    on_head(margin),
                    format!(
                        "humeral end {margin:.0}° from the articular centre{}",
                        line.length_mm.map_or(String::new(), |l| format!(
                            ", set by its measured length {l} mm"
                        ))
                    ),
                )
            }
        };
        defined.humerus = end.map(round).into();
        // Zero-load length: the line's length in its strain-free posture
        // where one was measured, otherwise the shortest of its lengths in
        // the postures in which it was measured (or chosen) to become taut.
        let mut shortest = f64::INFINITY;
        let mut lengths = Vec::new();
        for q in &postures {
            let length = length_with(&end, q)?;
            lengths.push(mm(length));
            shortest = shortest.min(length);
        }
        let strain_free = match &line.strain_free_gh {
            Some(posture) => {
                let wanted = |name: &str| posture.get(name).copied().unwrap_or(0.0).to_radians();
                let q = scapular.pose(&moving_arm, wanted("abduction"), wanted("rotation"))?;
                Some(length_with(&end, &q)?)
            }
            None => None,
        };
        let rest_length = length_with(&end, &moving_arm.reference_pose())?;
        let mut slack_floor = 0.0_f64;
        for posture in &line.slack_deg {
            slack_floor = slack_floor.max(length_with(&end, &stated_pose(&moving_arm, posture)?)?);
        }
        let shortest = shortest.max(slack_floor);
        defined.zero_load_length = round(strain_free.unwrap_or(shortest));
        taut_lengths.push((line.end_of_stretch, shortest, strain_free));
        capsule_notes.push(format!(
            "{} ({placed}) {} at rest, {} in its taut postures{}, zero-load {}",
            line.name,
            mm(rest_length),
            lengths.join(" and "),
            strain_free.map_or(String::new(), |l| format!(", {} where strain-free", mm(l))),
            mm(strain_free.unwrap_or(shortest))
        ));
        definition_girdle.capsule.push(defined);
    }
    // Own-mesh stage 7: each line's humeral end and lengths, for the report
    // (collected since shoulder round 1, not printed before).
    notes.push(format!("Capsule lines: {}.", capsule_notes.join("; ")));
    // The strain at which a band is fully taut (nourissat2024's angles):
    // that of the bands whose strain-free posture is also measured, given
    // to the bands with only fully-taut angles.
    let full: Vec<f64> = taut_lengths
        .iter()
        .filter_map(|(end, shortest, free)| match (end, free) {
            (true, Some(free)) => Some(shortest / free - 1.0),
            _ => None,
        })
        .collect();
    if !full.is_empty() {
        let found = full.iter().sum::<f64>() / full.len() as f64;
        // A band that is still slack at its fully-taut angles says the line
        // cannot stand for both studies; it then takes no extra strain.
        let strain = found.max(0.0);
        for (line, (end, shortest, free)) in definition_girdle.capsule.iter_mut().zip(&taut_lengths)
        {
            if *end && free.is_none() {
                line.zero_load_length = round(shortest / (1.0 + strain));
                line.provenance.push(Provenance {
                    of: "zero_load_length".into(),
                    kind: "derived".into(),
                    source: "nourissat2024".into(),
                    note: format!(
                        "Its shortest length where nourissat2024 found it fully taut, {}, over one \
                         plus {strain:.3}, the strain at which the anterior band is fully taut at \
                         that study's angles when its zero-load length is its length in \
                         moore2010's strain-free posture.",
                        mm(*shortest)
                    ),
                });
            }
        }
        notes.push(format!(
            "Capsule: the anterior band of the inferior glenohumeral ligament, from its \
             strain-free length (moore2010's reference posture), is at {:.1} % strain at \
             nourissat2024's fully-taut angles; the bands with only fully-taut angles take {:.1} \
             % there.",
            found * 100.0,
            strain * 100.0
        ));
    }
    if let Some(fit) = &girdle.capsule_fit {
        // The lines are bands of a sheet (moore2010): the sheet between and
        // beside them carries load too. One factor on the cross-sections of
        // the lines with a tissue law (the Veronda–Westmann fits) is set so
        // that the lines hold the measured torque at the measured posture;
        // the two ligaments with measured stiffness keep it.
        let rotation = moving_arm
            .coordinate("shoulder_rotation")
            .ok_or_else(|| BuildError::Spec("no shoulder rotation".into()))?;
        let fit_q = scapular.pose(
            &moving_arm,
            fit.abduction_deg.to_radians(),
            -fit.external_deg.to_radians(),
        )?;
        let free_q = scapular.pose(
            &moving_arm,
            fit.abduction_deg.to_radians(),
            -10.0_f64.to_radians(),
        )?;
        let with_factor = |factor: f64| {
            let mut trial = definition_girdle.clone();
            for line in &mut trial.capsule {
                if let CapsuleLaw::VerondaWestmann { area, .. } = &mut line.law {
                    *area *= factor;
                }
            }
            trial
        };
        let torque_with = |girdle_definition: &GirdleDefinition,
                           q: &DVector<f64>|
         -> Result<f64, BuildError> {
            let mut total = 0.0;
            for line in biomech_arm::girdle::capsule_lines(girdle_definition, &moving_arm.bodies)? {
                let state = line
                    .path
                    .state(moving_arm.model.skeleton(), q)
                    .map_err(|error| BuildError::Spec(format!("{}: {error}", line.name)))?;
                total += line.tension(state.length).0 * state.moment_arms[rotation];
            }
            Ok(total)
        };
        let (mut low, mut high) = (0.1_f64, 50.0_f64);
        for _ in 0..60 {
            let middle = (low * high).sqrt();
            if torque_with(&with_factor(middle), &fit_q)? < fit.torque_nm {
                low = middle;
            } else {
                high = middle;
            }
        }
        let factor = round((low * high).sqrt());
        let reference_gh = scapular.angles(&moving_arm, &moving_arm.reference_pose())?;
        definition_girdle = with_factor(factor);
        for line in &mut definition_girdle.capsule {
            if matches!(line.law, CapsuleLaw::VerondaWestmann { .. }) {
                line.provenance.push(Provenance {
                    of: "area".into(),
                    kind: "calibrated".into(),
                    source: fit.source.clone(),
                    note: format!(
                        "The band's cross-section times {factor:.2}, the one factor on every \
                         tissue-law line at which the capsule's lines hold {} N·m against external \
                         rotation at {}° of glenohumeral abduction and {}° of external rotation \
                         (the sheet between and beside the bands carries load too, moore2010): {} \
                         A calibration, not a measurement: kept by the owner's decision of \
                         2026-11-19 until a capsule membrane replaces the lines' sheet factor \
                         (complete-arm-roadmap.md, shoulder; reports/shoulder-round3.md).",
                        fit.torque_nm, fit.abduction_deg, fit.external_deg, fit.note
                    ),
                });
            }
        }
        notes.push(format!(
            "Capsule sheet factor (calibrated; kept by the owner's decision of 2026-11-19 until a \
             capsule membrane replaces it): the tissue-law lines' cross-sections times {factor:.2}, so that \
             the lines hold {} N·m at {}° of glenohumeral abduction and {}° of external rotation \
             (model pose: shoulder abduction {:.1}°, rotation {:.1}°; the strain-free reference, \
             10° of external rotation there, is shoulder abduction {:.1}°, rotation {:.1}°). At \
             the reference pose the humerus stands at {:.1}° of abduction and {:.1}° of internal \
             rotation against the scapula.",
            fit.torque_nm,
            fit.abduction_deg,
            fit.external_deg,
            fit_q[moving_arm.coordinate("shoulder_abduction").unwrap_or(0)].to_degrees(),
            fit_q[rotation].to_degrees(),
            free_q[moving_arm.coordinate("shoulder_abduction").unwrap_or(0)].to_degrees(),
            free_q[rotation].to_degrees(),
            reference_gh.0.to_degrees(),
            reference_gh.1.to_degrees()
        ));
        let lines = biomech_arm::girdle::capsule_lines(&definition_girdle, &moving_arm.bodies)?;
        let torque_at = |external: f64| -> Result<f64, BuildError> {
            let q = scapular.pose(
                &moving_arm,
                fit.abduction_deg.to_radians(),
                -external.to_radians(),
            )?;
            let mut total = 0.0;
            for line in &lines {
                let state = line
                    .path
                    .state(moving_arm.model.skeleton(), &q)
                    .map_err(|error| BuildError::Spec(format!("{}: {error}", line.name)))?;
                total += line.tension(state.length).0 * state.moment_arms[rotation];
            }
            Ok(total)
        };
        let mut curve = Vec::new();
        for k in 0..=18 {
            let external = 5.0 * f64::from(k);
            curve.push(format!("{external:.0}° {:.2}", torque_at(external)?));
        }
        notes.push(format!(
            "Capsule torque against external rotation at {}° of glenohumeral abduction (N·m, \
             external rotation against the scapula): {}; measured {} N·m at {}° ({}).",
            fit.abduction_deg,
            curve.join(", "),
            fit.torque_nm,
            fit.external_deg,
            fit.source
        ));
    }

    // Capsule round C1: the capsule as one membrane between its measured
    // ends (staged; crate::capsule_membrane).
    if let Some(membrane) = &girdle.capsule_membrane {
        let Some((frame, humerus)) = &head_frame else {
            return Err(BuildError::Spec(
                "[girdle.capsule_membrane] needs the capsule stage of [shoulder_sites] (the \
                 humeral ends by the head frame)"
                    .into(),
            ));
        };
        // Each line's clocks; and (in a construction posture) its strain.
        let lines = biomech_arm::girdle::capsule_lines(&definition_girdle, &moving_arm.bodies)?;
        let (mut offsets, mut beyond) = (Vec::new(), Vec::new());
        for spec_line in &girdle.capsule {
            if let Some(b) = spec_line.beyond_margin_mm {
                beyond.push((spec_line.humerus_clock, b));
            }
            if let Some(clock) = spec_line.glenoid_clock {
                let offset = (clock - spec_line.humerus_clock + 6.0).rem_euclid(12.0) - 6.0;
                offsets.push((spec_line.humerus_clock, offset));
            }
        }
        // The membrane's inputs in construction posture `posture`: the pose,
        // and the lines' strains there (their zero-load lengths come from
        // their measured taut postures and do not depend on it), with a note.
        let inputs_at =
            |posture: &crate::capsule_membrane::PostureSpec,
             fibre: bool|
             -> Result<(crate::capsule_membrane::Inputs<'_>, String), BuildError> {
                let construction = scapular.pose(
                    &moving_arm,
                    posture.abduction.to_radians(),
                    posture.rotation.to_radians(),
                )?;
                let mut strains = Vec::new();
                let mut anchor_notes = Vec::new();
                for (spec_line, line) in girdle.capsule.iter().zip(&lines) {
                    if spec_line.glenoid_clock.is_none() {
                        continue;
                    }
                    let length = line
                        .path
                        .state(moving_arm.model.skeleton(), &construction)
                        .map_err(|error| BuildError::Spec(format!("{}: {error}", line.name)))?
                        .length;
                    let strain = length / line.zero_load_length - 1.0;
                    strains.push((spec_line.humerus_clock, strain));
                    anchor_notes.push(format!(
                        "{} {:.2} h {:+.1} %",
                        line.name,
                        spec_line.humerus_clock,
                        strain * 100.0
                    ));
                }
                Ok((
                    crate::capsule_membrane::Inputs {
                        arm: &moving_arm,
                        head: g.glenohumeral,
                        radius: head_radius,
                        construction,
                        strain_anchors: strains,
                        posture: posture.clone(),
                        fibre,
                    },
                    format!(
                    "Capsule membrane ({}): the lines' strains in the construction posture, {}° \
                     of abduction and {}° of rotation (from their measured taut postures; \
                     interpolated round the clock face for the meridians): {}.",
                    if fibre { "fibre-reinforced" } else { "isotropic" },
                    posture.abduction,
                    posture.rotation,
                    anchor_notes.join(", ")
                ),
                ))
            };
        let meridians =
            |around: usize| -> Result<Vec<crate::capsule_membrane::MeridianEnds>, BuildError> {
                (0..around)
                    .map(|k| {
                        let clock = 12.0 * k as f64 / around as f64;
                        let glenoid_clock =
                            clock + crate::capsule_membrane::periodic(&offsets, clock);
                        let past = crate::capsule_membrane::periodic(&beyond, clock);
                        let end = capsule_end(
                            frame,
                            humerus,
                            clock,
                            past * 1e-3,
                            &g.glenohumeral,
                            head_radius + 0.001,
                        )?;
                        Ok(crate::capsule_membrane::MeridianEnds {
                            clock,
                            glenoid: glenoid.rim(glenoid_clock),
                            humerus: end.at,
                        })
                    })
                    .collect()
            };
        // The membrane's torque against external rotation where the lines'
        // factor was fitted, on each mesh, beside the lines'.
        let torque_rows = |meshes: &[(String, &CapsuleMembraneDefinition)]|
         -> Result<Option<String>, BuildError> {
            let Some(fit) = &girdle.capsule_fit else {
                return Ok(None);
            };
            let rotation = moving_arm
                .coordinate("shoulder_rotation")
                .ok_or_else(|| BuildError::Spec("no shoulder rotation".into()))?;
            let skeleton = moving_arm.model.skeleton();
            let mut rows = Vec::new();
            for (label, definition_membrane) in meshes {
                let sheet = biomech_arm::capsule_membrane::CapsuleMembrane::new(
                    definition_membrane,
                    &moving_arm.bodies,
                    skeleton.link_count(),
                )?;
                let mut values = Vec::new();
                let mut warm: Option<Vec<Vector3<f64>>> = None;
                for external in [10.0, 30.0, fit.external_deg, 75.0] {
                    let q = scapular.pose(
                        &moving_arm,
                        fit.abduction_deg.to_radians(),
                        -f64::to_radians(external),
                    )?;
                    // Reported, not required: a balance that fails is
                    // written as failed.
                    match sheet.joint_forces(skeleton, &q, warm.as_deref()) {
                        Ok((forces, balance)) => {
                            values.push(format!(
                                "{external:.1}° {:.2} ({} iterations)",
                                forces[rotation], balance.iterations
                            ));
                            warm = Some(balance.positions);
                        }
                        Err(error) => {
                            values.push(format!("{external:.1}° not balanced ({error})"));
                            warm = None;
                        }
                    }
                }
                // Capsule round C2: and at the reference pose (the silence
                // check's), from a fresh start.
                match sheet.joint_forces(skeleton, &moving_arm.reference_pose(), None) {
                    Ok((forces, _)) => values.push(format!("at rest {:.2}", forces[rotation])),
                    Err(error) => values.push(format!("at rest not balanced ({error})")),
                }
                rows.push(format!(
                    "{label} ({} triangles) {}",
                    definition_membrane.triangles.len(),
                    values.join(", ")
                ));
            }
            Ok(Some(format!(
                "at {}° of glenohumeral abduction (N·m, positive turns the model's rotation up, \
                 as the lines' curve above; no factor): {}",
                fit.abduction_deg,
                rows.join("; ")
            )))
        };
        let (inputs, anchors) = inputs_at(&membrane.construction_gh, false)?;
        let built = crate::capsule_membrane::build(
            membrane,
            &meridians(membrane.around)?,
            membrane.along,
            &inputs,
        )?;
        notes.extend(built.notes.iter().cloned());
        notes.push(anchors);
        let finer = match membrane.check_mesh {
            Some([around, along]) => Some(crate::capsule_membrane::build(
                membrane,
                &meridians(around)?,
                along,
                &inputs,
            )?),
            None => None,
        };
        let mut meshes = vec![("mesh".to_string(), &built.definition)];
        if let Some(finer) = &finer {
            meshes.push(("finer mesh".to_string(), &finer.definition));
        }
        if let Some(rows) = torque_rows(&meshes)? {
            notes.push(format!(
                "Capsule membrane (isotropic) torque against external rotation {rows}."
            ));
        }
        // Capsule round C2: the fibre-reinforced membrane on the same ends,
        // regions and joint volume, in its own construction posture. Staged,
        // it is kept beside the isotropic one; on (a variant), it takes the
        // isotropic one's place.
        let mut fibre_built = None;
        if let Some(fibre) = &membrane.fibre {
            let (inputs, anchors) = inputs_at(&fibre.construction_gh, true)?;
            let built = crate::capsule_membrane::build(
                membrane,
                &meridians(membrane.around)?,
                membrane.along,
                &inputs,
            )?;
            notes.extend(built.notes.iter().cloned());
            notes.push(anchors);
            let mut checks = Vec::new();
            for [around, along] in &fibre.check_meshes {
                checks.push((
                    format!("{around} × {along}"),
                    crate::capsule_membrane::build(
                        membrane,
                        &meridians(*around)?,
                        *along,
                        &inputs,
                    )?
                    .definition,
                ));
            }
            let mut meshes = vec![(
                format!("{} × {}", membrane.around, membrane.along),
                &built.definition,
            )];
            meshes.extend(checks.iter().map(|(label, d)| (label.clone(), d)));
            if let Some(rows) = torque_rows(&meshes)? {
                notes.push(format!(
                    "Capsule membrane (fibre-reinforced) torque against external rotation {rows}."
                ));
            }
            fibre_built = Some((fibre.on, built.definition));
        }
        definition_girdle.capsule_membrane = Some(built.definition);
        match fibre_built {
            Some((true, on)) => definition_girdle.capsule_membrane = Some(on),
            Some((false, staged)) => definition_girdle.capsule_fibre_membrane = Some(staged),
            None => {}
        }
    }

    // Shoulder round 3: the scapulothoracic gliding surface.
    let gliding = crate::scapulothoracic::fit(g.ribs.mesh.vertices(), &g.thorax, &g.ij)
        .ok_or_else(|| BuildError::Atlas("no ellipsoid fits the ribs".into()))?;
    definition_girdle.scapulothoracic = Some(GlidingSurfaceDefinition {
        centre: gliding.centre.map(round).into(),
        axes: [0, 1, 2].map(|k| {
            let c = gliding.axes.column(k);
            [round(c[0]), round(c[1]), round(c[2])]
        }),
        radii: gliding.radii.map(round).into(),
        scapula_points: [g.ai.map(round).into(), g.ts.map(round).into()],
    });
    definition_girdle.provenance.push(Provenance {
        of: "scapulothoracic".into(),
        kind: "derived".into(),
        source: "seth2016".into(),
        note: format!(
            "The scapulothoracic gliding surface (shoulder round 3; crates/arm_builder/src/\
             scapulothoracic.rs): an ellipsoid with its axes along the thorax's, as seth2016 fits \
             one to each subject's ribs, fitted by least squares to the outer surface of the atlas \
             right ribs {} (the vertex furthest from the cage's long axis in each 10 mm by 5 \
             degree bin, {} points), its centre held to the midline as only the right ribs are \
             drawn, then enlarged {:.3} times about its centre so that 95 per cent of those points \
             lie within it (chosen: a path wrapped on it then stays outside the ribs). Semi-axes \
             {} forward, {} up and {} right; RMS radial residual of the least-squares fit {}, \
             largest {}.",
            girdle.ribs.join(", "),
            gliding.points,
            gliding.enlarged,
            mm(gliding.radii.x),
            mm(gliding.radii.y),
            mm(gliding.radii.z),
            mm(gliding.rms),
            mm(gliding.largest)
        ),
    });
    notes.push(format!(
        "Scapulothoracic gliding surface: ellipsoid centre {}, semi-axes {} forward, {} up, {} \
         right, fitted to {} outer rib points (RMS {}, largest {}) and enlarged {:.3} times. AI lies {} and TS {} outside \
         it in the atlas pose.",
        point_mm(&gliding.centre),
        mm(gliding.radii.x),
        mm(gliding.radii.y),
        mm(gliding.radii.z),
        gliding.points,
        mm(gliding.rms),
        mm(gliding.largest),
        gliding.enlarged,
        mm(gliding.radial_distance(&g.ai)),
        mm(gliding.radial_distance(&g.ts))
    ));

    // The girdle's own muscles.
    if !girdle.muscles.is_empty() {
        let mut moving = definition.clone();
        moving.girdle = Some(definition_girdle.clone());
        let frame = crate::girdle_muscles::GirdleFrame {
            thorax: &g.thorax,
            ij: g.ij,
            scapula: &g.scapula.mesh,
            clavicle: &g.clavicle.mesh,
            ribs: &girdle.ribs,
            gliding: &gliding,
        };
        let (muscles, muscle_notes) =
            crate::girdle_muscles::build(atlas, spec, &girdle.muscles, &frame, &moving)?;
        definition_girdle.muscles = muscles;
        notes.push(format!("Girdle muscles: {}.", muscle_notes.join("; ")));
    }

    // The rhythm's girdle at a few elevations in the plane of the body.
    // Abduction is the only free coordinate here; flexion stays at rest.
    let rhythm_model = Rhythm::new(&definition_girdle, glenohumeral, None, Some(0));
    let at_rest = DVector::from_element(1, definition_girdle.rest_abduction);
    let head_at_rest = rhythm_model.glenohumeral_centre(rhythm_model.measure_at(&at_rest));
    let mut path = Vec::new();
    for degrees_up in [30.0_f64, 60.0, 90.0, 120.0, 150.0] {
        let q = DVector::from_element(1, degrees_up.to_radians());
        let shift = rhythm_model.glenohumeral_centre(rhythm_model.measure_at(&q)) - head_at_rest;
        path.push(format!("{degrees_up:.0}° {}", mm(shift.norm())));
    }
    notes.push(format!(
        "Rhythm (r14m's composite, °/°): scapular upward rotation {}, protraction {}, posterior \
         tilt {}; clavicle retraction {}, elevation {}, posterior axial rotation {}. Flexion and \
         abduction enter through e = acos(cos f · cos a); quadratic below {}; extension counted \
         as f·exp(f/{}). Humeral head centre's travel from rest with abduction: {}.",
        rhythm.scapula_upward_rotation,
        rhythm.scapula_protraction,
        rhythm.scapula_posterior_tilt,
        rhythm.clavicle_retraction,
        rhythm.clavicle_elevation,
        rhythm.clavicle_posterior_rotation,
        degrees(girdle.linear_from_deg.to_radians()),
        degrees(girdle.extension_scale_deg.to_radians()),
        path.join(", ")
    ));
    Ok((definition_girdle, notes))
}

/// Poses that cover the ranges of the shoulder's coordinates in nine steps
/// each, the others at their atlas values (the builder's grid,
/// `muscles.rs`).
fn shoulder_grid(arm: &Arm, shoulder: &[usize]) -> Vec<DVector<f64>> {
    let mut poses = vec![arm.reference_pose()];
    for &coordinate in shoulder {
        let [low, high] = arm.coordinates[coordinate].range;
        poses = poses
            .iter()
            .flat_map(|pose| {
                (0..=8).map(move |step| {
                    let mut next = pose.clone();
                    next[coordinate] = low + (high - low) * f64::from(step) / 8.0;
                    next
                })
            })
            .collect();
    }
    poses
}

/// A calibration pose: the listed coordinates in degrees, the others zero.
fn stated_pose(arm: &Arm, degrees: &BTreeMap<String, f64>) -> Result<DVector<f64>, BuildError> {
    let mut q = DVector::zeros(arm.coordinates.len());
    for (name, value) in degrees {
        let index = arm
            .coordinate(name)
            .ok_or_else(|| BuildError::Spec(format!("unknown coordinate `{name}`")))?;
        q[index] = value.to_radians();
    }
    Ok(q)
}

/// The coracoacromial arch as a cylinder fixed to the scapula (atlas pose).
struct Arch {
    point: Vector3<f64>,
    axis: Vector3<f64>,
    radius: f64,
    length: f64,
    /// Least distance from the head sphere to the cylinder.
    clearance: f64,
}

impl Arch {
    fn measure(g: &AtlasGirdle, head_radius: f64, radius: f64) -> Result<Self, BuildError> {
        let mesh = &g.scapula.mesh;
        let head = g.glenohumeral;
        // R18c's acromion underside: triangles facing down that lie wholly
        // above the head's top less 8 mm.
        let mut underside = Vec::new();
        for index in 0..mesh.triangles().len() {
            let [a, b, c] = mesh.triangle(index);
            let normal = (b - a).cross(&(c - a)).normalize();
            if normal.y < -0.5 && a.y.min(b.y).min(c.y) > head.y + head_radius - 0.008 {
                underside.extend([a, b, c]);
            }
        }
        let back = extreme(&underside, |v| -v.x)?;
        let coracoid = extreme(mesh.vertices(), |v| {
            if v.y > head.y - 0.015 {
                v.x
            } else {
                f64::NEG_INFINITY
            }
        })?;
        let lowest = extreme(&underside, |v| -(v - head).norm())?;
        let axis = (coracoid - back).normalize();
        let out = lowest - head;
        let away = (out - axis * axis.dot(&out)).normalize();
        let through = lowest + away * radius;
        let point = through + axis * axis.dot(&(back - through));
        let length = axis.dot(&(coracoid - point));
        let to_axis = head - point;
        let clearance = (to_axis - axis * axis.dot(&to_axis)).norm() - radius - head_radius;
        Ok(Self {
            point,
            axis,
            radius,
            length,
            clearance,
        })
    }

    fn describe(&self, g: &AtlasGirdle) -> String {
        format!(
            "Coracoacromial arch: a cylinder of radius {} on the scapula from the back of the \
             acromion's underside to the tip of the coracoid ({} long, axis {:.3}, {:.3}, \
             {:.3}), its lower surface through the underside's point nearest the head; \
             {} from the head sphere in the atlas pose (head centre {}).",
            mm(self.radius),
            mm(self.length),
            self.axis.x,
            self.axis.y,
            self.axis.z,
            mm(self.clearance),
            point_mm(&g.glenohumeral)
        )
    }
}

/// A capsule line's humeral end by the head frame (own-mesh stage 7).
struct CapsuleEnd {
    at: Vector3<f64>,
    from_axis_deg: f64,
    /// How far the bone point lay inside the sphere it was moved out to, m.
    moved: f64,
    /// How far outside that sphere the bone point lies, m.
    outside: f64,
}

/// The outermost bone on the head frame's ray at `clock` and `beyond` (m)
/// beyond the articular margin, moved out along the ray, where it lies
/// inside it, to the sphere of radius `outer` about the joint's centre
/// `joint` that the capsule line wraps (a path's end must lie outside its
/// surface; constructed, as the committed rule's 1 mm).
fn capsule_end(
    frame: &crate::sites::HeadFrame,
    humerus: &crate::surface::Bone,
    clock: f64,
    beyond: f64,
    joint: &Vector3<f64>,
    outer: f64,
) -> Result<CapsuleEnd, BuildError> {
    let bone = frame.on_bone(humerus, clock, beyond)?;
    let direction = frame.direction(clock, beyond);
    let from_joint = (bone - joint).norm();
    let (at, moved) = if from_joint < outer {
        // |c + d t - j| = outer, the larger root.
        let offset = frame.centre - joint;
        let b = direction.dot(&offset);
        let disc = b * b - (offset.norm_squared() - outer * outer);
        let t = -b + disc.max(0.0).sqrt();
        (frame.centre + direction * t, outer - from_joint)
    } else {
        (bone, 0.0)
    };
    Ok(CapsuleEnd {
        at,
        from_axis_deg: frame.read(&at).0,
        moved,
        outside: (from_joint - outer).max(0.0),
    })
}

/// The glenoid (R18c's patch rule, without the connectivity step).
struct Glenoid {
    centre: Vector3<f64>,
    /// Towards the head.
    normal: Vector3<f64>,
    superior: Vector3<f64>,
    anterior: Vector3<f64>,
    height: f64,
    width: f64,
    head: Vector3<f64>,
}

impl Glenoid {
    fn measure(g: &AtlasGirdle, head_radius: f64) -> Result<Self, BuildError> {
        let mesh = &g.scapula.mesh;
        let normals = mesh.vertex_normals();
        let head = g.glenohumeral;
        let cone = 40.0_f64.to_radians().cos();
        let patch: Vec<Vector3<f64>> = mesh
            .vertices()
            .iter()
            .zip(&normals)
            .filter(|(v, n)| {
                let towards = (head - *v).normalize();
                (*v - head).norm() - head_radius < 0.005 && n.dot(&towards).abs() > cone
            })
            .map(|(v, _)| *v)
            .collect();
        let centre = centroid(&patch)?;
        let normal = (head - centre).normalize();
        // Principal in-plane axis: the long (superior–inferior) axis.
        let e1 = normal.cross(&Vector3::y()).normalize();
        let e2 = normal.cross(&e1);
        let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
        for p in &patch {
            let (a, b) = ((p - centre).dot(&e1), (p - centre).dot(&e2));
            sxx += a * a;
            syy += b * b;
            sxy += a * b;
        }
        let theta = 0.5 * (2.0 * sxy).atan2(sxx - syy);
        let mut superior = e1 * theta.cos() + e2 * theta.sin();
        if superior.y < 0.0 {
            superior = -superior;
        }
        let mut anterior = normal.cross(&superior);
        if anterior.x < 0.0 {
            anterior = -anterior;
        }
        let along: Vec<f64> = patch.iter().map(|p| (p - centre).dot(&superior)).collect();
        let across: Vec<f64> = patch.iter().map(|p| (p - centre).dot(&anterior)).collect();
        let extent = |v: &[f64]| {
            v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                - v.iter().copied().fold(f64::INFINITY, f64::min)
        };
        Ok(Self {
            centre,
            normal,
            superior,
            anterior,
            height: extent(&along),
            width: extent(&across),
            head,
        })
    }

    /// The glenoid's frame as the definition records it (unrounded: the
    /// postures read from it are the builder's own).
    fn frame(&self) -> GlenoidFrameDefinition {
        GlenoidFrameDefinition {
            centre: self.centre.into(),
            superior: self.superior.into(),
            normal: self.normal.into(),
            head: self.head.into(),
        }
    }

    /// The direction of a clock position in the glenoid's plane.
    fn clock(&self, hours: f64) -> Vector3<f64> {
        let angle = (hours * 30.0).to_radians();
        self.superior * angle.cos() + self.anterior * angle.sin()
    }

    /// A point of the rim at a clock position.
    fn rim(&self, hours: f64) -> Vector3<f64> {
        let angle = (hours * 30.0).to_radians();
        self.centre
            + self.superior * (self.height / 2.0 * angle.cos())
            + self.anterior * (self.width / 2.0 * angle.sin())
    }

    /// A point 1 mm outside the head sphere, `margin` degrees from the
    /// head's articular centre (facing the glenoid) towards a clock position.
    fn on_head(&self, hours: f64, margin: f64, radius: f64) -> Vector3<f64> {
        let facing = -self.normal;
        let side = self.clock(hours);
        let side = (side - facing * facing.dot(&side)).normalize();
        let margin = margin.to_radians();
        self.head + (facing * margin.cos() + side * margin.sin()) * (radius + 0.001)
    }

    /// The base of the coracoid: the scapula's vertex nearest the head among
    /// those in front of the glenoid and above its centre.
    fn coracoid_base(&self, g: &AtlasGirdle) -> Result<Vector3<f64>, BuildError> {
        extreme(g.scapula.mesh.vertices(), |v| {
            if (v - self.centre).dot(&self.anterior) > 0.01 && v.y > self.centre.y + 0.005 {
                -(v - self.head).norm()
            } else {
                f64::NEG_INFINITY
            }
        })
    }
}

/// The humerus's posture against the scapula, as cadaver studies of the
/// capsule state it (nourissat2024, moore2010): since capsule round C1 the
/// reading is `biomech_arm::scapular_posture`, so that tests read the same
/// postures; this holds it for the glenoid the builder measured.
struct Scapular(biomech_arm::scapular_posture::ScapularPosture);

impl Scapular {
    fn new(glenoid: &Glenoid, definition: &ArmDefinition) -> Result<Self, BuildError> {
        Ok(Self(biomech_arm::scapular_posture::ScapularPosture::new(
            &glenoid.frame(),
            definition,
        )?))
    }

    /// Abduction and rotation (radians, internal positive) in pose `q`.
    fn angles(&self, arm: &Arm, q: &DVector<f64>) -> Result<(f64, f64), BuildError> {
        self.0
            .angles(arm, q)
            .map_err(|error| BuildError::Spec(error.to_string()))
    }

    /// The model's pose (flexion 0) at abduction and rotation against the
    /// scapula.
    fn pose(&self, arm: &Arm, abduction: f64, rotation: f64) -> Result<DVector<f64>, BuildError> {
        self.0
            .pose(arm, abduction, rotation)
            .map_err(|error| BuildError::Spec(error.to_string()))
    }
}
