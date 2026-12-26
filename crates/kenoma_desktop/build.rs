//! Packs the atlas's surfaces for the dissection view (`src/dissect`).
//!
//! The sources are the committed atlas files and their manifests
//! (`models/atlas/bodyparts3d`) and the arm specification
//! (`models/arm/spec.toml`), which says which surface each of the model's
//! muscles was measured from. Read at run time, 32 MB of OBJ text would have
//! to be found on disk and parsed; packed, the program carries them itself.
//!
//! Written to `OUT_DIR`:
//! - `atlas.bin`: for each surface, its vertices (three little-endian `f32`,
//!   atlas millimetres, corners at one position merged) then its triangles
//!   (three little-endian `u32`);
//! - `atlas.json`: for each surface, what the manifests say of it and how
//!   many vertices and triangles it has, in the same order; the mesh of each
//!   muscle of the model; the nerves that drive each muscle
//!   (`models/arm/nerves/muscle-supply.toml`) and the
//!   courses of their branches (`branches.json`, `shoulder-nerves.json` and `muscle-nerves.json` beside it); the muscle
//!   the atlas lacks (`models/arm/muscles/latissimus.json`); and the citation of every registered source the
//!   model's files name (`reference/sources`).

use std::collections::{BTreeSet, HashMap};
use std::error::Error;
use std::fs;
use std::path::Path;

use serde_json::{json, Map, Value};

type Built<T> = Result<T, Box<dyn Error>>;

const RELEASE: &str = "release4.0_isa_obj99";

struct Surface {
    vertices: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
    /// Which vertex each vertex of the file became.
    remap: Vec<u32>,
}

impl Surface {
    /// Puts vertices, by their numbers in the file, in new places, joins to
    /// the surface what the change adds, and makes one vertex of all that now
    /// lie in one place, so that a closed surface stays closed.
    fn reshape(&mut self, change: &Value) -> Built<()> {
        let numbers: Vec<usize> = serde_json::from_value(json!(list(change, "vertices")?))?;
        let points: Vec<[f32; 3]> = serde_json::from_value(json!(list(change, "points_mm")?))?;
        if numbers.len() != points.len() {
            return Err("a reshaped surface has not one point for each vertex".into());
        }
        for (number, point) in numbers.into_iter().zip(points) {
            let vertex = *self.remap.get(number).ok_or("no such vertex to move")?;
            *self
                .vertices
                .get_mut(usize::try_from(vertex)?)
                .ok_or("no such vertex to move")? = point;
        }
        if let Some(added) = change.get("added") {
            let first = u32::try_from(self.vertices.len())?;
            let points: Vec<[f32; 3]> = serde_json::from_value(json!(list(added, "points_mm")?))?;
            let faces: Vec<[u32; 3]> = serde_json::from_value(json!(list(added, "triangles")?))?;
            self.vertices.extend(points);
            self.triangles
                .extend(faces.into_iter().map(|t| t.map(|i| i + first)));
        }
        let mut merged: HashMap<[u32; 3], u32> = HashMap::new();
        let (mut kept, mut now) = (Vec::new(), Vec::new());
        for &vertex in &self.vertices {
            let next = u32::try_from(kept.len())?;
            let index = *merged.entry(vertex.map(f32::to_bits)).or_insert(next);
            if index == next {
                kept.push(vertex);
            }
            now.push(index);
        }
        let mut triangles = Vec::with_capacity(self.triangles.len());
        for triangle in &self.triangles {
            let mut corners = [0; 3];
            for (corner, &old) in corners.iter_mut().zip(triangle) {
                *corner = *now
                    .get(usize::try_from(old)?)
                    .ok_or("no such vertex in a reshaped surface")?;
            }
            let [a, b, c] = corners;
            if a != b && b != c && c != a {
                triangles.push(corners);
            }
        }
        (self.vertices, self.triangles) = (kept, triangles);
        self.remap.clear();
        Ok(())
    }
}

fn read_obj(path: &Path) -> Built<Surface> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let malformed = || format!("{}: malformed record", path.display());
    let mut vertices = Vec::new();
    let mut merged: HashMap<[u32; 3], u32> = HashMap::new();
    let mut remap = Vec::new();
    let mut triangles = Vec::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let mut at = [0.0_f32; 3];
                for value in &mut at {
                    *value = parts.next().ok_or_else(malformed)?.parse()?;
                }
                let next = u32::try_from(vertices.len())?;
                let index = *merged.entry(at.map(f32::to_bits)).or_insert(next);
                if index == next {
                    vertices.push(at);
                }
                remap.push(index);
            }
            Some("f") => {
                let mut corners = Vec::new();
                for token in parts {
                    let number: usize = token.split('/').next().ok_or_else(malformed)?.parse()?;
                    let index = number.checked_sub(1).ok_or_else(malformed)?;
                    corners.push(*remap.get(index).ok_or_else(malformed)?);
                }
                // A face with more corners is cut into triangles about its
                // first corner, as `biomech::geometry::obj` does.
                for pair in corners.get(1..).unwrap_or_default().windows(2) {
                    if let (Some(&a), &[b, c]) = (corners.first(), pair) {
                        if a != b && b != c && c != a {
                            triangles.push([a, b, c]);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if triangles.is_empty() {
        return Err(format!("{}: no triangles", path.display()).into());
    }
    Ok(Surface {
        vertices,
        triangles,
        remap,
    })
}

fn read_json(path: &Path) -> Built<Value> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(serde_json::from_str(&text)?)
}

fn list<'a>(value: &'a Value, key: &str) -> Built<&'a Vec<Value>> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("no list `{key}`").into())
}

fn text<'a>(value: &'a Value, key: &str) -> Built<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("no text `{key}` in {value}").into())
}

/// Every table in `value` that names a muscle and the surface it was
/// measured from, wherever the specification keeps it.
fn muscle_meshes(value: &toml::Value, found: &mut Vec<Value>) {
    match value {
        toml::Value::Table(table) => {
            if let (Some(name), Some(mesh)) = (
                table.get("name").and_then(toml::Value::as_str),
                table.get("mesh").and_then(toml::Value::as_str),
            ) {
                found.push(json!({ "muscle": name, "mesh": mesh }));
            }
            table.values().for_each(|v| muscle_meshes(v, found));
        }
        toml::Value::Array(items) => items.iter().for_each(|v| muscle_meshes(v, found)),
        _ => {}
    }
}

/// Every text kept under a `source` key anywhere in `value`.
fn source_ids(value: &Value, found: &mut BTreeSet<String>) {
    match value {
        Value::Object(fields) => {
            if let Some(id) = fields.get("source").and_then(Value::as_str) {
                found.insert(id.to_owned());
            }
            fields.values().for_each(|v| source_ids(v, found));
        }
        Value::Array(items) => items.iter().for_each(|v| source_ids(v, found)),
        _ => {}
    }
}

/// The citation, DOI and reading state of each registered source in `wanted`.
fn citations(registry: &Path, wanted: &BTreeSet<String>) -> Built<Map<String, Value>> {
    let mut files: Vec<_> = fs::read_dir(registry)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<_, _>>()?;
    files.retain(|path| path.extension().is_some_and(|e| e == "toml"));
    files.sort();
    let mut found = Map::new();
    for path in files {
        let table: toml::Table = toml::from_str(&fs::read_to_string(&path)?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        for (id, entry) in &table {
            if !wanted.contains(id) {
                continue;
            }
            let field = |key: &str| {
                entry.get(key).map(|v| match v {
                    toml::Value::String(text) => text.clone(),
                    other => other.to_string(),
                })
            };
            let citation = field("citation").or_else(|| {
                Some(format!(
                    "{} ({}). {}. {}.",
                    field("authors")?,
                    field("year")?,
                    field("title")?,
                    field("venue")?
                ))
            });
            found.insert(
                id.clone(),
                json!({ "citation": citation, "doi": field("doi"), "read": field("read") }),
            );
        }
    }
    Ok(found)
}

fn main() -> Built<()> {
    let models = Path::new(&std::env::var("CARGO_MANIFEST_DIR")?).join("../../models");
    let atlas = models.join("atlas/bodyparts3d");
    let spec = models.join("arm/spec.toml");
    let vessels = atlas.join("vessels_interim");
    let registry = models.join("../reference/sources");
    let supply = models.join("arm/nerves/muscle-supply.toml");
    let branches = ["branches", "shoulder-nerves", "muscle-nerves"]
        .map(|n| models.join(format!("arm/nerves/{n}.json")));
    let cited = [
        "arm",
        "ligaments",
        "cartilage",
        "volume/arm-voxels",
        "volume/finger-voxels",
        "volume/back-voxels",
    ]
    .map(|n| models.join(format!("arm/{n}.json")));
    let joined = [
        "shoulder-ligaments",
        "hand-ligaments",
        "wrist-ligaments",
        "collarbone-ligaments",
        "joint-cartilage",
        "bursae",
        "extensor-hoods",
        "finger-flexors",
        "finger-retinacula",
        "../volume/finger-nails",
    ]
    .map(|part| models.join(format!("arm/ligaments/{part}.json")));
    let built = models.join("arm/muscles/latissimus.json");
    println!("cargo:rerun-if-changed=build.rs");
    for path in [
        &atlas.join("manifest.json"),
        &atlas.join("original").join(RELEASE),
        &vessels,
        &spec,
        &supply,
        &registry,
        &built,
    ]
    .into_iter()
    .chain(&cited)
    .chain(&branches)
    .chain(&joined)
    {
        println!("cargo:rerun-if-changed={}", path.display());
    }

    // The atlas's surfaces that the joined files give new ends.
    let mut reshaped: HashMap<String, Value> = HashMap::new();
    for file in &joined {
        for change in read_json(file)?
            .get("reshaped")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            reshaped.insert(text(change, "id")?.to_owned(), change.clone());
        }
    }

    let mut packed: Vec<u8> = Vec::new();
    let mut entries = Vec::new();
    let mut add = |path: &Path, mut entry: Value| -> Built<()> {
        let mut surface = read_obj(path)?;
        let change = reshaped.get(text(&entry, "id")?);
        if let Some(change) = change {
            surface.reshape(change)?;
        }
        for vertex in &surface.vertices {
            vertex
                .iter()
                .for_each(|x| packed.extend_from_slice(&x.to_le_bytes()));
        }
        for triangle in &surface.triangles {
            triangle
                .iter()
                .for_each(|i| packed.extend_from_slice(&i.to_le_bytes()));
        }
        if let Some(fields) = entry.as_object_mut() {
            fields.insert("vertices".into(), json!(surface.vertices.len()));
            fields.insert("triangles".into(), json!(surface.triangles.len()));
            if let Some(why) = change.and_then(|c| c.get("provenance")) {
                fields.insert("reshaped".into(), why.clone());
            }
        }
        entries.push(entry);
        Ok(())
    };

    for element in list(&read_json(&atlas.join("manifest.json"))?, "elements")? {
        if text(element, "release")? != RELEASE {
            continue;
        }
        add(
            &atlas.join(text(element, "path")?),
            json!({
                "id": text(element, "file_id")?,
                "name": text(element, "structure")?,
                "concept": text(element, "concept_id")?,
                "kind": text(element, "group")?,
                "part": text(element, "subgroup")?,
            }),
        )?;
    }
    for file in list(&read_json(&vessels.join("manifest.json"))?, "files")? {
        let name = text(file, "file")?;
        add(
            &vessels.join(name),
            json!({
                "id": name.trim_end_matches(".obj"),
                "name": text(file, "english_name")?,
                "concept": file.get("concept_id").and_then(Value::as_str),
                "kind": text(file, "kind")?,
                "part": "vessels",
                "generated": file.get("generated").is_some(),
            }),
        )?;
    }

    let specification: toml::Value = toml::from_str(&fs::read_to_string(&spec)?)?;
    let mut muscles = Vec::new();
    muscle_meshes(&specification, &mut muscles);

    let mut wanted = BTreeSet::new();
    for path in &cited {
        source_ids(&read_json(path)?, &mut wanted);
    }
    let mut drawn = Vec::new();
    for path in &branches {
        let file = read_json(path)?;
        source_ids(&file, &mut wanted);
        drawn.extend(list(&file, "branches")?.iter().cloned());
    }
    let mut bodies = Vec::new();
    for file in &joined {
        let file = read_json(file)?;
        source_ids(&file, &mut wanted);
        bodies.extend(list(&file, "bodies")?.iter().cloned());
    }
    let built = read_json(&built)?;
    source_ids(&built, &mut wanted);
    let built = list(&built, "bodies")?;
    for body in built {
        for unit in list(body, "units")? {
            muscles.push(json!({ "muscle": unit, "mesh": text(body, "id")? }));
        }
    }
    let supply: Value = toml::from_str(&fs::read_to_string(&supply)?)?;
    source_ids(&supply, &mut wanted);
    let sources = citations(&registry, &wanted)?;

    let out = std::env::var("OUT_DIR")?;
    let out = Path::new(&out);
    fs::write(out.join("atlas.bin"), packed)?;
    fs::write(
        out.join("atlas.json"),
        serde_json::to_string(&json!({
            "surfaces": entries,
            "muscles": muscles,
            "sources": sources,
            "supply": supply,
            "branches": drawn,
            "joined": bodies,
            "built": built,
        }))?,
    )?;
    Ok(())
}
