//! Closed test surfaces with known measures, shared by the tissue tests.

#![allow(dead_code)] // each test file uses the shapes it needs

use std::collections::HashMap;
use std::error::Error;
use std::f64::consts::PI;

use biomech::geometry::mesh::TriangleMesh;
use nalgebra::Vector3;

pub type MeshResult = Result<TriangleMesh, Box<dyn Error>>;

/// A circle of surface vertices: `centre + radius (cos φ u + sin φ v)`.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub centre: Vector3<f64>,
    pub u: Vector3<f64>,
    pub v: Vector3<f64>,
    pub radius: f64,
}

/// The closed surface through `rings` in order, each with `segments`
/// vertices, closed at each end by a fan of triangles to an apex.
pub fn swept(
    rings: &[Ring],
    segments: usize,
    start_apex: Vector3<f64>,
    end_apex: Vector3<f64>,
) -> MeshResult {
    let mut vertices = Vec::new();
    for ring in rings {
        for s in 0..segments {
            let phi = 2.0 * PI * s as f64 / segments as f64;
            vertices.push(ring.centre + (ring.u * phi.cos() + ring.v * phi.sin()) * ring.radius);
        }
    }
    let (start, end) = (vertices.len() as u32, vertices.len() as u32 + 1);
    vertices.push(start_apex);
    vertices.push(end_apex);
    let at = |ring: usize, s: usize| (ring * segments + s % segments) as u32;
    let mut triangles = Vec::new();
    for ring in 0..rings.len() - 1 {
        for s in 0..segments {
            triangles.push([at(ring, s), at(ring, s + 1), at(ring + 1, s + 1)]);
            triangles.push([at(ring, s), at(ring + 1, s + 1), at(ring + 1, s)]);
        }
    }
    let last = rings.len() - 1;
    for s in 0..segments {
        triangles.push([start, at(0, s + 1), at(0, s)]);
        triangles.push([end, at(last, s), at(last, s + 1)]);
    }
    let mesh = TriangleMesh::new(vertices, triangles)?;
    Ok(if mesh.signed_volume() < 0.0 {
        mesh.flipped()
    } else {
        mesh
    })
}

/// A body of revolution about the z axis with flat ends: a ring of radius
/// `radius(z)` at each of `heights`.
pub fn revolved(heights: &[f64], radius: impl Fn(f64) -> f64, segments: usize) -> MeshResult {
    let rings: Vec<Ring> = heights
        .iter()
        .map(|&z| Ring {
            centre: Vector3::new(0.0, 0.0, z),
            u: Vector3::x(),
            v: Vector3::y(),
            radius: radius(z),
        })
        .collect();
    let (first, last) = (heights[0], heights[heights.len() - 1]);
    swept(
        &rings,
        segments,
        Vector3::new(0.0, 0.0, first),
        Vector3::new(0.0, 0.0, last),
    )
}

/// `count + 1` evenly spaced values from `from` to `to`.
pub fn evenly(from: f64, to: f64, count: usize) -> Vec<f64> {
    (0..=count)
        .map(|i| from + (to - from) * i as f64 / count as f64)
        .collect()
}

/// A sphere centred on the origin.
pub fn sphere(radius: f64, bands: usize, segments: usize) -> MeshResult {
    let rings: Vec<Ring> = (1..bands)
        .map(|band| {
            let polar = PI * band as f64 / bands as f64;
            Ring {
                centre: Vector3::new(0.0, 0.0, -radius * polar.cos()),
                u: Vector3::x(),
                v: Vector3::y(),
                radius: radius * polar.sin(),
            }
        })
        .collect();
    swept(
        &rings,
        segments,
        Vector3::new(0.0, 0.0, -radius),
        Vector3::new(0.0, 0.0, radius),
    )
}

/// A tube of circular section `tube_radius` whose centreline is an arc of
/// radius `bend_radius` about the y axis, from angle 0 (on the x axis) to
/// `angle`, with flat ends.
pub fn bent_tube(
    bend_radius: f64,
    tube_radius: f64,
    angle: f64,
    rings: usize,
    segments: usize,
) -> MeshResult {
    let radial = |theta: f64| Vector3::new(theta.cos(), 0.0, theta.sin());
    let list: Vec<Ring> = evenly(0.0, angle, rings)
        .into_iter()
        .map(|theta| Ring {
            centre: radial(theta) * bend_radius,
            u: radial(theta),
            v: Vector3::y(),
            radius: tube_radius,
        })
        .collect();
    swept(
        &list,
        segments,
        radial(0.0) * bend_radius,
        radial(angle) * bend_radius,
    )
}

/// The surface of the box from `min` to `min + size`, each face divided into
/// a grid of `divisions` squares along the box's axes. The squares are cut
/// into triangles along the diagonal that points towards the middle of the
/// face, so that with even divisions the surface, and the area that belongs
/// to each vertex, is symmetric about the box's middle planes.
pub fn box_surface(min: Vector3<f64>, size: Vector3<f64>, divisions: [usize; 3]) -> MeshResult {
    let mut index_of: HashMap<[usize; 3], u32> = HashMap::new();
    let mut vertices = Vec::new();
    let mut vertex = |grid: [usize; 3]| -> u32 {
        *index_of.entry(grid).or_insert_with(|| {
            vertices.push(
                min + Vector3::new(
                    size.x * grid[0] as f64 / divisions[0] as f64,
                    size.y * grid[1] as f64 / divisions[1] as f64,
                    size.z * grid[2] as f64 / divisions[2] as f64,
                ),
            );
            (vertices.len() - 1) as u32
        })
    };
    let mut triangles = Vec::new();
    for axis in 0..3 {
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        for side in [0, divisions[axis]] {
            for i in 0..divisions[a] {
                for j in 0..divisions[b] {
                    let mut corner = |di: usize, dj: usize| {
                        let mut grid = [0; 3];
                        grid[axis] = side;
                        grid[a] = i + di;
                        grid[b] = j + dj;
                        vertex(grid)
                    };
                    let quad = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                    // Seen from outside the corners must run counter-clockwise.
                    let quad = if side == 0 {
                        [quad[0], quad[3], quad[2], quad[1]]
                    } else {
                        quad
                    };
                    let first_half = |index: usize, count: usize| 2 * index < count;
                    if first_half(i, divisions[a]) == first_half(j, divisions[b]) {
                        triangles.push([quad[0], quad[1], quad[2]]);
                        triangles.push([quad[0], quad[2], quad[3]]);
                    } else {
                        triangles.push([quad[0], quad[1], quad[3]]);
                        triangles.push([quad[1], quad[2], quad[3]]);
                    }
                }
            }
        }
    }
    Ok(TriangleMesh::new(vertices, triangles)?)
}
