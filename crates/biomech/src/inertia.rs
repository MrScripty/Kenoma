//! Mass properties of rigid bodies.
//!
//! A rigid body is described for dynamics by its mass, its centre of mass and
//! its rotational inertia about the centre of mass, a symmetric 3×3 matrix in
//! kg·m². This module builds that matrix for simple solid shapes, moves it to
//! another reference point (the parallel-axis rule), reads off the inertia
//! about any axis, finds the principal axes and joins several bodies into one.
//! The definitions follow Peraire and Widnall, MIT 16.07 *Dynamics*, lecture
//! L26.

use nalgebra::{Matrix3, Vector3};

/// Mass, centre of mass and rotational inertia about the centre of mass, all
/// expressed in one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MassProperties {
    /// Kilograms.
    pub mass: f64,
    /// Metres.
    pub com: Vector3<f64>,
    /// kg·m².
    pub inertia_about_com: Matrix3<f64>,
}

/// Inertia of a point mass at `position`, about the origin.
pub fn point_mass(mass: f64, position: &Vector3<f64>) -> Matrix3<f64> {
    (Matrix3::identity() * position.norm_squared() - position * position.transpose()) * mass
}

/// A uniform solid cylinder about its centre. `axis` is the direction of the
/// cylinder's length and need not be normalised.
///
/// The inertia is `m r²/2` about the long axis and `m (3 r² + l²)/12` about
/// every axis across it.
pub fn solid_cylinder(mass: f64, radius: f64, length: f64, axis: &Vector3<f64>) -> Matrix3<f64> {
    let along = 0.5 * mass * radius * radius;
    let across = mass * (3.0 * radius * radius + length * length) / 12.0;
    axisymmetric(along, across, axis)
}

/// A uniform rod of negligible thickness about its centre: zero about its own
/// length and `m l²/12` across it.
pub fn thin_rod(mass: f64, length: f64, axis: &Vector3<f64>) -> Matrix3<f64> {
    axisymmetric(0.0, mass * length * length / 12.0, axis)
}

/// A uniform solid sphere about its centre: `2 m r²/5` about every axis.
pub fn solid_sphere(mass: f64, radius: f64) -> Matrix3<f64> {
    Matrix3::identity() * (0.4 * mass * radius * radius)
}

/// A uniform rectangular block with full side lengths `sides` along x, y and z,
/// about its centre.
pub fn solid_box(mass: f64, sides: &Vector3<f64>) -> Matrix3<f64> {
    let (a, b, c) = (sides.x * sides.x, sides.y * sides.y, sides.z * sides.z);
    Matrix3::from_diagonal(&(Vector3::new(b + c, a + c, a + b) * (mass / 12.0)))
}

/// The inertia of a body whose radii of gyration about its x, y and z axes are
/// `radii`: `m r²` on each diagonal entry.
pub fn from_radii_of_gyration(mass: f64, radii: &Vector3<f64>) -> Matrix3<f64> {
    Matrix3::from_diagonal(&radii.map(|r| mass * r * r))
}

/// A body with inertia `along` about `axis` and `across` about every
/// perpendicular axis.
fn axisymmetric(along: f64, across: f64, axis: &Vector3<f64>) -> Matrix3<f64> {
    let n = axis.normalize();
    Matrix3::identity() * across + n * n.transpose() * (along - across)
}

/// The parallel-axis rule: the inertia about a point displaced by `offset`
/// from the centre of mass. The sign of `offset` does not matter.
pub fn shifted(inertia_about_com: &Matrix3<f64>, mass: f64, offset: &Vector3<f64>) -> Matrix3<f64> {
    inertia_about_com + point_mass(mass, offset)
}

/// The rotational inertia about the axis through the tensor's reference point
/// with direction `axis`, which need not be normalised.
pub fn about_axis(inertia: &Matrix3<f64>, axis: &Vector3<f64>) -> f64 {
    let n = axis.normalize();
    n.dot(&(inertia * n))
}

/// The same inertia expressed in a frame turned by `rotation`, whose columns
/// are the body's axes in the new frame.
pub fn rotated(inertia: &Matrix3<f64>, rotation: &Matrix3<f64>) -> Matrix3<f64> {
    rotation * inertia * rotation.transpose()
}

/// Principal moments in ascending order, and the principal axes as the
/// columns of a right-handed rotation matrix in the same order.
pub fn principal(inertia: &Matrix3<f64>) -> (Vector3<f64>, Matrix3<f64>) {
    let eigen = inertia.symmetric_eigen();
    let mut order = [0, 1, 2];
    order.sort_by(|&a, &b| eigen.eigenvalues[a].total_cmp(&eigen.eigenvalues[b]));
    let moments = Vector3::new(
        eigen.eigenvalues[order[0]],
        eigen.eigenvalues[order[1]],
        eigen.eigenvalues[order[2]],
    );
    let first = eigen.eigenvectors.column(order[0]).into_owned();
    let second = eigen.eigenvectors.column(order[1]).into_owned();
    // The third axis completes a right-handed frame whatever sign the solver chose.
    let third = first.cross(&second);
    (moments, Matrix3::from_columns(&[first, second, third]))
}

/// Joins bodies that are rigidly fixed together and described in one frame.
pub fn combine(parts: &[MassProperties]) -> MassProperties {
    let mass: f64 = parts.iter().map(|part| part.mass).sum();
    let com = if mass > 0.0 {
        parts
            .iter()
            .map(|part| part.com * part.mass)
            .sum::<Vector3<f64>>()
            / mass
    } else {
        Vector3::zeros()
    };
    let inertia_about_com = parts
        .iter()
        .map(|part| shifted(&part.inertia_about_com, part.mass, &(part.com - com)))
        .sum();
    MassProperties {
        mass,
        com,
        inertia_about_com,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spatial::{rotation_about, spatial_inertia};

    /// Inertia of a uniform cylinder along y, summed over a fine grid of small pieces.
    fn cylinder_by_summation(mass: f64, radius: f64, length: f64) -> Matrix3<f64> {
        let (n, layers) = (100, 50);
        let mut cells = Vec::new();
        for i in 0..n {
            for k in 0..n {
                let x = radius * (2.0 * (f64::from(i) + 0.5) / f64::from(n) - 1.0);
                let z = radius * (2.0 * (f64::from(k) + 0.5) / f64::from(n) - 1.0);
                if x * x + z * z <= radius * radius {
                    cells.push((x, z));
                }
            }
        }
        let piece = mass / (cells.len() * layers) as f64;
        let mut inertia = Matrix3::zeros();
        for layer in 0..layers {
            let y = length * ((f64::from(layer as u32) + 0.5) / f64::from(layers as u32) - 0.5);
            for &(x, z) in &cells {
                inertia += point_mass(piece, &Vector3::new(x, y, z));
            }
        }
        inertia
    }

    #[test]
    fn solid_cylinder_matches_a_sum_over_small_pieces() {
        let (mass, radius, length) = (1.2, 0.04, 0.25);
        let formula = solid_cylinder(mass, radius, length, &Vector3::y());
        let summed = cylinder_by_summation(mass, radius, length);
        assert!((formula[(1, 1)] - 0.5 * mass * radius * radius).abs() < 1e-15);
        // The grid resolves the round cross-section to about one part in a thousand.
        assert!((formula - summed).norm() < 2e-3 * formula.norm());
        assert!(summed[(0, 1)].abs() < 1e-12 && summed[(0, 2)].abs() < 1e-12);
    }

    #[test]
    fn a_thin_cylinder_is_a_thin_rod() {
        let rod = thin_rod(2.0, 0.6, &Vector3::x());
        let cylinder = solid_cylinder(2.0, 1e-6, 0.6, &Vector3::x());
        assert!((rod - cylinder).norm() < 1e-11);
        assert!((rod[(1, 1)] - 2.0 * 0.36 / 12.0).abs() < 1e-15);
    }

    #[test]
    fn parallel_axis_rule_gives_the_rod_about_its_end() {
        // m l²/12 about the centre becomes m l²/3 about an end.
        let (mass, length) = (1.5, 0.4);
        let about_end = shifted(
            &thin_rod(mass, length, &Vector3::y()),
            mass,
            &Vector3::new(0.0, 0.5 * length, 0.0),
        );
        assert!(
            (about_axis(&about_end, &Vector3::z()) - mass * length * length / 3.0).abs() < 1e-15
        );
        assert!(about_axis(&about_end, &Vector3::y()).abs() < 1e-15);
    }

    #[test]
    fn shifted_inertia_agrees_with_the_spatial_inertia_block() {
        let inertia = Matrix3::new(
            0.02, 0.002, -0.001, 0.002, 0.004, 0.003, -0.001, 0.003, 0.021,
        );
        let (mass, com) = (2.1, Vector3::new(0.02, -0.14, 0.01));
        let spatial = spatial_inertia(mass, &com, &inertia);
        let block = spatial.fixed_view::<3, 3>(0, 0).into_owned();
        assert!((shifted(&inertia, mass, &com) - block).norm() < 1e-15);
    }

    #[test]
    fn inertia_about_a_tilted_axis_mixes_the_principal_moments() {
        // About an axis tilted by θ from the long axis: I = I_long cos²θ + I_across sin²θ.
        let tensor = solid_cylinder(1.2, 0.04, 0.25, &Vector3::y());
        let (along, across) = (0.00096, 0.00673);
        for degrees in [0.0_f64, 30.0, 45.0, 90.0] {
            let (s, c) = degrees.to_radians().sin_cos();
            let expected = along * c * c + across * s * s;
            let found = about_axis(&tensor, &Vector3::new(s, c, 0.0));
            assert!((found - expected).abs() < 1e-15, "{degrees}°: {found}");
        }
    }

    #[test]
    fn principal_axes_are_recovered_from_a_turned_block() {
        let own = solid_box(3.0, &Vector3::new(0.1, 0.4, 0.2));
        let turn = rotation_about(&Vector3::new(0.6, 0.0, 0.8), 0.7);
        let (moments, axes) = principal(&rotated(&own, &turn));
        // Ascending moments: about y (the longest side), then z, then x.
        let expected = Vector3::new(own[(1, 1)], own[(2, 2)], own[(0, 0)]);
        assert!((moments - expected).norm() < 1e-14);
        assert!((axes.determinant() - 1.0).abs() < 1e-12);
        // The smallest moment belongs to the block's long side.
        let long_side = turn * Vector3::y();
        assert!((axes.column(0).dot(&long_side).abs() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn two_point_masses_combine_into_a_dumbbell() {
        let part = |mass: f64, x: f64| MassProperties {
            mass,
            com: Vector3::new(x, 0.0, 0.0),
            inertia_about_com: Matrix3::zeros(),
        };
        let whole = combine(&[part(1.0, 0.0), part(3.0, 0.4)]);
        assert!((whole.mass - 4.0).abs() < 1e-15);
        assert!((whole.com - Vector3::new(0.3, 0.0, 0.0)).norm() < 1e-15);
        // Reduced mass m1 m2/(m1+m2) times separation squared, about y and z.
        let expected = 1.0 * 3.0 / 4.0 * 0.4 * 0.4;
        assert!((whole.inertia_about_com[(1, 1)] - expected).abs() < 1e-15);
        assert!((whole.inertia_about_com[(2, 2)] - expected).abs() < 1e-15);
        assert!(whole.inertia_about_com[(0, 0)].abs() < 1e-15);
    }

    #[test]
    fn sphere_and_gyration_radii() {
        assert!((solid_sphere(5.0, 0.1)[(2, 2)] - 0.02).abs() < 1e-15);
        let tensor = from_radii_of_gyration(2.0, &Vector3::new(0.1, 0.2, 0.3));
        assert!((tensor.diagonal() - Vector3::new(0.02, 0.08, 0.18)).norm() < 1e-15);
    }
}
