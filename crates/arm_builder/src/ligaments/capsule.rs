//! The joint capsule as two deformable sheets (issue I39, round 2).
//!
//! The atlas draws no capsule. Each sheet is laid between two attachment
//! lines built from published measurements: on the humerus the anterior
//! line is the synovial double arch of Kamineni et al. 2015 over the
//! coronoid and radial fossae (positions along the transepicondylar line
//! and heights above it), the posterior line follows the margins of the
//! olecranon fossa (described in words only); on the forearm the anterior
//! line runs about 6 mm below the coronoid's tip and up onto the annular
//! ligament over the radial head, the posterior line is the olecranon
//! footprint 4 mm beyond the olecranon's tip. Between them each meridian of
//! the sheet is laid a stated clearance off the bones (and their
//! cartilage); the sheet is as long along each meridian as the taut path
//! between its ends is at its longest over the stated arc of flexion, so
//! that a meridian bulges out where the joint leaves it slack (the
//! posterior sheet in extension) and is just taut at the end of the arc it
//! limits. Its material is the glenohumeral capsule's (an analogue): an
//! isotropic, nearly incompressible neo-Hookean matrix.

// A sheet is a grid of meridians by rows, and its loops run over row and
// column numbers that index several grids at once.
#![allow(clippy::needless_range_loop)]

use nalgebra::Vector3;
use serde::Deserialize;

use biomech::geometry::winding::WindingTree;
use biomech::tissue::element::Brick;
use biomech::tissue::lattice::trilinear_weights;
use biomech_arm::definition::Provenance;
use biomech_arm::ligament_solids::{
    BandDefinition, BoundDefinition, ContactDefinition, ElementDefinition, FabricDefinition,
    MatrixDefinition, StructureDefinition, StructureFacts, TieDefinition,
};

use super::{list, local_in, mm, provenance, BoneSurface, Context, Lay, Noted, Probe, MM, RAMP};
use crate::skeleton::round;
use crate::BuildError;

/// The transepicondylar line of Kamineni et al. 2015, against which their
/// heights are scaled to the atlas.
const TEL_MEASURED: f64 = 66.8e-3;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CapsuleSpec {
    element_length_mm: f64,
    through: usize,
    /// The deep face's clearance off the bones between the attachments.
    clearance_mm: f64,
    /// Contact keeps the deep face this far outside a bone.
    contact_mm: f64,
    youngs_modulus_mpa: f64,
    bulk_over_c1: f64,
    material: Noted,
    /// When given, the sheet is a fabric (round 3): two families of fibres
    /// that carry tension only, of the stated modulus in their linear
    /// region, in a soft matrix of this C₁.
    #[serde(default)]
    fabric: Option<FabricSpec>,
    /// Each meridian is as long as its taut path at its longest over this
    /// arc of flexion.
    taut_arc_deg: [f64; 2],
    taut: Noted,
    /// Rows of bricks over which each end is bound (or tied).
    footprint_rows: [usize; 2],
    footprints: Noted,
    /// The anterior and posterior bundles are tied to the sheet where their
    /// deep face lies in it, distal to a plane this far proximal of the
    /// sublime tubercle across the forearm's axis (the joint line).
    pub(super) joint_line_above_tubercle_mm: f64,
    fusion: Noted,
    anterior: SheetSpec,
    posterior: SheetSpec,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FabricSpec {
    matrix_c1_mpa: f64,
    source: String,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SheetSpec {
    thickness_mm: f64,
    thickness: Noted,
    across: usize,
    /// Knots of the humeral line: fraction of the transepicondylar line
    /// from the medial epicondyle, and height above it in millimetres (on
    /// the measured line of 66.8 mm; scaled to the atlas).
    humeral_line: Vec<[f64; 2]>,
    /// Whether one more meridian runs beneath the medial bundle, from its
    /// origin to its insertion, as the medial edge.
    #[serde(default)]
    under_bundle: bool,
    humeral: Noted,
    /// For the posterior line: the knots between the first and the last
    /// are put this far above the olecranon's tip instead.
    #[serde(default)]
    rim_above_olecranon_tip_mm: Option<f64>,
    /// Anterior: the distal line's depth below the coronoid's tip.
    /// Posterior: the olecranon footprint's start beyond the olecranon's
    /// tip.
    below_tip_mm: f64,
    /// Posterior: the olecranon footprint's width and length.
    #[serde(default)]
    footprint_mm: Option<[f64; 2]>,
    distal: Noted,
}

/// A bone surface seen with the forearm turned to a hinge angle: points
/// are carried back to the atlas pose, probed, and carried forward again.
struct Flexed<'a> {
    surface: &'a dyn Lay,
    context: &'a Context<'a>,
    angle: f64,
}

impl Lay for Flexed<'_> {
    fn probe(&self, p: &Vector3<f64>) -> Probe {
        let reference = self.context.reference_angle;
        let back = self.context.flexed(2.0 * reference - self.angle, p);
        let found = self.surface.probe(&back);
        let turn = biomech::spatial::rotation_about(&self.context.axis, self.angle - reference);
        Probe {
            closest: self.context.flexed(self.angle, &found.closest),
            normal: turn * found.normal,
            signed: found.signed,
        }
    }
}

/// The first point inside `inside` from `from` along `direction` (within
/// 60 mm), found to a micrometre.
fn cast(
    inside: &WindingTree,
    from: &Vector3<f64>,
    direction: &Vector3<f64>,
) -> Option<Vector3<f64>> {
    let step = 0.25 * MM;
    let mut outside = *from;
    for n in 1..=240 {
        let at = from + direction * (step * n as f64);
        if inside.inside(&at) {
            let (mut a, mut b) = (outside, at);
            for _ in 0..20 {
                let middle = (a + b) * 0.5;
                if inside.inside(&middle) {
                    b = middle;
                } else {
                    a = middle;
                }
            }
            return Some((a + b) * 0.5);
        }
        outside = at;
    }
    None
}

fn path_length(points: &[Vector3<f64>]) -> f64 {
    points.windows(2).map(|w| (w[1] - w[0]).norm()).sum()
}

/// A path from `from` to `to` kept `clearance` off every obstacle (the
/// clearance growing from nothing at the ends over [`RAMP`]) and smoothed:
/// the shortest such path, nearly.
fn lay(
    from: &Vector3<f64>,
    to: &Vector3<f64>,
    obstacles: &[&dyn Lay],
    clearance: f64,
    start: Option<&[Vector3<f64>]>,
) -> Vec<Vector3<f64>> {
    let mut points: Vec<Vector3<f64>> = match start {
        Some(points) => points.to_vec(),
        None => {
            let pieces = ((to - from).norm() / (0.5 * MM)).ceil().max(4.0) as usize;
            (0..=pieces)
                .map(|i| from + (to - from) * (i as f64 / pieces as f64))
                .collect()
        }
    };
    let count = points.len();
    let push = |points: &mut Vec<Vector3<f64>>| {
        let total = path_length(points);
        let mut s = 0.0;
        for index in 1..count - 1 {
            s += (points[index] - points[index - 1]).norm();
            let from_end = s.min(total - s);
            let ramp = (from_end / RAMP).clamp(0.0, 1.0);
            let wanted = clearance * ramp * ramp * (3.0 - 2.0 * ramp);
            let mut q = points[index];
            for _ in 0..3 {
                for obstacle in obstacles {
                    let found = obstacle.probe(&q);
                    if found.signed < wanted {
                        q = found.closest + found.normal * wanted;
                    }
                }
            }
            points[index] = q;
        }
    };
    for _ in 0..150 {
        push(&mut points);
        let copy = points.clone();
        for index in 1..count - 1 {
            points[index] = copy[index] * 0.5 + (copy[index - 1] + copy[index + 1]) * 0.25;
        }
        // Keep the points evenly spread along the path.
        let total = path_length(&points);
        let spread = resample(&points, count);
        if path_length(&spread) > 0.5 * total {
            points = spread;
        }
    }
    push(&mut points);
    points
}

/// `count` points evenly spaced along a polyline.
fn resample(points: &[Vector3<f64>], count: usize) -> Vec<Vector3<f64>> {
    let total = path_length(points);
    let at: Vec<f64> = (0..count)
        .map(|i| total * i as f64 / (count - 1) as f64)
        .collect();
    super::along(points, &at)
}

/// The outward direction at `p`: the normal of the nearest obstacle.
fn outward(p: &Vector3<f64>, obstacles: &[&dyn Lay]) -> Vector3<f64> {
    obstacles
        .iter()
        .map(|obstacle| obstacle.probe(p))
        .min_by(|a, b| a.signed.total_cmp(&b.signed))
        .map_or(Vector3::zeros(), |found| found.normal)
}

/// Area of the deep face a node of the grid stands for: half the distance
/// to its neighbours each way along and across (a quarter or a half of a
/// cell at the edges).
fn face_area(grid: &[Vec<Vector3<f64>>], i: usize, j: usize) -> f64 {
    let (columns, stations) = (grid.len(), grid[0].len());
    let half = |a: Vector3<f64>, b: Vector3<f64>| 0.5 * (a - b).norm();
    let along = half(grid[j][(i + 1).min(stations - 1)], grid[j][i])
        + half(grid[j][i], grid[j][i.saturating_sub(1)]);
    let across = half(grid[(j + 1).min(columns - 1)][i], grid[j][i])
        + half(grid[j][i], grid[j.saturating_sub(1)][i]);
    along * across
}

/// Unit normals of a grid of points (meridians by rows), all on the side
/// most of them face away from the bones on, and smoothed, so that a
/// thickness laid along them does not cross itself where the sheet turns
/// sharply on the faceted bone.
fn sheet_normals(grid: &[Vec<Vector3<f64>>], obstacles: &[&dyn Lay]) -> Vec<Vec<Vector3<f64>>> {
    let (columns, stations) = (grid.len(), grid[0].len());
    let mut normals = vec![vec![Vector3::zeros(); stations]; columns];
    for j in 0..columns {
        for i in 0..stations {
            let along = grid[j][(i + 1).min(stations - 1)] - grid[j][i.saturating_sub(1)];
            let sideways = grid[(j + 1).min(columns - 1)][i] - grid[j.saturating_sub(1)][i];
            normals[j][i] = along.cross(&sideways).normalize();
        }
    }
    let facing_out: f64 = (0..columns)
        .flat_map(|j| (0..stations).map(move |i| (j, i)))
        .map(|(j, i)| normals[j][i].dot(&outward(&grid[j][i], obstacles)))
        .sum();
    if facing_out < 0.0 {
        for row in &mut normals {
            for n in row.iter_mut() {
                *n = -*n;
            }
        }
    }
    for _ in 0..4 {
        let copy = normals.clone();
        for j in 0..columns {
            for i in 0..stations {
                let mut sum = Vector3::zeros();
                for dj in [-1i64, 0, 1] {
                    for di in [-1i64, 0, 1] {
                        let (jj, ii) = (j as i64 + dj, i as i64 + di);
                        if jj >= 0 && jj < columns as i64 && ii >= 0 && ii < stations as i64 {
                            sum += copy[jj as usize][ii as usize];
                        }
                    }
                }
                normals[j][i] = sum.normalize();
            }
        }
    }
    normals
}

/// A built capsule sheet.
pub(super) struct Sheet {
    pub structure: StructureDefinition,
    /// Nodes tied into the annular ligament, with the area each stands for.
    pub ring_ties: Vec<(usize, f64)>,
    pub lines: Vec<String>,
}

/// What the capsule needs of the rest of the build.
pub(super) struct Bones<'a> {
    pub humerus: &'a BoneSurface,
    pub ulna: &'a BoneSurface,
    pub radius: &'a BoneSurface,
    /// The annular ligament's top edge, from its anterior end round its
    /// lateral side to its posterior end (middle of its thickness), in the
    /// atlas pose; it moves with the ulna.
    pub ring_top: Vec<Vector3<f64>>,
    pub medial_epicondyle: Vector3<f64>,
    pub lateral_epicondyle: Vector3<f64>,
    pub olecranon_tip: Vector3<f64>,
    pub trochlea_centre: Vector3<f64>,
    pub bodies: [&'a str; 3],
    /// The footprint centres (origin, insertion) of the medial bundle each
    /// sheet's medial edge runs beneath: the anterior bundle for the
    /// anterior sheet, the posterior bundle for the posterior sheet.
    pub under: [Option<[Vector3<f64>; 2]>; 2],
}

/// Where a meridian ends on the forearm.
#[derive(Clone, Copy, PartialEq)]
enum End {
    Ulna,
    Ring,
}

/// Builds the two sheets.
pub(super) fn build(
    spec: &CapsuleSpec,
    law_c5_mpa: f64,
    context: &Context<'_>,
    bones: &Bones<'_>,
) -> Result<Vec<Sheet>, BuildError> {
    let mut sheets = Vec::new();
    for (name, sheet, front, under) in [
        ("capsule_anterior", &spec.anterior, true, bones.under[0]),
        ("capsule_posterior", &spec.posterior, false, bones.under[1]),
    ] {
        sheets.push(build_sheet(
            spec, law_c5_mpa, context, bones, name, sheet, front, under,
        )?);
    }
    Ok(sheets)
}

#[allow(clippy::too_many_arguments)]
fn build_sheet(
    spec: &CapsuleSpec,
    law_c5_mpa: f64,
    context: &Context<'_>,
    bones: &Bones<'_>,
    name: &str,
    sheet: &SheetSpec,
    front: bool,
    under: Option<[Vector3<f64>; 2]>,
) -> Result<Sheet, BuildError> {
    let failed = |message: String| BuildError::Atlas(format!("{name}: {message}"));
    let (me, le) = (bones.medial_epicondyle, bones.lateral_epicondyle);
    let tel = (le - me).norm();
    let along_tel = (le - me) / tel;
    let up = (context.proximal - along_tel * context.proximal.dot(&along_tel)).normalize();
    // Seen from the front (anterior sheet) or from behind.
    let facing = if front {
        context.anterior
    } else {
        -context.anterior
    };
    let forearm = context.forearm_axis.normalize();
    let height_of = |p: &Vector3<f64>| (p - me).dot(&up);
    let fraction_of = |p: &Vector3<f64>| (p - me).dot(&along_tel) / tel;

    // The humeral line, knot by knot, scaled to the atlas.
    let mut knots: Vec<[f64; 2]> = sheet
        .humeral_line
        .iter()
        .map(|[f, h]| [*f, h * MM * tel / TEL_MEASURED])
        .collect();
    if knots.len() < 2 {
        return Err(failed("the humeral line needs two knots".into()));
    }
    if let Some(rim) = sheet.rim_above_olecranon_tip_mm {
        let tip = height_of(&bones.olecranon_tip) + rim * MM;
        let last = knots.len() - 1;
        for knot in knots.iter_mut().take(last).skip(1) {
            knot[1] = tip;
        }
    }
    let (f_first, f_last) = (knots[0][0], knots[knots.len() - 1][0]);
    let height_at = |f: f64| {
        for pair in knots.windows(2) {
            let ([fa, ha], [fb, hb]) = (pair[0], pair[1]);
            if f <= fb || pair[1] == knots[knots.len() - 1] {
                let t = ((f - fa) / (fb - fa)).clamp(0.0, 1.0);
                return ha + (hb - ha) * t;
            }
        }
        knots[0][1]
    };
    let across = sheet.across;
    let columns = across + 1;
    let fractions: Vec<f64> = (0..columns)
        .map(|j| f_first + (f_last - f_first) * j as f64 / across as f64)
        .collect();
    let mut humeral = Vec::with_capacity(columns);
    for &f in &fractions {
        let at = me + along_tel * (f * tel) + up * height_at(f);
        let hit = cast(
            &bones.humerus.inside,
            &(at + facing * 40.0 * MM),
            &(-facing),
        )
        .ok_or_else(|| failed(format!("no humerus in front of {:.2} of the line", f)))?;
        humeral.push(hit);
    }

    // The distal line.
    let mut distal = Vec::with_capacity(columns);
    let mut ends = Vec::with_capacity(columns);
    if front {
        // The coronoid's tip: the most anterior point of the atlas ulna
        // near the trochlea.
        let tip = context
            .ulna
            .vertices()
            .iter()
            .filter(|v| (*v - bones.trochlea_centre).norm() < 20.0 * MM)
            .max_by(|a, b| {
                a.dot(&context.anterior)
                    .total_cmp(&b.dot(&context.anterior))
            })
            .copied()
            .ok_or_else(|| failed("no coronoid".into()))?;
        let below = tip - forearm * (sheet.below_tip_mm * MM);
        let tip_fraction = fraction_of(&below);
        // Medially the line meets the sublime tubercle (the capsule reaches
        // the cartilage's edge there); laterally it rises onto the annular
        // ligament over the radial head.
        let tubercle_fraction = fraction_of(&context.tubercle);
        let ring_fractions: Vec<f64> = bones.ring_top.iter().map(fraction_of).collect();
        let ring_start = ring_fractions.iter().copied().fold(f64::INFINITY, f64::min);
        let on_ring = |f: f64| {
            // The ring's top edge point at this fraction of the line, on
            // its anterior half.
            let (index, _) = ring_fractions
                .iter()
                .enumerate()
                .take(bones.ring_top.len() / 2 + 1)
                .map(|(i, rf)| (i, (rf - f).abs()))
                .fold((0, f64::INFINITY), |best, next| {
                    if next.1 < best.1 {
                        next
                    } else {
                        best
                    }
                });
            bones.ring_top[index]
        };
        for &f in &fractions {
            // From the tubercle to the point below the coronoid's tip, and
            // on laterally at that level while the ulna is there; beyond,
            // on the annular ligament.
            let level = if f <= tip_fraction {
                let t =
                    ((f - tubercle_fraction) / (tip_fraction - tubercle_fraction)).clamp(0.0, 1.0);
                context.tubercle + (below - context.tubercle) * t
            } else {
                below + along_tel * ((f - tip_fraction) * tel)
            };
            let at = level + along_tel * ((f - fraction_of(&level)) * tel);
            let hit = cast(&bones.ulna.inside, &(at + facing * 40.0 * MM), &(-facing))
                .filter(|hit| (hit - at).dot(&facing).abs() < 15.0 * MM);
            match hit {
                Some(hit) if f <= tip_fraction || f < ring_start => {
                    distal.push(hit);
                    ends.push(End::Ulna);
                }
                _ if f > tip_fraction => {
                    distal.push(on_ring(f));
                    ends.push(End::Ring);
                }
                _ => return Err(failed(format!("no ulna in front of {f:.2} of the line"))),
            }
        }
    } else {
        let [width, length] = sheet
            .footprint_mm
            .ok_or_else(|| failed("the posterior sheet needs its olecranon footprint".into()))?;
        let start = bones.olecranon_tip - forearm * ((sheet.below_tip_mm + length) * MM);
        for j in 0..columns {
            // Where the atlas olecranon is narrower than the footprint, the
            // edge is drawn in until it meets the bone.
            let mut offset = (j as f64 / across as f64 - 0.5) * width * MM;
            let mut found = None;
            for _ in 0..20 {
                let at = start + along_tel * offset;
                found = cast(&bones.ulna.inside, &(at + facing * 40.0 * MM), &(-facing))
                    .filter(|hit| (hit - at).dot(&facing).abs() < 25.0 * MM);
                if found.is_some() {
                    break;
                }
                offset *= 0.9;
            }
            let hit = found.ok_or_else(|| {
                failed(format!("no olecranon behind column {j} of the footprint"))
            })?;
            distal.push(hit);
            ends.push(End::Ulna);
        }
    }

    // The sheet's medial part runs beneath the medial bundle: one more
    // meridian, from the bundle's origin to its insertion.
    let (across, columns) = match under.filter(|_| sheet.under_bundle) {
        Some([origin, insertion]) => {
            // With two meridians between, laid on the bones, so that the
            // sheet turns gradually from the measured line to the bundle.
            let (first_humeral, first_distal) = (humeral[0], distal[0]);
            for t in [2.0 / 3.0, 1.0 / 3.0, 0.0] {
                humeral.insert(
                    0,
                    bones
                        .humerus
                        .onto(&(origin + (first_humeral - origin) * t), 0.0),
                );
                distal.insert(
                    0,
                    bones
                        .ulna
                        .onto(&(insertion + (first_distal - insertion) * t), 0.0),
                );
                ends.insert(0, End::Ulna);
            }
            (across + 3, columns + 3)
        }
        None => (across, columns),
    };
    // Each meridian's length: its taut path at its longest over the arc.
    let clearance = spec.clearance_mm * MM;
    let [arc_from, arc_to] = spec.taut_arc_deg;
    let mut angles = Vec::new();
    let mut angle = arc_from;
    while angle <= arc_to + 1e-9 {
        angles.push(angle.to_radians());
        angle += 10.0;
    }
    let atlas_obstacles: [&dyn Lay; 3] = [bones.humerus, bones.ulna, bones.radius];
    let mut wanted = Vec::with_capacity(columns);
    let mut longest_at = Vec::with_capacity(columns);
    for j in 0..columns {
        let mut longest = (f64::NEG_INFINITY, 0.0);
        for &angle in &angles {
            let ulna = Flexed {
                surface: bones.ulna,
                context,
                angle,
            };
            let radius = Flexed {
                surface: bones.radius,
                context,
                angle,
            };
            let obstacles: [&dyn Lay; 3] = [bones.humerus, &ulna, &radius];
            let end = context.flexed(angle, &distal[j]);
            let length = path_length(&lay(&humeral[j], &end, &obstacles, clearance, None));
            if length > longest.0 {
                longest = (length, angle);
            }
        }
        wanted.push(longest.0);
        longest_at.push(longest.1);
    }

    // The sheet in the atlas pose: a grid between the two lines, relaxed
    // as a whole (kept off the bones, the clearance growing from nothing at
    // the attachments over [`RAMP`], and smoothed along and across), so that
    // neighbouring meridians stay alike where the attachments turn sharply
    // on the faceted bone.
    let element_length = spec.element_length_mm * MM;
    let mean_length = wanted.iter().sum::<f64>() / columns as f64;
    let rows = ((mean_length / element_length).round() as usize)
        .max(spec.footprint_rows[0] + spec.footprint_rows[1] + 2);
    let stations = rows + 1;
    // Each meridian laid on its own first (pushed off the bones and
    // smoothed along itself), so that no row starts folded over a ridge.
    let mut grid: Vec<Vec<Vector3<f64>>> = (0..columns)
        .map(|j| {
            resample(
                &lay(&humeral[j], &distal[j], &atlas_obstacles, clearance, None),
                stations,
            )
        })
        .collect();
    let push = |grid: &mut Vec<Vec<Vector3<f64>>>, scale: &[f64]| {
        for j in 0..columns {
            let length: f64 = grid[j].windows(2).map(|w| (w[1] - w[0]).norm()).sum();
            for i in 1..stations - 1 {
                let s = length * i as f64 / rows as f64;
                let ramp = (s.min(length - s) / RAMP).clamp(0.0, 1.0);
                let wanted = clearance * ramp * ramp * (3.0 - 2.0 * ramp) * scale[j];
                let mut q = grid[j][i];
                for _ in 0..3 {
                    for obstacle in &atlas_obstacles {
                        let found = obstacle.probe(&q);
                        if found.signed < wanted {
                            q = found.closest + found.normal * wanted;
                        }
                    }
                }
                grid[j][i] = q;
            }
        }
    };
    let ones = vec![1.0; columns];
    for _ in 0..100 {
        push(&mut grid, &ones);
        let copy = grid.clone();
        for j in 0..columns {
            for i in 1..stations - 1 {
                let left = copy[j.saturating_sub(1)][i];
                let right = copy[(j + 1).min(columns - 1)][i];
                grid[j][i] = copy[j][i] * 0.4
                    + (copy[j][i - 1] + copy[j][i + 1]) * 0.2
                    + (left + right) * 0.1;
            }
            // Rows kept evenly spread along the meridian.
            grid[j] = resample(&grid[j], stations);
        }
    }
    push(&mut grid, &ones);
    let column_length = |grid: &Vec<Vec<Vector3<f64>>>, j: usize| -> f64 {
        grid[j].windows(2).map(|w| (w[1] - w[0]).norm()).sum()
    };
    let laid: Vec<f64> = (0..columns).map(|j| column_length(&grid, j)).collect();
    // Where a meridian is shorter than it must be, it bulges out along the
    // sheet's normal by a smooth bump that makes up the difference (the
    // bumps smoothed across the sheet).
    let base = grid.clone();
    let base_normals = sheet_normals(&base, &atlas_obstacles);
    let bumped = |j: usize, height: f64| -> Vec<Vector3<f64>> {
        let points: Vec<Vector3<f64>> = (0..stations)
            .map(|i| {
                base[j][i]
                    + base_normals[j][i]
                        * (height * (std::f64::consts::PI * i as f64 / rows as f64).sin())
            })
            .collect();
        points
    };
    let mut bulges = vec![0.0; columns];
    for j in 0..columns {
        if laid[j] >= wanted[j] {
            continue;
        }
        let (mut low, mut high) = (0.0, 40.0 * MM);
        for _ in 0..40 {
            let middle = 0.5 * (low + high);
            if path_length(&bumped(j, middle)) < wanted[j] {
                low = middle;
            } else {
                high = middle;
            }
        }
        bulges[j] = 0.5 * (low + high);
    }
    for _ in 0..3 {
        let copy = bulges.clone();
        for j in 0..columns {
            let left = copy[j.saturating_sub(1)];
            let right = copy[(j + 1).min(columns - 1)];
            bulges[j] = 0.5 * copy[j] + 0.25 * (left + right);
        }
    }
    for j in 0..columns {
        if std::env::var("CAPSULE_NO_BULGE").is_err() {
            grid[j] = bumped(j, bulges[j]);
        }
    }
    if std::env::var("LIGAMENT_DEBUG").is_ok() {
        for j in 0..columns {
            eprintln!(
                "{name} column {j}: humeral ({:.1}, {:.1}, {:.1}) distal ({:.1}, {:.1}, {:.1}) mm, {}; laid {:.1} mm, wanted {:.1} mm at {:.0}°, bulge {:.1} mm",
                mm(humeral[j].x), mm(humeral[j].y), mm(humeral[j].z),
                mm(distal[j].x), mm(distal[j].y), mm(distal[j].z),
                if ends[j] == End::Ulna { "ulna" } else { "ring" },
                mm(laid[j]), mm(wanted[j]), longest_at[j].to_degrees(), mm(bulges[j])
            );
        }
    }
    // The thickness along the sheet's outward normals; bricks that come
    // out twisted (where the attachment lines turn sharply on the faceted
    // bone) are mended by smoothing the free nodes around them.
    let through = spec.through;
    let thickness = sheet.thickness_mm * MM;
    let index = |i: usize, j: usize, k: usize| (k * columns + j) * stations + i;
    let mut nodes = vec![Vector3::zeros(); stations * columns * (through + 1)];
    let mut elements = Vec::new();
    let mut volume;
    let mut mended = 0;
    loop {
        let normals = sheet_normals(&grid, &atlas_obstacles);
        for k in 0..=through {
            for j in 0..columns {
                for i in 0..stations {
                    nodes[index(i, j, k)] =
                        grid[j][i] + normals[j][i] * (thickness * k as f64 / through as f64);
                }
            }
        }
        // Corner order such that the bricks are right-handed.
        let e_i = grid[columns / 2][rows / 2 + 1] - grid[columns / 2][rows / 2];
        let e_j = grid[columns / 2 + 1][rows / 2] - grid[columns / 2][rows / 2];
        let flip = e_i.cross(&e_j).dot(&normals[columns / 2][rows / 2]) < 0.0;
        elements.clear();
        volume = 0.0;
        let mut twisted = Vec::new();
        for k in 0..through {
            for j in 0..across {
                for i in 0..rows {
                    let mut corners = [0; 8];
                    for (corner, node) in corners.iter_mut().enumerate() {
                        let (a, b) = ((corner & 1), ((corner >> 1) & 1));
                        let (a, b) = if flip { (b, a) } else { (a, b) };
                        *node = index(i + a, j + b, k + ((corner >> 2) & 1));
                    }
                    match Brick::new(&corners.map(|node| nodes[node])) {
                        Ok(brick) => volume += brick.reference_volume(),
                        Err(_) => twisted.push((i, j)),
                    }
                    let fibre = (nodes[index(i + 1, j, k)] - nodes[index(i, j, k)]).normalize();
                    elements.push(ElementDefinition {
                        nodes: corners,
                        fibre: list(&fibre),
                        band: 0,
                    });
                }
            }
        }
        if std::env::var("LIGAMENT_DEBUG").is_ok() && mended == 0 {
            eprintln!("{name}: twisted {:?}", twisted);
        }
        if twisted.is_empty() {
            break;
        }
        mended += 1;
        if mended > 60 {
            let (i, j) = twisted[0];
            return Err(failed(format!(
                "{} bricks stay twisted, the first at row {i}, column {j}",
                twisted.len()
            )));
        }
        let copy = grid.clone();
        for &(i, j) in &twisted {
            for jj in j.saturating_sub(1)..=(j + 2).min(columns - 1) {
                for ii in (i.saturating_sub(1)).max(1)..=(i + 2).min(rows - 1) {
                    let left = copy[jj.saturating_sub(1)][ii];
                    let right = copy[(jj + 1).min(columns - 1)][ii];
                    grid[jj][ii] = copy[jj][ii] * 0.2
                        + (copy[jj][ii - 1] + copy[jj][ii + 1]) * 0.2
                        + (left + right) * 0.2;
                }
                // An attachment row is smoothed across and put back on its
                // bone (not where it ends on the annular ligament).
                let left = |ii: usize| copy[jj.saturating_sub(1)][ii];
                let right = |ii: usize| copy[(jj + 1).min(columns - 1)][ii];
                if i == 0 {
                    let moved = copy[jj][0] * 0.5 + (left(0) + right(0)) * 0.25;
                    grid[jj][0] = bones.humerus.onto(&moved, 0.0);
                }
                if i + 1 == rows && ends[jj] == End::Ulna {
                    let moved = copy[jj][rows] * 0.5 + (left(rows) + right(rows)) * 0.25;
                    grid[jj][rows] = bones.ulna.onto(&moved, 0.0);
                }
            }
        }
    }

    // Bound over each footprint; the meridians that end on the annular
    // ligament are tied into it there instead.
    let [humeral_rows, distal_rows] = spec.footprint_rows;
    let mut bound = Vec::new();
    let mut ring_ties = Vec::new();
    let [humerus_body, ulna_body, _] = bones.bodies;
    for k in 0..=through {
        for j in 0..columns {
            for i in 0..stations {
                let node = index(i, j, k);
                let at_humerus = i == 0 || (k == 0 && i <= humeral_rows);
                let at_forearm = i == rows || (k == 0 && i >= rows - distal_rows);
                if at_humerus {
                    bound.push(BoundDefinition {
                        node,
                        body: humerus_body.into(),
                    });
                } else if at_forearm {
                    match ends[j] {
                        End::Ulna => bound.push(BoundDefinition {
                            node,
                            body: ulna_body.into(),
                        }),
                        End::Ring => {
                            if k == 0 || i == rows {
                                ring_ties.push((node, face_area(&grid, i, j)));
                            }
                        }
                    }
                }
            }
        }
    }
    // Contact: the free part of the deep face is kept out of the bones.
    let contact_gap = spec.contact_mm * MM;
    let mut contacts = Vec::new();
    for (bone, surface) in [
        ("humerus", bones.humerus),
        ("ulna", bones.ulna),
        ("radius", bones.radius),
    ] {
        let (mut kept, mut areas) = (Vec::new(), Vec::new());
        for j in 0..columns {
            for i in humeral_rows + 1..rows - distal_rows {
                let node = index(i, j, 0);
                if surface.probe(&nodes[node]).signed > contact_gap + 0.1 * MM {
                    kept.push(node);
                    areas.push(round(face_area(&grid, i, j)));
                }
            }
        }
        if !kept.is_empty() {
            contacts.push(ContactDefinition {
                obstacle: bone.into(),
                nodes: kept,
                areas,
                offset: round(-contact_gap),
            });
        }
    }

    // The material: the glenohumeral capsule's mean modulus, as a
    // neo-Hookean matrix (E = 6 C₁ when incompressible).
    // As a fabric (round 3): the same modulus in the fibres' linear region
    // (the shared law's C₅ scaled to it), in a soft matrix.
    let c1 = match &spec.fabric {
        Some(fabric) => fabric.matrix_c1_mpa * 1e6,
        None => spec.youngs_modulus_mpa * 1e6 / 6.0,
    };
    let matrix = MatrixDefinition {
        c1: round(c1),
        bulk_modulus: round(spec.bulk_over_c1 * c1),
    };
    let fabric = spec.fabric.as_ref().map(|_| FabricDefinition {
        fibre_scale: round(spec.youngs_modulus_mpa / law_c5_mpa),
    });
    let mut sources = vec![
        provenance("thickness", "measured", &sheet.thickness),
        provenance("humeral line", "measured", &sheet.humeral),
        provenance("distal line", "measured", &sheet.distal),
        provenance("footprints", "constructed", &spec.footprints),
        provenance("length of each meridian", "constructed", &spec.taut),
        provenance("material", "assumed", &spec.material),
    ];
    if let Some(fabric) = &spec.fabric {
        sources.push(provenance(
            "fabric",
            "constructed",
            &Noted {
                source: fabric.source.clone(),
                note: fabric.note.clone(),
            },
        ));
    }
    let middle = across / 2;
    let span: Vec<f64> = (0..columns).map(|j| path_length(&grid[j])).collect();
    let lines = vec![format!(
        "**{name}** — {rows} × {across} × {through} bricks ({mended} rounds of mending twisted bricks; about {:.1} mm along, {:.1} mm across, {:.2} mm through); its humeral line from {:.3} to {:.3} of the atlas transepicondylar line ({:.1} mm) from the medial epicondyle, {:.1} to {:.1} mm above it; {} of {} meridians ending on the ulna, the rest tied into the annular ligament's top edge; meridians {:.1} to {:.1} mm long as laid (the middle one {:.1} mm), each as long as its taut path at its longest, reached at {} degrees, and bulging up to {:.1} mm off the bones to make up the difference; volume {:.0} mm³; neo-Hookean, C₁ {:.3} MPa (E {:.2} MPa).",
        mean_length / rows as f64 * 1e3,
        mm((humeral[across] - humeral[0]).norm() / across as f64),
        sheet.thickness_mm / through as f64,
        f_first,
        f_last,
        mm(tel),
        humeral.iter().map(|p| mm(height_of(p))).fold(f64::INFINITY, f64::min),
        humeral.iter().map(|p| mm(height_of(p))).fold(f64::NEG_INFINITY, f64::max),
        ends.iter().filter(|e| **e == End::Ulna).count(),
        columns,
        span.iter().copied().map(mm).fold(f64::INFINITY, f64::min),
        span.iter().copied().map(mm).fold(f64::NEG_INFINITY, f64::max),
        mm(span[middle]),
        longest_at
            .iter()
            .map(|a| format!("{:.0}", a.to_degrees()))
            .collect::<Vec<_>>()
            .join("/"),
        bulges.iter().copied().map(mm).fold(0.0, f64::max),
        volume * 1e9,
        c1 * 1e-6,
        spec.youngs_modulus_mpa
    )];
    let structure = StructureDefinition {
        name: name.into(),
        nodes: nodes.iter().map(list).collect(),
        elements,
        bands: vec![BandDefinition {
            name: "sheet".into(),
            reference_stretch: 1.0,
        }],
        fibre_scale: 1.0,
        stiffness_target: 0.0,
        bound,
        contacts,
        footprint_centres: [index(0, middle, 0), index(rows, middle, 0)],
        footprint_bodies: [humerus_body.into(), ulna_body.into()],
        sections: Vec::new(),
        facts: StructureFacts {
            centre_distance: round(
                (nodes[index(rows, middle, 0)] - nodes[index(0, middle, 0)]).norm(),
            ),
            centre_distance_at_90: round(
                (context.flexed(90.0_f64.to_radians(), &nodes[index(rows, middle, 0)])
                    - nodes[index(0, middle, 0)])
                .norm(),
            ),
            free_length: round(span[middle]),
            widths: [
                round((humeral[across] - humeral[0]).norm()),
                round((grid[across][rows / 2] - grid[0][rows / 2]).norm()),
                round((distal[across] - distal[0]).norm()),
            ],
            thickness: round(thickness),
            middle_section: round((grid[across][rows / 2] - grid[0][rows / 2]).norm() * thickness),
            volume: round(volume),
            free_volume: round(volume),
            footprint_areas: [0.0, 0.0],
            divisions: [rows, across, through],
        },
        matrix: Some(matrix),
        fabric,
        provenance: sources,
    };
    Ok(Sheet {
        structure,
        ring_ties,
        lines,
    })
}

/// Ties of the anterior and posterior bundles' deep faces into a capsule
/// sheet where they lie within it, distal to the joint line.
pub(super) fn bundle_ties(
    spec: &CapsuleSpec,
    context: &Context<'_>,
    bundle: &StructureDefinition,
    sheet: &StructureDefinition,
) -> Vec<TieDefinition> {
    let point = |v: &[f64; 3]| Vector3::new(v[0], v[1], v[2]);
    let forearm = context.forearm_axis.normalize();
    let joint_line = context.tubercle + forearm * (spec.joint_line_above_tubercle_mm * MM);
    let [stations_less_one, across, _] = bundle.facts.divisions;
    let stations = stations_less_one + 1;
    let deep_face = stations * (across + 1);
    let area = bundle.facts.widths[1] / across as f64 * bundle.facts.free_length
        / stations_less_one as f64;
    let centroids: Vec<Vector3<f64>> = sheet
        .elements
        .iter()
        .map(|e| {
            e.nodes
                .iter()
                .map(|n| point(&sheet.nodes[*n]))
                .sum::<Vector3<f64>>()
                / 8.0
        })
        .collect();
    let mut ties = Vec::new();
    for node in 0..deep_face {
        let p = point(&bundle.nodes[node]);
        if (p - joint_line).dot(&forearm) > 0.0 {
            continue;
        }
        let Some((best, distance)) = centroids
            .iter()
            .enumerate()
            .map(|(i, c)| (i, (c - p).norm()))
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            continue;
        };
        if distance > 3.0 * MM {
            continue;
        }
        let corners = sheet.elements[best].nodes;
        let local = local_in(&corners.map(|c| point(&sheet.nodes[c])), &p);
        // Within the sheet, or up to two layers of bricks beneath its deep face.
        if (-0.25..=1.25).contains(&local.x)
            && (-0.25..=1.25).contains(&local.y)
            && (-2.0..=1.25).contains(&local.z)
        {
            ties.push(TieDefinition {
                from: bundle.name.clone(),
                node,
                into: sheet.name.clone(),
                nodes: corners,
                weights: trilinear_weights(&local).map(round),
                area: round(area),
            });
        }
    }
    ties
}

/// Provenance of the capsule's ties, for the definition.
pub(super) fn provenance_of(spec: &CapsuleSpec) -> Provenance {
    provenance("capsule ties", "constructed", &spec.fusion)
}
