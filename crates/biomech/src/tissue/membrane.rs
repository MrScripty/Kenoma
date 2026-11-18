//! Thin sheets that carry load only in their own plane: an incompressible
//! membrane law, and a sleeve round a pressed body as a ring of it.
//!
//! # The law
//!
//! A sheet of reference thickness `t₀` is stretched by `λ₁` and `λ₂` along
//! two directions in its plane, with no shear between them. It keeps its
//! volume, `λ₁ λ₂ λ₃ = 1`, so its stretch across the thickness is
//! `λ₃ = 1 / (λ₁ λ₂)` ([`thickness_stretch`]): nothing pushes on its faces,
//! and the thickness follows from the two stretches in the plane instead of
//! being an unknown of its own (plane stress enforced through the law, the
//! route of Buganza Tepole et al. 2015, section 3, `tepole2015`). The
//! energy per unit reference area is ([`SheetLaw::energy`])
//!
//! ```text
//! W = t₀ [ C₁ (λ₁² + λ₂² + λ₃² − 3) + w_f(λ_f) ]
//! ```
//!
//! with a neo-Hookean matrix of constant `C₁` (shear modulus `2 C₁`) and a
//! pair of fibre families at `±φ` to direction 1. With no shear both
//! families have the stretch `λ_f = √(λ₁² cos²φ + λ₂² sin²φ)`, and between
//! them they store `w_f = ½ E_f (λ_f − 1)²` when stretched and nothing when
//! shortened: tension only. `E_f` is the modulus of the straightened
//! fibres; the soft start of real collagen (its toe) is left out.
//!
//! The tension across a cut along direction 2, per unit of its present
//! length, is `T₁ = (∂W/∂λ₁) / λ₂` ([`SheetLaw::tension`]). For the
//! matrix this is `t₀ λ₃ · 2 C₁ (λ₁² − λ₃²)`: the present thickness times
//! the neo-Hookean in-plane stress with the pressure that makes the stress
//! across the thickness zero.
//!
//! # The ring
//!
//! A sleeve round a long body, seen in a cross-section, is a ring.
//! [`PressedRing`] cuts it into `N` equal straight sides joining `N` nodes
//! on a circle, holds its length along the body fixed (`λ₂ = 1`) and lets
//! the body inside press on it with a uniform pressure `p`. The shape is
//! the one that makes the energy per unit length of sleeve,
//! `Π = Σ L₀ W(ℓᵢ / L₀, 1) − p A`, stationary, with `ℓᵢ` the length of side
//! `i`, `L₀` its reference length and `A` the area enclosed. The search
//! starts from the circle stretched evenly until one side's tension balances
//! the pressure on it (a search in one number), disturbed by a three-lobed
//! wobble of a hundred-thousandth of the radius, and Newton's method on all the
//! node coordinates brings it back to balance. Each step's matrix is
//! factorised by Cholesky, which fails when the ring has no stiffness
//! against some motion; a sheet with no matrix and slack fibres has none,
//! and that is reported as having no defined shape. At balance each side's tension `T` and the pressure
//! satisfy Laplace's law for the polygon, `T = p a` with `a` the distance
//! from the centre to the middle of a side, which tends to `T = p r` as the
//! sides become many ([`ring_vertex_imbalance`]).

use nalgebra::{DMatrix, DVector};

/// Stretch across the thickness of an incompressible sheet stretched by
/// `l1` and `l2` in its plane: `1 / (l1 l2)`, so that `l1 l2 λ₃ = 1`.
pub fn thickness_stretch(l1: f64, l2: f64) -> f64 {
    1.0 / (l1 * l2)
}

/// Net outward force on one node of a regular polygon of `sides` sides
/// and circumradius `radius` whose sides all carry the tension `tension`
/// and which is pressed from inside by `pressure`. Each side's share of the
/// pressure, `p s` with side length `s = 2 r sin(π/N)`, acts square to the
/// side and is shared equally by its two ends, so a node receives
/// `2 · (p s / 2) cos(π/N)` outwards; its two sides pull it inwards with
/// `2 T sin(π/N)`. The difference is zero exactly when `T = p r cos(π/N)`:
/// the pressure times the polygon's inradius, which tends to Laplace's
/// `T = p r` as the sides become many. Per unit length of the ring along
/// its axis: newtons per metre when `tension` is in N/m.
pub fn ring_vertex_imbalance(sides: usize, radius: f64, tension: f64, pressure: f64) -> f64 {
    let half_turn = std::f64::consts::PI / sides as f64;
    let side = 2.0 * radius * half_turn.sin();
    pressure * side * half_turn.cos() - 2.0 * tension * half_turn.sin()
}

/// Size of the three-lobed disturbance of the starting shape, as a share
/// of the radius.
const WOBBLE: f64 = 1e-5;
/// Largest even stretch the starting search tries.
const MAX_STRETCH: f64 = 3.0;

/// An incompressible sheet: a neo-Hookean matrix and a tension-only pair
/// of fibre families (see the module description).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetLaw {
    /// Reference thickness `t₀`, in metres.
    pub thickness: f64,
    /// Matrix constant `C₁`, in pascals (shear modulus `2 C₁`).
    pub matrix_c1: f64,
    /// Modulus `E_f` of the straightened fibres, both families together, in
    /// pascals.
    pub fibre_modulus: f64,
    /// Angle `φ` between each family and direction 1, in radians.
    pub fibre_angle: f64,
}

/// Energy and the first two derivatives with respect to `λ₁`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetResponse {
    /// Energy per unit reference area, in J/m².
    pub energy: f64,
    /// `∂W/∂λ₁`, in N/m.
    pub slope: f64,
    /// `∂²W/∂λ₁²`, in N/m.
    pub stiffness: f64,
}

impl SheetLaw {
    /// Fibre stretch at in-plane stretches `l1`, `l2`.
    pub fn fibre_stretch(&self, l1: f64, l2: f64) -> f64 {
        let (s, c) = self.fibre_angle.sin_cos();
        (l1 * l1 * c * c + l2 * l2 * s * s).sqrt()
    }

    /// Energy per unit reference area and its derivatives in `l1`.
    pub fn response(&self, l1: f64, l2: f64) -> SheetResponse {
        let t0 = self.thickness;
        let l3 = thickness_stretch(l1, l2);
        let c1 = self.matrix_c1;
        let mut energy = t0 * c1 * (l1 * l1 + l2 * l2 + l3 * l3 - 3.0);
        // ∂(λ₃²)/∂λ₁ = −2 λ₃² / λ₁.
        let mut slope = t0 * c1 * 2.0 * (l1 - l3 * l3 / l1);
        let mut stiffness = t0 * c1 * 2.0 * (1.0 + 3.0 * l3 * l3 / (l1 * l1));
        let lf = self.fibre_stretch(l1, l2);
        if lf > 1.0 {
            let cos2 = self.fibre_angle.cos().powi(2);
            let ef = self.fibre_modulus;
            energy += t0 * 0.5 * ef * (lf - 1.0).powi(2);
            slope += t0 * ef * cos2 * l1 * (1.0 - 1.0 / lf);
            stiffness += t0 * ef * cos2 * (1.0 - 1.0 / lf + l1 * l1 * cos2 / lf.powi(3));
        }
        SheetResponse {
            energy,
            slope,
            stiffness,
        }
    }

    /// Energy per unit reference area at `l1`, `l2`, in J/m².
    pub fn energy(&self, l1: f64, l2: f64) -> f64 {
        self.response(l1, l2).energy
    }

    /// Tension along direction 1 per unit present length of a cut along
    /// direction 2, `(∂W/∂λ₁) / λ₂`, in N/m.
    pub fn tension(&self, l1: f64, l2: f64) -> f64 {
        self.response(l1, l2).slope / l2
    }
}

/// Why a ring could not be balanced.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum MembraneError {
    #[error("a ring needs a number of sides that is a multiple of 4 and at least 8, not {0}")]
    Sides(usize),
    #[error("the {0} must be positive and finite")]
    Invalid(&'static str),
    #[error(
        "the ring has no stiffness against some motion: a slack sheet has no defined shape \
         (Newton step {0})"
    )]
    Singular(usize),
    #[error("no even stretch up to {0} balances the pressure: the sheet is too soft")]
    TooSoft(f64),
    #[error("the search for balance stopped after {iterations} steps with {residual:.2e} N/m unbalanced")]
    NotConverged { iterations: usize, residual: f64 },
}

/// A sleeve's cross-section: a ring of `sides` equal sides on a circle of
/// reference radius `radius`, made of `law`, its length along the body held.
#[derive(Clone, Debug, PartialEq)]
pub struct PressedRing {
    pub sides: usize,
    /// Reference radius, in metres.
    pub radius: f64,
    pub law: SheetLaw,
}

/// The balanced ring.
#[derive(Clone, Debug, PartialEq)]
pub struct RingState {
    /// Node positions, `[x, y]` in metres.
    pub nodes: Vec<[f64; 2]>,
    /// Mean distance of the nodes from their centroid, in metres.
    pub radius: f64,
    /// Tension in each side, in N/m (per unit length of sleeve).
    pub tensions: Vec<f64>,
    /// Stretch of each side.
    pub stretches: Vec<f64>,
    /// Enclosed area, in m².
    pub area: f64,
    /// Newton steps taken.
    pub iterations: usize,
    /// Largest unbalanced force on a free coordinate at the end, in N/m.
    pub residual: f64,
}

impl PressedRing {
    /// Reference node positions.
    pub fn reference(&self) -> Vec<[f64; 2]> {
        (0..self.sides)
            .map(|i| {
                let angle = std::f64::consts::TAU * i as f64 / self.sides as f64;
                [self.radius * angle.cos(), self.radius * angle.sin()]
            })
            .collect()
    }

    /// Reference length of a side, in metres.
    pub fn side_length(&self) -> f64 {
        2.0 * self.radius * (std::f64::consts::PI / self.sides as f64).sin()
    }

    fn check(&self, pressure: f64) -> Result<(), MembraneError> {
        if self.sides < 8 || !self.sides.is_multiple_of(4) {
            return Err(MembraneError::Sides(self.sides));
        }
        let positive = |value: f64| value.is_finite() && value > 0.0;
        let non_negative = |value: f64| value.is_finite() && value >= 0.0;
        if !positive(self.radius) {
            return Err(MembraneError::Invalid("radius"));
        }
        if !positive(self.law.thickness) {
            return Err(MembraneError::Invalid("thickness"));
        }
        if !non_negative(self.law.matrix_c1) || !non_negative(self.law.fibre_modulus) {
            return Err(MembraneError::Invalid("moduli"));
        }
        if !self.law.fibre_angle.is_finite() {
            return Err(MembraneError::Invalid("fibre angle"));
        }
        if !non_negative(pressure) {
            return Err(MembraneError::Invalid("pressure"));
        }
        Ok(())
    }

    /// The coordinates held to remove the ring's rigid motions: the
    /// tangential coordinate of the nodes at 0°, 90° and 180°. By symmetry
    /// they carry no reaction.
    fn held(&self) -> [usize; 3] {
        let quarter = self.sides / 4;
        [1, 2 * quarter, 2 * (2 * quarter) + 1]
    }

    /// Energy `Π`, its gradient and its matrix of second derivatives at the
    /// flattened node coordinates `x`.
    fn assemble(&self, x: &DVector<f64>, pressure: f64) -> (f64, DVector<f64>, DMatrix<f64>) {
        let n = self.sides;
        let l0 = self.side_length();
        let mut energy = 0.0;
        let mut gradient = DVector::zeros(2 * n);
        let mut hessian = DMatrix::zeros(2 * n, 2 * n);
        let mut area = 0.0;
        for i in 0..n {
            let j = (i + 1) % n;
            let d = [x[2 * j] - x[2 * i], x[2 * j + 1] - x[2 * i + 1]];
            let length = d[0].hypot(d[1]);
            let e = [d[0] / length, d[1] / length];
            let response = self.law.response(length / l0, 1.0);
            energy += l0 * response.energy;
            // dΠ/dℓ = W'(λ); d²Π/dℓ² = W''(λ) / L₀.
            let along = response.stiffness / l0;
            let across = response.slope / length;
            for a in 0..2 {
                gradient[2 * j + a] += response.slope * e[a];
                gradient[2 * i + a] -= response.slope * e[a];
                for b in 0..2 {
                    let delta = if a == b { 1.0 } else { 0.0 };
                    let k = along * e[a] * e[b] + across * (delta - e[a] * e[b]);
                    hessian[(2 * i + a, 2 * i + b)] += k;
                    hessian[(2 * j + a, 2 * j + b)] += k;
                    hessian[(2 * i + a, 2 * j + b)] -= k;
                    hessian[(2 * j + a, 2 * i + b)] -= k;
                }
            }
            area += 0.5 * (x[2 * i] * x[2 * j + 1] - x[2 * j] * x[2 * i + 1]);
            // ∂²A/∂xᵢ∂yⱼ = ½, ∂²A/∂xⱼ∂yᵢ = −½.
            let half = 0.5 * pressure;
            hessian[(2 * i, 2 * j + 1)] -= half;
            hessian[(2 * j + 1, 2 * i)] -= half;
            hessian[(2 * j, 2 * i + 1)] += half;
            hessian[(2 * i + 1, 2 * j)] += half;
        }
        for i in 0..n {
            let next = (i + 1) % n;
            let previous = (i + n - 1) % n;
            gradient[2 * i] -= pressure * 0.5 * (x[2 * next + 1] - x[2 * previous + 1]);
            gradient[2 * i + 1] -= pressure * 0.5 * (x[2 * previous] - x[2 * next]);
        }
        energy -= pressure * area;
        (energy, gradient, hessian)
    }

    /// The even stretch `λ` of a circular ring at which a side's tension
    /// balances the pressure, `T(λ) = p r₀ λ`, found by bisection.
    fn even_stretch(&self, pressure: f64) -> Result<f64, MembraneError> {
        let excess = |l: f64| self.law.tension(l, 1.0) - pressure * self.radius * l;
        if pressure == 0.0 {
            return Ok(1.0);
        }
        let (mut low, mut high) = (1.0, 1.0 + 1e-3);
        while excess(high) <= 0.0 {
            low = high;
            high = 1.0 + 2.0 * (high - 1.0);
            if high > MAX_STRETCH {
                return Err(if self.law.tension(MAX_STRETCH, 1.0) == 0.0 {
                    MembraneError::Singular(0)
                } else {
                    MembraneError::TooSoft(MAX_STRETCH)
                });
            }
        }
        for _ in 0..200 {
            let middle = 0.5 * (low + high);
            if excess(middle) > 0.0 {
                high = middle;
            } else {
                low = middle;
            }
        }
        Ok(0.5 * (low + high))
    }

    /// Balances the ring under `pressure` (pascals), starting from its
    /// reference shape.
    pub fn balance(&self, pressure: f64) -> Result<RingState, MembraneError> {
        self.check(pressure)?;
        let n = self.sides;
        let held = self.held();
        let free: Vec<usize> = (0..2 * n).filter(|c| !held.contains(c)).collect();
        let stretch = self.even_stretch(pressure)?;
        let mut x = DVector::from_iterator(
            2 * n,
            (0..n).flat_map(|i| {
                let angle = std::f64::consts::TAU * i as f64 / n as f64;
                let r = self.radius * stretch * (1.0 + WOBBLE * (3.0 * angle).cos());
                [r * angle.cos(), r * angle.sin()]
            }),
        );
        // Converged when no free coordinate carries more than this share of
        // the pressure times a side.
        let tolerance = 1e-10 * (pressure * self.side_length()).max(1e-9);
        let mut iterations = 0;
        let mut residual = f64::INFINITY;
        while iterations < 50 {
            let (_, gradient, hessian) = self.assemble(&x, pressure);
            let g = DVector::from_iterator(free.len(), free.iter().map(|&c| gradient[c]));
            residual = g.amax();
            if residual <= tolerance {
                break;
            }
            let k = DMatrix::from_fn(free.len(), free.len(), |r, c| hessian[(free[r], free[c])]);
            let scale = k.diagonal().amax().max(f64::MIN_POSITIVE);
            let cholesky = k
                .cholesky()
                .filter(|ch| ch.l().diagonal().iter().all(|d| d * d > 1e-12 * scale))
                .ok_or(MembraneError::Singular(iterations))?;
            let step = cholesky.solve(&g);
            for (r, &c) in free.iter().enumerate() {
                x[c] -= step[r];
            }
            iterations += 1;
        }
        if residual > tolerance {
            return Err(MembraneError::NotConverged {
                iterations,
                residual,
            });
        }
        let nodes: Vec<[f64; 2]> = (0..n).map(|i| [x[2 * i], x[2 * i + 1]]).collect();
        let centre = nodes
            .iter()
            .fold([0.0, 0.0], |s, p| [s[0] + p[0], s[1] + p[1]]);
        let centre = [centre[0] / n as f64, centre[1] / n as f64];
        let radius = nodes
            .iter()
            .map(|p| (p[0] - centre[0]).hypot(p[1] - centre[1]))
            .sum::<f64>()
            / n as f64;
        let l0 = self.side_length();
        let mut stretches = Vec::with_capacity(n);
        let mut tensions = Vec::with_capacity(n);
        let mut area = 0.0;
        for i in 0..n {
            let (a, b) = (nodes[i], nodes[(i + 1) % n]);
            let stretch = (b[0] - a[0]).hypot(b[1] - a[1]) / l0;
            stretches.push(stretch);
            tensions.push(self.law.tension(stretch, 1.0));
            area += 0.5 * (a[0] * b[1] - b[0] * a[1]);
        }
        Ok(RingState {
            nodes,
            radius,
            tensions,
            stretches,
            area,
            iterations,
            residual,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fascia() -> SheetLaw {
        SheetLaw {
            thickness: 0.7e-3,
            matrix_c1: 0.3e6,
            fibre_modulus: 100.0e6,
            fibre_angle: 0.3,
        }
    }

    #[test]
    fn the_slope_and_stiffness_are_the_derivatives_of_the_energy() {
        let law = fascia();
        for (l1, l2) in [(1.01, 1.0), (1.05, 0.98), (0.97, 1.02), (1.2, 1.1)] {
            let h = 1e-6;
            let r = law.response(l1, l2);
            let slope = (law.energy(l1 + h, l2) - law.energy(l1 - h, l2)) / (2.0 * h);
            let stiffness =
                (law.response(l1 + h, l2).slope - law.response(l1 - h, l2).slope) / (2.0 * h);
            assert!((r.slope - slope).abs() <= 1e-6 * slope.abs().max(1.0));
            assert!((r.stiffness - stiffness).abs() <= 1e-5 * stiffness.abs().max(1.0));
        }
    }

    #[test]
    fn a_pressed_ring_obeys_laplaces_law() -> Result<(), MembraneError> {
        let ring = PressedRing {
            sides: 64,
            radius: 0.04,
            law: fascia(),
        };
        let pressure = 1733.0;
        let state = ring.balance(pressure)?;
        let r = state.nodes[0][0].hypot(state.nodes[0][1]);
        for &t in &state.tensions {
            let apothem = r * (std::f64::consts::PI / 64.0).cos();
            assert!((t - pressure * apothem).abs() <= 1e-8 * t);
            assert!(ring_vertex_imbalance(64, r, t, pressure).abs() <= 1e-8 * t);
        }
        Ok(())
    }

    #[test]
    fn an_unpressed_ring_has_no_defined_shape() {
        let ring = PressedRing {
            sides: 16,
            radius: 0.04,
            law: fascia(),
        };
        // With no pressure no side carries tension, and a sheet without
        // tension or bending resists no sideways motion of its nodes.
        assert!(matches!(ring.balance(0.0), Err(MembraneError::Singular(_))));
        // No matrix, and fibres along the body that a hoop stretch never
        // stretches: nothing resists the pressure.
        let slack = PressedRing {
            law: SheetLaw {
                matrix_c1: 0.0,
                fibre_angle: std::f64::consts::FRAC_PI_2,
                ..fascia()
            },
            ..ring
        };
        assert_eq!(slack.balance(10.0), Err(MembraneError::Singular(0)));
    }
}
