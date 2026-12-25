//! The inputs of the three-dimensional muscles (`models/arm/tissue.json`),
//! measured on the atlas's muscle surfaces.
//!
//! For each muscle named in the hand-written `models/arm/tissue-spec.toml`
//! this step writes the muscle's atlas surface in the model's world frame
//! and the vertices of that surface that lie on what the muscle is attached
//! to, found by the rule the line muscles' attachments use
//! ([`crate::muscles`]): the surface lies on a bone where it comes within
//! the contact reach of the bone's surface or is inside it; an attachment
//! by a tendon that runs along the bone is only the far end of that area.
//! It also writes the surfaces of the bones the muscles press on, and the
//! material constants with their sources.
//!
//! The bodies themselves are not built here. They are built from this file
//! when they are needed, at whatever lattice spacing is asked for
//! (`biomech_arm::tissue_arm`); the report written beside the file
//! (`tissue-report.md`) shows what that gives at one spacing.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{self, BodySettings};
use biomech_arm::tissue_definition::{
    AponeurosisDefinition, AttachedTo, AttachmentDefinition, Constant, InternalTendonDefinition,
    InternalTendonFace, SurfaceDefinition, TissueBoneDefinition, TissueConstants, TissueDefinition,
    TissueMuscleDefinition, TissueSeptumDefinition, TISSUE_SCHEMA,
};
use biomech_arm::Arm;
use nalgebra::Vector3;
use serde::Deserialize;

use crate::atlas::Atlas;
use crate::surface::{Bone, Surface};
use crate::tissue_overlap;
use crate::{emit, read, BuildError};

/// Lattice spacing of the bodies described in the report, in metres.
const REPORT_SPACING: f64 = 0.005;

/// The hand-written specification of the tissue bodies.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TissueSpec {
    contact_reach_mm: f64,
    tendon_end_mm: f64,
    constants: ConstantsSpec,
    bones: Vec<BoneSpec>,
    muscles: Vec<MuscleSpec>,
    /// Where on the ulna an insertion, or on the humerus an origin, is
    /// bound, from dissection.
    #[serde(default)]
    footprints: Vec<FootprintSpec>,
    /// Free tendons whose atlas surface is thicker than measured, thinned
    /// to the measured cross-section.
    #[serde(default)]
    tendons: Vec<TendonSpec>,
    /// Sheets fixed to a bone from which muscles arise: the intermuscular
    /// septa of the arm.
    #[serde(default)]
    septa: Vec<SeptumSpec>,
    /// Tissue round 12 (R14a), each behind its option ([`triceps`]): the
    /// radial nerve's groove, the heads of triceps bound only on their side
    /// of it, the heads tied through their shared sheets, and the
    /// articularis cubiti.
    #[serde(default)]
    radial_groove: Option<triceps::GrooveSpec>,
    #[serde(default)]
    origin_bands: Vec<triceps::OriginBandSpec>,
    #[serde(default)]
    sheets: Vec<triceps::SheetSpec>,
    #[serde(default)]
    articularis: Option<triceps::ArticularisSpec>,
    /// Tissue round 11 (R14b), each behind its option: thin aponeuroses in
    /// place of a muscle's slab of tendon cubes.
    #[serde(default)]
    aponeuroses: Vec<AponeurosisSpec>,
    /// Tissue round 11 (R14b rank 3), behind its option: the brachial fascia
    /// over the free surfaces of the muscles named.
    #[serde(default)]
    fascia: Vec<FasciaSpec>,
    /// Tissue round 16, each behind its option: another reach of a
    /// muscle's internal tendon from its insertion.
    #[serde(default)]
    tendon_reaches: Vec<TendonReachSpec>,
    /// Tissue round 16, each behind its option: a muscle left free to slide
    /// on a bone its entry holds it to (`held_on`).
    #[serde(default)]
    slides: Vec<SlideSpec>,
    /// Issue I51, each behind its option: a muscle's free tendon carried as
    /// a line in place of cubes.
    #[serde(default)]
    free_tendons: Vec<FreeTendonSpec>,
}

/// Issue I51: a muscle whose body ends at its musculotendinous junction,
/// its free tendon running on as a line to its insertion, behind an option.
/// A tendon a few millimetres thick on 8 mm cubes, held over its footprint,
/// is a clamped beam: it bends far less than the tendon does and pulls the
/// muscle's line of action toward the joint. A line has no bending
/// stiffness.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FreeTendonSpec {
    option: String,
    muscle: String,
    from_insertion_mm: f64,
    source: String,
    note: String,
}

/// Tissue round 16: a muscle no longer held to a bone it lies on, behind an
/// option; it slides there, kept out of the bone by contact.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SlideSpec {
    option: String,
    muscle: String,
    bone: String,
    source: String,
    note: String,
}

/// Tissue round 16: the reach of a muscle's internal tendon from its
/// insertion, in place of the reach its entry gives, behind an option.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TendonReachSpec {
    option: String,
    muscle: String,
    from_insertion: FootprintNumber,
}

mod channel_walls;
pub(crate) mod remeshing;
mod size;
mod triceps;
pub use triceps::Options;

/// Tissue round 14: each muscle's volume factor from `spec.toml`
/// (`size.volume_factor`), by name; a muscle not named keeps its atlas size.
pub type Sizes = BTreeMap<String, f64>;

/// An intermuscular septum, constructed as a rigid sheet carried by its
/// bone (`tissue-spec.toml`; R10a's stage 1). It runs up the ridge of the
/// bone on the side of the epicondyle `from`, from that epicondyle's level
/// to `top` above it along the humerus's axis, and reaches out from the
/// ridge, square to the axis toward that side, as far as the muscles that
/// lie against it do. The muscles named arise from it: their vertices
/// within the contact reach of the sheet are part of their origins.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SeptumSpec {
    /// Tissue round 16: the build option the septum is behind, if any.
    #[serde(default)]
    option: Option<String>,
    /// Tissue round 16: whether the muscles named arise from it (round 9's
    /// septal origins); without, they only set how far it reaches out.
    #[serde(default = "septal_origins")]
    origins: bool,
    /// Tissue round 16: the septum as a rigid obstacle of this thickness,
    /// carried by its bone, that the muscles are kept out of: a closed slab
    /// about its sheet. None leaves it a sheet for origins only.
    #[serde(default)]
    obstacle_thickness: Option<FootprintNumber>,
    name: String,
    bone: String,
    from: String,
    top: FootprintNumber,
    muscles: Vec<String>,
    /// The registry id that says these muscles arise from it.
    muscles_source: String,
    note: String,
}

/// Round 9's septa: the muscles named arise from the sheet.
fn septal_origins() -> bool {
    true
}

/// Levels of a septum's construction, in metres apart. Chosen: about a
/// vertex spacing of the atlas humerus.
const SEPTUM_STEP: f64 = 0.004;
/// Half the height of the slab of the bone and of the muscles a level is
/// read from, in metres. Chosen.
const SEPTUM_SLAB: f64 = 0.004;
/// Muscles' vertices within this distance of a septum's plane, in metres,
/// say how far out it reaches. Chosen.
const SEPTUM_BAND: f64 = 0.005;
/// Least and greatest reach of a septum from its ridge, in metres. Chosen.
const SEPTUM_WIDTH: (f64, f64) = (0.002, 0.030);
/// Strips across a septum. Chosen.
const SEPTUM_ACROSS: usize = 4;

/// A septum built from its specification: its sheet, the sheet's closest
/// point search, and what the report says of it.
struct Septum<'a> {
    spec: &'a SeptumSpec,
    sheet: TriangleMesh,
    search: biomech::geometry::bvh::Bvh,
    note: String,
    /// The direction square to the sheet (tissue round 16).
    normal: Vector3<f64>,
}

impl Septum<'_> {
    /// Tissue round 16: the closed slab of `thickness` metres about the
    /// sheet, for an obstacle: the sheet's grid moved half the thickness
    /// either way along its normals, the two faces joined round their edges,
    /// with outward normals.
    fn slab(&self, thickness: f64) -> Result<TriangleMesh, BuildError> {
        let stride = SEPTUM_ACROSS + 1;
        let sheet = self.sheet.vertices();
        let rows = sheet.len() / stride;
        // Each vertex moves along the sheet's own normal there (the
        // sheet's rows tilt where the ridge does), so that the slab is the
        // thickness asked for square to the sheet; a vertex of no normal
        // takes the construction's.
        let normals: Vec<Vector3<f64>> = self
            .sheet
            .vertex_normals()
            .into_iter()
            .map(|n| {
                let n = if n.norm() > 0.5 { n } else { self.normal };
                if n.dot(&self.normal) < 0.0 {
                    -n
                } else {
                    n
                }
            })
            .collect();
        let count = sheet.len() as u32;
        let mut vertices: Vec<Vector3<f64>> = sheet
            .iter()
            .zip(&normals)
            .map(|(v, n)| v + n * (0.5 * thickness))
            .collect();
        vertices.extend(
            sheet
                .iter()
                .zip(&normals)
                .map(|(v, n)| v - n * (0.5 * thickness)),
        );
        let at = |k: usize, j: usize| (k * stride + j) as u32;
        let mut triangles = Vec::new();
        // The faces: the sheet's own triangles on one side, reversed on the
        // other.
        for t in self.sheet.triangles() {
            triangles.push([t[0], t[1], t[2]]);
            triangles.push([t[0] + count, t[2] + count, t[1] + count]);
        }
        // The rim: each edge of the grid's boundary, in the direction the
        // first face's triangles run along it, as a quad between the faces
        // (whose triangles run along it the other way).
        let mut rim: Vec<(u32, u32)> = Vec::new();
        for j in 0..SEPTUM_ACROSS {
            rim.push((at(0, j), at(0, j + 1)));
            rim.push((at(rows - 1, j + 1), at(rows - 1, j)));
        }
        for k in 0..rows - 1 {
            rim.push((at(k + 1, 0), at(k, 0)));
            rim.push((at(k, SEPTUM_ACROSS), at(k + 1, SEPTUM_ACROSS)));
        }
        for (a, b) in rim {
            triangles.push([a, a + count, b + count]);
            triangles.push([a, b + count, b]);
        }
        let mesh = TriangleMesh::new(vertices, triangles)
            .map_err(|error| BuildError::Atlas(format!("septum `{}`: {error}", self.spec.name)))?;
        if !mesh.topology().is_closed_and_oriented() {
            return Err(BuildError::Atlas(format!(
                "septum `{}`: its slab is not closed and oriented",
                self.spec.name
            )));
        }
        // Outward normals: a closed mesh of negative signed volume is turned
        // inside out.
        Ok(if mesh.signed_volume() < 0.0 {
            mesh.flipped()
        } else {
            mesh
        })
    }
}

/// Constructs a septum on `bone` (see [`SeptumSpec`]): `point` is the
/// epicondyle it starts from, `outward` the direction toward that side,
/// `axis` up the humerus, and `muscles` the surfaces of the muscles it may
/// reach out between.
fn septum<'a>(
    spec: &'a SeptumSpec,
    bone: &TriangleMesh,
    point: &Vector3<f64>,
    outward: &Vector3<f64>,
    axis: &Vector3<f64>,
    muscles: &[&TriangleMesh],
) -> Result<Septum<'a>, BuildError> {
    let side = (outward - axis * outward.dot(axis))
        .try_normalize(1e-12)
        .ok_or_else(|| BuildError::Atlas(format!("septum `{}`: no side", spec.name)))?;
    let across = axis.cross(&side);
    let top = spec.top.value_mm * 1e-3;
    let levels = (top / SEPTUM_STEP).ceil().max(1.0) as usize;
    let mut rows: Vec<(Vector3<f64>, f64)> = Vec::new();
    for k in 0..=levels {
        let level = top * k as f64 / levels as f64;
        let height = |v: &Vector3<f64>| (v - point).dot(axis) - level;
        let ridge = bone
            .vertices()
            .iter()
            .filter(|v| height(v).abs() <= SEPTUM_SLAB)
            .max_by(|a, b| a.dot(&side).total_cmp(&b.dot(&side)))
            .copied()
            .ok_or_else(|| {
                BuildError::Atlas(format!(
                    "septum `{}`: no bone at {:.0} mm",
                    spec.name,
                    level * 1e3
                ))
            })?;
        // Put on the level, so the rows are evenly spaced.
        let ridge = ridge - axis * height(&ridge);
        let width = muscles
            .iter()
            .flat_map(|mesh| mesh.vertices())
            .filter(|v| {
                height(v).abs() <= SEPTUM_SLAB && (*v - ridge).dot(&across).abs() <= SEPTUM_BAND
            })
            .map(|v| (v - ridge).dot(&side))
            .fold(SEPTUM_WIDTH.0, f64::max)
            .min(SEPTUM_WIDTH.1);
        rows.push((ridge, width));
    }
    let mut vertices = Vec::new();
    for (ridge, width) in &rows {
        for j in 0..=SEPTUM_ACROSS {
            vertices.push(ridge + side * (width * j as f64 / SEPTUM_ACROSS as f64));
        }
    }
    let stride = (SEPTUM_ACROSS + 1) as u32;
    let mut triangles = Vec::new();
    for k in 0..rows.len().saturating_sub(1) as u32 {
        for j in 0..SEPTUM_ACROSS as u32 {
            let (a, b) = (k * stride + j, k * stride + j + 1);
            let (c, d) = (a + stride, b + stride);
            triangles.push([a, b, d]);
            triangles.push([a, d, c]);
        }
    }
    let sheet = TriangleMesh::new(vertices, triangles)
        .map_err(|error| BuildError::Atlas(format!("septum `{}`: {error}", spec.name)))?;
    let search = biomech::geometry::bvh::Bvh::build(&sheet)
        .map_err(|error| BuildError::Atlas(format!("septum `{}`: {error}", spec.name)))?;
    let widths: Vec<f64> = rows.iter().map(|(_, w)| *w).collect();
    let note = format!(
        "**{}** — on the {}, from the level of the {} to {:.1} mm above it along the humerus's \
         axis, {} rows {:.0} mm apart; it reaches {:.1} to {:.1} mm (mean {:.1} mm) out from the \
         ridge, area {:.1} cm² (one side). {} (top: {} `{}`; the muscles that arise from it: \
         `{}`.)",
        spec.name,
        spec.bone,
        spec.from.replace('_', " "),
        spec.top.value_mm,
        rows.len(),
        top / levels as f64 * 1e3,
        widths.iter().copied().fold(f64::INFINITY, f64::min) * 1e3,
        widths.iter().copied().fold(0.0, f64::max) * 1e3,
        widths.iter().sum::<f64>() / widths.len() as f64 * 1e3,
        sheet.surface_area() * 1e4,
        spec.note,
        spec.top.kind,
        spec.top.source,
        spec.muscles_source,
    );
    Ok(Septum {
        spec,
        sheet,
        search,
        note,
        normal: across,
    })
}

/// A free tendon thinned to its measured cross-section: the part of the
/// muscle's surface below `below` (measured up the humerus's axis from the
/// middle of the epicondyles), less its ends, is drawn in toward the centre
/// of each cross-section square to that axis until the section has `area`,
/// the change fading over `blend` above it. See `tissue-spec.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TendonSpec {
    muscle: String,
    below: FootprintNumber,
    blend: FootprintNumber,
    area: AreaNumber,
}

/// An area, in square millimetres, with where it comes from.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AreaNumber {
    value_mm2: f64,
    kind: String,
    source: String,
    note: String,
}

/// The cross-section of a closed surface in the plane through `origin +
/// level * axis` square to `axis`: its area and its centre (on the plane);
/// `None` where the plane misses it.
fn section(
    mesh: &TriangleMesh,
    origin: &Vector3<f64>,
    axis: &Vector3<f64>,
    level: f64,
) -> Option<(f64, Vector3<f64>)> {
    let height = |p: &Vector3<f64>| (p - origin).dot(axis) - level;
    let centre_of_plane = origin + axis * level;
    let (mut area, mut moment) = (0.0, Vector3::zeros());
    for index in 0..mesh.triangles().len() {
        let corners = mesh.triangle(index);
        let heights = corners.map(|p| height(&p));
        // The segment where the plane cuts the triangle.
        let mut cut = Vec::new();
        for k in 0..3 {
            let (a, b) = (k, (k + 1) % 3);
            if (heights[a] < 0.0) != (heights[b] < 0.0) {
                let t = heights[a] / (heights[a] - heights[b]);
                cut.push(corners[a] + (corners[b] - corners[a]) * t);
            }
        }
        // Tissue round 14: turned by the triangle's own orientation (along
        // axis × normal), so that every segment of a closed section turns
        // the same way. The order the edges run in, used before, turns a
        // segment one way or the other depending on which corner lies alone
        // on its side of the plane; the sections of the atlas surfaces then
        // partly cancelled (brachialis's largest 3.5 cm² for 7.2 cm²).
        let normal = (corners[1] - corners[0]).cross(&(corners[2] - corners[0]));
        if let [p, q] = cut.as_mut_slice() {
            if (*q - *p).dot(&axis.cross(&normal)) < 0.0 {
                std::mem::swap(p, q);
            }
        }
        if let [p, q] = cut.as_slice() {
            let (u, v) = (p - centre_of_plane, q - centre_of_plane);
            let signed = 0.5 * u.cross(&v).dot(axis);
            area += signed;
            moment += (u + v) / 3.0 * signed;
        }
    }
    (area.abs() > 1e-12).then(|| (area.abs(), centre_of_plane + moment / area))
}

/// `mesh` with its tendon thinned as `tendon` says: the vertices below the
/// level (and fading over the blend above it), less `fixed` ones, moved in
/// toward the centre of their cross-section so that it has the measured
/// area. Returns the mesh, which vertices moved, and the range of the
/// sections' areas before and after over the thinned part, in square
/// metres.
#[allow(clippy::type_complexity)]
fn thinned(
    mesh: &TriangleMesh,
    fixed: &[bool],
    origin: &Vector3<f64>,
    axis: &Vector3<f64>,
    tendon: &TendonSpec,
) -> Result<(TriangleMesh, Vec<bool>, (f64, f64), (f64, f64)), BuildError> {
    let below = tendon.below.value_mm * 1e-3;
    let blend = tendon.blend.value_mm * 1e-3;
    let target = tendon.area.value_mm2 * 1e-6;
    let mut positions = mesh.vertices().to_vec();
    let mut moved = vec![false; positions.len()];
    let (mut before, mut lowest) = ((f64::INFINITY, 0.0_f64), f64::INFINITY);
    for (v, vertex) in mesh.vertices().iter().enumerate() {
        let level = (vertex - origin).dot(axis);
        if fixed[v] || level > below + blend {
            continue;
        }
        let Some((area, centre)) = section(mesh, origin, axis, level) else {
            continue;
        };
        if level <= below {
            before = (before.0.min(area), before.1.max(area));
            lowest = lowest.min(level);
        }
        if area <= target {
            continue;
        }
        let full = (target / area).sqrt();
        let share = if level <= below {
            1.0
        } else {
            1.0 - (level - below) / blend
        };
        let scale = 1.0 + (full - 1.0) * share;
        positions[v] = centre + (vertex - centre) * scale;
        moved[v] = true;
    }
    let thin = TriangleMesh::new(positions, mesh.triangles().to_vec())
        .map_err(|error| BuildError::Atlas(format!("a thinned tendon: {error}")))?;
    let mut after = (f64::INFINITY, 0.0_f64);
    if lowest.is_finite() {
        let steps = 20;
        for k in 0..=steps {
            let level = lowest + (below - lowest) * f64::from(k) / f64::from(steps);
            if let Some((area, _)) = section(&thin, origin, axis, level) {
                after = (after.0.min(area), after.1.max(area));
            }
        }
    }
    Ok((thin, moved, before, after))
}

/// The part of an attachment's contact area that binds to bone: the
/// vertices whose distance from a landmark, measured along its bone's axis,
/// lies between `start_mm` and `start_mm + length_mm` (no far limit without
/// a length). See `tissue-spec.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FootprintSpec {
    /// Tissue round 16: the build option the footprint is behind, if any
    /// (a variant's; none for the committed model).
    #[serde(default)]
    option: Option<String>,
    muscle: String,
    /// Which end of the muscle: its insertion (the default) or its origin.
    #[serde(default)]
    end: FootprintEnd,
    /// On the ulna, `olecranon_tip` (an atlas landmark) or `coronoid_tip`
    /// (constructed, see [`coronoid_tip`]), measured along the ulna's axis;
    /// on the humerus, `lateral_epicondyle` (an atlas landmark), measured
    /// up the humerus's axis ([`humerus_axis`]); on the radius,
    /// `radial_styloid_tip` (an atlas landmark), measured from it toward the
    /// centre of the radial head.
    from: String,
    start: FootprintNumber,
    #[serde(default)]
    length: Option<FootprintNumber>,
    /// Tissue round 17: the insertion's tendon is held to the bone at its
    /// enthesis, the footprint's surface, not through the whole cubes that
    /// hold the footprint (written to tissue.json as the attachment's
    /// `enthesis`; `biomech_arm::tissue_arm::BodySettings::bind_reach`).
    #[serde(default)]
    enthesis: bool,
}

/// The end of a muscle a footprint belongs to.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum FootprintEnd {
    Origin,
    #[default]
    Insertion,
}

/// The definition of one muscle on `surface`, with the ends `ends` found
/// on its atlas surface (separating moves no vertex of an end and
/// renumbers none).
fn muscle_definition(
    muscle: &MuscleSpec,
    surface: &Surface,
    ends: &Prepared,
) -> Result<TissueMuscleDefinition, BuildError> {
    let area_of = |vertices: &[usize]| vertices.iter().map(|&v| surface.area[v]).sum::<f64>();
    let indices = |vertices: &[usize]| vertices.iter().map(|&v| v as u32).collect();
    let attachment = |on: &AttachedTo, vertices: &[usize], rule: &str| AttachmentDefinition {
        on: on.clone(),
        vertices: indices(vertices),
        area: rounded(area_of(vertices)),
        rule: rule.to_string(),
        enthesis: false,
    };
    Ok(TissueMuscleDefinition {
        name: muscle.name.clone(),
        atlas_file: muscle.surface.clone(),
        // Rounded to 1e-13 m³: a muscle as small as ECRL (25 cm³) must keep
        // its enclosed volume to better than a millionth.
        volume: rounded(surface.mesh.signed_volume() * 1e6) / 1e6,
        surface: surface_definition(&surface.mesh),
        origin: attachment(&ends.from_on, &ends.origin, &ends.origin_rule),
        insertion: attachment(&ends.to_on, &ends.insertion, &ends.rule),
        held: ends
            .held
            .iter()
            .map(|(on, vertices, rule)| attachment(on, vertices, rule))
            .collect(),
        // Set for the volume's surfaces by `build_from` (round P18).
        held_tendon_of_origin_only: false,
        internal_tendon: muscle
            .internal_tendon
            .as_ref()
            .map(|tendon| tendon.definition(&muscle.name))
            .transpose()?,
        matrix_transverse_ratio: muscle
            .matrix_transverse_ratio
            .as_ref()
            .map(ConstantSpec::constant),
        fascia: None,
        tendon_line: None,
        cube_edge: None,
        origin_tendon: None,
    })
}

/// The landmark name of a footprint measured from the centre of the
/// insertion of the muscle an end joins, up the humerus's axis: where the
/// short head of biceps is tied to the long head along their shared
/// internal tendon (`models/arm/tissue-spec.toml`).
const JOINED_INSERTION: &str = "joined_insertion";

/// What the builder finds for one muscle's ends before its surface is made
/// free of overlap: what each end lies on, its vertices (indices into the
/// atlas surface, which separating does not renumber) and the rule that
/// chose them, the area of the origin's whole contact, and the places held
/// besides.
struct Prepared {
    from_on: AttachedTo,
    from_name: String,
    to_on: AttachedTo,
    to_name: String,
    origin: Vec<usize>,
    origin_rule: String,
    contact_area: f64,
    insertion: Vec<usize>,
    rule: String,
    held: Vec<(AttachedTo, Vec<usize>, String)>,
    held_note: String,
}

/// A landmark footprints are measured from: the point, the bone it lies on
/// and the axis distances from it are measured along.
struct Landmark {
    point: Vector3<f64>,
    bone: String,
    axis: Vector3<f64>,
    /// How the axis is described in the report.
    axis_name: &'static str,
}

/// A distance of a footprint, in millimetres, with where it comes from.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FootprintNumber {
    value_mm: f64,
    /// `measured` or `chosen`, as for the constants.
    kind: String,
    source: String,
    note: String,
}

impl FootprintSpec {
    fn start_mm(&self) -> f64 {
        self.start.value_mm
    }

    fn length_mm(&self) -> Option<f64> {
        self.length.as_ref().map(|length| length.value_mm)
    }

    /// The sources of its numbers, as the report and the rule name them.
    fn sources(&self) -> String {
        let mut text = format!("start {}, `{}`", self.start.kind, self.start.source);
        if let Some(length) = &self.length {
            let _ = write!(text, "; length {}, `{}`", length.kind, length.source);
        }
        text
    }

    fn notes(&self) -> String {
        let mut text = self.start.note.clone();
        if let Some(length) = &self.length {
            text.push(' ');
            text.push_str(&length.note);
        }
        text
    }
}

/// How far along the ulna's axis from the olecranon tip the coronoid tip
/// is looked for, in metres. Chosen: the trochlear notch, whose front lip
/// the coronoid tip is, lies within it (on the atlas ulna the tip is found
/// 24 mm down).
const CORONOID_SEARCH: f64 = 0.040;

/// One line of the report on a footprint: what was kept of the contact
/// area, its extent along and across its bone, and how far its centre lies
/// from the elbow's axis (the line through the trochlea's and the
/// capitellum's centres, landmarks of the atlas).
fn footprint_note(
    name: &str,
    footprint: &FootprintSpec,
    kept: &[usize],
    surface: &Surface,
    (contact_area, contact_count): (f64, usize),
    landmark: &Landmark,
    atlas: &Atlas,
) -> Result<String, BuildError> {
    let (from, axis) = (&landmark.point, &landmark.axis);
    let trochlea = atlas.landmark("trochlea_centre")?;
    let elbow = (atlas.landmark("capitellum_centre")? - trochlea)
        .try_normalize(1e-12)
        .ok_or_else(|| BuildError::Atlas("the elbow's landmarks coincide".into()))?;
    let across = axis
        .cross(&Vector3::x())
        .try_normalize(1e-12)
        .ok_or_else(|| BuildError::Atlas(format!("the {} runs forward", landmark.axis_name)))?;
    let point = |vertex: usize| surface.mesh.vertices()[vertex];
    let range = |measure: &dyn Fn(&Vector3<f64>) -> f64| {
        kept.iter()
            .map(|&vertex| measure(&point(vertex)))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
                (low.min(value), high.max(value))
            })
    };
    let (first, last) = range(&|p| (p - from).dot(axis));
    let (left, right) = range(&|p| (p - from).dot(&across));
    let area: f64 = kept.iter().map(|&vertex| surface.area[vertex]).sum();
    let centre = kept
        .iter()
        .map(|&vertex| point(vertex) * surface.area[vertex])
        .sum::<Vector3<f64>>()
        / area;
    let offset = centre - trochlea;
    let from_axis = (offset - elbow * offset.dot(&elbow)).norm();
    Ok(format!(
        "**{name}** ({}) — measured from the {}: {} of the {} vertices of the contact area kept, \
         {:.0} of {:.0} mm²; they lie {:.1} to {:.1} mm along the {} from it and span {:.1} mm \
         across; their centre lies {:.1} mm from the elbow's axis.{} {} ({})",
        match footprint.end {
            FootprintEnd::Origin => "origin",
            FootprintEnd::Insertion => "insertion",
        },
        footprint.from.replace('_', " "),
        kept.len(),
        contact_count,
        area * 1e6,
        contact_area * 1e6,
        first * 1e3,
        last * 1e3,
        landmark.axis_name,
        (right - left) * 1e3,
        from_axis * 1e3,
        if footprint.enthesis {
            " Held at its enthesis: the solver binds only the cube corners within half a cube \
             edge of the footprint's surface (tissue round 17)."
        } else {
            ""
        },
        footprint.notes(),
        footprint.sources()
    ))
}

/// The ulna's axis, from the olecranon tip toward the ulnar styloid tip.
fn ulna_axis(atlas: &Atlas) -> Result<Vector3<f64>, BuildError> {
    let olecranon = atlas.landmark("olecranon_tip")?;
    (atlas.landmark("ulnar_styloid_tip")? - olecranon)
        .try_normalize(1e-12)
        .ok_or_else(|| BuildError::Atlas("the ulna's landmarks coincide".into()))
}

/// The humerus's axis, from the middle of its two epicondyles toward the
/// centre of its head (atlas landmarks): up the humerus. Bernholt et al.
/// 2020 (`bernholt2020`) measure distances from the lateral epicondyle in a
/// frame whose proximal–distal axis runs through the centres of rings
/// digitised on the shaft; this line through the bone's ends is taken for
/// it.
pub(crate) fn humerus_axis(atlas: &Atlas) -> Result<Vector3<f64>, BuildError> {
    let middle =
        0.5 * (atlas.landmark("lateral_epicondyle")? + atlas.landmark("medial_epicondyle")?);
    (atlas.landmark("humeral_head_centre")? - middle)
        .try_normalize(1e-12)
        .ok_or_else(|| BuildError::Atlas("the humerus's landmarks coincide".into()))
}

/// The tip of the coronoid process, constructed (the atlas has no such
/// landmark): of the ulna surface's vertices within [`CORONOID_SEARCH`] of
/// the olecranon tip along the ulna's axis, the one furthest forward, with
/// forward the world's x made square to that axis. The coronoid process is
/// the front lip of the trochlear notch and stands further forward than
/// anything else on the upper ulna.
fn coronoid_tip(atlas: &Atlas, ulna: &TriangleMesh) -> Result<Vector3<f64>, BuildError> {
    let olecranon = atlas.landmark("olecranon_tip")?;
    let axis = ulna_axis(atlas)?;
    let forward = (Vector3::x() - axis * axis.x)
        .try_normalize(1e-12)
        .ok_or_else(|| BuildError::Atlas("the ulna's axis runs forward".into()))?;
    ulna.vertices()
        .iter()
        .filter(|vertex| (0.0..=CORONOID_SEARCH).contains(&(*vertex - olecranon).dot(&axis)))
        .max_by(|a, b| a.dot(&forward).total_cmp(&b.dot(&forward)))
        .copied()
        .ok_or_else(|| BuildError::Atlas("no ulna vertex near the olecranon tip".into()))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConstantsSpec {
    specific_tension: ConstantSpec,
    muscle_shear_modulus: ConstantSpec,
    muscle_bulk_modulus: ConstantSpec,
    tendon_shear_modulus: ConstantSpec,
    tendon_bulk_modulus: ConstantSpec,
    #[serde(default)]
    matrix_transverse_ratio: Option<ConstantSpec>,
    #[serde(default)]
    tendon_modulus: Option<ConstantSpec>,
    #[serde(default)]
    tendon_toe_strain: Option<ConstantSpec>,
    #[serde(default)]
    tendon_toe_shape: Option<ConstantSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConstantSpec {
    value: f64,
    unit: String,
    kind: String,
    #[serde(default)]
    source: String,
    note: String,
}

impl ConstantSpec {
    fn constant(&self) -> Constant {
        Constant {
            value: self.value,
            unit: self.unit.clone(),
            kind: self.kind.clone(),
            source: self.source.clone(),
            note: self.note.clone(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BoneSpec {
    name: String,
    file: String,
    body: String,
    obstacle: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MuscleSpec {
    name: String,
    surface: String,
    origin: EndSpec,
    insertion: EndSpec,
    /// Bones the surface is bound to wherever it lies on them, besides its
    /// two ends.
    #[serde(default)]
    held_on: Vec<String>,
    /// The tendon that runs on from the insertion into the belly, onto which
    /// the fibres insert.
    #[serde(default)]
    internal_tendon: Option<InternalTendonSpec>,
    /// This muscle's own cross-fibre over along-fibre shear modulus of the
    /// ground substance, where one is measured or derived for it (round
    /// P17); unset, the constants' `matrix_transverse_ratio` applies.
    #[serde(default)]
    matrix_transverse_ratio: Option<ConstantSpec>,
    #[serde(default)]
    note: String,
}

/// A muscle's internal tendon or aponeurosis, as `tissue-spec.toml` gives
/// it (see the comment above its first use there).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct InternalTendonSpec {
    from_insertion_mm: f64,
    face: InternalTendonFaceSpec,
    /// Width of a band through the middle (`face = "core"`), in millimetres.
    #[serde(default)]
    width_mm: Option<f64>,
    /// The bone the outer layer faces away from (`face = "away_from_bone"`).
    #[serde(default)]
    bone: Option<String>,
    source: String,
    note: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum InternalTendonFaceSpec {
    Core,
    AwayFromBone,
}

impl InternalTendonSpec {
    fn definition(&self, muscle: &str) -> Result<InternalTendonDefinition, BuildError> {
        let face = match (self.face, self.width_mm, &self.bone) {
            (InternalTendonFaceSpec::Core, Some(width), None) => InternalTendonFace::Core {
                width: width * 1e-3,
            },
            (InternalTendonFaceSpec::AwayFromBone, None, Some(bone)) => {
                InternalTendonFace::AwayFromBone { bone: bone.clone() }
            }
            _ => {
                return Err(BuildError::Spec(format!(
                    "tissue-spec.toml: {muscle}'s internal tendon: a core needs `width_mm` and no \
                     `bone`, a face away from a bone needs `bone` and no `width_mm`"
                )))
            }
        };
        Ok(InternalTendonDefinition {
            from_insertion: self.from_insertion_mm * 1e-3,
            face,
            source: self.source.clone(),
            note: self.note.clone(),
            aponeurosis: None,
        })
    }
}

/// A thin aponeurosis in place of a muscle's slab of tendon cubes, behind
/// its option (tissue round 11, R14b; `tissue-spec.toml`'s `aponeuroses`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AponeurosisSpec {
    option: String,
    muscle: String,
    depth_cubes: f64,
    #[serde(default)]
    half_angle_deg: Option<f64>,
    thickness_mm: f64,
    along_modulus_mpa: f64,
    across_modulus_mpa: f64,
    membrane: bool,
    source: String,
    note: String,
}

/// The brachial fascia over the muscles' free surfaces, behind its option
/// (tissue round 11; `tissue-spec.toml`'s `fascia`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FasciaSpec {
    option: String,
    muscles: Vec<String>,
    /// A triangle of a muscle's surface is fascia when its centre lies
    /// further than this from every other muscle and every bone.
    clearance_mm: f64,
    thickness_mm: f64,
    matrix_c1_mpa: f64,
    fibre_modulus_mpa: f64,
    crossed_angle_deg: f64,
    distal_reach_mm: f64,
    distal_shares: [f64; 2],
    source: String,
    note: String,
}

impl AponeurosisSpec {
    fn definition(&self) -> Result<AponeurosisDefinition, BuildError> {
        let positive = [
            self.depth_cubes,
            self.thickness_mm,
            self.along_modulus_mpa,
            self.across_modulus_mpa,
        ];
        if positive
            .iter()
            .any(|value| !(value.is_finite() && *value > 0.0))
        {
            return Err(BuildError::Spec(format!(
                "tissue-spec.toml: the aponeurosis of {} behind `{}` needs positive numbers",
                self.muscle, self.option
            )));
        }
        Ok(AponeurosisDefinition {
            depth_cubes: self.depth_cubes,
            half_angle: self.half_angle_deg.map(f64::to_radians),
            thickness: self.thickness_mm * 1e-3,
            along_modulus: self.along_modulus_mpa * 1e6,
            across_modulus: self.across_modulus_mpa * 1e6,
            membrane: self.membrane,
            source: self.source.clone(),
            note: self.note.clone(),
        })
    }
}

/// Which part of the contact with a bone is the attachment.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Region {
    /// The whole area in contact.
    #[default]
    Footprint,
    /// Only its far end.
    End,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EndSpec {
    #[serde(default)]
    bone: Option<String>,
    /// The muscle this one joins, for an end that lies on another muscle.
    #[serde(default)]
    muscle: Option<String>,
    #[serde(default)]
    region: Region,
}

/// Rounds a coordinate to a tenth of a micrometre, far below the atlas's
/// own accuracy, so that the file is stable against rounding noise.
pub(crate) fn rounded(value: f64) -> f64 {
    (value * 1e7).round() / 1e7
}

pub(crate) fn surface_definition(mesh: &TriangleMesh) -> SurfaceDefinition {
    SurfaceDefinition {
        vertices: mesh
            .vertices()
            .iter()
            .map(|v| [rounded(v.x), rounded(v.y), rounded(v.z)])
            .collect(),
        triangles: mesh.triangles().to_vec(),
    }
}

/// A mesh with its coordinates rounded as they are written.
pub(crate) fn as_written(mesh: &TriangleMesh, owner: &str) -> Result<TriangleMesh, BuildError> {
    surface_definition(mesh)
        .mesh()
        .map_err(|error| BuildError::Atlas(format!("surface of `{owner}`: {error}")))
}

/// The largest connected part of a surface, as a mesh of its own.
pub(crate) fn main_part(
    surface: &Surface,
) -> Result<TriangleMesh, biomech::geometry::mesh::MeshError> {
    let mesh = &surface.mesh;
    let mut renumbered = vec![u32::MAX; mesh.vertices().len()];
    let mut vertices = Vec::new();
    for (index, vertex) in mesh.vertices().iter().enumerate() {
        if surface.is_main(index) {
            renumbered[index] = vertices.len() as u32;
            vertices.push(*vertex);
        }
    }
    let triangles = mesh
        .triangles()
        .iter()
        .filter(|corners| {
            corners
                .iter()
                .all(|&corner| surface.is_main(corner as usize))
        })
        .map(|corners| corners.map(|corner| renumbered[corner as usize]))
        .collect();
    TriangleMesh::new(vertices, triangles)
}

fn spec_error(muscle: &MuscleSpec, message: impl std::fmt::Display) -> BuildError {
    BuildError::Spec(format!("tissue muscle `{}`: {message}", muscle.name))
}

/// What a muscle's end lies on: the surface to test against, and how the
/// file names it.
struct Target<'a> {
    surface: &'a Bone,
    on: AttachedTo,
    name: &'a str,
}

/// Writes `value` as JSON with one entry per line, except that lists of
/// numbers, and lists of such lists, stay on one line: the file is then
/// readable where it describes things and compact where it holds surfaces.
pub(crate) fn write_json(value: &serde_json::Value, indent: usize, out: &mut String) {
    use serde_json::Value;
    let pad = |out: &mut String, level: usize| out.push_str(&"  ".repeat(level));
    let flat = |value: &Value| match value {
        Value::Array(items) => items.iter().all(Value::is_number),
        _ => false,
    };
    match value {
        Value::Object(entries) => {
            out.push_str("{\n");
            for (index, (key, entry)) in entries.iter().enumerate() {
                pad(out, indent + 1);
                out.push_str(&Value::String(key.clone()).to_string());
                out.push_str(": ");
                write_json(entry, indent + 1, out);
                if index + 1 < entries.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            pad(out, indent);
            out.push('}');
        }
        Value::Array(items) if flat(value) || items.iter().all(flat) => {
            out.push_str(&value.to_string());
        }
        Value::Array(items) => {
            out.push_str("[\n");
            for (index, item) in items.iter().enumerate() {
                pad(out, indent + 1);
                write_json(item, indent + 1, out);
                if index + 1 < items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            pad(out, indent);
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// Builds the tissue definition and its report from the atlas and the
/// tissue specification, and writes them beside the arm definition (or,
/// with `check`, compares them with what is there).
pub fn build(
    atlas: &Atlas,
    arm_directory: &Path,
    arm: &ArmDefinition,
    sizes: &Sizes,
    check: bool,
) -> Result<(), BuildError> {
    build_from(
        atlas,
        arm_directory,
        arm_directory,
        arm,
        &Options::new(),
        check,
        &Surfaces::Atlas,
        sizes,
    )
    .map(|_| ())
}

/// What a variant's tissue changes in its arm: the line muscles of the
/// bodies it constructs, and the muscles carved to make room for them with
/// the ratio of their volume after to before.
#[derive(Default)]
pub struct TissueExtras {
    pub line_muscles: Vec<biomech_arm::definition::MuscleDefinition>,
    pub volume_ratios: Vec<(String, f64)>,
}

/// [`build`] with the entries of the specification behind `options` (tissue
/// round 12), writing to `out_directory`.
pub fn build_variant(
    atlas: &Atlas,
    arm_directory: &Path,
    out_directory: &Path,
    arm: &ArmDefinition,
    options: &Options,
    sizes: &Sizes,
    check: bool,
) -> Result<TissueExtras, BuildError> {
    build_from(
        atlas,
        arm_directory,
        out_directory,
        arm,
        options,
        check,
        &Surfaces::Atlas,
        sizes,
    )
}

/// Where the muscles' and the obstacles' surfaces come from.
enum Surfaces {
    /// The atlas's own surfaces, free tendons thinned and the overlaps
    /// relaxed away (`tissue.json`, the default).
    Atlas,
    /// The shared surfaces of the labelled volume
    /// (`models/arm/volume/arm-surfaces.json`, round P13): neighbours share
    /// their vertices where they meet, so they are written as built, neither
    /// thinned nor relaxed (`tissue-volume.json`).
    Volume(Box<arm_volume::file::SurfaceFile>),
}

/// The volume's shared surfaces of the bodies it was built for.
const VOLUME_SURFACES: &str = "volume/arm-surfaces.json";

/// Builds `tissue-volume.json` and its report from the labelled volume's
/// shared surfaces (`cargo run -p arm_builder -- --volume`), into
/// `out_directory`, with the entries of the specification behind `options`
/// (tissue round 16; none for the committed file).
pub fn build_volume(
    atlas: &Atlas,
    arm_directory: &Path,
    out_directory: &Path,
    arm: &ArmDefinition,
    options: &Options,
    check: bool,
) -> Result<(), BuildError> {
    let file =
        arm_volume::file::SurfaceFile::from_json(&read(&arm_directory.join(VOLUME_SURFACES))?)
            .map_err(|error| BuildError::Atlas(error.to_string()))?;
    build_from(
        atlas,
        arm_directory,
        out_directory,
        arm,
        options,
        check,
        &Surfaces::Volume(Box::new(file)),
        // Tissue round 14 scales the atlas surfaces only: the volume's
        // shared surfaces belong to the volume's own rules (`arm_volume`),
        // and scaling one would open gaps against its neighbours.
        &Sizes::new(),
    )
    .map(|_| ())
}

/// Round V2: the muscles that end on a common tendon the volume gives to
/// another body (`arm-surfaces.json`, `joined`) insert on that body where
/// they lie on the tendon, and lose their footprint on the bone.
fn volume_joins(
    spec: &mut TissueSpec,
    file: &arm_volume::file::SurfaceFile,
) -> Result<(), BuildError> {
    for joined in &file.joined {
        for name in &joined.ending_on_it {
            let muscle = spec
                .muscles
                .iter_mut()
                .find(|m| &m.name == name)
                .ok_or_else(|| {
                    BuildError::Spec(format!(
                        "the volume's tendon `{}` names `{name}`, which the specification does not have",
                        joined.label
                    ))
                })?;
            muscle.insertion = EndSpec {
                bone: None,
                muscle: Some(joined.into.clone()),
                region: Region::Footprint,
            };
            spec.footprints
                .retain(|f| !(&f.muscle == name && f.end == FootprintEnd::Insertion));
        }
    }
    Ok(())
}

impl Surfaces {
    /// The surface of the bone or muscle `name` (atlas file `file`), in the
    /// world frame as written.
    fn mesh(&self, atlas: &Atlas, name: &str, file: &str) -> Result<TriangleMesh, BuildError> {
        match self {
            Surfaces::Volume(volume) if volume.bodies.iter().any(|b| b == name) => {
                let (vertices, triangles) = volume
                    .body(name)
                    .ok_or_else(|| BuildError::Atlas(format!("the volume has no `{name}`")))?;
                let mesh = TriangleMesh::new(
                    vertices
                        .iter()
                        .map(|v| Vector3::new(v[0], v[1], v[2]))
                        .collect(),
                    triangles,
                )
                .map_err(|error| {
                    BuildError::Atlas(format!("volume surface of `{name}`: {error}"))
                })?;
                as_written(&mesh, name)
            }
            _ => as_written(&atlas.mesh(file)?, name),
        }
    }

    fn is_volume(&self) -> bool {
        matches!(self, Surfaces::Volume(_))
    }
}

#[allow(clippy::too_many_arguments)]
fn build_from(
    atlas: &Atlas,
    arm_directory: &Path,
    out_directory: &Path,
    arm: &ArmDefinition,
    options: &Options,
    check: bool,
    source: &Surfaces,
    sizes: &Sizes,
) -> Result<TissueExtras, BuildError> {
    let mut extras = TissueExtras::default();
    let mut spec: TissueSpec = toml::from_str(&read(&arm_directory.join("tissue-spec.toml"))?)?;
    // Round V2 (volume path only): a muscle that ends on a common tendon the
    // volume gives to another body is tied to that body there, as the short
    // head of biceps is to the long head; its footprint on the bone goes.
    if let Surfaces::Volume(file) = source {
        volume_joins(&mut spec, file)?;
    }
    for name in options {
        let named = |option: &Option<String>| option.as_deref() == Some(name.as_str());
        let known = spec
            .radial_groove
            .as_ref()
            .is_some_and(|g| named(&g.option))
            || spec.origin_bands.iter().any(|b| named(&b.option))
            || spec.sheets.iter().any(|s| named(&s.option))
            || spec.articularis.as_ref().is_some_and(|a| named(&a.option))
            || spec.aponeuroses.iter().any(|a| &a.option == name)
            || spec.fascia.iter().any(|f| &f.option == name)
            || spec.tendon_reaches.iter().any(|t| &t.option == name)
            || spec.slides.iter().any(|t| &t.option == name)
            || spec.free_tendons.iter().any(|t| &t.option == name)
            || spec.septa.iter().any(|t| named(&t.option))
            || spec.footprints.iter().any(|f| named(&f.option))
            || name == tissue_overlap::EARLIER_STAGES_OPTION;
        if !known {
            return Err(BuildError::Spec(format!(
                "tissue-spec.toml has no entry behind the option `{name}`"
            )));
        }
    }
    // Tissue round 16: a muscle left to slide on a bone it is held to,
    // behind its option.
    for slide in spec.slides.iter().filter(|s| options.contains(&s.option)) {
        let muscle = spec
            .muscles
            .iter_mut()
            .find(|m| m.name == slide.muscle)
            .filter(|m| m.held_on.contains(&slide.bone))
            .ok_or_else(|| {
                BuildError::Spec(format!(
                    "tissue-spec.toml: `{}` frees {} from the {}, which it is not held to",
                    slide.option, slide.muscle, slide.bone
                ))
            })?;
        muscle.held_on.retain(|bone| bone != &slide.bone);
        muscle.note = format!(
            "{} Option `{}` (tissue round 16): not held to the {}; it slides there. {} ({})",
            muscle.note, slide.option, slide.bone, slide.note, slide.source
        );
    }
    // Tissue round 16: a footprint behind an option replaces the committed
    // footprint of the same end of the same muscle when its option is
    // wanted; footprints behind options not wanted are dropped.
    let wanted_footprints: Vec<(String, FootprintEnd)> = spec
        .footprints
        .iter()
        .filter(|f| f.option.is_some() && triceps::wanted(&f.option, options))
        .map(|f| (f.muscle.clone(), f.end))
        .collect();
    spec.footprints.retain(|f| {
        if f.option.is_some() {
            triceps::wanted(&f.option, options)
        } else {
            !wanted_footprints.contains(&(f.muscle.clone(), f.end))
        }
    });
    // The radial groove, when an origin band of this build needs it.
    let bands: Vec<&triceps::OriginBandSpec> = spec
        .origin_bands
        .iter()
        .filter(|band| triceps::wanted(&band.option, options))
        .collect();
    let reach = spec.contact_reach_mm * 1e-3;
    let tendon_end = spec.tendon_end_mm * 1e-3;

    let mut bones: BTreeMap<&str, (Bone, &BoneSpec)> = BTreeMap::new();
    let mut bone_meshes: BTreeMap<&str, TriangleMesh> = BTreeMap::new();
    let mut obstacles = Vec::new();
    for bone in &spec.bones {
        if !arm.bodies.iter().any(|body| body.name == bone.body) {
            return Err(BuildError::Spec(format!(
                "tissue bone `{}` names the body `{}`, which the arm does not have",
                bone.name, bone.body
            )));
        }
        let mesh = source.mesh(atlas, &bone.name, &bone.file)?;
        if bone.obstacle {
            obstacles.push(TissueBoneDefinition {
                name: bone.name.clone(),
                body: bone.body.clone(),
                atlas_file: bone.file.clone(),
                surface: surface_definition(&mesh),
            });
        }
        bone_meshes.insert(&bone.name, mesh.clone());
        bones.insert(&bone.name, (Bone::new(&bone.name, vec![mesh])?, bone));
    }
    // Round V2 (volume path only): the soft tissues the volume gives to the
    // solver as rigid obstacles, after the bones; not used for attachments.
    if let Surfaces::Volume(file) = source {
        for obstacle in &file.obstacles {
            if !arm
                .bodies
                .iter()
                .any(|body| body.name == obstacle.carried_by)
            {
                return Err(BuildError::Spec(format!(
                    "the volume's obstacle `{}` is carried by `{}`, which the arm does not have",
                    obstacle.name, obstacle.carried_by
                )));
            }
            let mesh = TriangleMesh::new(
                obstacle
                    .vertices
                    .iter()
                    .map(|v| Vector3::new(v[0], v[1], v[2]))
                    .collect(),
                obstacle.triangles.clone(),
            )
            .map_err(|error| {
                BuildError::Atlas(format!(
                    "the volume's obstacle `{}`: {error}",
                    obstacle.name
                ))
            })?;
            obstacles.push(TissueBoneDefinition {
                name: obstacle.name.clone(),
                body: obstacle.carried_by.clone(),
                atlas_file: "the labelled volume (models/arm/volume/arm-surfaces.json)".into(),
                surface: surface_definition(&as_written(&mesh, &obstacle.name)?),
            });
        }
    }
    // The landmarks footprints are measured from, and the ulna's axis.
    let ulna = bone_meshes
        .get("ulna")
        .ok_or_else(|| BuildError::Spec("the tissue specification has no ulna".into()))?;
    let axis = ulna_axis(atlas)?;
    let up_humerus = humerus_axis(atlas)?;
    // Tissue round 23: the tip is found on the atlas's ulna whichever
    // surfaces the bodies are built from, and carried onto the ulna they are
    // built on (its nearest point there). On the labelled volume's 2 mm
    // re-surfaced ulna the furthest-forward vertex of the nearly flat front
    // of the coronoid jumped 5.9 mm down the ulna with one rebuild (27.3 to
    // 33.2 mm from the olecranon tip; tissue round 22, section 0), and
    // brachialis's footprint, measured from it, went with it (484 to
    // 325 mm²): a landmark that moves with the resampling of one bone is
    // not a landmark of the bone. On the atlas path nothing changes (the
    // tip lies on that surface already).
    let ulna_file = spec
        .bones
        .iter()
        .find(|bone| bone.name == "ulna")
        .map(|bone| bone.file.as_str())
        .ok_or_else(|| BuildError::Spec("the tissue specification has no ulna".into()))?;
    let atlas_ulna = as_written(&atlas.mesh(ulna_file)?, "ulna")?;
    let coronoid = Bvh::build(ulna)
        .map_err(|error| BuildError::Atlas(format!("the ulna: {error}")))?
        .closest_point(&coronoid_tip(atlas, &atlas_ulna)?)
        .point;
    // Tissue round 20: footprints are measured from the tip of the
    // olecranon as built, which joint round 16 extended 3.56 mm (the
    // landmark is the drawn bone's). Measured from the drawn tip, the
    // triceps heads were left free over the extended beak, which pressed
    // their tendons off it (tissue round 20's report, section 4).
    let olecranon = atlas.on_built_ulna(&atlas.landmark("olecranon_tip")?);
    let lateral_epicondyle = atlas.landmark("lateral_epicondyle")?;
    let epicondyles = 0.5 * (lateral_epicondyle + atlas.landmark("medial_epicondyle")?);
    let radial_styloid = atlas.landmark("radial_styloid_tip")?;
    let up_radius = (atlas.landmark("radial_head_centre")? - radial_styloid)
        .try_normalize(1e-12)
        .ok_or_else(|| BuildError::Atlas("the radius's landmarks coincide".into()))?;
    let landmark = |name: &str| match name {
        "olecranon_tip" | "coronoid_tip" => Ok(Landmark {
            point: if name == "olecranon_tip" {
                olecranon
            } else {
                coronoid
            },
            bone: "ulna".into(),
            axis,
            axis_name: "ulna's axis",
        }),
        "lateral_epicondyle" | "epicondyles" => Ok(Landmark {
            point: if name == "lateral_epicondyle" {
                lateral_epicondyle
            } else {
                epicondyles
            },
            bone: "humerus".into(),
            axis: up_humerus,
            axis_name: "humerus's axis",
        }),
        // Tissue round 13: on the radius, from the styloid's tip toward the
        // centre of the radial head.
        "radial_styloid_tip" => Ok(Landmark {
            point: radial_styloid,
            bone: "radius".into(),
            axis: up_radius,
            axis_name: "radius's axis",
        }),
        // The centre of the insertion of the muscle an end joins, measured
        // up the humerus's axis; the point is given where the footprint is
        // applied ([`JOINED_INSERTION`]).
        JOINED_INSERTION => Ok(Landmark {
            point: Vector3::zeros(),
            bone: String::new(),
            axis: up_humerus,
            axis_name: "humerus's axis",
        }),
        other => Err(BuildError::Spec(format!(
            "a footprint is measured from `{other}`, which is none of `olecranon_tip`, \
             `coronoid_tip`, `lateral_epicondyle`, `epicondyles`, `radial_styloid_tip` and \
             `{JOINED_INSERTION}`"
        ))),
    };
    for footprint in &spec.footprints {
        landmark(&footprint.from)?;
        if !spec
            .muscles
            .iter()
            .any(|muscle| muscle.name == footprint.muscle)
        {
            return Err(BuildError::Spec(format!(
                "a footprint names the muscle `{}`, which the specification does not have",
                footprint.muscle
            )));
        }
    }
    let medial_epicondyle = atlas.landmark("medial_epicondyle")?;
    let groove = match (&spec.radial_groove, bands.is_empty()) {
        (_, true) => None,
        (Some(groove), false) if triceps::wanted(&groove.option, options) => {
            let humerus = bone_meshes.get("humerus").ok_or_else(|| {
                BuildError::Spec("the tissue specification has no humerus".into())
            })?;
            Some(triceps::Groove::new(
                groove,
                humerus,
                lateral_epicondyle,
                medial_epicondyle,
                up_humerus,
            )?)
        }
        _ => {
            return Err(BuildError::Spec(
                "an origin band needs the radial groove, with the same option".into(),
            ))
        }
    };
    let mut band_notes = Vec::new();
    // The part of a contact area that lies within a footprint's range, with
    // the footprint's line of the report and the rule as tissue.json states
    // it; `bone` is the bone the contact area lies on.
    let mut footprint_notes = Vec::new();
    let mut within_footprint = |muscle: &MuscleSpec,
                                end: FootprintEnd,
                                bone: &str,
                                surface: &Surface,
                                contact: Vec<usize>,
                                rule: String,
                                joined: Option<Vector3<f64>>|
     -> Result<(Vec<usize>, String), BuildError> {
        let Some(footprint) = spec
            .footprints
            .iter()
            .find(|f| f.muscle == muscle.name && f.end == end)
        else {
            return Ok((contact, rule));
        };
        let mut landmark = landmark(&footprint.from)?;
        if footprint.from == JOINED_INSERTION {
            landmark.point = joined.ok_or_else(|| {
                spec_error(
                    muscle,
                    format!("`{JOINED_INSERTION}` names the insertion of a muscle it joins, but this end joins none built before it"),
                )
            })?;
            landmark.bone = bone.to_string();
        }
        if bone != landmark.bone {
            return Err(spec_error(
                muscle,
                format!(
                    "a footprint is measured along the {}, but the attachment is on the {bone}",
                    landmark.axis_name
                ),
            ));
        }
        let start = footprint.start_mm() * 1e-3;
        let stop = footprint
            .length_mm()
            .map_or(f64::INFINITY, |length| start + length * 1e-3);
        let along =
            |vertex: usize| (surface.mesh.vertices()[vertex] - landmark.point).dot(&landmark.axis);
        let area: f64 = contact.iter().map(|&v| surface.area[v]).sum();
        let kept: Vec<usize> = contact
            .iter()
            .copied()
            .filter(|&vertex| (start..=stop).contains(&along(vertex)))
            .collect();
        if kept.is_empty() {
            return Err(spec_error(
                muscle,
                "no part of its contact area lies within its footprint",
            ));
        }
        footprint_notes.push(footprint_note(
            &muscle.name,
            footprint,
            &kept,
            surface,
            (area, contact.len()),
            &landmark,
            atlas,
        )?);
        let range = match footprint.length_mm() {
            Some(length) => format!(
                "from {} to {} mm",
                footprint.start_mm(),
                footprint.start_mm() + length
            ),
            None => format!("from {} mm on", footprint.start_mm()),
        };
        let axis_ends = match landmark.bone.as_str() {
            "ulna" => "olecranon tip to ulnar styloid tip",
            "radius" => "radial styloid tip to the centre of the radial head",
            _ => "middle of the epicondyles to the centre of the head",
        };
        Ok((
            kept,
            format!(
                "{rule}, where it lies {range} along the {} ({axis_ends}) from the {} ({})",
                landmark.axis_name,
                footprint.from.replace('_', " "),
                footprint.sources()
            ),
        ))
    };

    // Every muscle's surface, also prepared as something another muscle can
    // lie on.
    let mut surfaces: Vec<Surface> = Vec::new();
    let mut as_targets: BTreeMap<&str, Bone> = BTreeMap::new();
    // Tissue round 23: each atlas surface remeshed with even triangles
    // ([`remeshing`]), and the volume it enclosed as the atlas drew it,
    // which the size step gives back. The volume's shared surfaces are its
    // own (2 mm voxels re-surfaced) and are not remeshed.
    let mut remesh_rows = Vec::new();
    let mut atlas_volumes: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    let mut atlas_drawn: BTreeMap<String, TriangleMesh> = BTreeMap::new();
    for muscle in &spec.muscles {
        if !arm.muscles.iter().any(|line| line.name == muscle.name) {
            return Err(spec_error(muscle, "the arm has no muscle of this name"));
        }
        // The line muscles count only the largest connected part of an atlas
        // surface as the muscle (the atlas's polygon reduction left specks
        // beside some surfaces); the body is built on that part alone.
        let whole = Surface::new(source.mesh(atlas, &muscle.name, &muscle.surface)?);
        let mesh = main_part(&whole)
            .map_err(|error| BuildError::Atlas(format!("surface of `{}`: {error}", muscle.name)))?;
        let mesh = if source.is_volume() {
            mesh
        } else {
            // Its contact with each bone, as the attachment rule reads it
            // on the atlas surface (within the contact reach), kept as a
            // feature region: the outline of every patch the attachments
            // and footprints are found in stays the atlas's.
            let atlas_surface = Surface::new(mesh.clone());
            let contacts: Vec<Vec<u32>> = bones
                .values()
                .map(|(bone, _)| {
                    atlas_surface
                        .touching(bone, reach)
                        .into_iter()
                        .map(|vertex| vertex as u32)
                        .collect::<Vec<u32>>()
                })
                .filter(|patch| !patch.is_empty())
                .collect();
            let remeshed =
                remeshing::remeshed(&mesh, &muscle.name, remeshing::BODY_CUBE_EDGE, &contacts)?;
            remesh_rows.push(remeshed.row(&muscle.name));
            atlas_volumes.insert(
                muscle.name.clone(),
                (remeshed.volume_before, remeshed.volume_after),
            );
            atlas_drawn.insert(muscle.name.clone(), mesh.clone());
            remeshed.mesh
        };
        as_targets.insert(&muscle.name, Bone::new(&muscle.name, vec![mesh.clone()])?);
        surfaces.push(Surface::new(mesh));
    }
    // Round V2 (volume path only): a muscle ending on a common tendon lies
    // on the tendon itself, not on the belly of the body that carries it.
    if let Surfaces::Volume(file) = source {
        for joined in &file.joined {
            let (vertices, triangles) = file.body(&joined.label).ok_or_else(|| {
                BuildError::Atlas(format!("the volume has no `{}`", joined.label))
            })?;
            let mesh = TriangleMesh::new(
                vertices
                    .iter()
                    .map(|v| Vector3::new(v[0], v[1], v[2]))
                    .collect(),
                triangles,
            )
            .map_err(|error| {
                BuildError::Atlas(format!("surface of `{}`: {error}", joined.label))
            })?;
            let (key, _) = as_targets
                .get_key_value(joined.into.as_str())
                .ok_or_else(|| {
                    BuildError::Spec(format!("the volume's tendon `{}` is carried by `{}`, which the specification does not have", joined.label, joined.into))
                })?;
            let key = *key;
            as_targets.insert(
                key,
                Bone::new(&joined.into, vec![as_written(&mesh, &joined.label)?])?,
            );
        }
    }

    // The septa, constructed on their bone; they reach out as far as the
    // muscles that arise from them lie against them.
    let mut septa = Vec::new();
    for spec_septum in spec
        .septa
        .iter()
        .filter(|s| triceps::wanted(&s.option, options))
    {
        let bone = bone_meshes.get(spec_septum.bone.as_str()).ok_or_else(|| {
            BuildError::Spec(format!(
                "septum `{}`: unknown bone `{}`",
                spec_septum.name, spec_septum.bone
            ))
        })?;
        let (point, outward) = match spec_septum.from.as_str() {
            "lateral_epicondyle" => (lateral_epicondyle, lateral_epicondyle - medial_epicondyle),
            "medial_epicondyle" => (medial_epicondyle, medial_epicondyle - lateral_epicondyle),
            other => {
                return Err(BuildError::Spec(format!(
                    "septum `{}` starts from `{other}`, which is neither `lateral_epicondyle` nor \
                     `medial_epicondyle`",
                    spec_septum.name
                )))
            }
        };
        let mut against = Vec::new();
        for name in &spec_septum.muscles {
            let index = spec
                .muscles
                .iter()
                .position(|m| &m.name == name)
                .ok_or_else(|| BuildError::Spec(format!("septum `{}` names the muscle `{name}`, which the specification does not have", spec_septum.name)))?;
            against.push(&surfaces[index].mesh);
        }
        septa.push(septum(
            spec_septum,
            bone,
            &point,
            &outward,
            &up_humerus,
            &against,
        )?);
    }
    let mut septum_notes: Vec<String> = septa.iter().map(|s| s.note.clone()).collect();
    // Tissue round 16: a septum that is an obstacle, as a closed slab
    // carried by its bone.
    for septum in &septa {
        let Some(thickness) = &septum.spec.obstacle_thickness else {
            continue;
        };
        let (_, bone_spec) = bones.get(septum.spec.bone.as_str()).ok_or_else(|| {
            BuildError::Spec(format!(
                "septum `{}`: unknown bone `{}`",
                septum.spec.name, septum.spec.bone
            ))
        })?;
        let slab = septum.slab(thickness.value_mm * 1e-3)?;
        septum_notes.push(format!(
            "**{}** is an obstacle the muscles are kept out of: a closed slab {} mm thick about \
             its sheet, carried by the {} ({} vertices, {:.2} cm³). {} ({} `{}`)",
            septum.spec.name,
            thickness.value_mm,
            bone_spec.body,
            slab.vertices().len(),
            slab.signed_volume() * 1e6,
            thickness.note,
            thickness.kind,
            thickness.source
        ));
        obstacles.push(TissueBoneDefinition {
            name: septum.spec.name.clone(),
            body: bone_spec.body.clone(),
            atlas_file: "constructed (tissue-spec.toml, septa)".into(),
            surface: surface_definition(&slab),
        });
    }

    // The fibre span of each line muscle in the atlas pose, for the rule
    // that leaves the part of a broad origin nearest the insertion free.
    let assembled = Arm::assemble_as_drawn(arm.clone(), Tendon::Rigid)
        .map_err(|error| BuildError::Spec(format!("the arm for the tissue bodies: {error}")))?;
    let resting = BodySettings::with_spacing(REPORT_SPACING).resting_activation;

    let mut prepared = Vec::new();
    // The centre of each muscle's insertion, for an end that joins it.
    let mut insertion_centres: BTreeMap<String, Vector3<f64>> = BTreeMap::new();
    for (muscle, surface) in spec.muscles.iter().zip(&surfaces) {
        let target = |end: &EndSpec, which: &str| -> Result<Target<'_>, BuildError> {
            match (&end.bone, &end.muscle) {
                (Some(name), None) => {
                    let (surface, bone) = bones
                        .get(name.as_str())
                        .ok_or_else(|| spec_error(muscle, format!("unknown bone `{name}`")))?;
                    Ok(Target {
                        surface,
                        on: AttachedTo::Bone {
                            bone: bone.name.clone(),
                            body: bone.body.clone(),
                        },
                        name: &bone.name,
                    })
                }
                (None, Some(name)) => {
                    let (key, surface) = as_targets
                        .get_key_value(name.as_str())
                        .filter(|_| name != &muscle.name)
                        .ok_or_else(|| spec_error(muscle, format!("unknown muscle `{name}`")))?;
                    Ok(Target {
                        surface,
                        on: AttachedTo::Muscle {
                            muscle: name.clone(),
                        },
                        name: key,
                    })
                }
                _ => Err(spec_error(
                    muscle,
                    format!("its {which} must name either a bone or a muscle"),
                )),
            }
        };
        let area_of = |vertices: &[usize]| vertices.iter().map(|&v| surface.area[v]).sum::<f64>();

        let from = target(&muscle.origin, "origin")?;
        if muscle.origin.region != Region::Footprint {
            return Err(spec_error(muscle, "an origin is always the whole area"));
        }
        let origin = surface.touching(from.surface, reach);
        if origin.is_empty() {
            return Err(spec_error(
                muscle,
                format!("its surface does not touch the {}", from.name),
            ));
        }
        let along = surface.distance_along_surface(&origin);

        let to = target(&muscle.insertion, "insertion")?;
        let touching: Vec<usize> = surface
            .touching(to.surface, reach)
            .into_iter()
            .filter(|&v| along[v].is_finite())
            .collect();
        let far = touching.iter().map(|&v| along[v]).fold(0.0, f64::max);
        let (insertion, rule): (Vec<usize>, String) = match muscle.insertion.region {
            Region::Footprint => (
                touching,
                format!(
                    "the whole area within {} mm of the {}",
                    spec.contact_reach_mm, to.name
                ),
            ),
            Region::End => (
                touching
                    .into_iter()
                    .filter(|&v| along[v] >= far - tendon_end)
                    .collect(),
                format!(
                    "the far {} mm (along the surface from the origin) of the area within {} mm \
                     of the {}",
                    spec.tendon_end_mm, spec.contact_reach_mm, to.name
                ),
            ),
        };
        // A measured footprint keeps only part of each contact area. (The
        // insertion's far end above is found from the whole origin.)
        let joined = match &to.on {
            AttachedTo::Muscle { muscle } => insertion_centres.get(muscle).copied(),
            AttachedTo::Bone { .. } | AttachedTo::TendonLine { .. } => None,
        };
        let (insertion, rule) = within_footprint(
            muscle,
            FootprintEnd::Insertion,
            to.name,
            surface,
            insertion,
            rule,
            joined,
        )?;
        let (origin, origin_rule) = within_footprint(
            muscle,
            FootprintEnd::Origin,
            from.name,
            surface,
            origin,
            format!(
                "the whole area within {} mm of the {}",
                spec.contact_reach_mm, from.name
            ),
            None,
        )?;
        if let Some(centre) = surface.centre_of(&insertion) {
            insertion_centres.insert(muscle.name.clone(), centre);
        }
        if insertion.is_empty() {
            return Err(spec_error(
                muscle,
                format!("its surface does not touch the {}", to.name),
            ));
        }
        // Of an origin on bone, the vertices closer to the insertion, in a
        // straight line, than the line muscle's fibres are long in the atlas
        // pose are left free: a fibre bound there would be shorter than any
        // fibre the line muscle has, and where a broad origin runs down to
        // the joint it would have to shorten to nothing as the joint turns.
        // The muscle still lies on the bone there, kept out of it by
        // contact, free to slide.
        let contact_area = area_of(&origin);
        // Tissue round 12: a head bound only on its side of the radial
        // groove (option `triceps_origins`), in place of the rule below.
        // Tissue round 13: the lateral head's band is committed (no
        // option). A band with `fibre_span` keeps the rule below after it.
        // The first band of the specification that this build wants is the
        // head's, so an option's band listed before a committed one
        // replaces it.
        let band = bands.iter().find(|band| band.muscle == muscle.name);
        let (origin, origin_rule) = match (band, &groove) {
            (Some(band), Some(groove)) => {
                let (kept, rule, note) = triceps::band_origin(
                    band,
                    groove,
                    surface,
                    &origin,
                    &epicondyles,
                    &olecranon,
                    &origin_rule,
                )?;
                band_notes.push(note);
                (kept, rule)
            }
            _ => (origin, origin_rule),
        };
        let measured_origin = band.is_some_and(|band| !band.fibre_span)
            || spec
                .footprints
                .iter()
                .any(|f| f.muscle == muscle.name && f.end == FootprintEnd::Origin);
        let (origin, origin_rule) = if matches!(from.on, AttachedTo::Bone { .. })
            && !measured_origin
        {
            // At the size the line muscle has (tissue round 14).
            let volume = rounded(surface.mesh.signed_volume() * 1e3) / 1e3
                * sizes.get(&muscle.name).copied().unwrap_or(1.0);
            let line = arm
                .muscles
                .iter()
                .find(|line| line.name == muscle.name)
                .ok_or_else(|| spec_error(muscle, "the arm has no muscle of this name"))?;
            let peak = spec.constants.specific_tension.value * volume / line.optimal_fibre_length;
            let span = tissue_arm::line_facts_with_force(&assembled, &muscle.name, peak, resting)
                .map_err(|error| spec_error(muscle, error))?
                .fibre_span;
            let at = |vertex: usize| surface.mesh.vertices()[vertex];
            let kept: Vec<usize> = origin
                .iter()
                .copied()
                .filter(|&vertex| {
                    insertion
                        .iter()
                        .all(|&other| (at(vertex) - at(other)).norm() >= span)
                })
                .collect();
            if kept.is_empty() {
                return Err(spec_error(
                    muscle,
                    format!(
                        "no part of its origin is as far from its insertion as its fibres are \
                         long ({:.1} mm)",
                        span * 1e3
                    ),
                ));
            }
            let rule = format!(
                "{origin_rule}, less the vertices closer to the insertion, in a straight line, \
                 than the line muscle's fibres are long in the atlas pose ({:.1} mm)",
                span * 1e3
            );
            (kept, rule)
        } else {
            (origin, origin_rule)
        };
        // Where the muscle arises from a septum: its vertices within the
        // contact reach of the sheet, less its insertion, join its origin.
        let (mut origin, mut origin_rule) = (origin, origin_rule);
        for septum in septa
            .iter()
            .filter(|s| s.spec.origins && s.spec.muscles.contains(&muscle.name))
        {
            let septal: Vec<usize> = (0..surface.mesh.vertices().len())
                .filter(|v| surface.is_main(*v) && !insertion.contains(v) && !origin.contains(v))
                .filter(|&v| {
                    septum
                        .search
                        .closest_point_within(&surface.mesh.vertices()[v], reach)
                        .is_some()
                })
                .collect();
            if septal.is_empty() {
                return Err(spec_error(
                    muscle,
                    format!(
                        "its surface does not come within the contact reach of the {}",
                        septum.spec.name
                    ),
                ));
            }
            septum_notes.push(format!(
                "**{}** on the {}: {} vertices, {:.1} cm², bound as part of its origin",
                muscle.name,
                septum.spec.name,
                septal.len(),
                area_of(&septal) * 1e4
            ));
            let _ = write!(
                origin_rule,
                ", and where it lies within {} mm of the {} (a constructed sheet fixed to the {}; \
                 `{}`)",
                spec.contact_reach_mm,
                septum.spec.name.replace('_', " "),
                septum.spec.bone,
                septum.spec.muscles_source
            );
            origin.extend(septal);
        }
        origin.sort_unstable();
        if let Some(&shared) = insertion.iter().find(|v| origin.contains(v)) {
            return Err(spec_error(
                muscle,
                format!("vertex {shared} lies on both its origin and its insertion"),
            ));
        }
        let mut held = Vec::new();
        let mut held_note = String::new();
        for name in &muscle.held_on {
            let (bone_surface, bone) = bones
                .get(name.as_str())
                .ok_or_else(|| spec_error(muscle, format!("unknown bone `{name}`")))?;
            let vertices: Vec<usize> = surface
                .touching(bone_surface, reach)
                .into_iter()
                .filter(|v| !origin.contains(v) && !insertion.contains(v))
                .collect();
            if vertices.is_empty() {
                return Err(spec_error(
                    muscle,
                    format!("its surface does not touch the {name}"),
                ));
            }
            let _ = write!(
                held_note,
                " Also bound where it lies on the {name}: {} vertices, {:.1} cm².",
                vertices.len(),
                area_of(&vertices) * 1e4
            );
            held.push((
                AttachedTo::Bone {
                    bone: bone.name.clone(),
                    body: bone.body.clone(),
                },
                vertices,
                format!(
                    "the whole area within {} mm of the {name}, less the muscle's two ends",
                    spec.contact_reach_mm
                ),
            ));
        }
        prepared.push(Prepared {
            from_on: from.on,
            from_name: from.name.to_string(),
            to_on: to.on,
            to_name: to.name.to_string(),
            origin,
            origin_rule,
            contact_area,
            insertion,
            rule,
            held,
            held_note,
        });
    }

    // Tissue round 12: the articularis cubiti, carved out of the medial
    // head (option `articularis`), with its line muscle added to the arm.
    let mut arm_with = arm.clone();
    let mut articularis_note = None;
    if let Some(articularis) = spec
        .articularis
        .as_ref()
        .filter(|a| triceps::wanted(&a.option, options))
    {
        let carved_index = spec
            .muscles
            .iter()
            .position(|m| m.name == articularis.carved_from)
            .ok_or_else(|| {
                BuildError::Spec(format!(
                    "the articularis is carved from `{}`, which the specification does not have",
                    articularis.carved_from
                ))
            })?;
        let bone = |name: &str| {
            bones
                .get(name)
                .ok_or_else(|| BuildError::Spec(format!("the tissue specification has no {name}")))
        };
        let (humerus, humerus_spec) = bone("humerus")?;
        let (ulna_bone, ulna_spec) = bone("ulna")?;
        let elbow_bones = Bone::new(
            "humerus and ulna",
            vec![bone_meshes["humerus"].clone(), bone_meshes["ulna"].clone()],
        )?;
        let mut carved_fixed = vec![false; surfaces[carved_index].mesh.vertices().len()];
        for &vertex in prepared[carved_index]
            .origin
            .iter()
            .chain(&prepared[carved_index].insertion)
        {
            carved_fixed[vertex] = true;
        }
        let built = triceps::articularis(
            articularis,
            &elbow_bones,
            humerus,
            ulna_bone,
            olecranon,
            up_humerus,
            &surfaces[carved_index].mesh,
            &carved_fixed,
            reach,
        )?;
        let before = surfaces[carved_index].mesh.signed_volume();
        extras.volume_ratios.push((
            articularis.carved_from.clone(),
            built.carved.signed_volume() / before,
        ));
        surfaces[carved_index] = Surface::new(built.carved.clone());
        let surface = Surface::new(as_written(&built.mesh, &articularis.name)?);
        let (origin_centre, insertion_centre) = (
            surface.centre_of(&built.origin),
            surface.centre_of(&built.insertion),
        );
        let (Some(origin_centre), Some(insertion_centre)) = (origin_centre, insertion_centre)
        else {
            return Err(BuildError::Spec("the articularis has an empty end".into()));
        };
        let line = triceps::articularis_line(
            articularis,
            arm,
            origin_centre,
            insertion_centre,
            surface.mesh.signed_volume(),
            spec.constants.specific_tension.value,
            &spec.constants.specific_tension.source,
        )?;
        arm_with.muscles.push(line.clone());
        extras.line_muscles.push(line);
        let contact_area: f64 = surface
            .touching(humerus, reach)
            .iter()
            .map(|&v| surface.area[v])
            .sum();
        prepared.push(Prepared {
            from_on: AttachedTo::Bone {
                bone: humerus_spec.name.clone(),
                body: humerus_spec.body.clone(),
            },
            from_name: humerus_spec.name.clone(),
            to_on: AttachedTo::Bone {
                bone: ulna_spec.name.clone(),
                body: ulna_spec.body.clone(),
            },
            to_name: ulna_spec.name.clone(),
            origin: built.origin.clone(),
            origin_rule: format!(
                "constructed: the top rows of the slab's deep face that lie within {} mm of the \
                 humerus, until they hold {} mm² (`{}`)",
                spec.contact_reach_mm,
                articularis.origin_area.value_mm2,
                articularis.origin_area.source
            ),
            contact_area,
            insertion: built.insertion.clone(),
            rule: format!(
                "the whole area of the constructed slab within {} mm of the ulna",
                spec.contact_reach_mm
            ),
            held: Vec::new(),
            held_note: String::new(),
        });
        surfaces.push(surface);
        spec.muscles.push(MuscleSpec {
            name: articularis.name.clone(),
            surface: "constructed".into(),
            origin: EndSpec {
                bone: Some(humerus_spec.name.clone()),
                muscle: None,
                region: Region::Footprint,
            },
            insertion: EndSpec {
                bone: Some(ulna_spec.name.clone()),
                muscle: None,
                region: Region::Footprint,
            },
            held_on: Vec::new(),
            internal_tendon: None,
            matrix_transverse_ratio: None,
            note: "Constructed (tissue round 12; see the articularis section below).".into(),
        });
        articularis_note = Some(built.note);
    }
    let arm = &arm_with;

    // Tissue round 14: muscles scaled to their measured size, after their
    // ends were found on the atlas surface, with the ends (and any held
    // area) unmoved ([`size`]).
    let mut size_notes = Vec::new();
    for (index, muscle) in spec.muscles.iter().enumerate() {
        // Tissue round 23: a remeshed surface is scaled to the volume the
        // atlas's surface enclosed, times its size factor where it has one.
        let given_back = atlas_volumes
            .get(&muscle.name)
            .map(|(atlas, remeshed)| atlas / remeshed);
        let factor = match (sizes.get(&muscle.name), given_back) {
            (None, None) => continue,
            (size, back) => size.copied().unwrap_or(1.0) * back.unwrap_or(1.0),
        };
        let ends = &prepared[index];
        let surface = &surfaces[index];
        let mut fixed = vec![false; surface.mesh.vertices().len()];
        for &vertex in ends
            .origin
            .iter()
            .chain(&ends.insertion)
            .chain(ends.held.iter().flat_map(|(_, vertices, _)| vertices))
        {
            fixed[vertex] = true;
        }
        let (Some(from), Some(to)) = (
            surface.centre_of(&ends.origin),
            surface.centre_of(&ends.insertion),
        ) else {
            return Err(spec_error(muscle, "a scaled muscle needs both ends"));
        };
        let bone_distance: Vec<f64> = surface
            .mesh
            .vertices()
            .iter()
            .map(|p| {
                bones
                    .values()
                    .map(|(bone, _)| bone.signed_distance(p))
                    .fold(f64::INFINITY, f64::min)
            })
            .collect();
        let found = size::scaled(surface, &fixed, &bone_distance, reach, &from, &to, factor)?;
        size_notes.push(format!(
            "**{}** — volume factor {factor:.4}{}: {:.1} → {:.1} cm³; belly scaled {:.4} across \
             the line from origin to insertion; largest section {:.2} → {:.2} cm²; largest \
             move {:.1} mm; {} end and held vertices unmoved",
            muscle.name,
            match (sizes.get(&muscle.name), given_back) {
                (Some(size), Some(back)) => format!(
                    " (the measured size {size:.4} times {back:.4}, the volume the remeshing took)"
                ),
                (None, Some(back)) => {
                    format!(" (the volume the remeshing took, {back:.4}; no measured size)")
                }
                _ => String::new(),
            },
            found.volume_before * 1e6,
            found.volume_after * 1e6,
            found.belly_scale,
            found.largest_before * 1e4,
            found.largest_after * 1e4,
            found.largest_move * 1e3,
            fixed.iter().filter(|&&f| f).count(),
        ));
        surfaces[index] = Surface::new(found.mesh);
    }

    // The surfaces made free of overlap with the bones the bodies are kept
    // out of and with each other, outside the muscles' ends (issue I46).
    let fixed: Vec<Vec<bool>> = prepared
        .iter()
        .zip(&surfaces)
        .map(|(ends, surface)| {
            let mut fixed = vec![false; surface.mesh.vertices().len()];
            for &vertex in ends.origin.iter().chain(&ends.insertion) {
                fixed[vertex] = true;
            }
            fixed
        })
        .collect();
    // Free tendons thinned to their measured cross-sections; the volume
    // they give up is given back over the rest of the muscle when it is
    // relaxed.
    let mut kept = fixed.clone();
    let mut tendon_notes = Vec::new();
    let mut built_surfaces: Vec<Surface> = Vec::with_capacity(surfaces.len());
    for ((muscle, surface), fixed) in spec.muscles.iter().zip(&surfaces).zip(&fixed) {
        let tendon = spec.tendons.iter().find(|t| t.muscle == muscle.name);
        // The volume's surfaces share their vertices with their neighbours:
        // a thinned tendon would leave a gap beside it.
        let Some(tendon) = tendon.filter(|_| !source.is_volume()) else {
            built_surfaces.push(Surface::new(surface.mesh.clone()));
            continue;
        };
        let index = built_surfaces.len();
        let (thin, moved, before, after) =
            thinned(&surface.mesh, fixed, &epicondyles, &up_humerus, tendon)?;
        for (keep, &was) in kept[index].iter_mut().zip(&moved) {
            *keep |= was;
        }
        tendon_notes.push(format!(
            "**{}** — the free tendon, below {:.1} mm up the humerus's axis from the middle of \
             the epicondyles (and fading over {:.0} mm above it), less its ends: {} vertices \
             drawn in toward the centre of their cross-sections square to that axis; sections \
             {:.1} to {:.1} mm² before, {:.1} to {:.1} mm² after, against the measured {:.1} mm² \
             ({} `{}`; below: {} `{}`; blend: {} `{}`). {} {} {}",
            muscle.name,
            tendon.below.value_mm,
            tendon.blend.value_mm,
            moved.iter().filter(|&&m| m).count(),
            before.0 * 1e6,
            before.1 * 1e6,
            after.0 * 1e6,
            after.1 * 1e6,
            tendon.area.value_mm2,
            tendon.area.kind,
            tendon.area.source,
            tendon.below.kind,
            tendon.below.source,
            tendon.blend.kind,
            tendon.blend.source,
            tendon.area.note,
            tendon.below.note,
            tendon.blend.note,
        ));
        built_surfaces.push(Surface::new(thin));
    }
    for tendon in &spec.tendons {
        if !spec.muscles.iter().any(|m| m.name == tendon.muscle) {
            return Err(BuildError::Spec(format!(
                "a tendon names the muscle `{}`, which the specification does not have",
                tendon.muscle
            )));
        }
    }
    let constants = &spec.constants;
    let tissue_constants = TissueConstants {
        specific_tension: constants.specific_tension.constant(),
        muscle_shear_modulus: constants.muscle_shear_modulus.constant(),
        muscle_bulk_modulus: constants.muscle_bulk_modulus.constant(),
        tendon_shear_modulus: constants.tendon_shear_modulus.constant(),
        tendon_bulk_modulus: constants.tendon_bulk_modulus.constant(),
        matrix_transverse_ratio: constants
            .matrix_transverse_ratio
            .as_ref()
            .map(ConstantSpec::constant),
        tendon_modulus: constants
            .tendon_modulus
            .as_ref()
            .map(ConstantSpec::constant),
        tendon_toe_strain: constants
            .tendon_toe_strain
            .as_ref()
            .map(ConstantSpec::constant),
        tendon_toe_shape: constants
            .tendon_toe_shape
            .as_ref()
            .map(ConstantSpec::constant),
    };
    let provisional = TissueDefinition {
        schema: TISSUE_SCHEMA,
        arm: arm.name.clone(),
        contact_reach: reach,
        constants: tissue_constants.clone(),
        septa: Vec::new(),
        muscles: spec
            .muscles
            .iter()
            .zip(&built_surfaces)
            .zip(&prepared)
            .map(|((muscle, surface), ends)| muscle_definition(muscle, surface, ends))
            .collect::<Result<_, _>>()?,
        bones: obstacles.clone(),
        ties: Vec::new(),
        interfaces: Vec::new(),
        filler: Vec::new(),
        channel_walls: Vec::new(),
    };
    let atlas_meshes: Vec<TriangleMesh> = surfaces.iter().map(|s| s.mesh.clone()).collect();
    let separated = if source.is_volume() {
        // Free of overlap by construction: measured, not moved.
        let meshes: Vec<TriangleMesh> = built_surfaces.iter().map(|s| s.mesh.clone()).collect();
        let bone_meshes_kept: Vec<TriangleMesh> = obstacles
            .iter()
            .map(|o| o.surface.mesh())
            .collect::<Result<_, _>>()
            .map_err(|error| BuildError::Atlas(format!("an obstacle: {error}")))?;
        let deepest = tissue_overlap::deepest(&meshes, &fixed, &bone_meshes_kept)?;
        let worst = deepest
            .iter()
            .fold((0.0_f64, 0.0_f64), |w, d| (w.0.max(d.0), w.1.max(d.1)));
        tissue_overlap::Separated {
            movements: meshes
                .iter()
                .zip(&deepest)
                .map(|(mesh, &(in_bone, in_muscle))| tissue_overlap::Movement {
                    moved: 0,
                    moved_area: 0.0,
                    largest: 0.0,
                    largest_vertex: 0,
                    mean_moved: 0.0,
                    rms: 0.0,
                    volume_before: mesh.signed_volume(),
                    volume_after: mesh.signed_volume(),
                    ends_drift: 0.0,
                    in_bone_before: in_bone,
                    in_muscle_before: in_muscle,
                    in_bone_after: in_bone,
                    in_muscle_after: in_muscle,
                })
                .collect(),
            meshes,
            contact_before: worst,
            contact_after: worst,
            stages: 0,
            attempts: Vec::new(),
        }
    } else {
        let stages = if options.contains(tissue_overlap::EARLIER_STAGES_OPTION) {
            tissue_overlap::EARLIER_STAGES
        } else {
            tissue_overlap::STAGES
        };
        // The earlier model is rebuilt as it was, without refining.
        let refine = !options.contains(tissue_overlap::EARLIER_STAGES_OPTION);
        tissue_overlap::relax(
            arm,
            &provisional,
            &fixed,
            &kept,
            &atlas_meshes,
            stages,
            refine,
        )?
    };
    let mut separation_notes = Vec::new();

    let mut muscles = Vec::new();
    let mut notes = Vec::new();
    for (((muscle, atlas_surface), ends), (moved, movement)) in spec
        .muscles
        .iter()
        .zip(&surfaces)
        .zip(&prepared)
        .zip(separated.meshes.iter().zip(&separated.movements))
    {
        let moved = as_written(moved, &muscle.name)?;
        let surface = &Surface::new(moved);
        let area_of = |vertices: &[usize]| vertices.iter().map(|&v| surface.area[v]).sum::<f64>();
        let atlas_area_of =
            |vertices: &[usize]| vertices.iter().map(|&v| atlas_surface.area[v]).sum::<f64>();
        let Prepared {
            from_on,
            from_name,
            to_name,
            origin,
            contact_area,
            insertion,
            held_note,
            ..
        } = ends;
        let ends_before = atlas_area_of(origin) + atlas_area_of(insertion);
        let ends_after = area_of(origin) + area_of(insertion);
        let largest_at = atlas_surface.mesh.vertices()[movement.largest_vertex];
        separation_notes.push(format!(
            "| {} | {} of {} | {:.1} | {:.2} | {:.2} | {:.3} | ({:.1}, {:.1}, {:.1}) | {:.3} | \
             {:.2}, {:.2} | {:.2}, {:.2} | {:.4} → {:.4} | {:.3} → {:.3} |",
            muscle.name,
            movement.moved,
            surface.mesh.vertices().len(),
            movement.moved_area * 1e4,
            movement.mean_moved * 1e3,
            movement.largest * 1e3,
            movement.rms * 1e3,
            largest_at.x * 1e3,
            largest_at.y * 1e3,
            largest_at.z * 1e3,
            movement.ends_drift * 1e3,
            movement.in_bone_before * 1e3,
            movement.in_muscle_before * 1e3,
            movement.in_bone_after * 1e3,
            movement.in_muscle_after * 1e3,
            movement.volume_before * 1e6,
            surface.mesh.signed_volume() * 1e6,
            ends_before * 1e4,
            ends_after * 1e4,
        ));
        let volume = surface.mesh.signed_volume();
        let has_footprint = |end: FootprintEnd| {
            spec.footprints
                .iter()
                .any(|f| f.muscle == muscle.name && f.end == end)
        };
        notes.push(format!(
            "**{}** — atlas surface {}: {} vertices, {} triangles, volume {:.1} cm³, area {:.1} \
             cm²; origin: {} vertices, {:.1} cm² on the {}{}{}; insertion: {} vertices, {:.1} \
             cm² on the {} ({}).{}{}",
            muscle.name,
            muscle.surface,
            surface.mesh.vertices().len(),
            surface.mesh.triangles().len(),
            volume * 1e6,
            surface.mesh.surface_area() * 1e4,
            origin.len(),
            area_of(origin) * 1e4,
            from_name,
            if has_footprint(FootprintEnd::Origin) {
                " (its measured footprint within the contact area, below)"
            } else {
                ""
            },
            if matches!(from_on, AttachedTo::Bone { .. }) && *contact_area > 0.0 {
                if bands.iter().any(|band| band.muscle == muscle.name) {
                    format!(
                        ", {:.2} of the area within the contact reach of it (its origin band, \
                         below)",
                        atlas_area_of(origin) / contact_area
                    )
                } else {
                    format!(
                        ", {:.2} of the area within the contact reach of it (the rest lies \
                         nearer the insertion than the line muscle's fibres are long)",
                        atlas_area_of(origin) / contact_area
                    )
                }
            } else {
                String::new()
            },
            insertion.len(),
            area_of(insertion) * 1e4,
            to_name,
            match (
                muscle.insertion.region,
                has_footprint(FootprintEnd::Insertion),
            ) {
                (_, true) => "its measured footprint within the contact area, below",
                (Region::Footprint, false) => "whole contact area",
                (Region::End, false) => "far end of the contact area",
            },
            held_note,
            if muscle.note.is_empty() {
                String::new()
            } else {
                format!(" {}", muscle.note)
            }
        ));
        let mut definition = muscle_definition(muscle, surface, ends)?;
        // Tissue round 17: an insertion whose footprint is held at its
        // enthesis says so.
        definition.insertion.enthesis = spec
            .footprints
            .iter()
            .any(|f| f.muscle == muscle.name && f.end == FootprintEnd::Insertion && f.enthesis);
        // Round P18: on the volume's surfaces the long head of biceps also
        // touches the humerus with its internal tendon and, above the
        // elbow, with its distal tendon; binding those took 117 of the 190 N
        // of its belly off before the radius. The rule binds the tendon of
        // origin in the groove, so the volume's definition says so. Tissue
        // round 13 (owner, 2026-11-18): the atlas's too, where the same rule
        // bound 6 nodes of the belly's first station to the humerus.
        definition.held_tendon_of_origin_only = !definition.held.is_empty();
        muscles.push(definition);
    }

    // Tissue round 16: another reach of an internal tendon, behind its
    // option.
    for reach in spec
        .tendon_reaches
        .iter()
        .filter(|entry| options.contains(&entry.option))
    {
        let tendon = muscles
            .iter_mut()
            .find(|m| m.name == reach.muscle)
            .and_then(|m| m.internal_tendon.as_mut())
            .ok_or_else(|| {
                BuildError::Spec(format!(
                    "tissue-spec.toml: `{}` names {}, which has no internal tendon",
                    reach.option, reach.muscle
                ))
            })?;
        tendon.from_insertion = reach.from_insertion.value_mm * 1e-3;
        tendon.note = format!(
            "{} Option `{}` (tissue round 16): reach {} mm. {} ({} `{}`)",
            tendon.note,
            reach.option,
            reach.from_insertion.value_mm,
            reach.from_insertion.note,
            reach.from_insertion.kind,
            reach.from_insertion.source
        );
    }

    // Tissue round 11: thin aponeuroses in place of slabs of tendon cubes,
    // each behind its option.
    for aponeurosis in spec
        .aponeuroses
        .iter()
        .filter(|entry| options.contains(&entry.option))
    {
        let tendon = muscles
            .iter_mut()
            .find(|m| m.name == aponeurosis.muscle)
            .and_then(|m| m.internal_tendon.as_mut())
            .filter(|t| matches!(t.face, InternalTendonFace::AwayFromBone { .. }))
            .ok_or_else(|| {
                BuildError::Spec(format!(
                    "tissue-spec.toml: `{}` names {}, which has no internal tendon away from a \
                     bone",
                    aponeurosis.option, aponeurosis.muscle
                ))
            })?;
        tendon.aponeurosis = Some(aponeurosis.definition()?);
    }

    // Issue I51: free tendons carried as lines, behind their options. The
    // surface is cut last, so that the overlaps, the sizes and the
    // attachments are those of the whole surface.
    let mut free_tendon_notes = Vec::new();
    let free_tendons: Vec<&FreeTendonSpec> = spec
        .free_tendons
        .iter()
        .filter(|entry| options.contains(&entry.option))
        .collect();
    if !free_tendons.is_empty() {
        if source.is_volume() {
            return Err(BuildError::Spec(
                "a free tendon is cut from the atlas's surfaces; the volume's bodies share their \
                 vertices with their neighbours"
                    .into(),
            ));
        }
        let assembled = biomech_arm::Arm::assemble_as_drawn(arm.clone(), Tendon::Rigid)
            .map_err(|error| BuildError::Spec(format!("the arm for the free tendons: {error}")))?;
        for entry in free_tendons {
            let unknown = || {
                BuildError::Spec(format!(
                    "tissue-spec.toml: `{}` names {}, not a muscle",
                    entry.option, entry.muscle
                ))
            };
            let index = muscles
                .iter()
                .position(|m| m.name == entry.muscle)
                .ok_or_else(unknown)?;
            let whole = muscles.get(index).ok_or_else(unknown)?.clone();
            let free = crate::tissue_forearm::TendonLineSpec {
                from_insertion_mm: entry.from_insertion_mm,
                source: entry.source.clone(),
                note: entry.note.clone(),
            };
            let (body, note) =
                crate::tissue_forearm::without_free_tendon(&assembled, arm, &whole, &free)?;
            // Every other body tied to this one must be tied to what is left.
            for other in &muscles {
                for end in [&other.origin, &other.insertion] {
                    let tied =
                        matches!(&end.on, AttachedTo::Muscle { muscle } if muscle == &entry.muscle);
                    if tied {
                        crate::tissue_forearm::check_tied_end(
                            &assembled, arm, &whole, other, end, &free,
                        )?;
                    }
                }
            }
            if let Some(slot) = muscles.get_mut(index) {
                *slot = body;
            }
            free_tendon_notes.push(note);
        }
    }

    // Tissue round 11: the brachial fascia over the free surfaces, behind
    // its option.
    let mut fascia_notes = Vec::new();
    for fascia in spec.fascia.iter().filter(|f| options.contains(&f.option)) {
        let meshes: Vec<TriangleMesh> = muscles
            .iter()
            .map(|m| m.surface.mesh())
            .collect::<Result<_, _>>()
            .map_err(|error| BuildError::Atlas(format!("fascia: {error}")))?;
        let mut others: Vec<Bvh> = Vec::new();
        for mesh in &meshes {
            others.push(Bvh::build(mesh).map_err(|e| BuildError::Atlas(format!("fascia: {e}")))?);
        }
        let mut bones = Vec::new();
        for bone in &obstacles {
            let mesh = bone
                .surface
                .mesh()
                .map_err(|error| BuildError::Atlas(format!("fascia: {error}")))?;
            bones.push(Bvh::build(&mesh).map_err(|e| BuildError::Atlas(format!("fascia: {e}")))?);
        }
        let clearance = fascia.clearance_mm * 1e-3;
        for name in &fascia.muscles {
            let index = muscles
                .iter()
                .position(|m| &m.name == name)
                .ok_or_else(|| {
                    BuildError::Spec(format!(
                        "tissue-spec.toml: the fascia names {name}, not a muscle"
                    ))
                })?;
            let mesh = &meshes[index];
            let triangles: Vec<u32> = mesh
                .triangles()
                .iter()
                .enumerate()
                .filter(|(_, corners)| {
                    let centre = corners
                        .iter()
                        .map(|&v| mesh.vertices()[v as usize])
                        .sum::<Vector3<f64>>()
                        / 3.0;
                    others
                        .iter()
                        .enumerate()
                        .filter(|(other, _)| *other != index)
                        .map(|(_, search)| search)
                        .chain(&bones)
                        .all(|search| search.closest_point_within(&centre, clearance).is_none())
                })
                .map(|(t, _)| t as u32)
                .collect();
            let area: f64 = triangles
                .iter()
                .map(|&t| {
                    let c = mesh.triangles()[t as usize].map(|v| mesh.vertices()[v as usize]);
                    0.5 * (c[1] - c[0]).cross(&(c[2] - c[0])).norm()
                })
                .sum();
            fascia_notes.push(format!(
                "- {name}: {} of {} triangles, {:.1} cm², further than {} mm from every other \
                 muscle and bone",
                triangles.len(),
                mesh.triangles().len(),
                area * 1e4,
                fascia.clearance_mm
            ));
            muscles[index].fascia = Some(biomech_arm::tissue_definition::FasciaDefinition {
                triangles,
                thickness: fascia.thickness_mm * 1e-3,
                matrix_c1: fascia.matrix_c1_mpa * 1e6,
                fibre_modulus: fascia.fibre_modulus_mpa * 1e6,
                crossed_angle: fascia.crossed_angle_deg.to_radians(),
                distal_reach: fascia.distal_reach_mm * 1e-3,
                distal_shares: fascia.distal_shares,
                source: fascia.source.clone(),
                note: fascia.note.clone(),
            });
        }
    }

    // Tissue round 12: the heads tied through their shared sheets (option
    // `triceps_sheets`), found on the shapes as written.
    let mut ties = Vec::new();
    let mut sheet_notes = Vec::new();
    for sheet in spec
        .sheets
        .iter()
        .filter(|sheet| triceps::wanted(&sheet.option, options))
    {
        let find = |name: &str| {
            muscles
                .iter()
                .position(|m: &TissueMuscleDefinition| m.name == name)
                .ok_or_else(|| {
                    BuildError::Spec(format!("sheet `{}`: no muscle `{name}`", sheet.name))
                })
        };
        let (from, into) = (find(&sheet.from)?, find(&sheet.into)?);
        let mesh = |index: usize| {
            muscles[index]
                .surface
                .mesh()
                .map_err(|error| BuildError::Atlas(format!("sheet `{}`: {error}", sheet.name)))
        };
        let from_surface = Surface::new(mesh(from)?);
        let ends: Vec<usize> = muscles[from]
            .origin
            .vertices
            .iter()
            .chain(&muscles[from].insertion.vertices)
            .map(|&v| v as usize)
            .collect();
        let vertices = triceps::sheet_vertices(
            sheet,
            &from_surface,
            &mesh(into)?,
            &ends,
            &olecranon,
            &up_humerus,
            reach,
        )?;
        // Where the two shapes as written do not lie together over the
        // sheet's range, the sheet is not built, and the report says so: a
        // tie across a gap would be a bond the anatomy does not have.
        if vertices.is_empty() {
            sheet_notes.push(format!(
                "**{}** (option `{}`): NOT BUILT — `{}` lies nowhere within {} mm of `{}` from {} \
                 to {} mm above the olecranon tip in the shapes as written.",
                sheet.name,
                sheet.option.as_deref().unwrap_or(""),
                sheet.from,
                spec.contact_reach_mm,
                sheet.into,
                sheet.start.value_mm,
                sheet.stop.value_mm
            ));
            continue;
        }
        let area: f64 = vertices.iter().map(|&v| from_surface.area[v]).sum();
        let levels = vertices
            .iter()
            .map(|&v| (from_surface.mesh.vertices()[v] - olecranon).dot(&up_humerus))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), level| {
                (low.min(level), high.max(level))
            });
        sheet_notes.push(format!(
            "**{}** (option `{}`): `{}` tied into `{}` where it lies within {} mm of it from {:.0} \
             to {:.0} mm above the olecranon tip along the humerus's axis: {} vertices, {:.1} \
             cm², found from {:.1} to {:.1} mm. Start {} `{}`: {} Stop {} `{}`: {}",
            sheet.name,
            sheet.option.as_deref().unwrap_or(""),
            sheet.from,
            sheet.into,
            spec.contact_reach_mm,
            sheet.start.value_mm,
            sheet.stop.value_mm,
            vertices.len(),
            area * 1e4,
            levels.0 * 1e3,
            levels.1 * 1e3,
            sheet.start.kind,
            sheet.start.source,
            sheet.start.note,
            sheet.stop.kind,
            sheet.stop.source,
            sheet.stop.note,
        ));
        ties.push(biomech_arm::tissue_definition::TissueTieDefinition {
            from: sheet.from.clone(),
            into: sheet.into.clone(),
            vertices: vertices.iter().map(|&v| v as u32).collect(),
            area: rounded(area),
            rule: format!(
                "the vertices within {} mm of `{}` from {} to {} mm above the olecranon tip along \
                 the humerus's axis, less its ends (`{}`, `{}`)",
                spec.contact_reach_mm,
                sheet.into,
                sheet.start.value_mm,
                sheet.stop.value_mm,
                sheet.start.source,
                sheet.stop.source
            ),
        });
    }

    // Soft-tissue round ST1: the intermuscular filler between these bodies.
    let names: Vec<&str> = muscles.iter().map(|m| m.name.as_str()).collect();
    let filler = crate::tissue_forearm::filler_laws(arm_directory, &names)?;
    // Vessels round 4: the deep veins' channel walls, on the volume's bodies.
    let channel_walls = match source {
        Surfaces::Volume(file) => channel_walls::of(file, &muscles)?,
        Surfaces::Atlas => Vec::new(),
    };
    let definition = TissueDefinition {
        schema: TISSUE_SCHEMA,
        arm: arm.name.clone(),
        contact_reach: reach,
        constants: tissue_constants,
        septa: septa
            .iter()
            .map(|septum| -> Result<_, BuildError> {
                let carrier = bones
                    .get(septum.spec.bone.as_str())
                    .map(|(_, bone)| bone.body.clone())
                    .ok_or_else(|| {
                        BuildError::Spec(format!("septum `{}`: unknown bone", septum.spec.name))
                    })?;
                Ok(TissueSeptumDefinition {
                    name: septum.spec.name.clone(),
                    bone: septum.spec.bone.clone(),
                    body: carrier,
                    surface: surface_definition(&septum.sheet),
                    note: septum.spec.note.clone(),
                })
            })
            .collect::<Result<_, _>>()?,
        muscles,
        bones: obstacles,
        ties,
        interfaces: Vec::new(),
        filler,
        channel_walls,
    };
    // The definition must pass the reader's checks before it is written.
    definition
        .check()
        .map_err(|error| BuildError::Spec(format!("the tissue definition: {error}")))?;

    let value = serde_json::to_value(&definition).map_err(BuildError::Serialize)?;
    let mut json = String::new();
    write_json(&value, 0, &mut json);
    json.push('\n');

    let mut report = String::from(
        "# Tissue bodies build report\n\nWritten by `cargo run -p arm_builder`. Do not edit.\n\n\
         ## Surfaces and attachments\n\n",
    );
    for note in &notes {
        report.push_str("- ");
        report.push_str(note);
        report.push('\n');
    }
    if !footprint_notes.is_empty() {
        let _ = write!(
            report,
            "\n## Footprints\n\nA footprint keeps the part of an attachment's contact area that \
             lies within a measured distance range from a landmark, measured along its bone's \
             axis: on the ulna from the olecranon tip toward the ulnar styloid tip, on the \
             humerus from the middle of the two epicondyles toward the centre of the head, on \
             the radius from the radial styloid tip toward the centre of the radial head (atlas \
             landmarks). The olecranon tip, the lateral epicondyle and the radial styloid tip \
             are atlas landmarks. The \
             coronoid tip is constructed: the vertex of the atlas's ulna furthest forward (the \
             world's x made square to the ulna's axis) within {:.0} mm of the olecranon tip along \
             that axis, carried onto the ulna the bodies are built on (its nearest point there; \
             tissue round 23, so that it does not move with the resampling of the bone); it \
             lies {:.1} mm down the axis from the olecranon tip and {:.1} mm in front of it. The \
             width of a footprint is left as the atlas's contact area has it.\n\n",
            CORONOID_SEARCH * 1e3,
            (coronoid - olecranon).dot(&axis) * 1e3,
            (coronoid - olecranon - axis * (coronoid - olecranon).dot(&axis)).norm() * 1e3,
        );
        for note in &footprint_notes {
            report.push_str("- ");
            report.push_str(note);
            report.push('\n');
        }
    }
    let _ = write!(
        report,
        "\n## Shapes free of overlap\n\nThe atlas draws the muscles overlapping the bones and \
         each other. Before the surfaces are written they are made free of overlap, once, so \
         that no run begins by pushing them apart (issue I46; \
         `crates/arm_builder/src/tissue_overlap.rs`): the nine bodies are built on {:.0} mm cubes \
         with their ends bound and without fibre or tendon laws, so that the overlap alone \
         loads them, their ground substance made stiff ({:.1} MPa in shear, the tissue's bulk \
         modulus) so that slender bodies hold their shape; the humerus, ulna and radius and \
         every two neighbouring bodies are kept apart as in a run, and the overlap is removed \
         over {} balances, the contact pressures updated until no contact point lies deeper \
         than {:.2} mm (as the contacts measure it: {:.2} mm in bone and {:.2} mm in another \
         body before, {:.3} and {:.3} mm after). The surfaces carried by the cubes are the new \
         shapes; the vertices of the ends on bone are put back where they were (the cubes hold \
         them still), and each muscle is given back the volume its atlas surface encloses, to \
         within {:.0e} of it, by moving its free vertices along their normals by one common \
         distance. Constructed. Distances in mm, areas in cm², volumes in cm³; the deepest \
         overlaps are of a vertex or triangle centre not wholly at an end, measured exactly on \
         the surfaces, before and after, and include points next to the ends that a run's \
         contacts leave out.\n\n| muscle | vertices moved | their area | mean move | largest \
         move | rms over the surface | where the largest was | largest move of an end's vertex \
         before it was put back | deepest in bone, in a muscle, before | after | volume | area \
         of the two ends |\n\
         |---|---|---|---|---|---|---|---|---|---|---|---|\n",
        tissue_overlap::RELAX_SPACING * 1e3,
        tissue_overlap::RELAX_SHEAR_MODULUS * 1e-6,
        separated.stages,
        tissue_overlap::RELAX_TOLERANCE * 1e3,
        separated.contact_before.0 * 1e3,
        separated.contact_before.1 * 1e3,
        separated.contact_after.0 * 1e3,
        separated.contact_after.1 * 1e3,
        tissue_overlap::VOLUME_TOLERANCE,
    );
    for note in &separation_notes {
        report.push_str(note);
        report.push('\n');
    }
    if separated.attempts.len() > 1 {
        let tried: Vec<String> = separated
            .attempts
            .iter()
            .map(|(stages, (bone, body))| {
                format!(
                    "{stages} stages: {:.2} mm in bone, {:.2} mm in another body",
                    bone * 1e3,
                    body * 1e3
                )
            })
            .collect();
        let _ = write!(
            report,
            "\nThe balance must end within its tolerance (tissue round 22): where it does not, \
             the stages are made finer by a third and the relaxation is begun again from the \
             atlas shapes. Tried, as the contacts measure it at the end: {}. The shapes above are \
             the last.\n",
            tried.join("; ")
        );
    }
    if !septum_notes.is_empty() {
        let _ = write!(
            report,
            "\n## Intermuscular septa\n\nEach septum is a rigid sheet fixed to its bone \
             (constructed; R10a's stage 1): it runs up the bone's ridge on the side of its \
             epicondyle, in rows {:.0} mm apart from the epicondyle's level, each row starting at \
             the bone's furthest vertex toward that side within {:.0} mm of the row's level and \
             reaching out, square to the humerus's axis, as far as the furthest vertex of the \
             muscles that arise from it within {:.0} mm of its plane ({:.0} to {:.0} mm). The \
             muscles' vertices within the contact reach of a sheet are bound as part of their \
             origins; the sheet is not an obstacle.\n\n",
            SEPTUM_STEP * 1e3,
            SEPTUM_SLAB * 1e3,
            SEPTUM_BAND * 1e3,
            SEPTUM_WIDTH.0 * 1e3,
            SEPTUM_WIDTH.1 * 1e3,
        );
        for note in &septum_notes {
            report.push_str("- ");
            report.push_str(note);
            report.push('\n');
        }
    }
    if !remesh_rows.is_empty() {
        report.push_str(&format!(
            "\n## The atlas surfaces remeshed (tissue round 23)\n\nEach muscle's atlas surface \
             (its largest connected part) is rebuilt with even triangles before its ends are \
             found: the target edge the first of {:?} mm that keeps the shape (at most half the \
             default bodies' 8 mm cubes), {} iterations, every vertex projected back onto the \
             atlas surface, its tips kept (`crates/arm_builder/src/tissue/remeshing.rs`; \
             `biomech::geometry::remesh`). Tolerance: {}, measured each way from the triangles' \
             centres weighted by their area; the size step below then gives back the volume the \
             flat triangles cut off.\n\n{}\n",
            remeshing::EDGE_STEPS
                .map(|s| s * remeshing::largest_edge(remeshing::BODY_CUBE_EDGE) * 1e3),
            remeshing::ITERATIONS,
            remeshing::SHAPE_TOLERANCE,
            remeshing::Remeshed::HEADER,
        ));
        for row in &remesh_rows {
            report.push_str(row);
            report.push('\n');
        }
    }
    if !size_notes.is_empty() {
        report.push_str(&format!(
            "\n## Muscles scaled to their measured size (tissue round 14)\n\nThe volume factors \
             of `spec.toml` (`size`), which also scale the line muscles' peak forces. Each \
             surface is scaled across the line from its origin's centre to its insertion's, \
             fully where a section is at least {:.0} % of the largest and not at all below {:.0} \
             % (the free tendons), each vertex about its section's centre, and less near bone: \
             none within the contact reach, fully beyond {:.0} mm more, so that a face lying on \
             bone stays on it; the ends are unmoved; one belly scale is bisected to the volume. \
             Constructed (`crates/arm_builder/src/tissue/size.rs`).\n\n",
            size::BELLY_SHARE * 100.0,
            size::TENDON_SHARE * 100.0,
            size::BONE_BAND * 1e3,
        ));
        for note in &size_notes {
            report.push_str("- ");
            report.push_str(note);
            report.push('\n');
        }
    }
    if !tendon_notes.is_empty() {
        report.push_str("\n## Tendons thinned to their measured size\n\n");
        for note in &tendon_notes {
            report.push_str("- ");
            report.push_str(note);
            report.push('\n');
        }
    }
    if !band_notes.is_empty() || !sheet_notes.is_empty() || articularis_note.is_some() {
        let named = options
            .iter()
            .map(|o| format!("`{o}`"))
            .collect::<Vec<_>>()
            .join(", ");
        report.push_str(&format!(
            "\n## The triceps: origin bands (tissue rounds 12 and 13){}\n\n",
            if named.is_empty() {
                String::new()
            } else {
                format!(", options {named}")
            }
        ));
        for note in band_notes
            .iter()
            .chain(&sheet_notes)
            .chain(articularis_note.iter())
        {
            report.push_str("- ");
            report.push_str(note);
            report.push('\n');
        }
    }
    if !fascia_notes.is_empty() {
        report.push_str("\n## Tissue round 11: the brachial fascia\n\n");
        for note in &fascia_notes {
            report.push_str(note);
            report.push('\n');
        }
    }
    if !free_tendon_notes.is_empty() {
        report.push_str("\n## Issue I51: free tendons carried as lines\n\n");
        for note in &free_tendon_notes {
            report.push_str(note);
            report.push('\n');
        }
    }
    report.push_str("\n## Obstacles\n\n");
    for bone in &definition.bones {
        let _ = writeln!(
            report,
            "- **{}** — atlas surface {}, carried by the body `{}`: {} vertices, {} triangles.",
            bone.name,
            bone.atlas_file,
            bone.body,
            bone.surface.vertices.len(),
            bone.surface.triangles.len()
        );
    }
    report.push_str(
        &tissue_arm::body_report(arm, &definition, REPORT_SPACING)
            .map_err(|error| BuildError::Spec(format!("the tissue bodies: {error}")))?,
    );
    let (json_name, report_name) = if source.is_volume() {
        report = report.replacen(
            "Written by `cargo run -p arm_builder`.",
            "Written by `cargo run -p arm_builder -- --volume` from the labelled volume's shared \
             surfaces (`models/arm/volume/arm-surfaces.json`, built by `crates/arm_volume`; round \
             P13). The bones and muscles of the builder are taken from it; neighbours share \
             their vertices where they meet, so no tendon is thinned and no overlap is relaxed \
             (the section on overlap below measures the surfaces as written).",
            1,
        );
        ("tissue-volume.json", "tissue-volume-report.md")
    } else {
        ("tissue.json", "tissue-report.md")
    };
    emit(&out_directory.join(json_name), &json, check)?;
    emit(&out_directory.join(report_name), &report, check)?;
    if !check {
        println!("{json_name}: {} bytes", json.len());
    }
    // Tissue round 23: the committed model's long head of biceps as the
    // atlas draws it, for the remeshing laboratory (the chapter "Even
    // triangles"), whose story is the atlas's own triangles.
    if !source.is_volume() && options.is_empty() && out_directory == arm_directory {
        if let Some(drawn) = atlas_drawn.get(LAB_MUSCLE) {
            let text = lab_surface(drawn, &definition, LAB_MUSCLE)?;
            emit(&out_directory.join(LAB_SURFACE_FILE), &text, check)?;
        }
    }
    Ok(extras)
}

/// Tissue round 23: the muscle the remeshing laboratory rebuilds.
const LAB_MUSCLE: &str = "biceps_long";
/// Tissue round 23: the file of [`lab_surface`], beside `tissue.json`.
pub const LAB_SURFACE_FILE: &str = "tissue-atlas-biceps-long.json";
/// How near a drawn vertex must lie to an attachment's triangles of the
/// written surface to be counted in it, in metres: the ends lie on the
/// atlas surface (the size step and the relaxation leave them, and the
/// remeshing projects onto it), the held patch within the relaxation's
/// moves.
const LAB_REACH: f64 = 1.0e-3;

/// The atlas surface `drawn` of `name` (its largest part, in the world
/// frame, before the remeshing) as JSON, with its origin, insertion and
/// first held area: each a set of its vertices that lie within
/// [`LAB_REACH`] of a triangle of that attachment on the written surface.
fn lab_surface(
    drawn: &TriangleMesh,
    definition: &TissueDefinition,
    name: &str,
) -> Result<String, BuildError> {
    let muscle = definition
        .muscle(name)
        .ok_or_else(|| BuildError::Spec(format!("the tissue definition has no `{name}`")))?;
    let written = muscle
        .surface
        .mesh()
        .map_err(|error| BuildError::Atlas(format!("{name}: {error}")))?;
    let tree = Bvh::build(&written).map_err(|error| BuildError::Atlas(error.to_string()))?;
    let held = muscle
        .held
        .first()
        .map(|h| h.vertices.clone())
        .unwrap_or_default();
    let sets = [&muscle.origin.vertices, &muscle.insertion.vertices, &held];
    let mut regions: Vec<Vec<u32>> = vec![Vec::new(); sets.len()];
    for (index, vertex) in drawn.vertices().iter().enumerate() {
        let found = tree.closest_point(vertex);
        if found.distance > LAB_REACH {
            continue;
        }
        let corners = written.triangles()[found.triangle];
        if let Some(k) = sets
            .iter()
            .position(|set| corners.iter().all(|c| set.contains(c)))
        {
            regions[k].push(index as u32);
        }
    }
    let value = serde_json::json!({
        "note": "Written by `cargo run -p arm_builder` (tissue round 23). Do not edit. The long head of biceps as the atlas (BodyParts3D, CC BY 4.0) draws it, in the world frame, before the builder remeshes it; origin, insertion and held: its vertices within 1 mm of that attachment's triangles in tissue.json. Read by the remeshing laboratory.",
        "surface": surface_definition(drawn),
        "origin": regions[0],
        "insertion": regions[1],
        "held": regions[2],
    });
    let mut json = String::new();
    write_json(&value, 0, &mut json);
    json.push('\n');
    Ok(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds the tissue definition from the atlas and the committed arm
    /// definition and compares it with the committed files, printing the
    /// separation's rounds with `KENOMA_SEPARATE_TRACE`: the tissue step of
    /// `cargo run -p arm_builder -- --check` alone, for work on it.
    #[test]
    #[ignore = "builds the tissue definition from the atlas; about a minute"]
    fn the_tissue_definition_builds_as_committed() -> Result<(), Box<dyn std::error::Error>> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let arm_directory = root.join("models").join("arm");
        let atlas = Atlas::open(&root.join("models").join("atlas").join("bodyparts3d"))?;
        let arm: ArmDefinition = serde_json::from_str(&read(&arm_directory.join("arm.json"))?)?;
        let check = std::env::var("KENOMA_TISSUE_WRITE").is_err();
        // The committed tissue keeps the atlas sizes (tissue round 14).
        build(&atlas, &arm_directory, &arm, &Sizes::new(), check)?;
        Ok(())
    }

    /// Tissue round 16: a septum's obstacle is a closed slab, its triangles
    /// facing outward, as thick as asked about the sheet.
    #[test]
    fn a_septum_obstacle_is_a_closed_outward_slab_about_its_sheet(
    ) -> Result<(), Box<dyn std::error::Error>> {
        // A bone: a cylinder of 10 mm radius along z, 150 mm long.
        let (rings, around, radius) = (76_u32, 16_u32, 0.010);
        let mut vertices = Vec::new();
        for ring in 0..rings {
            for k in 0..around {
                let angle = std::f64::consts::TAU * f64::from(k) / f64::from(around);
                vertices.push(Vector3::new(
                    radius * angle.cos(),
                    radius * angle.sin(),
                    0.002 * f64::from(ring),
                ));
            }
        }
        let mut triangles = Vec::new();
        for ring in 0..rings - 1 {
            for k in 0..around {
                let (a, b) = (ring * around + k, ring * around + (k + 1) % around);
                triangles.push([a, b, b + around]);
                triangles.push([a, b + around, a + around]);
            }
        }
        let bone = TriangleMesh::new(vertices, triangles)?;
        let spec: SeptumSpec = toml::from_str(
            r#"
            name = "test_septum"
            bone = "humerus"
            from = "medial_epicondyle"
            muscles = []
            muscles_source = ""
            origins = false
            note = ""
            top = { value_mm = 100.0, kind = "chosen", source = "", note = "" }
            obstacle_thickness = { value_mm = 3.0, kind = "chosen", source = "", note = "" }
            "#,
        )?;
        let septum = septum(
            &spec,
            &bone,
            &Vector3::zeros(),
            &Vector3::x(),
            &Vector3::z(),
            &[],
        )?;
        let slab = septum.slab(0.003)?;
        assert!(slab.topology().is_closed_and_oriented());
        let expected = septum.sheet.surface_area() * 0.003;
        let volume = slab.signed_volume();
        assert!(
            (volume - expected).abs() < 1e-3 * expected,
            "{volume} m³ against {expected} m³"
        );
        Ok(())
    }
}
