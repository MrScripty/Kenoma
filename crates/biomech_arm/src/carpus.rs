//! The wrist as two joints: the staged two-row carpus (carpus round 1,
//! from report R19a).
//!
//! The wrist of the rigid model is one universal joint between the radius
//! and the hand. In the living wrist the motion is shared by two joints: the
//! **radiocarpal joint**, between the radius and the proximal carpal row
//! (scaphoid, lunate, triquetrum; the pisiform rides on the triquetrum), and
//! the **midcarpal joint**, between that row and the distal row, which moves
//! as one with the metacarpals (the hand). No tendon inserts on the proximal
//! row (flexor carpi ulnaris acts through the pisiform), so the row moves
//! only because its neighbours push it: an *intercalated segment*. Its angles
//! are written as fixed linear functions of the hand's two angles, measured
//! by 4-D CT in living wrists (R19a section 3.1, pooled over two
//! participants of `andreassen2026data`):
//!
//! ```text
//! row FE  = a·FE + b·RUD        (a = 0.61, b = −0.70)
//! row RUD = c·FE + d·RUD        (c = 0, d = 0.32)
//! ```
//!
//! FE is flexion, RUD ulnar deviation (the model's `wrist_flexion` and
//! `wrist_deviation`). The coupling adds no degree of freedom: the hand's
//! two coordinates stay the only free ones.
//!
//! **How the joints are built.** The proximal row turns by the coupling's
//! angles about the hand's own flexion and deviation axes through the
//! radiocarpal centre (2 mm distal to the capitate's proximal pole, where the
//! scaphoid's and lunate's measured axes pass; R19a 3.5 and 4.1). Two ways of
//! joining the hand are built, chosen by [`CarpusDefinition::series`]:
//!
//! - **In series (the default since carpus round 2).** The hand hangs from
//!   the row: at the midcarpal centre two driven turns undo the row's turn
//!   and the hand's two free turns follow, so the hand's orientation against
//!   the radius is still exactly what its coordinates say, and its centre
//!   travels with the row by `(Φ − I)(c_mc − c_rc)`, up to 2.5 mm. The
//!   wrist's wrapping cylinders centred on the hand's joint are carried by
//!   the row ([`carry_wraps`]); the builder derives their radii for the two
//!   joints, so that no path point comes inside one in any pose of both.
//! - **Beside the hand** ([`ArmDefinition::with_wrist_beside_row`], carpus
//!   round 1's default). The hand keeps turning on the radius about its own
//!   centre, the capitate head, where the hand's measured axes against the
//!   radius cross (4.0–4.7 mm distal to the pole, median scatter 1.5–2.1 mm,
//!   R19a 3.5); the row's driven turns hang from the radius. Every tendon
//!   path that does not run through the pisiform is then the rigid wrist's,
//!   bit for bit; what it leaves out is the load path through the row.
//!
//! **The pisiform** ([`PisiformDefinition`], carpus round 2) is its own
//! body, the sesamoid in the tendon of flexor carpi ulnaris, by two driven
//! turns of its own from the radius; by default those are the row's (it
//! rides on the triquetrum). The tendon runs through it and on along the
//! pisohamate and pisometacarpal ligaments to the hand.
//!
//! The row is massless: its bones (about 4 cm³, under 2 % of the hand's mass)
//! stay in the hand segment's mass, which is de Leva's whole hand.
//!
//! The rigid wrist is the same definition without its `carpus` section
//! ([`ArmDefinition::with_rigid_wrist`]); assembled that way every result is
//! the one of the model before this round, bit for bit.

use std::sync::Arc;

use biomech::drive::{Drive, Driven};
use biomech::multibody::{Joint, LinkSpec};
use biomech::spatial::rotation_about;
use nalgebra::{DVector, Matrix3, Vector3};
use serde::{Deserialize, Serialize};

use crate::definition::{ArmDefinition, BodyDefinition, Provenance};
use crate::ArmError;

/// Name of the proximal-row body in the assembled arm.
pub const PROXIMAL_ROW: &str = "proximal_row";
/// Name of the pisiform's body in the assembled arm (carpus round 2).
pub const PISIFORM: &str = "pisiform";

/// The pisiform as its own body (carpus round 2, item 5): a sesamoid in the
/// tendon of flexor carpi ulnaris, held against the triquetrum's facet and
/// tied to the hand by the pisohamate and pisometacarpal ligaments. It
/// turns from the radius by two driven turns, as the proximal row does,
/// with its own coefficients and centre: by default the row's (it rides on
/// the triquetrum, R19a section 5.5), or, with the builder's
/// `pisiform_slides`, fitted to a rule that slides it on the facet to keep
/// its ligaments' length (`arm_builder::pisiform`).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PisiformDefinition {
    /// Its atlas surface, drawn with it instead of the proximal row.
    pub mesh: String,
    /// The centre of its two turns (world, reference pose).
    pub centre: [f64; 3],
    /// Its angles from the hand's two angles, as the row's.
    pub coupling: RowCoupling,
    /// Where flexor carpi ulnaris's tendon leaves it along the ligaments
    /// (its distal pole), and where the ligaments end on the hand: the
    /// middle of the hook of the hamate and the base of the fifth
    /// metacarpal (world, reference pose).
    pub distal_pole: [f64; 3],
    pub ligament_end: [f64; 3],
    /// How far its turns leave the pisiform's vertices from where the
    /// sliding rule of `arm_builder::pisiform` would put them, root mean
    /// square and greatest, metres (with the default turns, the row's: how
    /// far the rule would move it).
    pub fit_rms: f64,
    pub fit_greatest: f64,
    /// Carpus round 7: the ligaments' slack length (metres; their span at
    /// the neutral wrist). Flexor carpi ulnaris's last span goes slack
    /// below it (`MuscleDefinition::slack_end`); `None`, it is tendon at
    /// every length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ligament_slack: Option<f64>,
    pub note: String,
}

/// How the proximal row's two angles follow the hand's (radians per radian).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RowCoupling {
    /// Row flexion per unit of wrist flexion.
    pub fe_per_fe: f64,
    /// Row flexion per unit of ulnar deviation (negative: the row extends in
    /// ulnar deviation).
    pub fe_per_rud: f64,
    /// Row ulnar deviation per unit of wrist flexion.
    pub rud_per_fe: f64,
    /// Row ulnar deviation per unit of ulnar deviation.
    pub rud_per_rud: f64,
}

impl RowCoupling {
    /// The row's (flexion, deviation) at the wrist's (flexion, deviation).
    pub fn row(&self, flexion: f64, deviation: f64) -> [f64; 2] {
        [
            self.fe_per_fe * flexion + self.fe_per_rud * deviation,
            self.rud_per_fe * flexion + self.rud_per_rud * deviation,
        ]
    }
}

/// One carpal bone as re-seated on the radius (`carpus_seating.json`), in
/// the world frame: a point `x` of the atlas surface drawn in the reference
/// pose sits at `rotation · x + translation`.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SeatedBone {
    pub mesh: String,
    pub rotation: [[f64; 3]; 3],
    pub translation: [f64; 3],
}

/// The two-row wrist (`carpus` in `arm.json`).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CarpusDefinition {
    /// The coordinates the coupling reads, in the hand's joint order.
    pub flexion: String,
    pub deviation: String,
    /// The hand's flexion and deviation axes (world, reference pose) and the
    /// two coordinates' reference angles, so that a held coordinate still
    /// sets the row.
    pub flexion_axis: [f64; 3],
    pub deviation_axis: [f64; 3],
    pub reference_angles: [f64; 2],
    /// Where the proximal row turns on the radius (world, reference pose).
    pub radiocarpal_centre: [f64; 3],
    /// Where the hand turns on the proximal row.
    pub midcarpal_centre: [f64; 3],
    pub coupling: RowCoupling,
    /// How the row is joined (see the module documentation). `true` (the
    /// builder's default since carpus round 2): the hand hangs from the row
    /// and turns about the midcarpal centre, two joints in series. `false`:
    /// the hand turns on the radius about its own centre and the row is
    /// driven beside it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub series: bool,
    /// The measured span of each coefficient, for tests and sensitivity runs.
    pub coupling_range: RowCouplingRange,
    /// Atlas files drawn with the proximal row instead of the hand.
    pub row_meshes: Vec<String>,
    /// Whether the hand sits where the seated wrist puts it (carpus round
    /// 2, item 1): every surface of the wrist and hand was then measured
    /// moved, and is drawn at its placement in [`Self::seated`].
    #[serde(default, skip_serializing_if = "is_false")]
    pub hand_seated: bool,
    /// The pisiform as its own body (carpus round 2); without it the
    /// pisiform is drawn with the proximal row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pisiform: Option<PisiformDefinition>,
    /// The re-seated bones: the carpals (carpus round 1, item 2) and, with
    /// the hand seated, every bone of the hand.
    #[serde(default)]
    pub seated: Vec<SeatedBone>,
    #[serde(default)]
    pub provenance: Vec<Provenance>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl CarpusDefinition {
    /// Where the surface `mesh` is drawn: `(R, t)` with a point `x` of the
    /// atlas surface in the reference pose at `R x + t`; `None` where it is
    /// drawn as the atlas has it.
    pub fn placement(&self, mesh: &str) -> Option<(Matrix3<f64>, Vector3<f64>)> {
        if !self.hand_seated {
            return None;
        }
        self.seated
            .iter()
            .find(|bone| bone.mesh == mesh)
            .map(|bone| {
                (
                    Matrix3::from_fn(|i, j| bone.rotation[i][j]),
                    Vector3::from(bone.translation),
                )
            })
    }
}

/// Measured spans of the coupling coefficients (R19a section 4.1).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RowCouplingRange {
    pub fe_per_fe: [f64; 2],
    pub fe_per_rud: [f64; 2],
    pub rud_per_rud: [f64; 2],
}

impl ArmDefinition {
    /// The same arm with the wrist as one rigid universal joint between the
    /// radius and the hand, the model before carpus round 1.
    pub fn with_rigid_wrist(mut self) -> Self {
        self.carpus = None;
        // The pisiform, and the points held on the proximal row (carpus
        // round 3: extensor carpi ulnaris over the triquetrum), ride with
        // the hand again.
        for point in self.muscles.iter_mut().flat_map(|m| m.points.iter_mut()) {
            if point.body == PISIFORM || point.body == PROXIMAL_ROW {
                point.body = "hand".into();
            }
        }
        self
    }

    /// The same arm with the pisiform riding with the proximal row (as in
    /// carpus round 1) instead of its own driven turns: its points move
    /// with the row.
    pub fn with_pisiform_on_row(mut self) -> Self {
        if let Some(carpus) = &mut self.carpus {
            if let Some(pisiform) = &mut carpus.pisiform {
                pisiform.coupling = carpus.coupling;
                pisiform.centre = carpus.radiocarpal_centre;
            }
        }
        self
    }

    /// The same arm with the hand turning on the radius beside the
    /// proximal row (carpus round 1's default) instead of hanging from it.
    pub fn with_wrist_beside_row(mut self) -> Self {
        if let Some(carpus) = &mut self.carpus {
            carpus.series = false;
        }
        self
    }

    /// The same arm with the hand hanging from the proximal row (two joints
    /// in series; the default of the committed model since carpus round 2).
    pub fn with_series_wrist(mut self) -> Self {
        if let Some(carpus) = &mut self.carpus {
            carpus.series = true;
        }
        self
    }

    /// The same arm with the proximal row's coupling replaced (for
    /// sensitivity runs over the measured spans).
    pub fn with_row_coupling(mut self, coupling: RowCoupling) -> Self {
        if let Some(carpus) = &mut self.carpus {
            carpus.coupling = coupling;
        }
        self
    }
}

impl crate::Arm {
    /// The body that carries `name`'s bones in this arm: the body itself,
    /// or, for the proximal row in an arm with the rigid wrist (an arm
    /// built from a definition older than the carpus, such as a recording's),
    /// the hand, which drew the row's bones before.
    pub fn carrier(&self, name: &str) -> Option<&crate::Body> {
        self.body(name).or_else(|| {
            if name == PROXIMAL_ROW || name == PISIFORM {
                self.body(PROXIMAL_ROW).or_else(|| self.body("hand"))
            } else {
                None
            }
        })
    }
}

/// A driven coordinate that is a fixed linear function of free ones.
#[derive(Clone, Debug)]
struct LinearDrive {
    /// (free coordinate index, coefficient).
    terms: Vec<(usize, f64)>,
    constant: f64,
}

impl Drive for LinearDrive {
    fn drive(&self, q: &DVector<f64>, _qd: &DVector<f64>) -> Driven {
        let mut gradient = DVector::zeros(q.len());
        let mut value = self.constant;
        for &(index, coefficient) in &self.terms {
            value += coefficient * q[index];
            gradient[index] += coefficient;
        }
        Driven {
            value,
            gradient,
            curvature: 0.0,
        }
    }
}

/// What [`row_links`] adds to the skeleton.
pub(crate) struct RowLinks {
    /// Link and drive of each driven turn, in link order.
    pub drives: Vec<(usize, Arc<dyn Drive>)>,
    /// The link that carries the proximal row's bones.
    pub row_link: usize,
    /// In series, the link the hand's free turns hang from and its world
    /// origin in the reference pose (the midcarpal centre).
    pub hand_parent: Option<(usize, Vector3<f64>)>,
}

fn massless(
    name: String,
    parent: usize,
    axis: Vector3<f64>,
    rotation: Matrix3<f64>,
    origin: Vector3<f64>,
) -> LinkSpec {
    LinkSpec {
        name,
        parent: Some(parent),
        joint: Joint::Revolute { axis },
        rotation_in_parent: rotation,
        origin_in_parent: origin,
        mass: 0.0,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::zeros(),
    }
}

fn unit(owner: &str, v: &[f64; 3]) -> Result<Vector3<f64>, ArmError> {
    let axis = Vector3::new(v[0], v[1], v[2]);
    if (axis.norm() - 1.0).abs() > 1e-6 {
        return Err(ArmError::AxisNotUnit {
            coordinate: owner.into(),
            length: axis.norm(),
        });
    }
    Ok(axis.normalize())
}

/// Whether the two-row wrist applies to `body`: it carries a coordinate
/// the coupling reads.
pub(crate) fn carries_wrist(carpus: &CarpusDefinition, body: &BodyDefinition) -> bool {
    body.joints
        .iter()
        .any(|j| j.coordinate == carpus.flexion || j.coordinate == carpus.deviation)
}

/// The free indices of the wrist's flexion and deviation coordinates when
/// the hand's first free coordinate will have index `first_free`; `None`
/// for a coordinate the hand does not carry (held).
pub(crate) fn wrist_indices(
    carpus: &CarpusDefinition,
    hand: &BodyDefinition,
    first_free: usize,
) -> (Option<usize>, Option<usize>) {
    let index = |name: &str| {
        hand.joints
            .iter()
            .position(|j| j.coordinate == name)
            .map(|k| first_free + k)
    };
    (index(&carpus.flexion), index(&carpus.deviation))
}

/// Each of the two angles a coupling gives, as constant + Σ coefficient·q
/// over the free wrist coordinates; a held coordinate contributes its
/// reference angle.
fn coupled(
    carpus: &CarpusDefinition,
    coupling: &RowCoupling,
    free: (Option<usize>, Option<usize>),
) -> [LinearDrive; 2] {
    let (i_f, i_d) = free;
    let [ref_f, ref_d] = carpus.reference_angles;
    let linear = |per_f: f64, per_d: f64| {
        let mut terms = Vec::new();
        let mut constant = 0.0;
        match i_f {
            Some(i) => terms.push((i, per_f)),
            None => constant += per_f * ref_f,
        }
        match i_d {
            Some(i) => terms.push((i, per_d)),
            None => constant += per_d * ref_d,
        }
        LinearDrive { terms, constant }
    };
    [
        linear(coupling.fe_per_fe, coupling.fe_per_rud),
        linear(coupling.rud_per_fe, coupling.rud_per_rud),
    ]
}

/// Appends two driven turns on `parent` about the hand's flexion and then
/// deviation axes through `centre`, by `coupling`'s angles; returns the
/// second link. Each link is parallel to the world in the reference pose
/// (as in `body_links`): its fixed rotation turns back the reference value.
#[allow(clippy::too_many_arguments)]
fn driven_pair(
    carpus: &CarpusDefinition,
    name: &str,
    coupling: &RowCoupling,
    centre: Vector3<f64>,
    parent: (usize, Vector3<f64>),
    free: (Option<usize>, Option<usize>),
    links: &mut Vec<LinkSpec>,
    drives: &mut Vec<(usize, Arc<dyn Drive>)>,
) -> Result<usize, ArmError> {
    let flexion_axis = unit(&carpus.flexion, &carpus.flexion_axis)?;
    let deviation_axis = unit(&carpus.deviation, &carpus.deviation_axis)?;
    let [ref_f, ref_d] = carpus.reference_angles;
    let [drive_f, drive_d] = coupled(carpus, coupling, free);
    let [phi_f, phi_d] = coupling.row(ref_f, ref_d);
    let (parent_link, parent_origin) = parent;
    drives.push((links.len(), Arc::new(drive_f)));
    links.push(massless(
        format!("{name}:{}", carpus.flexion),
        parent_link,
        flexion_axis,
        rotation_about(&flexion_axis, -phi_f),
        centre - parent_origin,
    ));
    drives.push((links.len(), Arc::new(drive_d)));
    links.push(massless(
        name.into(),
        links.len() - 1,
        deviation_axis,
        rotation_about(&deviation_axis, -phi_d),
        Vector3::zeros(),
    ));
    Ok(links.len() - 1)
}

/// Appends the proximal row's two driven turns on `parent` (the radius)
/// and, in series ([`CarpusDefinition::series`]), the two driven turns that
/// undo them at the midcarpal centre, from which the hand then hangs.
/// `free` holds the wrist coordinates' free indices.
pub(crate) fn row_links(
    carpus: &CarpusDefinition,
    parent: (usize, Vector3<f64>),
    free: (Option<usize>, Option<usize>),
    links: &mut Vec<LinkSpec>,
) -> Result<RowLinks, ArmError> {
    let flexion_axis = unit(&carpus.flexion, &carpus.flexion_axis)?;
    let deviation_axis = unit(&carpus.deviation, &carpus.deviation_axis)?;
    let [ref_f, ref_d] = carpus.reference_angles;
    let c = &carpus.coupling;
    let [phi_f, phi_d] = c.row(ref_f, ref_d);
    let radiocarpal = Vector3::from(carpus.radiocarpal_centre);
    let midcarpal = Vector3::from(carpus.midcarpal_centre);
    let mut drives: Vec<(usize, Arc<dyn Drive>)> = Vec::with_capacity(4);
    let row_link = driven_pair(
        carpus,
        PROXIMAL_ROW,
        c,
        radiocarpal,
        parent,
        free,
        links,
        &mut drives,
    )?;
    if !carpus.series {
        return Ok(RowLinks {
            drives,
            row_link,
            hand_parent: None,
        });
    }
    let negated = |drive: &LinearDrive| LinearDrive {
        terms: drive.terms.iter().map(|&(i, k)| (i, -k)).collect(),
        constant: -drive.constant,
    };
    let [row_f, row_d] = coupled(carpus, c, free);
    drives.push((links.len(), Arc::new(negated(&row_d))));
    links.push(massless(
        format!("{PROXIMAL_ROW}:midcarpal:{}", carpus.deviation),
        row_link,
        deviation_axis,
        rotation_about(&deviation_axis, phi_d),
        midcarpal - radiocarpal,
    ));
    let undo_d = links.len() - 1;
    drives.push((links.len(), Arc::new(negated(&row_f))));
    links.push(massless(
        format!("{PROXIMAL_ROW}:midcarpal:{}", carpus.flexion),
        undo_d,
        flexion_axis,
        rotation_about(&flexion_axis, phi_f),
        Vector3::zeros(),
    ));
    let undo_f = links.len() - 1;
    Ok(RowLinks {
        drives,
        row_link,
        hand_parent: Some((undo_f, midcarpal)),
    })
}

/// Driven links and their drives, by link index.
pub(crate) type Drives = Vec<(usize, Arc<dyn Drive>)>;

/// Appends the pisiform's two driven turns on `parent` (the radius), if
/// the carpus has the pisiform as its own body; returns its drives and
/// link.
pub(crate) fn pisiform_links(
    carpus: &CarpusDefinition,
    parent: (usize, Vector3<f64>),
    free: (Option<usize>, Option<usize>),
    links: &mut Vec<LinkSpec>,
) -> Result<Option<(Drives, usize)>, ArmError> {
    let Some(pisiform) = &carpus.pisiform else {
        return Ok(None);
    };
    let mut drives = Vec::with_capacity(2);
    let link = driven_pair(
        carpus,
        PISIFORM,
        &pisiform.coupling,
        Vector3::from(pisiform.centre),
        parent,
        free,
        links,
        &mut drives,
    )?;
    Ok(Some((drives, link)))
}

/// Carries the wrist's wrapping cylinders on the proximal row: every
/// cylinder fixed to `parent_body` (the radius) whose axis passes through
/// the midcarpal centre. The tendons cross both joints over the carpus,
/// where the retinacula hold them (the flexor retinaculum spans the carpal
/// bones); on the row, the cylinder stays coaxial with the hand's turn on
/// the row, as it was with the hand's turn on the radius, and every path is
/// the same as before in the reference pose. Returns how many were moved.
///
/// Hand round H2r: a cylinder with a cam stays on the radius. A cam's angle
/// is the turn of the path's next point about the cylinder on the
/// cylinder's own body; on the proximal row that turn follows wrist
/// deviation (the row flexes with deviation), so the cam's measured
/// flexion-extension levers would leak into deviation.
pub(crate) fn carry_wraps(
    carpus: &CarpusDefinition,
    parent_body: &str,
    muscles: &mut [crate::definition::MuscleDefinition],
) -> usize {
    let centre = Vector3::from(carpus.midcarpal_centre);
    let mut moved = 0;
    for wrap in muscles.iter_mut().flat_map(|m| m.wraps.iter_mut()) {
        if wrap.body != parent_body {
            continue;
        }
        if let crate::definition::Surface::Cylinder {
            point,
            axis,
            cam: None,
            ..
        } = &wrap.surface
        {
            let (point, axis) = (Vector3::from(*point), Vector3::from(*axis));
            let off = (point - centre) - axis * (point - centre).dot(&axis) / axis.norm_squared();
            if off.norm() < 1e-9 {
                wrap.body = PROXIMAL_ROW.into();
                moved += 1;
            }
        }
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_coupling_is_linear_in_both_wrist_angles() {
        let c = RowCoupling {
            fe_per_fe: 0.61,
            fe_per_rud: -0.70,
            rud_per_fe: 0.0,
            rud_per_rud: 0.32,
        };
        let [f, d] = c.row(0.5, 0.2);
        assert!((f - (0.61 * 0.5 - 0.70 * 0.2)).abs() < 1e-15);
        assert!((d - 0.32 * 0.2).abs() < 1e-15);
    }

    #[test]
    fn a_linear_drive_reports_its_constant_gradient() {
        let drive = LinearDrive {
            terms: vec![(1, 0.5), (2, -0.25)],
            constant: 0.1,
        };
        let q = DVector::from_column_slice(&[9.0, 2.0, 4.0]);
        let driven = drive.drive(&q, &DVector::zeros(3));
        assert!((driven.value - (0.1 + 1.0 - 1.0)).abs() < 1e-15);
        assert_eq!(driven.gradient.as_slice(), &[0.0, 0.5, -0.25]);
        assert_eq!(driven.curvature, 0.0);
    }
}
