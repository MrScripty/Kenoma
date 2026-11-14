//! The outer surface of a body made of bricks.
//!
//! A face of a brick lies on the body's surface when no other brick shares
//! it. Collecting those faces gives a closed surface that follows the nodes,
//! so it can be drawn, or measured, in any deformed shape.

use std::collections::BTreeMap;

use nalgebra::Vector3;

/// The six faces of a brick as corner numbers, each listed anticlockwise when
/// seen from outside the brick. Corner `n` has its x, y and z offsets in bits
/// 0, 1 and 2 of `n`, as in [`super::solid::Element::nodes`].
const FACE_CORNERS: [[usize; 4]; 6] = [
    [0, 4, 6, 2], // x = 0
    [1, 3, 7, 5], // x = 1
    [0, 1, 5, 4], // y = 0
    [2, 6, 7, 3], // y = 1
    [0, 2, 3, 1], // z = 0
    [4, 5, 7, 6], // z = 1
];

fn key(face: &[usize; 4]) -> [usize; 4] {
    let mut sorted = *face;
    sorted.sort_unstable();
    sorted
}

/// The faces that belong to exactly one of the bricks, as node indices listed
/// anticlockwise when seen from outside the body. `bricks` holds the corner
/// nodes of each brick in the order of [`super::solid::Element::nodes`].
pub fn outer_faces(bricks: &[[usize; 8]]) -> Vec<[usize; 4]> {
    let faces =
        |brick: &[usize; 8]| FACE_CORNERS.map(|corners| corners.map(|corner| brick[corner]));
    let mut uses: BTreeMap<[usize; 4], usize> = BTreeMap::new();
    for brick in bricks {
        for face in faces(brick) {
            *uses.entry(key(&face)).or_insert(0) += 1;
        }
    }
    bricks
        .iter()
        .flat_map(faces)
        .filter(|face| uses.get(&key(face)) == Some(&1))
        .collect()
}

/// Each four-sided face cut into two triangles that keep its outward side.
pub fn triangles(faces: &[[usize; 4]]) -> Vec<[usize; 3]> {
    faces
        .iter()
        .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
        .collect()
}

/// Every edge of the given faces once, as a pair of node indices with the
/// smaller first.
pub fn edges(faces: &[[usize; 4]]) -> Vec<[usize; 2]> {
    let mut edges: Vec<[usize; 2]> = faces
        .iter()
        .flat_map(|face| {
            (0..4).map(move |corner| {
                let (a, b) = (face[corner], face[(corner + 1) % 4]);
                [a.min(b), a.max(b)]
            })
        })
        .collect();
    edges.sort_unstable();
    edges.dedup();
    edges
}

/// The volume enclosed by a closed surface of outward-facing triangles whose
/// corners are at `positions`, in cubic metres.
pub fn enclosed_volume(positions: &[Vector3<f64>], triangles: &[[usize; 3]]) -> f64 {
    triangles
        .iter()
        .map(|&[a, b, c]| positions[a].dot(&positions[b].cross(&positions[c])) / 6.0)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tissue::solid::{Material, Solid};

    fn block(divisions: [usize; 3]) -> Solid {
        let material = Material {
            shear_modulus: 1.0e4,
            bulk_modulus: 1.0e7,
            fibre_law: None,
        };
        match Solid::block(
            Vector3::new(0.01, -0.02, 0.03),
            Vector3::new(0.04, 0.02, 0.03),
            divisions,
            material,
            Vector3::x(),
        ) {
            Ok(solid) => solid,
            Err(error) => panic!("{error}"),
        }
    }

    fn bricks(solid: &Solid) -> Vec<[usize; 8]> {
        solid.elements().iter().map(|e| e.nodes).collect()
    }

    #[test]
    fn one_brick_has_six_faces_that_all_face_outwards() {
        let solid = block([1, 1, 1]);
        let faces = outer_faces(&bricks(&solid));
        assert_eq!(faces.len(), 6);
        let x = solid.reference();
        let centre = x.iter().sum::<Vector3<f64>>() / 8.0;
        for face in &faces {
            let [a, b, c, d] = face.map(|node| x[node]);
            let normal = (b - a).cross(&(c - a));
            let middle = (a + b + c + d) / 4.0;
            assert!(
                normal.dot(&(middle - centre)) > 0.0,
                "{face:?} faces inwards"
            );
        }
    }

    #[test]
    fn faces_shared_by_two_bricks_are_left_out() {
        // Two bricks side by side share one face: 12 faces less the shared pair.
        assert_eq!(outer_faces(&bricks(&block([2, 1, 1]))).len(), 10);
        // A 2 × 3 × 4 block shows 2 (2·3 + 3·4 + 2·4) = 52 faces.
        assert_eq!(outer_faces(&bricks(&block([2, 3, 4]))).len(), 52);
    }

    #[test]
    fn the_surface_is_closed() {
        // On a closed surface every edge is shared by exactly two faces, so
        // four edges per face count each edge twice.
        let faces = outer_faces(&bricks(&block([2, 3, 4])));
        assert_eq!(2 * edges(&faces).len(), 4 * faces.len());
        let mut uses: BTreeMap<[usize; 2], usize> = BTreeMap::new();
        for face in &faces {
            for corner in 0..4 {
                let (a, b) = (face[corner], face[(corner + 1) % 4]);
                *uses.entry([a.min(b), a.max(b)]).or_insert(0) += 1;
            }
        }
        assert!(uses.values().all(|&count| count == 2));
    }

    #[test]
    fn the_surface_encloses_the_volume_of_the_body() {
        let solid = block([2, 3, 4]);
        let surface = triangles(&outer_faces(&bricks(&solid)));
        let volume = enclosed_volume(solid.reference(), &surface);
        assert!((volume - solid.reference_volume()).abs() < 1e-12 * solid.reference_volume());
        // A uniform deformation multiplies the enclosed volume by its determinant.
        let gradient = nalgebra::Matrix3::new(1.2, 0.1, 0.0, -0.05, 0.9, 0.2, 0.0, 0.1, 1.1);
        let moved: Vec<Vector3<f64>> = solid.reference().iter().map(|p| gradient * p).collect();
        let expected = gradient.determinant() * solid.reference_volume();
        assert!((enclosed_volume(&moved, &surface) - expected).abs() < 1e-12 * expected);
        let state = match solid.assemble(&moved, &[], None) {
            Ok(state) => state,
            Err(error) => panic!("{error}"),
        };
        assert!((state.total_volume_ratio - gradient.determinant()).abs() < 1e-12);
    }
}
