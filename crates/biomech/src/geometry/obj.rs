//! Reading and writing triangle meshes as Wavefront OBJ text.
//!
//! Only the part of the format that describes a polygon surface is read:
//! `v` records (vertex positions) and `f` records (faces). Everything else,
//! including normals, texture coordinates, groups and materials, is skipped.
//! The crate does no file access, so both directions work on text. With only
//! two kinds of record to read, they are read here rather than through a
//! general OBJ library: the crate gains no dependency, and every error can
//! name the line it came from.
//!
//! The format is the one described in the Wavefront *Advanced Visualizer*
//! manual, appendix B1 ("Object Files"). The points that matter here:
//!
//! - A face lists its corners as `v`, `v/vt`, `v//vn` or `v/vt/vn`, where `v`
//!   is a vertex number. Numbers start at 1. A negative number counts back
//!   from the most recent vertex, so `-1` is the last vertex defined before
//!   that face.
//! - A face may have more than three corners. It is cut into triangles that
//!   all share its first corner, which is correct for convex faces.
//! - `#` starts a comment, and a line ending in `\` continues on the next.

use std::fmt::Write as _;

use nalgebra::Vector3;

use super::mesh::{MeshError, TriangleMesh};

/// Why OBJ text could not be read. Lines are numbered from 1.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ObjError {
    #[error("line {line}: a vertex needs three coordinates, found {found}")]
    VertexTooShort { line: usize, found: usize },
    #[error("line {line}: `{token}` is not a number")]
    InvalidNumber { line: usize, token: String },
    #[error("line {line}: a vertex coordinate is not finite")]
    NonFiniteVertex { line: usize },
    #[error("line {line}: a face needs at least three corners, found {found}")]
    FaceTooShort { line: usize, found: usize },
    #[error("line {line}: `{token}` is not a face corner such as `7`, `7/2`, `7//3` or `7/2/3`")]
    InvalidFaceCorner { line: usize, token: String },
    #[error("line {line}: a face refers to vertex {index}, which the file does not define")]
    UndefinedVertex { line: usize, index: i64 },
}

/// Reads the surface described by OBJ text.
///
/// A face may refer to a vertex defined later in the file by a positive
/// number; a negative number can only reach vertices defined before it.
/// Text without faces gives a mesh without triangles.
pub fn parse_obj(text: &str) -> Result<TriangleMesh, ObjError> {
    let mut reader = Reader::default();
    // Some editors put a byte-order mark in front of the first record, which
    // would otherwise hide it.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // A record continued over several lines is reported at its first line.
    let mut record = String::new();
    let mut record_line = 0;
    for (index, line) in text.lines().enumerate() {
        let line = line.find('#').map_or(line, |comment| &line[..comment]);
        if record.is_empty() {
            record_line = index + 1;
        }
        match line.trim_end().strip_suffix('\\') {
            Some(continued) => {
                record.push_str(continued);
                record.push(' ');
            }
            None => {
                record.push_str(line);
                reader.read(&record, record_line)?;
                record.clear();
            }
        }
    }
    reader.read(&record, record_line)?;
    reader.finish()
}

/// Writes the mesh as OBJ text: one `v` record per vertex and one `f` record
/// per triangle. Coordinates are written with as many digits as it takes to
/// read back exactly the same numbers.
pub fn to_obj(mesh: &TriangleMesh) -> String {
    let mut text = String::new();
    // Writing to a `String` cannot fail.
    for vertex in mesh.vertices() {
        let _ = writeln!(text, "v {} {} {}", vertex.x, vertex.y, vertex.z);
    }
    for triangle in mesh.triangles() {
        let [a, b, c] = triangle.map(|index| u64::from(index) + 1);
        let _ = writeln!(text, "f {a} {b} {c}");
    }
    text
}

/// The surface read so far, with the line each element came from.
#[derive(Default)]
struct Reader {
    vertices: Vec<Vector3<f64>>,
    vertex_lines: Vec<usize>,
    triangles: Vec<[u32; 3]>,
    triangle_lines: Vec<usize>,
}

impl Reader {
    fn read(&mut self, record: &str, line: usize) -> Result<(), ObjError> {
        let mut fields = record.split_whitespace();
        match fields.next() {
            Some("v") => self.read_vertex(fields, line),
            Some("f") => self.read_face(fields, line),
            _ => Ok(()),
        }
    }

    fn read_vertex<'a>(
        &mut self,
        fields: impl Iterator<Item = &'a str>,
        line: usize,
    ) -> Result<(), ObjError> {
        // Fields after the third (a weight, or a colour some exporters add)
        // do not affect the position.
        let mut coordinates = [0.0; 3];
        let mut found = 0;
        for (slot, token) in coordinates.iter_mut().zip(fields) {
            *slot = token.parse().map_err(|_| ObjError::InvalidNumber {
                line,
                token: token.to_string(),
            })?;
            found += 1;
        }
        if found < 3 {
            return Err(ObjError::VertexTooShort { line, found });
        }
        self.vertices.push(Vector3::from(coordinates));
        self.vertex_lines.push(line);
        Ok(())
    }

    fn read_face<'a>(
        &mut self,
        fields: impl Iterator<Item = &'a str>,
        line: usize,
    ) -> Result<(), ObjError> {
        let corners = fields
            .map(|token| self.corner(token, line))
            .collect::<Result<Vec<u32>, ObjError>>()?;
        if corners.len() < 3 {
            return Err(ObjError::FaceTooShort {
                line,
                found: corners.len(),
            });
        }
        for pair in corners[1..].windows(2) {
            self.triangles.push([corners[0], pair[0], pair[1]]);
            self.triangle_lines.push(line);
        }
        Ok(())
    }

    /// The zero-based vertex index a face corner refers to.
    fn corner(&self, token: &str, line: usize) -> Result<u32, ObjError> {
        let invalid = || ObjError::InvalidFaceCorner {
            line,
            token: token.to_string(),
        };
        let mut parts = token.split('/');
        let number: i64 = parts
            .next()
            .and_then(|part| part.parse().ok())
            .ok_or_else(invalid)?;
        // The texture and normal numbers are not used, but a corner that is
        // not written in one of the four forms is a damaged file.
        let rest: Vec<&str> = parts.collect();
        if rest.len() > 2
            || rest
                .iter()
                .any(|part| !part.is_empty() && part.parse::<i64>().is_err())
        {
            return Err(invalid());
        }
        let defined = i64::try_from(self.vertices.len()).unwrap_or(i64::MAX);
        let index = if number < 0 {
            defined + number
        } else {
            number - 1
        };
        // Catches zero, a negative number reaching before the first vertex,
        // and numbers too large to index anything.
        u32::try_from(index).map_err(|_| ObjError::UndefinedVertex {
            line,
            index: number,
        })
    }

    fn finish(self) -> Result<TriangleMesh, ObjError> {
        let (vertex_lines, triangle_lines) = (self.vertex_lines, self.triangle_lines);
        TriangleMesh::new(self.vertices, self.triangles).map_err(|error| match error {
            MeshError::NonFiniteVertex { vertex } => ObjError::NonFiniteVertex {
                line: vertex_lines[vertex],
            },
            MeshError::IndexOutOfRange {
                triangle, index, ..
            } => ObjError::UndefinedVertex {
                line: triangle_lines[triangle],
                index: i64::from(index) + 1,
            },
        })
    }
}
