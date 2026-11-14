//! Orientation of a rigid body in three dimensions.
//!
//! An orientation is stored either as a rotation matrix whose columns are the
//! body's axes expressed in the fixed frame, or as a unit quaternion
//! `(w, x, y, z) = (cos(θ/2), sin(θ/2) n)` for a turn by `θ` about the unit
//! axis `n`. Both describe the same active rotation: they take a vector fixed
//! in the body from its starting direction to its current one. The quaternion
//! formulas are those of Diebel, *Representing Attitude* (2006), section 6,
//! written for active rotations.

use nalgebra::{Matrix3, Vector3};

use crate::spatial::rotation_about;

/// A quaternion. Every constructor in this module returns one of unit length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternion {
    pub w: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Quaternion {
    /// No rotation.
    pub const IDENTITY: Self = Self {
        w: 1.0,
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// A turn by `angle` radians about `axis`, which need not be normalised.
    pub fn from_axis_angle(axis: &Vector3<f64>, angle: f64) -> Self {
        let n = axis.normalize();
        let (s, c) = (0.5 * angle).sin_cos();
        Self {
            w: c,
            x: s * n.x,
            y: s * n.y,
            z: s * n.z,
        }
    }

    fn vector(&self) -> Vector3<f64> {
        Vector3::new(self.x, self.y, self.z)
    }

    /// The Hamilton product `self ⊗ rhs`: the rotation `rhs` followed by the
    /// rotation `self`, both about axes fixed in space.
    pub fn multiply(&self, rhs: &Self) -> Self {
        let (a, b) = (self.vector(), rhs.vector());
        let v = b * self.w + a * rhs.w + a.cross(&b);
        Self {
            w: self.w * rhs.w - a.dot(&b),
            x: v.x,
            y: v.y,
            z: v.z,
        }
    }

    /// The rotation `self` followed by `next`, both about axes fixed in space.
    pub fn then(&self, next: &Self) -> Self {
        next.multiply(self)
    }

    /// The opposite rotation of a unit quaternion.
    pub fn conjugate(&self) -> Self {
        Self {
            w: self.w,
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }

    pub fn norm(&self) -> f64 {
        (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    /// The same rotation with unit length restored after accumulated rounding.
    pub fn normalized(&self) -> Self {
        let n = self.norm();
        Self {
            w: self.w / n,
            x: self.x / n,
            y: self.y / n,
            z: self.z / n,
        }
    }

    /// Rotates a vector: the vector part of `q v q*`.
    pub fn rotate(&self, v: &Vector3<f64>) -> Vector3<f64> {
        let u = self.vector();
        let t = u.cross(v) * 2.0;
        v + t * self.w + u.cross(&t)
    }

    /// The rotation matrix of a unit quaternion.
    pub fn to_matrix(&self) -> Matrix3<f64> {
        let (w, x, y, z) = (self.w, self.x, self.y, self.z);
        Matrix3::new(
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - w * z),
            2.0 * (x * z + w * y),
            2.0 * (x * y + w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - w * x),
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        )
    }

    /// The unit quaternion, with `w ≥ 0`, of a rotation matrix.
    pub fn from_matrix(m: &Matrix3<f64>) -> Self {
        // Shepperd's method: divide by the largest of the four candidates.
        let trace = m.trace();
        let q = if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            Self {
                w: 0.25 * s,
                x: (m[(2, 1)] - m[(1, 2)]) / s,
                y: (m[(0, 2)] - m[(2, 0)]) / s,
                z: (m[(1, 0)] - m[(0, 1)]) / s,
            }
        } else if m[(0, 0)] >= m[(1, 1)] && m[(0, 0)] >= m[(2, 2)] {
            let s = (1.0 + m[(0, 0)] - m[(1, 1)] - m[(2, 2)]).sqrt() * 2.0;
            Self {
                w: (m[(2, 1)] - m[(1, 2)]) / s,
                x: 0.25 * s,
                y: (m[(0, 1)] + m[(1, 0)]) / s,
                z: (m[(0, 2)] + m[(2, 0)]) / s,
            }
        } else if m[(1, 1)] >= m[(2, 2)] {
            let s = (1.0 + m[(1, 1)] - m[(0, 0)] - m[(2, 2)]).sqrt() * 2.0;
            Self {
                w: (m[(0, 2)] - m[(2, 0)]) / s,
                x: (m[(0, 1)] + m[(1, 0)]) / s,
                y: 0.25 * s,
                z: (m[(1, 2)] + m[(2, 1)]) / s,
            }
        } else {
            let s = (1.0 + m[(2, 2)] - m[(0, 0)] - m[(1, 1)]).sqrt() * 2.0;
            Self {
                w: (m[(1, 0)] - m[(0, 1)]) / s,
                x: (m[(0, 2)] + m[(2, 0)]) / s,
                y: (m[(1, 2)] + m[(2, 1)]) / s,
                z: 0.25 * s,
            }
        };
        let q = q.normalized();
        if q.w < 0.0 {
            Self {
                w: -q.w,
                x: -q.x,
                y: -q.y,
                z: -q.z,
            }
        } else {
            q
        }
    }

    /// The single turn this quaternion stands for: a unit axis and an angle
    /// from 0 to π radians. With no rotation the axis is reported as +x.
    pub fn axis_angle(&self) -> (Vector3<f64>, f64) {
        let q = if self.w < 0.0 {
            Self {
                w: -self.w,
                x: -self.x,
                y: -self.y,
                z: -self.z,
            }
        } else {
            *self
        };
        let sine = q.vector().norm();
        if sine < 1e-14 {
            (Vector3::x(), 0.0)
        } else {
            (q.vector() / sine, 2.0 * sine.atan2(q.w))
        }
    }

    /// The angle, from 0 to π radians, of the single turn that carries this
    /// orientation into `other`.
    pub fn angle_to(&self, other: &Self) -> f64 {
        other.multiply(&self.conjugate()).axis_angle().1
    }

    /// The orientation after turning for `dt` seconds at the constant angular
    /// velocity `omega` (radians per second, in the fixed frame).
    pub fn advanced(&self, omega: &Vector3<f64>, dt: f64) -> Self {
        let rate = omega.norm();
        if rate == 0.0 {
            return *self;
        }
        Self::from_axis_angle(omega, rate * dt)
            .multiply(self)
            .normalized()
    }
}

/// The rotation built by turning about `axes[0]` by `angles[0]`, then about
/// the carried `axes[1]` by `angles[1]`, then about the twice-carried
/// `axes[2]` by `angles[2]`. Each axis is given in the body's own frame, so
/// the result is the matrix product `R₁ R₂ R₃`.
pub fn angle_sequence(axes: &[Vector3<f64>; 3], angles: &[f64; 3]) -> Matrix3<f64> {
    rotation_about(&axes[0].normalize(), angles[0])
        * rotation_about(&axes[1].normalize(), angles[1])
        * rotation_about(&axes[2].normalize(), angles[2])
}

/// The world directions of the three axes of [`angle_sequence`] at the given
/// angles, as the columns of a matrix. The angular velocity of the body is
/// this matrix times the three angle rates; the matrix loses rank when the
/// first and third axes line up (gimbal lock).
pub fn angle_sequence_axes(axes: &[Vector3<f64>; 3], angles: &[f64; 3]) -> Matrix3<f64> {
    let first = rotation_about(&axes[0].normalize(), angles[0]);
    let second = first * rotation_about(&axes[1].normalize(), angles[1]);
    Matrix3::from_columns(&[
        axes[0].normalize(),
        first * axes[1].normalize(),
        second * axes[2].normalize(),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

    fn close(a: &Vector3<f64>, b: &Vector3<f64>) -> bool {
        (a - b).norm() < 1e-12
    }

    #[test]
    fn a_quarter_turn_about_z_takes_x_to_y() {
        let q = Quaternion::from_axis_angle(&Vector3::z(), FRAC_PI_2);
        assert!((q.w - FRAC_1_SQRT_2).abs() < 1e-15 && (q.z - FRAC_1_SQRT_2).abs() < 1e-15);
        assert!(close(&q.rotate(&Vector3::x()), &Vector3::y()));
        assert!((q.norm() - 1.0).abs() < 1e-15);
    }

    #[test]
    fn quaternion_and_matrix_rotate_alike() {
        let axis = Vector3::new(0.3, -0.5, 0.8).normalize();
        let v = Vector3::new(0.7, 0.2, -1.1);
        for angle in [-2.5, -0.4, 0.0, 1.3, 3.0] {
            let q = Quaternion::from_axis_angle(&axis, angle);
            let matrix = rotation_about(&axis, angle);
            assert!(close(&q.rotate(&v), &(matrix * v)));
            assert!((q.to_matrix() - matrix).norm() < 1e-12);
        }
    }

    #[test]
    fn product_matches_the_matrix_product_and_order_matters() {
        let a = Quaternion::from_axis_angle(&Vector3::z(), FRAC_PI_2);
        let b = Quaternion::from_axis_angle(&Vector3::x(), FRAC_PI_2);
        let (ma, mb) = (a.to_matrix(), b.to_matrix());
        assert!((a.then(&b).to_matrix() - mb * ma).norm() < 1e-12);
        assert!((b.then(&a).to_matrix() - ma * mb).norm() < 1e-12);
        // Two quarter turns about perpendicular axes make a third of a turn
        // about a diagonal, and the two orders give different diagonals.
        let (axis_ab, angle_ab) = a.then(&b).axis_angle();
        let (axis_ba, angle_ba) = b.then(&a).axis_angle();
        assert!((angle_ab - 2.0 * PI / 3.0).abs() < 1e-12);
        assert!((angle_ba - 2.0 * PI / 3.0).abs() < 1e-12);
        let third = 1.0 / 3.0_f64.sqrt();
        assert!(close(&axis_ab, &Vector3::new(third, -third, third)));
        assert!(close(&axis_ba, &Vector3::new(third, third, third)));
        // The two results differ from each other by a third of a turn as well.
        assert!((a.then(&b).angle_to(&b.then(&a)) - 2.0 * PI / 3.0).abs() < 1e-12);
    }

    #[test]
    fn matrix_round_trip_covers_every_branch() {
        let cases = [
            (Vector3::new(0.2, 0.4, 0.9), 0.3),
            (Vector3::x(), 3.1),
            (Vector3::y(), 3.1),
            (Vector3::z(), 3.1),
            (Vector3::new(-0.7, 0.1, 0.4), 2.9),
        ];
        for (axis, angle) in cases {
            let q = Quaternion::from_axis_angle(&axis, angle);
            let back = Quaternion::from_matrix(&q.to_matrix());
            assert!(back.w >= 0.0);
            assert!((back.to_matrix() - q.to_matrix()).norm() < 1e-12);
            let (found_axis, found_angle) = back.axis_angle();
            assert!((found_angle - angle).abs() < 1e-9);
            assert!(close(&found_axis, &axis.normalize()));
        }
    }

    #[test]
    fn steady_turning_adds_up_to_the_expected_angle() {
        let omega = Vector3::new(0.0, 0.0, 2.0);
        let mut q = Quaternion::IDENTITY;
        for _ in 0..100 {
            q = q.advanced(&omega, 0.01);
        }
        // 2 rad/s for 1 s is a 2 rad turn about z.
        let (axis, angle) = q.axis_angle();
        assert!((angle - 2.0).abs() < 1e-12);
        assert!(close(&axis, &Vector3::z()));
        assert!((q.norm() - 1.0).abs() < 1e-15);
    }

    #[test]
    fn three_angle_sequence_locks_when_first_and_third_axes_align() {
        let axes = [Vector3::z(), Vector3::x(), Vector3::y()];
        let free = angle_sequence_axes(&axes, &[0.4, 0.3, -0.2]);
        assert!((free.determinant().abs() - 0.3_f64.cos()).abs() < 1e-12);
        // With the middle angle at a quarter turn the third axis lies along the first.
        let locked = angle_sequence_axes(&axes, &[0.4, FRAC_PI_2, -0.2]);
        assert!(locked.determinant().abs() < 1e-12);
        assert!(close(&locked.column(2).into_owned(), &Vector3::z()));
        // There, only the sum of the first and third angles matters.
        let one = angle_sequence(&axes, &[0.4, FRAC_PI_2, -0.2]);
        let two = angle_sequence(&axes, &[0.1, FRAC_PI_2, 0.1]);
        assert!((one - two).norm() < 1e-12);
    }
}
