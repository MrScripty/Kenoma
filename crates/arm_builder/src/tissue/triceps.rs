//! Tissue round 12 (R14a): where the heads of triceps are bound, to bone and
//! to each other, and the articularis cubiti as a body of its own.
//!
//! Every part is behind a named option of `models/arm/tissue-spec.toml`
//! (`option = "..."`); the committed definition is built with none of them,
//! and `cargo run -p arm_builder -- --variants` builds the variants that
//! `models/arm/variants.toml` lists with them.
//!
//! - **Origin bands** (option `triceps_origins`): the lateral head is bound
//!   to the humerus only above the radial nerve's groove, the medial head
//!   only below it, down to a stated level above the epicondyles, and not
//!   over stated gaps (the space over the medial condyle). The groove is a
//!   constructed straight line across the back of the shaft, from the
//!   medial border at one level to the lateral border at a lower one; a
//!   strip along it is bound to neither head.
//! - **Sheets** (option `triceps_sheets`): one head's surface is tied to
//!   another's where the two lie together over a stated range of levels
//!   above the olecranon tip, as two heads that insert on one sheet of
//!   tendon are bonded through it.
//! - **Articularis cubiti** (option `articularis`): a slab of the measured
//!   length, width and thickness laid on the back of the humerus and the
//!   olecranon above the tip, carved out of the medial head's deep surface;
//!   bound to the humerus over its top rows and to the ulna where it lies on
//!   it.

use std::collections::BTreeSet;

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech_arm::definition::{MuscleDefinition, PointDefinition, Provenance, WrapDefinition};
use nalgebra::Vector3;
use serde::Deserialize;

use super::FootprintNumber;
use crate::surface::{Bone, Surface};
use crate::BuildError;

/// The options a build turns on: names of `option` entries of the
/// specification. Empty for the committed definition.
pub type Options = BTreeSet<String>;

/// Whether an entry that may name an option is part of a build with
/// `options`: one without an option always is.
pub fn wanted(option: &Option<String>, options: &Options) -> bool {
    option.as_ref().is_none_or(|name| options.contains(name))
}

/// The radial nerve's groove across the back of the humerus (constructed;
/// see `tissue-spec.toml`): levels are measured up the humerus's axis from
/// the lateral epicondyle.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrooveSpec {
    pub option: Option<String>,
    /// Level at which the groove reaches the medial border of the shaft.
    pub medial_level: FootprintNumber,
    /// Level at which it reaches the lateral border.
    pub lateral_level: FootprintNumber,
    /// Half the width of the strip along it bound to neither head.
    pub half_width: FootprintNumber,
}

/// Which side of the groove a head is bound on.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// Proximal and lateral of the groove (the lateral head).
    Above,
    /// Distal and medial of it (the medial head).
    Below,
}

/// A head's origin bound only on one side of the groove.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginBandSpec {
    pub option: Option<String>,
    pub muscle: String,
    pub side: Side,
    /// Lowest level bound, up the humerus's axis from the middle of the
    /// epicondyles.
    #[serde(default)]
    pub lowest: Option<FootprintNumber>,
    /// Places on the bone the head lies on but is not bound to.
    #[serde(default)]
    pub gaps: Vec<GapSpec>,
    /// Tissue round 13: whether the builder's fibre-span cut (the vertices
    /// nearer the insertion than the line muscle's fibres are long are left
    /// free) still applies after the band, in place of a lowest level.
    #[serde(default)]
    pub fibre_span: bool,
}

/// A gap in an origin: levels from `start` to `start + length` up the
/// humerus's axis from the olecranon tip, on the medial part of the shaft
/// (the medial `medial_share` of its width at each level).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GapSpec {
    pub name: String,
    pub start: FootprintNumber,
    pub length: FootprintNumber,
    /// The medial part of the shaft's width it covers, as a fraction.
    pub medial_share: f64,
    pub medial_share_note: String,
}

/// Where one head is tied to another through a shared sheet of tendon: its
/// vertices within the contact reach of the other's surface whose level up
/// the humerus's axis from the olecranon tip lies from `start` to `stop`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SheetSpec {
    pub option: Option<String>,
    pub name: String,
    pub from: String,
    pub into: String,
    pub start: FootprintNumber,
    pub stop: FootprintNumber,
}

/// The articularis cubiti, constructed (see the module description).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArticularisSpec {
    pub option: Option<String>,
    pub name: String,
    /// The muscle it is carved out of.
    pub carved_from: String,
    /// Its length along the humerus's axis, its width and its thickness.
    pub length: FootprintNumber,
    pub width: FootprintNumber,
    pub thickness: FootprintNumber,
    /// How far below the olecranon tip's level its lower end lies.
    pub below_tip: FootprintNumber,
    /// The area of its top that is bound to the humerus.
    pub origin_area: AreaSpec,
    pub fibres: ArticularisFibres,
    pub note: String,
}

/// An area in square millimetres with where it comes from.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AreaSpec {
    pub value_mm2: f64,
    pub kind: String,
    pub source: String,
    pub note: String,
}

/// The line muscle of the articularis cubiti.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArticularisFibres {
    pub optimal_fibre_length: FootprintNumber,
    /// Elbow flexion at which its fibres are at their optimal length, in
    /// degrees (every other joint at zero): this fixes its tendon slack
    /// length.
    pub optimal_at_deg: f64,
    pub optimal_at_kind: String,
    pub optimal_at_source: String,
    pub optimal_at_note: String,
}

/// The groove built on the atlas humerus.
pub struct Groove<'a> {
    spec: &'a GrooveSpec,
    lateral_epicondyle: Vector3<f64>,
    up: Vector3<f64>,
    /// Square to `up`, toward the lateral side.
    lateral: Vector3<f64>,
    /// Level and lateral coordinate of every humerus vertex, in metres.
    humerus: Vec<(f64, f64)>,
}

/// Half the height of the slab of the humerus whose vertices give the
/// shaft's borders at a level, in metres. Chosen: about a vertex spacing.
const BORDER_SLAB: f64 = 0.004;

/// Where a vertex lies on the back of the humerus.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// Across the shaft at that level, 0 at its medial border and 1 at its
    /// lateral border.
    pub across: f64,
    /// Distance from the groove's line in the unrolled back of the shaft,
    /// in metres: positive above it.
    pub from_groove: f64,
}

impl<'a> Groove<'a> {
    pub fn new(
        spec: &'a GrooveSpec,
        humerus: &TriangleMesh,
        lateral_epicondyle: Vector3<f64>,
        medial_epicondyle: Vector3<f64>,
        up: Vector3<f64>,
    ) -> Result<Self, BuildError> {
        let side = lateral_epicondyle - medial_epicondyle;
        let lateral = (side - up * side.dot(&up))
            .try_normalize(1e-12)
            .ok_or_else(|| BuildError::Atlas("the epicondyles lie on the humerus's axis".into()))?;
        let humerus = humerus
            .vertices()
            .iter()
            .map(|v| {
                (
                    (v - lateral_epicondyle).dot(&up),
                    (v - lateral_epicondyle).dot(&lateral),
                )
            })
            .collect();
        Ok(Self {
            spec,
            lateral_epicondyle,
            up,
            lateral,
            humerus,
        })
    }

    /// Where `vertex` lies; `None` at a level the humerus does not reach.
    pub fn place(&self, vertex: &Vector3<f64>) -> Option<Place> {
        let level = (vertex - self.lateral_epicondyle).dot(&self.up);
        let x = (vertex - self.lateral_epicondyle).dot(&self.lateral);
        let (low, high) = self
            .humerus
            .iter()
            .filter(|(h, _)| (h - level).abs() <= BORDER_SLAB)
            .fold(
                (f64::INFINITY, f64::NEG_INFINITY),
                |(low, high), &(_, x)| (low.min(x), high.max(x)),
            );
        let width = high - low;
        if width.is_nan() || width <= 1e-3 {
            return None;
        }
        let across = (x - low) / width;
        let (medial, lateral) = (
            self.spec.medial_level.value_mm * 1e-3,
            self.spec.lateral_level.value_mm * 1e-3,
        );
        let at = medial + (lateral - medial) * across;
        let slope = (lateral - medial) / width;
        Some(Place {
            across,
            from_groove: (level - at) / (1.0 + slope * slope).sqrt(),
        })
    }

    pub fn half_width(&self) -> f64 {
        self.spec.half_width.value_mm * 1e-3
    }
}

/// The part of `contact` (vertices of `surface`) that the band binds, the
/// counts of what each rule left free, and the rule as the definition
/// states it.
pub fn band_origin(
    band: &OriginBandSpec,
    groove: &Groove<'_>,
    surface: &Surface,
    contact: &[usize],
    epicondyles: &Vector3<f64>,
    olecranon: &Vector3<f64>,
    rule: &str,
) -> Result<(Vec<usize>, String, String), BuildError> {
    let up = groove.up;
    let (mut off_bone, mut strip, mut wrong_side, mut too_low) = (0.0, 0.0, 0.0, 0.0);
    let mut gaps = vec![0.0; band.gaps.len()];
    let mut kept = Vec::new();
    for &vertex in contact {
        let at = surface.mesh.vertices()[vertex];
        let area = surface.area[vertex];
        let Some(place) = groove.place(&at) else {
            off_bone += area;
            continue;
        };
        if place.from_groove.abs() < groove.half_width() {
            strip += area;
            continue;
        }
        let above = place.from_groove > 0.0;
        if above != (band.side == Side::Above) {
            wrong_side += area;
            continue;
        }
        if let Some(lowest) = &band.lowest {
            if (at - epicondyles).dot(&up) < lowest.value_mm * 1e-3 {
                too_low += area;
                continue;
            }
        }
        let level_from_tip = (at - olecranon).dot(&up);
        if let Some(gap) = band.gaps.iter().position(|gap| {
            let start = gap.start.value_mm * 1e-3;
            let stop = start + gap.length.value_mm * 1e-3;
            (start..=stop).contains(&level_from_tip) && place.across <= gap.medial_share
        }) {
            gaps[gap] += area;
            continue;
        }
        kept.push(vertex);
    }
    if kept.is_empty() {
        return Err(BuildError::Spec(format!(
            "origin band of `{}`: no part of its contact area is bound",
            band.muscle
        )));
    }
    let kept_area: f64 = kept.iter().map(|&v| surface.area[v]).sum();
    let total: f64 = contact.iter().map(|&v| surface.area[v]).sum();
    let side = match band.side {
        Side::Above => "above",
        Side::Below => "below",
    };
    let mut note = format!(
        "**{}** ({}): bound {:.1} of {:.1} cm² of its contact with the humerus, {side} \
         the radial groove; left free: {:.1} cm² on the strip along the groove, {:.1} cm² on the \
         other side of it, {:.1} cm² where no humerus lies at its level",
        band.muscle,
        band.option.as_deref().map_or_else(
            || "committed".to_string(),
            |option| format!("option `{option}`")
        ),
        kept_area * 1e4,
        total * 1e4,
        strip * 1e4,
        wrong_side * 1e4,
        off_bone * 1e4,
    );
    if let Some(lowest) = &band.lowest {
        note.push_str(&format!(
            ", {:.1} cm² below {:.1} mm above the middle of the epicondyles ({} `{}`: {})",
            too_low * 1e4,
            lowest.value_mm,
            lowest.kind,
            lowest.source,
            lowest.note
        ));
    }
    for (gap, area) in band.gaps.iter().zip(&gaps) {
        note.push_str(&format!(
            ", {:.1} cm² over the {} ({:.1} to {:.1} mm above the olecranon tip on the medial {:.0} \
             % of the shaft; start {} `{}`: {} Length {} `{}`: {} Share: {})",
            area * 1e4,
            gap.name,
            gap.start.value_mm,
            gap.start.value_mm + gap.length.value_mm,
            gap.medial_share * 100.0,
            gap.start.kind,
            gap.start.source,
            gap.start.note,
            gap.length.kind,
            gap.length.source,
            gap.length.note,
            gap.medial_share_note,
        ));
    }
    note.push('.');
    let rule = format!(
        "{rule}, where it lies {side} a strip {:.1} mm either side of the radial groove (a line \
         across the back of the shaft from the medial border {:.1} mm to the lateral border {:.1} \
         mm above the lateral epicondyle; {} `{}`, `{}`, `{}`){}{}",
        groove.spec.half_width.value_mm,
        groove.spec.medial_level.value_mm,
        groove.spec.lateral_level.value_mm,
        groove.spec.medial_level.kind,
        groove.spec.medial_level.source,
        groove.spec.lateral_level.source,
        groove.spec.half_width.source,
        band.lowest.as_ref().map_or(String::new(), |lowest| format!(
            ", from {} mm above the middle of the epicondyles (`{}`)",
            lowest.value_mm, lowest.source
        )),
        band.gaps.iter().fold(String::new(), |text, gap| format!(
            "{text}, less the {} (`{}`)",
            gap.name, gap.start.source
        )),
    );
    Ok((kept, rule, note))
}

/// The vertices of `from` tied into `into` by a sheet: within `reach` of
/// `into`'s surface, at a level from the olecranon tip within the sheet's
/// range, and not bound at either end of `from`.
pub fn sheet_vertices(
    sheet: &SheetSpec,
    from: &Surface,
    into: &TriangleMesh,
    ends: &[usize],
    olecranon: &Vector3<f64>,
    up: &Vector3<f64>,
    reach: f64,
) -> Result<Vec<usize>, BuildError> {
    let search = Bvh::build(into)
        .map_err(|error| BuildError::Atlas(format!("sheet `{}`: {error}", sheet.name)))?;
    let (start, stop) = (sheet.start.value_mm * 1e-3, sheet.stop.value_mm * 1e-3);
    Ok((0..from.mesh.vertices().len())
        .filter(|v| from.is_main(*v) && !ends.contains(v))
        .filter(|&v| {
            let at = from.mesh.vertices()[v];
            (start..=stop).contains(&(at - olecranon).dot(up))
                && search.closest_point_within(&at, reach).is_some()
        })
        .collect())
}

/// Rows of the articularis's slab along its length, and columns across.
const SLAB_ROWS: usize = 20;
const SLAB_COLUMNS: usize = 16;
/// Gap left between the slab's deep face and the bone, in metres. Chosen:
/// inside the contact reach, so its deep face lies on the bone.
const SLAB_GAP: f64 = 0.0005;
/// How far behind and in front of the olecranon tip the deep face is looked
/// for, in metres, and the step of the search.
const SLAB_SEARCH: f64 = 0.030;
const SLAB_STEP: f64 = 0.00025;
/// How far in front of or behind the middle of its row the deep face is
/// looked for off the middle, in metres. Chosen.
const SLAB_SIDE_REACH: f64 = 0.008;
/// Clearance left between the slab and the medial head carved off it, in
/// metres, and the depth below the medial head's deep surface over which
/// the carving fades out. Chosen.
const CARVE_CLEARANCE: f64 = 0.001;
const CARVE_DEPTH: f64 = 0.020;
/// How far beyond the slab's outline the carving fades out, in metres.
/// Chosen.
const CARVE_FADE: f64 = 0.004;

/// The articularis cubiti as built: its surface (in the atlas pose), its
/// bound vertices, its line muscle, what the carving did to the muscle it
/// was carved from, and the report's line.
pub struct Articularis {
    pub mesh: TriangleMesh,
    pub origin: Vec<usize>,
    pub insertion: Vec<usize>,
    /// The carved muscle's surface.
    pub carved: TriangleMesh,
    pub note: String,
}

/// The frame the slab is laid out in: its corner at the olecranon tip, up the humerus, and
/// across (lateral or medial; only its sense differs).
struct Frame {
    origin: Vector3<f64>,
    up: Vector3<f64>,
    across: Vector3<f64>,
}

/// Builds the articularis cubiti (see [`ArticularisSpec`]) on `bones` (the
/// humerus and the ulna together) above the olecranon tip, and carves the
/// muscle `carved` (with its bound vertices `fixed`, which are not moved)
/// off it.
#[allow(clippy::too_many_arguments)]
pub fn articularis(
    spec: &ArticularisSpec,
    bones: &Bone,
    humerus: &Bone,
    ulna: &Bone,
    olecranon: Vector3<f64>,
    up: Vector3<f64>,
    carved: &TriangleMesh,
    fixed: &[bool],
    reach: f64,
) -> Result<Articularis, BuildError> {
    let fail = |message: String| BuildError::Spec(format!("`{}`: {message}", spec.name));
    let back = (-Vector3::x() + up * up.x)
        .try_normalize(1e-12)
        .ok_or_else(|| fail("the humerus's axis runs forward".into()))?;
    let frame = Frame {
        origin: olecranon,
        up,
        across: up.cross(&back),
    };
    let (length, width, thickness, below) = (
        spec.length.value_mm * 1e-3,
        spec.width.value_mm * 1e-3,
        spec.thickness.value_mm * 1e-3,
        spec.below_tip.value_mm * 1e-3,
    );
    let level = |row: usize| -below + length * row as f64 / SLAB_ROWS as f64;
    let side = |column: usize| width * (column as f64 / SLAB_COLUMNS as f64 - 0.5);
    // The deep face: at each point of the grid, the bone's hindmost surface
    // behind it, found by stepping forward from behind; off the middle of a
    // row it is looked for only within SLAB_SIDE_REACH of the middle's
    // depth (beside a narrow shaft the bone curves away forward), and where
    // none is found there the face is laid at the middle's depth.
    let hindmost = |base: Vector3<f64>, from: f64, to: f64| -> Option<f64> {
        let mut depth = from;
        while depth > to {
            if bones.signed_distance(&(base + back * depth)) <= 0.0 {
                return Some(depth + SLAB_STEP);
            }
            depth -= SLAB_STEP;
        }
        None
    };
    let mut deep = Vec::with_capacity((SLAB_ROWS + 1) * (SLAB_COLUMNS + 1));
    let mut flat = 0;
    for row in 0..=SLAB_ROWS {
        let at = |column: usize| frame.origin + frame.up * level(row) + frame.across * side(column);
        let middle =
            hindmost(at(SLAB_COLUMNS / 2), SLAB_SEARCH, -SLAB_SEARCH).ok_or_else(|| {
                fail(format!(
                    "no bone behind the middle of its row {:.1} mm above the olecranon tip",
                    level(row) * 1e3
                ))
            })?;
        for column in 0..=SLAB_COLUMNS {
            let depth = hindmost(
                at(column),
                middle + SLAB_SIDE_REACH,
                middle - SLAB_SIDE_REACH,
            )
            .unwrap_or_else(|| {
                flat += 1;
                middle
            });
            deep.push(at(column) + back * (depth + SLAB_GAP));
        }
    }
    let index = |row: usize, column: usize| (row * (SLAB_COLUMNS + 1) + column) as u32;
    let count = deep.len() as u32;
    let mut vertices = deep.clone();
    vertices.extend(deep.iter().map(|p| p + back * thickness));
    let mut triangles = Vec::new();
    for row in 0..SLAB_ROWS {
        for column in 0..SLAB_COLUMNS {
            let (a, b, c, d) = (
                index(row, column),
                index(row, column + 1),
                index(row + 1, column + 1),
                index(row + 1, column),
            );
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
            triangles.push([a + count, c + count, b + count]);
            triangles.push([a + count, d + count, c + count]);
        }
    }
    // The walls, along the deep face's outline in the sense its triangles
    // run it.
    let mut outline = Vec::new();
    for column in 0..SLAB_COLUMNS {
        outline.push((index(0, column), index(0, column + 1)));
    }
    for row in 0..SLAB_ROWS {
        outline.push((index(row, SLAB_COLUMNS), index(row + 1, SLAB_COLUMNS)));
    }
    for column in (0..SLAB_COLUMNS).rev() {
        outline.push((index(SLAB_ROWS, column + 1), index(SLAB_ROWS, column)));
    }
    for row in (0..SLAB_ROWS).rev() {
        outline.push((index(row + 1, 0), index(row, 0)));
    }
    for (p, q) in outline {
        triangles.push([q, p, p + count]);
        triangles.push([q, p + count, q + count]);
    }
    let mut mesh =
        TriangleMesh::new(vertices, triangles).map_err(|error| fail(error.to_string()))?;
    if mesh.signed_volume() < 0.0 {
        mesh = mesh.flipped();
    }
    if !mesh.topology().is_closed_and_oriented() {
        return Err(fail("its slab is not closed".into()));
    }
    let surface = Surface::new(mesh.clone());

    // Its origin: the deep face's vertices on the humerus, row by row from
    // the top, until they hold the area stated; its insertion: every
    // vertex on the ulna.
    let target = spec.origin_area.value_mm2 * 1e-6;
    let on_humerus = surface.touching(humerus, reach);
    let mut origin = Vec::new();
    let mut origin_area = 0.0;
    for row in (0..=SLAB_ROWS).rev() {
        if origin_area >= target {
            break;
        }
        for column in 0..=SLAB_COLUMNS {
            let vertex = index(row, column) as usize;
            if on_humerus.contains(&vertex) {
                origin.push(vertex);
                origin_area += surface.area[vertex];
            }
        }
    }
    let insertion: Vec<usize> = surface
        .touching(ulna, reach)
        .into_iter()
        .filter(|v| !origin.contains(v))
        .collect();
    if origin.is_empty() || insertion.is_empty() {
        return Err(fail(format!(
            "its slab lies on the humerus at {} and on the ulna at {} vertices",
            on_humerus.len(),
            insertion.len()
        )));
    }
    let insertion_area: f64 = insertion.iter().map(|&v| surface.area[v]).sum();

    // The carving: the carved muscle's vertices over the slab's outline
    // are moved back off the slab, by its thickness and a clearance where
    // they lie on the bone, fading to nothing CARVE_DEPTH deeper into the
    // muscle and CARVE_FADE beyond the outline.
    let deep_at = |h: f64, a: f64| -> Vector3<f64> {
        let r = ((h + below) / length * SLAB_ROWS as f64).clamp(0.0, SLAB_ROWS as f64);
        let c = ((a / width + 0.5) * SLAB_COLUMNS as f64).clamp(0.0, SLAB_COLUMNS as f64);
        let (r0, c0) = (
            (r.floor() as usize).min(SLAB_ROWS - 1),
            (c.floor() as usize).min(SLAB_COLUMNS - 1),
        );
        let (fr, fc) = (r - r0 as f64, c - c0 as f64);
        let at = |row: usize, column: usize| deep[index(row, column) as usize];
        at(r0, c0) * ((1.0 - fr) * (1.0 - fc))
            + at(r0, c0 + 1) * ((1.0 - fr) * fc)
            + at(r0 + 1, c0) * (fr * (1.0 - fc))
            + at(r0 + 1, c0 + 1) * (fr * fc)
    };
    let lift = thickness + CARVE_CLEARANCE;
    let mut positions = carved.vertices().to_vec();
    let mut moved = 0;
    for (vertex, position) in positions.iter_mut().enumerate() {
        if fixed[vertex] {
            continue;
        }
        let relative = *position - frame.origin;
        let (h, a) = (relative.dot(&frame.up), relative.dot(&frame.across));
        let outside = ((-below - h).max(h - (length - below)))
            .max(a.abs() - 0.5 * width)
            .max(0.0);
        if outside >= CARVE_FADE {
            continue;
        }
        let depth = (*position - deep_at(h, a)).dot(&back);
        if !(-CARVE_DEPTH..CARVE_DEPTH).contains(&depth) {
            continue;
        }
        let share = (1.0 - outside / CARVE_FADE) * (1.0 - depth.max(0.0) / CARVE_DEPTH);
        *position += back * (lift * share);
        moved += 1;
    }
    let carved_mesh = TriangleMesh::new(positions, carved.triangles().to_vec())
        .map_err(|error| fail(error.to_string()))?;
    let note = format!(
        "**{}** (option `{}`) — constructed: a slab {:.0} mm long up the humerus's axis (from \
         {:.0} mm below the olecranon tip's level), {:.0} mm wide and {:.0} mm thick, its deep face \
         laid {:.1} mm off the hindmost bone (humerus or ulna) on a grid of {} by {} points ({} \
         of them, beside the shaft, at the depth of their row's middle); volume {:.2} cm³, {} \
         vertices. Origin: the top rows of its deep face on the humerus, {} vertices, \
         {:.0} mm² (stated {:.0} mm², {} `{}`: {}). Insertion: where it lies on the ulna, {} \
         vertices, {:.0} mm². Carved out of `{}`: {} vertices moved back by up to {:.1} mm, its \
         volume {:.2} → {:.2} cm³. {}",
        spec.name,
        spec.option.as_deref().unwrap_or(""),
        length * 1e3,
        below * 1e3,
        width * 1e3,
        thickness * 1e3,
        SLAB_GAP * 1e3,
        SLAB_ROWS + 1,
        SLAB_COLUMNS + 1,
        flat,
        mesh.signed_volume() * 1e6,
        mesh.vertices().len(),
        origin.len(),
        origin_area * 1e6,
        spec.origin_area.value_mm2,
        spec.origin_area.kind,
        spec.origin_area.source,
        spec.origin_area.note,
        insertion.len(),
        insertion_area * 1e6,
        spec.carved_from,
        moved,
        lift * 1e3,
        carved.signed_volume() * 1e6,
        carved_mesh.signed_volume() * 1e6,
        spec.note,
    );
    Ok(Articularis {
        mesh,
        origin,
        insertion,
        carved: carved_mesh,
        note,
    })
}

/// The line muscle of the articularis: from the centre of its origin on
/// the humerus to the centre of its insertion on the ulna, straight (see
/// below), with the peak force of its
/// volume at the specific tension, its optimal fibre length and no
/// pennation, and the tendon slack length that puts its fibres at their
/// optimal length at the stated elbow angle.
#[allow(clippy::too_many_arguments)]
pub fn articularis_line(
    spec: &ArticularisSpec,
    arm: &biomech_arm::definition::ArmDefinition,
    origin: Vector3<f64>,
    insertion: Vector3<f64>,
    volume: f64,
    specific_tension: f64,
    tension_source: &str,
) -> Result<MuscleDefinition, BuildError> {
    let fail = |message: String| BuildError::Spec(format!("`{}`: {message}", spec.name));
    let carved = arm
        .muscles
        .iter()
        .find(|m| m.name == spec.carved_from)
        .ok_or_else(|| fail(format!("the arm has no muscle `{}`", spec.carved_from)))?;
    let optimal = spec.fibres.optimal_fibre_length.value_mm * 1e-3;
    // No wrapping surface: the carved muscle's (a cylinder about the elbow's
    // axis) is wider than the olecranon tip lies from the axis, so the
    // insertion would lie inside it. The body, not this line, is kept out
    // of the bone.
    let wraps: Vec<WrapDefinition> = Vec::new();
    let round = |v: f64| (v * 1e10).round() / 1e10;
    let mut line = MuscleDefinition {
        parts: Vec::new(),
        slack_end: None,
        name: spec.name.clone(),
        peak_force: round(specific_tension * volume / optimal),
        optimal_fibre_length: optimal,
        tendon_slack_length: 0.001,
        pennation: 0.0,
        tendon_strain_at_peak_force: carved.tendon_strain_at_peak_force,
        points: vec![
            PointDefinition {
                body: carved.points[0].body.clone(),
                at: [round(origin.x), round(origin.y), round(origin.z)],
            },
            PointDefinition {
                body: carved
                    .points
                    .last()
                    .map(|p| p.body.clone())
                    .ok_or_else(|| fail("the carved muscle has no path".into()))?,
                at: [round(insertion.x), round(insertion.y), round(insertion.z)],
            },
        ],
        wraps,
        provenance: Vec::new(),
    };
    let mut probe = arm.clone();
    probe.muscles.push(line.clone());
    let assembled = biomech_arm::Arm::assemble_as_drawn(probe, biomech::model::Tendon::Rigid)
        .map_err(|error| fail(error.to_string()))?;
    let index = assembled
        .muscle(&spec.name)
        .ok_or_else(|| fail("not assembled".into()))?;
    let mut q = nalgebra::DVector::zeros(assembled.coordinates.len());
    let elbow = assembled
        .coordinate("elbow_flexion")
        .ok_or_else(|| fail("the arm has no elbow_flexion".into()))?;
    q[elbow] = spec.fibres.optimal_at_deg.to_radians();
    let path = assembled.model.muscles()[index]
        .path
        .state(assembled.model.skeleton(), &q)
        .map_err(|error| fail(error.to_string()))?
        .length;
    let slack = path - optimal;
    if slack <= 0.001 {
        return Err(fail(format!(
            "its path at {}° is {:.1} mm, no longer than its fibres",
            spec.fibres.optimal_at_deg,
            path * 1e3
        )));
    }
    line.tendon_slack_length = round(slack);
    line.provenance = vec![
        Provenance {
            of: "optimal_fibre_length, pennation".into(),
            kind: spec.fibres.optimal_fibre_length.kind.clone(),
            source: spec.fibres.optimal_fibre_length.source.clone(),
            note: spec.fibres.optimal_fibre_length.note.clone(),
        },
        Provenance {
            of: "peak_force".into(),
            kind: "derived".into(),
            source: tension_source.into(),
            note: format!(
                "The specific tension times the volume of the constructed slab ({:.2} cm³) over \
                 the optimal fibre length.",
                volume * 1e6
            ),
        },
        Provenance {
            of: "path".into(),
            kind: "constructed".into(),
            source: String::new(),
            note: format!(
                "From the centre of the slab's origin on the humerus to the centre of its \
                 insertion on the ulna, straight: the wrapping cylinder of `{}` is wider than \
                 the olecranon tip lies from the elbow's axis.",
                spec.carved_from
            ),
        },
        Provenance {
            of: "tendon_slack_length".into(),
            kind: spec.fibres.optimal_at_kind.clone(),
            source: spec.fibres.optimal_at_source.clone(),
            note: format!(
                "The path length at {}° of elbow flexion ({:.1} mm) less the optimal fibre \
                 length. {}",
                spec.fibres.optimal_at_deg,
                path * 1e3,
                spec.fibres.optimal_at_note
            ),
        },
    ];
    Ok(line)
}
