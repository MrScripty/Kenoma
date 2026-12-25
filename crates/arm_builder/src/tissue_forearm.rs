//! Lane T, stage F0: the staged forearm bodies (`models/arm/tissue-forearm.json`)
//! and the interface law of every pair of neighbouring bodies
//! (`models/arm/tissue-interfaces.toml`, report R22b section 4).
//!
//! A forearm muscle's body ends at its musculotendinous junction and its
//! tendon runs on as a line through the retinacula to its insertion
//! (`biomech::tissue::tendon_line`). For each muscle of the hand-written
//! `models/arm/tissue-forearm-spec.toml` this step takes its atlas surface,
//! finds the place on its line muscle's path (in the atlas pose) the
//! measured length of free tendon short of the insertion, cuts the surface
//! there square to the path and closes the cut with a flat cap. The cap is
//! the body's end, which its tendon line pulls; the origin is where the
//! surface lies on the bone named, by the rule of `tissue-spec.toml`.
//!
//! The bodies are written beside the committed `tissue.json`, not into it,
//! and built only when a run asks for them (staged), until they are
//! validated (the owner's rule: a part is staged until it is validated,
//! then on by default). A body the spec marks `on_by_default` is named in
//! the file's `on_by_default` and is part of the default tissue arm
//! (`TissueDefinition::atlas`; since tissue round 24 extensor carpi
//! radialis brevis). With them go
//! the laws of the interface table's pairs whose two bodies are then built.
//! Their surfaces are not relaxed against the nine committed bodies (the
//! relaxation would move those): since tissue round 21 each is pushed out of
//! them instead, the committed bodies keeping their shapes
//! (`tissue_overlap::push_out`); the report gives the overlap before and
//! after.

use std::fmt::Write as _;
use std::path::Path;

use biomech::geometry::mesh::TriangleMesh;
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_definition::{
    AttachedTo, AttachmentDefinition, OriginTendonDefinition, PairLaw, PairLawDefinition,
    StagedBodies, TendonLineDefinition, TissueDefinition, TissueMuscleDefinition, TISSUE_SCHEMA,
};
use biomech_arm::Arm;
use nalgebra::Vector3;
use serde::Deserialize;

use crate::atlas::Atlas;
use crate::surface::{Bone, Surface};
use crate::tissue::{as_written, main_part, rounded, surface_definition, write_json, Sizes};
use crate::tissue_overlap;
use crate::{emit, read, BuildError};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ForearmSpec {
    muscles: Vec<StagedSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StagedSpec {
    name: String,
    surface: String,
    /// The bone the origin lies on (an obstacle of `tissue.json`).
    origin: String,
    /// The bone the tendon inserts on and the arm's body that carries it.
    insertion: InsertionSpec,
    /// The edge of the body's own cubes, in millimetres.
    cube_edge_mm: f64,
    cube_edge_note: String,
    tendon_line: TendonLineSpec,
    /// Lane T, round 20: a tendon of origin from a measured place on the
    /// bone to the body, in place of binding the body's contact with it.
    #[serde(default)]
    origin_tendon: Option<OriginTendonSpec>,
    /// Tissue round 24: the body is validated and part of the default
    /// tissue arm (`StagedBodies::on_by_default`); otherwise staged.
    #[serde(default)]
    on_by_default: bool,
    #[serde(default)]
    note: String,
}

/// Where a staged body's tendon of origin is attached, measured from the
/// lateral epicondyle in the humerus's anatomical axes: proximal along the
/// humerus's axis (from the middle of the epicondyles to the centre of the
/// head), medial along the epicondyles' line made square to it, anterior
/// square to both (toward the capitellum's side of the epicondyle).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OriginTendonSpec {
    /// Only `lateral_epicondyle` (an atlas landmark).
    from: String,
    proximal_mm: f64,
    anterior_mm: f64,
    medial_mm: f64,
    source: String,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct InsertionSpec {
    bone: String,
    body: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TendonLineSpec {
    /// Free tendon from the junction to the insertion, in millimetres.
    pub from_insertion_mm: f64,
    pub source: String,
    pub note: String,
}

/// `tissue-interfaces.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct InterfaceTable {
    /// The table's labels for the bodies, by the arm's muscle names.
    names: Vec<NameSpec>,
    pairs: Vec<PairSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NameSpec {
    label: String,
    muscle: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PairSpec {
    first: String,
    second: String,
    /// Shared area in the atlas pose (R22b section 4.3), cm².
    area_cm2: f64,
    law: PairLaw,
    #[serde(default)]
    bonded_near_origin_mm: Option<f64>,
    source: String,
    note: String,
}

/// The part of `mesh` on the side of the plane through `point` that
/// `normal` points to, closed by a flat cap over the cut (a fan from the
/// centre of each loop of the cut), and the indices of the cap's vertices.
/// Vertices that lie within `clearance` of the plane are moved off it first
/// (by shifting the plane), so that no sliver is made.
pub fn cut(
    mesh: &TriangleMesh,
    point: &Vector3<f64>,
    normal: &Vector3<f64>,
    clearance: f64,
) -> Result<(TriangleMesh, Vec<usize>, usize), BuildError> {
    let normal = normal
        .try_normalize(1e-12)
        .ok_or_else(|| BuildError::Atlas("a cut needs a direction".into()))?;
    let mut offset = 0.0;
    let side = |offset: f64| -> Vec<f64> {
        mesh.vertices()
            .iter()
            .map(|v| normal.dot(&(v - point)) - offset)
            .collect()
    };
    let mut distance = side(offset);
    for _ in 0..50 {
        if distance.iter().all(|d| d.abs() >= clearance) {
            break;
        }
        offset += clearance;
        distance = side(offset);
    }
    if distance.iter().any(|d| d.abs() < clearance) {
        return Err(BuildError::Atlas(
            "no plane near the cut clears the vertices".into(),
        ));
    }
    let mut vertices: Vec<Vector3<f64>> = Vec::new();
    let mut kept = vec![u32::MAX; mesh.vertices().len()];
    for (index, vertex) in mesh.vertices().iter().enumerate() {
        if distance[index] > 0.0 {
            kept[index] = vertices.len() as u32;
            vertices.push(*vertex);
        }
    }
    let mut crossing = std::collections::BTreeMap::new();
    let mut cross = |a: u32, b: u32, vertices: &mut Vec<Vector3<f64>>| -> u32 {
        let key = (a.min(b), a.max(b));
        *crossing.entry(key).or_insert_with(|| {
            let (va, vb) = (mesh.vertices()[a as usize], mesh.vertices()[b as usize]);
            let (da, db) = (distance[a as usize], distance[b as usize]);
            vertices.push(va + (vb - va) * (da / (da - db)));
            (vertices.len() - 1) as u32
        })
    };
    let mut triangles: Vec<[u32; 3]> = Vec::new();
    // Edges of the cap, each the reverse of the kept surface's new edge.
    let mut cap_edges: Vec<(u32, u32)> = Vec::new();
    for corners in mesh.triangles() {
        let inside = corners.map(|c| distance[c as usize] > 0.0);
        let count = inside.iter().filter(|&&i| i).count();
        match count {
            3 => triangles.push(corners.map(|c| kept[c as usize])),
            0 => {}
            _ => {
                // Turn the triangle so that its odd corner comes first.
                let odd = (0..3)
                    .find(|&k| inside[k] != inside[(k + 1) % 3] && inside[k] != inside[(k + 2) % 3])
                    .ok_or_else(|| BuildError::Atlas("a cut triangle has no odd corner".into()))?;
                let [a, b, c] = [corners[odd], corners[(odd + 1) % 3], corners[(odd + 2) % 3]];
                let ab = cross(a, b, &mut vertices);
                let ca = cross(c, a, &mut vertices);
                if count == 1 {
                    // a kept, b and c cut away.
                    triangles.push([kept[a as usize], ab, ca]);
                    cap_edges.push((ca, ab));
                } else {
                    // b and c kept, a cut away.
                    let bc_b = kept[b as usize];
                    let bc_c = kept[c as usize];
                    triangles.push([ab, bc_b, bc_c]);
                    triangles.push([ab, bc_c, ca]);
                    cap_edges.push((ab, ca));
                }
            }
        }
    }
    // Walk the cap's edges into loops and close each by a fan from its
    // centre.
    let mut next: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    for &(from, to) in &cap_edges {
        if next.insert(from, to).is_some() {
            return Err(BuildError::Atlas(
                "the cut is not a set of simple loops".into(),
            ));
        }
    }
    let mut cap = Vec::new();
    let mut loops = 0;
    let mut seen = std::collections::BTreeSet::new();
    for &(start, _) in &cap_edges {
        if !seen.insert(start) {
            continue;
        }
        let mut ring = vec![start];
        let mut at = start;
        loop {
            at = *next
                .get(&at)
                .ok_or_else(|| BuildError::Atlas("the cut leaves an open edge".into()))?;
            if at == start {
                break;
            }
            seen.insert(at);
            ring.push(at);
        }
        let centre: Vector3<f64> = ring
            .iter()
            .map(|&v| vertices[v as usize])
            .sum::<Vector3<f64>>()
            / ring.len() as f64;
        let middle = vertices.len() as u32;
        vertices.push(centre);
        for (index, &from) in ring.iter().enumerate() {
            let to = ring[(index + 1) % ring.len()];
            triangles.push([middle, from, to]);
        }
        cap.extend(ring.iter().map(|&v| v as usize));
        cap.push(middle as usize);
        loops += 1;
    }
    let mesh = TriangleMesh::new(vertices, triangles)
        .map_err(|error| BuildError::Atlas(format!("the cut surface: {error}")))?;
    if !mesh.topology().is_closed_and_oriented() || mesh.signed_volume() <= 0.0 {
        return Err(BuildError::Atlas("the cut surface is not closed".into()));
    }
    cap.sort_unstable();
    Ok((mesh, cap, loops))
}

/// Where along the line muscle `name`'s path in the atlas pose the body is
/// cut, `from_insertion` short of the insertion: the place, the path's
/// direction there toward the origin, the first point of the arm
/// definition's path beyond it, and by how much the wraps of the span it
/// falls in, left out, lengthen the path (at most `wrap_left_out`).
fn cut_place(
    assembled: &Arm,
    arm: &ArmDefinition,
    name: &str,
    from_insertion: f64,
    wrap_left_out: f64,
) -> Result<(Vector3<f64>, Vector3<f64>, usize, f64), BuildError> {
    let index = assembled
        .muscle(name)
        .ok_or_else(|| BuildError::Spec(format!("the arm has no muscle `{name}`")))?;
    let line = &assembled.model.muscles()[index];
    let skeleton = assembled.model.skeleton();
    let kinematics = skeleton
        .kinematics(&assembled.reference_pose())
        .map_err(|error| BuildError::Spec(format!("{name}: {error}")))?;
    let points: Vec<Vector3<f64>> = line
        .path
        .points()
        .iter()
        .map(|p| kinematics.point(p.link, &p.location))
        .collect::<Result<_, _>>()
        .map_err(|error| BuildError::Spec(format!("{name}: {error}")))?;
    let definition = arm
        .muscles
        .iter()
        .find(|m| m.name == name)
        .ok_or_else(|| BuildError::Spec(format!("the arm has no muscle `{name}`")))?;
    // Length of the path beyond each point, to the insertion, with its
    // wraps: the path from that point on.
    let beyond = |first: usize| -> Result<f64, BuildError> {
        if first + 1 == points.len() {
            return Ok(0.0);
        }
        let wraps = line
            .path
            .wraps()
            .iter()
            .filter(|w| w.after_point >= first)
            .map(|w| biomech::path::PathWrap {
                after_point: w.after_point - first,
                ..*w
            })
            .collect();
        biomech::path::MusclePath::with_wraps(line.path.points()[first..].to_vec(), wraps)
            .and_then(|path| path.length_in(&kinematics))
            .map_err(|error| BuildError::Spec(format!("{name}: {error}")))
    };
    for first in 1..points.len() {
        let (inner, outer) = (beyond(first)?, beyond(first - 1)?);
        if from_insertion >= inner && from_insertion < outer {
            let wrapped = line.path.wraps().iter().any(|w| w.after_point == first - 1);
            // Issue I51: a tendon line runs straight from the cut to the
            // span's end, without the span's wraps. They may be left out
            // only where they hardly turn the path in the atlas pose.
            let straight = (points[first - 1] - points[first]).norm();
            let left_out = outer - inner - straight;
            if wrapped && left_out <= wrap_left_out {
                let toward_origin = (points[first - 1] - points[first]).normalize();
                let at = points[first] + toward_origin * (from_insertion - inner);
                return Ok((at, toward_origin, first, left_out));
            }
            if wrapped {
                return Err(BuildError::Spec(format!(
                    "{name}: the junction falls in a span with a wrap ({} of the {} points)",
                    first,
                    definition.points.len()
                )));
            }
            let toward_origin = (points[first - 1] - points[first]).normalize();
            let at = points[first] + toward_origin * (from_insertion - inner);
            return Ok((at, toward_origin, first, 0.0));
        }
    }
    Err(BuildError::Spec(format!(
        "{name}: the path is shorter than {:.1} mm of free tendon",
        from_insertion * 1e3
    )))
}

/// Issue I51: how much the wraps of the span a free tendon is cut in may
/// lengthen the line muscle's path in the atlas pose, in metres, for the
/// tendon line to leave them out: under one per cent of the 63 mm tendon it
/// is used for (chosen; the build report gives the length left out).
const WRAP_LEFT_OUT: f64 = 5e-4;

/// Issue I51: the body `whole` without its free tendon: cut `free` short of
/// its insertion on bone, along its line muscle's path in the atlas pose and
/// square to it, its insertion the cap of the cut, pulled by a tendon line to
/// where the whole body inserted. Its stored volume stays the whole
/// muscle's, which sets its peak force; its internal tendon is measured from
/// its new end. Returns the body and a line for the report.
pub fn without_free_tendon(
    assembled: &Arm,
    arm: &ArmDefinition,
    whole: &TissueMuscleDefinition,
    free: &TendonLineSpec,
) -> Result<(TissueMuscleDefinition, String), BuildError> {
    let name = &whole.name;
    let AttachedTo::Bone { bone, body } = &whole.insertion.on else {
        return Err(BuildError::Spec(format!(
            "{name}: a free tendon needs an insertion on bone"
        )));
    };
    let from_insertion = free.from_insertion_mm * 1e-3;
    let (at, toward_origin, first, left_out) =
        cut_place(assembled, arm, name, from_insertion, WRAP_LEFT_OUT)?;
    let mesh = whole
        .surface
        .mesh()
        .map_err(|error| BuildError::Atlas(format!("{name}: {error}")))?;
    let (cut_mesh, cap, loops) = cut(&mesh, &at, &toward_origin, 2e-4)?;
    if loops != 1 {
        return Err(BuildError::Atlas(format!(
            "{name}: the cut through its free tendon makes {loops} loops, not one"
        )));
    }
    let cut_mesh = as_written(&cut_mesh, name)?;
    let surface = Surface::new(cut_mesh);
    let area = |vertices: &[u32]| {
        vertices
            .iter()
            .filter_map(|&v| surface.area.get(v as usize))
            .sum::<f64>()
    };
    // The cut keeps the vertices beyond it as they were, in their order.
    let mut kept: Vec<Option<u32>> = Vec::with_capacity(mesh.vertices().len());
    let mut next = 0_usize;
    for vertex in mesh.vertices() {
        let same = surface
            .mesh
            .vertices()
            .get(next)
            .is_some_and(|v| (v - vertex).norm() < 1e-9);
        kept.push(if same { u32::try_from(next).ok() } else { None });
        next += usize::from(same);
    }
    let carried = |end: &AttachmentDefinition, whole_only: bool| {
        let vertices: Vec<u32> = end
            .vertices
            .iter()
            .filter_map(|&v| kept.get(v as usize).copied().flatten())
            .collect();
        if whole_only && vertices.len() != end.vertices.len() {
            return Err(BuildError::Atlas(format!(
                "{name}: the cut through its free tendon reaches its origin"
            )));
        }
        Ok(AttachmentDefinition {
            area: rounded(area(&vertices)),
            vertices,
            ..end.clone()
        })
    };
    let mut internal_tendon = whole.internal_tendon.clone();
    if let Some(tendon) = &mut internal_tendon {
        if tendon.from_insertion <= from_insertion {
            return Err(BuildError::Spec(format!(
                "{name}: its internal tendon ends within its free tendon"
            )));
        }
        tendon.from_insertion = rounded(tendon.from_insertion - from_insertion);
    }
    let cap: Vec<u32> = cap.iter().map(|&v| v as u32).collect();
    let cap_area = area(&cap);
    // The cut face itself: `area` counts, as every attachment's does, a
    // share of the triangles beside it.
    let face: f64 = surface
        .mesh
        .triangles()
        .iter()
        .filter(|corners| corners.iter().all(|corner| cap.contains(corner)))
        .filter_map(|corners| {
            let vertices = surface.mesh.vertices();
            let [a, b, c] = corners.map(|corner| vertices.get(corner as usize));
            let (a, b, c) = (a?, b?, c?);
            Some(0.5 * (b - a).cross(&(c - a)).norm())
        })
        .sum();
    let note = format!(
        "- **{name}**: cut {:.1} mm along its line short of its insertion ({}), square to the \
         line; the cut face {:.1} mm² over {} vertices; the body {:.2} cm³ of the whole surface's \
         {:.2} cm³, whose volume sets its peak force. Its free tendon runs on as a line to its \
         insertion on the {bone}, with no thickness, bending stiffness or contact, and without the \
         line muscle's wraps between them, which lengthen its path by {:.2} mm in the atlas \
         pose. {}",
        free.from_insertion_mm,
        free.source,
        face * 1e6,
        cap.len(),
        surface.mesh.signed_volume() * 1e6,
        whole.volume * 1e6,
        left_out * 1e3,
        free.note
    );
    let body = TissueMuscleDefinition {
        surface: surface_definition(&surface.mesh),
        origin: carried(&whole.origin, true)?,
        insertion: AttachmentDefinition {
            on: AttachedTo::TendonLine {
                bone: bone.clone(),
                body: body.clone(),
            },
            vertices: cap,
            area: rounded(cap_area),
            rule: format!(
                "the cap of the cut {} mm along the line short of the insertion ({})",
                free.from_insertion_mm, free.source
            ),
            enthesis: false,
        },
        held: whole
            .held
            .iter()
            .map(|area| carried(area, false))
            .collect::<Result<_, _>>()?,
        internal_tendon,
        tendon_line: Some(TendonLineDefinition {
            first_point: first,
            from_insertion: rounded(from_insertion),
            source: free.source.clone(),
            note: free.note.clone(),
        }),
        ..whole.clone()
    };
    Ok((body, note))
}

/// Issue I51: that `tied`, an end of the body `other` on the body `whole`,
/// lies wholly beyond the free tendon cut from `whole`.
pub fn check_tied_end(
    assembled: &Arm,
    arm: &ArmDefinition,
    whole: &TissueMuscleDefinition,
    other: &TissueMuscleDefinition,
    tied: &AttachmentDefinition,
    free: &TendonLineSpec,
) -> Result<(), BuildError> {
    let (at, toward_origin, _, _) = cut_place(
        assembled,
        arm,
        &whole.name,
        free.from_insertion_mm * 1e-3,
        WRAP_LEFT_OUT,
    )?;
    let lost = tied
        .vertices
        .iter()
        .filter_map(|&v| other.surface.vertices.get(v as usize))
        .filter(|v| toward_origin.dot(&(Vector3::new(v[0], v[1], v[2]) - at)) <= 0.0)
        .count();
    if lost > 0 {
        return Err(BuildError::Spec(format!(
            "{}: {lost} of the vertices that tie it to {} lie along the free tendon cut from it",
            other.name, whole.name
        )));
    }
    Ok(())
}

/// The direction of the line muscle `name`'s first span, from its origin
/// toward its next point, in the atlas pose.
fn first_span(assembled: &Arm, name: &str) -> Result<Vector3<f64>, BuildError> {
    let index = assembled
        .muscle(name)
        .ok_or_else(|| BuildError::Spec(format!("the arm has no muscle `{name}`")))?;
    let line = &assembled.model.muscles()[index];
    let kinematics = assembled
        .model
        .skeleton()
        .kinematics(&assembled.reference_pose())
        .map_err(|error| BuildError::Spec(format!("{name}: {error}")))?;
    let point = |i: usize| {
        let p = line.path.points().get(i).ok_or_else(|| {
            BuildError::Spec(format!("{name}: the line muscle's path has one point"))
        })?;
        kinematics
            .point(p.link, &p.location)
            .map_err(|error| BuildError::Spec(format!("{name}: {error}")))
    };
    (point(1)? - point(0)?)
        .try_normalize(1e-12)
        .ok_or_else(|| BuildError::Spec(format!("{name}: its first span has no length")))
}

/// The place of a staged body's tendon of origin on the humerus, in the
/// world frame of the atlas pose.
fn origin_tendon(
    atlas: &Atlas,
    spec: &OriginTendonSpec,
    name: &str,
) -> Result<OriginTendonDefinition, BuildError> {
    if spec.from != "lateral_epicondyle" {
        return Err(BuildError::Spec(format!(
            "{name}: a tendon of origin is placed from `lateral_epicondyle`, not `{}`",
            spec.from
        )));
    }
    let lateral = atlas.landmark("lateral_epicondyle")?;
    let up = crate::tissue::humerus_axis(atlas)?;
    let across = atlas.landmark("medial_epicondyle")? - lateral;
    let medial = (across - up * across.dot(&up))
        .try_normalize(1e-12)
        .ok_or_else(|| BuildError::Atlas("the epicondyles lie on the humerus's axis".into()))?;
    let mut anterior = up.cross(&medial);
    if (atlas.landmark("capitellum_centre")? - lateral).dot(&anterior) < 0.0 {
        anterior = -anterior;
    }
    let at = lateral
        + (up * spec.proximal_mm + anterior * spec.anterior_mm + medial * spec.medial_mm) * 1e-3;
    Ok(OriginTendonDefinition {
        at: [rounded(at.x), rounded(at.y), rounded(at.z)],
        source: spec.source.clone(),
        note: spec.note.clone(),
    })
}

/// Builds `tissue-forearm.json` and its report from the staged spec and the
/// interface table, beside the committed `tissue.json` (read from
/// `arm_directory`, which must be built first).
pub fn build(
    atlas: &Atlas,
    arm_directory: &Path,
    arm: &ArmDefinition,
    sizes: &Sizes,
    check: bool,
) -> Result<(), BuildError> {
    let spec: ForearmSpec =
        toml::from_str(&read(&arm_directory.join("tissue-forearm-spec.toml"))?)?;
    let table: InterfaceTable =
        toml::from_str(&read(&arm_directory.join("tissue-interfaces.toml"))?)?;
    let committed = TissueDefinition::from_json(&read(&arm_directory.join("tissue.json"))?)
        .map_err(|error| BuildError::Spec(format!("tissue.json: {error}")))?;
    let assembled = Arm::assemble_as_drawn(arm.clone(), Tendon::Rigid)
        .map_err(|error| BuildError::Spec(format!("the arm for the staged bodies: {error}")))?;
    let reach = committed.contact_reach;
    let mut report = String::from(
        "# Staged forearm bodies build report\n\nWritten by `cargo run -p arm_builder` \
         (`tissue-forearm.json`, lane T stage F0). Do not edit.\n\n## Bodies\n\n",
    );
    let mut muscles = Vec::new();
    for staged in &spec.muscles {
        let whole = Surface::new(as_written(&atlas.mesh(&staged.surface)?, &staged.name)?);
        let mesh = main_part(&whole)
            .map_err(|error| BuildError::Atlas(format!("surface of `{}`: {error}", staged.name)))?;
        let atlas_mesh = mesh.clone();
        let from_insertion = staged.tendon_line.from_insertion_mm * 1e-3;
        let (at, toward_origin, first, _) =
            cut_place(&assembled, arm, &staged.name, from_insertion, 0.0)?;
        // Lane T, round 20: a body with a tendon of origin is first cut at
        // the tendon's place, square to the line muscle's first span, and
        // keeps the part beyond it; the cap of that cut is its origin.
        let origin_tendon = match &staged.origin_tendon {
            Some(spec) => Some(origin_tendon(atlas, spec, &staged.name)?),
            None => None,
        };
        let (start_mesh, proximal) = match &origin_tendon {
            Some(tendon) => {
                let place = Vector3::new(tendon.at[0], tendon.at[1], tendon.at[2]);
                let along = first_span(&assembled, &staged.name)?;
                let (kept, cap, _) = cut(&mesh, &place, &along, 2e-4)?;
                let kept = as_written(&kept, &staged.name)?;
                let cap: Vec<Vector3<f64>> = cap.iter().map(|&v| kept.vertices()[v]).collect();
                (kept, Some(cap))
            }
            None => (mesh.clone(), None),
        };
        let (cut_mesh, cap, loops) = cut(&start_mesh, &at, &toward_origin, 2e-4)?;
        let cut_mesh = as_written(&cut_mesh, &staged.name)?;
        // The proximal cap's vertices in the twice-cut surface (the second
        // cut moves none of them).
        let proximal_cap: Option<Vec<usize>> = match &proximal {
            Some(points) => Some(
                points
                    .iter()
                    .map(|p| {
                        cut_mesh
                            .vertices()
                            .iter()
                            .position(|q| (q - p).norm() < 1e-6)
                            .ok_or_else(|| {
                                BuildError::Spec(format!(
                                    "{}: the origin's cap is lost by the cut at the junction",
                                    staged.name
                                ))
                            })
                    })
                    .collect::<Result<_, _>>()?,
            ),
            None => None,
        };
        // Tissue round 23: the cut surface remeshed with even triangles of
        // at most half its own cube edge (`tissue::remeshing`), the caps'
        // edges kept as feature loops; the caps are the remeshed triangles
        // of their regions. The line muscle's volume stays the atlas
        // surface's (below).
        let mut regions = vec![cap.iter().map(|&v| v as u32).collect::<Vec<u32>>()];
        if let Some(proximal) = &proximal_cap {
            regions.push(proximal.iter().map(|&v| v as u32).collect());
        }
        let remeshed = crate::tissue::remeshing::remeshed(
            &cut_mesh,
            &staged.name,
            staged.cube_edge_mm * 1e-3,
            &regions,
        )?;
        let _ = writeln!(
            report,
            "- **{}** remeshed after its cuts (tissue round 23): target edge at most {:.1} mm, \
             half its cubes', the caps' edges kept ({}).\n\n{}\n{}\n",
            staged.name,
            0.5 * staged.cube_edge_mm,
            crate::tissue::remeshing::SHAPE_TOLERANCE,
            crate::tissue::remeshing::Remeshed::HEADER,
            remeshed.row(&staged.name)
        );
        let region_vertices = |region: u8| -> Vec<usize> {
            let mut found: Vec<usize> = remeshed
                .mesh
                .triangles()
                .iter()
                .zip(&remeshed.regions)
                .filter(|(_, &r)| r == region)
                .flat_map(|(corners, _)| corners.iter().map(|&v| v as usize))
                .collect();
            found.sort_unstable();
            found.dedup();
            found
        };
        let cap = region_vertices(1);
        let proximal_cap = proximal_cap.map(|_| region_vertices(2));
        let surface = Surface::new(as_written(&remeshed.mesh, &staged.name)?);
        let bone = committed
            .bones
            .iter()
            .find(|b| b.name == staged.origin)
            .ok_or_else(|| {
                BuildError::Spec(format!("{}: no bone `{}`", staged.name, staged.origin))
            })?;
        let bone_mesh = bone
            .surface
            .mesh()
            .map_err(|error| BuildError::Atlas(format!("{}: {error}", bone.name)))?;
        let origin = match &proximal_cap {
            Some(cap) => cap.clone(),
            None => surface.touching(&Bone::new(&bone.name, vec![bone_mesh])?, reach),
        };
        if origin.is_empty() {
            return Err(BuildError::Spec(format!(
                "{}: its surface does not touch the {}",
                staged.name, staged.origin
            )));
        }
        // Tissue round 21: the staged body pushed out of the committed
        // bodies, which keep their shapes (the atlas drew ECRB 1.2 mm inside
        // ECRL, more than the curl allows between paired bodies); its ends
        // stay where they are.
        let mut ends = vec![false; surface.mesh.vertices().len()];
        for &v in origin.iter().chain(&cap) {
            ends[v] = true;
        }
        let committed_meshes: Vec<TriangleMesh> = committed
            .muscles
            .iter()
            .map(|m| m.surface.mesh())
            .collect::<Result<_, _>>()
            .map_err(|error| BuildError::Atlas(format!("a committed body: {error}")))?;
        let bone_meshes: Vec<TriangleMesh> = committed
            .bones
            .iter()
            .map(|b| b.surface.mesh())
            .collect::<Result<_, _>>()
            .map_err(|error| BuildError::Atlas(format!("a bone: {error}")))?;
        let pushed = tissue_overlap::push_out(&surface.mesh, &ends, &committed_meshes)?;
        let in_bone = |mesh: &TriangleMesh| -> Result<f64, BuildError> {
            Ok(
                tissue_overlap::deepest(std::slice::from_ref(mesh), &[ends.clone()], &bone_meshes)?
                    [0]
                .0,
            )
        };
        let (bone_before, bone_after) = (in_bone(&surface.mesh)?, in_bone(&pushed.mesh)?);
        let pushed_note = format!(
            "Pushed out of the committed bodies, which keep their shapes (tissue round 21): its \
             deepest free point inside one {:.2} mm before, {:.2} mm after ({} rounds; clearance \
             {} mm, chosen); {} vertices moved, at most {:.2} mm, {:.2} mm on average by area; \
             the volume kept. Deepest inside a bone (not pushed) {:.2} mm before, {:.2} mm after.",
            pushed.before * 1e3,
            pushed.after * 1e3,
            pushed.rounds,
            tissue_overlap::STAGED_CLEARANCE * 1e3,
            pushed.moved,
            pushed.largest * 1e3,
            pushed.mean_moved * 1e3,
            bone_before * 1e3,
            bone_after * 1e3,
        );
        let surface = Surface::new(pushed.mesh);
        let area = |vertices: &[usize]| vertices.iter().map(|&v| surface.area[v]).sum::<f64>();
        // The line muscle's volume (its atlas surface, whole, at the size
        // `spec.toml` gives it), which sets its peak force.
        let factor = sizes.get(&staged.name).copied().unwrap_or(1.0);
        let volume = rounded(atlas_mesh.signed_volume() * 1e6) / 1e6 * factor;
        let body_volume = surface.mesh.signed_volume();
        let _ = writeln!(
            report,
            "- **{}** ({}): cut {:.1} mm along its line short of the insertion ({}), square to \
             the line, {loops} loop(s); cap {:.1} mm² over {} vertices; the body {:.2} cm³ of \
             the whole surface's {:.2} cm³ (the line muscle's volume, at the size factor \
             {factor}, {:.2} cm³, sets its peak force). Origin on the {}: {:.2} cm² over {} \
             vertices ({}). Cubes of {} mm: {}",
            staged.name,
            staged.surface,
            staged.tendon_line.from_insertion_mm,
            staged.tendon_line.source,
            area(&cap) * 1e6,
            cap.len(),
            body_volume * 1e6,
            atlas_mesh.signed_volume() * 1e6,
            volume * 1e6,
            staged.origin,
            area(&origin) * 1e4,
            origin.len(),
            origin_tendon.as_ref().map_or(
                format!("the surface within {} mm of the bone", reach * 1e3),
                |tendon| format!(
                    "the cap of a cut through its tendon of origin's place on the {}, square to \
                     the line muscle's first span; not bound: the tendon runs from ({:.1}, {:.1}, \
                     {:.1}) mm to the cap ({})",
                    staged.origin,
                    tendon.at[0] * 1e3,
                    tendon.at[1] * 1e3,
                    tendon.at[2] * 1e3,
                    tendon.source
                )
            ),
            staged.cube_edge_mm,
            staged.cube_edge_note
        );
        let indices = |vertices: &[usize]| vertices.iter().map(|&v| v as u32).collect();
        muscles.push(TissueMuscleDefinition {
            name: staged.name.clone(),
            atlas_file: staged.surface.clone(),
            volume,
            surface: surface_definition(&surface.mesh),
            origin: AttachmentDefinition {
                on: AttachedTo::Bone {
                    bone: bone.name.clone(),
                    body: bone.body.clone(),
                },
                vertices: indices(&origin),
                area: rounded(area(&origin)),
                rule: match &origin_tendon {
                    None => format!(
                        "the whole area within {} mm of the {}",
                        reach * 1e3,
                        bone.name
                    ),
                    Some(tendon) => format!(
                        "the cap of the cut through the place of its tendon of origin on the {} \
                         ({}), square to the line muscle's first span; not bound",
                        bone.name, tendon.source
                    ),
                },
                enthesis: false,
            },
            insertion: AttachmentDefinition {
                on: AttachedTo::TendonLine {
                    bone: staged.insertion.bone.clone(),
                    body: staged.insertion.body.clone(),
                },
                vertices: indices(&cap),
                area: rounded(area(&cap)),
                rule: format!(
                    "the cap of the cut {} mm along the line short of the insertion ({})",
                    staged.tendon_line.from_insertion_mm, staged.tendon_line.source
                ),
                enthesis: false,
            },
            held: Vec::new(),
            held_tendon_of_origin_only: false,
            internal_tendon: None,
            matrix_transverse_ratio: None,
            fascia: None,
            tendon_line: Some(TendonLineDefinition {
                first_point: first,
                from_insertion: rounded(from_insertion),
                source: staged.tendon_line.source.clone(),
                note: staged.tendon_line.note.clone(),
            }),
            cube_edge: Some(staged.cube_edge_mm * 1e-3),
            origin_tendon,
        });
        let _ = writeln!(report, "  {pushed_note}");
        let _ = writeln!(
            report,
            "  {}",
            if staged.on_by_default {
                "On by default: part of the default tissue arm (validated, tissue round 24)."
            } else {
                "Staged: built only when a run asks for it."
            }
        );
        if !staged.note.is_empty() {
            let _ = writeln!(report, "  {}", staged.note);
        }
    }
    // The interface table's pairs whose bodies are all committed or staged
    // and one of them staged.
    let muscle_of = |label: &str| {
        table
            .names
            .iter()
            .find(|n| n.label == label)
            .map(|n| n.muscle.clone())
    };
    let staged_names: Vec<&str> = muscles.iter().map(|m| m.name.as_str()).collect();
    let known = |name: &str| staged_names.contains(&name) || committed.muscle(name).is_some();
    let mut interfaces = Vec::new();
    let _ = writeln!(
        report,
        "\n## Interfaces\n\n{} pairs in `tissue-interfaces.toml`; those of a staged body with \
         another body:\n",
        table.pairs.len()
    );
    for pair in &table.pairs {
        let (Some(first), Some(second)) = (muscle_of(&pair.first), muscle_of(&pair.second)) else {
            continue;
        };
        if !(known(&first) && known(&second))
            || !(staged_names.contains(&first.as_str()) || staged_names.contains(&second.as_str()))
        {
            continue;
        }
        let _ = writeln!(
            report,
            "- {} / {} ({} cm²): {:?}{} ({})",
            pair.first,
            pair.second,
            pair.area_cm2,
            pair.law,
            pair.bonded_near_origin_mm
                .map_or(String::new(), |mm| format!(
                    ", bonded within {mm} mm of the origin"
                )),
            pair.source
        );
        interfaces.push(PairLawDefinition {
            first,
            second,
            law: pair.law,
            bonded_near_origin: pair.bonded_near_origin_mm.map(|mm| mm * 1e-3),
            source: pair.source.clone(),
            note: pair.note.clone(),
        });
    }
    let on_by_default = spec
        .muscles
        .iter()
        .filter(|m| m.on_by_default)
        .map(|m| m.name.clone())
        .collect();
    let staged = StagedBodies {
        schema: TISSUE_SCHEMA,
        arm: arm.name.clone(),
        muscles,
        interfaces,
        on_by_default,
    };
    // The staged file must pass the reader's checks with every body added.
    let names: Vec<&str> = staged.muscles.iter().map(|m| m.name.as_str()).collect();
    committed
        .with_staged(&staged, &names)
        .map_err(|error| BuildError::Spec(format!("the staged bodies: {error}")))?;
    let value = serde_json::to_value(&staged).map_err(BuildError::Serialize)?;
    let mut json = String::new();
    write_json(&value, 0, &mut json);
    json.push('\n');
    emit(&arm_directory.join("tissue-forearm.json"), &json, check)?;
    emit(
        &arm_directory.join("tissue-forearm-report.md"),
        &report,
        check,
    )
}

/// Soft-tissue round ST1: the interface table's laws of the pairs whose two
/// bodies are both among `bodies` (the committed definition's own), other
/// than contact, for [`TissueDefinition::filler`]. Rows against a bone or
/// with a staged body are left to their own builders.
pub fn filler_laws(
    arm_directory: &Path,
    bodies: &[&str],
) -> Result<Vec<PairLawDefinition>, BuildError> {
    let table: InterfaceTable =
        toml::from_str(&read(&arm_directory.join("tissue-interfaces.toml"))?)?;
    let muscle_of = |label: &str| {
        table
            .names
            .iter()
            .find(|n| n.label == label)
            .map(|n| n.muscle.clone())
    };
    let mut laws = Vec::new();
    for pair in table
        .pairs
        .iter()
        .filter(|pair| pair.law != PairLaw::Contact)
    {
        let (Some(first), Some(second)) = (muscle_of(&pair.first), muscle_of(&pair.second)) else {
            continue;
        };
        if !(bodies.contains(&first.as_str()) && bodies.contains(&second.as_str())) {
            continue;
        }
        laws.push(PairLawDefinition {
            first,
            second,
            law: pair.law,
            bonded_near_origin: pair.bonded_near_origin_mm.map(|mm| mm * 1e-3),
            source: pair.source.clone(),
            note: pair.note.clone(),
        });
    }
    Ok(laws)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_box_is_closed_by_its_cap_and_keeps_the_side_asked_for() -> Result<(), BuildError> {
        // A unit cube cut at x = 0.3, keeping x > 0.3: a box 0.7 long.
        let vertices: Vec<Vector3<f64>> = (0..8)
            .map(|k| Vector3::new((k & 1) as f64, ((k >> 1) & 1) as f64, ((k >> 2) & 1) as f64))
            .collect();
        let triangles = vec![
            [0, 2, 3],
            [0, 3, 1],
            [4, 5, 7],
            [4, 7, 6],
            [0, 1, 5],
            [0, 5, 4],
            [2, 6, 7],
            [2, 7, 3],
            [0, 4, 6],
            [0, 6, 2],
            [1, 3, 7],
            [1, 7, 5],
        ];
        let cube = TriangleMesh::new(vertices, triangles)
            .map_err(|error| BuildError::Atlas(error.to_string()))?;
        let (part, cap, loops) = cut(&cube, &Vector3::new(0.3, 0.0, 0.0), &Vector3::x(), 1e-6)?;
        assert_eq!(loops, 1);
        assert!(
            (part.signed_volume() - 0.7).abs() < 1e-12,
            "{}",
            part.signed_volume()
        );
        assert!(cap
            .iter()
            .all(|&v| (part.vertices()[v].x - 0.3).abs() < 1e-12));
        assert!(part.vertices().iter().all(|v| v.x >= 0.3 - 1e-12));
        Ok(())
    }

    /// Issue I51: the committed long head of biceps, its 63 mm of free
    /// tendon taken off as a line. What is left is closed, keeps its origin
    /// where it was, and its line runs straight to the insertion on the
    /// radius; the short head's tie to it lies beyond the cut at 63 mm, and
    /// would not at 80 mm.
    #[test]
    fn biceps_without_its_free_tendon_pulls_the_radius_by_a_line(
    ) -> Result<(), Box<dyn std::error::Error>> {
        use biomech_arm::tissue_arm::{BodySettings, MuscleBody};
        let definition: ArmDefinition = serde_json::from_str(biomech_arm::ATLAS_ARM_JSON)?;
        let arm = Arm::assemble_as_drawn(definition.clone(), Tendon::Rigid)?;
        let tissue = TissueDefinition::atlas()?;
        let whole = tissue.muscle("biceps_long").ok_or("no long head")?;
        let short = tissue.muscle("biceps_short").ok_or("no short head")?;
        let mut free = TendonLineSpec {
            from_insertion_mm: 63.0,
            source: "walton2015".into(),
            note: String::new(),
        };
        check_tied_end(&arm, &definition, whole, short, &short.insertion, &free)?;
        let (body, _) = without_free_tendon(&arm, &definition, whole, &free)?;
        free.from_insertion_mm = 80.0;
        assert!(check_tied_end(&arm, &definition, whole, short, &short.insertion, &free).is_err());

        let mesh = body.surface.mesh()?;
        assert!(mesh.topology().is_closed_and_oriented());
        assert_eq!(body.volume, whole.volume);
        assert!(mesh.signed_volume() < whole.volume && mesh.signed_volume() > 0.95 * whole.volume);
        let place = |of: &TissueMuscleDefinition, v: u32| of.surface.vertices[v as usize];
        assert_eq!(body.origin.vertices.len(), whole.origin.vertices.len());
        for (&now, &before) in body.origin.vertices.iter().zip(&whole.origin.vertices) {
            assert_eq!(place(&body, now), place(whole, before));
        }
        let reach = |of: &TissueMuscleDefinition| {
            of.internal_tendon
                .as_ref()
                .map(|tendon| tendon.from_insertion)
        };
        let (now, before) = (reach(&body).ok_or("none")?, reach(whole).ok_or("none")?);
        assert!((before - now - 0.063).abs() < 1e-9);

        let built = MuscleBody::build(&arm, &tissue, &body, &BodySettings::with_spacing(8e-3))?;
        let line = built.tendon_line.ok_or("no tendon line")?;
        let kinematics = arm.model.skeleton().kinematics(&arm.reference_pose())?;
        let (anchor, beyond) = line.anchor(&kinematics)?;
        let muscle = &arm.model.muscles()[arm.muscle("biceps_long").ok_or("no line")?];
        let last = muscle.path.points().last().ok_or("no points")?;
        let insertion = kinematics.point(last.link, &last.location)?;
        assert!((anchor - insertion).norm() < 1e-12);
        assert!((beyond - biomech_arm::tissue_arm::ORIGIN_TENDON_STUB).abs() < 1e-12);
        let end = body
            .insertion
            .vertices
            .iter()
            .map(|&v| Vector3::from(place(&body, v)))
            .sum::<Vector3<f64>>()
            / body.insertion.vertices.len() as f64;
        assert!(((end - anchor).norm() - 0.063).abs() < 2e-3);
        Ok(())
    }
}
