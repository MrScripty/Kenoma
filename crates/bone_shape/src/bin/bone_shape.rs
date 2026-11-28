//! Own-mesh stage 2: shape models of the humerus, ulna and radius from the
//! nine MULTIS in vitro donors (stage 1's surfaces and ISB frames).
//!
//! ```text
//! cargo run --profile measure -p bone_shape --bin bone_shape -- <repository root> [--check] [--bones humerus,ulna]
//! ```
//!
//! Reads `models/imaging/multis-invitro/bones/d<donor>_<bone>.ply` and
//! `tools/research/ownmesh1/out/d<donor>_measure.json`, and writes into
//! `models/imaging/multis-invitro/shape/`:
//!
//! - `<bone>_mean.ply`: the mean form (size kept) and the kept modes, as
//!   vertex columns `m<k>x m<k>y m<k>z` (the displacement at +1 SD, mm);
//! - `<bone>_donors.ply`: the same triangles, the mean in `x y z` and each
//!   donor's fitted template in its own ISB frame (`d<donor>x` ...): the
//!   correspondence everything else is computed from;
//! - `shape_model.json`: the template, the fits' residuals, Procrustes,
//!   variances, the leave-one-out and specificity tables, the donors'
//!   scores with their metadata, and the mean relative placement of the
//!   bones (for the measurement check, `tools/research/ownmesh2/`).
//!
//! `--check` builds everything again in memory and compares it byte for
//! byte with the files present, writing nothing.
//!
//! The steps (see `reports/ownmesh-stage2.md`):
//! 1. each donor's surface moved into its own ISB frame (stage 1, section 4);
//! 2. a template per bone: the genus-0 donor whose surface lies nearest the
//!    others' after a similarity fit of their landmarks, remeshed with even
//!    triangles;
//! 3. the template placed on each donor by the similarity of their
//!    landmarks, then fitted (`bone_shape::fit`), held to the landmarks
//!    that lie on the surface;
//! 4. generalised Procrustes (size kept, and size removed) and principal
//!    components, with compactness, leave-one-out generalisation and
//!    specificity; modes kept by the rule in [`kept_modes`].

// Indices come from the meshes and tables themselves (see the library).
#![allow(clippy::indexing_slicing)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use nalgebra::{Matrix3, Matrix4, Vector3};
use serde_json::{json, Value};

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::remesh::{remesh, Options as RemeshOptions};
use bone_shape::fit::{self, distances, LandmarkPair, Spread, SurfaceLandmark};
use bone_shape::pca::{self, Pca};
use bone_shape::ply;
use bone_shape::procrustes::{self, align, Scaling, Shape};

const DONORS: [&str; 9] = [
    "004", "005", "006", "007", "008", "009", "010", "011", "012",
];
const BONES: [&str; 3] = ["humerus", "ulna", "radius"];
const MESHES: &str = "models/imaging/multis-invitro/bones";
const MEASURES: &str = "tools/research/ownmesh1/out";
const OUT: &str = "models/imaging/multis-invitro/shape";

/// The template's target edge length, mm (constructed: the sag of a 1.5 mm
/// edge on the styloids' 2–3 mm radius is about 0.1 mm, below the
/// partial-volume uncertainty of stage 1's measures, about 0.5 mm; and the
/// three bones' files stay a few MB).
const TEMPLATE_EDGE: f64 = 1.5;
/// Remeshing iterations for the template.
const REMESH_ITERATIONS: usize = 6;
/// Most modes kept, whatever the data (with n 9: stage 1 section 7.4).
const MOST_MODES: usize = 3;
/// Shapes drawn for specificity, and the seed.
const SPECIFICITY_SAMPLES: usize = 1000;
const SPECIFICITY_SEED: u64 = 0x5EED_0002;

/// Landmarks used to place the template on a donor (similarity) and, of
/// those, the ones held during the fit (they lie on the surface; the
/// humeral head's centre does not).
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

/// The fit's settings (constructed; the report's section 2 shows the
/// residuals they give and how they were chosen).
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

type Error = Box<dyn std::error::Error>;

struct Donor {
    id: &'static str,
    /// The surface in the donor's ISB frame for this bone.
    mesh: TriangleMesh,
    euler: i64,
    landmarks: BTreeMap<String, Vector3<f64>>,
    meta: Value,
    /// World-from-bone frames of all three bones (stage 1's `isb_frames`).
    frames: BTreeMap<String, Matrix4<f64>>,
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

/// World to bone: `x_bone = Rᵀ (x − o)`.
fn to_bone(frame: &Matrix4<f64>, p: &Vector3<f64>) -> Vector3<f64> {
    let r: Matrix3<f64> = frame.fixed_view::<3, 3>(0, 0).into();
    let o: Vector3<f64> = frame.fixed_view::<3, 1>(0, 3).into();
    r.transpose() * (p - o)
}

fn euler(mesh: &TriangleMesh) -> i64 {
    let t = mesh.topology();
    mesh.vertices().len() as i64 - t.edges as i64 + mesh.triangles().len() as i64
}

fn load(root: &Path, bone: &str) -> Result<Vec<Donor>, Error> {
    let mut out = Vec::new();
    for id in DONORS {
        let bytes = fs::read(root.join(MESHES).join(format!("d{id}_{bone}.ply")))?;
        let world = ply::read(&bytes)?.mesh;
        let measure: Value = serde_json::from_slice(&fs::read(
            root.join(MEASURES).join(format!("d{id}_measure.json")),
        )?)?;
        let mut frames = BTreeMap::new();
        for b in BONES {
            frames.insert(b.to_string(), matrix4(&measure["isb_frames"][b])?);
        }
        let frame = frames[bone];
        let local: Vec<Vector3<f64>> = world
            .vertices()
            .iter()
            .map(|p| to_bone(&frame, p))
            .collect();
        let mesh = TriangleMesh::new(local, world.triangles().to_vec())?;
        let mut lms = BTreeMap::new();
        for (name, p) in measure["landmarks_world"]
            .as_object()
            .ok_or("no landmarks")?
        {
            lms.insert(name.clone(), to_bone(&frame, &vector(p)?));
        }
        let meta = json!({
            "sex": measure["sex"], "age": measure["age"], "height_cm": measure["height_cm"],
            "mass_kg": measure["mass_kg"],
        });
        out.push(Donor {
            id,
            euler: euler(&mesh),
            mesh,
            landmarks: lms,
            meta,
            frames,
        });
    }
    Ok(out)
}

fn points(d: &Donor, names: &[&str]) -> Result<Vec<Vector3<f64>>, Error> {
    names
        .iter()
        .map(|n| {
            d.landmarks
                .get(*n)
                .copied()
                .ok_or_else(|| format!("donor {} lacks landmark {n}", d.id).into())
        })
        .collect()
}

/// Mean distance between two surfaces, both ways, by their vertices.
fn surface_gap(a: &TriangleMesh, b: &TriangleMesh) -> Result<f64, Error> {
    let (ta, tb) = (Bvh::build(a)?, Bvh::build(b)?);
    let ab = Spread::of(&distances(a.vertices(), &tb)).mean;
    let ba = Spread::of(&distances(b.vertices(), &ta)).mean;
    Ok(0.5 * (ab + ba))
}

/// The template donor: among those whose surface is a sphere topologically
/// (Euler characteristic 2), the one whose summed surface gap to the others,
/// each placed on it by the similarity of their landmarks, is least.
fn choose_template(donors: &[Donor], bone: &str) -> Result<(usize, Vec<(String, f64)>), Error> {
    let (place, _) = landmarks(bone);
    let mut scores = Vec::new();
    let mut best: Option<(usize, f64)> = None;
    for (i, d) in donors.iter().enumerate() {
        if d.euler != 2 {
            continue;
        }
        let to = points(d, place)?;
        let mut total = 0.0;
        for (j, e) in donors.iter().enumerate() {
            if i == j {
                continue;
            }
            let s = align(&points(e, place)?, &to, true)?;
            let moved = e
                .mesh
                .transformed(&(s.rotation * s.scale), &s.translation)?;
            total += surface_gap(&d.mesh, &moved)?;
        }
        scores.push((d.id.to_string(), total / (donors.len() - 1) as f64));
        if best.is_none_or(|(_, b)| total < b) {
            best = Some((i, total));
        }
    }
    let (i, _) = best.ok_or("no donor surface is genus 0")?;
    Ok((i, scores))
}

/// Least share by which a kept mode must lower the leave-one-out error
/// (constructed; see [`kept_modes`]).
const LEAST_GAIN_SHARE: f64 = 0.05;

/// The number of modes kept (constructed rule): modes are taken in order
/// of variance while each lowers the mean leave-one-out error (mean
/// distance over the held-out donors) by at least [`LEAST_GAIN_SHARE`] of
/// the error before it, up to [`MOST_MODES`]. A test of the lowering
/// against its spread decides nothing here: a projection on more modes can
/// only bring a held-out shape nearer, so every lowering is positive; what
/// matters is its size.
fn kept_modes(loo: &[Vec<pca::Reconstruction>]) -> usize {
    let n = loo.len().max(1) as f64;
    let available = loo
        .iter()
        .map(Vec::len)
        .min()
        .unwrap_or(1)
        .saturating_sub(1);
    let error = |k: usize| loo.iter().map(|r| r[k].mean).sum::<f64>() / n;
    let mut k = 0;
    while k < available.min(MOST_MODES) && error(k) - error(k + 1) >= LEAST_GAIN_SHARE * error(k) {
        k += 1;
    }
    k
}

/// Mean of rotations, projected back onto the rotations (the chordal
/// mean), and of translations, of bone frames relative to the humerus's.
fn mean_relative(donors: &[Donor], of: &str) -> Result<Value, Error> {
    let mut rot = Matrix3::zeros();
    let mut tr = Vector3::zeros();
    for d in donors {
        let h = d.frames["humerus"];
        let b = d.frames[of];
        let rel = h.try_inverse().ok_or("singular frame")? * b;
        rot += Matrix3::from(rel.fixed_view::<3, 3>(0, 0));
        tr += Vector3::from(rel.fixed_view::<3, 1>(0, 3));
    }
    let svd = (rot / donors.len() as f64).svd(true, true);
    let (u, vt) = (svd.u.ok_or("svd")?, svd.v_t.ok_or("svd")?);
    let mut dfix = Matrix3::identity();
    if (u * vt).determinant() < 0.0 {
        dfix[(2, 2)] = -1.0;
    }
    let r = u * dfix * vt;
    let t = tr / donors.len() as f64;
    let rows: Vec<Vec<f64>> = (0..3)
        .map(|i| vec![r[(i, 0)], r[(i, 1)], r[(i, 2)], t[i]])
        .chain(std::iter::once(vec![0.0, 0.0, 0.0, 1.0]))
        .collect();
    Ok(json!(rows))
}

fn round(x: f64) -> f64 {
    // Six decimals in the summary (micrometres for lengths): the JSON is
    // for reading and comparison; the PLY files carry the geometry.
    (x * 1e6).round() / 1e6
}

fn spread_json(s: &Spread) -> Value {
    json!({"mean": round(s.mean), "p95": round(s.p95), "max": round(s.max), "rms": round(s.rms)})
}

fn credit() -> Vec<String> {
    vec![
        "Derived from MULTIS (Cleveland Clinic Foundation, simtk.org/projects/multis), CC BY 4.0".into(),
        "changes: segmented, meshed (Kenoma own-mesh stage 1), template-fitted and averaged (stage 2)".into(),
    ]
}

struct BoneResult {
    files: Vec<(String, Vec<u8>)>,
    summary: Value,
    mean_triangles: usize,
}

/// Template smoothing (Taubin iterations) when the pass-1 mean becomes the
/// template (constructed).
const MEAN_TEMPLATE_SMOOTHING: usize = 5;

struct Pass {
    fitted: Vec<Shape>,
    records: Vec<Value>,
    factorisations: usize,
}

/// The size-kept Procrustes mean of `fitted`, put back in the donors' ISB
/// frames (rigidly onto the average of the fits as they lie).
fn form_mean(fitted: &[Shape]) -> Result<Shape, Error> {
    let n = fitted.first().map_or(0, Vec::len);
    let isb_average = procrustes::average(fitted.iter().map(|s| s.as_slice()), n);
    let gpa = procrustes::generalized(
        fitted,
        Scaling::Kept,
        pca::GPA_TOLERANCE,
        pca::GPA_ITERATIONS,
    )?;
    let back = align(&gpa.mean, &isb_average, false)?;
    Ok(back.apply_all(&gpa.mean))
}

/// Fits `template` to every donor: placed by the similarity of
/// `template_place` to the donor's placing landmarks, held to its surface
/// landmarks.
fn fit_all(
    bone: &str,
    template: &TriangleMesh,
    on_template: &[SurfaceLandmark],
    template_place: &[Vector3<f64>],
    donors: &[Donor],
    options: &fit::Options,
) -> Result<Pass, Error> {
    let (place, held) = landmarks(bone);
    let mut fitted = Vec::new();
    let mut records = Vec::new();
    let mut factorisations = 0;
    for d in donors {
        let s = align(template_place, &points(d, place)?, true)?;
        let start = template.transformed(&(s.rotation * s.scale), &s.translation)?;
        let tree = Bvh::build(&d.mesh)?;
        let pairs: Vec<LandmarkPair> = points(d, held)?
            .iter()
            .zip(on_template)
            .map(|(p, on)| LandmarkPair {
                on_template: *on,
                target: tree.closest_point(p).point,
            })
            .collect();
        let f = fit::fit(&start, &pairs, &d.mesh, options)?;
        factorisations += f.factorisations;
        let surface = TriangleMesh::new(f.vertices.clone(), template.triangles().to_vec())?;
        let surface_tree = Bvh::build(&surface)?;
        let forward = distances(&f.vertices, &tree);
        let backward = distances(d.mesh.vertices(), &surface_tree);
        let both: Vec<f64> = forward.iter().chain(&backward).copied().collect();
        let both_spread = Spread::of(&both);
        let landmark_errors: BTreeMap<String, f64> = held
            .iter()
            .zip(&pairs)
            .map(|(n, p)| {
                let at = p.on_template.position(template.triangles(), &f.vertices);
                (n.to_string(), round((at - p.target).norm()))
            })
            .collect();
        records.push(json!({
            "donor": d.id, "donor_euler": d.euler, "fitted_euler": euler(&surface),
            "start_scale": round(s.scale),
            "fitted_to_donor": spread_json(&Spread::of(&forward)),
            "donor_to_fitted": spread_json(&Spread::of(&backward)),
            "both_ways": spread_json(&both_spread),
            "landmark_error_mm": landmark_errors, "folded_triangles": f.folded_triangles,
            "volume_ratio": round(surface.signed_volume() / d.mesh.signed_volume()),
            "levels": f.levels.iter().map(|l| json!({
                "stiffness": l.stiffness, "iterations": l.iterations, "forward_used": l.forward_used,
                "backward_used": l.backward_used, "mean_distance": round(l.mean_distance),
                "folded": l.folded_triangles})).collect::<Vec<_>>(),
            "factorisations": f.factorisations,
        }));
        eprintln!(
            "{bone} {}: both ways mean {:.3} p95 {:.3} max {:.2} mm; folds {}; levels {}",
            d.id,
            both_spread.mean,
            both_spread.p95,
            both_spread.max,
            f.folded_triangles,
            f.levels
                .iter()
                .map(|l| format!(
                    "{}:{}it {:.3}mm {}f",
                    l.stiffness, l.iterations, l.mean_distance, l.folded_triangles
                ))
                .collect::<Vec<_>>()
                .join(" | ")
        );
        fitted.push(f.vertices);
    }
    Ok(Pass {
        fitted,
        records,
        factorisations,
    })
}

fn build_bone(root: &Path, bone: &str) -> Result<BoneResult, Error> {
    let started = Instant::now();
    let donors = load(root, bone)?;
    let (place, held) = landmarks(bone);
    let (ti, template_scores) = choose_template(&donors, bone)?;
    let td = &donors[ti];
    let steps = remesh(
        &td.mesh,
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
    let template_euler = euler(&template);
    if template_euler != 2 || !template.topology().is_closed_and_oriented() {
        return Err(format!("{bone} template is not a closed genus-0 surface").into());
    }
    let template_tree = Bvh::build(&template)?;
    // The remeshed vertices lie on the donor surface by construction; the
    // triangle centres show the sag of the even triangles.
    let centres: Vec<Vector3<f64>> = (0..template.triangles().len())
        .map(|t| template.triangle(t).iter().sum::<Vector3<f64>>() / 3.0)
        .collect();
    let template_gap = Spread::of(&distances(&centres, &Bvh::build(&td.mesh)?));
    let edges = biomech::geometry::remesh::edge_lengths(&template);
    let on_template: Vec<SurfaceLandmark> = points(td, held)?
        .iter()
        .map(|p| SurfaceLandmark::closest(&template_tree, p))
        .collect();
    let template_place = points(td, place)?;

    let options = fit_options();
    // Pass 1: the donor template fitted to every donor.
    let first = fit_all(
        bone,
        &template,
        &on_template,
        &template_place,
        &donors,
        &options,
    )?;
    // Pass 2: the mean of pass 1 as the template (lightly smoothed, so the
    // crumples that some fits leave at the tips do not carry over), placed
    // by the donors' mean landmarks: every donor is then fitted from the
    // same, central shape, not from one donor's.
    let pass_one_mean = form_mean(&first.fitted)?;
    let template = fit::taubin_smooth(
        &TriangleMesh::new(pass_one_mean, template.triangles().to_vec())?,
        MEAN_TEMPLATE_SMOOTHING,
    )?;
    let mut template_place = vec![Vector3::zeros(); place.len()];
    for d in &donors {
        for (acc, p) in template_place.iter_mut().zip(points(d, place)?) {
            *acc += p / donors.len() as f64;
        }
    }
    let second = fit_all(
        bone,
        &template,
        &on_template,
        &template_place,
        &donors,
        &options,
    )?;
    let fitted = second.fitted;
    let fits_json = second.records;
    let factorisations = first.factorisations + second.factorisations;
    let first_pass: Vec<Value> = first
        .records
        .iter()
        .map(|r| json!({"donor": r["donor"], "both_ways": r["both_ways"], "folded_triangles": r["folded_triangles"]}))
        .collect();

    // Statistics.
    let n = template.vertices().len();
    let isb_average = procrustes::average(fitted.iter().map(|s| s.as_slice()), n);
    let mut stats = serde_json::Map::new();
    let mut mean_form: Option<(Shape, Pca, Vec<Shape>)> = None;
    for scaling in [Scaling::Kept, Scaling::Removed] {
        let (gpa, model) = pca::model(&fitted, scaling)?;
        let loo = pca::leave_one_out(&fitted, scaling)?;
        let total = model.total_variance();
        let mut cumulative = 0.0;
        let modes: Vec<Value> = model
            .variances
            .iter()
            .map(|v| {
                cumulative += v;
                json!({"variance": round(*v), "share": round(v / total), "cumulative": round(cumulative / total),
                       "rms_displacement_at_1sd": round((v / n as f64).sqrt())})
            })
            .collect();
        // Specificity in the input unit: for size removed, scaled back by
        // the mean centroid size.
        let unit = if scaling == Scaling::Removed {
            gpa.sizes.iter().sum::<f64>() / gpa.sizes.len() as f64
        } else {
            1.0
        };
        let specificity: Vec<f64> = (0..=model.modes.len())
            .map(|k| {
                round(
                    unit * pca::specificity(
                        &model,
                        &gpa.aligned,
                        k,
                        SPECIFICITY_SAMPLES,
                        SPECIFICITY_SEED,
                    ),
                )
            })
            .collect();
        let loo_table: Vec<Value> = (0..loo.iter().map(Vec::len).min().unwrap_or(0))
            .map(|k| {
                let m: Vec<f64> = loo.iter().map(|r| r[k].mean).collect();
                let mean = m.iter().sum::<f64>() / m.len() as f64;
                let sd = (m.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (m.len() - 1) as f64)
                    .sqrt();
                json!({"modes": k, "mean_distance": round(mean), "sd": round(sd),
                       "per_donor": m.iter().map(|x| round(*x)).collect::<Vec<_>>(),
                       "rms": round(loo.iter().map(|r| r[k].rms).sum::<f64>() / loo.len() as f64)})
            })
            .collect();
        let kept = kept_modes(&loo);
        let name = if scaling == Scaling::Kept {
            "form"
        } else {
            "shape"
        };
        let scores: Vec<Value> = donors
            .iter()
            .zip(&model.scores)
            .map(|(d, sc)| {
                json!({"donor": d.id, "meta": d.meta,
                       "scores_sd": sc.iter().zip(&model.variances).map(|(b, v)| round(b / v.sqrt())).collect::<Vec<_>>()})
            })
            .collect();
        stats.insert(
            name.to_string(),
            json!({
                "procrustes_iterations": gpa.iterations, "procrustes_last_change": gpa.last_change,
                "centroid_sizes": gpa.sizes.iter().map(|x| round(*x)).collect::<Vec<_>>(),
                "total_variance": round(total), "modes": modes, "leave_one_out": loo_table,
                "specificity": specificity, "kept_modes": kept, "scores": scores,
            }),
        );
        if scaling == Scaling::Kept {
            mean_form = Some((gpa.mean.clone(), model, gpa.aligned.clone()));
        }
    }
    let (gpa_mean, form, _) = mean_form.ok_or("no form model")?;
    // The mean put back in the frame of the donors' ISB frames: the rigid
    // map of the Procrustes mean onto the average of the fits as they lie
    // in their own frames. The modes turn with it.
    let back = align(&gpa_mean, &isb_average, false)?;
    let mean = back.apply_all(&gpa_mean);
    let kept = stats["form"]["kept_modes"].as_u64().unwrap_or(0) as usize;
    let modes: Vec<Shape> = form
        .modes
        .iter()
        .zip(&form.variances)
        .take(kept)
        .map(|(m, v)| m.iter().map(|d| back.rotation * d * v.sqrt()).collect())
        .collect();
    let mean_landmarks: BTreeMap<String, Vec<f64>> = held
        .iter()
        .zip(&on_template)
        .map(|(name, l)| {
            let p = l.position(template.triangles(), &mean);
            (name.to_string(), vec![round(p.x), round(p.y), round(p.z)])
        })
        .collect();

    // Files.
    let mut comments = vec![format!(
        "Kenoma own-mesh stage 2: mean {bone} form of MULTIS in vitro donors 004-012 (n 9, 4 F 5 M, 39-65 y), mean ISB frame, mm"
    )];
    comments.extend(credit());
    comments.push(format!(
        "rule: crates/bone_shape (template d{}, edge {TEMPLATE_EDGE} mm; size-kept Procrustes; modes m<k> are +1 SD displacements)",
        td.id
    ));
    let mut names: Vec<String> = ["x", "y", "z"].iter().map(|s| s.to_string()).collect();
    for k in 1..=modes.len() {
        for c in ["x", "y", "z"] {
            names.push(format!("m{k}{c}"));
        }
    }
    let mut values = Vec::with_capacity(n * names.len());
    for i in 0..n {
        values.extend(mean[i].iter().map(|x| *x as f32));
        for m in &modes {
            values.extend(m[i].iter().map(|x| *x as f32));
        }
    }
    let mean_bytes = ply::write(&comments, &names, &values, template.triangles())?;

    let mut comments = vec![format!(
        "Kenoma own-mesh stage 2: {bone} template fitted to each MULTIS in vitro donor, in the donor's own ISB frame (mm); x y z: the mean"
    )];
    comments.extend(credit());
    let mut names: Vec<String> = ["x", "y", "z"].iter().map(|s| s.to_string()).collect();
    for d in &donors {
        for c in ["x", "y", "z"] {
            names.push(format!("d{}{c}", d.id));
        }
    }
    let mut values = Vec::with_capacity(n * names.len());
    for i in 0..n {
        values.extend(mean[i].iter().map(|x| *x as f32));
        for f in &fitted {
            values.extend(f[i].iter().map(|x| *x as f32));
        }
    }
    let donor_bytes = ply::write(&comments, &names, &values, template.triangles())?;

    let summary = json!({
        "template": {
            "donor": td.id, "choice_mean_gap_mm": template_scores.iter().map(|(d, g)| json!({"donor": d, "gap": round(*g)})).collect::<Vec<_>>(),
            "target_edge_mm": TEMPLATE_EDGE, "remesh_iterations": REMESH_ITERATIONS,
            "vertices": n, "triangles": template.triangles().len(), "euler": template_euler,
            "edge_mm": {"p5": round(biomech::geometry::remesh::percentile(&edges, 0.05)),
                        "median": round(biomech::geometry::remesh::percentile(&edges, 0.5)),
                        "p95": round(biomech::geometry::remesh::percentile(&edges, 0.95))},
            "remeshed_centres_to_donor_surface": spread_json(&template_gap),
            "placed_by": place, "held_landmarks": held,
        },
        "fit_options": {
            "stiffness": options.stiffness, "iterations": options.iterations, "tolerance_mm": options.tolerance,
            "landmark_weight": options.landmark_weight, "reject_distance_mm": options.reject_distance,
            "largest_normal_angle_deg": options.largest_normal_angle,
        },
        "second_pass_template": format!("the first pass's size-kept mean, {MEAN_TEMPLATE_SMOOTHING} Taubin iterations, placed by the donors' mean landmarks"),
        "first_pass": first_pass,
        "fits": fits_json,
        "factorisations": factorisations,
        "statistics": stats,
        "mean_landmarks_mean_isb_frame": mean_landmarks,
        "mean_folded_against_second_template": fit::folded(template.triangles(), template.vertices(), &mean),
        "mean_euler": euler(&TriangleMesh::new(mean.clone(), template.triangles().to_vec())?),
        "seconds": round(started.elapsed().as_secs_f64()),
    });
    Ok(BoneResult {
        files: vec![
            (format!("{bone}_mean.ply"), mean_bytes),
            (format!("{bone}_donors.ply"), donor_bytes),
        ],
        summary,
        mean_triangles: template.triangles().len(),
    })
}

fn run() -> Result<bool, Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = PathBuf::from(
        args.first()
            .ok_or("usage: bone_shape <repository root> [--check] [--bones a,b]")?,
    );
    let check = args.iter().any(|a| a == "--check");
    let bones: Vec<String> = match args.iter().position(|a| a == "--bones") {
        Some(i) => args
            .get(i + 1)
            .ok_or("--bones needs a list")?
            .split(',')
            .map(str::to_string)
            .collect(),
        None => BONES.iter().map(|s| s.to_string()).collect(),
    };
    let mut files = Vec::new();
    let mut per_bone = serde_json::Map::new();
    for bone in &bones {
        if !BONES.contains(&bone.as_str()) {
            return Err(format!("unknown bone {bone}").into());
        }
        let r = build_bone(&root, bone)?;
        eprintln!("{bone}: {} triangles", r.mean_triangles);
        files.extend(r.files);
        per_bone.insert(bone.clone(), r.summary);
    }
    // The bones' mean placement relative to the humerus, from all donors.
    let donors = load(&root, "humerus")?;
    let placement = json!({
        "frame": "humerus ISB frame (mm); each entry is the bone's ISB frame in it (4 x 4, columns X Y Z origin)",
        "ulna": mean_relative(&donors, "ulna")?, "radius": mean_relative(&donors, "radius")?,
        "rule": "chordal mean of the nine donors' rotations, mean of their translations (constructed)",
    });
    // Timings vary with the machine; they are kept out of the compared file.
    let mut timing = serde_json::Map::new();
    for (bone, s) in per_bone.iter_mut() {
        if let Some(obj) = s.as_object_mut() {
            if let Some(t) = obj.remove("seconds") {
                timing.insert(bone.clone(), t);
            }
        }
    }
    let summary = json!({
        "generated_by": "cargo run --profile measure -p bone_shape --bin bone_shape -- .",
        "report": "docs/plans/accurate-arm-baseline/reports/ownmesh-stage2.md",
        "credit": credit(),
        "donors": DONORS,
        "bones": per_bone,
        "mean_placement": placement,
    });
    let mut text = serde_json::to_string_pretty(&summary)?;
    text.push('\n');
    if bones.len() == BONES.len() {
        files.push(("shape_model.json".to_string(), text.into_bytes()));
    }
    eprintln!(
        "seconds per bone (45 W CPU limit): {}",
        Value::Object(timing)
    );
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
            eprintln!("bone_shape: {e}");
            ExitCode::from(2)
        }
    }
}
