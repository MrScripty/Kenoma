//! The forearm segment's mass divided between the ulna and the radius
//! bodies, each with its own bone.
//!
//! The source gives the forearm as one segment (mass, centre of mass and
//! radii of gyration; `deleva1996`). Each body carries its own bone, with
//! the mass the bone-tissue round derived for it (R18f, slab model) placed
//! at the atlas bone's centroid with the atlas bone's inertia, and a share
//! of the rest of the segment (the soft tissue). The soft tissue is what is
//! left when both bones are taken out of the segment: its mass, centre of
//! mass and inertia follow from the segment's less the bones'. The two
//! bodies together therefore have exactly the segment's mass, centre of
//! mass and inertia in the atlas pose; only the division between them
//! changes. Before, both bodies had the segment's centre of mass, 54 mm
//! from where the two bones' centroids lie apart (R18f section 3).

use biomech::geometry::mesh::TriangleMesh;
use nalgebra::{Matrix3, Vector3};

use crate::BuildError;

/// Mass, centre of mass and inertia about the centre of mass (world axes).
pub type MassProperties = (f64, Vector3<f64>, Matrix3<f64>);

/// Volume, centroid and inertia about the centroid per unit density of a
/// closed, consistently oriented surface, by signed tetrahedra from the
/// origin (exact for a closed polyhedron).
pub fn solid(mesh: &TriangleMesh) -> Result<(f64, Vector3<f64>, Matrix3<f64>), BuildError> {
    let (mut volume, mut first, mut second) = (0.0, Vector3::zeros(), Matrix3::zeros());
    for index in 0..mesh.triangles().len() {
        let [a, b, d] = mesh.triangle(index);
        let tetrahedron = a.dot(&b.cross(&d)) / 6.0;
        volume += tetrahedron;
        first += (a + b + d) * (tetrahedron / 4.0);
        let sum = a + b + d;
        second +=
            (a * a.transpose() + b * b.transpose() + d * d.transpose() + sum * sum.transpose())
                * (tetrahedron / 20.0);
    }
    if volume <= 0.0 || !volume.is_finite() {
        return Err(BuildError::Atlas(format!(
            "a bone surface encloses no volume ({volume:e} m³); it must be closed and outward"
        )));
    }
    let centroid = first / volume;
    let about_centroid = second - centroid * centroid.transpose() * volume;
    let inertia = Matrix3::identity() * about_centroid.trace() - about_centroid;
    Ok((volume, centroid, inertia))
}

/// Inertia of a point mass `mass` at `offset` from the reference point
/// (the parallel-axis term).
fn shifted(mass: f64, offset: &Vector3<f64>) -> Matrix3<f64> {
    (Matrix3::identity() * offset.norm_squared() - offset * offset.transpose()) * mass
}

/// A body made of `parts` (each about its own centre of mass).
fn combined(parts: &[MassProperties]) -> MassProperties {
    let mass: f64 = parts.iter().map(|part| part.0).sum();
    let centre = parts.iter().map(|(m, c, _)| c * *m).sum::<Vector3<f64>>() / mass;
    let inertia = parts
        .iter()
        .map(|(m, c, i)| i + shifted(*m, &(c - centre)))
        .sum();
    (mass, centre, inertia)
}

/// The ulna and radius bodies: `segment` is the whole forearm, `bones` the
/// ulna's and the radius's bone (mass in kilograms, and the atlas surface
/// whose shape places it), `radius_share` the share of the segment's mass
/// carried by the radius.
pub fn split(
    segment: &MassProperties,
    bones: [(f64, &TriangleMesh); 2],
    radius_share: f64,
) -> Result<[MassProperties; 2], BuildError> {
    let bone = |(mass, mesh): (f64, &TriangleMesh)| -> Result<MassProperties, BuildError> {
        let (volume, centroid, unit) = solid(mesh)?;
        Ok((mass, centroid, unit * (mass / volume)))
    };
    let bones = [bone(bones[0])?, bone(bones[1])?];
    let (total, centre, inertia) = segment;
    let soft_mass = total - bones[0].0 - bones[1].0;
    let soft_centre =
        (centre * *total - bones[0].1 * bones[0].0 - bones[1].1 * bones[1].0) / soft_mass;
    let soft_inertia = inertia
        - bones
            .iter()
            .map(|(m, c, i)| i + shifted(*m, &(c - centre)))
            .sum::<Matrix3<f64>>()
        - shifted(soft_mass, &(soft_centre - centre));
    let positive = |matrix: &Matrix3<f64>| matrix.symmetric_eigenvalues().min() > 0.0;
    if !positive(&soft_inertia) {
        return Err(BuildError::Spec(
            "the forearm's soft tissue (segment less bones) has an inertia that is not positive"
                .into(),
        ));
    }
    let carried = [(1.0 - radius_share) * total, radius_share * total];
    let mut bodies = [(0.0, Vector3::zeros(), Matrix3::zeros()); 2];
    for (index, body) in bodies.iter_mut().enumerate() {
        let soft = carried[index] - bones[index].0;
        if soft <= 0.0 {
            return Err(BuildError::Spec(format!(
                "a forearm body's share of the segment ({:.3} kg) is less than its bone",
                carried[index]
            )));
        }
        *body = combined(&[
            bones[index],
            (soft, soft_centre, soft_inertia * (soft / soft_mass)),
        ]);
    }
    Ok(bodies)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A closed box from `low` to `high`, outward triangles.
    fn cuboid(low: Vector3<f64>, high: Vector3<f64>) -> TriangleMesh {
        let corner = |i: u32| {
            Vector3::new(
                if i & 1 == 0 { low.x } else { high.x },
                if i & 2 == 0 { low.y } else { high.y },
                if i & 4 == 0 { low.z } else { high.z },
            )
        };
        let vertices = (0..8).map(corner).collect();
        let triangles = vec![
            [0, 2, 1],
            [1, 2, 3],
            [4, 5, 6],
            [5, 7, 6],
            [0, 1, 4],
            [1, 5, 4],
            [2, 6, 3],
            [3, 6, 7],
            [0, 4, 2],
            [2, 4, 6],
            [1, 3, 5],
            [3, 7, 5],
        ];
        match TriangleMesh::new(vertices, triangles) {
            Ok(mesh) => mesh,
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn a_box_has_the_textbook_volume_centroid_and_inertia() -> Result<(), BuildError> {
        let (a, b, c) = (0.02, 0.03, 0.25);
        let low = Vector3::new(0.1, -0.2, 0.3);
        let (volume, centroid, unit) = solid(&cuboid(low, low + Vector3::new(a, b, c)))?;
        assert!((volume - a * b * c).abs() < 1e-15);
        assert!((centroid - (low + Vector3::new(a, b, c) / 2.0)).norm() < 1e-14);
        let expected =
            Matrix3::from_diagonal(&Vector3::new(b * b + c * c, a * a + c * c, a * a + b * b))
                * (a * b * c / 12.0);
        assert!((unit - expected).norm() < 1e-15 * expected.norm().max(1.0) + 1e-18);
        Ok(())
    }

    #[test]
    fn the_two_bodies_together_are_the_segment() -> Result<(), BuildError> {
        // A forearm-like segment and two thin bones side by side.
        let length = 0.25;
        let segment = (
            1.05,
            Vector3::new(0.0, 0.0, 0.43 * length),
            Matrix3::from_diagonal(&Vector3::new(0.0065, 0.0065, 0.0012)),
        );
        let ulna = cuboid(
            Vector3::new(-0.03, -0.006, 0.0),
            Vector3::new(-0.018, 0.006, length),
        );
        let radius = cuboid(
            Vector3::new(0.018, -0.006, 0.02),
            Vector3::new(0.03, 0.006, length),
        );
        let [u, r] = split(&segment, [(0.057, &ulna), (0.058, &radius)], 0.45)?;
        let whole = combined(&[u, r]);
        assert!((whole.0 - segment.0).abs() < 1e-14);
        assert!((whole.1 - segment.1).norm() < 1e-14);
        assert!((whole.2 - segment.2).norm() < 1e-14);
        assert!((r.0 - 0.45 * 1.05).abs() < 1e-14);
        // Each body's centre lies towards its own bone.
        assert!(r.1.x > segment.1.x && u.1.x < segment.1.x);
        Ok(())
    }
}
