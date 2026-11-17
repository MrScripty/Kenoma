//! A muscle as a map from the unit cube, and fibres drawn in the cube.
//!
//! A **parametrisation** of a body is a map `ϕ` that sends each point
//! `p = (u, v, w)` of the unit cube to a point of the body: `u` runs along
//! the muscle, `v` across it and `w` through its depth. Its Jacobian
//! `J = ∂ϕ/∂p` carries a small arrow drawn in the cube to the arrow it
//! becomes in the body. Where `det J > 0` the map neither folds nor
//! squashes a piece of the cube flat.
//!
//! A **fibre template** is a field of directions `t(p)` drawn in the cube,
//! after Blemker & Delp (2005): parallel, pennate, curved or fanned. The
//! fibre direction in the body is the template pushed forward,
//! `a = J t / |J t|`. Where `det J ≠ 0` and `t ≠ 0`, `J t ≠ 0`, so `a` is
//! defined; and a template that runs along a face of the cube gives fibres
//! that run along that face's image (proved in `proofs/Kenoma/Shape.lean`,
//! `push_forward_nonzero` and `push_forward_tangent`).
//!
//! The Jacobian is found here by central differences, which is exact to
//! rounding for the maps in this module (polynomials and sines of low
//! order over the step) and to about 10⁻⁸ of the map's size otherwise.

use std::f64::consts::PI;

use nalgebra::{Matrix3, Vector3};

use super::ShapeError;
use crate::geometry::mesh::TriangleMesh;

/// Step of the central differences, in cube units.
const STEP: f64 = 1e-6;

/// A map from the unit cube to a body.
pub trait CubeMap {
    /// The point of the body at cube point `p`.
    fn point(&self, p: &Vector3<f64>) -> Vector3<f64>;

    /// The Jacobian `∂ϕ/∂p` at `p`: column `i` is the image of a unit step
    /// along cube axis `i`.
    fn jacobian(&self, p: &Vector3<f64>) -> Matrix3<f64> {
        let mut j = Matrix3::zeros();
        for axis in 0..3 {
            let mut step = Vector3::zeros();
            step[axis] = STEP;
            let column = (self.point(&(p + step)) - self.point(&(p - step))) / (2.0 * STEP);
            j.set_column(axis, &column);
        }
        j
    }

    /// The cube point whose image is `x`, by Newton's method from `guess`;
    /// `None` if it does not converge to within 10⁻¹² of the body's size.
    fn invert(&self, x: &Vector3<f64>, guess: &Vector3<f64>) -> Option<Vector3<f64>> {
        let mut p = *guess;
        let scale = (self.point(&Vector3::repeat(1.0)) - self.point(&Vector3::zeros()))
            .norm()
            .max(f64::MIN_POSITIVE);
        for _ in 0..50 {
            let residual = self.point(&p) - x;
            if residual.norm() < 1e-12 * scale {
                return Some(p);
            }
            let step = self.jacobian(&p).lu().solve(&residual)?;
            p -= step;
        }
        None
    }
}

/// A spindle: straight along x for `length`, a rectangular section whose
/// half-width (y) and half-depth (z) swell from their end values to their
/// belly values as `sin(π u)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spindle {
    pub length: f64,
    pub end_half_width: f64,
    pub belly_half_width: f64,
    pub end_half_depth: f64,
    pub belly_half_depth: f64,
}

impl Spindle {
    fn swell(&self, u: f64) -> (f64, f64) {
        let s = (PI * u).sin();
        (
            self.end_half_width + (self.belly_half_width - self.end_half_width) * s,
            self.end_half_depth + (self.belly_half_depth - self.end_half_depth) * s,
        )
    }
}

impl CubeMap for Spindle {
    fn point(&self, p: &Vector3<f64>) -> Vector3<f64> {
        let (hw, hd) = self.swell(p.x);
        Vector3::new(
            self.length * (p.x - 0.5),
            (2.0 * p.y - 1.0) * hw,
            (2.0 * p.z - 1.0) * hd,
        )
    }
}

/// A bar of rectangular section bent along an arc of radius
/// `bend_radius` through `angle`, in the xy plane about the z axis: the
/// centre line starts on the y axis heading +x and turns towards −y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BentBar {
    pub bend_radius: f64,
    pub angle: f64,
    pub half_width: f64,
    pub half_depth: f64,
}

impl CubeMap for BentBar {
    fn point(&self, p: &Vector3<f64>) -> Vector3<f64> {
        let phi = self.angle * p.x;
        let r = self.bend_radius + (2.0 * p.y - 1.0) * self.half_width;
        Vector3::new(
            r * phi.sin(),
            r * phi.cos(),
            (2.0 * p.z - 1.0) * self.half_depth,
        )
    }
}

/// A broad flat block lying on a bone, in the manner of brachialis: along
/// x for `length`, its face `w = 0` flat on the plane z = 0 (the bone), its
/// width tapering linearly from `origin_width` to `insertion_width` and its
/// thickness swelling from `end_thickness` to `belly_thickness` as
/// `sin(π u)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BroadBlock {
    pub length: f64,
    pub origin_width: f64,
    pub insertion_width: f64,
    pub end_thickness: f64,
    pub belly_thickness: f64,
}

impl CubeMap for BroadBlock {
    fn point(&self, p: &Vector3<f64>) -> Vector3<f64> {
        let width = self.origin_width + (self.insertion_width - self.origin_width) * p.x;
        let thickness =
            self.end_thickness + (self.belly_thickness - self.end_thickness) * (PI * p.x).sin();
        Vector3::new(
            self.length * (p.x - 0.5),
            (p.y - 0.5) * width,
            p.z * thickness,
        )
    }
}

/// A direction field drawn in the unit cube.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FibreTemplate {
    /// Every fibre along `u`.
    Parallel,
    /// Fibres in the `u`–`w` plane at `angle` to the `u` axis, from the face
    /// `w = 0` to the face `w = 1`: one sheet of tendon on each face.
    Unipennate { angle: f64 },
    /// Fibres in the `u`–`v` plane at `angle` to the `u` axis, slanting away
    /// from the sheet `v = ½` on either side of it: a central tendon.
    Bipennate { angle: f64 },
    /// Fibres that arch through the depth, `w = w₀ + 4 rise · u(1 − u)`:
    /// both attachments on the same side.
    Curved { rise: f64 },
    /// Fibres that start spread over the face `u = 0` and converge towards
    /// the middle of the face `u = 1`, closing the gap by the fraction
    /// `convergence` (below 1).
    Fanned { convergence: f64 },
}

impl FibreTemplate {
    /// The template's unit direction in the cube at `p`.
    pub fn direction(&self, p: &Vector3<f64>) -> Vector3<f64> {
        let t = match *self {
            Self::Parallel => Vector3::x(),
            Self::Unipennate { angle } => Vector3::new(angle.cos(), 0.0, angle.sin()),
            Self::Bipennate { angle } => {
                let side = if p.y < 0.5 { -1.0 } else { 1.0 };
                Vector3::new(angle.cos(), side * angle.sin(), 0.0)
            }
            Self::Curved { rise } => Vector3::new(1.0, 0.0, 4.0 * rise * (1.0 - 2.0 * p.x)),
            Self::Fanned { convergence } => {
                let c = convergence.clamp(0.0, 0.99);
                Vector3::new(1.0, -c * (p.y - 0.5) / (1.0 - c * p.x), 0.0)
            }
        };
        t.normalize()
    }
}

/// The template's direction at cube point `p` pushed forward through
/// `map` and made one unit long: the fibre direction in the body. `None`
/// where `J t` vanishes, which cannot happen where `det J ≠ 0`.
pub fn push_forward(
    map: &impl CubeMap,
    template: &FibreTemplate,
    p: &Vector3<f64>,
) -> Option<Vector3<f64>> {
    (map.jacobian(p) * template.direction(p)).try_normalize(0.0)
}

/// The closed surface of the body: each face of the cube divided into a
/// grid (`divisions` cells along u, v and w), mapped, and cut into
/// triangles, facing outwards.
pub fn boundary_surface(
    map: &impl CubeMap,
    divisions: [usize; 3],
) -> Result<TriangleMesh, ShapeError> {
    let [nu, nv, nw] = divisions.map(|n| n.max(1));
    let counts = [nu, nv, nw];
    let index = |g: [usize; 3]| (g[0] + (nu + 1) * (g[1] + (nv + 1) * g[2])) as u32;
    let mut vertices = Vec::with_capacity((nu + 1) * (nv + 1) * (nw + 1));
    for k in 0..=nw {
        for j in 0..=nv {
            for i in 0..=nu {
                vertices.push(map.point(&Vector3::new(
                    i as f64 / nu as f64,
                    j as f64 / nv as f64,
                    k as f64 / nw as f64,
                )));
            }
        }
    }
    let mut triangles = Vec::new();
    for axis in 0..3 {
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        for side in [0, counts[axis]] {
            for i in 0..counts[a] {
                for j in 0..counts[b] {
                    let corner = |di: usize, dj: usize| {
                        let mut g = [0; 3];
                        g[axis] = side;
                        g[a] = i + di;
                        g[b] = j + dj;
                        index(g)
                    };
                    let quad = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                    let [p, q, r, s] = if side == 0 {
                        [quad[0], quad[3], quad[2], quad[1]]
                    } else {
                        quad
                    };
                    triangles.push([p, q, r]);
                    triangles.push([p, r, s]);
                }
            }
        }
    }
    // Keep only the vertices the faces use.
    let mut remap = vec![u32::MAX; vertices.len()];
    let mut kept = Vec::new();
    for triangle in &mut triangles {
        for corner in triangle.iter_mut() {
            let old = *corner as usize;
            let slot = remap
                .get_mut(old)
                .ok_or(ShapeError::Geometry("a face names a missing vertex".into()))?;
            if *slot == u32::MAX {
                *slot = kept.len() as u32;
                kept.push(
                    *vertices
                        .get(old)
                        .ok_or(ShapeError::Geometry("a face names a missing vertex".into()))?,
                );
            }
            *corner = *slot;
        }
    }
    let mesh =
        TriangleMesh::new(kept, triangles).map_err(|e| ShapeError::Geometry(e.to_string()))?;
    Ok(if mesh.signed_volume() < 0.0 {
        mesh.flipped()
    } else {
        mesh
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spindle() -> Spindle {
        Spindle {
            length: 0.12,
            end_half_width: 0.005,
            belly_half_width: 0.015,
            end_half_depth: 0.004,
            belly_half_depth: 0.010,
        }
    }

    #[test]
    fn the_belly_jacobian_is_diagonal_and_the_angle_shrinks() {
        let map = spindle();
        let p = Vector3::new(0.5, 0.75, 0.5);
        let j = map.jacobian(&p);
        assert!((j[(0, 0)] - 0.12).abs() < 1e-9);
        assert!((j[(1, 1)] - 0.030).abs() < 1e-9);
        let a = push_forward(&map, &FibreTemplate::Bipennate { angle: PI / 4.0 }, &p)
            .unwrap_or_else(Vector3::zeros);
        let angle = a.y.atan2(a.x).to_degrees();
        assert!((angle - 14.036).abs() < 1e-3, "{angle}");
    }

    #[test]
    fn inversion_returns_the_cube_point() {
        let map = spindle();
        let p = Vector3::new(0.3, 0.2, 0.9);
        let back = map.invert(&map.point(&p), &Vector3::repeat(0.5));
        assert!(back.is_some_and(|q| (q - p).norm() < 1e-9));
    }
}
