//! Physical damping of the soft tissue: a Kelvin–Voigt viscous stress on the
//! shape-changing (isochoric) part of the deformation, measured by the rate
//! of Green strain so that a rigid motion of any size is never damped
//! (round P9; the law is r13b's stage 1,
//! `docs/plans/accurate-arm-baseline/reports/r13b-tissue-damping-energy.md`
//! sections 4.1 and 5).
//!
//! **The law.** The viscous Cauchy stress is `σ_v = 2 η dev(d)`, with `d` the
//! rate of deformation and `η` the shear viscosity; it dissipates
//! `σ_v : d = 2 η |dev d|²` per unit of current volume. With
//! `d = F⁻ᵀ Ė F⁻¹` and `C = FᵀF`,
//!
//! ```text
//! |dev d|² = tr(C⁻¹ Ė C⁻¹ Ė) − (tr(C⁻¹ Ė))² / 3.
//! ```
//!
//! No bulk viscosity: the bulk penalty is numerical (`κ = 1000 μ`), and
//! damping its modes is the integrator's job (r13b section 5).
//!
//! **Over a time step.** As the fibres' force–velocity term does
//! ([`super::rate`]), the rate is a backward difference, `Ė ≈ ΔE/Δt` with
//! `ΔE = E(x) − Eₙ`, and the metric and the volume ratio are lagged to the
//! step's start (`C → Cₙ`, `J → Jₙ`; Brown et al. 2018,
//! `brown2018-dissipative`, lag theirs the same way). Within a step the
//! viscous stress is then the derivative of the incremental dissipation
//! potential
//!
//! ```text
//! D(x) = Σ_g (η V_g Jₙ / Δt) · [tr(A ΔE A ΔE) − (tr(A ΔE))² / 3],   A = Cₙ⁻¹,
//! ```
//!
//! summed over the Gauss points with their reference volumes `V_g`, so each
//! step is still one Newton minimisation ([`Voigt`] is an
//! [`EnergyTerm`]). With `Ã = A^{½} ΔE A^{½}` the bracket is `|dev Ã|²`: a
//! convex quadratic in `ΔE`, zero only for a purely volumetric `ΔE`
//! (relative to the lagged metric).
//!
//! **Rigid motion.** `E` is unchanged by any rotation and translation of the
//! current shape, so a step that only moves the body rigidly has `ΔE = 0`:
//! no viscous force and no dissipation, for a rotation of any size. The
//! term depends on the positions only through `E`, so it also exerts no net
//! force or moment on the body.
//!
//! **Energy.** The energy the viscous force dissipates over a step is its
//! work over the step's displacement, `Δx · ∇D(x₁)`, which the energy ledger
//! books (`super::coupled::EnergyStep::viscous`); for a small step it is
//! `2 D(x₁)`, the potential being a homogeneous quadratic in `ΔE`.
//!
//! **The rate over a step.** A backward difference is first order: its
//! force lags the motion by half a step, and a 13 Hz mode loses a tenth of
//! its damping at 10 ms steps. When the tissue's inertia is stepped by the
//! Newmark family (trapezoidal, Bossak), the strain is advanced by the same
//! rule as the nodes ([`RateRule::Newmark`]): each Gauss point carries its
//! strain rate `Ė` and its second rate `Ë` from step to step
//! ([`StrainMotion`]), and the rate at the step's end is
//!
//! ```text
//! Ė₁ = k (E₁ − Eₙ) + b,   k = γ / (β Δt),
//! b = Ėₙ (1 − γ/β) + Ëₙ Δt (1 − γ/(2β)),
//! ```
//!
//! affine in `E₁`. The step's potential is then `k ηVJₙ q(ΔE + b/k)` with
//! `q` the bracket above, whose derivative is the viscous stress at the rate
//! `Ė₁`: still one minimisation, second order, and still blind to rigid
//! motion, because it depends on the positions only through the history of
//! `E`. Backward Euler, BDF2 and a quasi-static tissue take the backward
//! difference ([`RateRule::Backward`]: `k = 1/Δt`, `b = 0`).
//!
//! **Damping ratio.** For a mode that shears the tissue at angular frequency
//! `ω`, `ζ = η ω / (2 μ)` (light damping). The loss grows with frequency, so
//! a Voigt law is right in one band only; r13b tunes it to the 10–15 Hz
//! wobble of relaxed muscle.

use nalgebra::{Matrix3, SMatrix, Vector3};

use super::solid::{Curvature, Solid, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// The viscosity η, in Pa·s, that gives a mode of frequency `frequency`
/// (Hz) in a material of shear modulus `shear` (Pa) the loss tangent
/// `loss_tangent`: `tan δ = ω η / μ`. For light damping the mode's damping
/// ratio is half the loss tangent.
pub fn viscosity_for_loss_tangent(loss_tangent: f64, shear: f64, frequency: f64) -> f64 {
    loss_tangent * shear / (2.0 * std::f64::consts::PI * frequency)
}

/// The damping ratio `ζ = η ω / (2 μ)` a Voigt viscosity `viscosity` (Pa·s)
/// gives a shear mode of frequency `frequency` (Hz) in a material of shear
/// modulus `shear` (Pa).
pub fn damping_ratio(viscosity: f64, shear: f64, frequency: f64) -> f64 {
    viscosity * 2.0 * std::f64::consts::PI * frequency / (2.0 * shear)
}

/// The damping ratio of a single mode whose amplitude falls by the
/// logarithmic decrement `decrement` each period (`δ = ln(aₙ/aₙ₊₁)`, so the
/// fraction kept per period is `e^(−δ)`): `ζ = δ/√(4π² + δ²)`, the inverse of
/// `δ = 2πζ/√(1 − ζ²)` for `0 ≤ ζ < 1` (Lean:
/// `Kenoma.Tissue.decrement_damping_ratio`).
pub fn damping_ratio_of_decrement(decrement: f64) -> f64 {
    let two_pi = 2.0 * std::f64::consts::PI;
    decrement / (two_pi * two_pi + decrement * decrement).sqrt()
}

/// How the strain rate at the end of a step is taken ([`self`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RateRule {
    /// `Ė₁ = (E₁ − Eₙ)/Δt`.
    Backward,
    /// The Newmark rule of the tissue's integrator, applied to the strain.
    Newmark { beta: f64, gamma: f64 },
}

impl RateRule {
    /// `k` and `b` of `Ė₁ = k (E₁ − Eₙ) + b` for a step of `time_step`
    /// seconds from a point with rates `rates` (at rest when `None`).
    fn affine(&self, time_step: f64, rates: Option<&PointRate>) -> (f64, Matrix3<f64>) {
        match (self, rates) {
            (Self::Newmark { beta, gamma }, Some(rates)) => (
                gamma / (beta * time_step),
                rates.rate * (1.0 - gamma / beta)
                    + rates.acceleration * (time_step * (1.0 - gamma / (2.0 * beta))),
            ),
            (Self::Newmark { beta, gamma }, None) => (gamma / (beta * time_step), Matrix3::zeros()),
            (Self::Backward, _) => (1.0 / time_step, Matrix3::zeros()),
        }
    }
}

/// The strain rate `Ė` and its rate `Ë` at one Gauss point, in 1/s and
/// 1/s².
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointRate {
    pub rate: Matrix3<f64>,
    pub acceleration: Matrix3<f64>,
}

/// The strain rates of every Gauss point of every brick of each body of a
/// group, in the order of the group's bodies (empty for a body without
/// damping), carried from step to step with the nodes' motion under
/// [`RateRule::Newmark`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrainMotion {
    pub bodies: Vec<Vec<[PointRate; 8]>>,
}

/// What the viscous term of a group needs of the step being taken.
#[derive(Clone, Debug, PartialEq)]
pub struct ViscousStep {
    /// Node positions at the start of the step, in the group's numbering.
    pub start: Vec<Vector3<f64>>,
    pub time_step: f64,
    pub rule: RateRule,
    /// The strain rates at the start, under [`RateRule::Newmark`]; `None`
    /// at rest.
    pub rates: Option<StrainMotion>,
}

/// One body's share of the viscous term: its solid, where its nodes start in
/// the system's numbering, and the viscosity of each of its bricks.
pub struct ViscousBody<'a> {
    pub solid: &'a Solid,
    /// Index of the body's first node in the system's numbering.
    pub offset: usize,
    /// η of each brick, in Pa·s; a brick with zero is not damped.
    pub viscosities: &'a [f64],
    /// The strain rates of its Gauss points at the start of the step
    /// ([`RateRule::Newmark`]); `None` at rest.
    pub rates: Option<&'a [[PointRate; 8]]>,
}

/// The viscous term of one time step ([`self`]): the bodies, the shape the
/// step began with (every node of the system), and the step's length.
pub struct Voigt<'a> {
    pub bodies: Vec<ViscousBody<'a>>,
    /// Node positions at the start of the step, in the system's numbering.
    pub start: &'a [Vector3<f64>],
    /// Length of the step, in seconds.
    pub time_step: f64,
    pub rule: RateRule,
    /// Whether the exact second derivative includes the geometric part
    /// `(G_aᵀ S G_b) I` ([`DampingOptions::geometric_stiffness`]).
    pub geometric: bool,
}

/// Choices in how the viscous term is stepped, each a toggle of round P9's
/// diagnosis; the defaults are the law as first built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DampingOptions {
    /// Take the rate as the backward difference ([`RateRule::Backward`])
    /// even under a Newmark integrator: first order, with no strain-rate
    /// history.
    pub backward_rate: bool,
    /// Include the geometric part of the viscous term's exact second
    /// derivative. Without it the Newton matrix carries only the term's
    /// positive semi-definite material part; the forces are unchanged.
    pub geometric_stiffness: bool,
}

impl Default for DampingOptions {
    fn default() -> Self {
        Self {
            backward_rate: false,
            geometric_stiffness: true,
        }
    }
}

/// Green strain `½ (FᵀF − I)`.
fn green(f: &Matrix3<f64>) -> Matrix3<f64> {
    (f.transpose() * f - Matrix3::identity()) * 0.5
}

/// The largest strain rate `|Ė|` and second rate `|Ë|` (Frobenius norms, in
/// 1/s and 1/s²) that [`advance_rates`] has produced since the last
/// [`take_rate_extremes`], and the largest offset `|b/k|` of the rate rule
/// they make for a step of the same length: a diagnostic of round P9, which
/// changes no result.
static RATE_EXTREMES: std::sync::Mutex<[f64; 3]> = std::sync::Mutex::new([0.0; 3]);

/// The extremes recorded since the last call ([`RATE_EXTREMES`]), which
/// forgets them: `[|Ė|, |Ë|, |b/k|]`.
pub fn take_rate_extremes() -> [f64; 3] {
    RATE_EXTREMES
        .lock()
        .map(|mut found| std::mem::take(&mut *found))
        .unwrap_or_default()
}

/// The strain rates at the end of a step of `time_step` seconds in which
/// `solid`'s nodes went from `start` to `end`, from `previous` (at rest when
/// `None`), by `rule`.
pub fn advance_rates(
    solid: &Solid,
    start: &[Vector3<f64>],
    end: &[Vector3<f64>],
    rule: RateRule,
    time_step: f64,
    previous: Option<&[[PointRate; 8]]>,
) -> Vec<[PointRate; 8]> {
    let dt = time_step;
    let rates: Vec<[PointRate; 8]> = solid
        .elements()
        .iter()
        .enumerate()
        .map(|(index, element)| {
            let (brick, _) = solid.brick_and_material(index);
            let (gradients, _) = brick.gauss_points();
            let x0 = element.nodes.map(|node| start[node]);
            let x1 = element.nodes.map(|node| end[node]);
            std::array::from_fn(|g| {
                let change = green(&deformation_gradient(&x1, &gradients[g]))
                    - green(&deformation_gradient(&x0, &gradients[g]));
                let before = previous.and_then(|list| list.get(index)).map(|p| p[g]);
                let (rate0, acceleration0) = before
                    .map_or((Matrix3::zeros(), Matrix3::zeros()), |p| {
                        (p.rate, p.acceleration)
                    });
                match rule {
                    RateRule::Newmark { beta, gamma } => {
                        let acceleration =
                            (change - rate0 * dt - acceleration0 * (dt * dt * (0.5 - beta)))
                                / (beta * dt * dt);
                        PointRate {
                            rate: rate0
                                + (acceleration0 * (1.0 - gamma) + acceleration * gamma) * dt,
                            acceleration,
                        }
                    }
                    RateRule::Backward => {
                        let rate = change / dt;
                        PointRate {
                            rate,
                            acceleration: (rate - rate0) / dt,
                        }
                    }
                }
            })
        })
        .collect();
    // The diagnostic's extremes ([`take_rate_extremes`]).
    let mut largest = [0.0_f64; 3];
    for point in rates.iter().flatten() {
        let (k, b) = rule.affine(dt, Some(point));
        largest[0] = largest[0].max(point.rate.norm());
        largest[1] = largest[1].max(point.acceleration.norm());
        largest[2] = largest[2].max(b.norm() / k);
    }
    if let Ok(mut found) = RATE_EXTREMES.lock() {
        for (kept, new) in found.iter_mut().zip(largest) {
            *kept = kept.max(new);
        }
    }
    rates
}

/// Lagged metric of one Gauss point: `A = Cₙ⁻¹`, `Cₙ`, and `Jₙ`.
fn lagged(f0: &Matrix3<f64>) -> Option<(Matrix3<f64>, Matrix3<f64>, f64)> {
    let c0 = f0.transpose() * f0;
    let j0 = f0.determinant();
    if !(j0.is_finite() && j0 > 0.0) {
        return None;
    }
    let a = c0.try_inverse()?;
    // Symmetrise against rounding.
    Some(((a + a.transpose()) * 0.5, c0, j0))
}

fn deformation_gradient(x: &[Vector3<f64>; 8], grads: &[Vector3<f64>; 8]) -> Matrix3<f64> {
    let mut f = Matrix3::zeros();
    for (corner, grad) in x.iter().zip(grads) {
        f += corner * grad.transpose();
    }
    f
}

/// What one brick contributes: energy, gradient on its 24 coordinates, and
/// (when asked) its 24 × 24 second derivative.
pub(crate) struct BrickViscous {
    pub energy: f64,
    pub gradient: [Vector3<f64>; 8],
    pub hessian: Option<SMatrix<f64, 24, 24>>,
}

/// The incremental dissipation potential of one brick whose corners went
/// from `start` to `x` in a step of `time_step` seconds, with the brick's
/// Gauss-point shape-function gradients `gradients`, reference volumes
/// `volumes` and viscosity `viscosity`; the rate taken by `rule` from the
/// Gauss points' rates `rates` at the start.
#[allow(clippy::too_many_arguments)]
pub(crate) fn brick_response(
    gradients: &[[Vector3<f64>; 8]; 8],
    volumes: &[f64; 8],
    start: &[Vector3<f64>; 8],
    x: &[Vector3<f64>; 8],
    viscosity: f64,
    time_step: f64,
    rule: RateRule,
    rates: Option<&[PointRate; 8]>,
    hessian: Option<Curvature>,
) -> Result<BrickViscous, crate::tissue::material::MaterialError> {
    let mut out = BrickViscous {
        energy: 0.0,
        gradient: [Vector3::zeros(); 8],
        hessian: hessian.map(|_| SMatrix::<f64, 24, 24>::zeros()),
    };
    for (g, (grads, &volume)) in gradients.iter().zip(volumes).enumerate() {
        let (k, b) = rule.affine(time_step, rates.map(|list| &list[g]));
        let f0 = deformation_gradient(start, grads);
        let Some((a, c0, j0)) = lagged(&f0) else {
            return Err(crate::tissue::material::MaterialError::Inverted(
                f0.determinant(),
            ));
        };
        let f = deformation_gradient(x, grads);
        // Z = ΔE + b/k, ΔE = E − Eₙ = ½ (C − Cₙ): the rate over k.
        let de = (f.transpose() * f - c0) * 0.5 + b / k;
        let c = viscosity * volume * j0 * k;
        let y = a * de;
        let trace = y.trace();
        out.energy += c * ((y * y).trace() - trace * trace / 3.0);
        // S = 2c (A ΔE A − tr(A ΔE)/3 A), symmetric; ∂D/∂x_a = F S G_a.
        let s = (y * a - a * (trace / 3.0)) * (2.0 * c);
        let s = (s + s.transpose()) * 0.5;
        let fs = f * s;
        for (slot, grad) in out.gradient.iter_mut().zip(grads) {
            *slot += fs * grad;
        }
        let (Some(matrix), Some(curvature)) = (out.hessian.as_mut(), hessian) else {
            continue;
        };
        // Material part: 2c [tr(Y_ai Y_bk) − tr(Y_ai) tr(Y_bk)/3] with
        // Y_bk = A sym(Fᵀ e_k ⊗ G_b): positive semi-definite.
        let mut ys = [Matrix3::zeros(); 24];
        let mut traces = [0.0; 24];
        for (b, grad) in grads.iter().enumerate() {
            for k in 0..3 {
                let row: Vector3<f64> = f.row(k).transpose();
                let w = row * grad.transpose();
                let w = (w + w.transpose()) * 0.5;
                let y = a * w;
                traces[3 * b + k] = y.trace();
                ys[3 * b + k] = y;
            }
        }
        for i in 0..24 {
            for j in i..24 {
                let product = ys[i].component_mul(&ys[j].transpose()).sum();
                let value = 2.0 * c * (product - traces[i] * traces[j] / 3.0);
                matrix[(i, j)] += value;
                if j != i {
                    matrix[(j, i)] += value;
                }
            }
        }
        // Geometric part, (G_aᵀ S G_b) I: indefinite, left out of the
        // positive curvature.
        if curvature == Curvature::Exact {
            for a_corner in 0..8 {
                let sa = s * grads[a_corner];
                for b_corner in 0..8 {
                    let value = sa.dot(&grads[b_corner]);
                    for axis in 0..3 {
                        matrix[(3 * a_corner + axis, 3 * b_corner + axis)] += value;
                    }
                }
            }
        }
    }
    Ok(out)
}

impl EnergyTerm for Voigt<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        if x.len() != self.start.len() || gradient.len() != x.len() {
            return Err(SolidError::WrongLength {
                expected: self.start.len(),
                found: x.len(),
            });
        }
        if !(self.time_step.is_finite() && self.time_step > 0.0) {
            return Err(SolidError::InvalidTimeStep);
        }
        let mut energy = 0.0;
        for body in &self.bodies {
            if let Some(rates) = body.rates {
                if rates.len() != body.solid.elements().len() {
                    return Err(SolidError::WrongLength {
                        expected: body.solid.elements().len(),
                        found: rates.len(),
                    });
                }
            }
            let elements = body.solid.elements();
            if body.viscosities.len() != elements.len() {
                return Err(SolidError::WrongLength {
                    expected: elements.len(),
                    found: body.viscosities.len(),
                });
            }
            let hessian = stiffness.as_ref().map(|_| {
                if self.geometric {
                    curvature
                } else {
                    Curvature::Positive
                }
            });
            // Each brick apart (on several threads with the `parallel`
            // feature), then added in the order of the bricks, so the sums
            // are the same bit for bit either way.
            let respond = |index: usize| -> Result<Option<BrickViscous>, SolidError> {
                let viscosity = body.viscosities[index];
                if viscosity == 0.0 {
                    return Ok(None);
                }
                let nodes = elements[index].nodes.map(|node| node + body.offset);
                let corners = nodes.map(|node| x[node]);
                let start = nodes.map(|node| self.start[node]);
                let (brick, _) = body.solid.brick_and_material(index);
                let (gradients, _) = brick.gauss_points();
                let volumes = body.solid.point_volumes(index);
                brick_response(
                    gradients,
                    &volumes,
                    &start,
                    &corners,
                    viscosity,
                    self.time_step,
                    self.rule,
                    body.rates.map(|list| &list[index]),
                    hessian,
                )
                .map(Some)
                .map_err(|source| SolidError::Deformation {
                    element: index,
                    source,
                })
            };
            #[cfg(feature = "parallel")]
            let responses: Vec<Result<Option<BrickViscous>, SolidError>> = {
                use rayon::prelude::*;
                (0..elements.len())
                    .into_par_iter()
                    .with_min_len(super::solid::BRICKS_PER_TASK)
                    .map(respond)
                    .collect()
            };
            #[cfg(not(feature = "parallel"))]
            let responses = (0..elements.len()).map(respond);
            for (element, response) in elements.iter().zip(responses) {
                let Some(response) = response? else {
                    continue;
                };
                let nodes = element.nodes.map(|node| node + body.offset);
                energy += response.energy;
                for (node, force) in nodes.iter().zip(&response.gradient) {
                    gradient[*node] += force;
                }
                if let (Some(matrix), Some(hessian)) = (stiffness.as_deref_mut(), response.hessian)
                {
                    for (a, &row) in nodes.iter().enumerate() {
                        for (b, &column) in nodes.iter().enumerate() {
                            let block: Matrix3<f64> =
                                hessian.fixed_view::<3, 3>(3 * a, 3 * b).into_owned();
                            matrix.add(row, column, &block);
                        }
                    }
                }
            }
        }
        Ok(energy)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.bodies
            .iter()
            .flat_map(|body| {
                body.solid
                    .elements()
                    .iter()
                    .map(move |element| element.nodes.map(|node| node + body.offset))
            })
            .collect()
    }

    fn voigt(&self) -> Option<&Voigt<'_>> {
        Some(self)
    }
}

#[cfg(feature = "cuda")]
impl Voigt<'_> {
    /// `k` and `b / k` of each Gauss point of brick `index` of body `body`
    /// (lane GPU7: what the CUDA back end's kernel takes of the rate rule),
    /// as [`brick_response`] forms them: the potential's `Z = ΔE + b/k` and
    /// its factor `η V Jₙ k`.
    pub(crate) fn point_rates(
        &self,
        body: &ViscousBody<'_>,
        index: usize,
    ) -> [(f64, Matrix3<f64>); 8] {
        let rates = body.rates.and_then(|list| list.get(index));
        std::array::from_fn(|g| {
            let (k, b) = self
                .rule
                .affine(self.time_step, rates.and_then(|list| list.get(g)));
            (k, b / k)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tissue::element::Brick;
    use nalgebra::Rotation3;

    fn reference() -> [Vector3<f64>; 8] {
        std::array::from_fn(|a| {
            Vector3::new(
                0.01 * (a & 1) as f64,
                0.012 * ((a >> 1) & 1) as f64,
                0.009 * ((a >> 2) & 1) as f64,
            )
        })
    }

    fn deformed(scale: f64) -> [Vector3<f64>; 8] {
        let base = reference();
        std::array::from_fn(|a| {
            let p = base[a];
            p + Vector3::new(
                scale * (0.3 * p.y + 0.1 * p.z) + 1e-4 * (a as f64).sin(),
                scale * (-0.2 * p.x + 0.15 * p.z),
                scale * (0.05 * p.x) + 2e-4 * ((a * 7) as f64).cos(),
            )
        })
    }

    fn brick() -> Brick {
        match Brick::new(&reference()) {
            Ok(brick) => brick,
            Err(error) => panic!("{error}"),
        }
    }

    fn respond(start: &[Vector3<f64>; 8], x: &[Vector3<f64>; 8]) -> BrickViscous {
        let brick = brick();
        let (gradients, volumes) = brick.gauss_points();
        match brick_response(
            gradients,
            volumes,
            start,
            x,
            25.0,
            0.005,
            RateRule::Backward,
            None,
            Some(Curvature::Exact),
        ) {
            Ok(response) => response,
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn the_viscous_force_is_the_derivative_of_the_potential_and_the_stiffness_of_the_force() {
        let start = deformed(0.2);
        let x = deformed(0.5);
        let at = respond(&start, &x);
        let h = 1e-8;
        let scale = at.gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
        for a in 0..8 {
            for i in 0..3 {
                let mut plus = x;
                let mut minus = x;
                plus[a][i] += h;
                minus[a][i] -= h;
                let (up, down) = (respond(&start, &plus), respond(&start, &minus));
                let numeric = (up.energy - down.energy) / (2.0 * h);
                assert!(
                    (numeric - at.gradient[a][i]).abs() < 1e-6 * scale,
                    "energy slope {numeric}, force {}",
                    at.gradient[a][i]
                );
                let Some(hessian) = at.hessian else {
                    panic!("no hessian")
                };
                for b in 0..8 {
                    for k in 0..3 {
                        let numeric = (up.gradient[b][k] - down.gradient[b][k]) / (2.0 * h);
                        let exact = hessian[(3 * b + k, 3 * a + i)];
                        assert!(
                            (numeric - exact).abs() < 1e-5 * scale / 0.01,
                            "({b},{k})-({a},{i}): {numeric} against {exact}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn under_the_newmark_rule_the_force_is_still_the_derivative_of_the_potential() {
        let brick = brick();
        let (gradients, volumes) = brick.gauss_points();
        let rate = Matrix3::new(0.3, 0.1, -0.2, 0.1, -0.5, 0.05, -0.2, 0.05, 0.2);
        let rates: [PointRate; 8] = std::array::from_fn(|g| PointRate {
            rate: rate * (1.0 + 0.1 * g as f64),
            acceleration: rate * (-20.0),
        });
        let rule = RateRule::Newmark {
            beta: 0.25,
            gamma: 0.5,
        };
        let start = deformed(0.2);
        let respond = |x: &[Vector3<f64>; 8]| match brick_response(
            gradients,
            volumes,
            &start,
            x,
            25.0,
            0.005,
            rule,
            Some(&rates),
            Some(Curvature::Exact),
        ) {
            Ok(response) => response,
            Err(error) => panic!("{error}"),
        };
        let x = deformed(0.25);
        let at = respond(&x);
        let scale = at.gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
        let h = 1e-8;
        for a in 0..8 {
            for i in 0..3 {
                let (mut plus, mut minus) = (x, x);
                plus[a][i] += h;
                minus[a][i] -= h;
                let numeric = (respond(&plus).energy - respond(&minus).energy) / (2.0 * h);
                assert!((numeric - at.gradient[a][i]).abs() < 1e-6 * scale);
            }
        }
        // A step that leaves the strain where it was still feels the
        // rates carried in: the trapezoidal rate is −Ėₙ.
        let still = respond(&start);
        assert!(still.gradient.iter().any(|g| g.norm() > 0.0));
    }

    #[test]
    fn a_rigid_motion_of_any_size_is_not_damped() {
        let start = deformed(0.3);
        for angle in [0.01, 0.5, 2.5] {
            let rotation = Rotation3::from_axis_angle(
                &nalgebra::Unit::new_normalize(Vector3::new(1.0, 2.0, -0.5)),
                angle,
            );
            let moved: [Vector3<f64>; 8] =
                std::array::from_fn(|a| rotation * start[a] + Vector3::new(0.3, -0.1, 0.02));
            let response = respond(&start, &moved);
            assert!(response.energy.abs() < 1e-18, "{}", response.energy);
            let force = response
                .gradient
                .iter()
                .map(|g| g.norm())
                .fold(0.0, f64::max);
            assert!(force < 1e-12, "force {force} N");
        }
    }

    #[test]
    fn the_dissipation_is_never_negative_and_a_uniform_swelling_is_not_damped() {
        let start = deformed(0.1);
        for scale in [-0.4, 0.05, 0.3, 0.9] {
            let response = respond(&start, &deformed(scale));
            assert!(response.energy >= 0.0);
        }
        // A swelling uniform about the lagged metric: F = s Fₙ, so ΔE ∝ Cₙ
        // and A ΔE ∝ I, whose deviator is zero.
        let swollen: [Vector3<f64>; 8] = std::array::from_fn(|a| start[a] * 1.05);
        let response = respond(&start, &swollen);
        assert!(response.energy.abs() < 1e-18, "{}", response.energy);
    }

    #[test]
    fn simple_shear_gives_the_viscosity_s_stress() {
        // From the reference shape, a small simple shear γ over Δt: the
        // shear stress is η γ/Δt, so the force on the top face is
        // η (γ/Δt) times its area, to first order in γ.
        let base = reference();
        let gamma = 1e-6;
        let sheared: [Vector3<f64>; 8] =
            std::array::from_fn(|a| base[a] + Vector3::new(gamma * base[a].y, 0.0, 0.0));
        let response = respond(&base, &sheared);
        let top: f64 = (0..8)
            .filter(|a| (a >> 1) & 1 == 1)
            .map(|a| response.gradient[a].x)
            .sum();
        let expected = 25.0 * gamma / 0.005 * 0.01 * 0.009;
        assert!(
            (top / expected - 1.0).abs() < 1e-4,
            "{top} N against {expected} N"
        );
        // And the potential is half the dissipated work: D = η γ̇² V Δt / 2
        // · … = ½ σ γ V.
        let volume = 0.01 * 0.012 * 0.009;
        let work = 25.0 * gamma / 0.005 * gamma * volume;
        assert!((2.0 * response.energy / work - 1.0).abs() < 1e-4);
    }

    #[test]
    fn the_loss_tangent_and_damping_ratio_convert() {
        let eta = viscosity_for_loss_tangent(0.4, 5230.0, 13.4);
        assert!((damping_ratio(eta, 5230.0, 13.4) - 0.2).abs() < 1e-12);
        // r13b: ζ 0.17–0.25 at 13.4 Hz with μ 5.23 kPa is η 21–31 Pa·s.
        assert!((damping_ratio(25.0, 5230.0, 13.4) - 0.2012).abs() < 1e-3);
    }
}
