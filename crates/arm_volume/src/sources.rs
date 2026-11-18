//! Reading the raw inputs: atlas surfaces and landmarks, the builder's
//! hexahedral bodies, and rows of the measurement tables.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use biomech::geometry::obj::parse_obj;

use crate::VolumeError;

/// The atlas directory, relative to the repository root.
pub const ATLAS: &str = "models/atlas/bodyparts3d";
/// The release-4.0 surfaces within it.
pub const ATLAS_SURFACES: &str = "original/release4.0_isa_obj99";

pub fn read(path: &Path) -> Result<String, VolumeError> {
    std::fs::read_to_string(path).map_err(|source| VolumeError::Read {
        path: path.to_path_buf(),
        source,
    })
}

/// A closed surface in the atlas frame, in millimetres.
#[derive(Clone, Debug)]
pub struct Surface {
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
}

impl Surface {
    /// The enclosed volume by the divergence theorem, mm³ (positive for an
    /// outward surface).
    pub fn signed_volume(&self) -> f64 {
        self.triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| self.vertices[i as usize]);
                (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                    + a[2] * (b[0] * c[1] - b[1] * c[0]))
                    / 6.0
            })
            .sum()
    }
}

/// One atlas surface, as the file has it.
pub fn atlas_surface(root: &Path, id: &str) -> Result<Surface, VolumeError> {
    let path: PathBuf = root
        .join(ATLAS)
        .join(ATLAS_SURFACES)
        .join(format!("{id}.obj"));
    let mesh = parse_obj(&read(&path)?)
        .map_err(|error| VolumeError::Input(format!("{}: {error}", path.display())))?;
    Ok(Surface {
        vertices: mesh.vertices().iter().map(|v| [v.x, v.y, v.z]).collect(),
        triangles: mesh.triangles().to_vec(),
    })
}

/// A position in the model's world frame (metres; x forward, y up, z to the
/// subject's right) in the atlas frame (millimetres; x to the left, y back,
/// z up): the inverse of `arm_builder`'s `world = (−y, z, −x)`.
pub fn world_to_atlas(world: [f64; 3]) -> [f64; 3] {
    [-world[2] * 1e3, -world[0] * 1e3, world[1] * 1e3]
}

/// A position in the atlas frame (mm) in the world frame (m).
pub fn atlas_to_world(atlas: [f64; 3]) -> [f64; 3] {
    [-atlas[1] * 1e-3, atlas[2] * 1e-3, -atlas[0] * 1e-3]
}

/// Hexahedra: their corners and, for each, its eight corners.
pub type Hexahedra = (Vec<[f64; 3]>, Vec<[usize; 8]>);

/// The hexahedra of one part (`layers` of cartilage.json, `structures` of
/// ligaments.json), corners in the atlas frame.
pub fn element_part(root: &Path, file: &str, part: &str) -> Result<Hexahedra, VolumeError> {
    let path = root.join("models").join("arm").join(file);
    let value: serde_json::Value = serde_json::from_str(&read(&path)?)
        .map_err(|error| VolumeError::Input(format!("{}: {error}", path.display())))?;
    let parts = value
        .get("layers")
        .or_else(|| value.get("structures"))
        .and_then(|p| p.as_array())
        .ok_or_else(|| {
            VolumeError::Input(format!("{}: no layers or structures", path.display()))
        })?;
    let found = parts
        .iter()
        .find(|p| p.get("name").and_then(|n| n.as_str()) == Some(part))
        .ok_or_else(|| VolumeError::Input(format!("{}: no part `{part}`", path.display())))?;
    let bad = || VolumeError::Input(format!("{}: part `{part}` is malformed", path.display()));
    let nodes = found
        .get("nodes")
        .and_then(|n| n.as_array())
        .ok_or_else(bad)?
        .iter()
        .map(|n| {
            let xyz: Vec<f64> = n
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
                .unwrap_or_default();
            match xyz.as_slice() {
                [x, y, z] => Ok(world_to_atlas([*x, *y, *z])),
                _ => Err(bad()),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let elements = found
        .get("elements")
        .and_then(|e| e.as_array())
        .ok_or_else(bad)?
        .iter()
        .map(|e| {
            let list = e.get("nodes").unwrap_or(e);
            let corners: Vec<usize> = list
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_u64())
                        .map(|x| x as usize)
                        .collect()
                })
                .unwrap_or_default();
            <[usize; 8]>::try_from(corners.as_slice()).map_err(|_| bad())
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((nodes, elements))
}

/// The atlas landmarks (`landmarks.json`), by name, in the atlas frame (mm).
pub fn landmarks(root: &Path) -> Result<BTreeMap<String, [f64; 3]>, VolumeError> {
    let path = root.join(ATLAS).join("landmarks.json");
    let value: serde_json::Value = serde_json::from_str(&read(&path)?)
        .map_err(|error| VolumeError::Input(format!("{}: {error}", path.display())))?;
    let mut found = BTreeMap::new();
    for entry in value
        .get("landmarks")
        .and_then(|l| l.as_array())
        .into_iter()
        .flatten()
    {
        let (Some(name), Some(at)) = (
            entry.get("landmark").and_then(|n| n.as_str()),
            entry.get("release4_mesh_m").and_then(|p| p.as_array()),
        ) else {
            continue;
        };
        let xyz: Vec<f64> = at.iter().filter_map(|x| x.as_f64()).collect();
        if let [x, y, z] = xyz.as_slice() {
            // A name used for several bones (most proximal point) is not
            // one landmark.
            if found
                .insert(name.to_string(), [x * 1e3, y * 1e3, z * 1e3])
                .is_some()
            {
                found.remove(name);
            }
        }
    }
    Ok(found)
}

/// Splits one CSV record into fields (quotes doubled inside quoted fields).
fn fields(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            ('"', _) => quoted = !quoted,
            (',', false) => out.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    out.push(field);
    out
}

/// One row of a long-format measurement table: its value and source.
#[derive(Clone, Debug)]
pub struct Row {
    pub value: f64,
    pub unit: String,
    pub source_id: String,
}

/// The rows of `file` (relative to the repository root) by (quantity,
/// group).
pub fn table(root: &Path, file: &str) -> Result<BTreeMap<(String, String), Row>, VolumeError> {
    let path = root.join(file);
    let text = read(&path)?;
    let mut lines = text.lines();
    let header = fields(lines.next().unwrap_or_default());
    let column = |name: &str| {
        header
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| VolumeError::Input(format!("{}: no column `{name}`", path.display())))
    };
    let (q, g, v, u, s) = (
        column("quantity")?,
        column("group")?,
        column("value")?,
        column("unit")?,
        column("source_id")?,
    );
    let mut rows = BTreeMap::new();
    for line in lines.filter(|l| !l.trim().is_empty()) {
        let f = fields(line);
        let get = |i: usize| f.get(i).cloned().unwrap_or_default();
        let Ok(value) = get(v).parse::<f64>() else {
            continue;
        };
        rows.insert(
            (get(q), get(g)),
            Row {
                value,
                unit: get(u),
                source_id: get(s),
            },
        );
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quoted_field_keeps_its_commas() {
        assert_eq!(
            fields(r#""a, b",2,"say ""hi""",,x"#),
            vec!["a, b", "2", "say \"hi\"", "", "x"]
        );
    }

    #[test]
    fn the_frames_are_inverse() {
        let p = [12.5, -3.0, 1040.0];
        let back = world_to_atlas(atlas_to_world(p));
        for axis in 0..3 {
            assert!((back[axis] - p[axis]).abs() < 1e-9);
        }
    }
}
