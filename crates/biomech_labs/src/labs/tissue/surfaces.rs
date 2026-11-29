//! Closed triangle surfaces for the laboratories that build bodies from
//! their surfaces: simple shapes whose volume and sections are known, and
//! one muscle of the anatomy atlas.
//!
//! Every surface is closed and faces outwards, in metres, in the frame the
//! laboratory draws it in (+y up).

use std::f64::consts::PI;

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::obj::parse_obj;
use nalgebra::{Matrix3, Rotation3, Vector3};

use crate::view::MeshAsset;
use crate::LabError;

pub(crate) fn geometry_error(error: impl std::fmt::Display) -> LabError {
    LabError::Model(error.to_string())
}

/// A circle of surface vertices: `centre + radius (cos φ u + sin φ v)`.
#[derive(Clone, Copy)]
pub(super) struct Ring {
    pub(super) centre: Vector3<f64>,
    pub(super) u: Vector3<f64>,
    pub(super) v: Vector3<f64>,
    pub(super) radius: f64,
}

/// The closed surface through `rings` in order, each with `segments`
/// vertices, closed at each end by a fan of triangles to an apex.
pub(super) fn swept(
    rings: &[Ring],
    segments: usize,
    start_apex: Vector3<f64>,
    end_apex: Vector3<f64>,
) -> Result<TriangleMesh, LabError> {
    let mut vertices = Vec::with_capacity(rings.len() * segments + 2);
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
    for ring in 0..rings.len().saturating_sub(1) {
        for s in 0..segments {
            triangles.push([at(ring, s), at(ring, s + 1), at(ring + 1, s + 1)]);
            triangles.push([at(ring, s), at(ring + 1, s + 1), at(ring + 1, s)]);
        }
    }
    let last = rings.len().saturating_sub(1);
    for s in 0..segments {
        triangles.push([start, at(0, s + 1), at(0, s)]);
        triangles.push([end, at(last, s), at(last, s + 1)]);
    }
    let mesh = TriangleMesh::new(vertices, triangles).map_err(geometry_error)?;
    Ok(if mesh.signed_volume() < 0.0 {
        mesh.flipped()
    } else {
        mesh
    })
}

/// `count + 1` evenly spaced values from `from` to `to`.
pub(super) fn evenly(from: f64, to: f64, count: usize) -> Vec<f64> {
    (0..=count)
        .map(|i| from + (to - from) * i as f64 / count.max(1) as f64)
        .collect()
}

/// A body of revolution about the x axis with flat ends: a ring of radius
/// `radius(x)` at each of `stations`.
pub(super) fn revolved(
    stations: &[f64],
    radius: impl Fn(f64) -> f64,
    segments: usize,
) -> Result<TriangleMesh, LabError> {
    let rings: Vec<Ring> = stations
        .iter()
        .map(|&x| Ring {
            centre: Vector3::new(x, 0.0, 0.0),
            u: Vector3::y(),
            v: Vector3::z(),
            radius: radius(x),
        })
        .collect();
    let first = stations.first().copied().unwrap_or(0.0);
    let last = stations.last().copied().unwrap_or(0.0);
    swept(
        &rings,
        segments,
        Vector3::new(first, 0.0, 0.0),
        Vector3::new(last, 0.0, 0.0),
    )
}

/// A ball centred on the origin, with its poles on the x axis.
pub(super) fn ball(radius: f64, bands: usize, segments: usize) -> Result<TriangleMesh, LabError> {
    let rings: Vec<Ring> = (1..bands)
        .map(|band| {
            let polar = PI * band as f64 / bands as f64;
            Ring {
                centre: Vector3::new(-radius * polar.cos(), 0.0, 0.0),
                u: Vector3::y(),
                v: Vector3::z(),
                radius: radius * polar.sin(),
            }
        })
        .collect();
    swept(
        &rings,
        segments,
        Vector3::new(-radius, 0.0, 0.0),
        Vector3::new(radius, 0.0, 0.0),
    )
}

/// A tube of circular section `tube_radius` whose centreline is an arc of
/// radius `bend_radius` about the z axis, from the y axis (angle 0) round to
/// `angle` towards the x axis, with flat ends.
pub(super) fn bent_tube(
    bend_radius: f64,
    tube_radius: f64,
    angle: f64,
    rings: usize,
    segments: usize,
) -> Result<TriangleMesh, LabError> {
    let radial = |theta: f64| Vector3::new(theta.sin(), theta.cos(), 0.0);
    let list: Vec<Ring> = evenly(0.0, angle, rings)
        .into_iter()
        .map(|theta| Ring {
            centre: radial(theta) * bend_radius,
            u: radial(theta),
            v: Vector3::z(),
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

/// The cap of a ball of radius `radius` within `half_angle` of its lowest
/// point, closed by a flat disc: the part of a ball that does the pressing.
/// The lowest point is at the origin and the ball lies above it (+y).
pub(super) fn ball_cap(
    radius: f64,
    half_angle: f64,
    bands: usize,
    segments: usize,
) -> Result<TriangleMesh, LabError> {
    let rings: Vec<Ring> = (1..=bands)
        .map(|band| {
            let polar = half_angle * band as f64 / bands as f64;
            Ring {
                centre: Vector3::new(0.0, radius * (1.0 - polar.cos()), 0.0),
                u: Vector3::z(),
                v: Vector3::x(),
                radius: radius * polar.sin(),
            }
        })
        .collect();
    let top = Vector3::new(0.0, radius * (1.0 - half_angle.cos()), 0.0);
    swept(&rings, segments, Vector3::zeros(), top)
}

/// A cylinder of radius `radius` whose axis runs along z from 0 to `length`
/// at height `axis_height`.
pub(super) fn lying_cylinder(
    axis_height: f64,
    radius: f64,
    length: f64,
    rings: usize,
    segments: usize,
) -> Result<TriangleMesh, LabError> {
    let list: Vec<Ring> = evenly(0.0, length, rings)
        .into_iter()
        .map(|z| Ring {
            centre: Vector3::new(0.0, axis_height, z),
            u: Vector3::y(),
            v: Vector3::x(),
            radius,
        })
        .collect();
    swept(
        &list,
        segments,
        Vector3::new(0.0, axis_height, 0.0),
        Vector3::new(0.0, axis_height, length),
    )
}

/// The surface of the box from `min` to `min + size`, each face divided into
/// a grid of `divisions` squares along the box's axes. The squares are cut
/// into triangles along the diagonal that points towards the middle of the
/// face, so that with even divisions the surface, and the area that belongs
/// to each vertex, is symmetric about the box's middle planes.
pub(super) fn box_surface(
    min: Vector3<f64>,
    size: Vector3<f64>,
    divisions: [usize; 3],
) -> Result<TriangleMesh, LabError> {
    let [nx, ny, nz] = divisions.map(|count| count.max(1));
    let counts = [nx, ny, nz];
    // A vertex for every grid point; those inside the box are never used by
    // a triangle and are dropped when the surface is welded below.
    let index =
        |grid: [usize; 3]| -> u32 { (grid[0] + (nx + 1) * (grid[1] + (ny + 1) * grid[2])) as u32 };
    let mut vertices = Vec::with_capacity((nx + 1) * (ny + 1) * (nz + 1));
    for k in 0..=nz {
        for j in 0..=ny {
            for i in 0..=nx {
                vertices.push(
                    min + Vector3::new(
                        size.x * i as f64 / nx as f64,
                        size.y * j as f64 / ny as f64,
                        size.z * k as f64 / nz as f64,
                    ),
                );
            }
        }
    }
    let mut triangles = Vec::new();
    for axis in 0..3 {
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let (count_axis, count_a, count_b) = (counts[axis], counts[a], counts[b]);
        for side in [0, count_axis] {
            for i in 0..count_a {
                for j in 0..count_b {
                    let corner = |di: usize, dj: usize| {
                        let mut grid = [0; 3];
                        grid[axis] = side;
                        grid[a] = i + di;
                        grid[b] = j + dj;
                        index(grid)
                    };
                    let quad = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                    // Seen from outside the corners must run counter-clockwise.
                    let [p, q, r, s] = if side == 0 {
                        [quad[0], quad[3], quad[2], quad[1]]
                    } else {
                        quad
                    };
                    let first_half = |position: usize, count: usize| 2 * position < count;
                    if first_half(i, count_a) == first_half(j, count_b) {
                        triangles.push([p, q, r]);
                        triangles.push([p, r, s]);
                    } else {
                        triangles.push([p, q, s]);
                        triangles.push([q, r, s]);
                    }
                }
            }
        }
    }
    compact(&vertices, &triangles)
}

/// The surface with the vertices no triangle uses left out.
fn compact(vertices: &[Vector3<f64>], triangles: &[[u32; 3]]) -> Result<TriangleMesh, LabError> {
    let mut remap = vec![u32::MAX; vertices.len()];
    let mut kept = Vec::new();
    let mut renumbered = Vec::with_capacity(triangles.len());
    for triangle in triangles {
        let mut corners = [0_u32; 3];
        for (corner, &old) in corners.iter_mut().zip(triangle) {
            let slot = remap
                .get_mut(old as usize)
                .ok_or_else(|| geometry_error("a triangle names a vertex that does not exist"))?;
            if *slot == u32::MAX {
                *slot = kept.len() as u32;
                kept.push(*vertices.get(old as usize).ok_or_else(|| {
                    geometry_error("a triangle names a vertex that does not exist")
                })?);
            }
            *corner = *slot;
        }
        renumbered.push(corners);
    }
    TriangleMesh::new(kept, renumbered).map_err(geometry_error)
}

/// The surface of the long head of the right biceps from the BodyParts3D
/// atlas (element FJ1478), as `tools/meshes/decimate_bones.py` prepares it:
/// vertices at one position merged, two specks that enclose no volume
/// dropped, vertex normals not kept, no vertex moved. The laboratory of the
/// chapter "What a muscle is" reads the same file; see
/// `crates/biomech_labs/assets/README.md`.
const BICEPS_LONG_HEAD: &str = include_str!("../../../assets/muscles/FJ1478.obj");

/// The long head of the biceps from the atlas, in metres, laid along the x
/// axis: its shoulder end at the left, its elbow end at the right, seen from
/// the front of the body, with the middle of its bounding box at the origin.
///
/// The atlas gives positions in millimetres with x toward the body's left,
/// y toward its back and z up. The surface is turned so that the line from
/// the middle of its uppermost 5 mm to the middle of its lowest 5 mm runs
/// along +x.
pub(super) fn biceps_long_head() -> Result<TriangleMesh, LabError> {
    atlas_muscle_along_x(BICEPS_LONG_HEAD)
}

/// An atlas muscle surface (OBJ text, millimetres, the atlas's axes), in
/// metres and laid along the x axis as [`biceps_long_head`] describes: its
/// upper end at the left, the line between the middles of its uppermost
/// and lowest 5 mm along +x, the middle of its bounding box at the origin.
pub(crate) fn atlas_muscle_along_x(text: &str) -> Result<TriangleMesh, LabError> {
    let atlas = parse_obj(text).map_err(geometry_error)?.welded();
    // Atlas up becomes −x, atlas left becomes +y, atlas front becomes +z.
    let upright = Matrix3::new(0.0, 0.0, -1.0, 1.0, 0.0, 0.0, 0.0, -1.0, 0.0) * 1.0e-3;
    let turned = atlas
        .transformed(&upright, &Vector3::zeros())
        .map_err(geometry_error)?;
    let bounds = turned
        .bounds()
        .ok_or_else(|| geometry_error("the muscle surface has no vertices"))?;
    let end = |near: f64| -> Vector3<f64> {
        let chosen: Vec<&Vector3<f64>> = turned
            .vertices()
            .iter()
            .filter(|v| (v.x - near).abs() < 0.005)
            .collect();
        chosen.iter().copied().sum::<Vector3<f64>>() / chosen.len().max(1) as f64
    };
    let axis = end(bounds.max.x) - end(bounds.min.x);
    let straighten = Rotation3::rotation_between(&axis, &Vector3::x())
        .ok_or_else(|| geometry_error("the muscle surface has no long axis"))?;
    let straight = turned
        .transformed(straighten.matrix(), &Vector3::zeros())
        .map_err(geometry_error)?;
    let centre = straight
        .bounds()
        .ok_or_else(|| geometry_error("the muscle surface has no vertices"))?
        .centre();
    straight
        .transformed(&Matrix3::identity(), &(-centre))
        .map_err(geometry_error)
}

/// The surface as an asset a scene can place by name. Positions are kept to
/// a hundredth of a millimetre, finer than any screen, which keeps the text
/// sent to the viewer short.
pub(crate) fn asset(name: &str, mesh: &TriangleMesh) -> MeshAsset {
    const STEPS_PER_METRE: f64 = 1e5;
    MeshAsset {
        name: name.into(),
        vertices: mesh
            .vertices()
            .iter()
            .map(|v| [v.x, v.y, v.z].map(|c| (c * STEPS_PER_METRE).round() / STEPS_PER_METRE))
            .collect(),
        triangles: mesh.triangles().to_vec(),
    }
}
