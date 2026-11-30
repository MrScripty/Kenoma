//! Own-mesh stage 3: the mean humerus, ulna and radius with the sexes
//! weighted equally, placed where the atlas arm has its bones, and the
//! atlas bones mapped onto them.
//!
//! ```text
//! cargo run --profile measure -p bone_shape --bin atlas_map -- <repository root> [--check]
//! ```
//!
//! Reads stage 2's correspondence (`models/imaging/multis-invitro/shape/<bone>_donors.ply`),
//! stage 1's frames and landmarks (`tools/research/ownmesh1/out/d<donor>_measure.json`),
//! the atlas bones (`models/atlas/bodyparts3d/original/release4.0_isa_obj99/`), their
//! landmarks (`landmarks.json`) and their ISB frames as drawn
//! (`tools/research/ownmesh3/out/atlas_frames.json`), and writes into
//! `models/imaging/multis-invitro/shape/stage3/`:
//!
//! - `<bone>_mean.ply`: the mean form with the sexes weighted equally (the
//!   owner's rule of 2026-11-29), at the donors' own mean size, in the mean
//!   ISB frame (mm);
//! - `<bone>_atlas_map.ply`: the atlas bone remeshed to even triangles, in
//!   the builder's world frame as drawn (mm, `x y z`), and where each vertex
//!   goes on the placed mean bone (`mx my mz`): the map the builder carries
//!   every attachment through;
//! - `atlas_map.json`: the placements of the three mean bones in the world
//!   frame, the hand's rigid motion, the weights, the fits' residuals and the
//!   checks.
//!
//! `--check` builds everything again in memory and compares it byte for
//! byte with the files present, writing nothing.
//!
//! The steps (`docs/plans/accurate-arm-baseline/reports/ownmesh-stage3.md`):
//! 1. the mean form of each bone by size-kept generalised Procrustes with
//!    each donor weighted `1 / (2 n_sex)`, put back in the weighted mean of
//!    the donors' ISB frames;
//! 2. each atlas bone, in its own ISB frame, remeshed and fitted to the mean
//!    (stage 2's fit and settings, held to stage 1's landmarks);
//! 3. the humerus placed by the atlas humerus's ISB frame (its origin is the
//!    head's centre, so the shoulder does not move);
//! 4. the ulna and radius placed by the donors' own placements relative to
//!    their humerus, each first turned to the atlas's elbow flexion (about
//!    the donor's own axis through the trochlea's and capitellum's centres)
//!    and the radius to the atlas's forearm rotation (about the donor's own
//!    axis through the radial head and the ulnar head), then averaged with
//!    the same weights (chordal mean of rotations, mean of translations);
//! 5. the hand moved rigidly with the radius's distal end.

// Indices come from the meshes and tables themselves (see the library).
#![allow(clippy::indexing_slicing)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use nalgebra::{Matrix3, Matrix4, Rotation3, Unit, Vector3};
use serde_json::{json, Value};

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::obj::parse_obj;
use biomech::geometry::remesh::{remesh, Options as RemeshOptions};
use biomech::geometry::winding::WindingTree;
use bone_shape::fit::{self, distances, LandmarkPair, Spread, SurfaceLandmark};
use bone_shape::pca;
use bone_shape::ply;
use bone_shape::procrustes::{
    self, align, local_similarity, sex_balanced_weights, Shape, Similarity,
};

const DONORS: [&str; 9] = [
    "004", "005", "006", "007", "008", "009", "010", "011", "012",
];
const BONES: [&str; 3] = ["humerus", "ulna", "radius"];
const MEASURES: &str = "tools/research/ownmesh1/out";
const SHAPE: &str = "models/imaging/multis-invitro/shape";
const OUT: &str = "models/imaging/multis-invitro/shape/stage3";
const ATLAS: &str = "models/atlas/bodyparts3d/original/release4.0_isa_obj99";
const ATLAS_LANDMARKS: &str = "models/atlas/bodyparts3d/landmarks.json";
const ATLAS_FRAMES: &str = "tools/research/ownmesh3/out/atlas_frames.json";

/// The atlas surfaces of the three bones (`spec.toml`, `[meshes]`).
fn atlas_file(bone: &str) -> &'static str {
    match bone {
        "humerus" => "FJ3368",
        "ulna" => "FJ3391",
        _ => "FJ3349",
    }
}

/// Placing and held landmarks, as stage 2 (`bone_shape`'s `landmarks`).
fn landmarks(bone: &str) -> (&'static [&'static str], &'static [&'static str]) {
    match bone {
        "humerus" => (&["GH", "EL", "EM"], &["EL", "EM"]),
        "ulna" => (
            &["coronoid_tip", "olecranon_tip", "ulnar_dome_centre", "US"],
            &["coronoid_tip", "olecranon_tip", "ulnar_dome_centre", "US"],
        ),
        _ => (
            &[
                "RS",
                "radius_distal_centre",
                "radius_head_top_centre",
                "sigmoid_notch_base",
            ],
            &[
                "RS",
                "radius_distal_centre",
                "radius_head_top_centre",
                "sigmoid_notch_base",
            ],
        ),
    }
}

/// Stage 2's fit settings (`bone_shape`'s `fit_options`).
fn fit_options() -> fit::Options {
    fit::Options {
        stiffness: vec![1000.0, 300.0, 100.0, 30.0, 10.0, 3.0, 1.0],
        iterations: 15,
        tolerance: 0.01,
        landmark_weight: 10.0,
        reject_distance: 8.0,
        largest_normal_angle: 60.0,
    }
}

/// The atlas template's edge length and remeshing iterations: stage 2's.
const TEMPLATE_EDGE: f64 = 1.5;
const REMESH_ITERATIONS: usize = 6;
/// A fitted sphere's centre is carried by the local similarity of the
/// correspondence within its radius and this margin, mm (constructed).
const CENTRE_MARGIN: f64 = 3.0;
/// The radius's distal end that carries the hand: template vertices within
/// this distance of the most distal one along the radius's long axis, mm
/// (constructed: the articular surface and the styloid; the carpus sits on
/// them).
const HAND_REGION: f64 = 20.0;
/// The glenoid patch, by R18c's rule (`tools/research/r18c/r18c_atlas_shoulder.py`,
/// reports/r18c-shoulder-joints.md section 1.1): scapula vertices less than
/// this far outside the atlas head's sphere, mm ...
const GLENOID_GAP_MAX: f64 = 5.0;
/// ... whose outward normal lies within this angle of the direction to the
/// head's centre, degrees, connected on the mesh to the vertex nearest it.
const GLENOID_CONE_DEG: f64 = 40.0;
/// Own-mesh stage 4a: the glenohumeral joint space the mean head is seated
/// at, mm: the median bone gap from the glenoid patch to the head's sphere
/// equal to the measured combined cartilage of the head and the glenoid
/// (derived). `carlson2023` (Tables 1 and 3; 16 fresh cadavers, 7 M 73.6 y,
/// 9 F 81.6 y, sections): head 1.74 (M) and 1.48 (F), glenoid 2.31 and
/// 2.00 mm, so 4.05 (M) and 3.48 (F); `schleich2017` (Table 2; 38 living
/// adults, 19 F 19 M, 24.3 y, 3 T MRI; no sex split): head 1.39, glenoid
/// 1.44 mm over its nine zones each, 2.83 mm. Pooled by subject within each
/// sex, men (7 x 4.05 + 19 x 2.83) / 26 = 3.16 and women (9 x 3.48 + 19 x
/// 2.83) / 28 = 3.04 mm; the sexes weighted equally, 3.10 mm. The atlas's
/// own median gap is 3.4 mm (R18c), inside the two studies' 2.83-3.77 mm.
const GLENOHUMERAL_SPACE: f64 = 3.10;

type Error = Box<dyn std::error::Error>;

/// R18c's glenoid patch: the scapula's vertices less than `GLENOID_GAP_MAX`
/// outside the head's sphere whose outward normal lies within
/// `GLENOID_CONE_DEG` of the direction to its centre, connected on the mesh
/// to the one nearest the centre.
fn glenoid_patch(
    scapula: &TriangleMesh,
    centre: &Vector3<f64>,
    radius: f64,
) -> Result<Vec<Vector3<f64>>, Error> {
    let vertices = scapula.vertices();
    let normals = scapula.vertex_normals();
    let cone = GLENOID_CONE_DEG.to_radians().cos();
    let candidate: Vec<bool> = vertices
        .iter()
        .zip(&normals)
        .map(|(p, n)| {
            let to_centre = centre - p;
            to_centre.norm() - radius < GLENOID_GAP_MAX && n.dot(&to_centre.normalize()) > cone
        })
        .collect();
    let mut neighbours: Vec<Vec<usize>> = vec![Vec::new(); vertices.len()];
    for t in scapula.triangles() {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            if candidate[a] && candidate[b] {
                neighbours[a].push(b);
                neighbours[b].push(a);
            }
        }
    }
    let seed = (0..vertices.len())
        .filter(|&i| candidate[i])
        .min_by(|&a, &b| {
            (vertices[a] - centre)
                .norm()
                .total_cmp(&(vertices[b] - centre).norm())
        })
        .ok_or("no glenoid: no scapula vertex faces the humeral head")?;
    let mut inside = vec![false; vertices.len()];
    inside[seed] = true;
    let mut stack = vec![seed];
    while let Some(i) = stack.pop() {
        for &j in &neighbours[i] {
            if !inside[j] {
                inside[j] = true;
                stack.push(j);
            }
        }
    }
    Ok((0..vertices.len())
        .filter(|&i| inside[i])
        .map(|i| vertices[i])
        .collect())
}

/// The median bone gap from the glenoid patch to a head's sphere, mm
/// (R18c's reading: the upper median of the sorted gaps).
fn median_gap(patch: &[Vector3<f64>], centre: &Vector3<f64>, radius: f64) -> f64 {
    let mut gaps: Vec<f64> = patch.iter().map(|p| (p - centre).norm() - radius).collect();
    gaps.sort_by(f64::total_cmp);
    gaps[gaps.len() / 2]
}

/// How far along `direction` from `centre` a head of `radius` stands at the
/// median gap `space` from the patch (bisection; the gap grows along it).
fn seat_along(
    patch: &[Vector3<f64>],
    centre: &Vector3<f64>,
    direction: &Vector3<f64>,
    radius: f64,
    space: f64,
) -> Result<f64, Error> {
    let gap = |d: f64| median_gap(patch, &(centre + d * direction), radius) - space;
    let (mut lo, mut hi) = (-10.0, 10.0);
    if gap(lo) > 0.0 || gap(hi) < 0.0 {
        return Err("the glenohumeral joint space is not reached within 10 mm".into());
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if gap(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(0.5 * (lo + hi))
}

fn matrix4(v: &Value) -> Result<Matrix4<f64>, Error> {
    let rows = v.as_array().ok_or("frame is not a list")?;
    let mut m = Matrix4::zeros();
    for (r, row) in rows.iter().enumerate().take(4) {
        for (c, x) in row
            .as_array()
            .ok_or("frame row")?
            .iter()
            .enumerate()
            .take(4)
        {
            m[(r, c)] = x.as_f64().ok_or("frame entry")?;
        }
    }
    Ok(m)
}

fn vector(v: &Value) -> Result<Vector3<f64>, Error> {
    let a = v.as_array().ok_or("point is not a list")?;
    let get = |i: usize| -> Result<f64, Error> {
        Ok(a.get(i).and_then(Value::as_f64).ok_or("point entry")?)
    };
    Ok(Vector3::new(get(0)?, get(1)?, get(2)?))
}

fn rotation(m: &Matrix4<f64>) -> Matrix3<f64> {
    m.fixed_view::<3, 3>(0, 0).into()
}

fn origin(m: &Matrix4<f64>) -> Vector3<f64> {
    m.fixed_view::<3, 1>(0, 3).into()
}

fn frame(r: &Matrix3<f64>, o: &Vector3<f64>) -> Matrix4<f64> {
    let mut m = Matrix4::identity();
    m.fixed_view_mut::<3, 3>(0, 0).copy_from(r);
    m.fixed_view_mut::<3, 1>(0, 3).copy_from(o);
    m
}

fn apply(m: &Matrix4<f64>, p: &Vector3<f64>) -> Vector3<f64> {
    rotation(m) * p + origin(m)
}

fn inverse(m: &Matrix4<f64>) -> Matrix4<f64> {
    let r = rotation(m).transpose();
    frame(&r, &(-(r * origin(m))))
}

/// The rigid motion turning by `angle` about the line through `point` along
/// `axis`.
fn turn_about(point: &Vector3<f64>, axis: &Vector3<f64>, angle: f64) -> Matrix4<f64> {
    let r = *Rotation3::from_axis_angle(&Unit::new_normalize(*axis), angle).matrix();
    frame(&r, &(point - r * point))
}

/// The signed angle of `b` from `a` about `axis`, both seen square to it.
fn angle_about(a: &Vector3<f64>, b: &Vector3<f64>, axis: &Vector3<f64>) -> f64 {
    let k = axis.normalize();
    let pa = a - k * k.dot(a);
    let pb = b - k * k.dot(b);
    k.dot(&pa.cross(&pb)).atan2(pa.dot(&pb))
}

fn round(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}

fn json_frame(m: &Matrix4<f64>) -> Value {
    json!((0..4)
        .map(|i| (0..4).map(|j| round(m[(i, j)])).collect::<Vec<_>>())
        .collect::<Vec<_>>())
}

fn json_point(p: &Vector3<f64>) -> Value {
    json!([round(p.x), round(p.y), round(p.z)])
}

fn spread_json(s: &Spread) -> Value {
    json!({"mean": round(s.mean), "p95": round(s.p95), "max": round(s.max), "rms": round(s.rms)})
}

fn credit() -> Vec<String> {
    vec![
        "Derived from MULTIS (Cleveland Clinic Foundation, simtk.org/projects/multis), CC BY 4.0".into(),
        "changes: segmented, meshed (Kenoma own-mesh stage 1), template-fitted (stage 2), averaged with the sexes weighted equally and placed in the atlas arm (stage 3)".into(),
    ]
}

fn atlas_credit() -> String {
    "atlas surfaces: BodyParts3D release 4.0 (Database Center for Life Science), CC BY 4.0; changed: remeshed and fitted to the MULTIS mean (Kenoma own-mesh stage 3)".into()
}

struct Donor {
    id: &'static str,
    sex: String,
    /// World-from-bone frames of the three bones (stage 1).
    frames: BTreeMap<String, Matrix4<f64>>,
    landmarks: BTreeMap<String, Vector3<f64>>,
}

fn load_donors(root: &Path) -> Result<Vec<Donor>, Error> {
    let mut out = Vec::new();
    for id in DONORS {
        let m: Value = serde_json::from_slice(&fs::read(
            root.join(MEASURES).join(format!("d{id}_measure.json")),
        )?)?;
        let mut frames = BTreeMap::new();
        for b in BONES {
            frames.insert(b.to_string(), matrix4(&m["isb_frames"][b])?);
        }
        let mut lms = BTreeMap::new();
        for (name, p) in m["landmarks_world"].as_object().ok_or("no landmarks")? {
            lms.insert(name.clone(), vector(p)?);
        }
        out.push(Donor {
            id,
            sex: m["sex"].as_str().unwrap_or("not reported").to_string(),
            frames,
            landmarks: lms,
        });
    }
    Ok(out)
}

/// The vertices of column triple `<prefix>x <prefix>y <prefix>z`.
fn columns(p: &ply::Ply, prefix: &str) -> Result<Shape, Error> {
    let get = |c: &str| -> Result<Vec<f32>, Error> {
        p.column(&format!("{prefix}{c}"))
            .ok_or_else(|| format!("no column {prefix}{c}").into())
    };
    let (x, y, z) = (get("x")?, get("y")?, get("z")?);
    Ok(x.iter()
        .zip(&y)
        .zip(&z)
        .map(|((a, b), c)| Vector3::new(f64::from(*a), f64::from(*b), f64::from(*c)))
        .collect())
}

/// One bone's balanced mean and its landmarks.
struct Mean {
    mesh: TriangleMesh,
    landmarks: BTreeMap<String, Vector3<f64>>,
    summary: Value,
}

fn balanced_mean(
    root: &Path,
    bone: &str,
    donors: &[Donor],
    weights: &[f64],
) -> Result<Mean, Error> {
    let file = ply::read(&fs::read(
        root.join(SHAPE).join(format!("{bone}_donors.ply")),
    )?)?;
    let triangles = file.mesh.triangles().to_vec();
    let fitted: Vec<Shape> = donors
        .iter()
        .map(|d| columns(&file, &format!("d{}", d.id)))
        .collect::<Result<_, _>>()?;
    let gpa = procrustes::generalized_weighted(
        &fitted,
        weights,
        pca::GPA_TOLERANCE,
        pca::GPA_ITERATIONS,
    )?;
    let isb_average = procrustes::weighted_average(&fitted, weights)?;
    let back = align(&gpa.mean, &isb_average, false)?;
    let mean = back.apply_all(&gpa.mean);
    // Stage 2's mean (donors weighted by number) for comparison, and its
    // landmarks carried to the balanced mean by their triangles.
    let by_number = ply::read(&fs::read(
        root.join(SHAPE).join(format!("{bone}_mean.ply")),
    )?)?;
    let by_number_mesh = by_number.mesh.clone();
    let by_number_tree = Bvh::build(&by_number_mesh)?;
    let model: Value =
        serde_json::from_slice(&fs::read(root.join(SHAPE).join("shape_model.json"))?)?;
    let mut lms = BTreeMap::new();
    for (name, p) in model["bones"][bone]["mean_landmarks_mean_isb_frame"]
        .as_object()
        .ok_or("no mean landmarks")?
    {
        let on = SurfaceLandmark::closest(&by_number_tree, &vector(p)?);
        lms.insert(name.clone(), on.position(&triangles, &mean));
    }
    if bone == "humerus" {
        // The head's centre is the humerus frame's origin in every donor's
        // own frame, so in their weighted mean.
        let mut gh = Vector3::zeros();
        for (d, w) in donors.iter().zip(weights) {
            gh += *w
                * (rotation(&d.frames["humerus"]).transpose()
                    * (d.landmarks["GH"] - origin(&d.frames["humerus"])));
        }
        lms.insert("GH".into(), gh);
    }
    let differences: Vec<f64> = mean
        .iter()
        .zip(by_number_mesh.vertices())
        .map(|(a, b)| (a - b).norm())
        .collect();
    let extent = |s: &[Vector3<f64>]| {
        let ys = s.iter().map(|p| p.y);
        ys.clone().fold(f64::NEG_INFINITY, f64::max) - ys.fold(f64::INFINITY, f64::min)
    };
    let mesh = TriangleMesh::new(mean, triangles)?;
    let summary = json!({
        "procrustes_iterations": gpa.iterations,
        "procrustes_last_change": gpa.last_change,
        "against_stage2_mean_by_number_mm": spread_json(&Spread::of(&differences)),
        "extent_along_y_mm": {"balanced": round(extent(mesh.vertices())), "by_number": round(extent(by_number_mesh.vertices()))},
        "centroid_size": {"balanced": round(procrustes::centroid_size(mesh.vertices())), "by_number": round(procrustes::centroid_size(by_number_mesh.vertices()))},
        "volume_mm3": {"balanced": round(mesh.signed_volume()), "by_number": round(by_number_mesh.signed_volume())},
        "surface_area_mm2": {"balanced": round(mesh.surface_area()), "by_number": round(by_number_mesh.surface_area())},
        "landmarks_mean_isb_frame": lms.iter().map(|(k, v)| (k.clone(), json_point(v))).collect::<BTreeMap<_, _>>(),
    });
    Ok(Mean {
        mesh,
        landmarks: lms,
        summary,
    })
}

/// The atlas as drawn: each bone's surface, ISB frame and landmarks, world
/// frame, mm.
struct AtlasBone {
    /// The surface in the bone's own ISB frame.
    local: TriangleMesh,
    frame: Matrix4<f64>,
    landmarks: BTreeMap<String, Vector3<f64>>,
}

fn atlas_bone(root: &Path, bone: &str, frames: &Value) -> Result<AtlasBone, Error> {
    let text = fs::read_to_string(root.join(ATLAS).join(format!("{}.obj", atlas_file(bone))))?;
    // Atlas axes (mm) to world axes (mm): (x, y, z) -> (-y, z, -x), as the
    // builder (`arm_builder::atlas::to_world_axes`).
    let axes = Matrix3::new(0.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0);
    let world = parse_obj(&text)?
        .transformed(&axes, &Vector3::zeros())?
        .welded();
    let f = matrix4(&frames["isb_frames"][bone])?;
    let inv = inverse(&f);
    let local = world.transformed(&rotation(&inv), &origin(&inv))?;
    let mut lms = BTreeMap::new();
    let (place, _) = landmarks(bone);
    for name in place {
        let p = vector(&frames["landmarks"][*name])?;
        lms.insert((*name).to_string(), apply(&inv, &p));
    }
    Ok(AtlasBone {
        local,
        frame: f,
        landmarks: lms,
    })
}

/// The atlas bone remeshed and fitted to the mean, both in their own ISB
/// frames: the template (atlas) and where its vertices go (mean).
struct AtlasFit {
    template: TriangleMesh,
    fitted: Shape,
    summary: Value,
}

fn fit_atlas(bone: &str, atlas: &AtlasBone, mean: &Mean) -> Result<AtlasFit, Error> {
    let steps = remesh(
        &atlas.local,
        &[],
        RemeshOptions {
            target_edge: TEMPLATE_EDGE,
            keep_regions: false,
        },
        REMESH_ITERATIONS,
    )?;
    let template = steps
        .last()
        .map(|(m, _)| m.clone())
        .ok_or("remesh gave nothing")?;
    let topology = template.topology();
    let euler = template.vertices().len() as i64 - topology.edges as i64
        + template.triangles().len() as i64;
    let template_tree = Bvh::build(&template)?;
    let (place, held) = landmarks(bone);
    let from: Vec<Vector3<f64>> = place.iter().map(|n| atlas.landmarks[*n]).collect();
    let to: Vec<Vector3<f64>> = place
        .iter()
        .map(|n| {
            mean.landmarks
                .get(*n)
                .copied()
                .ok_or_else(|| format!("the mean {bone} lacks landmark {n}"))
        })
        .collect::<Result<_, _>>()?;
    let s = align(&from, &to, true)?;
    let start = template.transformed(&(s.rotation * s.scale), &s.translation)?;
    let mean_tree = Bvh::build(&mean.mesh)?;
    let pairs: Vec<LandmarkPair> = held
        .iter()
        .map(|n| LandmarkPair {
            on_template: SurfaceLandmark::closest(&template_tree, &atlas.landmarks[*n]),
            target: mean_tree.closest_point(&mean.landmarks[*n]).point,
        })
        .collect();
    let f = fit::fit(&start, &pairs, &mean.mesh, &fit_options())?;
    let surface = TriangleMesh::new(f.vertices.clone(), template.triangles().to_vec())?;
    let forward = distances(&f.vertices, &mean_tree);
    let backward = distances(mean.mesh.vertices(), &Bvh::build(&surface)?);
    let both: Vec<f64> = forward.iter().chain(&backward).copied().collect();
    let landmark_errors: BTreeMap<String, f64> = held
        .iter()
        .zip(&pairs)
        .map(|(n, p)| {
            let at = p.on_template.position(template.triangles(), &f.vertices);
            ((*n).to_string(), round((at - p.target).norm()))
        })
        .collect();
    let moved: Vec<f64> = template
        .vertices()
        .iter()
        .zip(&f.vertices)
        .map(|(a, b)| (a - b).norm())
        .collect();
    let summary = json!({
        "atlas_file": atlas_file(bone),
        "template": {"vertices": template.vertices().len(), "triangles": template.triangles().len(),
                     "euler": euler, "closed_and_oriented": topology.is_closed_and_oriented(),
                     "target_edge_mm": TEMPLATE_EDGE, "remesh_iterations": REMESH_ITERATIONS},
        "start_scale": round(s.scale),
        "fitted_to_mean": spread_json(&Spread::of(&forward)),
        "mean_to_fitted": spread_json(&Spread::of(&backward)),
        "both_ways": spread_json(&Spread::of(&both)),
        "landmark_error_mm": landmark_errors,
        "folded_triangles": f.folded_triangles,
        "factorisations": f.factorisations,
        "volume_ratio_fitted_over_mean": round(surface.signed_volume() / mean.mesh.signed_volume()),
        "atlas_volume_over_mean": round(template.signed_volume() / mean.mesh.signed_volume()),
        "displacement_in_isb_frames_mm": spread_json(&Spread::of(&moved)),
    });
    eprintln!(
        "{bone}: atlas fitted to the mean, both ways mean {:.3} p95 {:.3} max {:.2} mm, folds {}, {} factorisations",
        Spread::of(&both).mean,
        Spread::of(&both).p95,
        Spread::of(&both).max,
        f.folded_triangles,
        f.factorisations
    );
    Ok(AtlasFit {
        template,
        fitted: f.vertices,
        summary,
    })
}

/// A point inside a bone carried by the correspondence `from -> to`: by the
/// local similarity within `radius`; also the local scale.
fn carry(
    from: &[Vector3<f64>],
    to: &[Vector3<f64>],
    point: &Vector3<f64>,
    radius: f64,
) -> Result<(Vector3<f64>, f64), Error> {
    let s: Similarity = local_similarity(from, to, point, radius)?
        .ok_or("too few correspondence points round a centre")?;
    Ok((s.apply(point), s.scale))
}

/// The weighted chordal mean of rigid motions (rotations projected back
/// onto the rotations, translations averaged).
fn mean_motion(motions: &[Matrix4<f64>], weights: &[f64]) -> Result<Matrix4<f64>, Error> {
    let total: f64 = weights.iter().sum();
    let mut rot = Matrix3::zeros();
    let mut tr = Vector3::zeros();
    for (m, w) in motions.iter().zip(weights) {
        rot += rotation(m) * (w / total);
        tr += origin(m) * (w / total);
    }
    let svd = rot.svd(true, true);
    let (u, vt) = (svd.u.ok_or("svd")?, svd.v_t.ok_or("svd")?);
    let mut d = Matrix3::identity();
    if (u * vt).determinant() < 0.0 {
        d[(2, 2)] = -1.0;
    }
    Ok(frame(&(u * d * vt), &tr))
}

/// How bones sit against each other: the share of `a`'s vertices inside
/// `b`, the deepest of them, and the least distance of the others.
fn contact(a: &TriangleMesh, b: &TriangleMesh) -> Result<Value, Error> {
    let winding = WindingTree::new(b)?;
    let tree = Bvh::build(b)?;
    let (mut inside, mut deepest, mut nearest) = (0usize, 0.0f64, f64::INFINITY);
    for p in a.vertices() {
        let d = tree.closest_point(p).distance;
        if winding.inside(p) {
            inside += 1;
            deepest = deepest.max(d);
        } else {
            nearest = nearest.min(d);
        }
    }
    Ok(
        json!({"vertices_inside": inside, "deepest_mm": round(deepest), "least_gap_mm": round(nearest)}),
    )
}

fn world_mesh(local: &TriangleMesh, place: &Matrix4<f64>) -> Result<TriangleMesh, Error> {
    Ok(local.transformed(&rotation(place), &origin(place))?)
}

#[allow(clippy::too_many_lines)]
fn run() -> Result<bool, Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = PathBuf::from(
        args.first()
            .ok_or("usage: atlas_map <repository root> [--check]")?,
    );
    let check = args.iter().any(|a| a == "--check");
    let donors = load_donors(&root)?;
    let sexes: Vec<&str> = donors.iter().map(|d| d.sex.as_str()).collect();
    let weights = sex_balanced_weights(&sexes);
    let frames: Value = serde_json::from_slice(&fs::read(root.join(ATLAS_FRAMES))?)?;
    let atlas_landmarks: Value = serde_json::from_slice(&fs::read(root.join(ATLAS_LANDMARKS))?)?;
    // The atlas's own landmarks (`landmarks.json`, atlas axes, m) in the
    // world frame, mm, and the radii of its fitted spheres.
    let mut atlas_points: BTreeMap<String, Vector3<f64>> = BTreeMap::new();
    for entry in atlas_landmarks["landmarks"]
        .as_array()
        .ok_or("no landmark list")?
    {
        let (Some(name), Some(bone)) = (entry["landmark"].as_str(), entry["bone"].as_str()) else {
            continue;
        };
        let p = vector(&entry["release4_mesh_m"])?;
        atlas_points.insert(
            format!("{bone}/{name}"),
            Vector3::new(-p.y, p.z, -p.x) * 1e3,
        );
    }
    let fitted_radius = |name: &str| -> Result<f64, Error> {
        atlas_landmarks["fit_details"]["humerus"]["release4"][format!("{name}_radius")]
            .as_f64()
            .ok_or_else(|| format!("no fitted radius {name}").into())
    };

    let mut means = BTreeMap::new();
    let mut atlas = BTreeMap::new();
    let mut fits = BTreeMap::new();
    for bone in BONES {
        let mean = balanced_mean(&root, bone, &donors, &weights)?;
        let a = atlas_bone(&root, bone, &frames)?;
        let f = fit_atlas(bone, &a, &mean)?;
        means.insert(bone, mean);
        atlas.insert(bone, a);
        fits.insert(bone, f);
    }

    // The elbow's flexion axis on the mean humerus: the atlas's trochlea and
    // capitellum centres carried onto it (mean ISB frame).
    let h_atlas = &atlas["humerus"];
    let h_fit = &fits["humerus"];
    let to_h_local = inverse(&h_atlas.frame);
    let mut axis_points = BTreeMap::new();
    for (name, radius) in [
        ("trochlea_centre", "trochlea"),
        ("capitellum_centre", "capitellum"),
    ] {
        let p = apply(&to_h_local, &atlas_points[&format!("humerus/{name}")]);
        let (q, _) = carry(
            h_fit.template.vertices(),
            &h_fit.fitted,
            &p,
            fitted_radius(radius)? + CENTRE_MARGIN,
        )?;
        axis_points.insert(name, (p, q));
    }
    let atlas_axis = (
        axis_points["trochlea_centre"].0,
        axis_points["capitellum_centre"].0 - axis_points["trochlea_centre"].0,
    );
    // The atlas's elbow flexion and forearm rotation, in its humerus frame.
    let a_u = to_h_local * atlas["ulna"].frame;
    let a_r = to_h_local * atlas["radius"].frame;
    let y = Vector3::y();
    let atlas_flexion = angle_about(&y, &rotation(&a_u).column(1).into(), &atlas_axis.1);
    let pronation_axis = |head: &Vector3<f64>, dome: &Vector3<f64>| dome - head;
    let atlas_head = apply(
        &to_h_local,
        &vector(&frames["landmarks"]["radius_head_top_centre"])?,
    );
    let atlas_dome = apply(
        &to_h_local,
        &vector(&frames["landmarks"]["ulnar_dome_centre"])?,
    );
    let atlas_rotation = angle_about(
        &rotation(&a_u).column(0).into(),
        &rotation(&a_r).column(0).into(),
        &pronation_axis(&atlas_head, &atlas_dome),
    );

    // Each donor's forearm in its humerus frame, turned to the atlas's
    // flexion about its own elbow axis and the radius to the atlas's
    // rotation about its own forearm axis.
    let file = ply::read(&fs::read(root.join(SHAPE).join("humerus_donors.ply"))?)?;
    let mean_h = means["humerus"].mesh.vertices();
    let mut ulnae = Vec::new();
    let mut radii = Vec::new();
    let mut per_donor = Vec::new();
    for d in &donors {
        let donor_h = columns(&file, &format!("d{}", d.id))?;
        let mut ends = Vec::new();
        for name in ["trochlea_centre", "capitellum_centre"] {
            let radius = if name == "trochlea_centre" {
                fitted_radius("trochlea")?
            } else {
                fitted_radius("capitellum")?
            };
            let (q, _) = carry(
                mean_h,
                &donor_h,
                &axis_points[name].1,
                radius + CENTRE_MARGIN,
            )?;
            ends.push(q);
        }
        let to_h = inverse(&d.frames["humerus"]);
        let u = to_h * d.frames["ulna"];
        let r = to_h * d.frames["radius"];
        let axis = ends[1] - ends[0];
        let flexion = angle_about(&y, &rotation(&u).column(1).into(), &axis);
        let turn = turn_about(&ends[0], &axis, atlas_flexion - flexion);
        let (u, r) = (turn * u, turn * r);
        let head = apply(&(turn * to_h), &d.landmarks["radius_head_top_centre"]);
        let dome = apply(&(turn * to_h), &d.landmarks["ulnar_dome_centre"]);
        let forearm = pronation_axis(&head, &dome);
        let rot = angle_about(
            &rotation(&u).column(0).into(),
            &rotation(&r).column(0).into(),
            &forearm,
        );
        let r = turn_about(&head, &forearm, atlas_rotation - rot) * r;
        per_donor.push(
            json!({"donor": d.id, "sex": d.sex, "flexion_deg": round(flexion.to_degrees()),
                              "forearm_rotation_deg": round(rot.to_degrees())}),
        );
        ulnae.push(u);
        radii.push(r);
    }
    let q_u = mean_motion(&ulnae, &weights)?;
    let q_r0 = mean_motion(&radii, &weights)?;
    // The averaged radius keeps a small rotation from the averaging: turned
    // once more about the mean forearm axis to the atlas's.
    let head = apply(&q_r0, &means["radius"].landmarks["radius_head_top_centre"]);
    let dome = apply(&q_u, &means["ulna"].landmarks["ulnar_dome_centre"]);
    let forearm = pronation_axis(&head, &dome);
    let left = atlas_rotation
        - angle_about(
            &rotation(&q_u).column(0).into(),
            &rotation(&q_r0).column(0).into(),
            &forearm,
        );
    let q_r = turn_about(&head, &forearm, left) * q_r0;
    let mean_axis = (
        axis_points["trochlea_centre"].1,
        axis_points["capitellum_centre"].1 - axis_points["trochlea_centre"].1,
    );
    let mean_flexion = angle_about(&y, &rotation(&q_u).column(1).into(), &mean_axis.1);

    // The shoulder: the scapula stays, and the mean head (larger than the
    // atlas's) is seated against the atlas glenoid by a measured rule: along
    // the line from the glenoid patch's centroid to the atlas head's centre,
    // where the median bone gap from the patch to the mean head's sphere is
    // the measured joint space (own-mesh stage 4a; stage 3 had moved it out
    // by the difference of the two radii, constructed).
    let head_atlas = atlas_points["humerus/humeral_head_centre"];
    let head_r_atlas = fitted_radius("humeral_head")?;
    let (head_mean_local, head_scale) = carry(
        h_fit.template.vertices(),
        &h_fit.fitted,
        &apply(&to_h_local, &head_atlas),
        head_r_atlas + CENTRE_MARGIN,
    )?;
    let r_mean = head_r_atlas * head_scale;
    let scapula_text = fs::read_to_string(root.join(ATLAS).join("FJ3384.obj"))?;
    let axes = Matrix3::new(0.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0);
    let scapula = parse_obj(&scapula_text)?
        .transformed(&axes, &Vector3::zeros())?
        .welded();
    let glenoid = glenoid_patch(&scapula, &head_atlas, head_r_atlas)?;
    let glenoid_centre = procrustes::centroid(&glenoid);
    let out_of_glenoid = (head_atlas - glenoid_centre).normalize();
    let atlas_space = median_gap(&glenoid, &head_atlas, head_r_atlas);
    let along = seat_along(
        &glenoid,
        &head_atlas,
        &out_of_glenoid,
        r_mean,
        GLENOHUMERAL_SPACE,
    )?;
    let wanted = head_atlas + along * out_of_glenoid;
    let mean_space = median_gap(&glenoid, &wanted, r_mean);
    let shift = wanted - apply(&h_atlas.frame, &head_mean_local);
    let humerus_place = frame(&Matrix3::identity(), &shift) * h_atlas.frame;

    let mut place = BTreeMap::new();
    place.insert("humerus", humerus_place);
    place.insert("ulna", humerus_place * q_u);
    place.insert("radius", humerus_place * q_r);

    // The hand follows the radius's distal end.
    let r_fit = &fits["radius"];
    let r_atlas = &atlas["radius"];
    let (lo, _) = r_fit
        .template
        .vertices()
        .iter()
        .fold((f64::INFINITY, ()), |(m, _), p| (m.min(p.y), ()));
    let (from, to): (Vec<_>, Vec<_>) = r_fit
        .template
        .vertices()
        .iter()
        .zip(&r_fit.fitted)
        .filter(|(p, _)| p.y < lo + HAND_REGION)
        .map(|(p, q)| (apply(&r_atlas.frame, p), apply(&place["radius"], q)))
        .unzip();
    let hand = align(&from, &to, false)?;
    let hand_residual: Vec<f64> = from
        .iter()
        .zip(&to)
        .map(|(p, q)| (hand.apply(p) - q).norm())
        .collect();
    let hand_motion = frame(&hand.rotation, &hand.translation);

    // Files.
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut bones_json = serde_json::Map::new();
    let mut placed = BTreeMap::new();
    for bone in BONES {
        let mean = &means[bone];
        let mut comments = vec![format!(
            "Kenoma own-mesh stage 3: mean {bone} form of MULTIS in vitro donors 004-012 (n 9, 4 F 5 M, 39-65 y), the sexes weighted equally, at the donors' mean size; mean ISB frame, mm"
        )];
        comments.extend(credit());
        let values: Vec<f32> = mean
            .mesh
            .vertices()
            .iter()
            .flat_map(|p| [p.x as f32, p.y as f32, p.z as f32])
            .collect();
        let names: Vec<String> = ["x", "y", "z"].iter().map(|s| s.to_string()).collect();
        files.push((
            format!("{bone}_mean.ply"),
            ply::write(&comments, &names, &values, mean.mesh.triangles())?,
        ));
        let f = &fits[bone];
        let a = &atlas[bone];
        let mut comments = vec![format!(
            "Kenoma own-mesh stage 3: atlas {bone} ({}) remeshed; x y z: as drawn, mx my mz: where it lies on the placed mean bone; builder world frame (x forward, y up, z right), mm",
            atlas_file(bone)
        )];
        comments.push(atlas_credit());
        comments.extend(credit());
        let names: Vec<String> = ["x", "y", "z", "mx", "my", "mz"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut values = Vec::new();
        for (p, q) in f.template.vertices().iter().zip(&f.fitted) {
            let (p, q) = (apply(&a.frame, p), apply(&place[bone], q));
            values.extend([p.x, p.y, p.z, q.x, q.y, q.z].map(|v| v as f32));
        }
        files.push((
            format!("{bone}_atlas_map.ply"),
            ply::write(&comments, &names, &values, f.template.triangles())?,
        ));
        placed.insert(bone, world_mesh(&mean.mesh, &place[bone])?);
        let landmark_shift: BTreeMap<String, Value> = landmarks(bone)
            .0
            .iter()
            .map(|n| {
                let at = apply(&a.frame, &a.landmarks[*n]);
                let to = apply(&place[bone], &mean.landmarks[*n]);
                ((*n).to_string(), json!({"atlas": json_point(&at), "mean": json_point(&to), "moved_mm": round((to - at).norm())}))
            })
            .collect();
        bones_json.insert(
            bone.to_string(),
            json!({"mean": mean.summary, "atlas_fit": f.summary, "placement_world_mm": json_frame(&place[bone]),
                   "atlas_isb_frame_world_mm": json_frame(&a.frame), "landmarks_world_mm": landmark_shift}),
        );
    }
    let drawn = |bone: &str| world_mesh(&atlas[bone].local, &atlas[bone].frame);
    let contacts = json!({
        "humerus_in_scapula": {
            "mean": contact(&placed["humerus"], &scapula)?,
            "mean_at_the_atlas_isb_frame": contact(&world_mesh(&means["humerus"].mesh, &h_atlas.frame)?, &scapula)?,
            "atlas_as_drawn": contact(&drawn("humerus")?, &scapula)?,
        },
        "mean": {
            "ulna_in_humerus": contact(&placed["ulna"], &placed["humerus"])?,
            "radius_in_humerus": contact(&placed["radius"], &placed["humerus"])?,
            "radius_in_ulna": contact(&placed["radius"], &placed["ulna"])?,
        },
        "atlas_as_drawn": {
            "ulna_in_humerus": contact(&drawn("ulna")?, &drawn("humerus")?)?,
            "radius_in_humerus": contact(&drawn("radius")?, &drawn("humerus")?)?,
            "radius_in_ulna": contact(&drawn("radius")?, &drawn("ulna")?)?,
        },
    });
    let world_axis = |p: &Vector3<f64>| apply(&h_atlas.frame, p);
    let summary = json!({
        "generated_by": "cargo run --profile measure -p bone_shape --bin atlas_map -- .",
        "report": "docs/plans/accurate-arm-baseline/reports/ownmesh-stage3.md",
        "credit": credit(),
        "atlas_credit": atlas_credit(),
        "frame": "builder world frame (x forward, y up, z right), mm; each placement maps the bone's mean ISB frame into it",
        "weights": donors.iter().zip(&weights).map(|(d, w)| json!({"donor": d.id, "sex": d.sex, "weight": round(*w)})).collect::<Vec<_>>(),
        "weighting": "each sex weighs one half: a donor weighs 1 / (2 n_sex) (owner, 2026-11-29); every donor's sex is kept here and in stage 2's shape_model.json",
        "size": "the donors' own mean size, not scaled to another study (owner, 2026-11-29)",
        "bones": bones_json,
        "elbow_axis_world_mm": {
            "atlas": {"trochlea_centre": json_point(&world_axis(&axis_points["trochlea_centre"].0)),
                      "capitellum_centre": json_point(&world_axis(&axis_points["capitellum_centre"].0))},
            "mean": {"trochlea_centre": json_point(&world_axis(&axis_points["trochlea_centre"].1)),
                     "capitellum_centre": json_point(&world_axis(&axis_points["capitellum_centre"].1))},
        },
        "posture": {
            "rule": "each donor's ulna and radius turned about its own elbow axis to the atlas's flexion, the radius about its own forearm axis (radial head top centre to ulnar dome centre) to the atlas's rotation, then averaged with the weights; the average's radius turned to the atlas's rotation once more",
            "atlas_flexion_deg": round(atlas_flexion.to_degrees()),
            "atlas_forearm_rotation_deg": round(atlas_rotation.to_degrees()),
            "mean_flexion_deg": round(mean_flexion.to_degrees()),
            "radius_turn_after_averaging_deg": round(left.to_degrees()),
            "donors": per_donor,
        },
        "shoulder": {
            "rule": format!("own-mesh stage 4a: the mean head's centre moved from the atlas head's centre along the line from the glenoid patch's centroid (R18c's patch on scapula FJ3384: vertices less than {GLENOID_GAP_MAX} mm outside the atlas head's sphere, their normal within {GLENOID_CONE_DEG} degrees of the head's centre, connected to the vertex nearest it) until the median bone gap from the patch to the mean head's sphere is the measured glenohumeral joint space, {GLENOHUMERAL_SPACE} mm (carlson2023 and schleich2017, pooled by subject, the sexes weighted equally; derived)"),
            "glenoid_patch_vertices": glenoid.len(),
            "joint_space_mm": GLENOHUMERAL_SPACE,
            "atlas_median_gap_mm": round(atlas_space),
            "mean_median_gap_mm": round(mean_space),
            "moved_along_mm": round(along),
            "atlas_head_radius_mm": round(head_r_atlas),
            "mean_head_radius_mm": round(r_mean),
            "shift_mm": json_point(&shift),
            "shift_length_mm": round(shift.norm()),
            "head_centre_world_mm": json_point(&wanted),
        },
        "hand": {
            "rule": format!("the rigid motion that best carries the atlas radius's distal {HAND_REGION} mm onto the mean's (template vertices)"),
            "motion_world_mm": json_frame(&hand_motion),
            "points": from.len(),
            "residual_mm": spread_json(&Spread::of(&hand_residual)),
        },
        "contacts": contacts,
        "centre_rule": format!("a point inside a bone (a fitted sphere's centre) is carried by the similarity that best maps the correspondence within its radius plus {CENTRE_MARGIN} mm"),
    });
    let mut text = serde_json::to_string_pretty(&summary)?;
    text.push('\n');
    files.push(("atlas_map.json".to_string(), text.into_bytes()));

    let dir = root.join(OUT);
    if check {
        let mut same = true;
        for (name, bytes) in &files {
            let present = fs::read(dir.join(name)).unwrap_or_default();
            if &present != bytes {
                eprintln!("differs: {name}");
                same = false;
            }
        }
        if same {
            eprintln!("all {} files identical", files.len());
        }
        return Ok(same);
    }
    fs::create_dir_all(&dir)?;
    for (name, bytes) in &files {
        fs::write(dir.join(name), bytes)?;
        eprintln!("wrote {} ({} bytes)", dir.join(name).display(), bytes.len());
    }
    Ok(true)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("atlas_map: {e}");
            ExitCode::from(2)
        }
    }
}
