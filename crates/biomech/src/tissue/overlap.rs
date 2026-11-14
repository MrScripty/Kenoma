//! How far one body's surface lies inside another's, measured on the
//! surfaces themselves.
//!
//! Contact between bodies ([`super::contact::BodyContact`]) reports the
//! depth of the points that carried force: the vertices of one surface,
//! each measured, in the other body's reference shape, to the nearest part
//! of that body's surface. That is the contact's own account. It says
//! nothing about a vertex the contact did not find, about the surface
//! between vertices, or about a vertex that lies deep behind one face of
//! the other body but close to another face (beside an edge, where the
//! nearest surface is not the one it came in through).
//!
//! This module is the independent measure: the deformed surface of the
//! second body is taken as it is drawn (its embedded vertices and its
//! triangles), and sample points of the first body's deformed surface are
//! tested against it with the generalized winding number (inside or not)
//! and the exact distance to its triangles. Nothing of the contact's
//! machinery is used, so it can be set beside the contact's report.

use nalgebra::Vector3;

use crate::geometry::bvh::BvhError;
use crate::geometry::mesh::{MeshError, TriangleMesh};
use crate::geometry::winding::WindingTree;

/// Why an overlap could not be measured.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum OverlapError {
    #[error(transparent)]
    Mesh(#[from] MeshError),
    #[error(transparent)]
    Tree(#[from] BvhError),
}

/// How far sample points of one surface lie inside another body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceOverlap {
    /// Greatest distance of an inside sample from the other body's
    /// surface, in metres; zero when no sample is inside.
    pub deepest: f64,
    /// Where that sample is.
    pub at: Vector3<f64>,
    /// Number of samples inside, and number tested.
    pub inside: usize,
    pub tested: usize,
}

/// Sample points of a triangulated surface: its vertices, then the centre
/// of each triangle. The centres catch an overlap that lies between
/// vertices, as beside the rim of a flat end.
pub fn surface_samples(vertices: &[Vector3<f64>], triangles: &[[u32; 3]]) -> Vec<Vector3<f64>> {
    let mut samples = vertices.to_vec();
    for corners in triangles {
        let centre = corners
            .iter()
            .filter_map(|&corner| vertices.get(corner as usize))
            .sum::<Vector3<f64>>()
            / 3.0;
        samples.push(centre);
    }
    samples
}

/// A deformed closed surface prepared for inside tests.
pub struct DeformedSurface {
    tree: WindingTree,
}

impl DeformedSurface {
    /// The surface with vertices at `vertices` joined by `triangles`.
    pub fn new(vertices: &[Vector3<f64>], triangles: &[[u32; 3]]) -> Result<Self, OverlapError> {
        let mesh = TriangleMesh::new(vertices.to_vec(), triangles.to_vec())?;
        Ok(Self {
            tree: WindingTree::new(&mesh)?,
        })
    }

    /// How far `point` is inside the surface, in metres; zero outside it.
    pub fn depth(&self, point: &Vector3<f64>) -> f64 {
        if self.tree.bvh().bounds().contains(point) && self.tree.inside(point) {
            self.tree.bvh().closest_point(point).distance
        } else {
            0.0
        }
    }

    /// How far the `samples` of another surface lie inside this one.
    pub fn overlap_of(&self, samples: &[Vector3<f64>]) -> SurfaceOverlap {
        let mut found = SurfaceOverlap {
            deepest: 0.0,
            at: Vector3::zeros(),
            inside: 0,
            tested: samples.len(),
        };
        for sample in samples {
            let depth = self.depth(sample);
            if depth > 0.0 {
                found.inside += 1;
                if depth > found.deepest {
                    found.deepest = depth;
                    found.at = *sample;
                }
            }
        }
        found
    }
}
