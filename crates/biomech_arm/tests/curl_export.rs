//! The recorded tissue curl (`models/arm/recordings/elbow-curl.kenrun`)
//! exported for a web page that replays it with three.js: one binary file of
//! typed arrays and a JSON file that says where each array lies in it.
//!
//! ```text
//! CURL_EXPORT_DIR=/some/dir cargo test -p biomech_arm --test curl_export -- --ignored --nocapture
//! ```
//!
//! Without `CURL_EXPORT_DIR` the two files are written to `target/curl-viewer`
//! of the workspace. They are derived output: written afresh from the
//! recording, the tissue definition and the arm definition at every run.
//!
//! # What is exported
//!
//! - Each muscle's triangles (from the tissue definition the run was made
//!   with) and, per frame, its surface positions, kept in the recording's own
//!   16-bit encoding (`world = origin + n × step`).
//! - Per frame: time, elbow angle and target, the tissue's elbow moment, each
//!   muscle's activation and pull, and where the held weight is.
//! - Each bone's surface once, in the frame of the body that carries it (the
//!   body's joint centre, axes parallel to the world's in the atlas pose), and
//!   per frame the 4 × 4 matrix that places it in the world. The humerus,
//!   ulna and radius are the surfaces the bodies were kept out of in the run
//!   (`tissue.json`); the scapula and the bones of the hand are those the
//!   laboratories draw (`crates/biomech_labs/assets/arm`).
//!
//! The bones are placed as the run placed them: a bone surface is fixed in
//! its body's link, whose pose comes from the skeleton's kinematics at the
//! recorded elbow angle, every joint but the elbow held in the atlas pose
//! (`biomech_arm::tissue_elbow`).
//!
//! # Stress (optional)
//!
//! When `CURL_STRESS` names the stress file a run wrote beside its
//! recording (`TISSUE_STRESS_OUT`, `biomech_arm::tissue_stress`), each
//! muscle's stress at its surface vertices is exported too: per channel and
//! frame, one byte per vertex and the channel's range on that muscle in that
//! frame (`value = low + n / 255 × (high − low)`, pascals), with the
//! channels' units and definitions and the file's per-frame summaries.
//! `CURL_RECORDING` names another recording than the committed one (the
//! run the stress file belongs to). Without `CURL_STRESS` the export is as
//! before, byte for byte.
//!
//! # The placement check
//!
//! For each muscle end (and each other place where it is bound to a bone),
//! the median and 90th-percentile distance of its attachment vertices to the
//! surface they are attached to, in the atlas pose (the tissue definition
//! itself) and at the first and last recorded frames. Printed, and written
//! into the JSON.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::collections::HashMap;
use std::error::Error;
use std::path::{Path, PathBuf};

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::model::Tendon;
use biomech::multibody::Kinematics;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::held_line_definition;
use biomech_arm::tissue_definition::{
    AttachedTo, AttachmentDefinition, TissueDefinition, TissueMuscleDefinition,
};
use biomech_arm::tissue_elbow::{held_except, ElbowSettings};
use biomech_arm::tissue_recording::Recording;
use biomech_arm::tissue_stress::StressRecording;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::TestResult;
use nalgebra::{DVector, Matrix3, Vector3};
use serde_json::{json, Value};

/// Version of the exported layout described by `curl.json`.
const EXPORT_VERSION: u32 = 1;

/// The exported files are kept under this many bytes together; frames are
/// thinned evenly when they would not fit.
const SIZE_BUDGET: usize = 8_000_000;

/// The atlas surfaces drawn for the scapula and for an attachment check of
/// the bone named in the tissue definition that is not among its obstacles.
/// Ids as in `crates/biomech_labs/assets/arm/manifest.csv`.
const SCAPULA_FILE: &str = "FJ3384";
const SECOND_METACARPAL_FILE: &str = "FJ3352";

/// Atlas positions are merged on a grid of a hundredth of a millimetre, as
/// the laboratories do (`biomech_labs::labs::arm::bones`).
const MERGE_STEPS_PER_METRE: f64 = 1e5;

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Atlas millimetres (x to the body's left, y to its back, z up) to world
/// metres (x forward, y up, z to the body's right).
fn atlas_to_world(atlas: [f64; 3]) -> Vector3<f64> {
    Vector3::new(-atlas[1], atlas[2], -atlas[0]) * 1e-3
}

/// One atlas surface file in world metres, corners at one position merged and
/// collapsed triangles dropped.
fn atlas_surface(path: &Path, file: &str) -> Result<Surface, Box<dyn Error>> {
    let text = std::fs::read_to_string(path)?;
    let malformed = || format!("{} is malformed", path.display());
    let mut vertices = Vec::new();
    let mut merged: HashMap<[i64; 3], u32> = HashMap::new();
    let mut remap: Vec<u32> = Vec::new();
    let mut triangles = Vec::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let mut atlas = [0.0; 3];
                for value in &mut atlas {
                    *value = parts
                        .next()
                        .and_then(|token| token.parse().ok())
                        .ok_or_else(malformed)?;
                }
                let world = atlas_to_world(atlas);
                let key = [world.x, world.y, world.z]
                    .map(|value| (value * MERGE_STEPS_PER_METRE).round() as i64);
                let next = u32::try_from(vertices.len())?;
                let index = *merged.entry(key).or_insert(next);
                if index == next {
                    vertices.push(world);
                }
                remap.push(index);
            }
            Some("f") => {
                let mut corners = [0_u32; 3];
                for corner in &mut corners {
                    let listed: usize = parts
                        .next()
                        .and_then(|token| token.split('/').next())
                        .and_then(|token| token.parse().ok())
                        .ok_or_else(malformed)?;
                    *corner = listed
                        .checked_sub(1)
                        .and_then(|index| remap.get(index).copied())
                        .ok_or_else(malformed)?;
                }
                let [a, b, c] = corners;
                if a != b && b != c && c != a {
                    triangles.push(corners);
                }
            }
            _ => {}
        }
    }
    Ok(Surface {
        file: file.into(),
        vertices,
        triangles,
    })
}

/// One atlas surface in world metres, in the atlas pose.
struct Surface {
    /// Atlas file id.
    file: String,
    vertices: Vec<Vector3<f64>>,
    triangles: Vec<[u32; 3]>,
}

/// A rigid surface carried by one body of the arm, in that body's frame.
struct Bone {
    name: String,
    body: String,
    atlas_files: Vec<String>,
    source: String,
    /// Positions relative to the body's joint centre, in metres.
    vertices: Vec<Vector3<f64>>,
    triangles: Vec<[u32; 3]>,
}

impl Bone {
    fn new(
        name: &str,
        arm: &Arm,
        body: &str,
        parts: Vec<Surface>,
        source: &str,
    ) -> Result<Self, Box<dyn Error>> {
        let origin = arm
            .body(body)
            .ok_or_else(|| format!("the arm has no body `{body}`"))?
            .reference_origin;
        let mut bone = Self {
            name: name.into(),
            body: body.into(),
            atlas_files: Vec::new(),
            source: source.into(),
            vertices: Vec::new(),
            triangles: Vec::new(),
        };
        for part in parts {
            let base = u32::try_from(bone.vertices.len())?;
            bone.atlas_files.push(part.file);
            bone.vertices
                .extend(part.vertices.iter().map(|vertex| vertex - origin));
            bone.triangles
                .extend(part.triangles.iter().map(|t| t.map(|corner| corner + base)));
        }
        Ok(bone)
    }

    fn hierarchy(&self) -> Result<Bvh, Box<dyn Error>> {
        Ok(Bvh::build(&TriangleMesh::new(
            self.vertices.clone(),
            self.triangles.clone(),
        )?)?)
    }
}

/// Where a body's frame is in the world: rotation and origin.
fn pose(
    arm: &Arm,
    kinematics: &Kinematics,
    body: &str,
) -> Result<(Matrix3<f64>, Vector3<f64>), Box<dyn Error>> {
    let link = arm
        .body(body)
        .ok_or_else(|| format!("the arm has no body `{body}`"))?
        .link;
    Ok((*kinematics.rotation(link)?, *kinematics.origin(link)?))
}

/// The binary file being written, each array starting on a multiple of four
/// bytes so that a typed array can view it in place.
#[derive(Default)]
struct Blob {
    bytes: Vec<u8>,
}

impl Blob {
    fn start(&mut self) -> usize {
        while !self.bytes.len().is_multiple_of(4) {
            self.bytes.push(0);
        }
        self.bytes.len()
    }

    fn entry(offset: usize, kind: &str, size: usize, count: usize, shape: &[usize]) -> Value {
        assert_eq!(
            count,
            shape.iter().product::<usize>(),
            "shape of {kind} array"
        );
        json!({
            "offset": offset,
            "type": kind,
            "count": count,
            "shape": shape,
            "bytes": count * size,
        })
    }

    fn f32s(&mut self, values: impl IntoIterator<Item = f64>, shape: &[usize]) -> Value {
        let offset = self.start();
        let mut count = 0;
        for value in values {
            self.bytes.extend_from_slice(&(value as f32).to_le_bytes());
            count += 1;
        }
        Self::entry(offset, "f32", 4, count, shape)
    }

    fn u16s(&mut self, values: impl IntoIterator<Item = u16>, shape: &[usize]) -> Value {
        let offset = self.start();
        let mut count = 0;
        for value in values {
            self.bytes.extend_from_slice(&value.to_le_bytes());
            count += 1;
        }
        Self::entry(offset, "u16", 2, count, shape)
    }

    fn u8s(&mut self, values: impl IntoIterator<Item = u8>, shape: &[usize]) -> Value {
        let offset = self.start();
        let mut count = 0;
        for value in values {
            self.bytes.push(value);
            count += 1;
        }
        Self::entry(offset, "u8", 1, count, shape)
    }

    fn u32s(&mut self, values: impl IntoIterator<Item = u32>, shape: &[usize]) -> Value {
        let offset = self.start();
        let mut count = 0;
        for value in values {
            self.bytes.extend_from_slice(&value.to_le_bytes());
            count += 1;
        }
        Self::entry(offset, "u32", 4, count, shape)
    }

    /// Triangle corners as u16 when every index fits, otherwise u32.
    fn indices(&mut self, triangles: &[[u32; 3]]) -> Value {
        let corners = triangles.iter().flatten().copied();
        let shape = [triangles.len(), 3];
        if triangles
            .iter()
            .flatten()
            .all(|&c| c <= u32::from(u16::MAX))
        {
            self.u16s(corners.map(|c| c as u16), &shape)
        } else {
            self.u32s(corners, &shape)
        }
    }
}

fn percentile(values: &mut [f64], share: f64) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    values.sort_by(f64::total_cmp);
    let place = ((values.len() - 1) as f64 * share).round() as usize;
    values[place]
}

/// Muscle surfaces of one instant, the bones' poses at it, and its label.
struct Instant<'a> {
    label: &'a str,
    /// The skeleton's coordinates (the recording's).
    pose: Vec<f64>,
    surfaces: Vec<Vec<Vector3<f64>>>,
}

#[test]
#[ignore = "writes the viewer's files; run by hand"]
fn export_the_recorded_curl_for_a_web_viewer() -> TestResult {
    // Inputs: the recording, the tissue definition it names, and the arm
    // the run was made with (`TissueElbow::new`).
    let recording_path = std::env::var_os("CURL_RECORDING").map_or_else(
        || {
            workspace()
                .join("models")
                .join("arm")
                .join("recordings")
                .join("elbow-curl.kenrun")
        },
        PathBuf::from,
    );
    let recording = Recording::from_bytes(&std::fs::read(&recording_path)?)?;
    let header = &recording.header;
    let tissue = TissueDefinition::atlas()?;
    if header.arm != tissue.arm {
        return Err(format!(
            "the recording is of `{}`, the tissue definition of `{}`",
            header.arm, tissue.arm
        )
        .into());
    }
    // Tissue round 23: the recording moves the elbow, and the forearm's
    // rotation when the run turned it; the line model holds the rest.
    if header.coordinates.first().map(String::as_str) != Some("elbow_flexion") {
        return Err(format!("the recording moves {:?}", header.coordinates).into());
    }
    let muscles = header
        .bodies
        .iter()
        .map(|body| {
            let muscle = tissue
                .muscle(&body.name)
                .ok_or_else(|| format!("no tissue muscle `{}`", body.name))?;
            if muscle.surface.vertices.len() != body.vertices {
                return Err(format!(
                    "`{}` has {} vertices in the recording and {} in the tissue definition",
                    body.name,
                    body.vertices,
                    muscle.surface.vertices.len()
                ));
            }
            Ok(muscle)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let load = ElbowSettings::default().load;
    let arm = Arm::assemble(
        held_line_definition(
            &definition,
            &tissue,
            &names,
            &held_except(&header.coordinates),
            load,
            ElbowSettings::default().hold,
        )?,
        Tendon::Rigid,
    )?;
    let moving: Vec<&str> = arm.coordinates.iter().map(|c| c.name.as_str()).collect();
    if moving != header.coordinates {
        return Err(format!(
            "the line model moves {moving:?}, the recording {:?}",
            header.coordinates
        )
        .into());
    }
    let skeleton = arm.model.skeleton();
    let kinematics_at = |pose: &[f64]| skeleton.kinematics(&DVector::from_column_slice(pose));

    // The bones' frames in the atlas pose are the world's, moved to the
    // joint centres: the convention the run's obstacles were built in.
    let atlas_pose: Vec<f64> = arm.reference_pose().iter().copied().collect();
    let atlas = kinematics_at(&atlas_pose)?;
    for body in &arm.bodies {
        let (rotation, origin) = pose(&arm, &atlas, &body.name)?;
        assert!(
            (rotation - Matrix3::identity()).amax() < 1e-12,
            "{}",
            body.name
        );
        assert!(
            (origin - body.reference_origin).amax() < 1e-12,
            "{}",
            body.name
        );
    }

    // Bones.
    let labs = workspace()
        .join("crates")
        .join("biomech_labs")
        .join("assets")
        .join("arm");
    let file = |id: &str| atlas_surface(&labs.join(format!("{id}.obj")), id);
    let mut bones = Vec::new();
    for bone in &tissue.bones {
        let vertices = bone
            .surface
            .vertices
            .iter()
            .map(|v| Vector3::from(*v))
            .collect();
        bones.push(Bone::new(
            &bone.name,
            &arm,
            &bone.body,
            vec![Surface {
                file: bone.atlas_file.clone(),
                vertices,
                triangles: bone.surface.triangles.clone(),
            }],
            "models/arm/tissue.json (the obstacle the bodies were kept out of)",
        )?);
    }
    bones.push(Bone::new(
        "scapula",
        &arm,
        "thorax",
        vec![file(SCAPULA_FILE)?],
        "crates/biomech_labs/assets/arm (reduced to 2,000 triangles; fixed: the shoulder is held)",
    )?);
    let hand_files = arm
        .body("hand")
        .ok_or("the arm has no hand")?
        .meshes
        .iter()
        .map(|id| file(id))
        .collect::<Result<Vec<_>, _>>()?;
    bones.push(Bone::new(
        "hand",
        &arm,
        "hand",
        hand_files,
        "crates/biomech_labs/assets/arm (the 27 bones of the hand, merged into one surface)",
    )?);

    // Surfaces the attachments are checked against: the bones exported, and
    // the second metacarpal alone for the insertion on it.
    let mut targets: HashMap<String, (String, Bvh)> = HashMap::new();
    for bone in &bones {
        targets.insert(bone.name.clone(), (bone.body.clone(), bone.hierarchy()?));
    }
    let metacarpal = Bone::new(
        "second_metacarpal",
        &arm,
        "hand",
        vec![file(SECOND_METACARPAL_FILE)?],
        "",
    )?;
    targets.insert(
        metacarpal.name.clone(),
        ("hand".into(), metacarpal.hierarchy()?),
    );

    // The stress file, when one is named; it must be of this recording.
    let stress = match std::env::var_os("CURL_STRESS") {
        Some(path) => {
            let stress = StressRecording::from_bytes(&std::fs::read(path)?)?;
            let names: Vec<(&str, usize)> = stress
                .header
                .bodies
                .iter()
                .map(|b| (b.name.as_str(), b.vertices))
                .collect();
            let expected: Vec<(&str, usize)> = header
                .bodies
                .iter()
                .map(|b| (b.name.as_str(), b.vertices))
                .collect();
            if names != expected || stress.frames.len() != recording.frames.len() {
                return Err("the stress file is not of this recording".into());
            }
            Some(stress)
        }
        None => None,
    };

    // Frames kept.
    let frames = recording.frames.len();
    let stress_bytes = stress.as_ref().map_or(0, |stress| {
        stress.header.channels.len()
            * (header.bodies.iter().map(|b| b.vertices).sum::<usize>() + 8 * header.bodies.len())
    });
    let surface_bytes: usize =
        6 * header.bodies.iter().map(|b| b.vertices).sum::<usize>() + stress_bytes;
    let bone_frame_bytes = 64 * bones.len();
    let per_frame = surface_bytes + bone_frame_bytes + 4 * (4 + 2 * header.bodies.len() + 3);
    let fixed: usize = bones
        .iter()
        .map(|b| 12 * b.vertices.len() + 6 * b.triangles.len())
        .sum::<usize>()
        + muscles
            .iter()
            .map(|m| 6 * m.surface.triangles.len())
            .sum::<usize>();
    let keep_every = (frames * per_frame)
        .div_ceil(SIZE_BUDGET.saturating_sub(fixed + 200_000))
        .max(1);
    let kept: Vec<usize> = (0..frames).step_by(keep_every).collect();
    let count = kept.len();
    // The elbow is the recording's first coordinate (checked above).
    let elbow: Vec<f64> = kept.iter().map(|&f| recording.frames[f].q[0]).collect();
    let poses: Vec<Kinematics> = kept
        .iter()
        .map(|&f| kinematics_at(&recording.frames[f].q))
        .collect::<Result<_, _>>()?;

    // The binary file.
    let mut blob = Blob::default();
    let frame = |f: usize| &recording.frames[kept[f]];
    let bodies = header.bodies.len();
    let grip = arm
        .definition
        .landmarks
        .iter()
        .find(|mark| mark.name == "grip")
        .ok_or("no grip landmark")?;
    let hand = arm.body(&grip.body).ok_or("no body of the grip")?;
    let at = Vector3::from(grip.at);
    let weight: Vec<Vector3<f64>> = poses
        .iter()
        .map(|pose| arm.carried(hand, &at, pose))
        .collect::<Result<_, _>>()?;
    let time = blob.f32s((0..count).map(|f| frame(f).time), &[count]);
    let elbow_angle = blob.f32s(elbow.iter().copied(), &[count]);
    let elbow_target = blob.f32s((0..count).map(|f| frame(f).target[0]), &[count]);
    let elbow_moment = blob.f32s((0..count).map(|f| frame(f).joint_forces[0]), &[count]);
    let activation = blob.f32s(
        (0..count).flat_map(|f| frame(f).activations.clone()),
        &[count, bodies],
    );
    let pull = blob.f32s(
        (0..count).flat_map(|f| frame(f).pulls.clone()),
        &[count, bodies],
    );
    let weight_position = blob.f32s(weight.iter().flat_map(|p| [p.x, p.y, p.z]), &[count, 3]);
    let series = json!({
        "time": time,
        "elbow_angle": elbow_angle,
        "elbow_target": elbow_target,
        "elbow_moment": elbow_moment,
        "activation": activation,
        "pull": pull,
        "weight_position": weight_position,
    });

    let origin = Vector3::from(header.origin);
    let mut muscle_entries = Vec::new();
    for (index, muscle) in muscles.iter().enumerate() {
        let vertices = header.bodies[index].vertices;
        let indices = blob.indices(&muscle.surface.triangles);
        let mut steps = Vec::with_capacity(count * vertices * 3);
        for f in 0..count {
            for position in &frame(f).surfaces[index] {
                for axis in 0..3 {
                    let n = ((position[axis] - origin[axis]) / header.step).round();
                    if !(0.0..=f64::from(u16::MAX)).contains(&n) {
                        return Err(format!("{} leaves the encoding", muscle.name).into());
                    }
                    steps.push(n as u16);
                }
            }
        }
        let positions = blob.u16s(steps, &[count, vertices, 3]);
        let stress_entry = match &stress {
            Some(stress) => {
                let mut channels = Vec::new();
                for (c, channel) in stress.header.channels.iter().enumerate() {
                    let mut bytes = Vec::with_capacity(count * vertices);
                    let mut ranges = Vec::with_capacity(2 * count);
                    for &f in &kept {
                        let values = &stress.frames[f][index].channels[c];
                        let low = values.iter().copied().fold(f64::INFINITY, f64::min);
                        let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                        // A channel with one value (or none) in a frame
                        // decodes to that value (or zero) everywhere.
                        let low = if low.is_finite() { low } else { 0.0 };
                        let high = if high > low { high } else { low };
                        let (low32, high32) = (f64::from(low as f32), f64::from(high as f32));
                        ranges.extend([low32, high32]);
                        for &value in values {
                            let n = if high32 > low32 {
                                ((value - low32) / (high32 - low32) * 255.0)
                                    .round()
                                    .clamp(0.0, 255.0)
                            } else {
                                0.0
                            };
                            bytes.push(n as u8);
                        }
                    }
                    channels.push(json!({
                        "key": channel.key,
                        "values": blob.u8s(bytes, &[count, vertices]),
                        "ranges": blob.f32s(ranges, &[count, 2]),
                    }));
                }
                json!(channels)
            }
            None => Value::Null,
        };
        let attachments: Vec<Value> = muscle_ends(muscle)
            .into_iter()
            .map(|(kind, end)| {
                json!({
                    "kind": kind,
                    "on": match &end.on {
                        AttachedTo::Bone { bone, body } => json!({"bone": bone, "body": body}),
                        AttachedTo::Muscle { muscle } => json!({"muscle": muscle}),
                        AttachedTo::TendonLine { bone, body } => {
                            json!({"tendon_line_to": bone, "body": body})
                        }
                    },
                    "vertices": end.vertices,
                })
            })
            .collect();
        muscle_entries.push(json!({
            "name": muscle.name,
            "vertex_count": vertices,
            "triangle_count": muscle.surface.triangles.len(),
            "indices": indices,
            "positions": positions,
            "frame_stride_bytes": 6 * vertices,
            "attachments": attachments,
        }));
        if !stress_entry.is_null() {
            if let Some(Value::Object(entry)) = muscle_entries.last_mut() {
                entry.insert("stress".into(), stress_entry);
            }
        }
    }

    let mut bone_entries = Vec::new();
    for bone in &bones {
        let vertices = blob.f32s(
            bone.vertices.iter().flat_map(|v| [v.x, v.y, v.z]),
            &[bone.vertices.len(), 3],
        );
        let indices = blob.indices(&bone.triangles);
        let mut matrices = Vec::with_capacity(16 * count);
        for kinematics in &poses {
            let (rotation, origin) = pose(&arm, kinematics, &bone.body)?;
            for column in 0..3 {
                matrices.extend((0..3).map(|row| rotation[(row, column)]));
                matrices.push(0.0);
            }
            matrices.extend([origin.x, origin.y, origin.z, 1.0]);
        }
        let transforms = blob.f32s(matrices, &[count, 16]);
        bone_entries.push(json!({
            "name": bone.name,
            "body": bone.body,
            "atlas_files": bone.atlas_files,
            "source": bone.source,
            "vertex_count": bone.vertices.len(),
            "triangle_count": bone.triangles.len(),
            "frame_origin_world_atlas_pose": arm
                .body(&bone.body)
                .map(|b| [b.reference_origin.x, b.reference_origin.y, b.reference_origin.z]),
            "vertices": vertices,
            "indices": indices,
            "transforms": transforms,
        }));
    }
    blob.start();

    // The placement check.
    let atlas_surfaces = muscles
        .iter()
        .map(|m| {
            m.surface
                .vertices
                .iter()
                .map(|v| Vector3::from(*v))
                .collect()
        })
        .collect();
    let first = &recording.frames[0];
    let last = recording.frames.last().ok_or("no frames")?;
    let instants = [
        Instant {
            label: "atlas pose (tissue definition)",
            pose: atlas_pose.clone(),
            surfaces: atlas_surfaces,
        },
        Instant {
            label: "first frame",
            pose: first.q.clone(),
            surfaces: first.surfaces.clone(),
        },
        Instant {
            label: "last frame",
            pose: last.q.clone(),
            surfaces: last.surfaces.clone(),
        },
    ];
    println!(
        "attachment vertices to the surface they are attached to: median / 90th percentile, mm\n"
    );
    println!(
        "| muscle | attachment | on | vertices | {} |",
        instants
            .iter()
            .map(|i| format!("{} ({:.1}°)", i.label, i.pose[0].to_degrees()))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    println!("|---|---|---|---|---|---|---|");
    let mut checks = Vec::new();
    let mut worst_median = 0.0_f64;
    for (index, muscle) in muscles.iter().enumerate() {
        for (kind, end) in muscle_ends(muscle) {
            let mut cells = Vec::new();
            let mut results = Vec::new();
            for instant in &instants {
                let points: Vec<Vector3<f64>> = end
                    .vertices
                    .iter()
                    .map(|&v| instant.surfaces[index][v as usize])
                    .collect();
                let mut distances: Vec<f64> = match &end.on {
                    AttachedTo::Bone { bone, .. } => {
                        let (body, hierarchy) = targets
                            .get(bone)
                            .ok_or_else(|| format!("no surface for the bone `{bone}`"))?;
                        let (rotation, origin) = pose(&arm, &kinematics_at(&instant.pose)?, body)?;
                        points
                            .iter()
                            .map(|p| {
                                hierarchy
                                    .closest_point(&(rotation.transpose() * (p - origin)))
                                    .distance
                            })
                            .collect()
                    }
                    // A cut end whose tendon runs on as a line lies on
                    // nothing (lane T, stage F0).
                    AttachedTo::TendonLine { .. } => continue,
                    AttachedTo::Muscle { muscle: other } => {
                        let other_index = muscles
                            .iter()
                            .position(|m| &m.name == other)
                            .ok_or_else(|| format!("no muscle `{other}`"))?;
                        let hierarchy = Bvh::build(&TriangleMesh::new(
                            instant.surfaces[other_index].clone(),
                            muscles[other_index].surface.triangles.clone(),
                        )?)?;
                        points
                            .iter()
                            .map(|p| hierarchy.closest_point(p).distance)
                            .collect()
                    }
                };
                let median = percentile(&mut distances, 0.5);
                let high = percentile(&mut distances, 0.9);
                if instant.label != instants[0].label {
                    worst_median = worst_median.max(median);
                }
                cells.push(format!("{:.2} / {:.2}", median * 1e3, high * 1e3));
                results.push(json!({
                    "at": instant.label,
                    "elbow_angle": instant.pose[0],
                    "median_m": median,
                    "p90_m": high,
                }));
            }
            let on = match &end.on {
                AttachedTo::Bone { bone, .. } => bone.clone(),
                AttachedTo::Muscle { muscle } => format!("muscle {muscle}"),
                AttachedTo::TendonLine { bone, .. } => format!("tendon line to the {bone}"),
            };
            println!(
                "| {} | {kind} | {on} | {} | {} |",
                muscle.name,
                end.vertices.len(),
                cells.join(" | ")
            );
            checks.push(json!({
                "muscle": muscle.name,
                "attachment": kind,
                "on": on,
                "vertices": end.vertices.len(),
                "distances": results,
            }));
        }
    }
    println!(
        "\nlargest median at a recorded frame: {:.2} mm",
        worst_median * 1e3
    );

    // The description.
    let interval = header.frame_interval * keep_every as f64;
    let description = json!({
        "format": "kenoma-curl-viewer",
        "version": EXPORT_VERSION,
        "binary": {"file": "curl.bin", "bytes": blob.bytes.len(), "endianness": "little",
            "alignment": "every array starts on a multiple of 4 bytes"},
        "source": {
            "recording": "models/arm/recordings/elbow-curl.kenrun",
            "description": header.description,
            "arm": header.arm,
            "lattice_spacing_m": header.lattice_spacing,
            // Tissue round 24: the default tissue is `tissue.json`'s nine
            // bodies and the forearm bodies on by default.
            "muscle_triangles": ["models/arm/tissue.json", "models/arm/tissue-forearm.json"],
        },
        "world": {
            "units": "metres",
            "up": "+y",
            "forward": "+x (in front of the subject)",
            "right": "+z (the subject's right)",
            "handedness": "right-handed, as three.js",
            "gravity": arm.definition.gravity,
        },
        "units": {"time": "s", "angle": "rad", "length": "m", "force": "N", "moment": "N m",
            "activation": "dimensionless, 0 to 1"},
        "frames": {
            "count": count,
            "interval_s": interval,
            "kept_every": keep_every,
            "recorded_frames": frames,
            "recorded_interval_s": header.frame_interval,
        },
        "muscle_positions": {
            "type": "u16",
            "decode": "world[axis] = origin[axis] + n[axis] * step",
            "origin": header.origin,
            "step": header.step,
            "layout": "per muscle, [frame][vertex][xyz]; frame f starts at positions.offset + f * frame_stride_bytes",
        },
        "series": series,
        "series_notes": {
            "elbow_angle": "elbow_flexion, 0 straight, positive bending",
            "elbow_moment": "joint force of the tissue on elbow_flexion",
            "activation": "[frame][muscle], muscles in the order of `muscles`",
            "pull": "[frame][muscle]: each body's pull on its insertion (for an end on another muscle, through its tie)",
            "weight_position": "[frame][xyz]: the point mass at the landmark `grip`",
        },
        "weight": {"mass_kg": load, "landmark": "grip", "body": "hand"},
        "muscles": muscle_entries,
        "bones": bone_entries,
        "bone_notes": {
            "vertices": "f32 [vertex][xyz], in the bone's frame: origin at its body's joint centre, axes parallel to the world's in the atlas pose",
            "transforms": "f32 [frame][16]: 4x4 bone-frame to world, column-major (three.js Matrix4.fromArray)",
            "indices": "triangle corners, counter-clockwise seen from outside",
        },
        "placement_check": {
            "what": "distance of each attachment's vertices to the surface it is attached to (unsigned, to the nearest triangle)",
            "results": checks,
        },
    });
    let mut description = description;
    if let (Some(stress), Value::Object(map)) = (&stress, &mut description) {
        let summaries: Vec<&Vec<biomech_arm::tissue_stress::BodySummary>> =
            kept.iter().map(|&f| &stress.header.summaries[f]).collect();
        map.insert(
            "stress".into(),
            json!({
                "source": "the stress file named by CURL_STRESS (biomech_arm::tissue_stress), written by the same run as the recording",
                "recovery": stress.header.recovery,
                "channels": stress.header.channels,
                "decode": "per muscle `stress[c].values` u8 [frame][vertex]; value = low + n / 255 * (high - low), with [low, high] = `stress[c].ranges` f32 [frame][2], in the channel's unit",
                "summaries": summaries,
                "summary_notes": "[frame][muscle]: stresses in pascals; nominal = force per reference area across the fibres; specific_tension = the fibre laws' F0/A",
            }),
        );
    }

    let directory = std::env::var_os("CURL_EXPORT_DIR").map_or_else(
        || workspace().join("target").join("curl-viewer"),
        PathBuf::from,
    );
    std::fs::create_dir_all(&directory)?;
    let text = serde_json::to_string_pretty(&description)?;
    std::fs::write(directory.join("curl.bin"), &blob.bytes)?;
    std::fs::write(directory.join("curl.json"), &text)?;
    println!(
        "\n{} frames every {interval:.3} s; curl.bin {} bytes, curl.json {} bytes, in {}",
        count,
        blob.bytes.len(),
        text.len(),
        directory.display()
    );

    // The description covers the file: every array lies inside it and none
    // overlaps another.
    let mut spans = Vec::new();
    collect_spans(&description, &mut spans);
    spans.sort_unstable();
    for pair in spans.windows(2) {
        assert!(pair[0].1 <= pair[1].0, "arrays overlap: {pair:?}");
    }
    assert!(spans.last().is_some_and(|s| s.1 <= blob.bytes.len()));
    assert!(blob.bytes.len() + text.len() <= SIZE_BUDGET);
    // The attachments stay on what they are attached to.
    assert!(
        worst_median < 0.005,
        "an attachment lies {worst_median} m off"
    );
    Ok(())
}

/// A muscle's ends and the other places where it is bound.
fn muscle_ends(muscle: &TissueMuscleDefinition) -> Vec<(&'static str, &AttachmentDefinition)> {
    let mut ends = vec![("origin", &muscle.origin), ("insertion", &muscle.insertion)];
    ends.extend(muscle.held.iter().map(|held| ("held", held)));
    ends
}

/// Byte ranges of every array the description names.
fn collect_spans(value: &Value, spans: &mut Vec<(usize, usize)>) {
    match value {
        Value::Object(map) => {
            if let (Some(offset), Some(bytes), Some(_)) = (
                map.get("offset").and_then(Value::as_u64),
                map.get("bytes").and_then(Value::as_u64),
                map.get("type"),
            ) {
                spans.push((offset as usize, (offset + bytes) as usize));
            }
            for inner in map.values() {
                collect_spans(inner, spans);
            }
        }
        Value::Array(list) => list.iter().for_each(|inner| collect_spans(inner, spans)),
        _ => {}
    }
}
