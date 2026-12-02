//! Own-mesh stage 3: the measured mean humerus, ulna and radius in place of
//! the atlas's, staged (`variants.toml`, variant `mean-bones`), and every
//! other atlas surface and point carried onto them.
//!
//! `bone_shape`'s `atlas_map` binary built, from the nine MULTIS donors,
//! the mean form of each bone with the sexes weighted equally and at the
//! donors' own size, placed it where the atlas arm has the bone (the
//! humerus by its ISB frame, so the shoulder's centre stays; the ulna and
//! radius by the donors' own placements at the atlas's elbow flexion and
//! forearm rotation), and fitted each atlas bone onto it
//! (`models/imaging/multis-invitro/shape/stage3/`). That fit gives every
//! point of the atlas bone its place on the mean bone.
//!
//! This module carries everything else through it:
//!
//! - the three bones' surfaces are the placed mean bones;
//! - the bones of the thorax (clavicle, scapula, sternum, ribs) stay where
//!   they are, and the bones of the hand move rigidly with the radius's
//!   distal end (`atlas_map.json`, `hand`);
//! - every other surface (muscles, retinacula, vessels drawn as surfaces)
//!   moves point by point by a blend of the bones' moves: each bone's move
//!   at the point of it nearest, weighted by `1 / (d² + ε²)²` of the
//!   distance `d` to that bone (constructed: a point on a bone moves with
//!   it, so an attachment found by contact with the atlas bone is found at
//!   the corresponding place on the mean bone);
//! - the atlas's surface landmarks move with the same blend; a landmark
//!   inside a bone (a fitted sphere's centre) is carried by the similarity
//!   that best maps the bone's correspondence round it, and the sphere's
//!   radius scales with it;
//! - a muscle's volume, which sets its strength, stays the atlas's
//!   (`Atlas::mesh_as_drawn` is not carried): the bones' size does not set
//!   the muscles'.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use bone_shape::procrustes::local_similarity;
use nalgebra::{Matrix3, Vector3};
use serde::Deserialize;

use crate::BuildError;

/// `[bone_geometry]`: which bones the model is built on.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoneGeometrySpec {
    /// `"atlas"` or `"multis-mean"`.
    pub source: String,
    /// The directory of the mean bones and the map, from the repository root.
    pub directory: String,
    pub note: String,
    /// Own-mesh stage 8: the humeral head's sphere (the shoulder's joint
    /// centre and the head's radius) re-fitted on the mean humerus by the
    /// head frame's rule (`crate::sites::HeadFrame`), in place of the
    /// atlas's sphere carried by the map's local similarity.
    #[serde(default)]
    pub refit_head: bool,
}

/// The atlas files of the three bones and the stage-3 files of each.
const BONES: [(&str, &str); 3] = [
    ("humerus", "FJ3368"),
    ("ulna", "FJ3391"),
    ("radius", "FJ3349"),
];

/// ε of the blend's weights, m (constructed: a point within a millimetre
/// of a bone moves essentially with it).
const BLEND_SOFTENING: f64 = 1e-3;
/// A fitted sphere's centre is carried by the correspondence within its
/// radius and this margin, m (the stage-3 tool's rule).
const CENTRE_MARGIN: f64 = 3e-3;
/// The elbow's fit windows scale with the humerus map's local size within
/// this distance of the elbow's centre, m (constructed: the trochlea and the
/// capitellum).
const ELBOW_WINDOW_REACH: f64 = 25e-3;

fn atlas_error(message: impl Into<String>) -> BuildError {
    BuildError::Atlas(format!("mean bones: {}", message.into()))
}

/// One atlas bone's map onto its mean bone, world frame, metres.
struct BoneMap {
    tree: Bvh,
    template: TriangleMesh,
    /// Where each template vertex goes.
    mapped: Vec<Vector3<f64>>,
}

impl BoneMap {
    /// The move of the bone's nearest point to `x`, and the distance.
    fn nearest_move(&self, x: &Vector3<f64>) -> (f64, Vector3<f64>) {
        let found = self.tree.closest_point(x);
        let t = self.template.triangles()[found.triangle];
        let mut moved = Vector3::zeros();
        for (k, &corner) in t.iter().enumerate() {
            let i = corner as usize;
            moved += found.barycentric[k] * (self.mapped[i] - self.template.vertices()[i]);
        }
        (found.distance, moved)
    }
}

/// Which bones the map leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Own-mesh stage 3: the MULTIS mean bones (variant `mean-bones`).
    Mean,
    /// Joint round J28: the atlas's bones with the ulna's shaft turned to
    /// the measured angle (`crate::ulna_shape`, variant `measured-ulna`).
    Reshaped,
}

impl Kind {
    /// The bones' name in the build report.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Mean => "the mean bones",
            Kind::Reshaped => "the reshaped ulna",
        }
    }

    /// The variant that builds them.
    pub fn variant(self) -> &'static str {
        match self {
            Kind::Mean => "mean-bones",
            Kind::Reshaped => "measured-ulna",
        }
    }
}

/// The mean bones and the map of the atlas onto them.
pub struct MeanBones {
    /// Which bones these are.
    pub kind: Kind,
    /// The placed mean bones by atlas file.
    meshes: BTreeMap<String, TriangleMesh>,
    maps: Vec<(String, BoneMap)>,
    /// Bones that do not move (the thorax).
    fixed: Option<Bvh>,
    fixed_files: BTreeSet<String>,
    /// The hand's bones and their rigid motion.
    hand: Option<Bvh>,
    hand_files: BTreeSet<String>,
    hand_rotation: Matrix3<f64>,
    hand_translation: Vector3<f64>,
    /// What the report says about the bones.
    pub notes: Vec<String>,
    /// Own-mesh stage 4a: where the fits re-run on the mean bones are
    /// committed, from the repository root (`<directory>/fits`); none for
    /// the reshaped ulna, whose contact files are carried exactly (the
    /// joints they describe move rigidly).
    refits: Option<String>,
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, BuildError> {
    std::fs::read(path).map_err(|source| BuildError::Read {
        path: path.to_path_buf(),
        source,
    })
}

fn column(ply: &bone_shape::ply::Ply, names: [&str; 3]) -> Result<Vec<Vector3<f64>>, BuildError> {
    let get = |name: &str| {
        ply.column(name)
            .ok_or_else(|| atlas_error(format!("a map has no column `{name}`")))
    };
    let (x, y, z) = (get(names[0])?, get(names[1])?, get(names[2])?);
    Ok(x.iter()
        .zip(&y)
        .zip(&z)
        .map(|((a, b), c)| Vector3::new(f64::from(*a), f64::from(*b), f64::from(*c)) * 1e-3)
        .collect())
}

fn frame(value: &serde_json::Value) -> Result<(Matrix3<f64>, Vector3<f64>), BuildError> {
    let entry = |i: usize, j: usize| {
        value
            .get(i)
            .and_then(|row| row.get(j))
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| atlas_error("a placement is not a 4 x 4 matrix"))
    };
    let mut r = Matrix3::zeros();
    let mut t = Vector3::zeros();
    for i in 0..3 {
        for j in 0..3 {
            r[(i, j)] = entry(i, j)?;
        }
        t[i] = entry(i, 3)? * 1e-3;
    }
    Ok((r, t))
}

/// One surface made of several (for the anchors' nearest-point search).
fn merged(meshes: &[TriangleMesh]) -> Result<Option<Bvh>, BuildError> {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for mesh in meshes {
        let base = u32::try_from(vertices.len()).map_err(|_| atlas_error("too many vertices"))?;
        vertices.extend_from_slice(mesh.vertices());
        triangles.extend(mesh.triangles().iter().map(|t| t.map(|i| i + base)));
    }
    if triangles.is_empty() {
        return Ok(None);
    }
    let mesh = TriangleMesh::new(vertices, triangles)
        .map_err(|error| atlas_error(format!("anchors: {error}")))?;
    Ok(Some(Bvh::build(&mesh).map_err(|error| {
        atlas_error(format!("anchors: {error}"))
    })?))
}

impl MeanBones {
    /// Reads the stage-3 files in `directory` (from `root`). `fixed` and
    /// `hand` are the atlas surfaces of the thorax's and the hand's bones
    /// as the builder places them before the map (the hand seated).
    pub fn read(
        root: &Path,
        directory: &str,
        fixed: Vec<(String, TriangleMesh)>,
        hand: Vec<(String, TriangleMesh)>,
    ) -> Result<Self, BuildError> {
        let dir = root.join(directory);
        let path = dir.join("atlas_map.json");
        let summary: serde_json::Value = serde_json::from_slice(&read_bytes(&path)?)
            .map_err(|source| BuildError::Json { path, source })?;
        let mut meshes = BTreeMap::new();
        let mut maps = Vec::new();
        let mut notes = Vec::new();
        for (bone, file) in BONES {
            let entry = &summary["bones"][bone];
            let (r, t) = frame(&entry["placement_world_mm"])?;
            let mean = bone_shape::ply::read(&read_bytes(&dir.join(format!("{bone}_mean.ply")))?)
                .map_err(|error| atlas_error(format!("{bone}_mean.ply: {error}")))?;
            let placed = mean
                .mesh
                .transformed(&(r * 1e-3), &t)
                .map_err(|error| atlas_error(format!("{bone}: {error}")))?;
            let map =
                bone_shape::ply::read(&read_bytes(&dir.join(format!("{bone}_atlas_map.ply")))?)
                    .map_err(|error| atlas_error(format!("{bone}_atlas_map.ply: {error}")))?;
            let template = TriangleMesh::new(
                column(&map, ["x", "y", "z"])?,
                map.mesh.triangles().to_vec(),
            )
            .map_err(|error| atlas_error(format!("{bone} map: {error}")))?;
            let mapped = column(&map, ["mx", "my", "mz"])?;
            let tree = Bvh::build(&template)
                .map_err(|error| atlas_error(format!("{bone} map: {error}")))?;
            let fit = &entry["atlas_fit"]["both_ways"];
            notes.push(format!(
                "Own-mesh stage 3: the {bone} is the MULTIS mean ({} vertices; nine donors, 4 F and 5 M, \
                 the sexes weighted equally, at their own mean size), placed where the atlas has its \
                 {bone} ({file}); the atlas {bone} maps onto it with a mean residual of {:.3} mm (95th \
                 percentile {:.3} mm).",
                placed.vertices().len(),
                fit["mean"].as_f64().unwrap_or(f64::NAN),
                fit["p95"].as_f64().unwrap_or(f64::NAN),
            ));
            meshes.insert(file.to_string(), placed);
            maps.push((
                file.to_string(),
                BoneMap {
                    tree,
                    template,
                    mapped,
                },
            ));
        }
        let (hand_rotation, hand_translation) = frame(&summary["hand"]["motion_world_mm"])?;
        notes.push(format!(
            "Own-mesh stage 3: the hand's bones move rigidly with the radius's distal end (residual {:.2} mm rms over the radius's distal 20 mm); the thorax's bones stay; every other \
             atlas surface and landmark is carried by the bones' blended moves (crate::mean_bones).",
            summary["hand"]["residual_mm"]["rms"]
                .as_f64()
                .unwrap_or(f64::NAN)
        ));
        let fixed_files = fixed.iter().map(|(f, _)| f.clone()).collect();
        let hand_files = hand.iter().map(|(f, _)| f.clone()).collect();
        let fixed = merged(&fixed.into_iter().map(|(_, m)| m).collect::<Vec<_>>())?;
        let hand = merged(&hand.into_iter().map(|(_, m)| m).collect::<Vec<_>>())?;
        Ok(Self {
            kind: Kind::Mean,
            refits: Some(format!("{directory}/fits")),
            meshes,
            maps,
            fixed,
            fixed_files,
            hand,
            hand_files,
            hand_rotation,
            hand_translation,
            notes,
        })
    }

    /// Bones given as maps of their atlas surfaces (joint round J28): for
    /// each of the three atlas files, its surface as the builder has it
    /// (`template`) and where each vertex goes (`mapped`); the hand's bones
    /// move by `hand_motion` (`R x + t`); the thorax's (`fixed`) stay.
    pub fn from_maps(
        kind: Kind,
        bones: Vec<(String, TriangleMesh, Vec<Vector3<f64>>)>,
        fixed: Vec<(String, TriangleMesh)>,
        hand: Vec<(String, TriangleMesh)>,
        hand_motion: (Matrix3<f64>, Vector3<f64>),
        notes: Vec<String>,
    ) -> Result<Self, BuildError> {
        let mut meshes = BTreeMap::new();
        let mut maps = Vec::new();
        for (file, template, mapped) in bones {
            if mapped.len() != template.vertices().len() {
                return Err(atlas_error(format!("{file}: the map has the wrong length")));
            }
            let placed = TriangleMesh::new(mapped.clone(), template.triangles().to_vec())
                .map_err(|error| atlas_error(format!("{file}: {error}")))?;
            let tree =
                Bvh::build(&template).map_err(|error| atlas_error(format!("{file}: {error}")))?;
            meshes.insert(file.clone(), placed);
            maps.push((
                file,
                BoneMap {
                    tree,
                    template,
                    mapped,
                },
            ));
        }
        let fixed_files = fixed.iter().map(|(f, _)| f.clone()).collect();
        let hand_files = hand.iter().map(|(f, _)| f.clone()).collect();
        let fixed = merged(&fixed.into_iter().map(|(_, m)| m).collect::<Vec<_>>())?;
        let hand = merged(&hand.into_iter().map(|(_, m)| m).collect::<Vec<_>>())?;
        Ok(Self {
            kind,
            refits: None,
            meshes,
            maps,
            fixed,
            fixed_files,
            hand,
            hand_files,
            hand_rotation: hand_motion.0,
            hand_translation: hand_motion.1,
            notes,
        })
    }

    /// The hand's rigid motion applied to `x`.
    pub fn hand_point(&self, x: &Vector3<f64>) -> Vector3<f64> {
        self.hand_rotation * x + self.hand_translation
    }

    /// The hand's rigid motion: rotation and translation (m).
    pub fn hand_motion(&self) -> (Matrix3<f64>, Vector3<f64>) {
        (self.hand_rotation, self.hand_translation)
    }

    /// Where the blend of the bones' moves takes the point `x` (world, m).
    pub fn place(&self, x: &Vector3<f64>) -> Vector3<f64> {
        let weight = |d: f64| 1.0 / (d * d + BLEND_SOFTENING * BLEND_SOFTENING).powi(2);
        let mut total = 0.0;
        let mut moved = Vector3::zeros();
        for (_, map) in &self.maps {
            let (d, m) = map.nearest_move(x);
            let w = weight(d);
            total += w;
            moved += w * m;
        }
        if let Some(tree) = &self.fixed {
            total += weight(tree.closest_point(x).distance);
        }
        if let Some(tree) = &self.hand {
            let w = weight(tree.closest_point(x).distance);
            total += w;
            moved += w * (self.hand_point(x) - x);
        }
        x + moved / total
    }

    /// The surface of the atlas file `file` (already in the world frame,
    /// the hand seated) carried onto the mean bones: a thorax bone as it is,
    /// a hand bone with the hand, anything else by the blend. (The three
    /// bones themselves are [`Self::replaced`].)
    pub fn carry(&self, file: &str, atlas_mesh: &TriangleMesh) -> Result<TriangleMesh, BuildError> {
        if self.fixed_files.contains(file) {
            return Ok(atlas_mesh.clone());
        }
        let vertices: Vec<Vector3<f64>> = if self.hand_files.contains(file) {
            atlas_mesh
                .vertices()
                .iter()
                .map(|p| self.hand_point(p))
                .collect()
        } else {
            atlas_mesh
                .vertices()
                .iter()
                .map(|p| self.place(p))
                .collect()
        };
        TriangleMesh::new(vertices, atlas_mesh.triangles().to_vec())
            .map_err(|error| atlas_error(format!("{file}: {error}")))
    }

    /// The placed mean bone that replaces the atlas file `file`, if it is
    /// one of the three.
    pub fn replaced(&self, file: &str) -> Option<&TriangleMesh> {
        self.meshes.get(file)
    }

    /// The local change of size of the nearest bone's map about `x`: the
    /// scale of the similarity that best maps its correspondence within
    /// `reach` (m).
    pub fn scale_at(&self, x: &Vector3<f64>, reach: f64) -> Result<f64, BuildError> {
        let (_, map) = self
            .maps
            .iter()
            .map(|(_, map)| (map.tree.closest_point(x).distance, map))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .ok_or_else(|| atlas_error("no bones"))?;
        let s = local_similarity(map.template.vertices(), &map.mapped, x, reach)
            .map_err(|error| atlas_error(format!("a local scale: {error}")))?
            .ok_or_else(|| atlas_error("too few correspondence points for a local scale"))?;
        Ok(s.scale)
    }

    /// A landmark carried onto the mean bones: a point inside a bone (with
    /// `radius`, the radius of the sphere fitted about it, if known) by the
    /// local similarity of the nearest bone's map, which also gives the
    /// sphere's new radius; a point on a bone by the blend.
    pub fn landmark(
        &self,
        x: &Vector3<f64>,
        inside: bool,
        radius: Option<f64>,
    ) -> Result<(Vector3<f64>, Option<f64>), BuildError> {
        if !inside {
            return Ok((self.place(x), radius));
        }
        let (_, map) = self
            .maps
            .iter()
            .map(|(name, map)| (map.tree.closest_point(x).distance, (name, map)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, found)| found)
            .ok_or_else(|| atlas_error("no bones"))?;
        let reach = radius.unwrap_or_else(|| map.tree.closest_point(x).distance) + CENTRE_MARGIN;
        let s = local_similarity(map.template.vertices(), &map.mapped, x, reach)
            .map_err(|error| atlas_error(format!("a centre: {error}")))?
            .ok_or_else(|| atlas_error("too few correspondence points round a centre"))?;
        Ok((s.apply(x), radius.map(|r| r * s.scale)))
    }
}

// ---------------------------------------------------------------------------
// The variant's other model files.

/// The seated elbow's motion of the ulna and the radius (`elbow-seated.json`,
/// `seating`): `x_seated = R x + t` (and `+ slide` for the radius).
struct Seat {
    rotation: Matrix3<f64>,
    translation: Vector3<f64>,
    slide: Vector3<f64>,
    forearm_axis: Vector3<f64>,
}

fn triple(value: &serde_json::Value) -> Result<Vector3<f64>, BuildError> {
    let get = |i: usize| {
        value
            .get(i)
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| atlas_error("a point is not three numbers"))
    };
    Ok(Vector3::new(get(0)?, get(1)?, get(2)?))
}

fn json_triple(v: &Vector3<f64>) -> serde_json::Value {
    serde_json::json!([
        crate::skeleton::round(v.x),
        crate::skeleton::round(v.y),
        crate::skeleton::round(v.z)
    ])
}

fn read_json(path: &Path) -> Result<serde_json::Value, BuildError> {
    serde_json::from_slice(&read_bytes(path)?).map_err(|source| BuildError::Json {
        path: path.to_path_buf(),
        source,
    })
}

fn write_text(path: &Path, text: &str) -> Result<(), BuildError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| BuildError::Write {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    crate::emit(path, text, false)
}

fn write_json(path: &Path, value: &serde_json::Value) -> Result<(), BuildError> {
    let mut text = serde_json::to_string_pretty(value).map_err(BuildError::Serialize)?;
    text.push('\n');
    write_text(path, &text)
}

/// Own-mesh stage 4a: the bones the joint fits are re-run on
/// (`tools/research/ownmesh4/`), in the atlas's axes and millimetres as the
/// atlas files are: the three mean bones (by their atlas file names) and the
/// carried landmarks, as placed (`fit-inputs/world`, unseated: the fits apply
/// the seated elbow themselves) and pulled back by the hand's rigid move
/// (`fit-inputs/hand`: the frame in which the carpal seat is solved, since
/// the builder seats the atlas carpus first and then moves it with the hand).
fn write_fit_inputs(
    atlas: &crate::atlas::Atlas,
    bones: &MeanBones,
    out: &Path,
) -> Result<(), BuildError> {
    let (hand_rotation, hand_translation) = bones.hand_motion();
    let to_atlas = crate::atlas::to_world_axes().transpose() * 1e3;
    for (frame, pull) in [("world", false), ("hand", true)] {
        let directory = out.join("fit-inputs").join(frame);
        let to_frame = |x: &Vector3<f64>| {
            let x = if pull {
                hand_rotation.transpose() * (x - hand_translation)
            } else {
                *x
            };
            to_atlas * x
        };
        for (_, file) in BONES {
            let mesh = atlas.mesh(file)?;
            let mut text = match bones.kind {
                Kind::Mean => format!(
                    "# The variant mean-bones' {file} (own-mesh stage 4a fit input, frame `{frame}`), atlas \
                     axes, mm. Written by `cargo run -p arm_builder -- --variants`; do not edit.\n\
                     # Derived from MULTIS (Cleveland Clinic Foundation, simtk.org/projects/multis), CC BY 4.0.\n"
                ),
                Kind::Reshaped => format!(
                    "# The variant measured-ulna's {file} (joint round J28, frame `{frame}`), atlas axes, mm. \
                     Written by `cargo run -p arm_builder -- --variants`; do not edit.\n\
                     # Derived from BodyParts3D (DBCLS), CC BY 4.0.\n"
                ),
            };
            for p in mesh.vertices() {
                let a = to_frame(p);
                text.push_str(&format!("v {:.6} {:.6} {:.6}\n", a.x, a.y, a.z));
            }
            for t in mesh.triangles() {
                text.push_str(&format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1));
            }
            write_text(&directory.join(format!("{file}.obj")), &text)?;
        }
        let mut marks = Vec::new();
        for name in atlas.landmark_names() {
            let a = to_frame(&atlas.landmark(name)?) * 1e-3;
            marks.push(serde_json::json!({"landmark": name, "release4_mesh_m": [a.x, a.y, a.z]}));
        }
        let mut radii = serde_json::Map::new();
        for key in ["humeral_head", "capitellum", "trochlea"] {
            if let Ok(r) = atlas.fitted_radius(key) {
                radii.insert(key.to_string(), serde_json::json!(r * 1e3));
            }
        }
        write_json(
            &directory.join("landmarks.json"),
            &serde_json::json!({
                "note": format!(
                    "The variant {}' landmarks carried onto {}, frame `{frame}`, \
                     atlas axes, m (radii mm).",
                    bones.kind.variant(),
                    bones.kind.name()
                ),
                "landmarks": marks,
                "radii_mm": radii,
            }),
        )?;
    }
    Ok(())
}

/// Own-mesh stage 6: the atlas's landmark file (`models/atlas/bodyparts3d/
/// landmarks.json`) in its own form, each landmark where the variant's
/// bones have it (as placed, unseated: the atlas file's frame), so that the
/// measurements that read the bones' landmarks read the variant's own when
/// its files stand in for the committed ones. A name the builder keeps for
/// one bone only (`most_proximal_point`) is carried for the other by the
/// bones' blended move.
fn write_landmarks(
    atlas: &crate::atlas::Atlas,
    bones: &MeanBones,
    root: &Path,
    out: &Path,
) -> Result<(), BuildError> {
    let mut file = read_json(&root.join("models/atlas/bodyparts3d/landmarks.json"))?;
    let to_world = crate::atlas::to_world_axes();
    let to_atlas = to_world.transpose();
    let kept: Vec<String> = atlas.landmark_names().cloned().collect();
    let mut seen = std::collections::BTreeSet::new();
    for item in file["landmarks"].as_array_mut().into_iter().flatten() {
        let name = item["landmark"].as_str().unwrap_or_default().to_string();
        let raw = to_world * triple(&item["release4_mesh_m"])?;
        let placed = if kept.contains(&name) && seen.insert(name.clone()) {
            let found = atlas.landmark(&name)?;
            // The builder's own landmark is this bone's when the atlas's
            // file gives it near there (a name shared by two bones keeps one).
            if (found - bones.place(&raw)).norm() < 0.02 {
                found
            } else {
                bones.place(&raw)
            }
        } else {
            bones.place(&raw)
        };
        let a = to_atlas * placed;
        // Only the position the model reads changes; the atlas file's other
        // entries (its meshes' readings, fit details) are the atlas's.
        item["release4_mesh_m"] = serde_json::json!([a.x, a.y, a.z]);
    }
    write_json(&out.join("landmarks.json"), &file)
}

#[derive(Clone, Copy)]
enum Bone {
    Humerus,
    Ulna,
    Radius,
}

impl Seat {
    fn read(path: &Path) -> Result<Self, BuildError> {
        let value = read_json(path)?;
        let seating = &value["seating"];
        let mut rotation = Matrix3::zeros();
        for i in 0..3 {
            let row = triple(&seating["ulna"]["rotation"][i])?;
            for j in 0..3 {
                rotation[(i, j)] = row[j];
            }
        }
        Ok(Self {
            rotation,
            translation: triple(&seating["ulna"]["translation"])?,
            slide: triple(&seating["radius_slide"])?,
            forearm_axis: triple(&seating["forearm_axis"])?,
        })
    }

    fn motion(&self, bone: Bone) -> (Matrix3<f64>, Vector3<f64>) {
        match bone {
            Bone::Humerus => (Matrix3::identity(), Vector3::zeros()),
            Bone::Ulna => (self.rotation, self.translation),
            Bone::Radius => (self.rotation, self.translation + self.slide),
        }
    }

    fn unseat(&self, bone: Bone, x: &Vector3<f64>) -> Vector3<f64> {
        let (r, t) = self.motion(bone);
        r.transpose() * (x - t)
    }

    fn seat(&self, bone: Bone, x: &Vector3<f64>) -> Vector3<f64> {
        let (r, t) = self.motion(bone);
        r * x + t
    }
}

/// Writes into `out` the model files that depend on the bones, for the
/// atlas on the mean bones, and returns what the report says of them:
/// the real elbow (`elbow.json`, `elbow-seated.json`, `ligaments.json`,
/// `cartilage.json` and their reports, built again on the mean bones from
/// the committed specifications), the drawn ulna, the nerves' and the deep
/// veins' points carried by the blend, and the seated elbow's contact and
/// membrane files carried from the atlas's seat to the variant's, or, where
/// the mean bones' `fits` directory holds one re-fitted on them (own-mesh
/// stage 4a), that.
pub fn write_variant_files(
    atlas: &crate::atlas::Atlas,
    root: &Path,
    arm_directory: &Path,
    out: &Path,
    definition: &biomech_arm::definition::ArmDefinition,
    frames: &crate::skeleton::Frames,
    committed: (&crate::atlas::Atlas, &crate::skeleton::Frames),
) -> Result<Vec<String>, BuildError> {
    let bones = atlas
        .mean_bones()
        .ok_or_else(|| atlas_error("the variant's atlas is not on the mean bones"))?;
    let refits_name = bones.refits.clone().unwrap_or_default();
    let refits = bones.refits.as_ref().map(|name| root.join(name));
    for name in ["ligament-spec.toml", "cartilage-spec.toml"] {
        let to = out.join(name);
        std::fs::copy(arm_directory.join(name), &to)
            .map_err(|source| BuildError::Write { path: to, source })?;
    }
    // The windows that pick the humerus's joint surfaces were set by eye on
    // the atlas humerus, in millimetres about the elbow's centre; on the
    // mean humerus they are scaled by the map's local size about the
    // trochlea's centre (constructed). The reshaped ulna keeps the atlas
    // humerus, so its windows and crest are the committed ones.
    let spec_path = arm_directory.join("elbow-spec.toml");
    let mut elbow_spec: toml::Value = toml::from_str(&crate::read(&spec_path)?)?;
    let mut notes = Vec::new();
    if bones.kind == Kind::Mean {
        let scale = bones.scale_at(&frames.elbow, ELBOW_WINDOW_REACH)?;
        let fit = elbow_spec
            .get_mut("fit")
            .and_then(toml::Value::as_table_mut)
            .ok_or_else(|| atlas_error("elbow-spec.toml has no [fit]"))?;
        for key in [
            "trochlea_along_mm",
            "trochlea_within_mm",
            "capitellum_along_mm",
            "capitellum_shell_mm",
        ] {
            let scaled = match fit.get(key) {
                Some(toml::Value::Float(x)) => toml::Value::Float(x * scale),
                Some(toml::Value::Array(list)) => toml::Value::Array(
                    list.iter()
                        .map(|v| toml::Value::Float(v.as_float().unwrap_or(f64::NAN) * scale))
                        .collect(),
                ),
                _ => return Err(atlas_error(format!("elbow-spec.toml [fit] has no `{key}`"))),
            };
            fit.insert(key.to_string(), scaled);
        }
        // The mean trochlea's lateral ridge is smoothed away by the averaging:
        // its profile has the medial crest only. The lateral crest is then taken
        // as far lateral of the groove's deepest point as the atlas's lies,
        // scaled (constructed).
        let (committed_atlas, committed_frames) = committed;
        let beyond = crate::elbow::lateral_crest_from_groove(
            committed_atlas,
            arm_directory,
            committed_frames,
        )?;
        fit.insert(
            "lateral_crest_from_groove_mm".to_string(),
            toml::Value::Float(beyond * 1e3 * scale),
        );
        notes.push(format!(
        "elbow.json, elbow-seated.json, ligaments.json, cartilage.json: built again on the mean bones \
         from the committed elbow, ligament and cartilage specifications (their footprints, the \
         cartilage map and the seat follow the bones); the windows that pick the humerus's joint \
         surfaces scaled by the map's local size about the elbow's centre, {scale:.4}, and the \
         trochlea's lateral crest, which the mean's profile does not show, {:.2} mm lateral of its \
         groove (the atlas's {:.2} mm, scaled; constructed).",
        beyond * 1e3 * scale,
        beyond * 1e3
    ));
    } else {
        notes.push(
            "elbow.json, elbow-seated.json, ligaments.json, cartilage.json: built again on the reshaped \
             ulna, the turned radius and the atlas humerus from the committed elbow, ligament and \
             cartilage specifications (their footprints, the cartilage map and the seat follow the \
             bones; the humerus's windows are the committed ones)."
                .to_string(),
        );
    }
    // Own-mesh stage 4a: the values of the elbow's specification that the
    // joint rounds fitted on the atlas (the forearm axis's distal point,
    // joint round 17; the radial play's head, joint rounds 16-17), fitted
    // again on the mean bones by the same rules (`refits/elbow-spec.toml`,
    // `tools/research/ownmesh4/`).
    let overrides = refits.as_ref().map(|r| r.join("elbow-spec.toml"));
    let mut refitted_spec = Vec::new();
    if let Some(overrides) = overrides.filter(|o| o.exists()) {
        let found: toml::Value = toml::from_str(&crate::read(&overrides)?)?;
        merge_spec(&mut elbow_spec, &found, "", &mut refitted_spec)?;
    }
    let text = toml::to_string(&elbow_spec)
        .map_err(|error| atlas_error(format!("elbow-spec.toml: {error}")))?;
    write_text(&out.join("elbow-spec.toml"), &text)?;
    crate::elbow::build(atlas, out, definition, frames, false)?;
    if !refitted_spec.is_empty() {
        notes.insert(
            0,
            format!(
                "elbow-spec.toml: re-fitted on the mean bones (own-mesh stage 4a; {refits_name}/elbow-spec.toml): {}.",
                refitted_spec.join(", ")
            ),
        );
    }

    // The drawn ulna, in the atlas's axes and millimetres.
    let ulna = atlas.mesh(crate::ulna_length::ULNA)?;
    let to_atlas = crate::atlas::to_world_axes().transpose() * 1e3;
    let mut text = String::from(match bones.kind {
        Kind::Mean => {
            "# The right ulna as the variant mean-bones has it: the MULTIS mean ulna (own-mesh stage 3), \
             in the atlas's axes, mm. Written by `cargo run -p arm_builder -- --variants`; do not edit.\n\
             # Derived from MULTIS (Cleveland Clinic Foundation, simtk.org/projects/multis), CC BY 4.0.\n"
        }
        Kind::Reshaped => {
            "# The right ulna as the variant measured-ulna has it: the atlas ulna as built (joint rounds \
             13 and 16), its shaft turned to the measured angle (joint round J28, crate::ulna_shape), in \
             the atlas's axes, mm. Written by `cargo run -p arm_builder -- --variants`; do not edit.\n\
             # Derived from BodyParts3D (DBCLS), CC BY 4.0.\n"
        }
    });
    for p in ulna.vertices() {
        let a = to_atlas * p;
        text.push_str(&format!("v {:.6} {:.6} {:.6}\n", a.x, a.y, a.z));
    }
    for t in ulna.triangles() {
        text.push_str(&format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1));
    }
    write_text(&out.join(crate::ulna_length::DRAWN), &text)?;

    write_fit_inputs(atlas, bones, out)?;
    write_landmarks(atlas, bones, root, out)?;

    // The nerves' stations and wraps.
    let mut nerves = read_json(&arm_directory.join("nerves").join("nerves.json"))?;
    let mut carried = 0usize;
    for line in nerves["lines"].as_array_mut().into_iter().flatten() {
        for list in ["stations", "wraps"] {
            for item in line[list].as_array_mut().into_iter().flatten() {
                for key in ["at", "point"] {
                    if item.get(key).is_some() {
                        let p = triple(&item[key])?;
                        item[key] = json_triple(&bones.place(&p));
                        carried += 1;
                    }
                }
            }
        }
    }
    // Own-mesh stage 6: the nerves placed again on these bones by their
    // own measured rules (`tools/research/ownmesh6/variant_nerves.py`,
    // which reads the carried file for the annotated course), committed
    // beside the mean bones, replace the carried ones.
    write_json(&out.join("nerves").join("nerves-carried.json"), &nerves)?;
    match refits
        .as_ref()
        .map(|r| r.join("nerves.json"))
        .filter(|r| r.exists())
    {
        Some(refit) => {
            write_json(&out.join("nerves").join("nerves.json"), &read_json(&refit)?)?;
            notes.push(format!(
                "nerves/nerves.json: placed again on these bones by each station's own rule (own-mesh \
                 stage 6; {refits_name}/nerves.json, tools/research/ownmesh6/variant_nerves.py); \
                 nerves/nerves-carried.json: {carried} station and wrap points carried by the blend."
            ));
        }
        None => {
            write_json(&out.join("nerves").join("nerves.json"), &nerves)?;
            notes.push(format!(
                "nerves/nerves.json: {carried} station and wrap points carried by the blend (wrap axes \
                 and radii as built on the atlas)."
            ));
        }
    }

    // The deep veins' centrelines (atlas axes, mm).
    let mut veins =
        read_json(&root.join("models/atlas/bodyparts3d/vessels_interim/centrelines.json"))?;
    let to_world = crate::atlas::to_world_axes() * 1e-3;
    let carry_mm = |v: &serde_json::Value| -> Result<serde_json::Value, BuildError> {
        let a = to_atlas * bones.place(&(to_world * triple(v)?));
        Ok(serde_json::json!([
            (a.x * 1e3).round() / 1e3,
            (a.y * 1e3).round() / 1e3,
            (a.z * 1e3).round() / 1e3
        ]))
    };
    let mut carried = 0usize;
    for file in veins["files"]
        .as_object_mut()
        .into_iter()
        .flat_map(|f| f.values_mut())
    {
        for station in file["stations"].as_array_mut().into_iter().flatten() {
            station["point_mm"] = carry_mm(&station["point_mm"])?;
            carried += 1;
        }
        for point in file["points_mm"].as_array_mut().into_iter().flatten() {
            *point = carry_mm(point)?;
            carried += 1;
        }
    }
    write_json(
        &out.join("vessels_interim").join("centrelines.json"),
        &veins,
    )?;
    notes.push(format!(
        "vessels_interim/centrelines.json: {carried} centreline points carried by the blend (diameters \
         as drawn)."
    ));

    // The seated elbow's contact and membrane files: from the atlas's seat
    // through the map to the variant's seat. Positions only: the fitted
    // surfaces (the ulnar head's profile, the olecranon tip's sphere) keep
    // the atlas's size, so the contact they make is not the mean bones'.
    let atlas_seat = Seat::read(&arm_directory.join("elbow-seated.json"))?;
    let variant_seat = Seat::read(&out.join("elbow-seated.json"))?;
    let carry_seated =
        |bone: Bone, v: &serde_json::Value| -> Result<serde_json::Value, BuildError> {
            let p = triple(v)?;
            let moved = variant_seat.seat(bone, &bones.place(&atlas_seat.unseat(bone, &p)));
            let mut list = vec![
                serde_json::json!(crate::skeleton::round(moved.x)),
                serde_json::json!(crate::skeleton::round(moved.y)),
                serde_json::json!(crate::skeleton::round(moved.z)),
            ];
            // A fourth number (an area) is kept.
            if let Some(extra) = v.get(3) {
                list.push(extra.clone());
            }
            Ok(serde_json::Value::Array(list))
        };
    let files: [(&str, Vec<(&str, Bone)>); 3] = [
        (
            "elbow-druj.json",
            vec![("head.point", Bone::Ulna), ("notch[]", Bone::Radius)],
        ),
        (
            "elbow-olecranon.json",
            vec![("tip.centre", Bone::Ulna), ("fossa[]", Bone::Humerus)],
        ),
        (
            "elbow-forearm-paths.json",
            vec![
                ("ulnar_head", Bone::Ulna),
                ("membrane[].on_radius", Bone::Radius),
                ("membrane[].on_ulna", Bone::Ulna),
                ("restraints[].on_radius", Bone::Radius),
                ("restraints[].on_ulna", Bone::Ulna),
            ],
        ),
    ];
    let mut refitted = Vec::new();
    for (name, items) in files {
        // Own-mesh stage 4a: a file re-fitted on the mean bones by its joint
        // round's own rule (`tools/research/ownmesh4/`), committed beside the
        // mean bones, replaces the carried one, if it was fitted on this seat.
        if let Some(refit) = refits.as_ref().map(|r| r.join(name)).filter(|r| r.exists()) {
            let mut value = read_json(&refit)?;
            check_fitted_seat(&value, &variant_seat, &refit)?;
            if let Some(map) = value.as_object_mut() {
                map.remove("variant_seat");
            }
            write_json(&out.join(name), &value)?;
            refitted.push(name);
            continue;
        }
        let mut value = read_json(&arm_directory.join(name))?;
        for (key, bone) in items {
            match key.split_once("[]") {
                Some((list, rest)) => {
                    for item in value[list].as_array_mut().into_iter().flatten() {
                        let slot = match rest.strip_prefix('.') {
                            Some(field) => &mut item[field],
                            None => item,
                        };
                        *slot = carry_seated(bone, slot)?;
                    }
                }
                None => {
                    let slot = key.split('.').fold(&mut value, |v, part| &mut v[part]);
                    *slot = carry_seated(bone, slot)?;
                }
            }
        }
        if name == "elbow-druj.json" {
            value["head"]["axis"] = json_triple(&variant_seat.forearm_axis);
        }
        if let Some(note) = value["note"].as_str() {
            value["note"] = serde_json::json!(match bones.kind {
                Kind::Mean => format!(
                    "{note} Variant mean-bones (own-mesh stage 3): the positions carried from the atlas's \
                     seat through the map onto the mean bones and the variant's seat; the fitted sizes kept \
                     (not re-fitted on the mean bones)."
                ),
                Kind::Reshaped => format!(
                    "{note} Variant measured-ulna (joint round J28): the positions carried from the atlas's \
                     seat through the reshape onto the variant's seat; the fitted sizes kept (the joints \
                     move rigidly with the turned forearm)."
                ),
            });
        }
        write_json(&out.join(name), &value)?;
    }
    for name in [
        "elbow-druj.json",
        "elbow-olecranon.json",
        "elbow-forearm-paths.json",
    ] {
        notes.push(if refitted.contains(&name) {
            format!(
                "{name}: re-fitted on the mean bones and the variant's seat by its joint round's own rule \
                 (own-mesh stage 4a; {refits_name}/{name})"
            )
        } else {
            format!(
                "{name}: positions carried from the atlas's seat through the map to the variant's seat; \
                 the fitted sizes kept (not re-fitted on {})",
                bones.kind.name()
            )
        });
    }
    Ok(notes)
}

/// Sets in `spec` every value `found` gives, table by table; a key the
/// specification does not have is an error (a re-fit replaces values, it
/// adds none). `note` entries of `found` replace the table's note.
fn merge_spec(
    spec: &mut toml::Value,
    found: &toml::Value,
    at: &str,
    changed: &mut Vec<String>,
) -> Result<(), BuildError> {
    let Some(entries) = found.as_table() else {
        return Ok(());
    };
    for (key, value) in entries {
        let path = if at.is_empty() {
            key.clone()
        } else {
            format!("{at}.{key}")
        };
        let slot = spec.get_mut(key).ok_or_else(|| {
            atlas_error(format!(
                "the re-fitted elbow-spec.toml sets `{path}`, which the committed one has not"
            ))
        })?;
        if value.is_table() {
            merge_spec(slot, value, &path, changed)?;
        } else {
            *slot = value.clone();
            if !key.ends_with("note") {
                changed.push(format!("{path} = {value}"));
            }
        }
    }
    Ok(())
}

/// A re-fitted file records the variant's seat it was fitted on
/// (`variant_seat`: the ulna's rotation and translation, the radius's
/// slide); a different seat means the fit must be run again.
fn check_fitted_seat(
    value: &serde_json::Value,
    seat: &Seat,
    path: &Path,
) -> Result<(), BuildError> {
    let stamp = &value["variant_seat"];
    let close = |a: &Vector3<f64>, v: &serde_json::Value| -> Result<bool, BuildError> {
        Ok((a - triple(v)?).norm() < 1e-9)
    };
    let mut same = close(&seat.translation, &stamp["ulna"]["translation"])?
        && close(&seat.slide, &stamp["radius_slide"])?;
    for i in 0..3 {
        same &= close(
            &seat.rotation.row(i).transpose(),
            &stamp["ulna"]["rotation"][i],
        )?;
    }
    if same {
        Ok(())
    } else {
        Err(atlas_error(format!(
            "{} was fitted on another seat of the elbow; run its fit again \
             (tools/research/ownmesh4/README.md)",
            path.display()
        )))
    }
}
