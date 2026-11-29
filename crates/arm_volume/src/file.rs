//! The surfaces file the tissue builder reads
//! (`models/arm/volume/arm-surfaces.json`): one vertex list shared by every
//! surface, in the model's world frame, and the triangles of each interface
//! that touches one of the builder's bodies. A body's closed surface is the
//! union of its interfaces, so neighbouring bodies have the same vertices,
//! bit for bit, wherever they meet.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use serde::Deserialize;

use crate::rules::TendonRule;
use crate::sources::atlas_to_world;
use crate::{Built, VolumeError};

pub const SCHEMA: u32 = 1;

/// A closed surface: vertices and the triangles indexing them.
pub type BodySurface = (Vec<[f64; 3]>, Vec<[u32; 3]>);

/// An interface's pair of labels and its triangles.
type Interface<'a> = (&'a (u8, u8), &'a Vec<[u32; 3]>);

pub const ATTRIBUTION: &str = "The bone and muscle surfaces are remeshed from BodyParts3D, \u{a9} The Database Center for Life Science licensed under CC Attribution 4.0 International (release 4.0; models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md), and stay under CC BY 4.0. Changes: voxelised, overlaps resolved, gaps filled by the rules of models/arm/volume/volume-rules.toml, and re-surfaced by crates/arm_volume. The layers and fillers are placed from published measurements (each label's source).";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceFile {
    pub schema: u32,
    pub frame: String,
    pub licence: String,
    pub settings: BTreeMap<String, String>,
    /// The bodies whose closed surfaces the file holds whole (the other
    /// labels appear only as their neighbours).
    pub bodies: Vec<String>,
    pub labels: Vec<FileLabel>,
    pub vertices: Vec<[f64; 3]>,
    pub interfaces: Vec<FileInterface>,
    /// Round V2: labels a body carries in the builder (a common tendon),
    /// with the muscles that end on them.
    #[serde(default)]
    pub joined: Vec<FileJoined>,
    /// Round V2: soft tissues given to the solver as rigid obstacles, each
    /// with its own closed surface (world frame, metres).
    #[serde(default)]
    pub obstacles: Vec<FileObstacle>,
}

/// A label carried by another body in the builder.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileJoined {
    pub label: String,
    pub into: String,
    pub ending_on_it: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileObstacle {
    pub name: String,
    pub tissue: String,
    pub carried_by: String,
    pub source: String,
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileLabel {
    pub id: u8,
    pub name: String,
    pub kind: String,
    pub tissue: String,
    pub source: String,
    /// The label's volume in the labelled voxels, cm³.
    pub volume_cm3: f64,
}

/// The shared surface between labels `a` and `b`, facing from `a` to `b`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileInterface {
    pub a: u8,
    pub b: u8,
    pub triangles: Vec<[u32; 3]>,
}

impl SurfaceFile {
    pub fn from_json(text: &str) -> Result<Self, VolumeError> {
        let file: Self = serde_json::from_str(text)
            .map_err(|error| VolumeError::Input(format!("arm-surfaces.json: {error}")))?;
        if file.schema != SCHEMA {
            return Err(VolumeError::Input(format!(
                "arm-surfaces.json has schema {}, not {SCHEMA}",
                file.schema
            )));
        }
        Ok(file)
    }

    pub fn label(&self, name: &str) -> Option<&FileLabel> {
        self.labels.iter().find(|l| l.name == name)
    }

    /// The closed outward surface of the body `name` (world frame, metres),
    /// vertices numbered locally, with the labels it carries (round V2).
    pub fn body(&self, name: &str) -> Option<BodySurface> {
        let mut ids = vec![self.label(name)?.id];
        for joined in self.joined.iter().filter(|j| j.into == name) {
            ids.push(self.label(&joined.label)?.id);
        }
        let mut local: HashMap<u32, u32> = HashMap::new();
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        for interface in &self.interfaces {
            let (inside_a, inside_b) = (ids.contains(&interface.a), ids.contains(&interface.b));
            let flip = if inside_a && !inside_b {
                false
            } else if inside_b && !inside_a {
                true
            } else {
                continue;
            };
            for t in &interface.triangles {
                let mut out = [0u32; 3];
                for (slot, &v) in out.iter_mut().zip(t) {
                    *slot = *local.entry(v).or_insert_with(|| {
                        vertices.push(self.vertices.get(v as usize).copied().unwrap_or([0.0; 3]));
                        (vertices.len() - 1) as u32
                    });
                }
                if flip {
                    out.swap(1, 2);
                }
                triangles.push(out);
            }
        }
        Some((vertices, triangles))
    }

    /// The interfaces of the body `name`: the other label's name and the
    /// number of triangles.
    pub fn neighbours(&self, name: &str) -> Vec<(String, usize)> {
        let Some(id) = self.label(name).map(|l| l.id) else {
            return Vec::new();
        };
        let name_of = |id: u8| {
            self.labels
                .iter()
                .find(|l| l.id == id)
                .map_or_else(|| format!("label {id}"), |l| l.name.clone())
        };
        self.interfaces
            .iter()
            .filter_map(|i| {
                if i.a == id {
                    Some((name_of(i.b), i.triangles.len()))
                } else if i.b == id {
                    Some((name_of(i.a), i.triangles.len()))
                } else {
                    None
                }
            })
            .collect()
    }
}

/// Rounds a coordinate in metres to a tenth of a micrometre, as written.
fn rounded(x: f64) -> f64 {
    (x * 1e7).round() / 1e7
}

/// The surfaces file for the bodies `names`: every interface with one of
/// them on a side.
pub fn write(
    built: &Built,
    names: &[String],
    tendons: &[TendonRule],
    settings: &[(String, String)],
) -> Result<String, VolumeError> {
    let volume = &built.volume;
    // Round V2: a common tendon a builder body carries is written whole.
    let mut names: Vec<String> = names.to_vec();
    for tendon in tendons {
        if names.contains(&tendon.carried_by) && !names.contains(&tendon.name) {
            names.push(tendon.name.clone());
        }
    }
    let names = &names;
    let mut wanted = BTreeSet::new();
    for name in names {
        wanted.insert(
            volume
                .label(name)
                .ok_or_else(|| VolumeError::Rules(format!("output names `{name}`, no label")))?,
        );
    }
    let interfaces: Vec<Interface> = built
        .surfaces
        .interfaces
        .iter()
        .filter(|((a, b), _)| wanted.contains(a) || wanted.contains(b))
        .collect();
    let mut used: BTreeSet<u8> = BTreeSet::new();
    let mut numbering: BTreeMap<u32, u32> = BTreeMap::new();
    for ((a, b), list) in &interfaces {
        used.insert(*a);
        used.insert(*b);
        for t in *list {
            for &v in t {
                numbering.entry(v).or_insert(0);
            }
        }
    }
    for (i, slot) in numbering.values_mut().enumerate() {
        *slot = i as u32;
    }
    let counts = {
        let mut c = vec![0usize; volume.table.len()];
        for &l in &volume.labels {
            c[l as usize] += 1;
        }
        c
    };
    let voxel = volume.grid.h.powi(3) * 1e-3;
    let mut out = String::new();
    let quote = |s: &str| serde_json::to_string(s).unwrap_or_default();
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, " \"schema\": {SCHEMA},");
    let _ = writeln!(
        out,
        " \"frame\": {},",
        quote("the model's world frame in metres (x forward, y up, z to the subject's right), the atlas pose")
    );
    let _ = writeln!(out, " \"licence\": {},", quote(ATTRIBUTION));
    let _ = writeln!(out, " \"settings\": {{");
    for (i, (k, v)) in settings.iter().enumerate() {
        let comma = if i + 1 < settings.len() { "," } else { "" };
        let _ = writeln!(out, "  {}: {}{comma}", quote(k), quote(v));
    }
    let _ = writeln!(out, " }},");
    let bodies: Vec<String> = names.iter().map(|n| quote(n)).collect();
    let _ = writeln!(out, " \"bodies\": [{}],", bodies.join(", "));
    let _ = writeln!(out, " \"labels\": [");
    let used_list: Vec<u8> = used.into_iter().collect();
    for (i, &id) in used_list.iter().enumerate() {
        let label = &volume.table[id as usize];
        let comma = if i + 1 < used_list.len() { "," } else { "" };
        let _ = writeln!(
            out,
            "  {{\"id\": {id}, \"name\": {}, \"kind\": {}, \"tissue\": {}, \"source\": {}, \"volume_cm3\": {:.3}}}{comma}",
            quote(&label.name),
            quote(label.kind.name()),
            quote(&label.tissue),
            quote(&label.source),
            counts[id as usize] as f64 * voxel,
        );
    }
    let _ = writeln!(out, " ],");
    let _ = writeln!(out, " \"vertices\": [");
    let total = numbering.len();
    for (i, (&global, _)) in numbering.iter().enumerate() {
        let w = atlas_to_world(built.surfaces.vertices[global as usize]);
        let comma = if i + 1 < total { "," } else { "" };
        let _ = writeln!(
            out,
            "  [{}, {}, {}]{comma}",
            rounded(w[0]),
            rounded(w[1]),
            rounded(w[2])
        );
    }
    let _ = writeln!(out, " ],");
    let _ = writeln!(out, " \"interfaces\": [");
    for (i, ((a, b), list)) in interfaces.iter().enumerate() {
        let comma = if i + 1 < interfaces.len() { "," } else { "" };
        let triangles: Vec<String> = list
            .iter()
            .map(|t| {
                let n = t.map(|v| numbering.get(&v).copied().unwrap_or(0));
                format!("[{},{},{}]", n[0], n[1], n[2])
            })
            .collect();
        let _ = writeln!(
            out,
            "  {{\"a\": {a}, \"b\": {b}, \"triangles\": [{}]}}{comma}",
            triangles.join(",")
        );
    }
    let joined: Vec<&TendonRule> = tendons.iter().filter(|t| names.contains(&t.name)).collect();
    let has_more = !joined.is_empty() || !built.obstacles.is_empty();
    let _ = writeln!(out, " ]{}", if has_more { "," } else { "" });
    if has_more {
        let _ = writeln!(out, " \"joined\": [");
        for (i, t) in joined.iter().enumerate() {
            let comma = if i + 1 < joined.len() { "," } else { "" };
            let ending: Vec<String> = t.ending_on_it.iter().map(|m| quote(m)).collect();
            let _ = writeln!(
                out,
                "  {{\"label\": {}, \"into\": {}, \"ending_on_it\": [{}]}}{comma}",
                quote(&t.name),
                quote(&t.carried_by),
                ending.join(", ")
            );
        }
        let _ = writeln!(out, " ],");
        let _ = writeln!(out, " \"obstacles\": [");
        for (i, o) in built.obstacles.iter().enumerate() {
            let comma = if i + 1 < built.obstacles.len() {
                ","
            } else {
                ""
            };
            let vertices: Vec<String> = o
                .vertices
                .iter()
                .map(|&v| {
                    let w = atlas_to_world(v);
                    format!("[{}, {}, {}]", rounded(w[0]), rounded(w[1]), rounded(w[2]))
                })
                .collect();
            let triangles: Vec<String> = o
                .triangles
                .iter()
                .map(|t| format!("[{},{},{}]", t[0], t[1], t[2]))
                .collect();
            let _ = writeln!(
                out,
                "  {{\"name\": {}, \"tissue\": {}, \"carried_by\": {}, \"source\": {},\n   \"vertices\": [{}],\n   \"triangles\": [{}]}}{comma}",
                quote(&o.name),
                quote(&o.tissue),
                quote(&o.carried_by),
                quote(&o.source),
                vertices.join(", "),
                triangles.join(",")
            );
        }
        let _ = writeln!(out, " ]");
    }
    let _ = writeln!(out, "}}");
    Ok(out)
}
