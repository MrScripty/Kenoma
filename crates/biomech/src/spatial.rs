//! Six-dimensional spatial vector algebra for rigid-body dynamics.
//!
//! Conventions follow Featherstone, *Rigid Body Dynamics Algorithms* (2008),
//! chapter 2. A spatial motion vector stacks angular over linear velocity,
//! `[ω; v]`, where `v` is the velocity of the body-fixed point at the
//! coordinate origin. A spatial force vector stacks moment over force,
//! `[n; f]`, with the moment taken about the coordinate origin.

use nalgebra::{Matrix3, Matrix6, Vector3, Vector6};

/// Cross-product matrix: `skew(a) * b == a × b`.
pub fn skew(a: &Vector3<f64>) -> Matrix3<f64> {
    Matrix3::new(0.0, -a.z, a.y, a.z, 0.0, -a.x, -a.y, a.x, 0.0)
}

/// Rotation by `angle` radians about the unit vector `axis` (Rodrigues).
pub fn rotation_about(axis: &Vector3<f64>, angle: f64) -> Matrix3<f64> {
    let k = skew(axis);
    Matrix3::identity() + k * angle.sin() + k * k * (1.0 - angle.cos())
}

fn angular(v: &Vector6<f64>) -> Vector3<f64> {
    Vector3::new(v.x, v.y, v.z)
}

fn linear(v: &Vector6<f64>) -> Vector3<f64> {
    Vector3::new(v.w, v.a, v.b)
}

fn stack(top: &Vector3<f64>, bottom: &Vector3<f64>) -> Vector6<f64> {
    Vector6::new(top.x, top.y, top.z, bottom.x, bottom.y, bottom.z)
}

/// Spatial motion vector `[ω; v]`.
pub fn motion(angular_part: &Vector3<f64>, linear_part: &Vector3<f64>) -> Vector6<f64> {
    stack(angular_part, linear_part)
}

/// Spatial force vector `[n; f]` for a force `f` acting at `point`, both
/// expressed in the same frame, with the moment taken about that frame's origin.
pub fn force_at_point(force: &Vector3<f64>, point: &Vector3<f64>) -> Vector6<f64> {
    stack(&point.cross(force), force)
}

/// Motion cross product `v ×` acting on a motion vector.
pub fn cross_motion(v: &Vector6<f64>, m: &Vector6<f64>) -> Vector6<f64> {
    let (w, vl) = (angular(v), linear(v));
    let (mw, ml) = (angular(m), linear(m));
    stack(&w.cross(&mw), &(w.cross(&ml) + vl.cross(&mw)))
}

/// Force cross product `v ×*` acting on a force vector.
pub fn cross_force(v: &Vector6<f64>, f: &Vector6<f64>) -> Vector6<f64> {
    let (w, vl) = (angular(v), linear(v));
    let (n, fl) = (angular(f), linear(f));
    stack(&(w.cross(&n) + vl.cross(&fl)), &w.cross(&fl))
}

/// Coordinate transform between two Cartesian frames A (parent) and B (child).
///
/// `rotation` takes coordinates in A to coordinates in B, and `origin` is the
/// position of B's origin expressed in A.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Xform {
    pub rotation: Matrix3<f64>,
    pub origin: Vector3<f64>,
}

impl Xform {
    pub fn identity() -> Self {
        Self {
            rotation: Matrix3::identity(),
            origin: Vector3::zeros(),
        }
    }

    /// The transform A→C given `self` as A→B and `next` as B→C.
    pub fn then(&self, next: &Xform) -> Xform {
        Xform {
            rotation: next.rotation * self.rotation,
            origin: self.origin + self.rotation.transpose() * next.origin,
        }
    }

    /// Transforms a motion vector from A coordinates to B coordinates.
    pub fn motion_to_child(&self, v: &Vector6<f64>) -> Vector6<f64> {
        let (w, vl) = (angular(v), linear(v));
        stack(
            &(self.rotation * w),
            &(self.rotation * (vl - self.origin.cross(&w))),
        )
    }

    /// Transforms a force vector from B coordinates to A coordinates.
    pub fn force_to_parent(&self, f: &Vector6<f64>) -> Vector6<f64> {
        let rt = self.rotation.transpose();
        let (n, fl) = (rt * angular(f), rt * linear(f));
        stack(&(n + self.origin.cross(&fl)), &fl)
    }

    /// The 6×6 matrix that maps motion vectors from A coordinates to B coordinates.
    pub fn motion_matrix(&self) -> Matrix6<f64> {
        let e = self.rotation;
        let lower = -e * skew(&self.origin);
        let mut x = Matrix6::zeros();
        x.fixed_view_mut::<3, 3>(0, 0).copy_from(&e);
        x.fixed_view_mut::<3, 3>(3, 0).copy_from(&lower);
        x.fixed_view_mut::<3, 3>(3, 3).copy_from(&e);
        x
    }
}

/// Spatial inertia of a rigid body about its frame origin, as a 6×6 matrix.
///
/// `com` is the centre of mass in the body frame and `inertia_about_com` the
/// rotational inertia about the centre of mass, in body axes.
pub fn spatial_inertia(
    mass: f64,
    com: &Vector3<f64>,
    inertia_about_com: &Matrix3<f64>,
) -> Matrix6<f64> {
    let c = skew(com);
    let mut i = Matrix6::zeros();
    i.fixed_view_mut::<3, 3>(0, 0)
        .copy_from(&(inertia_about_com + c * c.transpose() * mass));
    i.fixed_view_mut::<3, 3>(0, 3).copy_from(&(c * mass));
    i.fixed_view_mut::<3, 3>(3, 0)
        .copy_from(&(c.transpose() * mass));
    i.fixed_view_mut::<3, 3>(3, 3)
        .copy_from(&(Matrix3::identity() * mass));
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close6(a: &Vector6<f64>, b: &Vector6<f64>) -> bool {
        (a - b).norm() < 1e-12
    }

    #[test]
    fn motion_matrix_agrees_with_motion_to_child() {
        let x = Xform {
            rotation: rotation_about(&Vector3::new(0.0, 0.6, 0.8), 0.7).transpose(),
            origin: Vector3::new(0.3, -0.2, 0.5),
        };
        let v = Vector6::new(0.1, -0.4, 0.9, 1.2, 0.3, -0.7);
        assert!(close6(&(x.motion_matrix() * v), &x.motion_to_child(&v)));
    }

    #[test]
    fn force_to_parent_is_the_transpose_of_the_motion_transform() {
        // Power is frame independent: f_B · (X v_A) == (Xᵀ f_B) · v_A.
        let x = Xform {
            rotation: rotation_about(&Vector3::new(1.0, 0.0, 0.0), -1.1).transpose(),
            origin: Vector3::new(-0.4, 0.1, 0.2),
        };
        let f = Vector6::new(0.5, 0.2, -0.3, 2.0, -1.0, 0.4);
        assert!(close6(
            &x.force_to_parent(&f),
            &(x.motion_matrix().transpose() * f)
        ));
    }

    #[test]
    fn composition_matches_matrix_product() {
        let a = Xform {
            rotation: rotation_about(&Vector3::new(0.0, 0.0, 1.0), 0.4).transpose(),
            origin: Vector3::new(0.1, 0.2, 0.3),
        };
        let b = Xform {
            rotation: rotation_about(&Vector3::new(0.0, 1.0, 0.0), -0.9).transpose(),
            origin: Vector3::new(-0.3, 0.0, 0.6),
        };
        let product = b.motion_matrix() * a.motion_matrix();
        assert!((a.then(&b).motion_matrix() - product).norm() < 1e-12);
    }

    #[test]
    fn cross_force_is_minus_transpose_of_cross_motion() {
        // (v × m) · f == -m · (v ×* f) for all m, f.
        let v = Vector6::new(0.3, -0.1, 0.8, 0.5, 0.9, -0.2);
        let m = Vector6::new(-0.6, 0.4, 0.1, 0.7, -0.3, 0.2);
        let f = Vector6::new(0.2, 0.5, -0.9, -0.4, 0.6, 0.1);
        let lhs = cross_motion(&v, &m).dot(&f);
        let rhs = -m.dot(&cross_force(&v, &f));
        assert!((lhs - rhs).abs() < 1e-12);
    }

    #[test]
    fn point_mass_inertia_gives_parallel_axis_term() {
        // A point mass m at distance d on the x axis has inertia m d² about y and z.
        let i = spatial_inertia(2.0, &Vector3::new(0.5, 0.0, 0.0), &Matrix3::zeros());
        assert!((i[(1, 1)] - 0.5).abs() < 1e-12);
        assert!((i[(2, 2)] - 0.5).abs() < 1e-12);
        assert!(i[(0, 0)].abs() < 1e-12);
    }
}
