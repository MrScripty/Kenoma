//! The elbow's fat pads and the cubital fossa's fat as fat solids on cubes
//! of their own (soft-tissue rounds ST2 and ST4; R25a sections 3.3–3.4,
//! R39a 2.2–2.3, R47a section 3), staged by
//! [`crate::tissue_soft::SoftParts::pads`].
//!
//! Both are built from the labelled volume's own voxels of each label
//! (`models/arm/volume/elbow-fat-voxels.json`, written from the volume by
//! `tools/research/st4/elbow_fat_voxels.py`; read when the part is on): the
//! label's closed body, gathered on cubes of [`PAD_CUBE`] (a cube is
//! filled when at least half its voxels are the label), each cube two
//! wedges ([`biomech::tissue::prism`]). ST2 grew the pads as layers offset
//! from one face, which filled the bony fossae (1.99 cm³ against
//! `yang2024`'s 1.98) and lost the parts lying on the bone round them; the
//! closed body keeps those parts (R47a 3.2).
//!
//! - **The three fat pads** (`elbow_fat_pads`, the volume's near-bone rule
//!   within 9.6 mm of the humerus, `yamamoto2026`): nodes within half a
//!   cube of the humerus are bound to it (the fossa floor and the bone
//!   round it); the other surface nodes slide on the body they meet
//!   (triceps behind, brachialis in front) by S T1 (R14i's loose-tissue
//!   constants: capsule and loose areolar tissue, not a synovial wall,
//!   `yamamoto2026`; R39a 2.2), and are kept out of the bones. Law:
//!   neo-Hookean, μ [`PAD_SHEAR_MODULUS`] (analogue: the arm's own fat),
//!   bulk 500 μ.
//! - **The cubital fossa's fat** (the `elbow_fat` label, which the volume
//!   fills inside the deep fascia's envelope at the elbow's levels): only
//!   its part in front of the epicondylar plane (the plane through the
//!   epicondyles' midpoint holding their axis and the vertical of the
//!   atlas pose), the fossa under the fascia, as R25b M3 contoured it; the
//!   posterior part round the olecranon is left to the subcutaneous layer.
//!   Its surface nodes slide on the bodies they meet by S T1 (R25a 3.3) and
//!   are kept out of the bones.
//!
//! Volumes are outputs, checked against R25b M3's nine donors (T-F6): pads
//! 3.23 ± 0.65 cm³; fossa fat 2.9 ± 1.3 (4 mm envelope) to 4.1 ± 1.5 cm³
//! (12 mm), measured on the model's voxels by M3's own rule
//! (`tools/research/st4/m3_on_model.py`).

use std::collections::HashMap;

use biomech::geometry::bvh::Bvh;
use biomech::tissue::attached::Attachment;
use biomech::tissue::coupled::{CoupledError, CoupledTissue};
use biomech::tissue::interface::InterfaceLaw;
use biomech::tissue::layer::LayerPart;
use biomech::tissue::membrane_body;
use biomech::tissue::prism::{PrismLayer, FAT_BULK_RATIO};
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
/// The cubes' edge, metres: 2 mm (judged: F0's per-body cube edge, R25a's
/// 2–3 mm refinement; two of the volume's 1 mm voxels).
pub const PAD_CUBE: f64 = 0.002;
/// The share of a cube's voxels that must be the label for it to be
/// filled (half: the cubes' volume follows the label's on average).
pub const FILLED_SHARE: f64 = 0.5;

/// `models/arm/volume/elbow-fat-voxels.json`.
#[derive(Deserialize)]
struct VoxelFile {
    origin_mm: [f64; 3],
    voxel_mm: f64,
    epicondyles_mm: Epicondyles,
    labels: HashMap<String, VoxelLabel>,
}

#[derive(Deserialize)]
struct Epicondyles {
    medial: [f64; 3],
    lateral: [f64; 3],
}

#[derive(Deserialize)]
struct VoxelLabel {
    volume_cm3: f64,
    voxels: Vec<[i64; 3]>,
}

/// A fat body as built.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PadFacts {
    pub name: String,
    pub body: usize,
    pub nodes: usize,
    pub wedges: usize,
    pub cubes: usize,
    /// Built volume, cubic metres.
    pub volume: f64,
    /// The volume's label (whole), cubic metres.
    pub label_volume: f64,
    pub bound: usize,
    pub sliding: Vec<(usize, usize)>,
    pub touching: usize,
    /// Built volume from 10 mm below to 45 mm above the epicondylar level,
    /// where R25b M3 contoured the donors' pads, cubic metres (the pads only).
    pub in_m3_levels: Option<f64>,
}

/// A position in the atlas frame (mm; x to the subject's left, y back, z
/// up) in the model's world frame (m; x forward, y up, z to the right), as
/// `arm_volume` writes its surfaces.
fn atlas_to_world(p: [f64; 3]) -> Vector3<f64> {
    Vector3::new(-p[1] * 1e-3, p[2] * 1e-3, -p[0] * 1e-3)
}

/// A body of cubes: its nodes (world frame), its wedges, and its surface
/// nodes with the area each stands for.
pub(crate) struct CubeBody {
    pub nodes: Vec<Vector3<f64>>,
    pub wedges: Vec<[usize; 6]>,
    pub surface: Vec<(usize, f64)>,
    pub cubes: usize,
    /// Each cube's centre height in the atlas frame (mm; the arm hangs
    /// along atlas z in the atlas pose).
    pub heights: Vec<f64>,
}

impl CubeBody {
    /// The volume of the cubes whose centres lie between `low` and `high`
    /// (atlas z, mm), cubic metres.
    pub fn volume_between(&self, low: f64, high: f64) -> f64 {
        let cube = self.wedges.first().map_or(0.0, |_| (PAD_CUBE).powi(3));
        self.heights
            .iter()
            .filter(|z| (low..=high).contains(*z))
            .count() as f64
            * cube
    }
}

/// The cubes of `factor` voxels on a side (aligned to the volume's grid)
/// at least [`FILLED_SHARE`] of whose voxels are in `voxels`, and where
/// `keep` holds at the cube's centre (atlas mm), as a body of wedges.
pub(crate) fn cube_body(
    voxels: &[[i64; 3]],
    origin: [f64; 3],
    voxel: f64,
    factor: i64,
    keep: &dyn Fn([f64; 3]) -> bool,
) -> CubeBody {
    let mut counts: HashMap<[i64; 3], usize> = HashMap::new();
    for v in voxels {
        *counts.entry(v.map(|c| c.div_euclid(factor))).or_default() += 1;
    }
    let needed = (FILLED_SHARE * (factor * factor * factor) as f64).ceil() as usize;
    let edge = voxel * factor as f64;
    let corner_mm = |c: [i64; 3]| -> [f64; 3] {
        [
            origin[0] + c[0] as f64 * edge,
            origin[1] + c[1] as f64 * edge,
            origin[2] + c[2] as f64 * edge,
        ]
    };
    let mut filled: Vec<[i64; 3]> = counts
        .into_iter()
        .filter(|&(c, n)| {
            let low = corner_mm(c);
            n >= needed && keep(low.map(|v| v + 0.5 * edge))
        })
        .map(|(c, _)| c)
        .collect();
    filled.sort_unstable();
    let set: std::collections::HashSet<[i64; 3]> = filled.iter().copied().collect();
    let mut index: HashMap<[i64; 3], usize> = HashMap::new();
    let mut nodes = Vec::new();
    let mut node = |c: [i64; 3], nodes: &mut Vec<Vector3<f64>>| -> usize {
        *index.entry(c).or_insert_with(|| {
            nodes.push(atlas_to_world(corner_mm(c)));
            nodes.len() - 1
        })
    };
    let mut wedges = Vec::with_capacity(2 * filled.len());
    let mut area: HashMap<usize, f64> = HashMap::new();
    let face_area = (edge * 1e-3) * (edge * 1e-3);
    for &c in &filled {
        let at = |dx: i64, dy: i64, dz: i64| [c[0] + dx, c[1] + dy, c[2] + dz];
        let n: Vec<usize> = [
            at(0, 0, 0),
            at(1, 0, 0),
            at(1, 1, 0),
            at(0, 1, 0),
            at(0, 0, 1),
            at(1, 0, 1),
            at(1, 1, 1),
            at(0, 1, 1),
        ]
        .into_iter()
        .map(|p| node(p, &mut nodes))
        .collect();
        // Two wedges, the bottom square cut along a diagonal and turned
        // anticlockwise seen from above (the atlas-to-world map is a
        // rotation, so the turn is kept).
        wedges.push([n[0], n[1], n[2], n[4], n[5], n[6]]);
        wedges.push([n[0], n[2], n[3], n[4], n[6], n[7]]);
        // Faces with no filled neighbour are the body's surface.
        for (axis, corners) in [
            ([-1, 0, 0], [0, 3, 7, 4]),
            ([1, 0, 0], [1, 2, 6, 5]),
            ([0, -1, 0], [0, 1, 5, 4]),
            ([0, 1, 0], [3, 2, 6, 7]),
            ([0, 0, -1], [0, 1, 2, 3]),
            ([0, 0, 1], [4, 5, 6, 7]),
        ] {
            if !set.contains(&at(axis[0], axis[1], axis[2])) {
                for k in corners {
                    *area.entry(n[k]).or_default() += 0.25 * face_area;
                }
            }
        }
    }
    let mut surface: Vec<(usize, f64)> = area.into_iter().collect();
    surface.sort_unstable_by_key(|&(n, _)| n);
    let heights = filled
        .iter()
        .map(|&c| corner_mm(c)[2] + 0.5 * edge)
        .collect();
    CubeBody {
        nodes,
        wedges,
        surface,
        cubes: filled.len(),
        heights,
    }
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

/// Whether a point (atlas mm) lies in front of the epicondylar plane: the
/// plane through the epicondyles' midpoint holding their axis and the
/// vertical (atlas z), the front being away from atlas +y (the back).
pub(crate) fn in_front(epicondyles: ([f64; 3], [f64; 3])) -> impl Fn([f64; 3]) -> bool {
    let (medial, lateral) = epicondyles;
    let mid = [
        0.5 * (medial[0] + lateral[0]),
        0.5 * (medial[1] + lateral[1]),
    ];
    let (ax, ay) = (lateral[0] - medial[0], lateral[1] - medial[1]);
    let length = ax.hypot(ay).max(1e-9);
    let (lx, ly) = (ax / length, ay / length);
    // Horizontal and square to the axis, toward the back.
    let (mut px, mut py) = (-ly, lx);
    if py < 0.0 {
        px = -px;
        py = -py;
    }
    move |p: [f64; 3]| (p[0] - mid[0]) * px + (p[1] - mid[1]) * py < 0.0
}

/// The fat bodies as built from the label voxels file.
pub(crate) struct BuiltFat {
    pub pads: CubeBody,
    pub fossa: CubeBody,
    /// The labels' whole volumes, cubic metres.
    pub pads_label: f64,
    pub fossa_label: f64,
    /// The epicondylar level (the epicondyles' mean height), atlas mm.
    pub epicondylar_level: f64,
}

/// The fat bodies' cubes from the label voxels file, without the arm, or
/// `None` when the file is missing or unreadable.
pub(crate) fn built_fat() -> Option<BuiltFat> {
    let (pads, fossa, pads_label, fossa_label) = built_cubes()?;
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/arm/volume/elbow-fat-voxels.json"
    );
    let file: VoxelFile = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    Some(BuiltFat {
        pads,
        fossa,
        pads_label,
        fossa_label,
        epicondylar_level: 0.5 * (file.epicondyles_mm.medial[2] + file.epicondyles_mm.lateral[2]),
    })
}

/// The fat bodies' cubes from the label voxels file: (pads, fossa fat and
/// the two labels' whole volumes), or `None` when the file is missing or
/// unreadable.
fn built_cubes() -> Option<(CubeBody, CubeBody, f64, f64)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/arm/volume/elbow-fat-voxels.json"
    );
    let text = std::fs::read_to_string(path).ok()?;
    let file: VoxelFile = serde_json::from_str(&text).ok()?;
    let factor = (PAD_CUBE * 1e3 / file.voxel_mm).round().max(1.0) as i64;
    let pads = file.labels.get("elbow_fat_pads")?;
    let fossa = file.labels.get("elbow_fat")?;
    let front = in_front((file.epicondyles_mm.medial, file.epicondyles_mm.lateral));
    Some((
        cube_body(&pads.voxels, file.origin_mm, file.voxel_mm, factor, &|_| {
            true
        }),
        cube_body(&fossa.voxels, file.origin_mm, file.voxel_mm, factor, &front),
        pads.volume_cm3 * 1e-6,
        fossa.volume_cm3 * 1e-6,
    ))
}

/// Adds the pads and the fossa fat to `tissue`, round `carriers` (the
/// bodies in the atlas pose), held to them within `spacing`; `scale` times
/// the pads' modulus (the sensitivity cases).
pub(crate) fn add_pads(
    tissue: &mut CoupledTissue,
    arm: &Arm,
    bones: &[TissueBoneDefinition],
    carriers: &[Carrier<'_>],
    spacing: f64,
    scale: f64,
) -> Result<Vec<PadFacts>, CoupledError> {
    let Some(BuiltFat {
        pads,
        fossa,
        pads_label,
        fossa_label,
        epicondylar_level,
    }) = built_fat()
    else {
        return Ok(Vec::new());
    };
    let Some(humerus) = bone(arm, bones, "humerus") else {
        return Ok(Vec::new());
    };
    let bvhs: Vec<(usize, Bvh)> = carriers
        .iter()
        .filter_map(|c| Bvh::build(&c.mesh).ok().map(|bvh| (c.index, bvh)))
        .collect();
    let mut facts = Vec::new();
    for (name, cubes, label_volume, bound, shear) in [
        (
            "elbow fat pads",
            pads,
            pads_label,
            true,
            PAD_SHEAR_MODULUS * scale,
        ),
        (
            "cubital fossa fat",
            fossa,
            fossa_label,
            false,
            crate::tissue_soft::FAT_SHEAR_MODULUS,
        ),
    ] {
        if cubes.wedges.is_empty() {
            continue;
        }
        let layer = match PrismLayer::new(
            &cubes.nodes,
            cubes.wedges.clone(),
            shear,
            shear * FAT_BULK_RATIO,
        ) {
            Ok(layer) => layer,
            Err(_) => continue,
        };
        // The pads' nodes on the humerus (within half a cube) are bound.
        let on_humerus: Vec<bool> = cubes
            .nodes
            .iter()
            .map(|p| {
                bound
                    && humerus
                        .bvh
                        .closest_point_within(p, 0.5 * PAD_CUBE)
                        .is_some()
            })
            .collect();
        let attachments: Vec<Attachment> = cubes
            .nodes
            .iter()
            .enumerate()
            .filter(|(n, _)| on_humerus[*n])
            .map(|(node, p)| Attachment {
                node,
                link: humerus.link,
                location: p - humerus.origin,
            })
            .collect();
        let bound_count = attachments.len();
        let body = membrane_body::body(cubes.nodes.clone(), attachments)?;
        let touching: Vec<(usize, f64)> = cubes
            .surface
            .iter()
            .copied()
            .filter(|(n, _)| !on_humerus[*n])
            .collect();
        let volume = layer.volume();
        let wedge_count = layer.wedges.len();
        let index = tissue.add_layer_body(body, vec![LayerPart::Prisms(layer)], 0, &touching)?;
        // Each free surface node on the body it meets, S T1.
        let points: Vec<Vector3<f64>> = touching.iter().map(|&(n, _)| cubes.nodes[n]).collect();
        let on = nearest(&points, &bvhs, spacing);
        let mut carriers_on: Vec<usize> = on.iter().flatten().copied().collect();
        carriers_on.sort_unstable();
        carriers_on.dedup();
        let mut sliding = Vec::new();
        for carrier in carriers_on {
            let list: Vec<(usize, f64)> = touching
                .iter()
                .zip(&on)
                .filter(|(_, o)| **o == Some(carrier))
                .map(|(&pair, _)| pair)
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
            nodes: cubes.nodes.len(),
            wedges: wedge_count,
            cubes: cubes.cubes,
            volume,
            label_volume,
            bound: bound_count,
            sliding,
            touching: touching.len(),
            in_m3_levels: bound
                .then(|| cubes.volume_between(epicondylar_level - 10.0, epicondylar_level + 45.0)),
        });
    }
    Ok(facts)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_cube_body_has_the_cubes_volume_and_a_closed_surface() {
        // A 2 × 1 × 1 block of 2 mm cubes from 1 mm voxels, one cube with
        // only three of its eight voxels (left out).
        let mut voxels = Vec::new();
        for i in 0..4 {
            for j in 0..2 {
                for k in 0..2 {
                    voxels.push([i, j, k]);
                }
            }
        }
        voxels.extend([[4, 0, 0], [4, 1, 0], [5, 0, 0]]);
        let body = cube_body(&voxels, [0.0; 3], 1.0, 2, &|_| true);
        assert_eq!(body.cubes, 2);
        assert_eq!(body.wedges.len(), 4);
        assert_eq!(body.nodes.len(), 12);
        let layer = PrismLayer::new(&body.nodes, body.wedges.clone(), 1.0, 500.0).unwrap();
        assert!((layer.volume() - 2.0 * 8e-9).abs() < 1e-15);
        // Every node is on the surface; the surface's area is the block's
        // (2 × (4×2 + 4×2 + 2×2) mm²).
        assert_eq!(body.surface.len(), 12);
        let area: f64 = body.surface.iter().map(|(_, a)| a).sum();
        assert!((area - 40e-6).abs() < 1e-12, "{area}");
        // The front test of the epicondylar plane.
        let front = in_front(([10.0, 0.0, 0.0], [-10.0, 0.0, 0.0]));
        assert!(front([0.0, -5.0, 0.0]));
        assert!(!front([0.0, 5.0, 0.0]));
    }

    #[test]
    fn the_pads_and_fossa_fat_are_built_from_the_volumes_labels() {
        let Some(BuiltFat {
            pads,
            fossa,
            pads_label,
            fossa_label,
            ..
        }) = built_fat()
        else {
            panic!("models/arm/volume/elbow-fat-voxels.json is missing");
        };
        let volume = |b: &CubeBody| {
            PrismLayer::new(&b.nodes, b.wedges.clone(), 1.0, 500.0)
                .unwrap()
                .volume()
        };
        let (vp, vf) = (volume(&pads), volume(&fossa));
        println!(
            "pads {} cubes, {:.3} cm³ (label {:.3}); fossa fat in front of the epicondylar plane {} cubes, \
             {:.3} cm³ (whole label {:.3})",
            pads.cubes,
            vp * 1e6,
            pads_label * 1e6,
            fossa.cubes,
            vf * 1e6,
            fossa_label * 1e6
        );
        // The cubes hold the label's volume within a tenth (a 2 mm cube's
        // shell on a body a few cubes thick).
        assert!(
            (vp / pads_label - 1.0).abs() < 0.1,
            "{vp} against {pads_label}"
        );
        assert!(vf < fossa_label);
    }

    /// T-F6, the pads (R25b M3, nine cadaver arms, 4 F / 5 M: 3.23 ±
    /// 0.65 cm³; sexes equal 3.24), like for like in where M3 looked: M3
    /// contoured the pads from 10 mm below to 45 mm above the epicondylar
    /// level (`tools/research/r25b/ct/m3_fat_volumes.py`, levels positive
    /// proximal). The built pads' whole volume (3.42 cm³) matches the
    /// donors', but half of it lies more than 10 mm below the epicondylar
    /// level, where no donor's pad was found; counting it would be a pass
    /// resting on the volume rule's placement (the label's levels 0.92–1.12
    /// of the humerus), so the test counts the pads in M3's levels only.
    /// M3's whole rule on the model's voxels (`tools/research/st4/
    /// m3_on_model.py`) reads 0.85 cm³ of the built pads.
    #[test]
    fn the_built_pads_hold_the_nine_donors_volume_in_m3s_levels() {
        let fat = built_fat().unwrap();
        let level = fat.epicondylar_level;
        let whole = fat.pads.volume_between(f64::NEG_INFINITY, f64::INFINITY) * 1e6;
        let within = fat.pads.volume_between(level - 10.0, level + 45.0) * 1e6;
        println!(
            "pads {whole:.2} cm³ built, {within:.2} cm³ from 10 mm below to 45 mm above the epicondylar level"
        );
        assert!(
            (within - 3.23).abs() <= 0.65,
            "pads {within:.2} cm³ in M3's levels against 3.23 ± 0.65 (built {whole:.2})"
        );
    }
}
