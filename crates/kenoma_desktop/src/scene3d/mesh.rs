//! Triangle mesh data: validation, handles and vertex normals.

// Triangle indices are checked against the vertex count before a mesh is
// accepted (`MeshData::validate`); the loops below then read vertices through
// those indices several hundred thousand times per frame for a deforming
// surface, where a second bounds check per access buys nothing.
#![allow(
    clippy::indexing_slicing,
    reason = "indices are validated once in MeshData::validate before any indexed access"
)]

use glam::Vec3;

/// A triangle surface as plain arrays, borrowed from the caller.
#[derive(Clone, Copy, Debug)]
pub struct MeshData<'a> {
    /// Vertex positions in metres.
    pub positions: &'a [[f32; 3]],
    /// One normal per vertex, or `None` to have them computed from the triangles.
    pub normals: Option<&'a [[f32; 3]]>,
    /// Vertex indices of each triangle.
    pub triangles: &'a [[u32; 3]],
}

/// Why mesh data was rejected.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MeshError {
    #[error("a mesh needs at least one vertex and one triangle")]
    Empty,
    #[error(
        "triangle {triangle} refers to vertex {index}, but the mesh has {vertex_count} vertices"
    )]
    IndexOutOfRange {
        triangle: usize,
        index: u32,
        vertex_count: usize,
    },
    #[error("{normals} normals were supplied for {vertex_count} vertices")]
    NormalCountMismatch { normals: usize, vertex_count: usize },
    #[error(
        "the mesh has {expected} vertices but {received} positions were supplied; \
         use `replace_mesh` to change the vertex count"
    )]
    VertexCountChanged { expected: usize, received: usize },
    #[error(
        "the mesh has {vertex_count} vertices, more than the {limit} the GPU buffers can hold"
    )]
    TooLarge { vertex_count: usize, limit: usize },
    #[error("{colors} colours were supplied for {vertex_count} vertices")]
    ColorCountMismatch { colors: usize, vertex_count: usize },
    #[error("this mesh handle does not refer to a live mesh")]
    UnknownMesh,
}

impl MeshData<'_> {
    /// Checks that the arrays agree with each other.
    pub fn validate(&self) -> Result<(), MeshError> {
        let vertex_count = self.positions.len();
        if vertex_count == 0 || self.triangles.is_empty() {
            return Err(MeshError::Empty);
        }
        if let Some(normals) = self.normals {
            if normals.len() != vertex_count {
                return Err(MeshError::NormalCountMismatch {
                    normals: normals.len(),
                    vertex_count,
                });
            }
        }
        for (triangle, corners) in self.triangles.iter().enumerate() {
            if let Some(index) = corners.iter().find(|i| **i as usize >= vertex_count) {
                return Err(MeshError::IndexOutOfRange {
                    triangle,
                    index: *index,
                    vertex_count,
                });
            }
        }
        Ok(())
    }
}

/// Handle to a mesh held by a [`super::Renderer`]. Handles are not reused: a
/// handle to a removed mesh never refers to a later one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshId {
    pub(crate) slot: u32,
    pub(crate) generation: u32,
}

/// Facts about a live mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshInfo {
    pub vertex_count: usize,
    pub triangle_count: usize,
    /// How many times GPU buffers have been allocated for this mesh. It stays
    /// at 1 for as long as only vertex positions are updated.
    pub buffer_allocations: u32,
    /// Centre of the axis-aligned box around the current vertices; used to
    /// order transparent meshes by distance.
    pub bounds_center: Vec3,
}

/// Writes one unit normal per vertex into `normals`, each the area-weighted
/// average of the normals of the triangles that share the vertex.
///
/// `normals` is resized to match `positions`, so passing the same vector every
/// frame reuses its allocation. Every index in `triangles` must be below
/// `positions.len()`; [`MeshData::validate`] checks this.
///
/// This is one pass over the triangles and one over the vertices, about 15
/// floating-point operations per triangle corner. If it ever shows up in a
/// profile for very large surfaces, the triangle pass can be split by vertex
/// range across threads, or a solver that already has surface normals can
/// supply them directly and skip this step.
pub fn compute_vertex_normals(
    positions: &[[f32; 3]],
    triangles: &[[u32; 3]],
    normals: &mut Vec<[f32; 3]>,
) {
    normals.clear();
    normals.resize(positions.len(), [0.0; 3]);
    for &[a, b, c] in triangles {
        let (a, b, c) = (a as usize, b as usize, c as usize);
        let pa = Vec3::from_array(positions[a]);
        // The cross product's length is twice the triangle's area, which is
        // exactly the weight wanted.
        let weighted = (Vec3::from_array(positions[b]) - pa)
            .cross(Vec3::from_array(positions[c]) - pa)
            .to_array();
        for corner in [a, b, c] {
            let sum = &mut normals[corner];
            sum[0] += weighted[0];
            sum[1] += weighted[1];
            sum[2] += weighted[2];
        }
    }
    for normal in normals.iter_mut() {
        // A vertex used by no triangle, or only by flat-to-nothing ones, gets
        // an arbitrary unit normal so the shader never divides by zero.
        *normal = Vec3::from_array(*normal)
            .try_normalize()
            .unwrap_or(Vec3::Y)
            .to_array();
    }
}

/// Centre of the axis-aligned bounding box of `positions`.
pub(crate) fn bounds_center(positions: &[[f32; 3]]) -> Vec3 {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for position in positions {
        let point = Vec3::from_array(*position);
        min = min.min(point);
        max = max.max(point);
    }
    if positions.is_empty() {
        Vec3::ZERO
    } else {
        (min + max) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];

    #[test]
    fn flat_square_gets_the_same_normal_at_every_vertex() {
        let mut normals = Vec::new();
        compute_vertex_normals(&SQUARE, &[[0, 1, 2], [0, 2, 3]], &mut normals);
        assert_eq!(normals, vec![[0.0, 0.0, 1.0]; 4]);
    }

    #[test]
    fn shared_vertex_normal_is_weighted_by_triangle_area() {
        // Vertex 0 is shared by a triangle in the xy plane with area 0.5
        // (normal +z, cross product length 1) and one in the xz plane with
        // area 1.5 (normal +y, cross product length 3). Sum: (0, 3, 1).
        let positions = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 3.0],
        ];
        let mut normals = Vec::new();
        compute_vertex_normals(&positions, &[[0, 1, 2], [0, 3, 1]], &mut normals);
        let expected = Vec3::new(0.0, 3.0, 1.0).normalize();
        assert!((Vec3::from_array(normals[0]) - expected).length() < 1e-6);
        // Vertex 2 belongs only to the first triangle.
        assert_eq!(normals[2], [0.0, 0.0, 1.0]);
    }

    #[test]
    fn unused_and_degenerate_vertices_still_get_a_unit_normal() {
        let positions = [[0.0; 3], [0.0; 3], [0.0; 3], [5.0, 5.0, 5.0]];
        let mut normals = vec![[9.0; 3]; 7];
        compute_vertex_normals(&positions, &[[0, 1, 2]], &mut normals);
        assert_eq!(normals, vec![[0.0, 1.0, 0.0]; 4]);
    }

    #[test]
    fn validate_reports_what_is_wrong() {
        let good = MeshData {
            positions: &SQUARE,
            normals: None,
            triangles: &[[0, 1, 2], [0, 2, 3]],
        };
        assert_eq!(good.validate(), Ok(()));
        let empty = MeshData {
            triangles: &[],
            ..good
        };
        assert_eq!(empty.validate(), Err(MeshError::Empty));
        let out_of_range = MeshData {
            triangles: &[[0, 1, 2], [0, 2, 4]],
            ..good
        };
        assert_eq!(
            out_of_range.validate(),
            Err(MeshError::IndexOutOfRange {
                triangle: 1,
                index: 4,
                vertex_count: 4
            })
        );
        let short_normals = MeshData {
            normals: Some(&[[0.0, 0.0, 1.0]; 3]),
            ..good
        };
        assert_eq!(
            short_normals.validate(),
            Err(MeshError::NormalCountMismatch {
                normals: 3,
                vertex_count: 4
            })
        );
    }

    #[test]
    fn bounds_center_is_the_middle_of_the_box() {
        assert_eq!(bounds_center(&SQUARE), Vec3::new(0.5, 0.5, 0.0));
        assert_eq!(bounds_center(&[]), Vec3::ZERO);
    }
}
