//! The elbow's ligaments as deformable solids (issue I39, first round),
//! written to `models/arm/ligaments.json` from the atlas bones and
//! `models/arm/ligament-spec.toml`.
//!
//! The atlas draws no ligaments, so every body is constructed from
//! published dimensions. A band is swept along the bone between its two
//! footprints: its deep face lies on the bone over each footprint and a
//! stated clearance off the bones in between; its width follows the
//! measured widths at the origin, the middle and the insertion, and its
//! thickness the measured thickness. The band is cut into eight-node bricks
//! (a stated number across and through it, and about a stated length along
//! it); its fibres run along it, from origin to insertion. The annular
//! ligament is a ring around the radial head, its inner face a layer of
//! cartilage off the atlas radius, open over the radial notch of the ulna
//! and bound to the ulna at the notch's margins.
//!
//! Each body's fibres are calibrated so that the body is as stiff as the
//! spring the line model gives the same ligament: for the straight bands
//! by pulling the body's insertion away from its origin
//! ([`biomech_arm::ligament_solids::pull_stiffness`]) and scaling until the
//! slope matches; for the bands that wrap a bone, whose pull without the
//! bone would straighten them first, from the band's own volume and length.

use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::Path;

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::geometry::winding::WindingTree;
use biomech::tissue::contact::smooth_interpolant;
use biomech::tissue::element::Brick;
use biomech::tissue::lattice::trilinear_weights;
use biomech::tissue::weiss_maker::WeissMaker;
use biomech_arm::definition::Provenance;
use biomech_arm::ligament_solids::{
    pull_stiffness, BandDefinition, BoundDefinition, ContactDefinition, ElementDefinition,
    LawDefinition, LigamentSolidsDefinition, ObstacleDefinition, RadioulnarDefinition,
    StructureDefinition, StructureFacts, TieDefinition, LIGAMENTS_SCHEMA,
};
use biomech_arm::real_elbow::CartilageDefinition;
use nalgebra::{Matrix3, Vector3};
use serde::Deserialize;

mod capsule;

use crate::atlas::Atlas;
use crate::skeleton::round;
use crate::{emit, read, BuildError};

const MM: f64 = 1e-3;

fn mm(value: f64) -> f64 {
    value / MM
}

fn list(v: &Vector3<f64>) -> [f64; 3] {
    [round(v.x), round(v.y), round(v.z)]
}

// ---------------------------------------------------------------------------
// The specification file.

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Noted {
    source: String,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    name: String,
    law: LawSpec,
    mesh: MeshSpec,
    calibration: CalibrationSpec,
    clearance: ClearanceSpec,
    cartilage: CartilageSpec,
    radioulnar: RadioulnarSpec,
    capsule: capsule::CapsuleSpec,
    structures: Vec<StructureSpec>,
}

/// The proximal radio-ulnar joint, for an elbow whose radius is freed.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RadioulnarSpec {
    /// Mean cartilage of the radial head's circumference and of the notch.
    head_cartilage_mm: f64,
    notch_cartilage_mm: f64,
    cartilage: Noted,
    clearance_mm: f64,
    slide_mm: f64,
    notch_grid: [usize; 2],
    /// The notch spans the levels where the atlas head's mean radius is
    /// within this of its full radius.
    head_margin_mm: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LawSpec {
    source: String,
    c1_mpa: f64,
    c3_mpa: f64,
    c4: f64,
    c5_mpa: f64,
    lambda_star: f64,
    bulk_over_c1: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MeshSpec {
    element_length_mm: f64,
    through: usize,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CalibrationSpec {
    /// Strains of the pull between which the slope is taken.
    window: [f64; 2],
    steps: usize,
    tolerance: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClearanceSpec {
    /// Deep face off the bones between the footprints.
    free_mm: f64,
    /// Contact keeps the deep face this far outside a bone.
    contact_mm: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CartilageSpec {
    /// Cartilage of the radial head's circumference at the top and the
    /// bottom of the annular ligament.
    radial_head_mm: [f64; 2],
    source: String,
    note: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Place {
    AnteriorBundle,
    PosteriorBundle,
    RadialCollateral,
    LateralUlnar,
    Annular,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OffsetSpec {
    /// Anterior, distal and lateral of the landmark, in millimetres.
    anterior_distal_lateral_mm: [f64; 3],
    source: String,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RingSpec {
    notch_arc_deg: f64,
    height_mm: f64,
    top_below_head_mm: f64,
    posterior_attachment_mm: f64,
    around: usize,
    up: usize,
    notch: Noted,
    height: Noted,
    attachments: Noted,
}

/// How each column of fibres across a band is given its stress-free
/// length: from the length its chord would have with the elbow at some
/// angle, the forearm turning about the fitted axis.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case", tag = "rule", deny_unknown_fields)]
enum Reference {
    /// Just taut at an angle that runs across the width from
    /// `posterior_deg` at the posterior edge to `anterior_deg` at the
    /// anterior edge.
    TautAcross {
        anterior_deg: f64,
        posterior_deg: f64,
    },
    /// Just taut where it is longest within the arc of flexion (degrees),
    /// as the line model's slack arc.
    SlackArc { arc_deg: [f64; 2] },
    /// Just taut in the atlas pose.
    AtlasPose,
    /// Just taut in the atlas pose along the taut path between its ends
    /// (round the radial head for the band that passes behind it), not
    /// along the band as laid: a band laid in curves along the bone is
    /// longer than that path, and with its laid shape stress-free it would
    /// have to straighten by the difference before carrying load.
    TautAlongPath,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StructureSpec {
    name: String,
    place: Place,
    across: usize,
    widths_mm: [f64; 3],
    widths: Noted,
    thickness_mm: f64,
    thickness: Noted,
    footprints_mm2: [f64; 2],
    footprints: Noted,
    stiffness_n_per_mm: f64,
    stiffness: Noted,
    reference: Reference,
    reference_note: Noted,
    #[serde(default)]
    origin: Option<OffsetSpec>,
    #[serde(default)]
    insertion: Option<OffsetSpec>,
    #[serde(default)]
    ring: Option<RingSpec>,
    /// Whether the free span's deep face is kept out of the bones.
    contact: bool,
    /// Whether the insertion footprint begins at the insertion point and
    /// runs on along the bone, instead of being centred on it.
    #[serde(default)]
    insertion_beyond: bool,
    /// How far medial of the line model's insertion the footprint is laid.
    #[serde(default)]
    insertion_medial_mm: f64,
    /// Whether the origin is centred where the fitted axis leaves the
    /// humerus (the line model's lateral origin) instead of at the measured
    /// offsets from the epicondyle.
    #[serde(default)]
    origin_on_axis: bool,
    /// For the lateral ulnar collateral ligament: the insertion is placed on
    /// the supinator crest this far below the radiocapitellar joint line,
    /// instead of at the line model's crest point.
    #[serde(default)]
    insertion_below_joint_line_mm: Option<f64>,
    /// Whether the deep face is tied to the annular ligament where it lies
    /// over it.
    #[serde(default)]
    fused_to_ring: bool,
}

// ---------------------------------------------------------------------------
// Surfaces the bands are laid on.

/// What a surface says about a point: the closest point on it, the outward
/// normal there, and the point's signed distance (negative inside).
struct Probe {
    closest: Vector3<f64>,
    normal: Vector3<f64>,
    signed: f64,
}

trait Lay {
    fn probe(&self, p: &Vector3<f64>) -> Probe;

    /// The point `gap` outside the surface nearest `p`.
    fn onto(&self, p: &Vector3<f64>, gap: f64) -> Vector3<f64> {
        let found = self.probe(p);
        found.closest + found.normal * gap
    }
}

/// A bone of the atlas, read through a smoothed signed distance: the
/// atlas surfaces are faceted at a scale of millimetres, and a band laid on
/// the facets themselves would turn sharply at their edges (and points
/// projected onto a convex corner would all land on it). The quadratic
/// B-spline through a distance grid of [`LAY_SPACING`] rounds the edges over
/// about that distance (chosen).
struct BoneSurface {
    grid: SignedDistanceGrid,
    tree: Bvh,
    inside: WindingTree,
}

/// Length over which a band's deep face rises from a footprint to its
/// clearance, in metres (chosen).
const RAMP: f64 = 4.0e-3;

/// Rounds of smoothing a band's section may take to mend inside-out bricks.
const MENDING_ROUNDS: usize = 40;

/// Spacing of the distance grid the bands are laid on, in metres.
const LAY_SPACING: f64 = 1.5e-3;

/// A band's deep face within this of the annular ligament's outer face is
/// fused with it (chosen).
const FUSE_REACH: f64 = 0.6e-3;

/// Distance from a bone, as the element reads it, within which the
/// obstacle's triangles are kept (chosen).
const OBSTACLE_REACH: f64 = 15.0e-3;

/// How far beyond its cartilage the annular ligament's inner face is laid,
/// as the element's distance grid reads the radius (chosen: the element's
/// starting clearance and 0.02 mm more, so that every point takes part; the
/// contact surface itself lies 0.02 mm inside the cartilage's surface).
const RING_CLEAR: f64 = biomech_arm::ligament_solids::CLEAR_AT_START + 0.02e-3;

/// The triangles of `mesh` within [`OBSTACLE_REACH`] of any of `near`.
fn near_triangles(mesh: &TriangleMesh, near: &[Vector3<f64>]) -> Vec<[u32; 3]> {
    mesh.triangles()
        .iter()
        .filter(|triangle| {
            triangle.iter().any(|&vertex| {
                let p = mesh.vertices()[vertex as usize];
                near.iter().any(|q| (p - q).norm() < OBSTACLE_REACH)
            })
        })
        .copied()
        .collect()
}

/// The vertices and triangles of `mesh` near `near`, renumbered.
fn cropped_mesh(mesh: &TriangleMesh, near: &[Vector3<f64>]) -> (Vec<Vector3<f64>>, Vec<[u32; 3]>) {
    let keep = near_triangles(mesh, near);
    let mut used: Vec<u32> = keep.iter().flatten().copied().collect();
    used.sort_unstable();
    used.dedup();
    let renumber = |vertex: u32| used.binary_search(&vertex).map(|i| i as u32).unwrap_or(0);
    (
        used.iter().map(|&v| mesh.vertices()[v as usize]).collect(),
        keep.iter().map(|t| t.map(renumber)).collect(),
    )
}

/// The distance grid the element will read `mesh` through, cropped as the
/// element's obstacle is to the triangles near `near`.
fn element_grid(
    mesh: &TriangleMesh,
    near: &[Vector3<f64>],
) -> Result<SignedDistanceGrid, BuildError> {
    let (vertices, triangles) = cropped_mesh(mesh, near);
    let cropped =
        TriangleMesh::new(vertices, triangles).map_err(|e| BuildError::Atlas(e.to_string()))?;
    SignedDistanceGrid::build(&cropped, &biomech_arm::ligament_solids::OBSTACLE_GRID)
        .map_err(|e| BuildError::Atlas(e.to_string()))
}

impl BoneSurface {
    /// The bone near `near` (within `reach`).
    fn new(
        name: &str,
        mesh: &TriangleMesh,
        near: &Vector3<f64>,
        reach: f64,
    ) -> Result<Self, BuildError> {
        let failed = |error: String| BuildError::Atlas(format!("{name}: {error}"));
        let keep: Vec<[u32; 3]> = mesh
            .triangles()
            .iter()
            .filter(|t| {
                t.iter()
                    .any(|&v| (mesh.vertices()[v as usize] - near).norm() < reach)
            })
            .copied()
            .collect();
        let cropped =
            TriangleMesh::new(mesh.vertices().to_vec(), keep).map_err(|e| failed(e.to_string()))?;
        let grid = SignedDistanceGrid::build(
            &cropped,
            &SdfSettings {
                spacing: LAY_SPACING,
                padding: 8.0 * MM,
                narrow_band: Some(8.0 * MM),
            },
        )
        .map_err(|e| failed(e.to_string()))?;
        Ok(Self {
            grid,
            tree: Bvh::build(mesh).map_err(|e| failed(e.to_string()))?,
            inside: WindingTree::new(mesh).map_err(|e| failed(e.to_string()))?,
        })
    }

    fn smooth(&self, p: &Vector3<f64>) -> Option<(f64, Vector3<f64>)> {
        smooth_interpolant(&self.grid, p).map(|(value, gradient, _)| (value, gradient))
    }
}

impl Lay for BoneSurface {
    fn probe(&self, p: &Vector3<f64>) -> Probe {
        if let Some((value, gradient)) = self.smooth(p) {
            if gradient.norm() > 0.5 {
                // Newton's steps onto the zero level of the smooth distance.
                let mut q = *p;
                for _ in 0..6 {
                    let Some((at, slope)) = self.smooth(&q) else {
                        break;
                    };
                    let size = slope.norm_squared();
                    if size < 0.25 {
                        break;
                    }
                    q -= slope * (at / size);
                }
                let normal = self
                    .smooth(&q)
                    .map_or(gradient, |(_, slope)| slope)
                    .normalize();
                return Probe {
                    closest: q,
                    normal,
                    signed: value,
                };
            }
        }
        let found = self.tree.closest_point(p);
        let inside = self.inside.inside(p);
        let away = p - found.point;
        let normal = if inside { -away } else { away }.normalize();
        Probe {
            closest: found.point,
            normal,
            signed: if inside {
                -found.distance
            } else {
                found.distance
            },
        }
    }
}

/// The outer face of the annular ligament, as a surface of radius
/// `outer[m][l]` about the forearm's axis at angle `angles[m]` and height
/// `heights[l]`.
struct RingSurface {
    centre: Vector3<f64>,
    axis: Vector3<f64>,
    first: Vector3<f64>,
    second: Vector3<f64>,
    angles: Vec<f64>,
    heights: Vec<f64>,
    outer: Vec<Vec<f64>>,
}

impl RingSurface {
    fn direction(&self, angle: f64) -> Vector3<f64> {
        self.first * angle.cos() + self.second * angle.sin()
    }

    /// Interpolated outer radius at an angle and height, clamped to the ring.
    fn radius(&self, angle: f64, height: f64) -> f64 {
        let locate = |values: &[f64], value: f64| -> (usize, f64) {
            let count = values.len();
            let ascending = values[count - 1] > values[0];
            for index in 0..count - 1 {
                let (a, b) = (values[index], values[index + 1]);
                let within = if ascending {
                    value <= b || index == count - 2
                } else {
                    value >= b || index == count - 2
                };
                if within {
                    return (index, ((value - a) / (b - a)).clamp(0.0, 1.0));
                }
            }
            (0, 0.0)
        };
        let (m, s) = locate(&self.angles, angle);
        let (l, t) = locate(&self.heights, height);
        let at = |m: usize, l: usize| self.outer[m][l];
        (1.0 - s) * ((1.0 - t) * at(m, l) + t * at(m, l + 1))
            + s * ((1.0 - t) * at(m + 1, l) + t * at(m + 1, l + 1))
    }
}

impl Lay for RingSurface {
    fn probe(&self, p: &Vector3<f64>) -> Probe {
        let offset = p - self.centre;
        let height = offset.dot(&self.axis);
        let across = offset - self.axis * height;
        let mut angle = across.dot(&self.second).atan2(across.dot(&self.first));
        if angle < 0.0 {
            angle += 2.0 * PI;
        }
        let low = self.heights.iter().copied().fold(f64::INFINITY, f64::min);
        let high = self
            .heights
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        let height_on = height.clamp(low, high);
        let first = self.angles[0];
        let last = self.angles[self.angles.len() - 1];
        let angle_on = angle.clamp(first, last);
        let radius = self.radius(angle_on, height_on);
        let outward = self.direction(angle_on);
        let closest = self.centre + self.axis * height_on + outward * radius;
        if height_on == height && angle_on == angle {
            return Probe {
                closest,
                normal: outward,
                signed: across.norm() - radius,
            };
        }
        // Beyond the ring's edge: the distance to the edge itself.
        let away = p - closest;
        let distance = away.norm();
        Probe {
            closest,
            normal: if distance > 1e-9 {
                away / distance
            } else {
                outward
            },
            signed: distance,
        }
    }
}

// ---------------------------------------------------------------------------
// Sweeping a band.

/// What a band is laid along and how it is cut.
struct BandInput<'a> {
    /// Origin footprint centre, any points the band passes, insertion
    /// footprint centre.
    controls: Vec<Vector3<f64>>,
    origin: &'a dyn Lay,
    insertion: &'a dyn Lay,
    /// Surfaces the free span is kept out of, with the clearance from each.
    obstacles: Vec<(&'a dyn Lay, f64)>,
    footprints: [f64; 2],
    /// Whether the insertion footprint begins at the last control point
    /// and runs on beyond it, instead of being centred on it.
    insertion_beyond: bool,
    /// When set, the band is drawn down onto the insertion's bone over the
    /// last stretch of the free span, rising to this clearance, and its
    /// insertion footprint is laid on along its arrival instead of being
    /// pressed onto the bone (its end is bound to the bone where it lies).
    landing: Option<f64>,
    widths: [f64; 3],
    thickness: f64,
    across: usize,
    through: usize,
    element_length: f64,
}

/// Where a band is laid: its control points, the surfaces under its
/// origin and insertion, what its free span is kept out of, and the body
/// its insertion is on.
type Laying<'a> = (
    Vec<Vector3<f64>>,
    &'a dyn Lay,
    &'a dyn Lay,
    Vec<(&'a dyn Lay, f64)>,
    &'a str,
);

/// A band of bricks.
struct Band {
    nodes: Vec<Vector3<f64>>,
    elements: Vec<([usize; 8], Vector3<f64>, usize)>,
    /// Stations along the band: origin footprint, free span, insertion footprint.
    rows: [usize; 3],
    across: usize,
    through: usize,
    centreline: Vec<Vector3<f64>>,
    widths: Vec<f64>,
    widthwise: Vec<Vector3<f64>>,
    /// Rounds of smoothing that mended inside-out bricks (none for most bands).
    mended: usize,
}

impl Band {
    fn stations(&self) -> usize {
        self.rows.iter().sum::<usize>() + 1
    }

    fn index(&self, i: usize, j: usize, k: usize) -> usize {
        (k * (self.across + 1) + j) * self.stations() + i
    }

    /// Row of the free span's middle and of the edges of the footprints.
    fn free_rows(&self) -> (usize, usize, usize) {
        let start = self.rows[0];
        let end = self.rows[0] + self.rows[1];
        (start, (start + end) / 2, end)
    }
}

/// Points of a polyline at arc-length positions.
fn along(points: &[Vector3<f64>], at: &[f64]) -> Vec<Vector3<f64>> {
    let mut lengths = vec![0.0];
    for pair in points.windows(2) {
        let last = lengths[lengths.len() - 1];
        lengths.push(last + (pair[1] - pair[0]).norm());
    }
    at.iter()
        .map(|&s| {
            let index = lengths
                .windows(2)
                .position(|pair| s <= pair[1])
                .unwrap_or(lengths.len() - 2);
            let span = (lengths[index + 1] - lengths[index]).max(1e-15);
            let t = ((s - lengths[index]) / span).clamp(0.0, 1.0);
            points[index] + (points[index + 1] - points[index]) * t
        })
        .collect()
}

fn arc_length(points: &[Vector3<f64>]) -> f64 {
    points
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).norm())
        .sum()
}

fn sweep(input: &BandInput<'_>) -> Result<Band, BuildError> {
    let controls = &input.controls;
    if controls.len() < 2 {
        return Err(BuildError::Spec("a band needs two footprints".into()));
    }
    let [origin_length, insertion_length] = input.footprints;
    let first = controls[0];
    let last = controls[controls.len() - 1];
    let leaving = (controls[1] - first).normalize();
    let arriving = (last - controls[controls.len() - 2]).normalize();
    let start = input
        .origin
        .onto(&(first - leaving * (0.5 * origin_length)), 0.0);
    let reach = if input.insertion_beyond { 1.0 } else { 0.5 };
    let beyond = last + arriving * (reach * insertion_length);
    let end = if input.landing.is_some() {
        // The footprint ends at the insertion point: an extension along
        // the chord would leave the path where smoothing has turned it.
        last
    } else {
        input.insertion.onto(&beyond, 0.0)
    };
    // A dense polyline from start to end through the controls.
    let mut knots = vec![start];
    knots.extend_from_slice(controls);
    if (end - last).norm() > 1e-9 {
        knots.push(end);
    }
    let mut dense = vec![start];
    for pair in knots.windows(2) {
        let pieces = ((pair[1] - pair[0]).norm() / (0.25 * MM)).ceil().max(1.0) as usize;
        for piece in 1..=pieces {
            dense.push(pair[0] + (pair[1] - pair[0]) * (piece as f64 / pieces as f64));
        }
    }
    let place = |points: &mut Vec<Vector3<f64>>| {
        let total = arc_length(points);
        let mut s = 0.0;
        let count = points.len();
        for index in 0..count {
            if index > 0 {
                s += (points[index] - points[index - 1]).norm();
            }
            let p = points[index];
            points[index] = if s <= origin_length {
                input.origin.onto(&p, 0.0)
            } else if s >= total - insertion_length {
                if input.landing.is_some() {
                    // Laid on along its arrival, not pressed onto the bone.
                    p
                } else {
                    input.insertion.onto(&p, 0.0)
                }
            } else {
                // The clearance grows from nothing at a footprint's edge
                // over `RAMP`, so that the band leaves the bone smoothly.
                let from_edge = (s - origin_length).min(total - insertion_length - s);
                let ramp = (from_edge / RAMP).clamp(0.0, 1.0);
                let ramp = ramp * ramp * (3.0 - 2.0 * ramp);
                let mut q = p;
                // Near its insertion a band laid through the air (one
                // pushed off nothing there) is drawn down onto the bone.
                let edge = total - insertion_length - s;
                if let Some(gap) = input.landing.filter(|gap| edge < RAMP && *gap > 0.0) {
                    let ramp = (edge / RAMP).clamp(0.0, 1.0);
                    let landing = input.insertion.onto(&q, gap * ramp);
                    q += (landing - q) * (1.0 - ramp);
                }
                for _ in 0..4 {
                    for (surface, clearance) in &input.obstacles {
                        let wanted = clearance * ramp;
                        let found = surface.probe(&q);
                        if found.signed < wanted {
                            q = found.closest + found.normal * wanted;
                        }
                    }
                }
                q
            };
        }
    };
    for _ in 0..200 {
        place(&mut dense);
        let copy = dense.clone();
        for index in 1..dense.len() - 1 {
            dense[index] = copy[index] * 0.5 + (copy[index - 1] + copy[index + 1]) * 0.25;
        }
    }
    place(&mut dense);

    // Stations: footprints and free span, each cut into whole bricks.
    let total = arc_length(&dense);
    let free = total - origin_length - insertion_length;
    if free <= 0.0 {
        return Err(BuildError::Spec(format!(
            "the footprints ({:.1} and {:.1} mm) are longer than the band ({:.1} mm)",
            mm(origin_length),
            mm(insertion_length),
            mm(total)
        )));
    }
    let count = |length: f64| ((length / input.element_length).round() as usize).max(1);
    let rows = [
        count(origin_length),
        2 * ((free / input.element_length / 2.0).round() as usize).max(1),
        count(insertion_length),
    ];
    let mut at = Vec::new();
    for i in 0..=rows[0] {
        at.push(origin_length * i as f64 / rows[0] as f64);
    }
    for i in 1..=rows[1] {
        at.push(origin_length + free * i as f64 / rows[1] as f64);
    }
    for i in 1..=rows[2] {
        at.push(origin_length + free + insertion_length * i as f64 / rows[2] as f64);
    }
    let centreline = along(&dense, &at);
    let stations = centreline.len();
    let tangent = |i: usize| -> Vector3<f64> {
        let (a, b) = (i.saturating_sub(1), (i + 1).min(stations - 1));
        (centreline[b] - centreline[a]).normalize()
    };
    let tangents: Vec<Vector3<f64>> = (0..stations).map(tangent).collect();
    // The thickness runs along the outward normal of the bone beneath each
    // footprint; over the free span the band's section is carried from one
    // footprint's to the other's without twisting more than it must
    // (parallel transport along the middle line, the remaining twist shared
    // out evenly).
    let (free_first, free_last) = (rows[0], rows[0] + rows[1]);
    let square = |n: Vector3<f64>, i: usize| {
        let t = tangents[i];
        (n - t * n.dot(&t)).normalize()
    };
    let mut normals: Vec<Vector3<f64>> = (0..stations)
        .map(|i| {
            let p = &centreline[i];
            let n = if i <= free_first {
                input.origin.probe(p).normal
            } else {
                input.insertion.probe(p).normal
            };
            square(n, i)
        })
        .collect();
    for _ in 0..4 {
        let copy = normals.clone();
        for i in 0..stations {
            if i > free_first && i < free_last {
                continue;
            }
            let (a, b) = (i.saturating_sub(1), (i + 1).min(stations - 1));
            normals[i] = square(copy[a] + copy[i] * 2.0 + copy[b], i);
        }
    }
    let mut carried = normals[free_first];
    let mut transported = vec![carried; stations];
    for (i, slot) in transported
        .iter_mut()
        .enumerate()
        .take(free_last + 1)
        .skip(free_first + 1)
    {
        carried = square(carried, i);
        *slot = carried;
    }
    let arrival = transported[free_last];
    let wanted = normals[free_last];
    let t_end = tangents[free_last];
    let twist = arrival
        .cross(&wanted)
        .dot(&t_end)
        .atan2(arrival.dot(&wanted));
    if std::env::var("LIGAMENT_DEBUG").is_ok() {
        let o = normals[free_first];
        eprintln!(
            "twist {:.0}°; origin normal ({:.2}, {:.2}, {:.2}) tangent ({:.2}, {:.2}, {:.2}); insertion normal ({:.2}, {:.2}, {:.2}) tangent ({:.2}, {:.2}, {:.2})",
            twist.to_degrees(), o.x, o.y, o.z, tangents[free_first].x, tangents[free_first].y, tangents[free_first].z,
            wanted.x, wanted.y, wanted.z, t_end.x, t_end.y, t_end.z
        );
    }
    for i in free_first + 1..free_last {
        let share = (i - free_first) as f64 / (free_last - free_first) as f64;
        let turn = biomech::spatial::rotation_about(&tangents[i], twist * share);
        normals[i] = square(turn * transported[i], i);
    }
    let [wide_origin, wide_middle, wide_insertion] = input.widths;
    let widths: Vec<f64> = (0..stations)
        .map(|i| {
            if i <= rows[0] {
                wide_origin
            } else if i >= rows[0] + rows[1] {
                wide_insertion
            } else {
                // Through the three measured widths, smoothly and without
                // overshooting them (a parabola through three widths as
                // unequal as the lateral ulnar collateral ligament's dips
                // below the smallest).
                let f = (i - rows[0]) as f64 / rows[1] as f64;
                let ease = |x: f64| x * x * (3.0 - 2.0 * x);
                if f <= 0.5 {
                    wide_origin + (wide_middle - wide_origin) * ease(2.0 * f)
                } else {
                    wide_middle + (wide_insertion - wide_middle) * ease(2.0 * f - 1.0)
                }
            }
        })
        .collect();
    let (across, through) = (input.across, input.through);
    // A long footprint laid over a sharply curved bone (one wrapping the
    // epicondyle) can bend the band's middle line within its own plane so
    // sharply that a brick on the inside of the bend comes out inside out.
    // Such bricks are mended by smoothing the middle line (pressed back onto
    // the bone within a footprint) and the section's normal at their
    // stations and those beside them, a round at a time, until every brick
    // is sound (constructed; bands without such bricks are laid as before).
    let perpendicular = |n: Vector3<f64>, t: &Vector3<f64>| (n - t * n.dot(t)).normalize();
    let mut centreline = centreline;
    let mut tangents = tangents;
    let mut mended = 0;
    loop {
        let widthwise: Vec<Vector3<f64>> = (0..stations)
            .map(|i| normals[i].cross(&tangents[i]).normalize())
            .collect();
        let mut band = Band {
            nodes: Vec::new(),
            elements: Vec::new(),
            rows,
            across,
            through,
            centreline: centreline.clone(),
            widths: widths.clone(),
            widthwise: widthwise.clone(),
            mended,
        };
        for k in 0..=through {
            for j in 0..=across {
                for i in 0..stations {
                    band.nodes.push(
                        centreline[i]
                            + widthwise[i] * (widths[i] * (j as f64 / across as f64 - 0.5))
                            + normals[i] * (input.thickness * k as f64 / through as f64),
                    );
                }
            }
        }
        let mut twisted = Vec::new();
        for k in 0..through {
            for j in 0..across {
                for i in 0..stations - 1 {
                    let mut corners = [0; 8];
                    for (corner, node) in corners.iter_mut().enumerate() {
                        *node = band.index(
                            i + (corner & 1),
                            j + ((corner >> 1) & 1),
                            k + ((corner >> 2) & 1),
                        );
                    }
                    if Brick::new(&corners.map(|node| band.nodes[node])).is_err() {
                        twisted.push(i);
                    }
                    let mut fibre = Vector3::zeros();
                    for corner in [0, 2, 4, 6] {
                        fibre += band.nodes[corners[corner + 1]] - band.nodes[corners[corner]];
                    }
                    band.elements.push((corners, fibre.normalize(), j));
                }
            }
        }
        if twisted.is_empty() || mended >= MENDING_ROUNDS {
            return Ok(band);
        }
        if std::env::var("LIGAMENT_DEBUG").is_ok() {
            eprintln!("mending round {mended}: twisted at stations {twisted:?}");
        }
        mended += 1;
        let mut near: Vec<usize> = twisted
            .iter()
            .flat_map(|&i| i.saturating_sub(1)..=(i + 2).min(stations - 1))
            .collect();
        near.sort_unstable();
        near.dedup();
        let line = centreline.clone();
        for &i in near.iter().filter(|&&i| i > 0 && i + 1 < stations) {
            let p = line[i] * 0.5 + (line[i - 1] + line[i + 1]) * 0.25;
            // Within a footprint the line may bridge a hollow of the bone
            // (its bound nodes then lie a little off the surface) but not
            // cut into it.
            let surface = if i <= free_first {
                Some(input.origin)
            } else if i >= free_last {
                Some(input.insertion)
            } else {
                None
            };
            centreline[i] = match surface {
                Some(bone) if bone.probe(&p).signed < 0.0 => bone.onto(&p, 0.0),
                _ => p,
            };
        }
        for (i, slot) in tangents.iter_mut().enumerate() {
            let (a, b) = (i.saturating_sub(1), (i + 1).min(stations - 1));
            *slot = (centreline[b] - centreline[a]).normalize();
        }
        let copy = normals.clone();
        for i in 0..stations {
            normals[i] = if near.contains(&i) {
                let (a, b) = (i.saturating_sub(1), (i + 1).min(stations - 1));
                perpendicular(copy[a] + copy[i] * 2.0 + copy[b], &tangents[i])
            } else {
                perpendicular(copy[i], &tangents[i])
            };
        }
    }
}

/// Checks that no brick of a body is degenerate or inside out.
fn check_bricks(
    name: &str,
    nodes: &[Vector3<f64>],
    elements: &[([usize; 8], Vector3<f64>, usize)],
) -> Result<f64, BuildError> {
    let mut volume = 0.0;
    for (index, (corners, _, _)) in elements.iter().enumerate() {
        let points = corners.map(|node| nodes[node]);
        let brick = Brick::new(&points).map_err(|error| {
            BuildError::Spec(format!("ligament `{name}`: brick {index}: {error}"))
        })?;
        volume += brick.reference_volume();
    }
    Ok(volume)
}

/// The place of `point` in a brick with these corners: the local
/// coordinates (0 to 1 inside) whose trilinear map gives the point.
fn local_in(corners: &[Vector3<f64>; 8], point: &Vector3<f64>) -> Vector3<f64> {
    let mut local = Vector3::repeat(0.5);
    for _ in 0..30 {
        let weights = trilinear_weights(&local);
        let mut mapped = Vector3::zeros();
        for (corner, weight) in corners.iter().zip(&weights) {
            mapped += corner * *weight;
        }
        let mut jacobian = Matrix3::zeros();
        let h = 1e-6;
        for axis in 0..3 {
            let mut moved = local;
            moved[axis] += h;
            let weights = trilinear_weights(&moved);
            let mut shifted = Vector3::zeros();
            for (corner, weight) in corners.iter().zip(&weights) {
                shifted += corner * *weight;
            }
            jacobian.set_column(axis, &((shifted - mapped) / h));
        }
        let Some(inverse) = jacobian.try_inverse() else {
            break;
        };
        let step = inverse * (point - mapped);
        local += step;
        if step.norm() < 1e-12 {
            break;
        }
    }
    local
}

// ---------------------------------------------------------------------------
// The build.

/// What the elbow's build hands to this one, in the atlas pose.
pub struct Context<'a> {
    pub atlas: &'a Atlas,
    pub directory: &'a Path,
    pub check: bool,
    pub humerus: &'a TriangleMesh,
    pub ulna: &'a TriangleMesh,
    pub radius: &'a TriangleMesh,
    pub bodies: [&'a str; 3],
    pub anterior: Vector3<f64>,
    pub proximal: Vector3<f64>,
    pub lateral: Vector3<f64>,
    /// The fitted axis of the joint surfaces and the hinge's value in the atlas pose.
    pub axis_point: Vector3<f64>,
    pub axis: Vector3<f64>,
    pub reference_angle: f64,
    pub radial_head: Vector3<f64>,
    /// The forearm's axis, pointing towards the elbow.
    pub forearm_axis: Vector3<f64>,
    pub head_radius: f64,
    pub anterior_origin: Vector3<f64>,
    pub tubercle: Vector3<f64>,
    pub posterior_origin: Vector3<f64>,
    pub posterior_insertion: Vector3<f64>,
    pub crest: Vector3<f64>,
    /// Where the fitted axis leaves the lateral side of the humerus.
    pub lateral_origin: Vector3<f64>,
    /// The elbow's cartilage material (its thickness is replaced).
    pub cartilage: CartilageDefinition,
}

impl Context<'_> {
    /// Where `p`, fixed to the forearm, is with the elbow at hinge angle `angle`.
    fn flexed(&self, angle: f64, p: &Vector3<f64>) -> Vector3<f64> {
        self.axis_point
            + biomech::spatial::rotation_about(&self.axis, angle - self.reference_angle)
                * (p - self.axis_point)
    }

    fn offset(
        &self,
        landmark: &Vector3<f64>,
        [anterior, distal, lateral]: [f64; 3],
    ) -> Vector3<f64> {
        landmark + (self.anterior * anterior - self.proximal * distal + self.lateral * lateral) * MM
    }
}

fn provenance(of: &str, kind: &str, noted: &Noted) -> Provenance {
    Provenance {
        of: of.into(),
        kind: kind.into(),
        source: noted.source.clone(),
        note: noted.note.clone(),
    }
}

/// A built body before its fibres are calibrated.
struct Built {
    structure: StructureDefinition,
    /// Nodes of the insertion footprint to tie into the annular ligament.
    tie_nodes: Vec<(usize, f64)>,
    lines: Vec<String>,
}

/// Builds `ligaments.json` and `ligament-build-report.md`.
pub fn build(context: &Context<'_>) -> Result<(), BuildError> {
    let directory = context.directory;
    let spec: Spec = toml::from_str(&read(&directory.join("ligament-spec.toml"))?)?;
    let [humerus_body, ulna_body, radius_body] = context.bodies;
    let near = context.radial_head;
    let reach = 70.0 * MM;
    let humerus = BoneSurface::new("humerus", context.humerus, &near, reach)?;
    let ulna = BoneSurface::new("ulna", context.ulna, &near, reach)?;
    let radius = BoneSurface::new("radius", context.radius, &near, reach)?;
    let lateral_epicondyle = context.atlas.landmark("lateral_epicondyle")?;
    let law = LawDefinition {
        c1: spec.law.c1_mpa * 1e6,
        c3: spec.law.c3_mpa * 1e6,
        c4: spec.law.c4,
        c5: spec.law.c5_mpa * 1e6,
        lambda_star: spec.law.lambda_star,
        bulk_modulus: spec.law.bulk_over_c1 * spec.law.c1_mpa * 1e6,
    };
    let through = spec.mesh.through;
    let element_length = spec.mesh.element_length_mm * MM;
    let free_clearance = spec.clearance.free_mm * MM;
    let contact_gap = spec.clearance.contact_mm * MM;
    let [cartilage_top, cartilage_bottom] = spec.cartilage.radial_head_mm.map(|v| v * MM);

    // The annular ligament first: the radial collateral ligament ends in it
    // and the lateral ulnar collateral ligament passes over it.
    let ring_spec = spec
        .structures
        .iter()
        .find(|structure| structure.place == Place::Annular)
        .ok_or_else(|| BuildError::Spec("no annular ligament is specified".into()))?;
    let ring = ring_spec
        .ring
        .as_ref()
        .ok_or_else(|| BuildError::Spec("the annular ligament needs a [ring] table".into()))?;
    let axis = context.forearm_axis.normalize();
    let centre = context.radial_head;
    // The top of the radial head: the most proximal point of the atlas
    // radius within the head's circle.
    let top = context
        .radius
        .vertices()
        .iter()
        .filter(|v| {
            let offset = *v - centre;
            (offset - axis * offset.dot(&axis)).norm() < context.head_radius + 2.0 * MM
                && offset.dot(&axis).abs() < 20.0 * MM
        })
        .map(|v| (v - centre).dot(&axis))
        .fold(f64::NEG_INFINITY, f64::max);
    if !top.is_finite() {
        return Err(BuildError::Atlas(
            "the radius has no head about the forearm's axis".into(),
        ));
    }
    let ring_top = top - ring.top_below_head_mm * MM;
    let height = ring.height_mm * MM;
    // The radial notch: towards the ulna from the axis at the ring's middle.
    let middle = centre + axis * (ring_top - 0.5 * height);
    let towards = ulna.tree.closest_point(&middle).point - middle;
    let first = (towards - axis * towards.dot(&axis)).normalize();
    let second = axis.cross(&first);
    let gap = ring.notch_arc_deg.to_radians();
    let (around, up) = (ring.around, ring.up);
    let angles: Vec<f64> = (0..=around)
        .map(|m| 0.5 * gap + (2.0 * PI - gap) * m as f64 / around as f64)
        .collect();
    let heights: Vec<f64> = (0..=up)
        .map(|l| ring_top - height * l as f64 / up as f64)
        .collect();
    let direction = |angle: f64| first * angle.cos() + second * angle.sin();
    // The bone's radius along each ray from the axis.
    let mut bone_radius = vec![vec![0.0; up + 1]; around + 1];
    for (m, &angle) in angles.iter().enumerate() {
        for (l, &h) in heights.iter().enumerate() {
            let at = |r: f64| centre + axis * h + direction(angle) * r;
            let (mut within, mut beyond) = (1.0 * MM, 1.0 * MM);
            // Own-mesh stage 3: a head whose fovea is deeper than the
            // atlas's (the mean radius) leaves the ray's start above the
            // dish at the ring's top; the ray then starts where it first
            // enters the bone.
            while !radius.inside.inside(&at(within)) && within < 25.0 * MM {
                within += 0.25 * MM;
            }
            beyond = beyond.max(within);
            if !radius.inside.inside(&at(within)) {
                return Err(BuildError::Atlas(format!(
                    "the forearm's axis is not inside the radius {:.1} mm along it",
                    mm(h)
                )));
            }
            while radius.inside.inside(&at(beyond)) && beyond < 25.0 * MM {
                within = beyond;
                beyond += 0.25 * MM;
            }
            for _ in 0..40 {
                let half = 0.5 * (within + beyond);
                if radius.inside.inside(&at(half)) {
                    within = half;
                } else {
                    beyond = half;
                }
            }
            bone_radius[m][l] = 0.5 * (within + beyond);
        }
    }
    // The atlas surface is faceted; the ring follows it smoothed (chosen).
    for _ in 0..2 {
        let copy = bone_radius.clone();
        for (m, row) in bone_radius.iter_mut().enumerate() {
            for (l, value) in row.iter_mut().enumerate() {
                let mut sum = 0.0;
                let mut weight = 0.0;
                for (dm, dl, w) in [
                    (0i64, 0i64, 4.0),
                    (-1, 0, 1.0),
                    (1, 0, 1.0),
                    (0, -1, 1.0),
                    (0, 1, 1.0),
                ] {
                    let (mm_, ll) = (m as i64 + dm, l as i64 + dl);
                    if mm_ >= 0 && mm_ <= around as i64 && ll >= 0 && ll <= up as i64 {
                        sum += copy[mm_ as usize][ll as usize] * w;
                        weight += w;
                    }
                }
                *value = sum / weight;
            }
        }
    }
    let cartilage =
        |l: usize| cartilage_top + (cartilage_bottom - cartilage_top) * l as f64 / up as f64;
    // The ring's inner face must start clear of its contact with the radius
    // as the element reads the radius (its distance grid), or the element
    // drops the point from the contact: laid along rays on the faceted atlas
    // surface and smoothed, most of the face started a few hundredths of a
    // millimetre inside it (round 1: 38 of 259 points took part). Each ray is
    // lengthened until the face is the cartilage and a margin outside the
    // grid's surface.
    let pushed = {
        let inner: Vec<Vector3<f64>> = (0..=around)
            .flat_map(|m| {
                let bone_radius = &bone_radius;
                let heights = &heights;
                let angles = &angles;
                (0..=up).map(move |l| {
                    centre + axis * heights[l] + direction(angles[m]) * (bone_radius[m][l])
                })
            })
            .collect();
        let grid = element_grid(context.radius, &inner)?;
        let mut largest: f64 = 0.0;
        for (m, &angle) in angles.iter().enumerate() {
            for (l, &h) in heights.iter().enumerate() {
                for _ in 0..4 {
                    let at =
                        centre + axis * h + direction(angle) * (bone_radius[m][l] + cartilage(l));
                    let Some((value, _, _)) = smooth_interpolant(&grid, &at) else {
                        break;
                    };
                    let short = cartilage(l) + RING_CLEAR - value;
                    if short <= 0.0 {
                        break;
                    }
                    bone_radius[m][l] += short;
                    largest = largest.max(short);
                }
            }
        }
        largest
    };
    let ring_thickness = ring_spec.thickness_mm * MM;
    let ring_index = |m: usize, l: usize, k: usize| (l * (through + 1) + k) * (around + 1) + m;
    let mut ring_nodes = vec![Vector3::zeros(); (around + 1) * (up + 1) * (through + 1)];
    for m in 0..=around {
        for l in 0..=up {
            for k in 0..=through {
                let r =
                    bone_radius[m][l] + cartilage(l) + ring_thickness * k as f64 / through as f64;
                ring_nodes[ring_index(m, l, k)] =
                    centre + axis * heights[l] + direction(angles[m]) * r;
            }
        }
    }
    let mut ring_elements = Vec::new();
    for l in 0..up {
        for k in 0..through {
            for m in 0..around {
                let mut corners = [0; 8];
                for (corner, node) in corners.iter_mut().enumerate() {
                    *node = ring_index(
                        m + (corner & 1),
                        l + ((corner >> 2) & 1),
                        k + ((corner >> 1) & 1),
                    );
                }
                let mut fibre = Vector3::zeros();
                for corner in [0, 2, 4, 6] {
                    fibre += ring_nodes[corners[corner + 1]] - ring_nodes[corners[corner]];
                }
                ring_elements.push((corners, fibre.normalize(), 0));
            }
        }
    }
    let ring_volume = check_bricks(&ring_spec.name, &ring_nodes, &ring_elements)?;
    let outer = RingSurface {
        centre,
        axis,
        first,
        second,
        angles: angles.clone(),
        heights: heights.clone(),
        outer: (0..=around)
            .map(|m| {
                (0..=up)
                    .map(|l| bone_radius[m][l] + cartilage(l) + ring_thickness)
                    .collect()
            })
            .collect(),
    };
    // Bound: the two ends over the notch's margins, and the posterior end
    // further along the ulna by the stated length.
    let arc_step = (2.0 * PI - gap) / around as f64 * (context.head_radius + ring_thickness);
    let posterior_rows = (ring.posterior_attachment_mm * MM / arc_step).round() as usize;
    let posterior_end_is_last = direction(angles[around]).dot(&context.anterior) < 0.0;
    let mut ring_bound = Vec::new();
    for m in 0..=around {
        let from_first = m;
        let from_last = around - m;
        let bound = if posterior_end_is_last {
            from_first == 0 || from_last <= posterior_rows
        } else {
            from_last == 0 || from_first <= posterior_rows
        };
        if bound {
            for l in 0..=up {
                for k in 0..=through {
                    ring_bound.push(BoundDefinition {
                        node: ring_index(m, l, k),
                        body: ulna_body.into(),
                    });
                }
            }
        }
    }
    let bound_set: std::collections::BTreeSet<usize> = ring_bound.iter().map(|b| b.node).collect();
    let height_step = height / up as f64;
    let mut ring_contacts = Vec::new();
    for l in 0..=up {
        let mut nodes = Vec::new();
        let mut areas = Vec::new();
        for m in 0..=around {
            let node = ring_index(m, l, 0);
            if bound_set.contains(&node) {
                continue;
            }
            let end = |i: usize, n: usize| if i == 0 || i == n { 0.5 } else { 1.0 };
            nodes.push(node);
            areas.push(round(arc_step * height_step * end(m, around) * end(l, up)));
        }
        ring_contacts.push(ContactDefinition {
            obstacle: "radius".into(),
            nodes,
            areas,
            offset: round(-(cartilage(l) - 0.02 * MM)),
        });
    }
    let ring_free_length = (2.0 * PI - gap) * (context.head_radius + 0.5 * ring_thickness);

    // The proximal radio-ulnar joint: the head's cartilage surface, a
    // cylinder of the head's radius and its cartilage, against the notch,
    // which covers the measured arc centred on the direction of the ulna and
    // the levels of the ring's rows where the atlas head is within the
    // stated margin of its full radius (above and below them the head
    // rounds off into its rim and its neck).
    let pruj = &spec.radioulnar;
    let head_surface = context.head_radius + pruj.head_cartilage_mm * MM;
    let half_arc = 0.5 * gap;
    let full: Vec<f64> = heights
        .iter()
        .enumerate()
        .filter(|(l, _)| {
            let mean =
                bone_radius.iter().map(|row| row[*l]).sum::<f64>() / bone_radius.len() as f64;
            mean >= context.head_radius - pruj.head_margin_mm * MM
        })
        .map(|(_, &h)| h)
        .collect();
    let notch_low = full.iter().copied().fold(f64::INFINITY, f64::min);
    let notch_high = full.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if !notch_low.is_finite() || notch_high - notch_low <= 2.0 * MM {
        return Err(BuildError::Atlas(
            "the atlas radial head has no side wall at its full radius".into(),
        ));
    }
    let radioulnar = RadioulnarDefinition {
        slides: [list(&first), list(&second)],
        slide_range: round(pruj.slide_mm * MM),
        axis_point: list(&centre),
        axis: list(&axis),
        radius: round(head_surface),
        notch_along: [round(notch_low), round(notch_high)],
        notch_angles: [round(-half_arc), round(half_arc)],
        zero_direction: list(&first),
        notch_grid: pruj.notch_grid,
        clearance: round(pruj.clearance_mm * MM),
        cartilage: CartilageDefinition {
            thickness: round((pruj.head_cartilage_mm + pruj.notch_cartilage_mm) * MM),
            ..context.cartilage.clone()
        },
        provenance: vec![
            provenance("cartilage", "measured", &pruj.cartilage),
            provenance(
                "notch arc",
                "measured",
                &Noted {
                    source: ring.notch.source.clone(),
                    note: ring.notch.note.clone(),
                },
            ),
            Provenance {
                of: "joint".into(),
                kind: "constructed".into(),
                source: String::new(),
                note: pruj.note.clone(),
            },
        ],
    };
    let radioulnar_line = format!(
        "**proximal radio-ulnar joint** (used only with the radius freed on the ulna) — the head's cartilage surface a cylinder of {:.2} mm radius about the forearm's axis (the atlas head's {:.2} mm and {:.2} mm of cartilage), the notch covering {:.1}° of it from {:.1} to {:.1} mm along the axis from the head's centre ({:.1} mm high, where the atlas head is within {:.1} mm of its full radius), the two cartilages {:.2} mm together, {:.2} mm apart in the atlas pose; the radius may slide {:.0} mm either way square to the axis.",
        mm(head_surface),
        mm(context.head_radius),
        pruj.head_cartilage_mm,
        ring.notch_arc_deg,
        mm(notch_low),
        mm(notch_high),
        mm(notch_high - notch_low),
        pruj.head_margin_mm,
        pruj.head_cartilage_mm + pruj.notch_cartilage_mm,
        pruj.clearance_mm,
        pruj.slide_mm
    );

    let mut built: Vec<Built> = Vec::new();
    let mut ring_lines = Vec::new();
    ring_lines.push(format!(
        "**{}** — a ring of {:.0}° about the forearm's axis, open over {:.1}° at the radial notch, {:.1} mm high from {:.1} mm below the top of the radial head, {:.2} mm thick, its inner face {:.2} to {:.2} mm (cartilage) off the atlas radius, whose radius under it is {:.1} to {:.1} mm; {} × {} × {} bricks, volume {:.0} mm³; bound to the ulna over both ends and {} more segments ({:.1} mm) at the posterior end.",
        ring_spec.name,
        (360.0 - ring.notch_arc_deg),
        ring.notch_arc_deg,
        ring.height_mm,
        ring.top_below_head_mm,
        ring_spec.thickness_mm,
        mm(cartilage_top),
        mm(cartilage_bottom),
        mm(bone_radius.iter().flatten().copied().fold(f64::INFINITY, f64::min)),
        mm(bone_radius.iter().flatten().copied().fold(f64::NEG_INFINITY, f64::max)),
        around,
        up,
        through,
        ring_volume * 1e9,
        posterior_rows,
        mm(posterior_rows as f64 * arc_step)
    ));
    ring_lines.push(format!(
        "{}: the inner face laid up to {:.2} mm further out along its rays than the smoothed atlas radius gives, so that it starts {:.2} mm clear of its contact as the element's distance grid reads the radius.",
        ring_spec.name,
        mm(pushed),
        mm(RING_CLEAR + 0.02 * MM)
    ));
    let ring_definition = StructureDefinition {
        name: ring_spec.name.clone(),
        nodes: ring_nodes.iter().map(list).collect(),
        elements: ring_elements
            .iter()
            .map(|(nodes, fibre, band)| ElementDefinition {
                nodes: *nodes,
                fibre: list(fibre),
                band: *band,
            })
            .collect(),
        bands: vec![BandDefinition {
            name: "ring".into(),
            reference_stretch: 1.0,
        }],
        fibre_scale: 1.0,
        stiffness_target: ring_spec.stiffness_n_per_mm * 1e3,
        bound: ring_bound,
        contacts: if ring_spec.contact {
            ring_contacts
        } else {
            Vec::new()
        },
        footprint_centres: [ring_index(0, up / 2, 0), ring_index(around, up / 2, 0)],
        footprint_bodies: [ulna_body.into(), ulna_body.into()],
        sections: Vec::new(),
        facts: StructureFacts {
            centre_distance: 0.0,
            centre_distance_at_90: 0.0,
            free_length: round(ring_free_length),
            widths: [round(height); 3],
            thickness: round(ring_thickness),
            middle_section: round(height * ring_thickness),
            volume: round(ring_volume),
            free_volume: round(ring_volume),
            footprint_areas: [0.0, 0.0],
            divisions: [around, up, through],
        },
        matrix: None,
        fabric: None,
        provenance: vec![
            provenance("height", "chosen", &ring.height),
            provenance("opening over the radial notch", "measured", &ring.notch),
            provenance("attachments", "constructed", &ring.attachments),
            provenance("thickness", "measured", &ring_spec.thickness),
            provenance(
                "cartilage under the inner face",
                "constructed",
                &Noted {
                    source: spec.cartilage.source.clone(),
                    note: spec.cartilage.note.clone(),
                },
            ),
            provenance("stiffness", "calibrated", &ring_spec.stiffness),
            provenance("reference stretch", "chosen", &ring_spec.reference_note),
        ],
    };
    built.push(Built {
        structure: ring_definition,
        tie_nodes: Vec::new(),
        lines: ring_lines,
    });

    // The bands.
    let mut lucl_insertion_level: Option<f64> = None;
    for structure in &spec.structures {
        if structure.place == Place::Annular {
            continue;
        }
        let (controls, origin_surface, insertion_surface, obstacles, insertion_body): Laying<'_> =
            match structure.place {
                Place::AnteriorBundle => (
                    vec![context.anterior_origin, context.tubercle],
                    &humerus,
                    &ulna,
                    vec![(&humerus, free_clearance), (&ulna, free_clearance)],
                    ulna_body,
                ),
                Place::PosteriorBundle => (
                    vec![
                        context.posterior_origin,
                        // The line model's insertion lies at the edge of the
                        // trochlear notch, where the atlas surface turns from
                        // the olecranon's medial face to the joint; the band's
                        // footprint is laid on the medial face, at the nearest
                        // point of the ulna to a point the stated distance
                        // medial of it (constructed).
                        ulna.onto(
                            &(context.posterior_insertion
                                - context.lateral * (structure.insertion_medial_mm * MM)),
                            0.0,
                        ),
                    ],
                    &humerus,
                    &ulna,
                    vec![(&humerus, free_clearance), (&ulna, free_clearance)],
                    ulna_body,
                ),
                Place::RadialCollateral => {
                    let offsets = structure.origin.as_ref().ok_or_else(|| {
                        BuildError::Spec(format!("`{}` needs an origin offset", structure.name))
                    })?;
                    let origin = if structure.origin_on_axis {
                        humerus.onto(&context.lateral_origin, 0.0)
                    } else {
                        humerus.onto(
                            &context
                                .offset(&lateral_epicondyle, offsets.anterior_distal_lateral_mm),
                            0.0,
                        )
                    };
                    // It ends on the annular ligament's lateral face, a third of
                    // the ring's height below its top (chosen).
                    let sideways =
                        (context.lateral - axis * context.lateral.dot(&axis)).normalize();
                    let at =
                        centre + axis * (ring_top - height / 3.0) + sideways * context.head_radius;
                    let insertion = outer.onto(&at, 0.0);
                    (
                        vec![origin, insertion],
                        &humerus,
                        &outer,
                        vec![(&humerus, free_clearance), (&outer, 0.0)],
                        ring_spec.name.as_str(),
                    )
                }
                Place::LateralUlnar => {
                    let offsets = structure.origin.as_ref().ok_or_else(|| {
                        BuildError::Spec(format!("`{}` needs an origin offset", structure.name))
                    })?;
                    let end = structure.insertion.as_ref().ok_or_else(|| {
                        BuildError::Spec(format!("`{}` needs an insertion offset", structure.name))
                    })?;
                    let origin = if structure.origin_on_axis {
                        humerus.onto(&context.lateral_origin, 0.0)
                    } else {
                        humerus.onto(
                            &context
                                .offset(&lateral_epicondyle, offsets.anterior_distal_lateral_mm),
                            0.0,
                        )
                    };
                    let crest = match structure.insertion_below_joint_line_mm {
                        // The supinator crest at the measured level below
                        // the radiocapitellar joint line (the top of the
                        // radial head): the most lateral point of the atlas
                        // ulna's section there.
                        Some(below) => {
                            let level = top - below * MM;
                            let sideways =
                                (context.lateral - axis * context.lateral.dot(&axis)).normalize();
                            context
                                .ulna
                                .vertices()
                                .iter()
                                .filter(|v| ((*v - centre).dot(&axis) - level).abs() < 1.5 * MM)
                                .max_by(|a, b| {
                                    (*a - centre)
                                        .dot(&sideways)
                                        .total_cmp(&(*b - centre).dot(&sideways))
                                })
                                .copied()
                                .ok_or_else(|| {
                                    BuildError::Atlas(format!(
                                        "the atlas ulna has no section {below} mm below the radial head"
                                    ))
                                })?
                        }
                        None => context.crest,
                    };
                    let insertion =
                        ulna.onto(&context.offset(&crest, end.anterior_distal_lateral_mm), 0.0);
                    lucl_insertion_level = Some((top - (insertion - centre).dot(&axis)) / MM);
                    // Behind the radial head, over the annular ligament.
                    let behind = -context.anterior + context.lateral;
                    let behind = (behind - axis * behind.dot(&axis)).normalize();
                    // The band is laid off the radius by the annular ligament's
                    // thickness and the cartilage (the ring itself has edges
                    // the band would catch on; the smoothed bone has none).
                    let over_ring =
                        ring_thickness + 0.5 * (cartilage_top + cartilage_bottom) + 0.2 * MM;
                    let via = radius.onto(
                        &(centre
                            + axis * (ring_top - 0.5 * height)
                            + behind * (2.0 * context.head_radius)),
                        over_ring,
                    );
                    (
                        vec![origin, via, insertion],
                        &humerus,
                        &ulna,
                        // Laid through the point over the ring, the band is
                        // pushed off nothing else (the radius lies beside its
                        // insertion, and pushing the band off it there bends
                        // the band back on itself); contact keeps it off the
                        // radius when it moves.
                        vec![(&humerus, free_clearance)],
                        ulna_body,
                    )
                }
                Place::Annular => continue,
            };
        let widths = structure.widths_mm.map(|w| w * MM);
        let footprints = [
            structure.footprints_mm2[0] * MM * MM / widths[0],
            structure.footprints_mm2[1] * MM * MM / widths[2],
        ];
        let band = sweep(&BandInput {
            controls: controls.clone(),
            origin: origin_surface,
            insertion: insertion_surface,
            obstacles,
            footprints,
            insertion_beyond: structure.insertion_beyond,
            landing: (structure.place == Place::LateralUlnar).then_some(0.0),
            widths,
            thickness: structure.thickness_mm * MM,
            across: structure.across,
            through,
            element_length,
        })?;
        if std::env::var("LIGAMENT_DEBUG").is_ok() {
            for (i, p) in band.centreline.iter().enumerate() {
                let n = band.widthwise[i];
                eprintln!(
                    "{} {i}: ({:.2}, {:.2}, {:.2}) mm, width dir ({:.2}, {:.2}, {:.2}), width {:.2}",
                    structure.name, mm(p.x), mm(p.y), mm(p.z), n.x, n.y, n.z, mm(band.widths[i])
                );
            }
        }
        let volume = check_bricks(&structure.name, &band.nodes, &band.elements)?;
        let (free_start, free_middle, free_end) = band.free_rows();
        let stations = band.stations();
        let free_volume: f64 = band
            .elements
            .iter()
            .filter(|(corners, _, _)| {
                let i = corners[0] % stations;
                i >= free_start && i < free_end
            })
            .map(|(corners, _, _)| {
                Brick::new(&corners.map(|node| band.nodes[node]))
                    .map(|brick| brick.reference_volume())
                    .unwrap_or(0.0)
            })
            .sum();
        let free_length = arc_length(&band.centreline[free_start..=free_end]);
        // Footprint centres on the deep face, in the middle of the width.
        let middle_column = band.across / 2;
        let origin_row = band.rows[0] / 2;
        let insertion_row = band.rows[0] + band.rows[1] + band.rows[2] / 2;
        let origin_centre = band.index(origin_row, middle_column, 0);
        let insertion_centre = band.index(insertion_row, middle_column, 0);
        let centre_distance = (band.nodes[insertion_centre] - band.nodes[origin_centre]).norm();
        let centre_at_90 = (context.flexed(90.0_f64.to_radians(), &band.nodes[insertion_centre])
            - band.nodes[origin_centre])
            .norm();
        let width_at = |i: usize| {
            (band.nodes[band.index(i, band.across, 0)] - band.nodes[band.index(i, 0, 0)]).norm()
        };
        // Bound: the deep face over each footprint and the two end caps.
        let mut bound = Vec::new();
        let mut tie_nodes = Vec::new();
        let ends_in_ring = structure.place == Place::RadialCollateral;
        for k in 0..=band.through {
            for j in 0..=band.across {
                for i in 0..stations {
                    let node = band.index(i, j, k);
                    let at_origin = i == 0 || (k == 0 && i <= free_start);
                    let at_insertion = i == stations - 1 || (k == 0 && i >= free_end);
                    if at_origin {
                        bound.push(BoundDefinition {
                            node,
                            body: humerus_body.into(),
                        });
                    } else if at_insertion && ends_in_ring {
                        if k == 0 {
                            let step_along = (band.centreline[i.min(stations - 2) + 1]
                                - band.centreline[i.min(stations - 2)])
                            .norm();
                            let edge =
                                |n: usize, last: usize| if n == 0 || n == last { 0.5 } else { 1.0 };
                            tie_nodes.push((
                                node,
                                band.widths[i] / band.across as f64
                                    * step_along
                                    * edge(j, band.across)
                                    * if i == free_end || i == stations - 1 {
                                        0.5
                                    } else {
                                        1.0
                                    },
                            ));
                        }
                    } else if at_insertion {
                        bound.push(BoundDefinition {
                            node,
                            body: insertion_body.into(),
                        });
                    }
                }
            }
        }
        // Where the band passes over the annular ligament it is fused with it
        // (the lateral ulnar collateral ligament): its deep face there is
        // tied to the ring's material.
        if structure.fused_to_ring {
            for i in free_start + 1..free_end {
                for j in 0..=band.across {
                    let node = band.index(i, j, 0);
                    let p = band.nodes[node];
                    let offset = p - centre;
                    let along = offset.dot(&axis);
                    let found = outer.probe(&p);
                    let within = along <= ring_top && along >= ring_top - height;
                    if within && found.signed.abs() < FUSE_REACH {
                        let step = (band.centreline[i + 1] - band.centreline[i - 1]).norm() * 0.5;
                        let edge = if j == 0 || j == band.across { 0.5 } else { 1.0 };
                        tie_nodes.push((node, band.widths[i] / band.across as f64 * step * edge));
                    }
                }
            }
        }
        // Contact: the deep face of the free span is kept out of the bones
        // it passes.
        let mut contacts = Vec::new();
        if structure.contact {
            let bones: Vec<&str> = match structure.place {
                Place::AnteriorBundle | Place::PosteriorBundle => vec!["humerus", "ulna"],
                Place::RadialCollateral => vec!["humerus"],
                Place::LateralUlnar => vec!["humerus", "radius", "ulna"],
                Place::Annular => Vec::new(),
            };
            let mut nodes = Vec::new();
            let mut areas = Vec::new();
            for i in free_start + 1..free_end {
                for j in 0..=band.across {
                    let step = (band.centreline[i + 1] - band.centreline[i - 1]).norm() * 0.5;
                    let edge = if j == 0 || j == band.across { 0.5 } else { 1.0 };
                    nodes.push(band.index(i, j, 0));
                    areas.push(round(band.widths[i] / band.across as f64 * step * edge));
                }
            }
            for bone in bones {
                // Over the radial head the band lies on the annular
                // ligament, which the contact stands for by keeping it a
                // ring's thickness and the cartilage further out.
                let offset = if bone == "radius" {
                    -(contact_gap + ring_thickness + 0.5 * (cartilage_top + cartilage_bottom))
                } else {
                    -contact_gap
                };
                let surface: &BoneSurface = match bone {
                    "humerus" => &humerus,
                    "ulna" => &ulna,
                    _ => &radius,
                };
                // Only nodes that start clear of the obstacle take part: a
                // node the sweep left closer would be thrown out at the
                // first solve.
                let (mut kept, mut kept_areas) = (Vec::new(), Vec::new());
                for (&node, &area) in nodes.iter().zip(&areas) {
                    if surface.probe(&band.nodes[node]).signed > -offset {
                        kept.push(node);
                        kept_areas.push(area);
                    }
                }
                if !kept.is_empty() {
                    contacts.push(ContactDefinition {
                        obstacle: bone.into(),
                        nodes: kept,
                        areas: kept_areas,
                        offset: round(offset),
                    });
                }
            }
        }
        // Reference stretch, column by column across the width. A column's
        // length at hinge angle θ is the distance between the middles of its
        // ends at the edges of the free span, the insertion's end turning
        // with the forearm about the fitted axis (round the radial head for
        // the band that passes behind it).
        let middle_layer = band.through / 2;
        let column_ends = |j: usize| {
            let at = |i: usize| {
                (band.nodes[band.index(i, j, middle_layer)]
                    + band.nodes[band.index(i, j + 1, middle_layer)])
                    * 0.5
            };
            (at(free_start), at(free_end))
        };
        let wrap_ball =
            context.head_radius + ring_thickness + 0.5 * (cartilage_top + cartilage_bottom);
        let column_length = |j: usize, degrees: f64| {
            let (from, to) = column_ends(j);
            if structure.place == Place::LateralUlnar {
                wrapped_length(context, &from, &to, degrees.to_radians(), wrap_ball)
            } else {
                (context.flexed(degrees.to_radians(), &to) - from).norm()
            }
        };
        let atlas_degrees = context.reference_angle.to_degrees();
        // Which edge of the band is anterior, at the free span's middle.
        let front_is_last = band.widthwise[free_middle].dot(&context.anterior) > 0.0;
        let toward_front = |j: usize| {
            let f = (j as f64 + 0.5) / band.across as f64;
            if front_is_last {
                f
            } else {
                1.0 - f
            }
        };
        let mut column_notes = Vec::new();
        let bands: Vec<BandDefinition> = (0..band.across)
            .map(|j| {
                let zero_load = match structure.reference {
                    Reference::TautAcross {
                        anterior_deg,
                        posterior_deg,
                    } => {
                        let angle =
                            posterior_deg + (anterior_deg - posterior_deg) * toward_front(j);
                        column_length(j, angle)
                    }
                    Reference::SlackArc { arc_deg } => {
                        let mut longest = f64::NEG_INFINITY;
                        let mut angle = arc_deg[0];
                        while angle <= arc_deg[1] + 1e-9 {
                            longest = longest.max(column_length(j, angle));
                            angle += 1.0;
                        }
                        longest
                    }
                    Reference::AtlasPose | Reference::TautAlongPath => {
                        column_length(j, atlas_degrees)
                    }
                };
                // The same measure in the atlas pose, so that the column's
                // strain at an angle is its chord's (the arc of a band laid
                // round a bone and the chord of its ends differ, and only
                // their ratio between poses is wanted).
                let atlas = column_length(j, atlas_degrees);
                let strains: Vec<String> = [0.0, 30.0, 60.0, 90.0, 120.0]
                    .iter()
                    .map(|angle| {
                        format!(
                            "{:+.1}",
                            100.0 * (column_length(j, *angle) / zero_load - 1.0)
                        )
                    })
                    .collect();
                column_notes.push(format!(
                    "column {j} ({:.0} % of the way to the anterior edge): {} % at 0/30/60/90/120°",
                    100.0 * toward_front(j),
                    strains.join(" / ")
                ));
                // The column as laid, along the middle of its thickness.
                let laid: f64 = (free_start..free_end)
                    .map(|i| {
                        let at = |i: usize| {
                            (band.nodes[band.index(i, j, middle_layer)]
                                + band.nodes[band.index(i, j + 1, middle_layer)])
                                * 0.5
                        };
                        (at(i + 1) - at(i)).norm()
                    })
                    .sum();
                let reference_stretch = if structure.reference == Reference::TautAlongPath {
                    laid / zero_load
                } else {
                    atlas / zero_load
                };
                if structure.place == Place::LateralUlnar {
                    column_notes.push(format!(
                        "column {j} laid {:.1} mm long, its taut path in the atlas pose {:.1} mm",
                        mm(laid),
                        mm(atlas)
                    ));
                }
                BandDefinition {
                    name: format!("column {j}"),
                    reference_stretch: round(reference_stretch),
                }
            })
            .collect();
        let element_band: Vec<usize> = band.elements.iter().map(|(_, _, j)| *j).collect();
        let sections: Vec<Vec<usize>> = (0..stations - 1)
            .map(|i| {
                band.elements
                    .iter()
                    .enumerate()
                    .filter(|(_, (corners, _, _))| corners[0] % stations == i)
                    .map(|(index, _)| index)
                    .collect()
            })
            .collect();
        let facts = StructureFacts {
            centre_distance: round(centre_distance),
            centre_distance_at_90: round(centre_at_90),
            free_length: round(free_length),
            widths: [
                round(width_at(free_start)),
                round(width_at(free_middle)),
                round(width_at(free_end)),
            ],
            thickness: round(structure.thickness_mm * MM),
            middle_section: round(width_at(free_middle) * structure.thickness_mm * MM),
            volume: round(volume),
            free_volume: round(free_volume),
            footprint_areas: [
                round(footprints[0] * widths[0]),
                round(footprints[1] * widths[2]),
            ],
            divisions: [stations - 1, band.across, band.through],
        };
        let mut lines = vec![format!(
            "**{}** — {} × {} × {} bricks ({:.2} × {:.2} mm across and through, about {:.2} mm along); footprint centres {:.1} mm apart in the atlas pose and {:.1} mm at 90°; free span {:.1} mm along its middle; width {:.1} / {:.1} / {:.1} mm at the origin, middle and insertion of the free span; thickness {:.2} mm; middle cross-section {:.1} mm²; volume {:.0} mm³ ({:.0} mm³ free); footprints {:.1} and {:.1} mm² ({:.1} and {:.1} mm long); reference stretch {}.",
            structure.name,
            stations - 1,
            band.across,
            band.through,
            structure.widths_mm[1] / band.across as f64,
            structure.thickness_mm / band.through as f64,
            mm(arc_length(&band.centreline)) / (stations - 1) as f64,
            mm(centre_distance),
            mm(centre_at_90),
            mm(free_length),
            mm(facts.widths[0]),
            mm(facts.widths[1]),
            mm(facts.widths[2]),
            structure.thickness_mm,
            facts.middle_section * 1e6,
            volume * 1e9,
            free_volume * 1e9,
            structure.footprints_mm2[0],
            structure.footprints_mm2[1],
            mm(footprints[0]),
            mm(footprints[1]),
            bands
                .iter()
                .map(|band| format!("{:.3}", band.reference_stretch))
                .collect::<Vec<_>>()
                .join(", ")
        )];
        if band.mended > 0 {
            lines.push(format!(
                "{}: {} rounds of smoothing the middle line and the section's normal where bricks came out inside out over the curved bone (the footprint may then bridge a hollow of the bone, not cut into it).",
                structure.name, band.mended
            ));
        }
        lines.push(format!(
            "{}: strain of each column's chord over its stress-free length, the forearm turning about the fitted axis: {}.",
            structure.name,
            column_notes.join("; ")
        ));
        if structure.place == Place::RadialCollateral {
            let origin = band.nodes[origin_centre] - lateral_epicondyle;
            lines.push(format!(
                "{}: the origin footprint's centre lies {:.1} mm anterior, {:.1} mm distal and {:.1} mm lateral of the atlas lateral epicondyle (bernholt2020: 6.6 mm anterior, 5.6 mm distal, 1.6 mm medial).",
                structure.name,
                mm(origin.dot(&context.anterior)),
                -mm(origin.dot(&context.proximal)),
                mm(origin.dot(&context.lateral)),
            ));
        }
        if structure.place == Place::LateralUlnar {
            if let Some(level) = lucl_insertion_level {
                // Where the band starts relative to the lateral epicondyle,
                // and how far its insertion lies below the joint line.
                let origin = band.nodes[origin_centre] - lateral_epicondyle;
                lines.push(format!(
                    "{}: the insertion footprint's centre lies {:.1} mm below the radiocapitellar joint line (the top of the atlas radial head) along the forearm's axis (bernholt2020: 24.4 mm, the tubercle 26.8 mm); the origin footprint's centre lies {:.1} mm anterior, {:.1} mm distal and {:.1} mm lateral of the atlas lateral epicondyle (bernholt2020: 7.1 mm anterior, 9.8 mm distal, 2.4 mm medial); the band's middle line is {:.1} mm long from footprint centre to footprint centre (noriego2023: 44.1 / 48.5 / 46.8 mm at 0 / 90 / 130°).",
                    structure.name,
                    level,
                    mm(origin.dot(&context.anterior)),
                    -mm(origin.dot(&context.proximal)),
                    mm(origin.dot(&context.lateral)),
                    mm(arc_length(&band.centreline[origin_row..=insertion_row]))
                ));
            }
        }
        if structure.place == Place::AnteriorBundle {
            // Which origin edge runs to which part of the insertion.
            let edge = |j: usize, i: usize| band.nodes[band.index(i, j, 0)];
            let start_last = edge(band.across, free_start) - edge(0, free_start);
            let end_last = edge(band.across, free_end) - edge(0, free_end);
            lines.push(format!(
                "{}: the band's width turns by {:.0}° along the free span; the edge whose origin lies {} ends on the {} part of the insertion (miyake2012 reports lateral origins to the anterior part).",
                structure.name,
                start_last.angle(&end_last).to_degrees(),
                if start_last.dot(&context.lateral) > 0.0 { "more lateral" } else { "more medial" },
                if end_last.dot(&context.anterior) > 0.0 { "anterior" } else { "posterior" }
            ));
        }
        let mut sources = vec![
            provenance("widths", "measured", &structure.widths),
            provenance("thickness", "measured", &structure.thickness),
            provenance("footprint areas", "measured", &structure.footprints),
            provenance("stiffness", "calibrated", &structure.stiffness),
            provenance(
                "reference stretch",
                "constructed",
                &structure.reference_note,
            ),
        ];
        if let Some(offsets) = &structure.origin {
            sources.push(provenance(
                "origin",
                "measured",
                &Noted {
                    source: offsets.source.clone(),
                    note: offsets.note.clone(),
                },
            ));
        }
        if let Some(offsets) = &structure.insertion {
            sources.push(provenance(
                "insertion",
                "measured",
                &Noted {
                    source: offsets.source.clone(),
                    note: offsets.note.clone(),
                },
            ));
        }
        built.push(Built {
            structure: StructureDefinition {
                name: structure.name.clone(),
                nodes: band.nodes.iter().map(list).collect(),
                elements: band
                    .elements
                    .iter()
                    .zip(&element_band)
                    .map(|((nodes, fibre, _), band)| ElementDefinition {
                        nodes: *nodes,
                        fibre: list(fibre),
                        band: *band,
                    })
                    .collect(),
                bands,
                fibre_scale: 1.0,
                stiffness_target: structure.stiffness_n_per_mm * 1e3,
                bound,
                contacts,
                footprint_centres: [origin_centre, insertion_centre],
                footprint_bodies: [humerus_body.into(), insertion_body.into()],
                sections,
                facts,
                matrix: None,
                fabric: None,
                provenance: sources,
            },
            tie_nodes,
            lines,
        });
    }

    // The capsule, its meridians ending on the ulna or tied into the
    // annular ligament's top edge.
    let ring_top: Vec<Vector3<f64>> = {
        let order: Vec<usize> = if posterior_end_is_last {
            (0..=around).collect()
        } else {
            (0..=around).rev().collect()
        };
        order
            .into_iter()
            .map(|m| ring_nodes[ring_index(m, 0, through / 2)])
            .collect()
    };
    let sheets = capsule::build(
        &spec.capsule,
        spec.law.c5_mpa,
        context,
        &capsule::Bones {
            humerus: &humerus,
            ulna: &ulna,
            radius: &radius,
            ring_top,
            medial_epicondyle: context.atlas.landmark("medial_epicondyle")?,
            lateral_epicondyle,
            olecranon_tip: context.atlas.landmark("olecranon_tip")?,
            trochlea_centre: context.atlas.landmark("trochlea_centre")?,
            bodies: context.bodies,
            under: ["mcl_anterior_bundle", "mcl_posterior_bundle"].map(|name| {
                built
                    .iter()
                    .find(|item| item.structure.name == name)
                    .map(|item| {
                        item.structure
                            .footprint_centres
                            .map(|node| vector(&item.structure.nodes[node]))
                    })
            }),
        },
    )?;
    for sheet in sheets {
        built.push(Built {
            structure: sheet.structure,
            tie_nodes: sheet.ring_ties,
            lines: sheet.lines,
        });
    }

    // Ties of the radial collateral ligament, the lateral ulnar collateral
    // ligament and the capsule into the annular ligament.
    let mut ties = Vec::new();
    for item in &built {
        for &(node, area) in &item.tie_nodes {
            let point = vector(&item.structure.nodes[node]);
            let (best, _) = ring_elements
                .iter()
                .enumerate()
                .map(|(index, (corners, _, _))| {
                    let mut mean = Vector3::zeros();
                    for corner in corners {
                        mean += ring_nodes[*corner];
                    }
                    (index, (mean / 8.0 - point).norm())
                })
                .fold((0, f64::INFINITY), |best, next| {
                    if next.1 < best.1 {
                        next
                    } else {
                        best
                    }
                });
            let corners = ring_elements[best].0;
            let local = local_in(&corners.map(|c| ring_nodes[c]), &point);
            ties.push(TieDefinition {
                from: item.structure.name.clone(),
                node,
                into: ring_spec.name.clone(),
                nodes: corners,
                weights: trilinear_weights(&local).map(round),
                area: round(area),
            });
        }
    }
    // The anterior and posterior bundles fused with the capsule distal to
    // the joint line.
    let mut capsule_ties = Vec::new();
    for bundle in built
        .iter()
        .filter(|item| item.structure.name.starts_with("mcl"))
    {
        for sheet in built
            .iter()
            .filter(|item| item.structure.name.starts_with("capsule"))
        {
            capsule_ties.extend(capsule::bundle_ties(
                &spec.capsule,
                context,
                &bundle.structure,
                &sheet.structure,
            ));
        }
    }
    let mut counts = Vec::new();
    for bundle in ["mcl_anterior_bundle", "mcl_posterior_bundle"] {
        for sheet in ["capsule_anterior", "capsule_posterior"] {
            let count = capsule_ties
                .iter()
                .filter(|tie| tie.from == bundle && tie.into == sheet)
                .count();
            counts.push(format!("{bundle} into {sheet} {count}"));
        }
    }
    let capsule_tie_line = format!(
        "Ties of the medial bundles into the capsule (distal to the joint line, {:.1} mm proximal of the sublime tubercle): {}.",
        spec.capsule.joint_line_above_tubercle_mm,
        counts.join(", ")
    );
    ties.extend(capsule_ties);

    // Calibration.
    let mut definition = LigamentSolidsDefinition {
        schema: LIGAMENTS_SCHEMA,
        name: spec.name.clone(),
        law,
        structures: built.iter().map(|item| item.structure.clone()).collect(),
        obstacles: Vec::new(),
        ties,
        radioulnar: Some(radioulnar),
        provenance: vec![
            Provenance {
                of: "law".into(),
                kind: "assumed".into(),
                source: spec.law.source.clone(),
                note: spec.law.note.clone(),
            },
            Provenance {
                of: "mesh".into(),
                kind: "chosen".into(),
                source: String::new(),
                note: spec.mesh.note.clone(),
            },
            Provenance {
                of: "clearance".into(),
                kind: "chosen".into(),
                source: String::new(),
                note: spec.clearance.note.clone(),
            },
            Provenance {
                of: "calibration".into(),
                kind: "calibrated".into(),
                source: String::new(),
                note: spec.calibration.note.clone(),
            },
            capsule::provenance_of(&spec.capsule),
        ],
    };
    let knee = law_of(&law)
        .fibre(1.0)
        .map_err(|error| BuildError::Spec(error.to_string()))?;
    let [low, high] = spec.calibration.window;
    let secant = knee.secant_modulus(1.0 + low, 1.0 + high);
    let mut calibration_lines = Vec::new();
    for index in 0..definition.structures.len() {
        let structure = definition.structures[index].clone();
        let target = structure.stiffness_target;
        let facts = &structure.facts;
        // From the band's own size: k = E A / L with A the free span's
        // volume over its length; the matrix adds about 6 C₁ (our arithmetic).
        let modulus = target * facts.free_length / (facts.free_volume / facts.free_length);
        let mut scale = ((modulus - 6.0 * law.c1) / secant).max(1e-3);
        if structure.matrix.is_some() {
            // The capsule has no fibres to calibrate.
            continue;
        }
        let by_pull = structure.name.starts_with("mcl") || structure.name.starts_with("lcl_radial");
        let mut measured = f64::NAN;
        if by_pull {
            for _ in 0..8 {
                let pull = pull_stiffness(
                    &definition,
                    &structure,
                    scale,
                    spec.calibration.window,
                    spec.calibration.steps,
                )
                .map_err(|error| BuildError::Spec(error.to_string()))?;
                measured = pull.stiffness;
                if (measured / target - 1.0).abs() < spec.calibration.tolerance {
                    break;
                }
                scale *= target / measured;
            }
        }
        let scale = round(scale);
        definition.structures[index].fibre_scale = scale;
        calibration_lines.push(format!(
            "**{}**: target {:.1} N/mm; fibre factor {:.4} (C₃ {:.3} MPa, C₅ {:.1} MPa); {}.",
            structure.name,
            target * 1e-3,
            scale,
            law.c3 * scale * 1e-6,
            law.c5 * scale * 1e-6,
            if by_pull {
                format!(
                    "pulled along the line between the footprint centres from {:.0} to {:.0} % of the free span, {:.2} N/mm",
                    100.0 * low,
                    100.0 * high,
                    measured * 1e-3
                )
            } else {
                format!(
                    "from the free span's size ({:.1} mm long, mean section {:.1} mm²): tangent modulus {:.0} MPa",
                    mm(facts.free_length),
                    facts.free_volume / facts.free_length * 1e6,
                    modulus * 1e-6
                )
            }
        ));
    }

    // The bone surfaces bodies touch: the atlas bones within reach of the
    // contact nodes.
    let mut obstacles = Vec::new();
    for (name, body, mesh) in [
        ("humerus", humerus_body, context.humerus),
        ("ulna", ulna_body, context.ulna),
        ("radius", radius_body, context.radius),
    ] {
        let near: Vec<Vector3<f64>> = definition
            .structures
            .iter()
            .flat_map(|structure| {
                structure
                    .contacts
                    .iter()
                    .filter(|contact| contact.obstacle == name)
                    .flat_map(|contact| {
                        contact
                            .nodes
                            .iter()
                            .map(|&node| vector(&structure.nodes[node]))
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        if near.is_empty() {
            continue;
        }
        let (vertices, triangles) = cropped_mesh(mesh, &near);
        obstacles.push(ObstacleDefinition {
            name: name.into(),
            body: body.into(),
            vertices: vertices.iter().map(list).collect(),
            triangles,
        });
    }
    definition.obstacles = obstacles;

    // The report.
    let mut report = String::from(
        "# Ligament bodies build report\n\nWritten by `cargo run -p arm_builder`. Do not edit. See `ligament-solid-report.md` for what the bodies do.\n\n## Bodies\n\n",
    );
    for item in &built {
        for line in &item.lines {
            let _ = writeln!(report, "- {line}");
        }
    }
    let _ = writeln!(
        report,
        "- Ties: {} nodes of the radial collateral ligament's insertion, {} of the lateral ulnar collateral ligament's deep face over the ring and {} of the capsule's distal edge held to the annular ligament's material. {capsule_tie_line}",
        definition.ties.iter().filter(|tie| tie.from.starts_with("lcl_radial")).count(),
        definition.ties.iter().filter(|tie| tie.from.starts_with("lcl_lateral_ulnar")).count(),
        definition.ties.iter().filter(|tie| tie.from.starts_with("capsule")).count()
    );
    let _ = writeln!(report, "- {radioulnar_line}");
    let _ = writeln!(report, "\n## Calibration\n");
    let _ = writeln!(
        report,
        "- The law's fibres (C₃ {:.2} MPa, C₄ {}, C₅ {:.1} MPa, λ* {}) have a mean slope of {:.0} MPa between strains {} and {} (our arithmetic); each body's C₃ and C₅ are multiplied by one factor.",
        law.c3 * 1e-6,
        law.c4,
        law.c5 * 1e-6,
        law.lambda_star,
        secant * 1e-6,
        low,
        high
    );
    for line in &calibration_lines {
        let _ = writeln!(report, "- {line}");
    }
    let _ = writeln!(
        report,
        "- Obstacles: {}.",
        definition
            .obstacles
            .iter()
            .map(|o| format!(
                "{} ({} triangles within 15 mm of a contact node)",
                o.name,
                o.triangles.len()
            ))
            .collect::<Vec<_>>()
            .join(", ")
    );

    let mut json = serde_json::to_string(&definition).map_err(BuildError::Serialize)?;
    json.push('\n');
    emit(&directory.join("ligaments.json"), &json, context.check)?;
    emit(
        &directory.join("ligament-build-report.md"),
        &report,
        context.check,
    )?;
    if !context.check {
        print!("{report}");
    }
    Ok(())
}

fn vector(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

fn law_of(law: &LawDefinition) -> WeissMaker {
    law.law()
}

/// Length from `origin` to `insertion` (fixed to the forearm, given in the
/// atlas pose) at hinge angle `angle`, round a ball of radius `ball` on the
/// radial head.
fn wrapped_length(
    context: &Context<'_>,
    origin: &Vector3<f64>,
    insertion: &Vector3<f64>,
    angle: f64,
    ball: f64,
) -> f64 {
    let end = context.flexed(angle, insertion);
    let obstacle = biomech::wrap::Obstacle::Sphere {
        center: context.flexed(angle, &context.radial_head),
        radius: ball,
    };
    match biomech::wrap::wrap(origin, &end, &obstacle) {
        Ok(Some(found)) => {
            (found.first - origin).norm() + found.arc_length + (end - found.second).norm()
        }
        _ => (end - origin).norm(),
    }
}
