//! Binary little-endian PLY, as stage 1 writes its bone surfaces
//! (`tools/research/ownmesh1/mesh.py`), and as the shape model writes its
//! own: float vertex properties, the first three `x y z`, then a list of
//! triangle corners per face.
//!
//! The reader accepts only that form (any number of float vertex
//! properties, faces as `uchar` counts of 3 with `int` or `uint`
//! indices) and checks every count against the bytes present before it
//! allocates, so a short or malformed file is an error, never a panic.

use nalgebra::Vector3;

use biomech::geometry::mesh::{MeshError, TriangleMesh};

/// Why a PLY file could not be read or written.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum PlyError {
    #[error("the file does not start with a PLY header ending in `end_header`")]
    NoHeader,
    #[error("only `format binary_little_endian 1.0` is read, not `{0}`")]
    Format(String),
    #[error("unsupported header line `{0}`")]
    Header(String),
    #[error("the vertex element must start with float properties x, y and z")]
    Coordinates,
    #[error("the body holds {found} bytes where the header promises at least {needed}")]
    Truncated { needed: usize, found: usize },
    #[error("face {face} has {count} corners; only triangles are read")]
    NotTriangle { face: usize, count: u8 },
    #[error("a vertex table needs one name per column and {expected} values, not {found}")]
    Table { expected: usize, found: usize },
    #[error(transparent)]
    Mesh(#[from] MeshError),
}

/// A surface read from PLY, with every vertex property kept.
#[derive(Clone, Debug)]
pub struct Ply {
    pub mesh: TriangleMesh,
    /// The header's comment lines, without the `comment ` prefix.
    pub comments: Vec<String>,
    /// Names of the vertex properties, `x`, `y`, `z` first.
    pub properties: Vec<String>,
    /// The vertex properties, one row of `properties.len()` values per
    /// vertex.
    pub values: Vec<f32>,
}

impl Ply {
    /// The column of vertex property `name`, if present.
    pub fn column(&self, name: &str) -> Option<Vec<f32>> {
        let width = self.properties.len();
        let index = self.properties.iter().position(|p| p == name)?;
        Some(
            self.values
                .chunks_exact(width)
                .map(|row| row[index])
                .collect(),
        )
    }
}

/// Reads a binary PLY surface (see the module description).
pub fn read(bytes: &[u8]) -> Result<Ply, PlyError> {
    const END: &[u8] = b"end_header\n";
    let end = bytes
        .windows(END.len())
        .position(|w| w == END)
        .ok_or(PlyError::NoHeader)?;
    let header = std::str::from_utf8(&bytes[..end]).map_err(|_| PlyError::NoHeader)?;
    let body = &bytes[end + END.len()..];
    let mut lines = header.lines();
    if lines.next() != Some("ply") {
        return Err(PlyError::NoHeader);
    }
    let mut comments = Vec::new();
    let mut properties = Vec::new();
    let (mut vertices, mut faces) = (0usize, 0usize);
    let mut index_is_signed = true;
    let mut element = "";
    for line in lines {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            ["format", rest @ ..] => {
                if rest != ["binary_little_endian", "1.0"] {
                    return Err(PlyError::Format(rest.join(" ")));
                }
            }
            ["comment", ..] => comments.push(line.trim_start_matches("comment ").to_string()),
            ["element", "vertex", n] => {
                element = "vertex";
                vertices = n.parse().map_err(|_| PlyError::Header(line.into()))?;
            }
            ["element", "face", n] => {
                element = "face";
                faces = n.parse().map_err(|_| PlyError::Header(line.into()))?;
            }
            ["property", "float", name] if element == "vertex" => {
                properties.push((*name).to_string());
            }
            ["property", "list", "uchar", kind, _] if element == "face" => {
                index_is_signed = match *kind {
                    "int" => true,
                    "uint" => false,
                    _ => return Err(PlyError::Header(line.into())),
                };
            }
            [] => {}
            _ => return Err(PlyError::Header(line.into())),
        }
    }
    if properties.len() < 3 || properties[..3] != ["x", "y", "z"] {
        return Err(PlyError::Coordinates);
    }
    let width = properties.len();
    let vertex_bytes = vertices.saturating_mul(width).saturating_mul(4);
    let needed = vertex_bytes.saturating_add(faces.saturating_mul(13));
    if body.len() < needed {
        return Err(PlyError::Truncated {
            needed,
            found: body.len(),
        });
    }
    let float = |at: usize| {
        let mut b = [0u8; 4];
        b.copy_from_slice(&body[at..at + 4]);
        f32::from_le_bytes(b)
    };
    let values: Vec<f32> = (0..vertices * width).map(|i| float(4 * i)).collect();
    let positions = values
        .chunks_exact(width)
        .map(|row| Vector3::new(row[0] as f64, row[1] as f64, row[2] as f64))
        .collect();
    let mut triangles = Vec::with_capacity(faces);
    let mut at = vertex_bytes;
    for face in 0..faces {
        let count = body[at];
        if count != 3 {
            return Err(PlyError::NotTriangle { face, count });
        }
        let mut corners = [0u32; 3];
        for (k, corner) in corners.iter_mut().enumerate() {
            let mut b = [0u8; 4];
            b.copy_from_slice(&body[at + 1 + 4 * k..at + 5 + 4 * k]);
            // A negative signed index cannot name a vertex; mapping it to
            // u32::MAX makes `TriangleMesh::new` reject it.
            *corner = if index_is_signed {
                u32::try_from(i32::from_le_bytes(b)).unwrap_or(u32::MAX)
            } else {
                u32::from_le_bytes(b)
            };
        }
        triangles.push(corners);
        at += 13;
    }
    Ok(Ply {
        mesh: TriangleMesh::new(positions, triangles)?,
        comments,
        properties,
        values,
    })
}

/// Writes a binary PLY surface: the vertex table (`properties`, whose
/// first three are `x y z`, and one row of values per vertex) and the
/// triangles, with `comments` in the header.
pub fn write(
    comments: &[String],
    properties: &[String],
    values: &[f32],
    triangles: &[[u32; 3]],
) -> Result<Vec<u8>, PlyError> {
    if properties.len() < 3 || properties[..3] != ["x", "y", "z"] {
        return Err(PlyError::Coordinates);
    }
    if !values.len().is_multiple_of(properties.len()) {
        return Err(PlyError::Table {
            expected: properties.len() * (values.len() / properties.len() + 1),
            found: values.len(),
        });
    }
    let vertices = values.len() / properties.len();
    let mut out = String::from("ply\nformat binary_little_endian 1.0\n");
    for c in comments {
        out.push_str(&format!("comment {c}\n"));
    }
    out.push_str(&format!("element vertex {vertices}\n"));
    for p in properties {
        out.push_str(&format!("property float {p}\n"));
    }
    out.push_str(&format!(
        "element face {}\nproperty list uchar int vertex_indices\nend_header\n",
        triangles.len()
    ));
    let mut bytes = out.into_bytes();
    for v in values {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    for t in triangles {
        bytes.push(3);
        for &i in t {
            bytes.extend_from_slice(&i.to_le_bytes());
        }
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_written_surface_reads_back_with_its_extra_columns() -> Result<(), PlyError> {
        let names: Vec<String> = ["x", "y", "z", "m1x"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let values = vec![
            0.0, 0.0, 0.0, 1.0, //
            1.0, 0.0, 0.0, 2.0, //
            0.0, 1.0, 0.0, 3.0, //
            0.0, 0.0, 1.0, 4.0,
        ];
        let triangles = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
        let bytes = write(&["test".into()], &names, &values, &triangles)?;
        let ply = read(&bytes)?;
        assert_eq!(ply.mesh.triangles(), triangles.as_slice());
        assert_eq!(ply.comments, vec!["test".to_string()]);
        assert_eq!(ply.column("m1x"), Some(vec![1.0, 2.0, 3.0, 4.0]));
        assert_eq!(ply.mesh.vertices()[1], Vector3::new(1.0, 0.0, 0.0));
        Ok(())
    }

    #[test]
    fn a_short_body_is_an_error() -> Result<(), PlyError> {
        let names: Vec<String> = ["x", "y", "z"].iter().map(|s| s.to_string()).collect();
        let bytes = write(&[], &names, &[0.0; 9], &[[0, 1, 2]])?;
        let cut = &bytes[..bytes.len() - 5];
        assert!(matches!(read(cut), Err(PlyError::Truncated { .. })));
        Ok(())
    }
}
