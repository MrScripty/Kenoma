//! Meshes of eight-cornered bricks that follow a swept muscle, and the test
//! of each brick by its Jacobian.
//!
//! A brick's corners `X_a` and the trilinear weights `N_a(ξ)` of the unit
//! cube map each point `ξ` of the cube into the brick, `x(ξ) = Σ N_a(ξ) X_a`.
//! The brick is valid when the Jacobian determinant `det ∂x/∂ξ` is positive
//! throughout: nowhere turned inside out, nowhere squashed flat.
//!
//! **Corners are not enough.** Each column of the Jacobian is linear in two
//! of the cube's coordinates and constant in the third, so its determinant
//! is a polynomial of degree at most 2 in each coordinate. It is fixed by
//! its values at the 27 points with coordinates 0, ½ and 1, and can be
//! written in the tensor-product quadratic Bernstein basis
//! `Bᵢ(ξ₁)Bⱼ(ξ₂)Bₖ(ξ₃)` with `B₀ = (1 − t)²`, `B₁ = 2t(1 − t)`, `B₂ = t²`.
//! Those weights are never negative and sum to 1 on the cube, so the
//! determinant is everywhere at least its smallest Bernstein coefficient:
//! if all 27 are positive, the brick is valid everywhere (proved in
//! `proofs/Kenoma/Shape.lean`, `bernstein_positive`). Positive values at the
//! eight corners alone do not ensure this; [`CORNERS_POSITIVE_INSIDE_NEGATIVE`]
//! is a brick that shows it.
//!
//! **Meshes from a swept section.** At each of `along + 1` stations the
//! section is divided into quadrilaterals, and the quadrilaterals of
//! neighbouring stations are joined into bricks:
//!
//! - the **O-grid** ([`SectionGrid::OGrid`]) puts a square of `n × n`
//!   cells in the middle (`n = around / 4`) and four blocks of
//!   `n × outward` cells between the square's sides and the outline, along
//!   straight lines from each point of the square's edge to the outline
//!   point in the same direction from the centre;
//! - the **polar grid** ([`SectionGrid::Polar`]) joins `around` points of
//!   the outline straight to the centre in `outward` layers. Every brick of
//!   its innermost layer has four of its corners on the axis, where the
//!   map shrinks a whole face to a line and its Jacobian is zero.

use nalgebra::{Matrix3, Vector3};

use super::fourier::FourierSection;
use super::ShapeError;
use crate::tissue::lattice::trilinear_gradients;

/// A brick whose Jacobian determinant is positive at all eight corners
/// (the smallest is 1/8) and negative elsewhere: −5/32 at the middle of the
/// edge between corners 0 and 4, and so also in the brick just inside it.
/// It was found by search: the unit cube with
/// corner 0 moved by (0, −1, −1/8), corner 4 by (0, 0, −1), corner 5 by
/// (−1, 0, 0) and corner 6 by (1/8, 0, 0). Corners are numbered by the bits
/// of their position (ξ₁, then ξ₂, then ξ₃).
pub const CORNERS_POSITIVE_INSIDE_NEGATIVE: [[f64; 3]; 8] = [
    [0.0, -1.0, -0.125],
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [1.0, 1.0, 0.0],
    [0.0, 0.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.125, 1.0, 1.0],
    [1.0, 1.0, 1.0],
];

/// The Jacobian `∂x/∂ξ` of the brick with corners `corners` at `local`.
pub fn jacobian(corners: &[Vector3<f64>; 8], local: &Vector3<f64>) -> Matrix3<f64> {
    let gradients = trilinear_gradients(local);
    let mut j = Matrix3::zeros();
    for (corner, gradient) in corners.iter().zip(gradients.iter()) {
        j += corner * gradient.transpose();
    }
    j
}

/// The 27 Bernstein coefficients of the brick's Jacobian determinant,
/// index `i + 3j + 9k` for the weight `Bᵢ(ξ₁)Bⱼ(ξ₂)Bₖ(ξ₃)`.
pub fn bernstein_coefficients(corners: &[Vector3<f64>; 8]) -> [f64; 27] {
    let at = |i: usize| 0.5 * i as f64;
    let mut values = [0.0; 27];
    for k in 0..3 {
        for j in 0..3 {
            for i in 0..3 {
                values[i + 3 * j + 9 * k] =
                    jacobian(corners, &Vector3::new(at(i), at(j), at(k))).determinant();
            }
        }
    }
    // Along each axis in turn: values at 0, ½, 1 → coefficients
    // b₀ = f(0), b₁ = 2 f(½) − (f(0) + f(1))/2, b₂ = f(1).
    for stride in [1, 3, 9] {
        for base in 0..27 {
            if (base / stride) % 3 != 0 {
                continue;
            }
            let (f0, f1, f2) = (
                values[base],
                values[base + stride],
                values[base + 2 * stride],
            );
            values[base + stride] = 2.0 * f1 - 0.5 * (f0 + f2);
        }
    }
    values
}

/// The determinant of a brick's Jacobian evaluated from its Bernstein
/// coefficients at `local`.
pub fn bernstein_value(coefficients: &[f64; 27], local: &Vector3<f64>) -> f64 {
    let basis = |t: f64| [(1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t];
    let (bu, bv, bw) = (basis(local.x), basis(local.y), basis(local.z));
    let mut sum = 0.0;
    for (k, wk) in bw.iter().enumerate() {
        for (j, wj) in bv.iter().enumerate() {
            for (i, wi) in bu.iter().enumerate() {
                sum += coefficients[i + 3 * j + 9 * k] * wi * wj * wk;
            }
        }
    }
    sum
}

/// How good a brick is, judged by its Jacobian.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrickQuality {
    /// Smallest determinant at the eight corners, in cubic metres.
    pub corner_determinant: f64,
    /// Smallest Bernstein coefficient: a lower bound on the determinant
    /// over the whole brick.
    pub bernstein_bound: f64,
    /// Smallest scaled Jacobian at the corners: the determinant divided by
    /// the lengths of the three edges that meet there, 1 for a corner of a
    /// cube and 0 for a flattened one.
    pub scaled_jacobian: f64,
    /// Largest over smallest determinant at the 2 × 2 × 2 Gauss points;
    /// infinite when the smallest is not positive.
    pub gauss_ratio: f64,
    /// The brick's volume, `∫ det J dξ` by the Gauss points (exact here), in
    /// cubic metres.
    pub volume: f64,
}

/// Measures the brick with corners `corners`.
pub fn quality(corners: &[Vector3<f64>; 8]) -> BrickQuality {
    let corner_local =
        |c: usize| Vector3::new((c & 1) as f64, ((c >> 1) & 1) as f64, ((c >> 2) & 1) as f64);
    let mut corner_determinant = f64::INFINITY;
    let mut scaled_jacobian = f64::INFINITY;
    for c in 0..8 {
        let j = jacobian(corners, &corner_local(c));
        let det = j.determinant();
        corner_determinant = corner_determinant.min(det);
        let lengths = j.column(0).norm() * j.column(1).norm() * j.column(2).norm();
        scaled_jacobian = scaled_jacobian.min(if lengths > 0.0 { det / lengths } else { 0.0 });
    }
    let bernstein_bound = bernstein_coefficients(corners)
        .into_iter()
        .fold(f64::INFINITY, f64::min);
    let g = 0.5 / 3.0_f64.sqrt();
    let (mut smallest, mut largest, mut volume) = (f64::INFINITY, f64::NEG_INFINITY, 0.0);
    for c in 0..8 {
        let local = corner_local(c).map(|t| 0.5 + if t > 0.5 { g } else { -g });
        let det = jacobian(corners, &local).determinant();
        smallest = smallest.min(det);
        largest = largest.max(det);
        volume += det / 8.0;
    }
    BrickQuality {
        corner_determinant,
        bernstein_bound,
        scaled_jacobian,
        gauss_ratio: if smallest > 0.0 {
            largest / smallest
        } else {
            f64::INFINITY
        },
        volume,
    }
}

/// How a section is divided into quadrilaterals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SectionGrid {
    /// A square in the middle, its corners at `core_fraction` of the mean
    /// radius from the centre, and four blocks round it.
    OGrid { core_fraction: f64 },
    /// Straight lines from the outline to the centre.
    Polar,
}

/// How many cells a mesh has round, out from the middle and along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridCounts {
    /// Cells round the outline; a multiple of 4 for an O-grid.
    pub around: usize,
    /// Layers between the square (or the axis) and the outline.
    pub outward: usize,
    /// Layers along the muscle.
    pub along: usize,
}

/// A mesh of bricks: node positions and, for each brick, its eight nodes
/// in the order of [`trilinear_gradients`] (ξ₁, ξ₂, ξ₃ bits), oriented so
/// that its Jacobian determinant is positive at its centre wherever it is
/// not zero there.
#[derive(Clone, Debug, PartialEq)]
pub struct HexMesh {
    pub nodes: Vec<Vector3<f64>>,
    pub cells: Vec<[usize; 8]>,
    /// Nodes in each section.
    pub nodes_per_section: usize,
}

impl HexMesh {
    /// The corner positions of brick `cell`.
    pub fn corners(&self, cell: usize) -> Option<[Vector3<f64>; 8]> {
        let nodes = self.cells.get(cell)?;
        let mut corners = [Vector3::zeros(); 8];
        for (corner, node) in corners.iter_mut().zip(nodes) {
            *corner = *self.nodes.get(*node)?;
        }
        Some(corners)
    }
}

/// A quadrilateral of one section: four node numbers within the section,
/// in the order (ξ₁ low, ξ₂ low), (high, low), (low, high), (high, high).
type Quad = [usize; 4];

/// The section's points (y, z) and quadrilaterals for `grid`.
fn section_grid(
    centre: [f64; 2],
    section: &FourierSection,
    grid: SectionGrid,
    counts: GridCounts,
) -> (Vec<[f64; 2]>, Vec<Quad>) {
    let mut points = Vec::new();
    let mut quads = Vec::new();
    let outline = |direction: [f64; 2]| -> [f64; 2] {
        let theta = direction[1].atan2(direction[0]);
        let r = section.radius(theta).max(0.0);
        [centre[0] + r * theta.cos(), centre[1] + r * theta.sin()]
    };
    let m = counts.outward;
    match grid {
        SectionGrid::OGrid { core_fraction } => {
            let n = counts.around / 4;
            let half = core_fraction * section.mean / std::f64::consts::SQRT_2;
            let core = |i: usize, j: usize| i + (n + 1) * j;
            for j in 0..=n {
                for i in 0..=n {
                    let a = -1.0 + 2.0 * i as f64 / n as f64;
                    let b = -1.0 + 2.0 * j as f64 / n as f64;
                    points.push([centre[0] + half * a, centre[1] + half * b]);
                }
            }
            for j in 0..n {
                for i in 0..n {
                    quads.push([
                        core(i, j),
                        core(i + 1, j),
                        core(i, j + 1),
                        core(i + 1, j + 1),
                    ]);
                }
            }
            // The square's edge, counter-clockwise from its corner (1, −1).
            let around = 4 * n;
            let edge = |k: usize| -> usize {
                let k = k % around;
                let (side, step) = (k / n, k % n);
                match side {
                    0 => core(n, step),
                    1 => core(n - step, n),
                    2 => core(0, n - step),
                    _ => core(step, 0),
                }
            };
            let first_ring = points.len();
            let ring = |l: usize, k: usize| -> usize {
                if l == 0 {
                    edge(k)
                } else {
                    first_ring + (l - 1) * around + k % around
                }
            };
            for l in 1..=m {
                for k in 0..around {
                    let q = points.get(edge(k)).copied().unwrap_or(centre);
                    let o = outline([q[0] - centre[0], q[1] - centre[1]]);
                    let s = l as f64 / m as f64;
                    points.push([q[0] + s * (o[0] - q[0]), q[1] + s * (o[1] - q[1])]);
                }
            }
            for l in 0..m {
                for k in 0..around {
                    quads.push([
                        ring(l, k),
                        ring(l + 1, k),
                        ring(l, k + 1),
                        ring(l + 1, k + 1),
                    ]);
                }
            }
        }
        SectionGrid::Polar => {
            let around = counts.around;
            points.push(centre);
            for l in 1..=m {
                for k in 0..around {
                    let theta = 2.0 * std::f64::consts::PI * k as f64 / around as f64;
                    let o = outline([theta.cos(), theta.sin()]);
                    let s = l as f64 / m as f64;
                    points.push([
                        centre[0] + s * (o[0] - centre[0]),
                        centre[1] + s * (o[1] - centre[1]),
                    ]);
                }
            }
            let ring = |l: usize, k: usize| -> usize {
                if l == 0 {
                    0
                } else {
                    1 + (l - 1) * around + k % around
                }
            };
            for l in 0..m {
                for k in 0..around {
                    quads.push([
                        ring(l, k),
                        ring(l + 1, k),
                        ring(l, k + 1),
                        ring(l + 1, k + 1),
                    ]);
                }
            }
        }
    }
    (points, quads)
}

/// The mesh of bricks for the swept shape whose centre and section at `x`
/// are `section(x)`, from `from` to `to` along x; see the module
/// description.
pub fn swept_hexes(
    section: &dyn Fn(f64) -> ([f64; 2], FourierSection),
    from: f64,
    to: f64,
    grid: SectionGrid,
    counts: GridCounts,
) -> Result<HexMesh, ShapeError> {
    let needed_around = match grid {
        SectionGrid::OGrid { .. } => 4,
        SectionGrid::Polar => 3,
    };
    if counts.around < needed_around
        || (matches!(grid, SectionGrid::OGrid { .. }) && !counts.around.is_multiple_of(4))
    {
        return Err(ShapeError::TooFewCells {
            what: "cells round the section (a multiple of 4 for an O-grid)",
            needed: needed_around,
            given: counts.around,
        });
    }
    for (what, given) in [
        ("layers outward", counts.outward),
        ("layers along", counts.along),
    ] {
        if given == 0 {
            return Err(ShapeError::TooFewCells {
                what,
                needed: 1,
                given,
            });
        }
    }
    if !(from.is_finite() && to.is_finite() && to > from) {
        return Err(ShapeError::NoLength);
    }
    let mut nodes = Vec::new();
    let mut quads = Vec::new();
    let mut per_section = 0;
    for layer in 0..=counts.along {
        let x = from + (to - from) * layer as f64 / counts.along as f64;
        let (centre, fourier) = section(x);
        let (points, these) = section_grid(centre, &fourier, grid, counts);
        per_section = points.len();
        nodes.extend(points.iter().map(|p| Vector3::new(x, p[0], p[1])));
        quads = these;
    }
    let mut mesh = HexMesh {
        nodes,
        cells: Vec::with_capacity(quads.len() * counts.along),
        nodes_per_section: per_section,
    };
    for layer in 0..counts.along {
        let (low, high) = (layer * per_section, (layer + 1) * per_section);
        for quad in &quads {
            let mut cell = [
                low + quad[0],
                low + quad[1],
                low + quad[2],
                low + quad[3],
                high + quad[0],
                high + quad[1],
                high + quad[2],
                high + quad[3],
            ];
            let index = mesh.cells.len();
            mesh.cells.push(cell);
            let centre_det = mesh
                .corners(index)
                .map(|c| jacobian(&c, &Vector3::repeat(0.5)).determinant())
                .unwrap_or(0.0);
            if centre_det < 0.0 {
                // Mirror ξ₁ ↔ ξ₂ so that the brick is turned the right way.
                cell.swap(1, 2);
                cell.swap(5, 6);
                if let Some(last) = mesh.cells.last_mut() {
                    *last = cell;
                }
            }
        }
    }
    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_cube() -> [Vector3<f64>; 8] {
        std::array::from_fn(|c| {
            Vector3::new((c & 1) as f64, ((c >> 1) & 1) as f64, ((c >> 2) & 1) as f64)
        })
    }

    #[test]
    fn the_bernstein_form_reproduces_the_determinant() {
        let corners: [Vector3<f64>; 8] =
            std::array::from_fn(|c| Vector3::from(CORNERS_POSITIVE_INSIDE_NEGATIVE[c]));
        let coefficients = bernstein_coefficients(&corners);
        for step in 0..=6 {
            let local = Vector3::new(step as f64 / 6.0, 0.3, 1.0 - step as f64 / 7.0);
            let direct = jacobian(&corners, &local).determinant();
            assert!((bernstein_value(&coefficients, &local) - direct).abs() < 1e-12);
        }
    }

    #[test]
    fn a_cube_is_perfect() {
        let q = quality(&unit_cube());
        assert!((q.scaled_jacobian - 1.0).abs() < 1e-12);
        assert!((q.volume - 1.0).abs() < 1e-12);
        assert!((q.bernstein_bound - 1.0).abs() < 1e-12);
    }

    #[test]
    fn the_counterexample_has_positive_corners_and_a_negative_inside() {
        let corners: [Vector3<f64>; 8] =
            std::array::from_fn(|c| Vector3::from(CORNERS_POSITIVE_INSIDE_NEGATIVE[c]));
        let q = quality(&corners);
        assert!(
            (q.corner_determinant - 0.125).abs() < 1e-12,
            "{}",
            q.corner_determinant
        );
        assert!(q.bernstein_bound < 0.0);
        let edge = jacobian(&corners, &Vector3::new(0.0, 0.0, 0.5)).determinant();
        assert!((edge + 5.0 / 32.0).abs() < 1e-12, "{edge}");
        let inside = jacobian(&corners, &Vector3::new(0.05, 0.05, 0.5)).determinant();
        assert!(inside < 0.0, "{inside}");
    }
}
