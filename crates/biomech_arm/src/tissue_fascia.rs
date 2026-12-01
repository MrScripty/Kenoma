//! The deep fascia, the intermuscular septa and the bicipital aponeurosis as
//! membranes on nodes of their own (tissue round 18;
//! [`biomech::tissue::membrane_body`]).
//!
//! Each part is a toggle ([`FasciaParts`], `BodySettings::fascia`); the
//! sleeve and the septa are on by default ([`DEFAULT_PARTS`]). With every
//! part off nothing here runs and the tissue is built as before.
//!
//! # The brachial sleeve ([`FasciaParts::sleeve`])
//!
//! The deep fascia of the arm wraps the arm's muscles; the muscles slide on
//! its deep face (R13c section 7, R14g 1.1). Built as rings square to the
//! humerus's axis (from the humerus's joint centre to the elbow's), one per
//! cube edge from [`ARM_FROM`] to [`ARM_TO`] of that length, each the convex
//! hull, in its plane, of the vertices of the bodies and the humerus within
//! half a cube edge of it (the hull stands in for the fascia, as R14g2 4.2
//! uses it; it overstates the fascia where it dips between bellies),
//! cut into [`RING_NODES`] nodes by rays at equal angles from the hull's
//! centre. A node within half a cube edge of a body's surface is put on that
//! surface and slides on it without friction; a node further away (a span
//! across a groove between bellies) is held by the sheet alone.
//!
//! - **Law** (R14g table 3.2, `tissue-spec.toml`'s `brachial_fascia`):
//!   0.60 mm thick over the front of the arm and 0.80 mm behind
//!   (`pirri2021`), C₁ 0.30 MPa, fibres 80 MPa (`szotek2024`,
//!   `bonaldi2023`, fascia lata as the analogue), two families at ±38° to
//!   the axis, and within 60 mm above the elbow one along it (0.6) and one
//!   round it (0.4) (`macchi2014`, R14g2 1.3).
//! - **Resting tension.** Each triangle is built stretched round the arm so
//!   that, by Laplace's law over the ring's radius, the sleeve holds the
//!   compartment's resting pressure of 8 mmHg (R14g2 2.2, the composite;
//!   no prestrain of limb fascia is measured, R14g2 section 3): `λ₀ − 1 =
//!   p r / k`, with `k` the sheet's hoop stiffness at the built shape.
//!   The bodies under it give way, so the pressure it holds at balance is
//!   a measurement of the model, reported, not a setting.
//! - **Fixed lines.** The top ring is bound to the humerus, standing in for
//!   the fascia's continuation into the deltoid and axillary fascia, which
//!   the model does not have **(judgement)**; the nodes of the lowest ring
//!   within a cube edge of the humerus (over the supracondylar ridges) are
//!   bound to it, as the fascia is fixed at the epicondyles (R10a 2). The
//!   olecranon lies below the sleeve's lowest ring and is not tied.
//!
//! # The septa ([`FasciaParts::septa`], with the sleeve)
//!
//! The medial and lateral intermuscular septa join the sleeve to the
//! humerus's supracondylar ridges (R14g 1.2). Each is a strip from the
//! humerus's most medial (lateral) point in each ring's plane, bound to the
//! humerus, to the sleeve's node furthest that way, over the levels R14g2
//! 4.2 derives from the atlas: medial 0.30–0.90 of the humerus's length,
//! lateral 0.40–0.95 (both cut at the sleeve's lowest ring). Law: 1.0 mm
//! (`tubbs2009`, the lateral septum; the medial unmeasured, the same),
//! C₁ 0.30 MPa, fibres 80 MPa, one family along the axis (0.8) and one
//! across (0.2) (`dones2015`'s proximodistal fibres; R14g table 3.2). No
//! resting tension. The bodies do not touch the septa: the septa hold the
//! sleeve to the bone; the muscles are kept apart by their own contact.
//!
//! # The forearm's fascia ([`FasciaParts::forearm`])
//!
//! As the sleeve, round the forearm's bodies and the ulna and radius, from
//! [`FOREARM_FROM`] below the elbow's centre to [`FOREARM_TO`] of the ulna's
//! length; 0.71 mm (`pirri2021`); the nodes within [`BOUND_REACH`] of the
//! ulna bound to it (the subcutaneous border, R10a 2), those of the top ring
//! within a cube edge of the humerus to the humerus (the epicondyles). The
//! forearm's other muscles are line muscles with no bodies (tissue round
//! 15), so over them the sleeve spans between the bodies and the ulna as a
//! chord of the hull **(judgement: the fascia there rests on muscles the
//! model has no bodies for)**.
//!
//! # The bicipital aponeurosis ([`FasciaParts::lacertus`], with the forearm)
//!
//! A band from the biceps's distal tendon just above the elbow's centre (the
//! short head where it reaches there; on the atlas the long head's body
//! carries the common tendon), bonded to it over 18 mm across (`joshi2014`: 15.7–17.6 mm at its start),
//! to the forearm fascia's nodes on the medial front of the forearm about
//! [`LACERTUS_REACH`] below its start (`stecco2009myo` 4.7 cm high,
//! `caetano2018` 4.5–6.2 cm), so that it runs down and medially, as
//! `joshi2014`'s 21° to the tendon. Law (R14g table 3.2): 0.85 mm
//! (`blasi2019`), C₁ 0.185 MPa, fibres 100 MPa, a main family along the
//! band (0.8) and one along the tendon (0.2); slack length its built length
//! (R14g 3.3: λ₀ 1.00 at the atlas pose).

use std::f64::consts::PI;

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::attached::Attachment;
use biomech::tissue::coupled::{CoupledError, CoupledTissue};
use biomech::tissue::embedded_sheet::{EmbeddedSheet, EmbeddedSheetLaw, Family};
use biomech::tissue::interface::InterfaceLaw;
use biomech::tissue::membrane_body::{self, FreeTriangle};
use nalgebra::{Matrix3, Vector3};

use crate::tissue_definition::TissueBoneDefinition;
use crate::Arm;

/// Which parts of the fascia are built (all off by default).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FasciaParts {
    pub sleeve: bool,
    pub septa: bool,
    pub forearm: bool,
    pub lacertus: bool,
}

impl FasciaParts {
    /// Whether any part is built.
    pub fn any(&self) -> bool {
        self.sleeve || self.septa || self.forearm || self.lacertus
    }

    /// The parts named in `text`, separated by commas or `+`: `sleeve`,
    /// `septa`, `forearm`, `lacertus`, `all`, or `none`. `None` for an
    /// unknown name. The septa need the sleeve and the lacertus the
    /// forearm's fascia; naming one turns the other on.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = Self::default();
        for name in text
            .split([',', '+'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            match name {
                "sleeve" => parts.sleeve = true,
                "septa" => parts.septa = true,
                "forearm" => parts.forearm = true,
                "lacertus" => parts.lacertus = true,
                "all" => {
                    parts = Self {
                        sleeve: true,
                        septa: true,
                        forearm: true,
                        lacertus: true,
                    }
                }
                "none" => parts = Self::default(),
                _ => return None,
            }
        }
        parts.sleeve |= parts.septa;
        parts.forearm |= parts.lacertus;
        Some(parts)
    }
}

/// The parts built by default (`BodySettings::with_spacing`): the brachial
/// sleeve and the septa, whose 2 kg curls met with their checks passing
/// (tissue round 18). The forearm's fascia with the lacertus is not: its
/// curl met its claim but strayed 2.95° and drove the brachialis to full
/// activation (the report, section 3).
pub const DEFAULT_PARTS: FasciaParts = FasciaParts {
    sleeve: true,
    septa: true,
    forearm: false,
    lacertus: false,
};

/// Nodes round each ring.
pub const RING_NODES: usize = 32;
/// Where the brachial sleeve starts and ends, as fractions of the length
/// from the humerus's joint centre to the elbow's.
pub const ARM_FROM: f64 = 0.30;
pub const ARM_TO: f64 = 0.93;
/// Where the forearm's fascia starts below the elbow's centre, in metres,
/// and where it ends, as a fraction of the ulna's length.
pub const FOREARM_FROM: f64 = 0.015;
pub const FOREARM_TO: f64 = 0.55;
/// Distance from a bone within which a fascia node is bound to it, metres.
pub const BOUND_REACH: f64 = 0.003;
/// How far below the forearm fascia's start the lacertus reaches, metres.
pub const LACERTUS_REACH: f64 = 0.035;
/// The compartment's resting pressure the sleeves are built to hold: 8 mmHg
/// (R14g2 2.2), in pascals.
pub const RESTING_PRESSURE: f64 = 8.0 * 133.322;

/// The brachial fascia's law over the front of the arm (R14g table 3.2).
pub const ANTERIOR: EmbeddedSheetLaw = EmbeddedSheetLaw {
    thickness: 0.60e-3,
    matrix_c1: 0.30e6,
    fibre_modulus: 80.0e6,
};
/// Behind (`pirri2021`: 0.80 mm).
pub const POSTERIOR: EmbeddedSheetLaw = EmbeddedSheetLaw {
    thickness: 0.80e-3,
    ..ANTERIOR
};
/// The forearm's (`pirri2021`: 0.70–0.72 mm).
pub const FOREARM: EmbeddedSheetLaw = EmbeddedSheetLaw {
    thickness: 0.71e-3,
    ..ANTERIOR
};
/// The septa (`tubbs2009`, 1.0 mm).
pub const SEPTUM: EmbeddedSheetLaw = EmbeddedSheetLaw {
    thickness: 1.0e-3,
    ..ANTERIOR
};
/// The bicipital aponeurosis (R14g table 3.2).
pub const LACERTUS: EmbeddedSheetLaw = EmbeddedSheetLaw {
    thickness: 0.85e-3,
    matrix_c1: 0.185e6,
    fibre_modulus: 100.0e6,
};
/// The fascia's crossed families, ±38° to the limb's axis (R14g2 1.3).
pub const CROSSED: f64 = 38.0 * PI / 180.0;
/// Within this far above the elbow's centre the arm's families run along
/// the axis and round it (R14g2 1.3, `macchi2014`).
const DISTAL_REACH: f64 = 0.060;
const DISTAL_SHARES: [f64; 2] = [0.6, 0.4];

/// What was built, for the report.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FasciaFacts {
    /// One entry per membrane: its name, body index, nodes, triangles,
    /// reference area (m²), nodes bound to bone, and nodes paired with each
    /// body (body index, count).
    pub membranes: Vec<MembraneFacts>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MembraneFacts {
    pub name: String,
    pub body: usize,
    pub nodes: usize,
    pub triangles: usize,
    pub area: f64,
    pub bound: usize,
    pub paired: Vec<(usize, usize)>,
    /// Smallest and largest built hoop stretch.
    pub prestretch: (f64, f64),
}

/// A body the fascia lies on: its index, name and surface in the world.
pub(crate) struct Carrier<'a> {
    pub index: usize,
    pub name: &'a str,
    pub mesh: TriangleMesh,
}

/// One bone: its link, its reference origin and its surface in the world.
pub(crate) struct Bone {
    pub(crate) link: usize,
    pub(crate) origin: Vector3<f64>,
    pub(crate) mesh: TriangleMesh,
    pub(crate) bvh: Bvh,
}

pub(crate) fn bone(arm: &Arm, bones: &[TissueBoneDefinition], name: &str) -> Option<Bone> {
    let definition = bones.iter().find(|bone| bone.name == name)?;
    let carrier = arm.body(&definition.body)?;
    let mesh = definition.surface.mesh().ok()?;
    let bvh = Bvh::build(&mesh).ok()?;
    Some(Bone {
        link: carrier.link,
        origin: carrier.reference_origin,
        mesh,
        bvh,
    })
}

/// A membrane under construction: nodes, triangles by law, bound nodes,
/// and the body each node lies on.
#[derive(Default)]
struct Membrane {
    nodes: Vec<Vector3<f64>>,
    on: Vec<Option<usize>>,
    bound: Vec<Option<(usize, Vector3<f64>)>>,
    sheets: Vec<(EmbeddedSheetLaw, Vec<FreeTriangle>)>,
    corners: Vec<[usize; 3]>,
    /// Bonded nodes (body, node).
    bonded: Vec<(usize, usize)>,
    prestretch: (f64, f64),
}

impl Membrane {
    fn add(&mut self, at: Vector3<f64>) -> usize {
        self.nodes.push(at);
        self.on.push(None);
        self.bound.push(None);
        self.nodes.len() - 1
    }

    fn sheet(&mut self, law: EmbeddedSheetLaw) -> usize {
        if let Some(found) = self.sheets.iter().position(|(l, _)| *l == law) {
            return found;
        }
        self.sheets.push((law, Vec::new()));
        self.sheets.len() - 1
    }

    fn triangle(&mut self, law: EmbeddedSheetLaw, triangle: FreeTriangle) {
        let index = self.sheet(law);
        self.corners.push(triangle.nodes);
        self.sheets[index].1.push(triangle);
    }
}

/// Two directions square to `axis`.
fn frame(axis: &Vector3<f64>) -> (Vector3<f64>, Vector3<f64>) {
    let seed = if axis.x.abs() < 0.9 {
        Vector3::x()
    } else {
        Vector3::y()
    };
    let u = (seed - axis * axis.dot(&seed)).normalize();
    (u, axis.cross(&u))
}

/// The convex hull of `points`, anticlockwise (Andrew's monotone chain).
pub(crate) fn hull(points: &mut [(f64, f64)]) -> Vec<(f64, f64)> {
    points.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut lower: Vec<(f64, f64)> = Vec::new();
    for &p in points.iter() {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<(f64, f64)> = Vec::new();
    for &p in points.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Where the ray from `centre` at `angle` leaves the convex polygon `hull`.
pub(crate) fn ray_exit(hull: &[(f64, f64)], centre: (f64, f64), angle: f64) -> Option<(f64, f64)> {
    let d = (angle.cos(), angle.sin());
    let mut best: Option<f64> = None;
    for i in 0..hull.len() {
        let a = hull[i];
        let b = hull[(i + 1) % hull.len()];
        let e = (b.0 - a.0, b.1 - a.1);
        let denominator = d.0 * e.1 - d.1 * e.0;
        if denominator.abs() < 1e-18 {
            continue;
        }
        let w = (a.0 - centre.0, a.1 - centre.1);
        let t = (w.0 * e.1 - w.1 * e.0) / denominator;
        let s = (w.0 * d.1 - w.1 * d.0) / denominator;
        if t > 0.0 && (-1e-9..=1.0 + 1e-9).contains(&s) {
            best = Some(best.map_or(t, |b: f64| b.max(t)));
        }
    }
    best.map(|t| (centre.0 + t * d.0, centre.1 + t * d.1))
}

/// A tube's rings: at each of `levels` (distances along `axis` from
/// `origin`), the hull of `vertices` within `half` of the level's plane,
/// cut by [`RING_NODES`] rays. Levels with too few vertices are skipped;
/// returns each kept level with its ring.
fn rings(
    vertices: &[Vector3<f64>],
    (origin, axis): (Vector3<f64>, Vector3<f64>),
    levels: &[f64],
    half: f64,
) -> Vec<(f64, Vec<Vector3<f64>>)> {
    let (u, v) = frame(&axis);
    let mut found = Vec::new();
    for &level in levels {
        let mut slab: Vec<(f64, f64)> = vertices
            .iter()
            .filter(|p| ((*p - origin).dot(&axis) - level).abs() <= half)
            .map(|p| ((p - origin).dot(&u), (p - origin).dot(&v)))
            .collect();
        if slab.len() < 3 {
            continue;
        }
        let polygon = hull(&mut slab);
        if polygon.len() < 3 {
            continue;
        }
        let n = polygon.len() as f64;
        let centre = polygon
            .iter()
            .fold((0.0, 0.0), |c, p| (c.0 + p.0 / n, c.1 + p.1 / n));
        let mut ring = Vec::with_capacity(RING_NODES);
        for k in 0..RING_NODES {
            let angle = 2.0 * PI * k as f64 / RING_NODES as f64;
            let Some((x, y)) = ray_exit(&polygon, centre, angle) else {
                break;
            };
            ring.push(origin + axis * level + u * x + v * y);
        }
        if ring.len() == RING_NODES {
            found.push((level, ring));
        }
    }
    found
}

/// The families of a fascia triangle: crossed at ±[`CROSSED`] to the axis,
/// or along it and round it.
fn fascia_families(distal: bool) -> [Family; 2] {
    if distal {
        [(0.0, DISTAL_SHARES[0]), (PI / 2.0, DISTAL_SHARES[1])]
    } else {
        [(CROSSED, 0.5), (-CROSSED, 0.5)]
    }
}

/// The sheet's stiffness round the hoop at its built shape, held along the
/// axis, per unit width (N/m): `t₀ (8 C₁ + E_f Σ wᵢ sin⁴ φᵢ)`, with `φᵢ`
/// each family's angle to the axis (the second derivative at λ = 1 of the
/// law of [`biomech::tissue::embedded_sheet`]).
fn hoop_stiffness(law: &EmbeddedSheetLaw, families: &[Family; 2]) -> f64 {
    let fibres: f64 = families
        .iter()
        .map(|(angle, share)| share * angle.sin().powi(4))
        .sum();
    law.thickness * (8.0 * law.matrix_c1 + law.fibre_modulus * fibres)
}

/// Builds a tube of `rings` into `membrane`: nodes on bodies within `snap`
/// put on them, triangles with the law `law_of` gives each (by its centre),
/// fibres along `axis` (crossed, or along and round within `distal_from`
/// along the axis and beyond), built stretched round the hoop to hold
/// [`RESTING_PRESSURE`]. Returns the node index of each ring's first node.
#[allow(clippy::too_many_arguments)]
fn tube(
    membrane: &mut Membrane,
    rings: &[(f64, Vec<Vector3<f64>>)],
    (origin, axis): (Vector3<f64>, Vector3<f64>),
    carriers: &[(usize, Bvh)],
    snap: f64,
    law_of: &dyn Fn(&Vector3<f64>) -> EmbeddedSheetLaw,
    distal_from: Option<f64>,
) -> Vec<usize> {
    let mut firsts = Vec::with_capacity(rings.len());
    for (_, ring) in rings {
        firsts.push(membrane.nodes.len());
        for point in ring {
            let mut best: Option<(f64, usize, Vector3<f64>)> = None;
            for (body, bvh) in carriers {
                if let Some(found) = bvh.closest_point_within(point, snap) {
                    if best.is_none_or(|(d, _, _)| found.distance < d) {
                        best = Some((found.distance, *body, found.point));
                    }
                }
            }
            let node = membrane.add(best.map_or(*point, |(_, _, at)| at));
            membrane.on[node] = best.map(|(_, body, _)| body);
        }
    }
    let mut stretches = (f64::INFINITY, 0.0_f64);
    for r in 0..rings.len().saturating_sub(1) {
        // The ring's radius from its perimeter, for Laplace's law.
        let perimeter = |first: usize| -> f64 {
            (0..RING_NODES)
                .map(|k| {
                    (membrane.nodes[first + (k + 1) % RING_NODES] - membrane.nodes[first + k])
                        .norm()
                })
                .sum()
        };
        let radius = 0.5 * (perimeter(firsts[r]) + perimeter(firsts[r + 1])) / (2.0 * PI);
        for k in 0..RING_NODES {
            let a = firsts[r] + k;
            let b = firsts[r] + (k + 1) % RING_NODES;
            let c = firsts[r + 1] + (k + 1) % RING_NODES;
            let d = firsts[r + 1] + k;
            for nodes in [[a, b, c], [a, c, d]] {
                let centre = (membrane.nodes[nodes[0]]
                    + membrane.nodes[nodes[1]]
                    + membrane.nodes[nodes[2]])
                    / 3.0;
                let level = (centre - origin).dot(&axis);
                let distal = distal_from.is_some_and(|from| level > from);
                let families = fascia_families(distal);
                let law = law_of(&centre);
                let stretch = 1.0 + RESTING_PRESSURE * radius / hoop_stiffness(&law, &families);
                stretches = (stretches.0.min(stretch), stretches.1.max(stretch));
                let off_axis = centre - origin - axis * level;
                let round = axis.cross(&off_axis).try_normalize(1e-12).unwrap_or(axis);
                membrane.triangle(
                    law,
                    FreeTriangle {
                        nodes,
                        fibre: axis,
                        families,
                        prestretch: Some((round, stretch)),
                    },
                );
            }
        }
    }
    membrane.prestretch = (
        membrane.prestretch.0.min(stretches.0),
        membrane.prestretch.1.max(stretches.1),
    );
    firsts
}

/// Binds membrane node `node` to `bone`.
fn bind(membrane: &mut Membrane, node: usize, bone: &Bone) {
    membrane.bound[node] = Some((bone.link, membrane.nodes[node] - bone.origin));
    membrane.on[node] = None;
}

/// Puts `membrane` into `tissue` beside body 0, with its slides; returns
/// what was built.
fn install(
    tissue: &mut CoupledTissue,
    name: &str,
    membrane: Membrane,
    reach: f64,
) -> Result<MembraneFacts, CoupledError> {
    let attachments: Vec<Attachment> = membrane
        .bound
        .iter()
        .enumerate()
        .filter_map(|(node, bound)| {
            bound.map(|(link, location)| Attachment {
                node,
                link,
                location,
            })
        })
        .collect();
    let mut sheets: Vec<EmbeddedSheet> = Vec::new();
    let mut triangles = 0;
    for (law, list) in &membrane.sheets {
        let (sheet, _) = membrane_body::free_sheet(&membrane.nodes, list, *law);
        triangles += sheet.triangles.len();
        sheets.push(sheet);
    }
    let area: f64 = sheets.iter().map(EmbeddedSheet::area).sum();
    let bound = attachments.len();
    let body = membrane_body::body(membrane.nodes.clone(), attachments)?;
    let index = tissue.add_membrane(body, sheets, 0)?;
    let areas = membrane_body::node_areas(&membrane.nodes, &membrane.corners);
    let mut carriers: Vec<usize> = membrane.on.iter().flatten().copied().collect();
    carriers.sort_unstable();
    carriers.dedup();
    let mut paired = Vec::new();
    for carrier in carriers {
        let nodes: Vec<(usize, f64)> = membrane
            .on
            .iter()
            .enumerate()
            .filter(|(_, on)| **on == Some(carrier))
            .map(|(node, _)| (node, areas[node]))
            .collect();
        let count = tissue.add_slide(index, carrier, &nodes, InterfaceLaw::Touching, reach)?;
        paired.push((carrier, count));
    }
    let mut bonded: Vec<usize> = membrane.bonded.iter().map(|&(body, _)| body).collect();
    bonded.sort_unstable();
    bonded.dedup();
    for carrier in bonded {
        let nodes: Vec<(usize, f64)> = membrane
            .bonded
            .iter()
            .filter(|(body, _)| *body == carrier)
            .map(|&(_, node)| (node, areas[node]))
            .collect();
        let count = tissue.add_slide(index, carrier, &nodes, InterfaceLaw::Bonded, reach)?;
        paired.push((carrier, count));
    }
    Ok(MembraneFacts {
        name: name.into(),
        body: index,
        nodes: membrane.nodes.len(),
        triangles,
        area,
        bound,
        paired,
        prestretch: membrane.prestretch,
    })
}

/// The principal direction of `points` (unit), and their centroid.
pub(crate) fn principal(points: &[Vector3<f64>]) -> (Vector3<f64>, Vector3<f64>) {
    let n = points.len().max(1) as f64;
    let centre: Vector3<f64> = points.iter().sum::<Vector3<f64>>() / n;
    let mut covariance = Matrix3::zeros();
    for p in points {
        let d = p - centre;
        covariance += d * d.transpose();
    }
    let eigen = covariance.symmetric_eigen();
    let mut best = 0;
    for k in 1..3 {
        if eigen.eigenvalues[k] > eigen.eigenvalues[best] {
            best = k;
        }
    }
    (eigen.eigenvectors.column(best).into_owned(), centre)
}

/// Builds the parts of the fascia `parts` names into `tissue`, whose bodies
/// are `carriers` (in the atlas pose, as built), on cubes of edge
/// `spacing`. Nothing is done when no part is on.
pub(crate) fn add_fascia(
    tissue: &mut CoupledTissue,
    arm: &Arm,
    bones: &[TissueBoneDefinition],
    carriers: &[Carrier<'_>],
    parts: FasciaParts,
    spacing: f64,
) -> Result<FasciaFacts, CoupledError> {
    let mut facts = FasciaFacts::default();
    if !parts.any() {
        return Ok(facts);
    }
    let (Some(humerus), Some(ulna), Some(radius)) = (
        bone(arm, bones, "humerus"),
        bone(arm, bones, "ulna"),
        bone(arm, bones, "radius"),
    ) else {
        return Ok(facts);
    };
    let shoulder = humerus.origin;
    let elbow = ulna.origin;
    let arm_axis = (elbow - shoulder).normalize();
    let arm_length = (elbow - shoulder).norm();
    let half = 0.5 * spacing;
    let bvhs: Vec<(usize, Bvh)> = carriers
        .iter()
        .filter_map(|c| Bvh::build(&c.mesh).ok().map(|bvh| (c.index, bvh)))
        .collect();
    let named = |names: &[&str]| -> Vec<(usize, Bvh)> {
        carriers
            .iter()
            .filter(|c| names.contains(&c.name))
            .filter_map(|c| Bvh::build(&c.mesh).ok().map(|bvh| (c.index, bvh)))
            .collect()
    };
    // Lateral: toward the radius (the forearm supinated in the atlas pose).
    let centroid = |mesh: &TriangleMesh| -> Vector3<f64> {
        mesh.vertices().iter().sum::<Vector3<f64>>() / mesh.vertices().len().max(1) as f64
    };
    let across = centroid(&radius.mesh) - centroid(&ulna.mesh);
    let lateral = (across - arm_axis * arm_axis.dot(&across)).normalize();
    let biceps = carriers
        .iter()
        .find(|c| c.name == "biceps_long")
        .map(|c| centroid(&c.mesh));
    let in_front = biceps.map(|b| {
        let d = b - shoulder;
        (d - arm_axis * arm_axis.dot(&d)).normalize()
    });

    if parts.sleeve {
        let mut membrane = Membrane {
            prestretch: (f64::INFINITY, 0.0),
            ..Membrane::default()
        };
        let mut vertices: Vec<Vector3<f64>> = carriers
            .iter()
            .flat_map(|c| c.mesh.vertices().iter().copied())
            .collect();
        vertices.extend(humerus.mesh.vertices().iter().copied());
        let count = ((ARM_TO - ARM_FROM) * arm_length / spacing)
            .round()
            .max(1.0) as usize;
        let levels: Vec<f64> = (0..=count)
            .map(|i| arm_length * (ARM_FROM + (ARM_TO - ARM_FROM) * i as f64 / count as f64))
            .collect();
        let rings = rings(&vertices, (shoulder, arm_axis), &levels, half);
        let law_of = |centre: &Vector3<f64>| -> EmbeddedSheetLaw {
            let d = centre - shoulder;
            let off = d - arm_axis * arm_axis.dot(&d);
            match in_front {
                Some(front) if off.dot(&front) < 0.0 => POSTERIOR,
                _ => ANTERIOR,
            }
        };
        let firsts = tube(
            &mut membrane,
            &rings,
            (shoulder, arm_axis),
            &bvhs,
            half,
            &law_of,
            Some(arm_length - DISTAL_REACH),
        );
        if let (Some(&top), Some(&bottom)) = (firsts.first(), firsts.last()) {
            for k in 0..RING_NODES {
                bind(&mut membrane, top + k, &humerus);
                let node = bottom + k;
                if humerus
                    .bvh
                    .closest_point_within(&membrane.nodes[node], spacing)
                    .is_some()
                {
                    bind(&mut membrane, node, &humerus);
                }
            }
        }
        if parts.septa {
            septa(
                &mut membrane,
                &rings,
                &firsts,
                &humerus,
                (shoulder, arm_axis, arm_length),
                lateral,
                half,
            );
        }
        facts
            .membranes
            .push(install(tissue, "brachial fascia", membrane, spacing)?);
    }

    if parts.forearm {
        let mut membrane = Membrane {
            prestretch: (f64::INFINITY, 0.0),
            ..Membrane::default()
        };
        let (mut forearm_axis, _) = principal(ulna.mesh.vertices());
        if forearm_axis.dot(&arm_axis) < 0.0 {
            forearm_axis = -forearm_axis;
        }
        let ulna_length = ulna
            .mesh
            .vertices()
            .iter()
            .map(|p| (p - elbow).dot(&forearm_axis))
            .fold(0.0, f64::max);
        let forearm_names = [
            "brachioradialis",
            "pronator_teres",
            "extensor_carpi_radialis_longus",
        ];
        let mut vertices: Vec<Vector3<f64>> = carriers
            .iter()
            .filter(|c| forearm_names.contains(&c.name))
            .flat_map(|c| c.mesh.vertices().iter().copied())
            .filter(|p| (p - elbow).dot(&forearm_axis) > 0.0)
            .collect();
        vertices.extend(ulna.mesh.vertices().iter().copied());
        vertices.extend(radius.mesh.vertices().iter().copied());
        let to = FOREARM_TO * ulna_length;
        let count = ((to - FOREARM_FROM) / spacing).round().max(1.0) as usize;
        let levels: Vec<f64> = (0..=count)
            .map(|i| FOREARM_FROM + (to - FOREARM_FROM) * i as f64 / count as f64)
            .collect();
        let rings = rings(&vertices, (elbow, forearm_axis), &levels, half);
        let carriers_here = named(&forearm_names);
        let firsts = tube(
            &mut membrane,
            &rings,
            (elbow, forearm_axis),
            &carriers_here,
            half,
            &|_| FOREARM,
            None,
        );
        for node in 0..membrane.nodes.len() {
            if ulna
                .bvh
                .closest_point_within(&membrane.nodes[node], BOUND_REACH)
                .is_some()
            {
                bind(&mut membrane, node, &ulna);
            }
        }
        if let Some(&top) = firsts.first() {
            for k in 0..RING_NODES {
                let node = top + k;
                if membrane.bound[node].is_none()
                    && humerus
                        .bvh
                        .closest_point_within(&membrane.nodes[node], spacing)
                        .is_some()
                {
                    bind(&mut membrane, node, &humerus);
                }
            }
        }
        if parts.lacertus {
            lacertus(
                &mut membrane,
                &rings,
                &firsts,
                carriers,
                (elbow, arm_axis, forearm_axis),
                lateral,
                spacing,
            );
        }
        facts
            .membranes
            .push(install(tissue, "antebrachial fascia", membrane, spacing)?);
    }
    Ok(facts)
}

/// The medial and lateral septa: strips from the humerus's extreme point in
/// each ring's plane to the sleeve node furthest that way.
fn septa(
    membrane: &mut Membrane,
    rings: &[(f64, Vec<Vector3<f64>>)],
    firsts: &[usize],
    humerus: &Bone,
    (shoulder, axis, length): (Vector3<f64>, Vector3<f64>, f64),
    lateral: Vector3<f64>,
    half: f64,
) {
    for (side, (from, to)) in [(-1.0, (0.30, 0.90)), (1.0, (0.40, 0.95))] {
        let towards = lateral * side;
        let mut row: Vec<(usize, usize)> = Vec::new();
        for ((level, ring), &first) in rings.iter().zip(firsts) {
            if *level < from * length || *level > to * length {
                continue;
            }
            let ridge = humerus
                .mesh
                .vertices()
                .iter()
                .filter(|p| ((*p - shoulder).dot(&axis) - level).abs() <= half)
                .max_by(|a, b| a.dot(&towards).total_cmp(&b.dot(&towards)));
            let Some(ridge) = ridge else {
                continue;
            };
            let centre: Vector3<f64> = ring.iter().sum::<Vector3<f64>>() / ring.len() as f64;
            let Some(k) = (0..RING_NODES).max_by(|&a, &b| {
                (ring[a] - centre)
                    .dot(&towards)
                    .total_cmp(&(ring[b] - centre).dot(&towards))
            }) else {
                continue;
            };
            let at = *ridge;
            let node = membrane.add(at);
            bind(membrane, node, humerus);
            row.push((node, first + k));
        }
        for pair in row.windows(2) {
            let [(ridge_a, outer_a), (ridge_b, outer_b)] = [pair[0], pair[1]];
            for nodes in [[ridge_a, ridge_b, outer_b], [ridge_a, outer_b, outer_a]] {
                membrane.triangle(
                    SEPTUM,
                    FreeTriangle {
                        nodes,
                        fibre: axis,
                        families: [(0.0, 0.8), (PI / 2.0, 0.2)],
                        prestretch: None,
                    },
                );
            }
        }
    }
}

/// The bicipital aponeurosis: three nodes bonded to the biceps's distal
/// tendon on its medial face just above the elbow's centre, joined to the
/// three forearm-fascia nodes nearest the medial front of the forearm about
/// [`LACERTUS_REACH`] below the fascia's start.
fn lacertus(
    membrane: &mut Membrane,
    rings: &[(f64, Vec<Vector3<f64>>)],
    firsts: &[usize],
    carriers: &[Carrier<'_>],
    (elbow, arm_axis, forearm_axis): (Vector3<f64>, Vector3<f64>, Vector3<f64>),
    lateral: Vector3<f64>,
    spacing: f64,
) {
    let medial = -lateral;
    // The origin: the biceps's surface within half a cube edge of the level
    // 10 mm above the elbow's centre, its most medial vertices across 18 mm.
    // The short head where it reaches that level; on the atlas it ends
    // 25 mm above the elbow's centre and the long head's body carries the
    // common distal tendon, so the band is bonded there.
    let level = -0.010;
    let near_level = |carrier: &Carrier<'_>| -> Vec<(usize, Vector3<f64>)> {
        carrier
            .mesh
            .vertices()
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, p)| ((p - elbow).dot(&arm_axis) - level).abs() <= 0.5 * spacing)
            .collect()
    };
    let Some((biceps, candidates)) = ["biceps_short", "biceps_long"].iter().find_map(|name| {
        let carrier = carriers.iter().find(|c| c.name == *name)?;
        let candidates = near_level(carrier);
        (!candidates.is_empty()).then_some((carrier, candidates))
    }) else {
        return;
    };
    let Some(&(_, inner)) = candidates
        .iter()
        .max_by(|a, b| a.1.dot(&medial).total_cmp(&b.1.dot(&medial)))
    else {
        return;
    };
    let across = arm_axis.cross(&medial).normalize();
    let mut origin = Vec::new();
    for offset in [-0.009, 0.0, 0.009] {
        let wanted = inner + across * offset;
        if let Some(&(_, at)) = candidates
            .iter()
            .min_by(|a, b| (a.1 - wanted).norm().total_cmp(&(b.1 - wanted).norm()))
        {
            let node = membrane.add(at);
            membrane.bonded.push((biceps.index, node));
            origin.push(node);
        }
    }
    // The insertion: the forearm fascia's ring nearest the reach, its three
    // nodes furthest toward the front and the medial side.
    let target = FOREARM_FROM + LACERTUS_REACH;
    let Some(r) = (0..rings.len()).min_by(|&a, &b| {
        (rings[a].0 - target)
            .abs()
            .total_cmp(&(rings[b].0 - target).abs())
    }) else {
        return;
    };
    let ring = &rings[r].1;
    let centre: Vector3<f64> = ring.iter().sum::<Vector3<f64>>() / ring.len() as f64;
    let front = forearm_axis.cross(&lateral).normalize();
    // `front` may point backward; take the side the biceps lies on.
    let front = if (inner - elbow).dot(&front) < 0.0 {
        -front
    } else {
        front
    };
    let towards = (front + medial).normalize();
    let Some(k) = (0..RING_NODES).max_by(|&a, &b| {
        (ring[a] - centre)
            .dot(&towards)
            .total_cmp(&(ring[b] - centre).dot(&towards))
    }) else {
        return;
    };
    let insertion: Vec<usize> = [RING_NODES - 1, 0, 1]
        .iter()
        .map(|&step| firsts[r] + (k + step) % RING_NODES)
        .collect();
    if origin.len() != 3 {
        return;
    }
    let along = (membrane.nodes[insertion[1]] - membrane.nodes[origin[1]]).normalize();
    let tendon_angle = along.dot(&arm_axis).clamp(-1.0, 1.0).acos();
    let families: [Family; 2] = [(0.0, 0.8), (tendon_angle, 0.2)];
    for i in 0..2 {
        for nodes in [
            [origin[i], origin[i + 1], insertion[i + 1]],
            [origin[i], insertion[i + 1], insertion[i]],
        ] {
            membrane.triangle(
                LACERTUS,
                FreeTriangle {
                    nodes,
                    fibre: along,
                    families,
                    prestretch: None,
                },
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_parse_and_bring_what_they_need() {
        assert_eq!(FasciaParts::parse(""), Some(FasciaParts::default()));
        let septa = FasciaParts::parse("septa").unwrap_or_default();
        assert!(septa.sleeve && septa.septa && !septa.forearm);
        let lacertus = FasciaParts::parse("sleeve+lacertus").unwrap_or_default();
        assert!(lacertus.sleeve && lacertus.forearm && lacertus.lacertus);
        assert!(FasciaParts::parse("all").is_some_and(|p| p.septa && p.lacertus));
        assert_eq!(FasciaParts::parse("skin"), None);
    }

    #[test]
    fn a_ring_round_a_square_is_its_hull_cut_at_equal_angles() {
        // The vertices of a 20 mm square prism along z, and a stray point
        // inside it: the ring at z = 0 lies on the square's edges.
        let mut vertices = Vec::new();
        for z in [-0.002, 0.002] {
            for (x, y) in [
                (-0.01, -0.01),
                (0.01, -0.01),
                (0.01, 0.01),
                (-0.01, 0.01),
                (0.0, 0.0),
            ] {
                vertices.push(Vector3::new(x, y, z));
            }
        }
        let found = rings(&vertices, (Vector3::zeros(), Vector3::z()), &[0.0], 0.004);
        assert_eq!(found.len(), 1);
        let (_, ring) = &found[0];
        assert_eq!(ring.len(), RING_NODES);
        for point in ring {
            let edge = point.x.abs().max(point.y.abs());
            assert!((edge - 0.01).abs() < 1e-12, "{point:?}");
            assert!(point.z.abs() < 1e-15);
        }
    }

    #[test]
    fn the_hoop_stiffness_is_the_laws_second_derivative() {
        // The law's tension round the hoop, held along the axis, at a small
        // stretch, over the stretch.
        let law = ANTERIOR;
        let families = fascia_families(false);
        let k = hoop_stiffness(&law, &families);
        let stretch: f64 = 1.0 + 1e-6;
        let matrix = law.matrix_c1 * (2.0 * stretch - 2.0 / stretch.powi(3));
        let fibres: f64 = families
            .iter()
            .map(|(angle, share)| {
                let s = angle.sin();
                let c = angle.cos();
                let lf = (c * c + s * s * stretch * stretch).sqrt();
                share * law.fibre_modulus * (lf - 1.0) * s * s * stretch / lf
            })
            .sum();
        let tension = law.thickness * (matrix + fibres);
        assert!(((tension / (stretch - 1.0)) / k - 1.0).abs() < 1e-4);
    }
}
