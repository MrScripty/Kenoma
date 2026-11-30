//! The elbow's fat pads and the cubital fossa's fat as refined fat solids
//! (soft-tissue round ST2; R25a sections 3.3–3.4, R39a 2.2–2.3), staged by
//! [`crate::tissue_soft::SoftParts::pads`].
//!
//! Both are built from the labelled volume's surfaces
//! (`models/arm/volume/arm-surfaces.json`, read when the part is on) as
//! layers of fat wedges ([`biomech::tissue::prism`]) on the face they rest
//! on, [`THROUGH`] wedges through their depth (cells of about 2 mm across,
//! the volume's surface cells: the 2–3 mm refinement R25a asks for):
//!
//! - **The three fat pads** (`elbow_fat_pads`, the volume's near-bone rule
//!   within 9.6 mm of the humerus, `yamamoto2026`): on the humerus's face
//!   toward them, each node's depth the distance along the face's normal to
//!   the pads' other faces (the muscles and the ulna they meet), at most
//!   the rule's 9.6 mm. The inner face is bound to the humerus (the fossa
//!   floor); the outer face slides on the body it meets (triceps behind,
//!   brachialis in front) by S T1 (R14i's loose-tissue constants: capsule
//!   and loose areolar tissue, not a synovial wall, `yamamoto2026`; R39a
//!   2.2), and is kept out of the bones. Law: neo-Hookean, μ
//!   [`PAD_SHEAR_MODULUS`] (analogue: the arm's own fat), bulk 500 μ.
//! - **The cubital fossa's fat** (the `elbow_fat` label split, R39a 2.3):
//!   only its part in front of the epicondylar plane (the fossa under the
//!   fascia; the posterior part round the olecranon is the subcutaneous
//!   layer's), as a layer on brachialis's face toward it, each node's depth
//!   the distance to the label's other faces, at most [`FOSSA_REACH`]
//!   (R25b M3's 12 mm envelope, the upper of its two); inner face sliding
//!   on brachialis and outer face on the bodies it meets, by S T1 (R25a
//!   3.3).
//!
//! Volumes are outputs, checked against R25b M3's nine donors (T-F6): pads
//! 3.23 ± 0.65 cm³; fossa fat 2.9 ± 1.3 (4 mm envelope) to 4.1 ± 1.5 cm³
//! (12 mm).

use std::collections::HashMap;

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::attached::Attachment;
use biomech::tissue::coupled::{CoupledError, CoupledTissue};
use biomech::tissue::interface::InterfaceLaw;
use biomech::tissue::layer::LayerPart;
use biomech::tissue::membrane_body;
use biomech::tissue::prism::{layer_between, PrismLayer, FAT_BULK_RATIO};
use nalgebra::Vector3;
use serde::Deserialize;

use crate::tissue_definition::TissueBoneDefinition;
use crate::tissue_fascia::{bone, Carrier};
use crate::tissue_soft::FAT_ON_FASCIA;
use crate::Arm;

/// The fat pads' shear modulus, pascals: 6.68 kPa (analogue, R39a 2.2):
/// no elbow pad has been tested; the arm's fat (R25b) lies inside the
/// Hoffa pad's in vivo range (`komatsu2026` 4.0–4.35 kPa by SWE, about
/// 12 kPa once SWE's underestimate is corrected, `chatzistergos2018`).
/// Sensitivity 0.5× and 2× (`PAD_SCALE`).
pub const PAD_SHEAR_MODULUS: f64 = 6.68e3;
/// Wedges through a pad's depth.
pub const THROUGH: usize = 3;
/// The volume rule's reach from the humerus (`yamamoto2026`), metres.
pub const PAD_REACH: f64 = 0.0096;
/// The fossa fat's largest depth, metres (R25b M3's 12 mm envelope).
pub const FOSSA_REACH: f64 = 0.012;

#[derive(Deserialize)]
struct SurfaceFile {
    labels: Vec<Label>,
    vertices: Vec<[f64; 3]>,
    interfaces: Vec<Interface>,
}

#[derive(Deserialize)]
struct Label {
    id: u32,
    name: String,
}

#[derive(Deserialize)]
struct Interface {
    a: u32,
    b: u32,
    triangles: Vec<[u32; 3]>,
}

/// A fat layer as built.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PadFacts {
    pub name: String,
    pub body: usize,
    pub nodes: usize,
    pub wedges: usize,
    /// Built volume, cubic metres.
    pub volume: f64,
    /// The volume's label (whole), cubic metres.
    pub label_volume: f64,
    pub bound: usize,
    pub sliding: Vec<(usize, usize)>,
    pub touching: usize,
    /// Thinnest, mean and thickest depth, metres.
    pub depth: (f64, f64, f64),
}

/// The triangles of the interface between labels `from` and `to`, turned
/// outward from `from`, with the file's vertices.
fn faces(file: &SurfaceFile, from: u32, to: u32) -> Vec<[u32; 3]> {
    let mut out = Vec::new();
    for i in &file.interfaces {
        if i.a == from && i.b == to {
            out.extend(i.triangles.iter().copied());
        } else if i.b == from && i.a == to {
            out.extend(i.triangles.iter().map(|t| [t[0], t[2], t[1]]));
        }
    }
    out
}

/// The distance along `direction` from `origin` to the nearest of
/// `triangles`, if any lies ahead within `reach`.
fn ray(
    origin: &Vector3<f64>,
    direction: &Vector3<f64>,
    triangles: &[[Vector3<f64>; 3]],
    reach: f64,
) -> Option<f64> {
    let mut best: Option<f64> = None;
    for t in triangles {
        let e1 = t[1] - t[0];
        let e2 = t[2] - t[0];
        let p = direction.cross(&e2);
        let det = e1.dot(&p);
        if det.abs() < 1e-18 {
            continue;
        }
        let s = origin - t[0];
        let u = s.dot(&p) / det;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let q = s.cross(&e1);
        let v = direction.dot(&q) / det;
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        let d = e2.dot(&q) / det;
        if d > 1e-5 && d <= reach && best.is_none_or(|b| d < b) {
            best = Some(d);
        }
    }
    best
}

/// One layer from the volume: the face toward it of label `floor`, kept
/// where `keep` says, its depth to the label's other faces at most
/// `reach`. Returns the nodes (inner, then the levels through, then the
/// outer), the wedges, the inner and outer node lists and each node's area.
#[allow(clippy::type_complexity)]
fn layer_on(
    file: &SurfaceFile,
    label: u32,
    floor: u32,
    reach: f64,
    keep: &dyn Fn(&Vector3<f64>) -> bool,
    roof: &[[Vector3<f64>; 3]],
) -> Option<(
    Vec<Vector3<f64>>,
    Vec<[usize; 6]>,
    Vec<usize>,
    Vec<usize>,
    Vec<f64>,
    (f64, f64, f64),
)> {
    let point = |v: u32| -> Vector3<f64> {
        file.vertices
            .get(v as usize)
            .map_or(Vector3::zeros(), |p| Vector3::from(*p))
    };
    let base: Vec<[u32; 3]> = faces(file, floor, label)
        .into_iter()
        .filter(|t| keep(&((point(t[0]) + point(t[1]) + point(t[2])) / 3.0)))
        .collect();
    if base.is_empty() {
        return None;
    }
    let mut caps: Vec<[Vector3<f64>; 3]> = file
        .interfaces
        .iter()
        .filter(|i| (i.a == label || i.b == label) && i.a != floor && i.b != floor)
        .flat_map(|i| i.triangles.iter().map(|t| t.map(point)))
        .collect();
    caps.extend_from_slice(roof);
    let mut local: HashMap<u32, usize> = HashMap::new();
    let mut inner_x = Vec::new();
    let triangles: Vec<[usize; 3]> = base
        .iter()
        .map(|t| {
            t.map(|v| {
                *local.entry(v).or_insert_with(|| {
                    inner_x.push(point(v));
                    inner_x.len() - 1
                })
            })
        })
        .collect();
    let count = inner_x.len();
    let mut normals = vec![Vector3::zeros(); count];
    for t in &triangles {
        let n = (inner_x[t[1]] - inner_x[t[0]]).cross(&(inner_x[t[2]] - inner_x[t[0]]));
        for &v in t {
            normals[v] += n;
        }
    }
    // The voxel surface's normals, smoothed once over each node's
    // neighbours, so that the offsets of a concave floor cross less.
    let raw: Vec<Vector3<f64>> = normals
        .iter()
        .map(|n| n.try_normalize(1e-18).unwrap_or(Vector3::x()))
        .collect();
    let mut smooth = raw.clone();
    for t in &triangles {
        for &a in t {
            for &b in t {
                if a != b {
                    smooth[a] += raw[b] * 0.5;
                }
            }
        }
    }
    let normals: Vec<Vector3<f64>> = smooth
        .iter()
        .map(|n| n.try_normalize(1e-18).unwrap_or(Vector3::x()))
        .collect();
    let mut depth = Vec::with_capacity(count);
    for (x, n) in inner_x.iter().zip(&normals) {
        depth.push(ray(x, n, &caps, reach).unwrap_or(reach).max(0.5e-3));
    }
    let offset = |depth: &[f64]| -> Vec<Vector3<f64>> {
        inner_x
            .iter()
            .zip(&normals)
            .zip(depth)
            .map(|((x, n), d)| x + n * *d)
            .collect()
    };
    // Where the offsets still cross (a wedge inside out), the depth at the
    // wedge's corners is shortened by a quarter, up to eight times.
    for _ in 0..8 {
        let outer_x = offset(&depth);
        let mut shorten = vec![false; count];
        for t in &triangles {
            let corners = [
                inner_x[t[0]],
                inner_x[t[1]],
                inner_x[t[2]],
                outer_x[t[0]],
                outer_x[t[1]],
                outer_x[t[2]],
            ];
            if biomech::tissue::prism::Wedge::new(&corners).is_err() {
                for &v in t {
                    shorten[v] = true;
                }
            }
        }
        if !shorten.contains(&true) {
            break;
        }
        for (d, s) in depth.iter_mut().zip(&shorten) {
            if *s {
                *d = (*d * 0.75).max(0.3e-3);
            }
        }
    }
    let outer_x = offset(&depth);
    let inner: Vec<usize> = (0..count).collect();
    let outer: Vec<usize> = (count..2 * count).collect();
    let (wedges, extra) = layer_between(
        &triangles,
        &inner,
        &outer,
        &inner_x,
        &outer_x,
        THROUGH,
        2 * count,
    );
    let mut nodes = inner_x.clone();
    nodes.extend(outer_x.iter().copied());
    nodes.extend(extra);
    // Wedges the surface's normals turn inside out as built (at folds of
    // the voxel surface) are left out; the volume reported is the rest.
    let wedges: Vec<[usize; 6]> = wedges
        .into_iter()
        .filter(|w| biomech::tissue::prism::Wedge::new(&w.map(|n| nodes[n])).is_ok())
        .collect();
    let mut areas = membrane_body::node_areas(&inner_x, &triangles);
    areas.extend(membrane_body::node_areas(&outer_x, &triangles));
    let (low, high) = depth
        .iter()
        .fold((f64::INFINITY, 0.0_f64), |(l, h), d| (l.min(*d), h.max(*d)));
    let mean = depth.iter().sum::<f64>() / count.max(1) as f64;
    Some((nodes, wedges, inner, outer, areas, (low, mean, high)))
}

/// The nearest carrier within `reach` of each of `points`.
fn nearest(points: &[Vector3<f64>], bvhs: &[(usize, Bvh)], reach: f64) -> Vec<Option<usize>> {
    points
        .iter()
        .map(|p| {
            let mut best: Option<(f64, usize)> = None;
            for (body, bvh) in bvhs {
                if let Some(found) = bvh.closest_point_within(p, reach) {
                    if best.is_none_or(|(d, _)| found.distance < d) {
                        best = Some((found.distance, *body));
                    }
                }
            }
            best.map(|(_, b)| b)
        })
        .collect()
}

/// Adds the pads and the fossa fat to `tissue`, round `carriers` (the
/// bodies in the atlas pose), on cubes of edge `spacing`; `scale` times
/// the pads' modulus (the sensitivity cases).
pub(crate) fn add_pads(
    tissue: &mut CoupledTissue,
    arm: &Arm,
    bones: &[TissueBoneDefinition],
    carriers: &[Carrier<'_>],
    spacing: f64,
    scale: f64,
    fascia: &[[Vector3<f64>; 3]],
) -> Result<Vec<PadFacts>, CoupledError> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/arm/volume/arm-surfaces.json"
    );
    let Ok(text) = std::fs::read_to_string(path) else {
        return Ok(Vec::new());
    };
    let Ok(file) = serde_json::from_str::<SurfaceFile>(&text) else {
        return Ok(Vec::new());
    };
    let id = |name: &str| file.labels.iter().find(|l| l.name == name).map(|l| l.id);
    let (Some(humerus_id), Some(brachialis_id), Some(pads_id), Some(fat_id)) = (
        id("humerus"),
        id("brachialis"),
        id("elbow_fat_pads"),
        id("elbow_fat"),
    ) else {
        return Ok(Vec::new());
    };
    let (Some(humerus), Some(ulna)) = (bone(arm, bones, "humerus"), bone(arm, bones, "ulna"))
    else {
        return Ok(Vec::new());
    };
    let bvhs: Vec<(usize, Bvh)> = carriers
        .iter()
        .filter_map(|c| Bvh::build(&c.mesh).ok().map(|bvh| (c.index, bvh)))
        .collect();
    // The epicondylar plane: through the elbow's centre, square to the
    // front (the biceps's side) of the humerus's axis.
    let shoulder = humerus.origin;
    let elbow = ulna.origin;
    let axis = (elbow - shoulder).normalize();
    let centroid = |m: &TriangleMesh| {
        m.vertices().iter().sum::<Vector3<f64>>() / m.vertices().len().max(1) as f64
    };
    let front = carriers
        .iter()
        .find(|c| c.name == "biceps_long")
        .map(|c| centroid(&c.mesh) - shoulder)
        .map_or(Vector3::x(), |d| (d - axis * axis.dot(&d)).normalize());
    let label_volume = |name: &str| -> f64 {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            return f64::NAN;
        };
        value["labels"]
            .as_array()
            .and_then(|labels| labels.iter().find(|l| l["name"] == name))
            .and_then(|l| l["volume_cm3"].as_f64())
            .map_or(f64::NAN, |v| v * 1e-6)
    };
    let mut facts = Vec::new();
    for (name, label, floor, reach, front_only, bound, shear) in [
        (
            "elbow fat pads",
            pads_id,
            humerus_id,
            PAD_REACH,
            false,
            true,
            PAD_SHEAR_MODULUS * scale,
        ),
        (
            "cubital fossa fat",
            fat_id,
            brachialis_id,
            FOSSA_REACH,
            true,
            false,
            crate::tissue_soft::FAT_SHEAR_MODULUS,
        ),
    ] {
        let keep = |p: &Vector3<f64>| !front_only || (p - elbow).dot(&front) > 0.0;
        // The fossa's roof is the deep fascia: the skin sleeve's inner face
        // when it is built (else the reach alone bounds it).
        let roof: &[[Vector3<f64>; 3]] = if front_only { fascia } else { &[] };
        let Some((nodes, wedges, inner, outer, areas, depth)) =
            layer_on(&file, label, floor, reach, &keep, roof)
        else {
            continue;
        };
        let layer = match PrismLayer::new(&nodes, wedges, shear, shear * FAT_BULK_RATIO) {
            Ok(layer) => layer,
            Err(_) => continue,
        };
        let attachments: Vec<Attachment> = if bound {
            inner
                .iter()
                .map(|&node| Attachment {
                    node,
                    link: humerus.link,
                    location: nodes[node] - humerus.origin,
                })
                .collect()
        } else {
            Vec::new()
        };
        let bound_count = attachments.len();
        let body = membrane_body::body(nodes.clone(), attachments)?;
        let mut touching: Vec<(usize, f64)> = outer.iter().map(|&n| (n, areas[n])).collect();
        if !bound {
            touching.extend(inner.iter().map(|&n| (n, areas[n])));
        }
        let volume = layer.volume();
        let wedge_count = layer.wedges.len();
        let index = tissue.add_layer_body(body, vec![LayerPart::Prisms(layer)], 0, &touching)?;
        // Each face's nodes on the body they meet, S T1.
        let mut faces_on: Vec<usize> = outer.clone();
        if !bound {
            faces_on.extend(inner.iter().copied());
        }
        let points: Vec<Vector3<f64>> = faces_on.iter().map(|&n| nodes[n]).collect();
        let on = nearest(&points, &bvhs, spacing);
        let mut carriers_on: Vec<usize> = on.iter().flatten().copied().collect();
        carriers_on.sort_unstable();
        carriers_on.dedup();
        let mut sliding = Vec::new();
        for carrier in carriers_on {
            let list: Vec<(usize, f64)> = faces_on
                .iter()
                .zip(&on)
                .filter(|(_, o)| **o == Some(carrier))
                .map(|(&n, _)| (n, areas[n]))
                .collect();
            let paired = tissue.add_slide(
                index,
                carrier,
                &list,
                InterfaceLaw::Sliding(FAT_ON_FASCIA),
                spacing,
            )?;
            sliding.push((carrier, paired));
        }
        facts.push(PadFacts {
            name: name.into(),
            body: index,
            nodes: nodes.len(),
            wedges: wedge_count,
            volume,
            label_volume: label_volume(if bound { "elbow_fat_pads" } else { "elbow_fat" }),
            bound: bound_count,
            sliding,
            touching: touching.len(),
            depth,
        });
    }
    Ok(facts)
}
