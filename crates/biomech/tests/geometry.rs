//! Surface geometry checked against closed-form shapes, exhaustive searches
//! and the anatomy atlas.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::collections::BTreeMap;
use std::error::Error;
use std::f64::consts::PI;
use std::path::PathBuf;

use biomech::geometry::bvh::{Bvh, BvhError};
use biomech::geometry::distance::{closest_point_on_segment, closest_point_on_triangle};
use biomech::geometry::mesh::{Aabb, MeshError, TriangleMesh};
use biomech::geometry::obj::{parse_obj, to_obj, ObjError};
use biomech::geometry::sdf::{SdfError, SdfSettings, SignedDistanceGrid};
use biomech::geometry::winding::{inside, winding_number, WindingError, WindingTree};
use biomech::spatial::rotation_about;
use nalgebra::{Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;
type MeshResult = Result<TriangleMesh, Box<dyn Error>>;

// ---------------------------------------------------------------------------
// Repeatable random numbers
// ---------------------------------------------------------------------------

/// SplitMix64 (Steele, Lea & Flood 2014): a fixed sequence for a given seed.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    fn below(&mut self, count: usize) -> usize {
        (self.next() % count as u64) as usize
    }

    fn point_in(&mut self, region: &Aabb) -> Vector3<f64> {
        Vector3::new(
            self.between(region.min.x, region.max.x),
            self.between(region.min.y, region.max.y),
            self.between(region.min.z, region.max.z),
        )
    }

    /// A vector with each component uniform in [-size, size).
    fn vector(&mut self, size: f64) -> Vector3<f64> {
        Vector3::new(
            self.between(-size, size),
            self.between(-size, size),
            self.between(-size, size),
        )
    }
}

// ---------------------------------------------------------------------------
// Shapes with known measures. All are outward-oriented.
// ---------------------------------------------------------------------------

/// A sphere made by splitting each face of an icosahedron into four,
/// `subdivisions` times over, with every corner on the sphere.
fn icosphere(radius: f64, subdivisions: usize) -> MeshResult {
    let t = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let mut vertices: Vec<Vector3<f64>> = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ]
    .iter()
    .map(|&corner| Vector3::from(corner).normalize() * radius)
    .collect();
    let mut triangles: Vec<[u32; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..subdivisions {
        let mut midpoints: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        let mut finer = Vec::with_capacity(triangles.len() * 4);
        for [a, b, c] in triangles {
            let mut midpoint = |p: u32, q: u32| {
                *midpoints.entry((p.min(q), p.max(q))).or_insert_with(|| {
                    let middle = (vertices[p as usize] + vertices[q as usize]).normalize() * radius;
                    vertices.push(middle);
                    (vertices.len() - 1) as u32
                })
            };
            let (ab, bc, ca) = (midpoint(a, b), midpoint(b, c), midpoint(c, a));
            finer.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
        }
        triangles = finer;
    }
    Ok(TriangleMesh::new(vertices, triangles)?)
}

/// A sphere cut along circles of latitude into `bands` and along meridians
/// into `segments`. The top `skipped` bands are left out, which leaves a hole
/// whose rim is a flat regular polygon at polar angle `π skipped / bands`.
fn latitude_sphere(radius: f64, bands: usize, segments: usize, skipped: usize) -> MeshResult {
    let on_sphere = |ring: usize, segment: usize| {
        let polar = PI * ring as f64 / bands as f64;
        let around = 2.0 * PI * segment as f64 / segments as f64;
        Vector3::new(
            polar.sin() * around.cos(),
            polar.sin() * around.sin(),
            polar.cos(),
        ) * radius
    };
    let first_ring = skipped.max(1);
    let has_north_pole = skipped == 0;
    let mut vertices = Vec::new();
    if has_north_pole {
        vertices.push(Vector3::new(0.0, 0.0, radius));
    }
    for ring in first_ring..bands {
        for segment in 0..segments {
            vertices.push(on_sphere(ring, segment));
        }
    }
    vertices.push(Vector3::new(0.0, 0.0, -radius));
    let south = (vertices.len() - 1) as u32;
    let at = |ring: usize, segment: usize| {
        (usize::from(has_north_pole) + (ring - first_ring) * segments + segment % segments) as u32
    };
    let mut triangles = Vec::new();
    for segment in 0..segments {
        if has_north_pole {
            triangles.push([0, at(1, segment), at(1, segment + 1)]);
        }
        for ring in first_ring..bands - 1 {
            triangles.push([
                at(ring, segment),
                at(ring + 1, segment),
                at(ring + 1, segment + 1),
            ]);
            triangles.push([
                at(ring, segment),
                at(ring + 1, segment + 1),
                at(ring, segment + 1),
            ]);
        }
        triangles.push([at(bands - 1, segment), south, at(bands - 1, segment + 1)]);
    }
    Ok(TriangleMesh::new(vertices, triangles)?)
}

/// Corners of each face of the cube below, counter-clockwise seen from
/// outside. Corner `n` has its x, y, z signs in bits 0, 1, 2 of `n`.
const CUBE_FACES: [[u32; 4]; 6] = [
    [0, 4, 6, 2], // -x
    [1, 3, 7, 5], // +x
    [0, 1, 5, 4], // -y
    [2, 6, 7, 3], // +y
    [0, 2, 3, 1], // -z
    [4, 5, 7, 6], // +z
];

fn cube_corner(n: u32, half: f64) -> Vector3<f64> {
    let side = |bit: u32| if n & bit == 0 { -half } else { half };
    Vector3::new(side(1), side(2), side(4))
}

/// A cube centred on the origin with sides `2 * half`.
fn cube(half: f64) -> MeshResult {
    let vertices = (0..8).map(|n| cube_corner(n, half)).collect();
    let triangles = CUBE_FACES
        .iter()
        .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
        .collect();
    Ok(TriangleMesh::new(vertices, triangles)?)
}

/// The same cube, but with each face owning its four corners, as a file with
/// per-face normals would store it.
fn cube_with_seams(half: f64) -> MeshResult {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for face in CUBE_FACES {
        let first = vertices.len() as u32;
        vertices.extend(face.iter().map(|&n| cube_corner(n, half)));
        triangles.push([first, first + 1, first + 2]);
        triangles.push([first, first + 2, first + 3]);
    }
    Ok(TriangleMesh::new(vertices, triangles)?)
}

/// A closed cylinder about the z axis, centred on the origin: a prism over a
/// regular polygon with `segments` corners on the circle of the given radius.
fn cylinder(radius: f64, height: f64, segments: u32) -> MeshResult {
    let mut vertices = Vec::new();
    for z in [-height / 2.0, height / 2.0] {
        for segment in 0..segments {
            let around = 2.0 * PI * f64::from(segment) / f64::from(segments);
            vertices.push(Vector3::new(
                radius * around.cos(),
                radius * around.sin(),
                z,
            ));
        }
    }
    vertices.push(Vector3::new(0.0, 0.0, -height / 2.0));
    vertices.push(Vector3::new(0.0, 0.0, height / 2.0));
    let (bottom_centre, top_centre) = (2 * segments, 2 * segments + 1);
    let mut triangles = Vec::new();
    for low in 0..segments {
        let next = (low + 1) % segments;
        triangles.push([low, next, segments + next]);
        triangles.push([low, segments + next, segments + low]);
        triangles.push([bottom_centre, next, low]);
        triangles.push([top_centre, segments + low, segments + next]);
    }
    Ok(TriangleMesh::new(vertices, triangles)?)
}

/// A torus about the z axis: a tube of radius `minor` around a circle of
/// radius `major`, with `around` steps along the circle and `tube` around
/// the tube.
fn torus(major: f64, minor: f64, around: usize, tube: usize) -> MeshResult {
    let mut vertices = Vec::new();
    for i in 0..around {
        let u = 2.0 * PI * i as f64 / around as f64;
        for j in 0..tube {
            let v = 2.0 * PI * j as f64 / tube as f64;
            let from_axis = major + minor * v.cos();
            vertices.push(Vector3::new(
                from_axis * u.cos(),
                from_axis * u.sin(),
                minor * v.sin(),
            ));
        }
    }
    let at = |i: usize, j: usize| ((i % around) * tube + j % tube) as u32;
    let mut triangles = Vec::new();
    for i in 0..around {
        for j in 0..tube {
            triangles.push([at(i, j), at(i + 1, j), at(i + 1, j + 1)]);
            triangles.push([at(i, j), at(i + 1, j + 1), at(i, j + 1)]);
        }
    }
    Ok(TriangleMesh::new(vertices, triangles)?)
}

/// A tetrahedron with three edges along the axes from the origin.
fn corner_tetrahedron() -> MeshResult {
    Ok(TriangleMesh::new(
        vec![Vector3::zeros(), Vector3::x(), Vector3::y(), Vector3::z()],
        vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
    )?)
}

/// Two meshes as one.
fn combined(first: &TriangleMesh, second: &TriangleMesh) -> MeshResult {
    let offset = first.vertices().len() as u32;
    let vertices = [first.vertices(), second.vertices()].concat();
    let shifted = second.triangles().iter().map(|t| t.map(|i| i + offset));
    let triangles = first.triangles().iter().copied().chain(shifted).collect();
    Ok(TriangleMesh::new(vertices, triangles)?)
}

fn moved(mesh: &TriangleMesh, by: Vector3<f64>) -> MeshResult {
    Ok(mesh.transformed(&Matrix3::identity(), &by)?)
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn bounds_of(mesh: &TriangleMesh) -> Result<Aabb, Box<dyn Error>> {
    Ok(mesh.bounds().ok_or("the mesh has no vertices")?)
}

/// The mesh's bounding box grown by a fraction of its diagonal.
fn surroundings(mesh: &TriangleMesh, fraction: f64) -> Result<Aabb, Box<dyn Error>> {
    let bounds = bounds_of(mesh)?;
    let margin = bounds.size().norm() * fraction;
    Ok(Aabb {
        min: bounds.min.add_scalar(-margin),
        max: bounds.max.add_scalar(margin),
    })
}

/// Points spread through the mesh's surroundings, plus points a little to
/// either side of the surface, where queries are hardest.
fn probe_points(
    mesh: &TriangleMesh,
    scattered: usize,
    seed: u64,
) -> Result<Vec<Vector3<f64>>, Box<dyn Error>> {
    let region = surroundings(mesh, 0.25)?;
    let scale = bounds_of(mesh)?.size().norm();
    let mut random = Random(seed);
    let mut points: Vec<Vector3<f64>> = (0..scattered).map(|_| random.point_in(&region)).collect();
    let normals = mesh.vertex_normals();
    let step = (mesh.vertices().len() / 150).max(1);
    for (vertex, normal) in mesh.vertices().iter().zip(&normals).step_by(step) {
        for offset in [-1e-2, -1e-3, -1e-5, 1e-5, 1e-3, 1e-2] {
            points.push(vertex + normal * (offset * scale));
        }
    }
    Ok(points)
}

/// Distance from `point` to the nearest triangle, trying every triangle.
fn distance_by_exhaustion(mesh: &TriangleMesh, point: &Vector3<f64>) -> f64 {
    (0..mesh.triangles().len())
        .map(|index| {
            let [a, b, c] = mesh.triangle(index);
            (closest_point_on_triangle(point, &a, &b, &c).point - point).norm()
        })
        .fold(f64::INFINITY, f64::min)
}

/// Radius of the largest origin-centred ball inside a convex mesh around the
/// origin: the least distance from the origin to the plane of a triangle.
fn inradius(mesh: &TriangleMesh) -> f64 {
    (0..mesh.triangles().len())
        .map(|index| {
            let [a, b, c] = mesh.triangle(index);
            let normal = (b - a).cross(&(c - a));
            a.dot(&normal).abs() / normal.norm()
        })
        .fold(f64::INFINITY, f64::min)
}

/// Vertices minus edges plus faces: 2 for a sphere-like surface, 0 for a torus.
fn euler_characteristic(mesh: &TriangleMesh) -> i64 {
    mesh.vertices().len() as i64 - mesh.topology().edges as i64 + mesh.triangles().len() as i64
}

fn atlas_file(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../education/data/elbow-v1")
        .join(relative)
}

/// An atlas part as shipped: coordinates in millimetres. Read from the model's
/// own BodyParts3D 4.0 copy (byte-identical to the copies the education book
/// carried until 2026-11-28).
fn atlas_mesh(element: &str) -> MeshResult {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/atlas/bodyparts3d/original/release4.0_isa_obj99")
        .join(format!("{element}.obj"));
    Ok(parse_obj(&std::fs::read_to_string(path)?)?)
}

// ---------------------------------------------------------------------------
// Mesh measures
// ---------------------------------------------------------------------------

#[test]
fn icosphere_area_and_volume_converge_at_second_order() -> TestResult {
    // A polyhedron inscribed in a sphere falls short of the sphere's area and
    // volume by an amount proportional to the square of its edge length.
    // Each subdivision halves the edges, so each shortfall must shrink by a
    // factor approaching four.
    let radius = 0.7;
    let (area, volume) = (4.0 * PI * radius * radius, 4.0 / 3.0 * PI * radius.powi(3));
    let mut shortfalls = Vec::new();
    for level in 0..=5 {
        let sphere = icosphere(radius, level)?;
        assert_eq!(sphere.triangles().len(), 20 * 4_usize.pow(level as u32));
        assert_eq!(euler_characteristic(&sphere), 2);
        assert!(sphere.topology().is_closed_and_oriented());
        shortfalls.push((
            area - sphere.surface_area(),
            volume - sphere.signed_volume(),
        ));
    }
    // How far each ratio of successive shortfalls is from four, for area
    // and for volume: it must shrink at every step and end close to zero.
    let mut previous = [f64::INFINITY; 2];
    for pair in shortfalls.windows(2) {
        let from_four = [
            (pair[0].0 / pair[1].0 - 4.0).abs(),
            (pair[0].1 / pair[1].1 - 4.0).abs(),
        ];
        assert!(from_four[0] < previous[0] && from_four[1] < previous[1]);
        previous = from_four;
    }
    assert!(previous[0] < 0.005 && previous[1] < 0.005, "{previous:?}");
    let (area_left, volume_left) = shortfalls[5];
    assert!(area_left > 0.0 && area_left / area < 5e-4);
    assert!(volume_left > 0.0 && volume_left / volume < 1e-3);
    Ok(())
}

#[test]
fn cube_measures_are_exact() -> TestResult {
    let centre = Vector3::new(1.0, -2.0, 0.5);
    let solid = moved(&cube(0.3)?, centre)?;
    assert!((solid.surface_area() - 6.0 * 0.36).abs() < 1e-14);
    assert!((solid.signed_volume() - 0.216).abs() < 1e-15);
    let centroid = solid.volume_centroid().ok_or("no centroid")?;
    assert!((centroid - centre).norm() < 1e-14);
    let bounds = bounds_of(&solid)?;
    assert!((bounds.min - centre.add_scalar(-0.3)).norm() < 1e-15);
    assert!((bounds.max - centre.add_scalar(0.3)).norm() < 1e-15);
    let topology = solid.topology();
    assert_eq!((topology.edges, topology.connected_components), (18, 1));
    assert!(topology.is_closed_and_oriented());
    assert_eq!(euler_characteristic(&solid), 2);
    assert_eq!(solid.degenerate_triangle_count(), 0);
    Ok(())
}

#[test]
fn cylinder_matches_the_prism_formulas() -> TestResult {
    // The mesh is exactly a prism over a regular n-gon inscribed in the
    // circle, so its measures are known in closed form.
    let (radius, height, segments) = (0.2_f64, 0.9_f64, 48_u32);
    let n = f64::from(segments);
    let cap = n / 2.0 * radius * radius * (2.0 * PI / n).sin();
    let side = n * 2.0 * radius * (PI / n).sin() * height;
    let solid = cylinder(radius, height, segments)?;
    assert!((solid.surface_area() - (2.0 * cap + side)).abs() < 1e-13);
    assert!((solid.signed_volume() - cap * height).abs() < 1e-14);
    assert!(solid.volume_centroid().ok_or("no centroid")?.norm() < 1e-14);
    assert!(solid.topology().is_closed_and_oriented());
    assert_eq!(euler_characteristic(&solid), 2);
    Ok(())
}

#[test]
fn torus_has_one_handle_and_measures_that_converge() -> TestResult {
    // Pappus: area 4π²Rr and volume 2π²Rr². The mesh error is second order
    // in the step, so doubling both resolutions must cut it about fourfold.
    let (major, minor) = (1.0, 0.35);
    let (area, volume) = (
        4.0 * PI * PI * major * minor,
        2.0 * PI * PI * major * minor * minor,
    );
    let coarse = torus(major, minor, 48, 24)?;
    let fine = torus(major, minor, 96, 48)?;
    for mesh in [&coarse, &fine] {
        assert_eq!(euler_characteristic(mesh), 0);
        assert!(mesh.topology().is_closed_and_oriented());
        assert_eq!(mesh.topology().connected_components, 1);
        assert!(mesh.volume_centroid().ok_or("no centroid")?.norm() < 1e-13);
    }
    let area_errors = [area - coarse.surface_area(), area - fine.surface_area()];
    let volume_errors = [
        volume - coarse.signed_volume(),
        volume - fine.signed_volume(),
    ];
    for errors in [area_errors, volume_errors] {
        assert!((3.9..4.1).contains(&(errors[0] / errors[1])), "{errors:?}");
    }
    assert!(area_errors[1].abs() / area < 2e-3);
    assert!(volume_errors[1].abs() / volume < 5e-3);
    Ok(())
}

#[test]
fn volume_centroid_matches_known_bodies() -> TestResult {
    // A tetrahedron's centroid is the mean of its corners.
    let offset = Vector3::new(-3.0, 0.25, 7.0);
    let tetrahedron = moved(&corner_tetrahedron()?, offset)?;
    assert!((tetrahedron.signed_volume() - 1.0 / 6.0).abs() < 1e-15);
    let centroid = tetrahedron.volume_centroid().ok_or("no centroid")?;
    assert!((centroid - (offset.add_scalar(0.25))).norm() < 1e-14);

    // Two separate cubes: the centroid is the volume-weighted mean of their
    // centres, here volumes 8 and 1 at x = 0 and x = 9.
    let pair = combined(
        &cube(1.0)?,
        &moved(&cube(0.5)?, Vector3::new(9.0, 0.0, 0.0))?,
    )?;
    assert_eq!(pair.topology().connected_components, 2);
    assert!(pair.topology().is_closed_and_oriented());
    assert!((pair.signed_volume() - 9.0).abs() < 1e-13);
    let centroid = pair.volume_centroid().ok_or("no centroid")?;
    assert!((centroid - Vector3::new(1.0, 0.0, 0.0)).norm() < 1e-13);

    // A flat sheet encloses nothing.
    let sheet = TriangleMesh::new(
        vec![Vector3::zeros(), Vector3::x(), Vector3::y()],
        vec![[0, 1, 2]],
    )?;
    assert_eq!(sheet.signed_volume(), 0.0);
    assert_eq!(sheet.volume_centroid(), None);
    Ok(())
}

#[test]
fn rigid_motion_keeps_measures_and_mirroring_keeps_orientation() -> TestResult {
    let solid = moved(&torus(0.5, 0.2, 40, 20)?, Vector3::new(0.3, -0.1, 0.2))?;
    let (area, volume) = (solid.surface_area(), solid.signed_volume());
    let centroid = solid.volume_centroid().ok_or("no centroid")?;

    let rotation = rotation_about(&Vector3::new(0.6, 0.0, 0.8), 1.1);
    let shift = Vector3::new(4.0, 5.0, -6.0);
    let turned = solid.transformed(&rotation, &shift)?;
    assert!((turned.surface_area() - area).abs() < 1e-12);
    assert!((turned.signed_volume() - volume).abs() < 1e-12);
    let turned_centroid = turned.volume_centroid().ok_or("no centroid")?;
    assert!((turned_centroid - (rotation * centroid + shift)).norm() < 1e-12);

    // Doubling every length quadruples area and multiplies volume by eight.
    let doubled = solid.transformed(&(Matrix3::identity() * 2.0), &Vector3::zeros())?;
    assert!((doubled.surface_area() - 4.0 * area).abs() < 1e-12);
    assert!((doubled.signed_volume() - 8.0 * volume).abs() < 1e-12);

    // A mirror image is still a body with its normals pointing outwards.
    let mirror = Matrix3::from_diagonal(&Vector3::new(-1.0, 1.0, 1.0));
    let mirrored = solid.transformed(&mirror, &Vector3::zeros())?;
    assert!((mirrored.signed_volume() - volume).abs() < 1e-13);
    assert!(mirrored.topology().is_closed_and_oriented());
    let inside_tube = mirror * Vector3::new(0.8, -0.1, 0.2);
    assert!((winding_number(&mirrored, &inside_tube) - 1.0).abs() < 1e-12);

    // Turning every triangle over negates the volume and nothing else.
    let flipped = solid.flipped();
    assert!((flipped.signed_volume() + volume).abs() < 1e-15);
    assert!((flipped.surface_area() - area).abs() < 1e-15);
    assert!(flipped.topology().is_closed_and_oriented());

    // A map that sends coordinates out of range is refused.
    let blown_up = solid.transformed(&(Matrix3::identity() * f64::INFINITY), &Vector3::zeros());
    assert!(matches!(blown_up, Err(MeshError::NonFiniteVertex { .. })));
    Ok(())
}

#[test]
fn vertex_normals_are_weighted_by_area() -> TestResult {
    // Every corner of an icosahedron is surrounded by five identical faces,
    // so by symmetry its normal points straight out from the centre.
    let icosahedron = icosphere(2.0, 0)?;
    for (vertex, normal) in icosahedron
        .vertices()
        .iter()
        .zip(icosahedron.vertex_normals())
    {
        assert!((normal - vertex / 2.0).norm() < 1e-14);
    }

    // Two triangles meet at the origin: one of area 2 facing +z and one of
    // area 1/2 facing +y. The shared corner's normal is (0, 1/2, 2) scaled to
    // unit length; the other corners take the normal of their own triangle.
    let mesh = TriangleMesh::new(
        vec![
            Vector3::zeros(),
            Vector3::new(2.0, 0.0, 0.0),
            Vector3::new(0.0, 2.0, 0.0),
            Vector3::new(0.0, 0.0, 1.0),
            Vector3::new(1.0, 0.0, 0.0),
            Vector3::new(5.0, 5.0, 5.0), // in no triangle
        ],
        vec![[0, 1, 2], [0, 3, 4]],
    )?;
    let normals = mesh.vertex_normals();
    assert!((normals[0] - Vector3::new(0.0, 0.5, 2.0) / 4.25_f64.sqrt()).norm() < 1e-15);
    assert_eq!(normals[1], Vector3::z());
    assert_eq!(normals[3], Vector3::y());
    assert_eq!(normals[5], Vector3::zeros());
    Ok(())
}

#[test]
fn topology_counts_rims_fans_and_reversed_neighbours() -> TestResult {
    // Half a sphere: its rim has one edge per segment.
    let bowl = latitude_sphere(1.0, 16, 24, 8)?;
    let topology = bowl.topology();
    assert_eq!(topology.boundary_edges, 24);
    assert_eq!(topology.non_manifold_edges, 0);
    assert_eq!(topology.inconsistent_edges, 0);
    assert_eq!(topology.connected_components, 1);
    assert!(!topology.is_closed());

    // Three triangles fanned around the edge 0-1.
    let corners = vec![
        Vector3::zeros(),
        Vector3::x(),
        Vector3::y(),
        Vector3::z(),
        Vector3::new(0.0, -1.0, 0.0),
    ];
    let fan = TriangleMesh::new(corners.clone(), vec![[0, 1, 2], [0, 1, 3], [0, 1, 4]])?;
    let topology = fan.topology();
    assert_eq!((topology.edges, topology.non_manifold_edges), (7, 1));
    assert_eq!(topology.boundary_edges, 6);
    assert!(!topology.is_closed());

    // Two triangles that both run from 0 to 1 along their shared edge face
    // opposite ways; reversing one of them repairs that.
    let clash = TriangleMesh::new(corners.clone(), vec![[0, 1, 2], [0, 1, 4]])?;
    assert_eq!(clash.topology().inconsistent_edges, 1);
    let agree = TriangleMesh::new(corners, vec![[0, 1, 2], [1, 0, 4]])?;
    assert_eq!(agree.topology().inconsistent_edges, 0);

    // A closed surface with one triangle turned over is closed but not oriented.
    let solid = cube(1.0)?;
    let mut triangles = solid.triangles().to_vec();
    triangles[5].swap(1, 2);
    let dented = TriangleMesh::new(solid.vertices().to_vec(), triangles)?;
    assert!(dented.topology().is_closed());
    assert_eq!(dented.topology().inconsistent_edges, 3);
    assert!(!dented.topology().is_closed_and_oriented());
    Ok(())
}

#[test]
fn welding_rejoins_a_surface_split_along_seams() -> TestResult {
    let seamed = cube_with_seams(0.5)?;
    let raw = seamed.topology();
    // Six separate squares, each with four rim edges.
    assert_eq!((raw.boundary_edges, raw.connected_components), (24, 6));
    assert!(!raw.is_closed());

    let welded = seamed.welded();
    assert_eq!(welded.vertices().len(), 8);
    assert_eq!(welded.triangles().len(), 12);
    assert!(welded.topology().is_closed_and_oriented());
    assert_eq!(welded.topology().connected_components, 1);
    assert_eq!(welded.surface_area(), seamed.surface_area());
    assert_eq!(welded.signed_volume(), seamed.signed_volume());
    // The first copy of each position is the one kept, in the original order.
    assert_eq!(welded.vertices()[..4], seamed.vertices()[..4]);

    // Positive and negative zero are the same place; nearby points are not.
    let mesh = TriangleMesh::new(
        vec![
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::x(),
            Vector3::y(),
            Vector3::new(-0.0, 0.0, -0.0),
            Vector3::new(1.0 + 1e-15, 0.0, 0.0),
            Vector3::z(),
        ],
        vec![[0, 1, 2], [3, 4, 5]],
    )?;
    let welded = mesh.welded();
    assert_eq!(welded.vertices().len(), 5);
    assert_eq!(welded.triangles(), &[[0, 1, 2], [0, 3, 4]]);
    Ok(())
}

#[test]
fn invalid_meshes_are_rejected_and_degenerate_triangles_counted() -> TestResult {
    let corners = vec![Vector3::zeros(), Vector3::x(), Vector3::y()];
    assert_eq!(
        TriangleMesh::new(corners.clone(), vec![[0, 1, 2], [0, 3, 1]]).err(),
        Some(MeshError::IndexOutOfRange {
            triangle: 1,
            index: 3,
            vertex_count: 3
        })
    );
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut with_bad = corners.clone();
        with_bad[2].y = bad;
        assert_eq!(
            TriangleMesh::new(with_bad, vec![[0, 1, 2]]).err(),
            Some(MeshError::NonFiniteVertex { vertex: 2 })
        );
    }

    // Allowed, but counted: a repeated corner, three corners in line, and
    // three corners at one place. The fourth triangle is sound.
    let mesh = TriangleMesh::new(
        vec![
            Vector3::zeros(),
            Vector3::x(),
            Vector3::y(),
            Vector3::new(2.0, 0.0, 0.0),
            Vector3::zeros(),
            Vector3::zeros(),
        ],
        vec![[0, 1, 1], [0, 1, 3], [0, 4, 5], [0, 1, 2]],
    )?;
    assert_eq!(mesh.degenerate_triangle_count(), 3);
    assert_eq!(mesh.surface_area(), 0.5);
    // The triangle with a repeated corner is left out of the edge counts.
    assert_eq!(mesh.topology().edges, 3 + 3 + 3 - 1);

    let empty = TriangleMesh::new(Vec::new(), Vec::new())?;
    assert_eq!(empty.bounds(), None);
    assert_eq!(empty.surface_area(), 0.0);
    assert_eq!(empty.topology().connected_components, 0);
    assert!(!empty.topology().is_closed());
    Ok(())
}

// ---------------------------------------------------------------------------
// Wavefront OBJ
// ---------------------------------------------------------------------------

#[test]
fn obj_text_round_trips_exactly() -> TestResult {
    let sphere = moved(&icosphere(1.37, 2)?, Vector3::new(0.1, PI, -2.0 / 3.0))?;
    assert_eq!(parse_obj(&to_obj(&sphere))?, sphere);

    // Values that need many digits, or none.
    let awkward = TriangleMesh::new(
        vec![
            Vector3::new(1e-300, -1e300, 0.1),
            Vector3::new(5e-324, f64::MAX, -0.0),
            Vector3::new(1.0 / 3.0, 2.0_f64.sqrt(), 123_456_789.123_456_79),
        ],
        vec![[2, 0, 1]],
    )?;
    let text = to_obj(&awkward);
    let read = parse_obj(&text)?;
    assert_eq!(read, awkward);
    assert_eq!(text.lines().last(), Some("f 3 1 2"));
    Ok(())
}

#[test]
fn obj_polygons_are_fanned_and_all_corner_forms_are_read() -> TestResult {
    let text = "\
# a square, a pentagon and two triangles
mtllib skin.mtl
o part
v 0 0 0
v 1 0 0   # trailing comment
v\t1 1 0
v 0 1 0 1.0
vn 0 0 1
vt 0.5 0.5
g group
usemtl skin
s off
f 1 2 3 4

v 0.5 1.5 0 0.8 0.2 0.2
f 1/1/1 2/1/1 3/1/1 5/1/1 4/1/1
f -5//1 -4//1 -1//1
f 1/1 2/1 \\
  3/1
";
    let mesh = parse_obj(text)?;
    assert_eq!(
        mesh.vertices(),
        &[
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(1.0, 0.0, 0.0),
            Vector3::new(1.0, 1.0, 0.0),
            Vector3::new(0.0, 1.0, 0.0),
            Vector3::new(0.5, 1.5, 0.0),
        ]
    );
    assert_eq!(
        mesh.triangles(),
        &[
            [0, 1, 2],
            [0, 2, 3],
            [0, 1, 2],
            [0, 2, 4],
            [0, 4, 3],
            [0, 1, 4],
            [0, 1, 2],
        ]
    );
    // Windows line endings change nothing, nor does a byte-order mark.
    assert_eq!(parse_obj(&text.replace('\n', "\r\n"))?, mesh);
    let marked = format!("\u{feff}{}", text.replacen("# a square", "v 0 0 0\n#", 1));
    assert_eq!(parse_obj(&marked)?.vertices().len(), 6);
    Ok(())
}

#[test]
fn obj_negative_indices_count_back_from_the_face() -> TestResult {
    let text = "\
v 0 0 0
v 1 0 0
v 0 1 0
f -3 -2 -1
v 0 0 1
v 1 0 1
v 0 1 1
f -3 -2 -1
f -6 -1 2
";
    assert_eq!(
        parse_obj(text)?.triangles(),
        &[[0, 1, 2], [3, 4, 5], [0, 5, 1]]
    );

    // A positive number may name a vertex that comes later in the file.
    let faces_first = "f 1 2 3\nv 0 0 0\nv 1 0 0\nv 0 1 0\n";
    assert_eq!(parse_obj(faces_first)?.triangles(), &[[0, 1, 2]]);

    assert_eq!(parse_obj("")?.triangles().len(), 0);
    assert_eq!(parse_obj("# nothing here\n\n")?.vertices().len(), 0);
    Ok(())
}

#[test]
fn obj_errors_name_the_line() -> TestResult {
    // A sound file; each case below spoils exactly one line of it.
    let sound = ["# header", "v 0 0 0", "v 1 0 0", "v 0 1 0", "f 1 2 3"];
    assert!(parse_obj(&sound.join("\n")).is_ok());
    let spoiled = |line: usize, replacement: &str| {
        let mut lines = sound.to_vec();
        lines[line - 1] = replacement;
        parse_obj(&lines.join("\n")).err()
    };
    let token = |text: &str| text.to_string();

    assert_eq!(
        spoiled(3, "v 1 0"),
        Some(ObjError::VertexTooShort { line: 3, found: 2 })
    );
    assert_eq!(
        spoiled(4, "v 0 1,5 0"),
        Some(ObjError::InvalidNumber {
            line: 4,
            token: token("1,5")
        })
    );
    assert_eq!(
        spoiled(2, "v 0 nan 0"),
        Some(ObjError::NonFiniteVertex { line: 2 })
    );
    assert_eq!(
        spoiled(4, "v inf 1 0"),
        Some(ObjError::NonFiniteVertex { line: 4 })
    );
    assert_eq!(
        spoiled(5, "f 1 2"),
        Some(ObjError::FaceTooShort { line: 5, found: 2 })
    );
    for corner in ["three", "3.0", "1e2", "/", "/1", "3/x", "3/1/y", "3/1/1/1"] {
        assert_eq!(
            spoiled(5, &format!("f 1 2 {corner}")),
            Some(ObjError::InvalidFaceCorner {
                line: 5,
                token: token(corner)
            }),
        );
    }
    for index in [4, 0, -4, i64::from(u32::MAX) + 2] {
        assert_eq!(
            spoiled(5, &format!("f 1 2 {index}")),
            Some(ObjError::UndefinedVertex { line: 5, index }),
        );
    }
    // A negative number cannot reach a vertex defined after its face.
    assert_eq!(
        parse_obj("v 0 0 0\nv 1 0 0\nf -3 -2 -1\nv 0 1 0\n").err(),
        Some(ObjError::UndefinedVertex { line: 3, index: -3 })
    );
    // A continued record is reported at the line it starts on.
    assert_eq!(
        parse_obj("v 0 0 0\nv 1 0 \\\n oops\n").err(),
        Some(ObjError::InvalidNumber {
            line: 2,
            token: token("oops")
        })
    );
    let message = spoiled(5, "f 1 2").map(|error| error.to_string());
    assert_eq!(
        message.as_deref(),
        Some("line 5: a face needs at least three corners, found 2")
    );
    Ok(())
}

#[test]
fn atlas_meshes_match_their_summary_and_close_once_welded() -> TestResult {
    // The summary was produced by a separate tool from the same OBJ files.
    let summary: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(atlas_file(
        "data/bodyparts3d_mesh_summary.json",
    ))?)?;
    let parts = summary["parts"].as_array().ok_or("no parts")?;
    assert_eq!(parts.len(), 10);
    for part in parts {
        let count = |key: &str| -> Result<usize, Box<dyn Error>> {
            Ok(part[key].as_u64().ok_or_else(|| format!("no {key}"))? as usize)
        };
        let element = part["element_id"].as_str().ok_or("no element_id")?;
        let mesh = atlas_mesh(element)?;
        assert_eq!(mesh.vertices().len(), count("vertex_count")?, "{element}");
        assert_eq!(
            mesh.triangles().len(),
            count("triangle_count")?,
            "{element}"
        );
        assert_eq!(mesh.degenerate_triangle_count(), 0, "{element}");

        // As indexed, every part is split along seams of repeated vertices.
        let raw = mesh.topology();
        assert_eq!(raw.boundary_edges, count("raw_index_boundary_edge_count")?);
        assert_eq!(
            raw.non_manifold_edges,
            count("raw_index_nonmanifold_edge_count")?
        );
        assert!(!raw.is_closed(), "{element}");

        // Welded, every part is closed, and it faces outwards.
        let welded = mesh.welded();
        assert_eq!(
            welded.vertices().len(),
            count("exact_coordinate_unique_vertices")?
        );
        let topology = welded.topology();
        assert_eq!(
            topology.boundary_edges,
            count("exact_coordinate_boundary_edges")?
        );
        assert_eq!(
            topology.non_manifold_edges,
            count("exact_coordinate_nonmanifold_edges")?
        );
        assert!(topology.is_closed_and_oriented(), "{element}");
        assert!(mesh.signed_volume() > 0.0, "{element}");

        // The summary's bounds are in metres; the files are in millimetres.
        let metres = mesh.transformed(&(Matrix3::identity() * 1e-3), &Vector3::zeros())?;
        let bounds = bounds_of(&metres)?;
        for (corner, found) in [(0, bounds.min), (1, bounds.max)] {
            for axis in 0..3 {
                let expected = part["bounds_m"][corner][axis].as_f64().ok_or("no bounds")?;
                assert!((found[axis] - expected).abs() < 1e-9, "{element} bounds");
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Closest points
// ---------------------------------------------------------------------------

#[test]
fn closest_point_on_a_segment_covers_both_ends_and_the_middle() {
    let (a, b) = (Vector3::new(0.0, 0.0, 0.0), Vector3::new(2.0, 0.0, 0.0));
    let cases = [
        (Vector3::new(-1.0, 1.0, 0.0), a, [1.0, 0.0]),
        (Vector3::new(3.0, -2.0, 5.0), b, [0.0, 1.0]),
        (
            Vector3::new(0.5, 3.0, 4.0),
            Vector3::new(0.5, 0.0, 0.0),
            [0.75, 0.25],
        ),
        (Vector3::new(2.0, 0.0, 0.0), b, [0.0, 1.0]),
    ];
    for (point, expected, weights) in cases {
        let found = closest_point_on_segment(&point, &a, &b);
        assert_eq!(found.point, expected);
        assert_eq!(found.barycentric, weights);
    }
    // A segment of no length is a point.
    let found = closest_point_on_segment(&Vector3::new(1.0, 1.0, 1.0), &b, &b);
    assert_eq!((found.point, found.barycentric), (b, [1.0, 0.0]));
}

#[test]
fn closest_point_on_a_triangle_covers_every_region() {
    // A right triangle in the plane z = 0 with legs of 2 along x and y.
    let a = Vector3::new(0.0, 0.0, 0.0);
    let b = Vector3::new(2.0, 0.0, 0.0);
    let c = Vector3::new(0.0, 2.0, 0.0);
    let cases = [
        // Nearest a corner.
        (Vector3::new(-1.0, -1.0, 3.0), a, [1.0, 0.0, 0.0]),
        (Vector3::new(3.0, -0.5, 1.0), b, [0.0, 1.0, 0.0]),
        (Vector3::new(-0.5, 3.0, -2.0), c, [0.0, 0.0, 1.0]),
        // Nearest a side: below ab, left of ac, beyond the hypotenuse.
        (
            Vector3::new(0.5, -1.0, 2.0),
            Vector3::new(0.5, 0.0, 0.0),
            [0.75, 0.25, 0.0],
        ),
        (
            Vector3::new(-2.0, 1.5, 1.0),
            Vector3::new(0.0, 1.5, 0.0),
            [0.25, 0.0, 0.75],
        ),
        (
            Vector3::new(2.0, 2.0, -1.0),
            Vector3::new(1.0, 1.0, 0.0),
            [0.0, 0.5, 0.5],
        ),
        // Above the interior, and on the triangle itself.
        (
            Vector3::new(0.5, 0.25, 7.0),
            Vector3::new(0.5, 0.25, 0.0),
            [0.625, 0.25, 0.125],
        ),
        (
            Vector3::new(0.5, 0.5, 0.0),
            Vector3::new(0.5, 0.5, 0.0),
            [0.5, 0.25, 0.25],
        ),
    ];
    for (point, expected, weights) in cases {
        let found = closest_point_on_triangle(&point, &a, &b, &c);
        assert!(
            (found.point - expected).norm() < 1e-15,
            "point for {point:?}"
        );
        for (weight, expected) in found.barycentric.iter().zip(weights) {
            assert!((weight - expected).abs() < 1e-15, "weights for {point:?}");
        }
    }
}

/// The closest point by another route: drop a perpendicular onto the
/// triangle's plane; if its foot is inside the triangle that is the answer,
/// and otherwise the answer lies on one of the three sides.
fn closest_by_projection(
    point: &Vector3<f64>,
    a: &Vector3<f64>,
    b: &Vector3<f64>,
    c: &Vector3<f64>,
) -> Vector3<f64> {
    let normal = (b - a).cross(&(c - a));
    let foot = point - normal * ((point - a).dot(&normal) / normal.norm_squared());
    let sides = [(*a, *b), (*b, *c), (*c, *a)];
    let foot_is_inside = sides
        .iter()
        .all(|(from, to)| (to - from).cross(&(foot - from)).dot(&normal) >= 0.0);
    if foot_is_inside {
        return foot;
    }
    let mut best = *a;
    for (from, to) in sides {
        let along = to - from;
        let t = ((point - from).dot(&along) / along.norm_squared()).clamp(0.0, 1.0);
        let candidate = from + along * t;
        if (candidate - point).norm() < (best - point).norm() {
            best = candidate;
        }
    }
    best
}

#[test]
fn closest_point_on_random_triangles_agrees_with_projection_and_with_sampling() {
    let mut random = Random(0x5EED);
    let mut thin = 0;
    for case in 0..6000 {
        // Triangles of every size from 1e-3 to 1e3, some of them slivers.
        let size = 10.0_f64.powf(random.between(-3.0, 3.0));
        let origin = random.vector(5.0 * size);
        let a = origin + random.vector(size);
        let b = origin + random.vector(size);
        let mut c = origin + random.vector(size);
        if case % 5 == 0 {
            // Pull c towards the side ab to make a sliver.
            let squash = 10.0_f64.powf(random.between(-5.0, -1.0));
            let on_side = a + (b - a) * random.unit();
            c = on_side + (c - on_side) * squash;
            thin += 1;
        }
        let point = origin + random.vector(3.0 * size);

        let found = closest_point_on_triangle(&point, &a, &b, &c);
        let distance = (found.point - point).norm();
        let tolerance = 1e-9 * size;

        // The weights describe the point, and the point is on the triangle.
        let [u, v, w] = found.barycentric;
        assert!((u + v + w - 1.0).abs() < 1e-12);
        assert!(u >= -1e-12 && v >= -1e-12 && w >= -1e-12);
        assert!((a * u + b * v + c * w - found.point).norm() < tolerance);

        // Same distance as the projection method.
        let expected = (closest_by_projection(&point, &a, &b, &c) - point).norm();
        assert!((distance - expected).abs() < tolerance, "case {case}");

        // No point of a lattice laid over the triangle is closer.
        let steps = 12;
        for i in 0..=steps {
            for j in 0..=(steps - i) {
                let (s, t) = (
                    f64::from(i) / f64::from(steps),
                    f64::from(j) / f64::from(steps),
                );
                let sample = a * (1.0 - s - t) + b * s + c * t;
                assert!(
                    (sample - point).norm() >= distance - tolerance,
                    "case {case}"
                );
            }
        }
    }
    assert!(thin > 1000);
}

#[test]
fn closest_point_on_needle_thin_triangles_stays_within_their_thickness() {
    // A triangle whose third corner is all but on its longest side lies
    // within its own height of that side, and contains the side. So its
    // distance from any point is at most the distance to the side and less
    // by no more than the height, however thin it gets, down to no height
    // at all.
    let mut random = Random(0xF1A7);
    for case in 0..3000 {
        let a = random.vector(1.0);
        let b = a + random.vector(1.0);
        let along = b - a;
        let across = along.cross(&random.vector(1.0)).normalize();
        let height = match case % 4 {
            0 => 0.0,
            _ => along.norm() * 10.0_f64.powf(random.between(-14.0, -5.0)),
        };
        let c = a + along * random.between(0.05, 0.95) + across * height;
        let point = a + random.vector(3.0);

        let found = closest_point_on_triangle(&point, &a, &b, &c);
        assert!(found.point.iter().all(|x| x.is_finite()));
        let [u, v, w] = found.barycentric;
        assert!((u + v + w - 1.0).abs() < 1e-12 && u.min(v).min(w) >= -1e-12);
        assert!((a * u + b * v + c * w - found.point).norm() < 1e-12);

        let t = ((point - a).dot(&along) / along.norm_squared()).clamp(0.0, 1.0);
        let to_side = (a + along * t - point).norm();
        let distance = (found.point - point).norm();
        assert!(
            distance <= to_side + 1e-12 && distance >= to_side - height - 1e-12,
            "case {case}: {distance} against {to_side}, height {height}"
        );
    }
}

#[test]
fn closest_point_above_a_needle_thin_triangle_is_the_height_above_it() {
    // A point straight above the inside of a triangle is as far from the
    // triangle as it is above it. However thin the triangle, the answer may
    // exceed that only by what replacing the foot of the perpendicular with
    // the nearest point of the outline would cost, and no point of the
    // outline is further from the foot than half the triangle's height.
    let mut random = Random(0xA11CE);
    let mut worst = 0.0_f64;
    for case in 0..4000 {
        let a = random.vector(1.0);
        let along = random.vector(1.0);
        let b = a + along;
        let across = along.cross(&random.vector(1.0)).normalize();
        let height = match case % 8 {
            0 => 0.0,
            _ => along.norm() * 10.0_f64.powf(random.between(-14.0, -1.0)),
        };
        let c = a + along * random.between(0.05, 0.95) + across * height;
        let normal = along.cross(&across).normalize();
        let (u, v) = (random.between(0.05, 0.9), random.between(0.05, 0.9));
        let (u, v) = if u + v > 0.95 {
            (0.95 - u, 0.95 - v)
        } else {
            (u, v)
        };
        let foot = a * (1.0 - u - v) + b * u + c * v;
        let above = 10.0_f64.powf(random.between(-6.0, 1.0));
        let point = foot + normal * above;

        let found = closest_point_on_triangle(&point, &a, &b, &c);
        let [wa, wb, wc] = found.barycentric;
        assert!((wa + wb + wc - 1.0).abs() < 1e-12 && wa.min(wb).min(wc) >= 0.0);
        assert!((a * wa + b * wb + c * wc - found.point).norm() < 1e-12);
        let distance = (found.point - point).norm();
        let excess = distance - above;
        assert!(
            excess >= -1e-12 && distance <= above.hypot(height / 2.0) + 1e-12,
            "case {case}: {excess} too far, height {height}, {above} above"
        );
        worst = worst.max(excess);
    }
    // Half the height is a loose bound for all but the thinnest of these
    // triangles (sides are about 1 long, heights up to 0.1). What is seen is
    // far smaller: the region method is accurate until a triangle is so thin
    // that its outline is just as good.
    assert!(worst < 1e-6, "{worst}");
}

// ---------------------------------------------------------------------------
// Bounding-volume hierarchy
// ---------------------------------------------------------------------------

/// Meshes of different character for the search tests, with a label.
fn search_meshes() -> Result<Vec<(&'static str, TriangleMesh)>, Box<dyn Error>> {
    Ok(vec![
        (
            "sphere",
            moved(&icosphere(1.0, 3)?, Vector3::new(0.2, -0.4, 3.0))?,
        ),
        ("torus", torus(1.0, 0.35, 48, 24)?),
        ("cube", cube(0.5)?),
        ("cylinder", cylinder(0.2, 0.9, 32)?),
        ("open shell", latitude_sphere(1.0, 24, 36, 5)?),
        ("humerus", atlas_mesh("FJ3368")?),
    ])
}

#[test]
fn bvh_closest_point_equals_exhaustive_search() -> TestResult {
    for (label, mesh) in search_meshes()? {
        let tree = Bvh::build(&mesh)?;
        assert_eq!(tree.triangle_count(), mesh.triangles().len());
        let scale = bounds_of(&mesh)?.size().norm();
        let tolerance = 1e-12 * scale;
        for point in probe_points(&mesh, 2000, 11)? {
            let found = tree.closest_point(&point);
            let expected = distance_by_exhaustion(&mesh, &point);
            assert!(
                (found.distance - expected).abs() <= tolerance,
                "{label}: {} against {expected} at {point:?}",
                found.distance
            );
            // The answer is self-consistent: the named triangle, weighted by
            // the reported weights, gives the reported point at that distance.
            let [a, b, c] = mesh.triangle(found.triangle);
            let [u, v, w] = found.barycentric;
            assert!(
                (a * u + b * v + c * w - found.point).norm() <= tolerance,
                "{label}"
            );
            assert!(((found.point - point).norm() - found.distance).abs() <= tolerance);
        }
    }
    Ok(())
}

#[test]
fn bvh_distance_to_a_sphere_matches_the_radius() -> TestResult {
    // The mesh lies between the sphere and the ball inscribed in the mesh,
    // so the distance to it can differ from the distance to the sphere only
    // by the gap between the two.
    let radius = 1.0;
    let sphere = icosphere(radius, 4)?;
    let gap = radius - inradius(&sphere);
    assert!(gap > 0.0 && gap < 2e-3, "gap {gap}");
    let tree = Bvh::build(&sphere)?;
    let mut random = Random(3);
    for _ in 0..3000 {
        let point = random.vector(2.0);
        let to_sphere = point.norm() - radius;
        let found = tree.closest_point(&point).distance;
        if to_sphere >= 0.0 {
            // Outside both: the mesh is further away than the sphere.
            assert!(found >= to_sphere - 1e-12 && found <= to_sphere + gap + 1e-12);
        } else if to_sphere <= -gap {
            // Inside both: the mesh is nearer than the sphere.
            assert!(found <= -to_sphere + 1e-12 && found >= -to_sphere - gap - 1e-12);
        } else {
            // Between the inscribed ball and the sphere.
            assert!(found <= gap + 1e-12);
        }
    }
    Ok(())
}

#[test]
fn bvh_bounded_search_finds_the_same_point_or_nothing() -> TestResult {
    for (label, mesh) in search_meshes()? {
        let tree = Bvh::build(&mesh)?;
        let mut random = Random(5);
        for point in probe_points(&mesh, 600, 13)? {
            let nearest = tree.closest_point(&point);
            // Limits scattered around the true distance, and exactly on it.
            for factor in [
                0.0,
                0.5,
                0.999_999,
                1.0,
                1.000_001,
                2.0,
                random.between(0.0, 3.0),
            ] {
                let limit = nearest.distance * factor;
                let found = tree.closest_point_within(&point, limit);
                if nearest.distance <= limit {
                    assert_eq!(
                        found.map(|hit| hit.distance),
                        Some(nearest.distance),
                        "{label}"
                    );
                } else {
                    assert_eq!(found, None, "{label}: limit {limit}");
                }
            }
            assert_eq!(
                tree.closest_point_within(&point, f64::INFINITY),
                Some(nearest)
            );
            assert_eq!(tree.closest_point_within(&point, -1.0), None);
            assert_eq!(tree.closest_point_within(&point, f64::NAN), None);
        }
    }
    Ok(())
}

#[test]
fn bvh_triangles_within_a_radius_equal_exhaustive_search() -> TestResult {
    for (label, mesh) in search_meshes()? {
        let tree = Bvh::build(&mesh)?;
        let scale = bounds_of(&mesh)?.size().norm();
        let mut random = Random(17);
        let mut total = 0;
        for point in probe_points(&mesh, 300, 19)? {
            let radius = scale * 10.0_f64.powf(random.between(-3.0, 0.0));
            let expected: Vec<usize> = (0..mesh.triangles().len())
                .filter(|&index| {
                    let [a, b, c] = mesh.triangle(index);
                    let closest = closest_point_on_triangle(&point, &a, &b, &c).point;
                    (closest - point).norm() <= radius
                })
                .collect();
            let found = tree.triangles_within(&point, radius);
            assert_eq!(found, expected, "{label}: radius {radius} at {point:?}");
            total += found.len();
        }
        assert!(total > 0, "{label}: no query found anything");
        let anywhere = Vector3::zeros();
        assert!(tree.triangles_within(&anywhere, -1.0).is_empty());
        assert!(tree.triangles_within(&anywhere, f64::NAN).is_empty());
        let everything = tree.triangles_within(&anywhere, f64::INFINITY);
        assert_eq!(everything, (0..mesh.triangles().len()).collect::<Vec<_>>());
    }

    // A radius of zero at a corner of the cube finds exactly the triangles
    // that use that corner.
    let solid = cube(0.5)?;
    let corner = solid.vertices()[6];
    let touching: Vec<usize> = (0..12)
        .filter(|&t| solid.triangles()[t].contains(&6))
        .collect();
    assert_eq!(Bvh::build(&solid)?.triangles_within(&corner, 0.0), touching);
    Ok(())
}

#[test]
fn bvh_build_is_repeatable_and_copes_with_piled_up_triangles() -> TestResult {
    let mesh = atlas_mesh("FJ3391")?;
    assert_eq!(Bvh::build(&mesh)?, Bvh::build(&mesh.clone())?);

    assert_eq!(
        Bvh::build(&TriangleMesh::new(Vec::new(), Vec::new())?).err(),
        Some(BvhError::EmptyMesh)
    );

    // Three hundred copies of one triangle, plus one triangle elsewhere and
    // one of no area: nothing separates the copies, yet the tree must still
    // be built and must still find the odd ones out.
    let mut vertices = vec![Vector3::zeros(), Vector3::x(), Vector3::y()];
    let mut triangles = vec![[0, 1, 2]; 300];
    vertices.extend([
        Vector3::new(5.0, 5.0, 5.0),
        Vector3::new(6.0, 5.0, 5.0),
        Vector3::new(5.0, 6.0, 5.0),
    ]);
    triangles.push([3, 4, 5]);
    triangles.push([1, 1, 1]);
    let pile = TriangleMesh::new(vertices, triangles)?;
    let tree = Bvh::build(&pile)?;
    let found = tree.closest_point(&Vector3::new(5.2, 5.2, 9.0));
    assert_eq!(found.triangle, 300);
    assert!((found.distance - 4.0).abs() < 1e-15);
    assert_eq!(
        tree.triangles_within(&Vector3::new(0.25, 0.25, 0.5), 0.5)
            .len(),
        300
    );
    let below = tree.closest_point(&Vector3::new(0.25, 0.25, -2.0));
    assert!(below.triangle < 300 && (below.distance - 2.0).abs() < 1e-15);
    Ok(())
}

// ---------------------------------------------------------------------------
// Winding number
// ---------------------------------------------------------------------------

#[test]
fn winding_number_is_one_inside_and_zero_outside_closed_shapes() -> TestResult {
    // Each shape comes with its exact inside test, as a signed measure that
    // is negative inside and positive outside, and a margin within which the
    // mesh may differ from the ideal shape.
    type Measure = Box<dyn Fn(&Vector3<f64>) -> f64>;
    let sphere = icosphere(1.0, 3)?;
    let sphere_gap = 1.0 - inradius(&sphere);
    let segments = 40_u32;
    let shapes: Vec<(&str, TriangleMesh, Measure, f64)> = vec![
        ("sphere", sphere, Box::new(|p| p.norm() - 1.0), sphere_gap),
        ("cube", cube(0.5)?, Box::new(|p| p.amax() - 0.5), 0.0),
        (
            "cylinder",
            cylinder(0.3, 1.0, segments)?,
            Box::new(|p| (p.xy().norm() - 0.3).max(p.z.abs() - 0.5)),
            // The prism's flat sides lie inside the circle by this much.
            0.3 * (1.0 - (PI / f64::from(segments)).cos()),
        ),
        (
            "torus",
            torus(1.0, 0.35, 64, 32)?,
            Box::new(|p| Vector3::new(p.xy().norm() - 1.0, 0.0, p.z).norm() - 0.35),
            // Chords around the ring and around the tube, with half as
            // much again for triangles that span both.
            1.5 * (1.35 * (1.0 - (PI / 64.0).cos()) + 0.35 * (1.0 - (PI / 32.0).cos())),
        ),
    ];
    for (label, mesh, measure, margin) in shapes {
        assert!(mesh.signed_volume() > 0.0, "{label} faces inwards");
        let region = surroundings(&mesh, 0.3)?;
        let mut random = Random(23);
        let (mut inside_count, mut outside_count) = (0, 0);
        for _ in 0..1500 {
            let point = random.point_in(&region);
            let signed = measure(&point);
            if signed.abs() <= margin + 1e-9 {
                continue;
            }
            let winding = winding_number(&mesh, &point);
            let expected = if signed < 0.0 { 1.0 } else { 0.0 };
            assert!(
                (winding - expected).abs() < 1e-9,
                "{label}: {winding} at {point:?}"
            );
            assert_eq!(inside(&mesh, &point), signed < 0.0, "{label}");
            if signed < 0.0 {
                inside_count += 1;
            } else {
                outside_count += 1;
            }
        }
        assert!(
            inside_count > 30 && outside_count > 30,
            "{label}: {inside_count} inside"
        );
    }

    // Turned inside out, the same surface winds the other way.
    let inverted = cube(0.5)?.flipped();
    assert!((winding_number(&inverted, &Vector3::zeros()) + 1.0).abs() < 1e-12);
    assert!(!inside(&inverted, &Vector3::zeros()));
    Ok(())
}

/// Winding number, on the axis of a sphere of radius `radius` with a cap cut
/// off, at height `z`. The rim of the hole is a regular polygon with `n`
/// corners at polar angle `polar`.
///
/// The shell together with the flat polygon that would close the hole is a
/// closed surface, so the shell's solid angle is 4π (inside) or 0 (outside)
/// minus the polygon's. The polygon is 2n right triangles around the axis,
/// and the solid angle of a right triangle with legs `a` (from the foot of
/// the viewpoint) and `b`, seen from height `h` above the end of leg `a`, is
/// `atan(b/a) − atan(b h / (a √(a² + b² + h²)))`. That gives the polygon
/// `2π − 2n atan(tan(π/n) h / √(ρ² + h²))` for rim radius `ρ`, and the shell
/// a winding number of `1/2 + (n/2π) atan(tan(π/n) h / √(ρ² + h²))`, with
/// `h` the height of the rim plane above the viewpoint. It holds for every
/// viewpoint on the axis above the south pole, inside the shell or beyond
/// the hole.
fn winding_on_axis_of_capped_sphere(radius: f64, polar: f64, n: usize, z: f64) -> f64 {
    let rim_radius = radius * polar.sin();
    let h = radius * polar.cos() - z;
    let slope = (PI / n as f64).tan() * h / (rim_radius * rim_radius + h * h).sqrt();
    0.5 + n as f64 / (2.0 * PI) * slope.atan()
}

#[test]
fn winding_number_of_an_open_shell_follows_the_solid_angle_of_its_hole() -> TestResult {
    let (radius, bands, segments) = (1.0, 40, 60);

    // Half a sphere seen from its centre fills half the sky.
    let bowl = latitude_sphere(radius, bands, segments, bands / 2)?;
    assert!((winding_number(&bowl, &Vector3::zeros()) - 0.5).abs() < 1e-12);

    for skipped in [3, 10, 20, 30, 37] {
        let shell = latitude_sphere(radius, bands, segments, skipped)?;
        assert!(!shell.topology().is_closed());
        let polar = PI * skipped as f64 / bands as f64;
        let rim_height = radius * polar.cos();
        let mut previous = f64::INFINITY;
        // Up the axis from just above the south pole, through the hole, and
        // on beyond it.
        for step in 1..80 {
            let z = -radius + 0.05 * f64::from(step);
            let found = winding_number(&shell, &Vector3::new(0.0, 0.0, z));
            let expected = winding_on_axis_of_capped_sphere(radius, polar, segments, z);
            assert!((found - expected).abs() < 1e-12, "skipped {skipped}, z {z}");
            // It falls steadily, without a jump, from inside to outside.
            assert!(step == 1 || (found < previous && previous - found < 0.2));
            previous = found;
        }
        // In the middle of the hole it is exactly one half.
        let centre_of_hole = Vector3::new(0.0, 0.0, rim_height);
        assert!((winding_number(&shell, &centre_of_hole) - 0.5).abs() < 1e-12);
    }

    // For a small hole the centre is still clearly inside, and a point well
    // outside is clearly outside.
    let shell = latitude_sphere(radius, bands, segments, 3)?;
    assert!(winding_number(&shell, &Vector3::zeros()) > 0.98);
    assert!(inside(&shell, &Vector3::new(0.3, -0.2, 0.1)));
    assert!(winding_number(&shell, &Vector3::new(0.0, 2.0, 0.0)).abs() < 0.02);
    assert!(!inside(&shell, &Vector3::new(0.0, 2.0, 0.0)));
    Ok(())
}

#[test]
fn winding_tree_stays_within_its_stated_error_of_the_exact_sum() -> TestResult {
    let mut meshes = search_meshes()?;
    meshes.push(("fine sphere", icosphere(1.0, 5)?));
    // Largest error allowed at each separation ratio; the first is the
    // default, whose bound is stated with `DEFAULT_SEPARATION`.
    let allowed = [(2.0, 1e-2), (3.0, 2e-3), (4.0, 5e-4)];
    let mut worst = [0.0_f64; 3];
    for (label, mesh) in &meshes {
        let points = probe_points(mesh, 1200, 29)?;
        let exact: Vec<f64> = points
            .iter()
            .map(|point| winding_number(mesh, point))
            .collect();
        let default_tree = WindingTree::new(mesh)?;
        for (slot, (separation, limit)) in allowed.into_iter().enumerate() {
            let tree = WindingTree::with_separation(mesh, separation)?;
            for (point, exact) in points.iter().zip(&exact) {
                let found = tree.winding_number(point);
                let error = (found - exact).abs();
                assert!(
                    error < limit,
                    "{label}: off by {error} at ratio {separation}"
                );
                worst[slot] = worst[slot].max(error);
                // Clear of one half by more than the error, both agree on
                // which side the point is.
                if (exact - 0.5).abs() > limit {
                    assert_eq!(tree.inside(point), *exact > 0.5, "{label}");
                }
                if separation == 2.0 {
                    assert_eq!(default_tree.winding_number(point), found);
                }
            }
        }
    }
    // The error falls steeply as the ratio grows.
    assert!(
        worst[0] > 3.0 * worst[1] && worst[1] > 2.0 * worst[2],
        "{worst:?}"
    );

    let mesh = cube(1.0)?;
    for bad in [1.0, 0.5, -2.0, f64::NAN, f64::INFINITY] {
        let refused = WindingTree::with_separation(&mesh, bad).err();
        assert!(
            matches!(refused, Some(WindingError::InvalidSeparation(_))),
            "{bad}"
        );
    }
    let empty = TriangleMesh::new(Vec::new(), Vec::new())?;
    assert_eq!(WindingTree::new(&empty).err(), Some(BvhError::EmptyMesh));
    Ok(())
}

// ---------------------------------------------------------------------------
// Signed distance grid
// ---------------------------------------------------------------------------

fn every_node(grid: &SignedDistanceGrid) -> impl Iterator<Item = [usize; 3]> {
    let [nx, ny, nz] = grid.dimensions();
    (0..nz).flat_map(move |k| (0..ny).flat_map(move |j| (0..nx).map(move |i| [i, j, k])))
}

#[test]
fn sdf_of_a_sphere_matches_distance_from_the_centre() -> TestResult {
    let radius = 0.1;
    let sphere = icosphere(radius, 5)?;
    // The mesh lies between the sphere and its own inscribed ball, so its
    // signed distance exceeds the sphere's by between zero and this gap.
    let gap = radius - inradius(&sphere);
    let spacing = 0.005;
    assert!(gap < 0.01 * spacing);
    let grid = SignedDistanceGrid::build(
        &sphere,
        &SdfSettings {
            spacing,
            padding: 0.02,
            narrow_band: None,
        },
    )?;

    // At the nodes: the exact distance to the mesh, with the right sign.
    for node in every_node(&grid) {
        let to_sphere = grid.node_position(node).norm() - radius;
        let excess = grid.node_value(node) - to_sphere;
        assert!(
            (-1e-12..=gap + 1e-12).contains(&excess),
            "node {node:?}: {excess}"
        );
        if to_sphere > 0.0 {
            assert!(grid.node_value(node) > 0.0);
        } else if to_sphere < -gap {
            assert!(grid.node_value(node) < 0.0);
        }
    }

    // Between the nodes: within the accuracy stated for the grid. Linear
    // interpolation of |x| along each axis errs by at most h²/8 times the
    // second derivative along that axis, each of which is at most 1/ρ, with
    // ρ the least distance from the centre within the cell. Near the centre
    // only the general bound of (√3/2) h applies.
    let reach = 3.0_f64.sqrt() * spacing;
    let mut random = Random(31);
    let region = grid.bounds();
    let (mut worst_value, mut worst_angle) = (0.0_f64, 0.0_f64);
    for _ in 0..20_000 {
        let point = random.point_in(&region);
        let from_centre = point.norm();
        let interpolation = if from_centre > 4.0 * spacing {
            3.0 * spacing * spacing / (8.0 * (from_centre - reach))
        } else {
            3.0_f64.sqrt() / 2.0 * spacing
        };
        // Both effects push the value up: the mesh is inside the sphere,
        // and a straight line between two values of |x| lies above |x|.
        let value = grid.sample(&point).ok_or("point outside the grid")?;
        let excess = value - (from_centre - radius);
        assert!(
            (-1e-12..=gap + interpolation + 1e-12).contains(&excess),
            "{excess} at {point:?}"
        );
        if from_centre > 4.0 * spacing {
            // What interpolation alone must account for, against the sharper
            // figure quoted for a sphere, h²/(4ρ).
            let quoted = spacing * spacing / (4.0 * from_centre);
            worst_value = worst_value.max((excess - gap) / quoted);
        }

        // The gradient points straight out from the centre, to first order
        // in the spacing: off by about h/ρ radians, plus what the mesh's
        // flat faces add.
        if from_centre > 0.3 * radius {
            let direction = grid.direction(&point).ok_or("no direction")?;
            let angle = direction
                .dot(&(point / from_centre))
                .clamp(-1.0, 1.0)
                .acos();
            let allowed = spacing / (from_centre - reach) + 3.0_f64.sqrt() * gap / spacing;
            assert!(
                angle <= allowed,
                "direction off by {angle} rad at {point:?}"
            );
            worst_angle = worst_angle.max(angle / allowed);
            let slope = grid.gradient(&point).ok_or("no gradient")?.norm();
            assert!((slope - 1.0).abs() <= allowed, "slope {slope} at {point:?}");
        }
    }
    // The largest errors seen are of the size the stated accuracy predicts,
    // neither far above it nor far below.
    assert!((0.5..1.1).contains(&worst_value), "{worst_value}");
    assert!((0.3..1.0).contains(&worst_angle), "{worst_angle}");
    Ok(())
}

/// Signed distance to an origin-centred cube with sides `2 * half`.
fn distance_to_cube(point: &Vector3<f64>, half: f64) -> f64 {
    let beyond = point.abs().add_scalar(-half);
    let outside = beyond.map(|x| x.max(0.0)).norm();
    let inside = beyond.max().min(0.0);
    outside + inside
}

#[test]
fn sdf_of_a_cube_matches_the_exact_distance() -> TestResult {
    let half = 0.1;
    let spacing = 0.008;
    let padding = 0.05;
    let grid = SignedDistanceGrid::build(
        &cube(half)?,
        &SdfSettings {
            spacing,
            padding,
            narrow_band: None,
        },
    )?;

    // The mesh is the cube, so every node holds the exact distance, and with
    // it the right sign.
    let mut inside_nodes = 0;
    for node in every_node(&grid) {
        let expected = distance_to_cube(&grid.node_position(node), half);
        let found = grid.node_value(node);
        assert!((found - expected).abs() < 1e-13, "node {node:?}");
        if expected.abs() > 1e-13 {
            assert_eq!(found < 0.0, expected < 0.0, "sign at node {node:?}");
        }
        inside_nodes += usize::from(found < 0.0);
    }
    assert!(inside_nodes > 10_000);

    // Anywhere: within (√3/2) h, the bound that holds even across the
    // creases along the cube's edges and diagonals.
    let mut random = Random(37);
    let region = grid.bounds();
    let crease_bound = 3.0_f64.sqrt() / 2.0 * spacing;
    let mut worst = 0.0_f64;
    for _ in 0..20_000 {
        let point = random.point_in(&region);
        let value = grid.sample(&point).ok_or("point outside the grid")?;
        let error = (value - distance_to_cube(&point, half)).abs();
        assert!(error <= crease_bound, "{error} at {point:?}");
        worst = worst.max(error);
    }
    // The largest error is at the cube's corners, where three faces are
    // equally near: 3/8 of the spacing for a cell astride the diagonal.
    assert!(
        worst > 0.3 * spacing && worst < 0.4 * spacing,
        "{}",
        worst / spacing
    );

    // Where the nearest part of the cube is the flat face x = half, for the
    // point and for all eight nodes around it, distance is linear and the
    // grid reproduces it to rounding, gradient included. That region is
    // |y|, |z| ≤ min(x, half), entered here with a margin of one cell.
    let mut checked = 0;
    for _ in 0..4000 {
        let x = random.between(3.0 * spacing, half + padding - spacing);
        let limit = (x - 2.0 * spacing).min(half - spacing);
        let point = Vector3::new(
            x,
            random.between(-limit, limit),
            random.between(-limit, limit),
        );
        let value = grid.sample(&point).ok_or("point outside the grid")?;
        assert!((value - (x - half)).abs() < 1e-13, "{value} at {point:?}");
        let gradient = grid.gradient(&point).ok_or("no gradient")?;
        assert!((gradient - Vector3::x()).norm() < 1e-10, "{gradient:?}");
        let direction = grid.direction(&point).ok_or("no direction")?;
        assert!((direction - Vector3::x()).norm() < 1e-10);
        checked += 1;
    }
    assert_eq!(checked, 4000);
    Ok(())
}

#[test]
fn sdf_of_an_open_shell_keeps_a_sensible_sign() -> TestResult {
    // A sphere with a cap cut off at 45° from the pole. The winding number
    // is one half on the flat polygon that would close the hole (see
    // `winding_on_axis_of_capped_sphere`), so the body the grid should see
    // is the shell closed off flat across its rim.
    let (radius, bands, segments, skipped) = (0.1, 24, 36, 6);
    let shell = latitude_sphere(radius, bands, segments, skipped)?;
    assert!(!shell.welded().topology().is_closed());
    let rim_height = radius * (PI * skipped as f64 / bands as f64).cos();
    let grid = SignedDistanceGrid::build(
        &shell,
        &SdfSettings {
            spacing: 0.004,
            padding: 0.03,
            narrow_band: None,
        },
    )?;

    // Clear of the surface and of the plane of the rim by this much, the
    // sign is certain.
    let margin = 0.08 * radius;
    let mut random = Random(41);
    let (mut inside_nodes, mut outside_nodes, mut over_the_hole) = (0, 0, 0);
    for node in every_node(&grid) {
        let position = grid.node_position(node);
        let value = grid.node_value(node);
        let from_centre = position.norm();
        if from_centre < radius - margin && position.z < rim_height - margin {
            assert!(value < 0.0, "inside at {position:?}");
            inside_nodes += 1;
        } else if from_centre > radius + margin || position.z > rim_height + margin {
            assert!(value > 0.0, "outside at {position:?}");
            outside_nodes += 1;
            // Above the hole but within the sphere: where a closed sphere
            // would have been inside.
            over_the_hole += usize::from(from_centre < radius - margin);
        }
        // The size is the distance to the triangles that exist.
        if random.below(40) == 0 {
            let expected = distance_by_exhaustion(&shell, &position);
            assert!((value.abs() - expected).abs() < 1e-13);
        }
    }
    assert!(inside_nodes > 20_000 && outside_nodes > 20_000 && over_the_hole > 200);

    // On the axis, three cells below and above the middle of the hole, the
    // nearest surface is the rim, and the two points are on opposite sides.
    let rim_radius = radius * (PI * skipped as f64 / bands as f64).sin();
    let to_rim = rim_radius.hypot(0.012);
    let below = grid
        .sample(&Vector3::new(0.0, 0.0, rim_height - 0.012))
        .ok_or("outside")?;
    let above = grid
        .sample(&Vector3::new(0.0, 0.0, rim_height + 0.012))
        .ok_or("outside")?;
    assert!(
        (below + to_rim).abs() < 0.004 && (above - to_rim).abs() < 0.004,
        "{below} {above}"
    );
    Ok(())
}

#[test]
fn sdf_signs_on_a_torus_agree_with_the_winding_number_at_every_node() -> TestResult {
    // Rows through a torus enter and leave the body twice, and rows through
    // its hole pass close to the surface without entering.
    let (major, minor) = (0.1, 0.035);
    let ring = torus(major, minor, 64, 32)?;
    // How far the mesh can be from the ideal torus: the sag of its chords
    // around the ring and around the tube, with half as much again for
    // triangles that span both.
    let margin =
        1.5 * ((major + minor) * (1.0 - (PI / 64.0).cos()) + minor * (1.0 - (PI / 32.0).cos()));
    let settings = SdfSettings {
        spacing: 0.004,
        padding: 0.016,
        narrow_band: None,
    };
    let grid = SignedDistanceGrid::build(&ring, &settings)?;
    let mut random = Random(43);
    let mut inside_nodes = 0;
    for node in every_node(&grid) {
        let position = grid.node_position(node);
        let value = grid.node_value(node);
        // Against the ideal torus, clear of where the mesh differs from it.
        let ideal = Vector3::new(position.xy().norm() - major, 0.0, position.z).norm() - minor;
        if ideal.abs() > margin + 1e-9 {
            assert_eq!(value < 0.0, ideal < 0.0, "sign at {position:?}");
            assert!((value - ideal).abs() <= margin + 1e-9);
        }
        inside_nodes += usize::from(value < 0.0);
        // Against the exact winding number and an exhaustive search.
        if random.below(25) == 0 && value.abs() > 1e-9 {
            assert_eq!(value < 0.0, winding_number(&ring, &position) > 0.5);
            assert!((value.abs() - distance_by_exhaustion(&ring, &position)).abs() < 1e-13);
        }
    }
    assert!(inside_nodes > 2000);

    // A narrow band keeps every value inside the band and clamps the rest,
    // without changing any sign. That holds for a band of three spacings and
    // for one narrower than a spacing, which leaves no room to carry a sign
    // from one node to the next.
    for band in [0.012, 0.003] {
        let banded = SignedDistanceGrid::build(
            &ring,
            &SdfSettings {
                narrow_band: Some(band),
                ..settings
            },
        )?;
        assert_eq!(banded.narrow_band(), Some(band));
        assert_eq!(banded.dimensions(), grid.dimensions());
        let mut clamped = 0;
        for (full, narrow) in grid.values().iter().zip(banded.values()) {
            if full.abs() <= band {
                assert_eq!(narrow, full);
            } else {
                assert_eq!(*narrow, band.copysign(*full));
                clamped += 1;
            }
        }
        let kept = grid.values().len() - clamped;
        assert!(
            clamped > 10_000 && kept > 10_000,
            "{clamped} clamped, {kept} kept"
        );
    }
    Ok(())
}

#[test]
fn sdf_signs_survive_thin_walls_and_cavities() -> TestResult {
    // Two bodies that are hard on a grid: a plate thinner than the spacing,
    // which a row of nodes can step into and out of in consecutive nodes,
    // and a block with a hollow in it, whose inner surface faces into the
    // hollow so that the hollow counts as outside. Each node is checked
    // against the exact winding number and an exhaustive search.
    let plate = cube(0.5)?.transformed(
        &Matrix3::from_diagonal(&Vector3::new(1.0, 1.0, 0.0025)),
        &Vector3::zeros(),
    )?;
    let hollow = combined(&cube(0.5)?, &cube(0.3)?.flipped())?;
    assert!(hollow.topology().is_closed_and_oriented());
    assert!((hollow.signed_volume() - (1.0 - 0.216)).abs() < 1e-14);
    for (label, mesh, spacing, padding) in [
        ("plate", &plate, 0.01, 0.0295),
        ("hollow", &hollow, 0.03, 0.065),
    ] {
        let grid = SignedDistanceGrid::build(
            mesh,
            &SdfSettings {
                spacing,
                padding,
                narrow_band: None,
            },
        )?;
        let (mut inside_nodes, mut outside_nodes) = (0, 0);
        for node in every_node(&grid) {
            let position = grid.node_position(node);
            let value = grid.node_value(node);
            let expected = distance_by_exhaustion(mesh, &position);
            assert!(
                (value.abs() - expected).abs() < 1e-13,
                "{label} at {node:?}"
            );
            if expected > 1e-9 {
                let winding = winding_number(mesh, &position);
                assert_eq!(value < 0.0, winding > 0.5, "{label} at {position:?}");
                inside_nodes += usize::from(value < 0.0);
                outside_nodes += usize::from(value > 0.0);
            }
        }
        assert!(
            inside_nodes > 5000 && outside_nodes > 5000,
            "{label}: {inside_nodes}"
        );
    }

    // In the hollow the distance is to its own wall and counts as outside;
    // in the wall around it the nearest surface is the wall's nearer face.
    // Both points are where one flat face is nearest for the whole cell
    // around them, so the grid reproduces the distance exactly: 0.2 from the
    // hollow's face at x = 0.3, and 0.04 inside the block's face at x = 0.5.
    let grid = SignedDistanceGrid::build(
        &hollow,
        &SdfSettings {
            spacing: 0.03,
            padding: 0.065,
            narrow_band: None,
        },
    )?;
    let in_hollow = grid
        .sample(&Vector3::new(0.1, 0.02, -0.03))
        .ok_or("outside the grid")?;
    assert!((in_hollow - 0.2).abs() < 1e-12, "{in_hollow}");
    let in_wall = grid
        .sample(&Vector3::new(0.46, 0.05, -0.1))
        .ok_or("outside the grid")?;
    assert!((in_wall + 0.04).abs() < 1e-12, "{in_wall}");
    Ok(())
}

#[test]
fn sdf_of_an_atlas_bone_agrees_with_exhaustive_checks() -> TestResult {
    // The humerus as shipped: millimetres, far from the origin, and split
    // along seams of repeated vertices.
    let humerus = atlas_mesh("FJ3368")?;
    let grid = SignedDistanceGrid::build(
        &humerus,
        &SdfSettings {
            spacing: 3.0,
            padding: 6.0,
            narrow_band: None,
        },
    )?;
    let mut random = Random(47);
    let (mut checked, mut inside_nodes) = (0, 0);
    for node in every_node(&grid) {
        inside_nodes += usize::from(grid.node_value(node) < 0.0);
        if random.below(30) != 0 {
            continue;
        }
        let position = grid.node_position(node);
        let value = grid.node_value(node);
        assert!((value.abs() - distance_by_exhaustion(&humerus, &position)).abs() < 1e-10);
        assert_eq!(value < 0.0, winding_number(&humerus, &position) > 0.5);
        checked += 1;
    }
    assert!(checked > 2000);

    // The nodes inside the bone account for its volume, each standing for
    // one cell of 27 mm³. Cells cut by the surface are counted whole or not
    // at all, which evens out over the few thousand of them.
    let volume = humerus.signed_volume();
    let counted = inside_nodes as f64 * 27.0;
    assert!(
        (counted - volume).abs() < 0.02 * volume,
        "{counted} against {volume}"
    );

    let centroid = humerus.volume_centroid().ok_or("no centroid")?;
    assert!(grid.sample(&centroid).ok_or("outside the grid")? < 0.0);
    Ok(())
}

#[test]
fn sdf_grid_covers_the_padded_bounds_and_rejects_bad_settings() -> TestResult {
    let solid = moved(&cube(0.5)?, Vector3::new(10.0, 20.0, 30.0))?;
    let settings = SdfSettings {
        spacing: 0.4,
        padding: 0.25,
        narrow_band: None,
    };
    let grid = SignedDistanceGrid::build(&solid, &settings)?;
    // From 0.25 below the cube to at least 0.25 above it in steps of 0.4:
    // a span of 1.5 needs four steps, so five nodes, the last 0.1 beyond.
    assert_eq!(grid.dimensions(), [5, 5, 5]);
    assert_eq!(grid.values().len(), 125);
    assert_eq!(grid.spacing(), 0.4);
    assert_eq!(grid.origin(), Vector3::new(9.25, 19.25, 29.25));
    let bounds = grid.bounds();
    assert_eq!(bounds.min, grid.origin());
    assert!((bounds.max - Vector3::new(10.85, 20.85, 30.85)).norm() < 1e-12);

    // Sampling at a node returns the node; the far corner is still inside.
    for node in [[0, 0, 0], [4, 4, 4], [2, 0, 3], [4, 3, 0]] {
        let position = grid.node_position(node);
        assert!(grid.contains(&position));
        let value = grid.sample(&position).ok_or("node outside the grid")?;
        assert!((value - grid.node_value(node)).abs() < 1e-12);
    }
    let outside = Vector3::new(10.0, 20.0, 30.9);
    assert!(!grid.contains(&outside));
    assert_eq!(grid.sample(&outside), None);
    assert_eq!(grid.gradient(&outside), None);
    assert_eq!(grid.direction(&outside), None);

    let with = |spacing: f64, padding: f64, narrow_band: Option<f64>| {
        let settings = SdfSettings {
            spacing,
            padding,
            narrow_band,
        };
        SignedDistanceGrid::build(&solid, &settings).err()
    };
    for spacing in [0.0, -0.1, f64::NAN, f64::INFINITY] {
        assert_eq!(with(spacing, 0.25, None), Some(SdfError::InvalidSpacing));
    }
    for padding in [-0.1, f64::NAN, f64::INFINITY] {
        assert_eq!(with(0.4, padding, None), Some(SdfError::InvalidPadding));
    }
    for band in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(with(0.4, 0.25, Some(band)), Some(SdfError::InvalidBand));
    }
    assert!(matches!(
        with(1e-4, 0.25, None),
        Some(SdfError::GridTooLarge { .. })
    ));
    assert!(matches!(
        with(1e-300, 0.25, None),
        Some(SdfError::GridTooLarge { .. })
    ));
    let empty = TriangleMesh::new(Vec::new(), Vec::new())?;
    assert_eq!(
        SignedDistanceGrid::build(&empty, &settings).err(),
        Some(SdfError::Mesh(BvhError::EmptyMesh))
    );

    // No padding and a mesh with no thickness still give a usable grid.
    let sheet = TriangleMesh::new(
        vec![Vector3::zeros(), Vector3::x(), Vector3::y()],
        vec![[0, 1, 2]],
    )?;
    let flat = SignedDistanceGrid::build(
        &sheet,
        &SdfSettings {
            spacing: 0.25,
            padding: 0.0,
            narrow_band: None,
        },
    )?;
    assert_eq!(flat.dimensions(), [5, 5, 2]);
    let above = flat
        .sample(&Vector3::new(0.25, 0.25, 0.25))
        .ok_or("outside")?;
    assert!((above.abs() - 0.25).abs() < 1e-15);
    Ok(())
}

// ---------------------------------------------------------------------------
// Measurement, run on request:
//   cargo test -p biomech --release --test geometry -- --ignored --nocapture
// ---------------------------------------------------------------------------

/// Every triangle split into `n * n` smaller ones, with points on shared
/// sides computed identically from both sides so that welding rejoins them.
fn refined(mesh: &TriangleMesh, n: usize) -> MeshResult {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for index in 0..mesh.triangles().len() {
        let [a, b, c] = mesh.triangle(index);
        let base = vertices.len();
        // Row i holds n + 1 - i points.
        let at = |i: usize, j: usize| {
            let before: usize = (0..i).map(|row| n + 1 - row).sum();
            (base + before + j) as u32
        };
        for i in 0..=n {
            for j in 0..=(n - i) {
                let k = n - i - j;
                vertices.push(if k == n {
                    a
                } else if j == n {
                    b
                } else if i == n {
                    c
                } else {
                    (a * k as f64 + b * j as f64 + c * i as f64) / n as f64
                });
            }
        }
        for i in 0..n {
            for j in 0..(n - i) {
                triangles.push([at(i, j), at(i, j + 1), at(i + 1, j)]);
                if j + 1 < n - i {
                    triangles.push([at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)]);
                }
            }
        }
    }
    Ok(TriangleMesh::new(vertices, triangles)?)
}

/// The atlas humerus scaled to 35 cm in metres, each triangle split into 36:
/// 136,224 triangles, closed once welded.
fn bone_of_100k_triangles() -> MeshResult {
    let humerus = atlas_mesh("FJ3368")?;
    let scale = 0.35 / bounds_of(&humerus)?.size().z;
    let bone =
        refined(&humerus, 6)?.transformed(&(Matrix3::identity() * scale), &Vector3::zeros())?;
    assert!(bone.welded().topology().is_closed_and_oriented());
    println!(
        "{} triangles, box {:?} m",
        bone.triangles().len(),
        bounds_of(&bone)?.size()
    );
    Ok(bone)
}

#[test]
#[ignore = "a measurement on a large mesh, run on request"]
fn measure_winding_tree_on_a_bone_of_100k_triangles() -> TestResult {
    use std::time::Instant;

    // Winding numbers from the tree against the exact sum on this mesh.
    let bone = bone_of_100k_triangles()?;
    let points = probe_points(&bone, 300, 53)?;
    let tree = WindingTree::new(&bone)?;
    let start = Instant::now();
    let fast: Vec<f64> = points
        .iter()
        .map(|point| tree.winding_number(point))
        .collect();
    let per_query = start.elapsed().as_secs_f64() / points.len() as f64;
    let (mut worst, mut total) = (0.0_f64, 0.0);
    for (point, fast) in points.iter().zip(&fast) {
        let error = (fast - winding_number(&bone, point)).abs();
        worst = worst.max(error);
        total += error;
    }
    println!(
        "winding tree: worst error {worst:.1e}, mean {:.1e}, {:.1} µs per query",
        total / points.len() as f64,
        per_query * 1e6
    );
    assert!(worst < 1e-2);
    Ok(())
}

#[test]
#[ignore = "a timing measurement, not a check"]
fn measure_sdf_build_for_a_bone_of_100k_triangles() -> TestResult {
    use std::time::Instant;

    let bone = bone_of_100k_triangles()?;
    // The same bone with one triangle removed is open, which turns off the
    // shortcut that carries the sign along a row.
    let mut holed = bone.triangles().to_vec();
    holed.pop();
    let open = TriangleMesh::new(bone.vertices().to_vec(), holed)?;

    for (label, mesh) in [("closed", &bone), ("open", &open)] {
        for narrow_band in [None, Some(0.006)] {
            let settings = SdfSettings {
                spacing: 0.0015,
                padding: 0.006,
                narrow_band,
            };
            let start = Instant::now();
            let grid = SignedDistanceGrid::build(mesh, &settings)?;
            println!(
                "{label}, band {narrow_band:?}: {:?} = {} nodes in {:.2} s",
                grid.dimensions(),
                grid.values().len(),
                start.elapsed().as_secs_f64()
            );
        }
    }
    Ok(())
}
