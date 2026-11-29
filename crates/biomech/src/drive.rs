//! Driven joint coordinates: joints whose value is a function of the free
//! coordinates rather than a freedom of its own.
//!
//! A shoulder rhythm is the example: the collar bone and the shoulder blade
//! turn as functions of how far the arm is raised. Written `q` for the free
//! coordinates and `φ(q)` for the driven ones, the whole set of joint
//! coordinates is `(q, φ(q))`, its rate `J q̇` and its acceleration
//! `J q̈ + q̇ᵀ∇²φ q̇` with `J = [I; ∇φ]`. A joint force `τ` on the whole set is
//! the force `Jᵀτ` on the free coordinates (virtual work), so the driven
//! joints act as ideal, workless constraints
//! ([`crate::multibody::Multibody::with_drives`]).

use std::fmt::Debug;

use nalgebra::DVector;

/// The value of a driven coordinate and its first two derivatives along a
/// motion of the free coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct Driven {
    /// The coordinate, in radians or metres.
    pub value: f64,
    /// Its gradient with respect to the free coordinates.
    pub gradient: DVector<f64>,
    /// `q̇ᵀ ∇²φ q̇`: its second rate of change at zero free acceleration.
    pub curvature: f64,
}

/// A coordinate given as a smooth function of the free coordinates.
pub trait Drive: Debug + Send + Sync {
    /// The value, gradient and curvature at free coordinates `q` moving at
    /// `qd`. Implementations must be twice continuously differentiable
    /// wherever the dynamics are integrated.
    fn drive(&self, q: &DVector<f64>, qd: &DVector<f64>) -> Driven;
}
