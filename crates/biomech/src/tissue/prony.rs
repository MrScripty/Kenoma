//! Rate-dependent stiffness of the soft tissue: Prony series (generalised
//! Maxwell) laws for the ground substance's shape change and for the
//! tendon fibres' stress, each step still one Newton minimisation (round
//! P14; the laws are R14c's and R14d's,
//! `docs/plans/accurate-arm-baseline/reports/r14c-rate-dependent-tissue.md`
//! section 6.3 and `r14d-tendon-viscoelasticity.md` section 9).
//!
//! **A Prony series.** A relaxation modulus written as an equilibrium part
//! and a sum of decaying exponentials, `G(t) = G∞ + Σᵢ gᵢ e^{−t/τᵢ}`: one
//! spring of modulus `gᵢ` in series with a dashpot of viscosity `gᵢ τᵢ` for
//! each term (a branch), all in parallel with the equilibrium spring. In a
//! sinusoidal test at angular frequency `ω`,
//!
//! ```text
//! G′(ω) = G∞ + Σ gᵢ ω²τᵢ² / (1 + ω²τᵢ²),   G″(ω) = Σ gᵢ ωτᵢ / (1 + ω²τᵢ²),
//! ```
//!
//! ([`PronySeries::storage`], [`PronySeries::loss`]). One term per decade of
//! `τ` keeps `tan δ = G″/G′` within a few hundredths of a constant: the
//! constant-loss (power-law) behaviour that tissue shows.
//!
//! **The matrix law** (Simo 1987, Holzapfel 1996; r13b section 4). The
//! ground substance stores `W∞ = μ∞ ψ̂(F)` with `ψ̂` its law per unit
//! modulus (neo-Hookean `½(Ī₁ − 3)`, or the transversely isotropic form of
//! [`MatrixShape`]). Branch `i` carries a second Piola–Kirchhoff stress
//! `Qᵢ` that obeys `Q̇ᵢ + Qᵢ/τᵢ = gᵢ Ṡ̂`, with `Ŝ = 2 ∂ψ̂/∂C` the stress
//! per unit modulus. Over a step of `Δt` in which `Ŝ` changes linearly in
//! time the update is exact:
//!
//! ```text
//! Qᵢ¹ = aᵢ Qᵢⁿ + gᵢ βᵢ [Ŝ(C¹) − Ŝ(Cⁿ)],   aᵢ = e^{−Δt/τᵢ},   βᵢ = (1 − aᵢ) τᵢ/Δt
//! ```
//!
//! (Taylor, Pister & Goudreau 1970; Puso & Weiss 1998, `puso-weiss-1998`).
//! The end's stress `Qᵢ¹` depends on the unknown shape only through
//! `Ŝ(C¹)`, so within the step the branches' stress is the derivative of
//!
//! ```text
//! Π(x) = Σ_g V_g [(Σᵢ gᵢ βᵢ) ψ̂(F) + H : E],   H = Σᵢ (aᵢ Qᵢⁿ − gᵢ βᵢ Ŝ(Cⁿ)),
//! ```
//!
//! a fixed history `H` (one 3 × 3 tensor per Gauss point a step) and a
//! scaled copy of the matrix's own energy: one minimisation, as the fibres'
//! force–velocity term is ([`super::rate`]) and the Voigt term is
//! ([`super::viscosity`]). A rigid motion changes neither `E` nor `C`, so it
//! is never resisted or damped. The equilibrium part is in the same term
//! (the body's own ground substance is set to zero for the bricks this law
//! carries; [`super::coupled::CoupledTissue::set_viscoelastic`]).
//!
//! **A balance without a step** has no rate. It is taken as the limit of
//! infinitely slow loading: the branches relax fully (`Q = 0`), and the
//! matrix stores `μ∞ ψ̂` alone. This is the "slow-loading stiffness" of a
//! quasi-static balance; a quasi-static run that steps through time
//! (fibre rates, no inertia) gets the stiffness of its own loading rate.
//!
//! **The tendon fibres' law** (R14d section 9.3). The same recursion on the
//! fibre's nominal stress `S∞(λ̄) = dW∞/dλ̄`, with `W∞` the body's own
//! fibre energy (the 1-D tendon curve), taken as the relaxed response:
//! `hᵢ¹ = aᵢ hᵢⁿ + γᵢ βᵢ [S∞(λ̄¹) − S∞(λ̄ⁿ)]`, a scalar per branch and
//! Gauss point, and the step's term is `V [(Σᵢ γᵢ βᵢ) W∞(λ̄) + h̃ λ̄]` with
//! `h̃ = Σᵢ (aᵢ hᵢⁿ − γᵢ βᵢ S∞(λ̄ⁿ))`. With `relaxed < 1`
//! ([`FibreBranches::relaxed`]) the long-time curve is that fraction of the
//! body's own: the term then also carries `(relaxed − 1) W∞`.
//!
//! **Energy.** The branches' stored (free) energy is booked by the ledger
//! (`super::coupled::ledger`): for the matrix's Green branches (round P17,
//! [`BranchStrain::Green`], the default) `Σᵢ Qᵢ : 𝔸⁻¹ : Qᵢ / (4 gᵢ)` per unit
//! reference volume, exact at any strain (the branch stress is linear in
//! the deviatoric Green strain, so the update above is the exact solution
//! of a Maxwell element in that strain); for round P14's isochoric
//! branches `Σᵢ tr(C Qᵢ C Qᵢ)/(4 gᵢ)`, exact for small strain of an
//! isotropic matrix only; for the fibres, each branch a Maxwell
//! element in the curve's own stress, the gap of the curve's energy above
//! its tangent at the branch's internal stretch (`branch_free_energy`;
//! exact for the continuous law, never negative). What the branches' forces do over a step less
//! the change of that energy is booked as their dissipation.

use nalgebra::{Matrix3, SMatrix, Vector3};

use super::material::{
    isochoric_response_with, FibreLaw, FibreResponse, MaterialError, Stiffness,
};
use super::solid::{Curvature, Solid, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// One branch of a Prony series: its time constant `time` (s) and modulus
/// `modulus` (in the series' units: pascals, or a fraction of a reference
/// modulus).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PronyTerm {
    pub time: f64,
    pub modulus: f64,
}

/// A Prony series: an equilibrium modulus and its branches ([`self`]).
#[derive(Clone, Debug, PartialEq)]
pub struct PronySeries {
    pub equilibrium: f64,
    pub terms: Vec<PronyTerm>,
}

impl PronySeries {
    /// Storage modulus `G′` at frequency `frequency` (Hz).
    pub fn storage(&self, frequency: f64) -> f64 {
        let w = 2.0 * std::f64::consts::PI * frequency;
        self.equilibrium
            + self
                .terms
                .iter()
                .map(|t| {
                    let x = (w * t.time).powi(2);
                    t.modulus * x / (1.0 + x)
                })
                .sum::<f64>()
    }

    /// Loss modulus `G″` at frequency `frequency` (Hz).
    pub fn loss(&self, frequency: f64) -> f64 {
        let w = 2.0 * std::f64::consts::PI * frequency;
        self.terms
            .iter()
            .map(|t| {
                let x = w * t.time;
                t.modulus * x / (1.0 + x * x)
            })
            .sum()
    }

    /// Relaxation modulus `G(t)` after a step of strain at time 0.
    pub fn relaxation(&self, time: f64) -> f64 {
        self.equilibrium
            + self
                .terms
                .iter()
                .map(|t| t.modulus * (-time / t.time).exp())
                .sum::<f64>()
    }

    /// The instantaneous modulus `G∞ + Σ gᵢ`.
    pub fn instantaneous(&self) -> f64 {
        self.equilibrium + self.terms.iter().map(|t| t.modulus).sum::<f64>()
    }

    /// `(aᵢ, βᵢ)` of each branch for a step of `time_step` seconds
    /// ([`self`]); `(0, 0)` for every branch without a step (fully
    /// relaxed).
    pub fn factors(&self, time_step: Option<f64>) -> Vec<(f64, f64)> {
        self.terms
            .iter()
            .map(|t| match time_step {
                Some(dt) => {
                    let r = dt / t.time;
                    let a = (-r).exp();
                    // (1 − e^{−r})/r, written to keep its accuracy for small r.
                    let b = if r < 1e-8 {
                        1.0 - 0.5 * r
                    } else {
                        -(-r).exp_m1() / r
                    };
                    (a, b)
                }
                None => (0.0, 0.0),
            })
            .collect()
    }

    fn check(&self) -> bool {
        self.equilibrium.is_finite()
            && self.equilibrium >= 0.0
            && self.terms.iter().all(|t| {
                t.time.is_finite() && t.time > 0.0 && t.modulus.is_finite() && t.modulus >= 0.0
            })
    }
}

/// The ground substance's law per unit modulus, `ψ̂(F)`: neo-Hookean, or
/// transversely isotropic about the brick's fibre direction `a₀`,
///
/// ```text
/// ψ̂ = (r/2)(Ī₁ − 3) + (1 − r)[½(Ī₅/Ī₄ − Ī₄) + ⅜(Ī₄ − 1)²],
/// Ī₄ = J^{-2/3} a₀·C a₀,   Ī₅ = J^{-4/3} a₀·C² a₀,
/// ```
///
/// with `r` the ratio of the shear modulus across the fibres (in the plane
/// normal to them) to that along them (in a plane that contains them). At
/// small strain it gives shear modulus 1 for shear in a plane containing
/// the fibres, `r` for shear across them, and the isotropic matrix's
/// stiffness 3 for an isochoric stretch along them: the `Ī₅` part vanishes
/// under any stretch along the fibres, and the `Ī₄` part gives that
/// stretch back the stiffness the `r`-scaled `Ī₁` part takes from it (the
/// measurements, shear-wave speeds along and across the fibres, fix the
/// two shear moduli only; keeping the along-fibre extension as it was is a
/// judgement). Neither part sees a rigid motion. `r = 1` is the isotropic
/// matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatrixShape {
    pub transverse_ratio: f64,
}

impl MatrixShape {
    pub const ISOTROPIC: Self = Self {
        transverse_ratio: 1.0,
    };
}

/// Energy, first Piola–Kirchhoff stress and stiffness of `scale · ψ̂` at `f`
/// ([`MatrixShape`]), for fibre direction `fibre`.
pub fn matrix_response(
    f: &Matrix3<f64>,
    shape: MatrixShape,
    fibre: &Vector3<f64>,
    scale: f64,
    with_stiffness: bool,
) -> Result<(f64, Matrix3<f64>, Option<Stiffness>), MaterialError> {
    let r = shape.transverse_ratio;
    let iso = isochoric_response_with(f, scale * r, None, with_stiffness)?;
    let mut energy = iso.energy;
    let mut stress = iso.stress;
    let mut stiffness = with_stiffness.then_some(iso.stiffness);
    if r != 1.0 {
        let c = scale * (1.0 - r);
        let (w, p) = anisotropic_part(f, fibre)?;
        energy += c * w;
        stress += p * c;
        if let Some(matrix) = stiffness.as_mut() {
            // The second derivative by central differences of the exact
            // stress (a toggle's cost, kept simple): 18 stress evaluations.
            let h = 1e-6;
            let mut part = Stiffness::zeros();
            for k in 0..3 {
                for l in 0..3 {
                    let (mut plus, mut minus) = (*f, *f);
                    plus[(k, l)] += h;
                    minus[(k, l)] -= h;
                    let dp = (anisotropic_part(&plus, fibre)?.1
                        - anisotropic_part(&minus, fibre)?.1)
                        / (2.0 * h);
                    for i in 0..3 {
                        for j in 0..3 {
                            part[(3 * i + j, 3 * k + l)] = dp[(i, j)];
                        }
                    }
                }
            }
            *matrix += (part + part.transpose()) * (0.5 * c);
        }
    }
    Ok((energy, stress, stiffness))
}

/// `w = ½ J^{-2/3} (I₅/I₄ − I₄)` and `∂w/∂F` ([`MatrixShape`]).
fn anisotropic_part(
    f: &Matrix3<f64>,
    a: &Vector3<f64>,
) -> Result<(f64, Matrix3<f64>), MaterialError> {
    let (j, inverse) = super::material::invertible(f)?;
    let s = j.powf(-2.0 / 3.0);
    let c = f.transpose() * f;
    let fa = f * a;
    let ca = c * a;
    let i4 = a.dot(&ca);
    let i5 = ca.dot(&ca);
    let u = i5 / i4 - i4;
    let d_i4 = fa * a.transpose() * 2.0;
    let d_i5 = (fa * ca.transpose() + (f * ca) * a.transpose()) * 2.0;
    let d_u = d_i5 / i4 - d_i4 * (i5 / (i4 * i4)) - d_i4;
    let d_s = inverse.transpose() * (-2.0 / 3.0 * s);
    // (3/4)(Ī₄ − 1)²/2: the along-fibre extension's stiffness given back.
    let i4_bar = s * i4;
    let d_i4_bar = d_s * i4 + d_i4 * s;
    let e = i4_bar - 1.0;
    Ok((
        0.5 * s * u + 0.375 * e * e,
        (d_s * u + d_u * s) * 0.5 + d_i4_bar * (0.75 * e),
    ))
}

/// Second Piola–Kirchhoff stress of `ψ̂` at `f`: `Ŝ = F⁻¹ ∂ψ̂/∂F`.
fn unit_stress(
    f: &Matrix3<f64>,
    shape: MatrixShape,
    fibre: &Vector3<f64>,
) -> Result<Matrix3<f64>, MaterialError> {
    let (_, p, _) = matrix_response(f, shape, fibre, 1.0, false)?;
    let (_, inverse) = super::material::invertible(f)?;
    let s = inverse * p;
    Ok((s + s.transpose()) * 0.5)
}

/// How a matrix branch measures the shape change it relaxes (round P17).
///
/// - [`BranchStrain::Green`]: each branch is a Maxwell element that is
///   linear in the deviatoric Green strain, `Qᵢ = 2 gᵢ 𝔸 : (ε − εᵥ,ᵢ)` with
///   `ε = dev E` (the reference frame's deviator) and `𝔸` the matrix
///   shape's small-strain form ([`green_unit_stress`]). Its free energy
///   `gᵢ (ε − εᵥ,ᵢ) : 𝔸 : (ε − εᵥ,ᵢ) = Qᵢ : 𝔸⁻¹ : Qᵢ / (4 gᵢ)` is exact at any
///   strain, never negative, and its dissipation `Qᵢ : 𝔸⁻¹ : Qᵢ / (2 gᵢ τᵢ)`
///   never negative (with a branch energy quadratic in a strain, Simo's
///   linear evolution equation is an exact Maxwell element in that strain;
///   round P17, `docs/plans/accurate-arm-baseline/reports/p17-new-defaults.md`
///   section 2). At
///   small strain it is the isochoric form exactly (`Ŝ ≈ 2 dev ε`), so the
///   spectrum of R14c is kept. The equilibrium part stays `μ∞ ψ̂(F)`.
/// - [`BranchStrain::Isochoric`]: round P14's form, `Q̇ᵢ + Qᵢ/τᵢ = gᵢ Ṡ̂`
///   with `Ŝ = 2 ∂ψ̂/∂C`. Its forces are those P14 measured; its stored
///   energy (`tr(C Q C Q)/(4g)`) is exact only at small strain and fails on
///   the arm's nearly inverted bricks (P14 section 5.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BranchStrain {
    #[default]
    Green,
    Isochoric,
}

/// The transverse-shear part of a symmetric tensor `e` about the unit
/// fibre `a`: `P_T e P_T − ½ tr(P_T e P_T) P_T`, `P_T = I − a aᵀ`, the
/// orthogonal projection onto the shears in the plane normal to the fibre.
fn transverse_shear(e: &Matrix3<f64>, a: &Vector3<f64>) -> Matrix3<f64> {
    let p = Matrix3::identity() - a * a.transpose();
    let et = p * e * p;
    et - p * (0.5 * et.trace())
}

/// The unit fibre direction of a brick, or `None` when it has none.
fn unit_fibre(a: &Vector3<f64>) -> Option<Vector3<f64>> {
    let n = a.norm();
    (n > 0.0 && n.is_finite()).then(|| a / n)
}

/// The Green branches' stress per unit modulus at Green strain `e`
/// ([`BranchStrain::Green`]): `Ŝ_G = ∂φ/∂E = 2 dev e − 2(1 − r) T(e)` with
/// `φ = |dev e|² − (1 − r)|T(e)|²` and `T` [`transverse_shear`]: shear
/// modulus 1 in planes that contain the fibre, `r` in the plane across
/// them, and the isotropic stiffness for an isochoric stretch along them
/// (the same small-strain moduli as [`MatrixShape`]).
pub fn green_unit_stress(
    e: &Matrix3<f64>,
    shape: MatrixShape,
    fibre: &Vector3<f64>,
) -> Matrix3<f64> {
    let dev = e - Matrix3::identity() * (e.trace() / 3.0);
    let r = shape.transverse_ratio;
    match (r != 1.0).then(|| unit_fibre(fibre)).flatten() {
        Some(a) => (dev - transverse_shear(e, &a) * (1.0 - r)) * 2.0,
        None => dev * 2.0,
    }
}

/// The Green branches' energy per unit modulus at `e`, `φ = ½ e : Ŝ_G(e)`.
fn green_unit_energy(e: &Matrix3<f64>, shape: MatrixShape, fibre: &Vector3<f64>) -> f64 {
    0.5 * e.component_mul(&green_unit_stress(e, shape, fibre)).sum()
}

/// A Green branch's free energy per unit volume, `Q : 𝔸⁻¹ : Q / (4g)`, for
/// a branch stress `q` (deviatoric) of modulus `g` (Pa).
fn green_branch_energy(q: &Matrix3<f64>, g: f64, shape: MatrixShape, fibre: &Vector3<f64>) -> f64 {
    let dev = q - Matrix3::identity() * (q.trace() / 3.0);
    let mut square = dev.norm_squared();
    let r = shape.transverse_ratio;
    if let Some(a) = (r != 1.0).then(|| unit_fibre(fibre)).flatten() {
        square -= (1.0 - 1.0 / r) * transverse_shear(&dev, &a).norm_squared();
    }
    square / (4.0 * g)
}

/// The branch stress per unit modulus the step relaxes, by form.
fn branch_unit_stress(
    f: &Matrix3<f64>,
    law: &MatrixLaw,
    fibre: &Vector3<f64>,
) -> Result<Matrix3<f64>, MaterialError> {
    match law.branches {
        BranchStrain::Isochoric => unit_stress(f, law.shape, fibre),
        BranchStrain::Green => {
            super::material::invertible(f)?;
            let e = (f.transpose() * f - Matrix3::identity()) * 0.5;
            Ok(green_unit_stress(&e, law.shape, fibre))
        }
    }
}

/// The Prony law of a body's ground substance ([`self`]): its series, per
/// unit of each brick's reference modulus, its shape, and the branches'
/// form.
#[derive(Clone, Debug, PartialEq)]
pub struct MatrixLaw {
    /// The equilibrium modulus and the branches as fractions of the brick's
    /// reference modulus (its elastic shear modulus as built).
    pub series: PronySeries,
    pub shape: MatrixShape,
    pub branches: BranchStrain,
}

/// The Prony law of a body's fibres ([`self`]): the branches' weights `γᵢ`
/// relative to the relaxed fibre curve, and that curve's share of the
/// body's own.
#[derive(Clone, Debug, PartialEq)]
pub struct FibreBranches {
    /// `equilibrium` is unused (the curve is the body's); the terms'
    /// moduli are the weights `γᵢ`.
    pub series: PronySeries,
    /// The relaxed curve as a fraction of the body's own fibre curve (1:
    /// the body's curve is the relaxed response).
    pub relaxed: f64,
}

/// Which bricks of a body carry which law, and the numbers each brick
/// needs: built by [`super::coupled::CoupledTissue::set_viscoelastic`].
#[derive(Clone, Debug, PartialEq)]
pub struct BodyLaw {
    pub matrix: Option<MatrixLaw>,
    /// Each brick's reference shear modulus for the matrix law, Pa; zero
    /// where the law does not apply.
    pub matrix_reference: Vec<f64>,
    pub fibre: Option<FibreBranches>,
    /// Each brick's modulus `k` for the fibre branches' stored energy, Pa
    /// (the curve's linear-region tangent); zero where the branches do not
    /// apply.
    pub fibre_modulus: Vec<f64>,
}

impl BodyLaw {
    /// Whether the laws are well formed for a solid of `bricks` bricks.
    pub fn valid(&self, bricks: usize) -> bool {
        self.matrix_reference.len() == bricks
            && self.fibre_modulus.len() == bricks
            && self
                .matrix_reference
                .iter()
                .chain(&self.fibre_modulus)
                .all(|value| value.is_finite() && *value >= 0.0)
            && self
                .matrix
                .as_ref()
                .is_none_or(|law| law.series.check() && law.shape.transverse_ratio > 0.0)
            && self
                .fibre
                .as_ref()
                .is_none_or(|law| law.series.check() && law.relaxed > 0.0)
    }

    fn matrix_terms(&self) -> usize {
        self.matrix.as_ref().map_or(0, |law| law.series.terms.len())
    }

    fn fibre_terms(&self) -> usize {
        self.fibre.as_ref().map_or(0, |law| law.series.terms.len())
    }
}

/// The branches' state of one body: for each brick and Gauss point
/// (`8 · brick + g`) each matrix branch's stress `Qᵢ` and each fibre
/// branch's stress `hᵢ` ([`self`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BodyState {
    pub matrix: Vec<Matrix3<f64>>,
    pub fibre: Vec<f64>,
}

impl BodyState {
    /// Every branch at rest: the state of a body that has been still for
    /// long.
    pub fn relaxed(law: &BodyLaw) -> Self {
        let points = 8 * law.matrix_reference.len();
        Self {
            matrix: vec![Matrix3::zeros(); points * law.matrix_terms()],
            fibre: vec![0.0; points * law.fibre_terms()],
        }
    }
}

/// What the branches contribute to one step: per Gauss point the history
/// `H` of the matrix and `h̃` of the fibres, and the step's scale factors.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyStep {
    /// `μ∞ + Σ gᵢ βᵢ` per unit reference modulus ([`BranchStrain::Isochoric`]),
    /// `μ∞` alone ([`BranchStrain::Green`]).
    matrix_scale: f64,
    /// `Σ gᵢ βᵢ` per unit reference modulus on the Green branches' energy
    /// `φ` ([`BranchStrain::Green`]); zero otherwise.
    branch_scale: f64,
    matrix_history: Vec<Matrix3<f64>>,
    /// `relaxed − 1 + relaxed · Σ γᵢ βᵢ`, on the body's own fibre energy.
    fibre_scale: f64,
    fibre_linear: Vec<f64>,
    /// The step's `(aᵢ, βᵢ)` for the matrix and fibre branches.
    matrix_factors: Vec<(f64, f64)>,
    fibre_factors: Vec<(f64, f64)>,
}

fn deformation_gradient(x: &[Vector3<f64>; 8], grads: &[Vector3<f64>; 8]) -> Matrix3<f64> {
    let mut f = Matrix3::zeros();
    for (corner, grad) in x.iter().zip(grads) {
        f += corner * grad.transpose();
    }
    f
}

/// The isochoric fibre stretch `λ̄ = J^{-1/3} |F a₀|`.
fn fibre_stretch(f: &Matrix3<f64>, a: &Vector3<f64>) -> Result<f64, MaterialError> {
    let (j, _) = super::material::invertible(f)?;
    Ok(j.powf(-1.0 / 3.0) * (f * a).norm())
}

/// A fibre law scaled and with a linear term: `scale · w(λ) + linear · λ`.
pub(super) struct Scaled<'a> {
    pub(super) law: &'a dyn FibreLaw,
    pub(super) scale: f64,
    pub(super) linear: f64,
}

impl FibreLaw for Scaled<'_> {
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
        let r = self.law.response(stretch, activation);
        FibreResponse {
            energy: self.scale * r.energy + self.linear * stretch,
            stress: self.scale * r.stress + self.linear,
            stiffness: self.scale * r.stiffness,
        }
    }
}

/// The relaxed fibre stress `S∞(λ̄)` of brick `index` of `solid` at `f`.
fn fibre_stress(
    solid: &Solid,
    index: usize,
    f: &Matrix3<f64>,
) -> Result<(f64, f64), MaterialError> {
    let element = &solid.elements()[index];
    let Some(law) = solid
        .material_of(index)
        .and_then(|m| m.fibre_law.as_deref())
    else {
        return Ok((1.0, 0.0));
    };
    let stretch = fibre_stretch(f, &element.fibre)?;
    Ok((stretch, law.response(stretch, 0.0).stress))
}

fn wrap(index: usize) -> impl Fn(MaterialError) -> SolidError {
    move |source| SolidError::Deformation {
        element: index,
        source,
    }
}

impl BodyStep {
    /// The step's numbers the GPU's evaluation of [`Viscoelastic`] needs
    /// (feature `cuda`): the matrix's and the Green branches' scales, each
    /// Gauss point's history `H`, the fibres' scale and each point's linear
    /// term (the last two lists empty where they do not apply).
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    pub(super) fn parts(&self) -> (f64, f64, &[Matrix3<f64>], f64, &[f64]) {
        (
            self.matrix_scale,
            self.branch_scale,
            &self.matrix_history,
            self.fibre_scale,
            &self.fibre_linear,
        )
    }

    /// The step from shape `start` (the body's own nodes) lasting
    /// `time_step` seconds, or a balance without a step (`None`).
    pub fn begin(
        law: &BodyLaw,
        state: &BodyState,
        solid: &Solid,
        start: &[Vector3<f64>],
        time_step: Option<f64>,
    ) -> Result<Self, SolidError> {
        let matrix_factors = law
            .matrix
            .as_ref()
            .map_or_else(Vec::new, |m| m.series.factors(time_step));
        let fibre_factors = law
            .fibre
            .as_ref()
            .map_or_else(Vec::new, |m| m.series.factors(time_step));
        let branch_sum = |m: &MatrixLaw| {
            m.series
                .terms
                .iter()
                .zip(&matrix_factors)
                .map(|(t, (_, b))| t.modulus * b)
                .sum::<f64>()
        };
        let (matrix_scale, branch_scale) =
            law.matrix
                .as_ref()
                .map_or((0.0, 0.0), |m| match m.branches {
                    BranchStrain::Isochoric => (m.series.equilibrium + branch_sum(m), 0.0),
                    BranchStrain::Green => (m.series.equilibrium, branch_sum(m)),
                });
        let fibre_scale = law.fibre.as_ref().map_or(0.0, |m| {
            m.relaxed - 1.0
                + m.relaxed
                    * m.series
                        .terms
                        .iter()
                        .zip(&fibre_factors)
                        .map(|(t, (_, b))| t.modulus * b)
                        .sum::<f64>()
        });
        let bricks = solid.elements().len();
        let (nm, nf) = (law.matrix_terms(), law.fibre_terms());
        let mut matrix_history = vec![Matrix3::zeros(); if nm > 0 { 8 * bricks } else { 0 }];
        let mut fibre_linear = vec![0.0; if nf > 0 { 8 * bricks } else { 0 }];
        if time_step.is_some() {
            for (index, element) in solid.elements().iter().enumerate() {
                let reference = law.matrix_reference[index];
                let modulus = law.fibre_modulus[index];
                if reference == 0.0 && modulus == 0.0 {
                    continue;
                }
                let (brick, _) = solid.brick_and_material(index);
                let (gradients, _) = brick.gauss_points();
                let x0 = element.nodes.map(|node| start[node]);
                for (g, grads) in gradients.iter().enumerate() {
                    let p = 8 * index + g;
                    let f0 = deformation_gradient(&x0, grads);
                    if let (Some(m), true) = (&law.matrix, reference > 0.0 && nm > 0) {
                        let s0 = branch_unit_stress(&f0, m, &element.fibre).map_err(wrap(index))?;
                        let mut h = Matrix3::zeros();
                        for (i, (t, (a, b))) in
                            m.series.terms.iter().zip(&matrix_factors).enumerate()
                        {
                            h += state.matrix[p * nm + i] * *a - s0 * (reference * t.modulus * b);
                        }
                        matrix_history[p] = h;
                    }
                    if let (Some(m), true) = (&law.fibre, modulus > 0.0 && nf > 0) {
                        let (_, s0) = fibre_stress(solid, index, &f0).map_err(wrap(index))?;
                        let mut h = 0.0;
                        for (i, (t, (a, b))) in
                            m.series.terms.iter().zip(&fibre_factors).enumerate()
                        {
                            h += state.fibre[p * nf + i] * a - m.relaxed * t.modulus * b * s0;
                        }
                        fibre_linear[p] = h;
                    }
                }
            }
        }
        Ok(Self {
            matrix_scale,
            branch_scale,
            matrix_history,
            fibre_scale,
            fibre_linear,
            matrix_factors,
            fibre_factors,
        })
    }
}

/// The branches' state at the end of a step from `start` to `end` (the
/// body's own nodes), which began in `state` with the factors of `step`;
/// for a balance without a step, every branch relaxed.
pub fn advance(
    law: &BodyLaw,
    state: &BodyState,
    step: &BodyStep,
    solid: &Solid,
    start: &[Vector3<f64>],
    end: &[Vector3<f64>],
) -> Result<BodyState, SolidError> {
    let mut next = BodyState::relaxed(law);
    let (nm, nf) = (law.matrix_terms(), law.fibre_terms());
    if step
        .matrix_factors
        .iter()
        .all(|(a, b)| *a == 0.0 && *b == 0.0)
        && step
            .fibre_factors
            .iter()
            .all(|(a, b)| *a == 0.0 && *b == 0.0)
    {
        return Ok(next);
    }
    for (index, element) in solid.elements().iter().enumerate() {
        let reference = law.matrix_reference[index];
        let modulus = law.fibre_modulus[index];
        if reference == 0.0 && modulus == 0.0 {
            continue;
        }
        let (brick, _) = solid.brick_and_material(index);
        let (gradients, _) = brick.gauss_points();
        let x0 = element.nodes.map(|node| start[node]);
        let x1 = element.nodes.map(|node| end[node]);
        for (g, grads) in gradients.iter().enumerate() {
            let p = 8 * index + g;
            let f0 = deformation_gradient(&x0, grads);
            let f1 = deformation_gradient(&x1, grads);
            if let (Some(m), true) = (&law.matrix, reference > 0.0) {
                let ds = branch_unit_stress(&f1, m, &element.fibre).map_err(wrap(index))?
                    - branch_unit_stress(&f0, m, &element.fibre).map_err(wrap(index))?;
                for (i, (t, (a, b))) in m.series.terms.iter().zip(&step.matrix_factors).enumerate()
                {
                    next.matrix[p * nm + i] =
                        state.matrix[p * nm + i] * *a + ds * (reference * t.modulus * b);
                }
            }
            if let (Some(m), true) = (&law.fibre, modulus > 0.0) {
                let (_, s0) = fibre_stress(solid, index, &f0).map_err(wrap(index))?;
                let (_, s1) = fibre_stress(solid, index, &f1).map_err(wrap(index))?;
                for (i, (t, (a, b))) in m.series.terms.iter().zip(&step.fibre_factors).enumerate() {
                    next.fibre[p * nf + i] =
                        state.fibre[p * nf + i] * a + m.relaxed * t.modulus * b * (s1 - s0);
                }
            }
        }
    }
    Ok(next)
}

/// The energy the laws store in shape `x` (the body's own nodes) with the
/// branches in `state`, J: the matrix's equilibrium part, the branches'
/// free energy, and the fibres' relaxed curve less the body's own
/// ([`FibreBranches::relaxed`]) ([`self`], Energy).
pub fn stored_energy(
    law: &BodyLaw,
    state: &BodyState,
    solid: &Solid,
    x: &[Vector3<f64>],
) -> Result<f64, SolidError> {
    let (nm, nf) = (law.matrix_terms(), law.fibre_terms());
    let mut total = 0.0;
    for (index, element) in solid.elements().iter().enumerate() {
        let reference = law.matrix_reference[index];
        let modulus = law.fibre_modulus[index];
        if reference == 0.0 && modulus == 0.0 {
            continue;
        }
        let (brick, material) = solid.brick_and_material(index);
        let (gradients, _) = brick.gauss_points();
        let volumes = solid.point_volumes(index);
        let corners = element.nodes.map(|node| x[node]);
        for (g, grads) in gradients.iter().enumerate() {
            let p = 8 * index + g;
            let f = deformation_gradient(&corners, grads);
            let mut density = 0.0;
            if let (Some(m), true) = (&law.matrix, reference > 0.0) {
                let (w, _, _) = matrix_response(
                    &f,
                    m.shape,
                    &element.fibre,
                    reference * m.series.equilibrium,
                    false,
                )
                .map_err(wrap(index))?;
                density += w;
                let c = f.transpose() * f;
                for (i, t) in m.series.terms.iter().enumerate() {
                    let q = state.matrix[p * nm + i];
                    let g_i = reference * t.modulus;
                    if g_i > 0.0 {
                        density += match m.branches {
                            BranchStrain::Isochoric => (c * q * c * q).trace() / (4.0 * g_i),
                            BranchStrain::Green => {
                                green_branch_energy(&q, g_i, m.shape, &element.fibre)
                            }
                        };
                    }
                }
            }
            if let (Some(m), true, Some(fibre)) =
                (&law.fibre, modulus > 0.0, material.fibre_law.as_deref())
            {
                let stretch = fibre_stretch(&f, &element.fibre).map_err(wrap(index))?;
                let here = fibre.response(stretch, 0.0);
                density += (m.relaxed - 1.0) * here.energy;
                for (i, t) in m.series.terms.iter().enumerate() {
                    let h = state.fibre[p * nf + i];
                    let gamma = m.relaxed * t.modulus;
                    if gamma > 0.0 && h != 0.0 {
                        density += gamma * branch_free_energy(fibre, stretch, &here, h / gamma);
                    }
                }
            }
            total += volumes[g] * density;
        }
    }
    Ok(total)
}

/// The free energy per unit `γ` of a fibre branch carrying `γ · excess`
/// at stretch `stretch` (`here` the curve's response there): the branch
/// is a Maxwell element in the curve's own stress, `h = γ [S∞(λ) −
/// S∞(λᵥ)]` with an internal stretch `λᵥ`, whose free energy is the gap of
/// the curve's energy above its tangent at `λᵥ`,
/// `W∞(λ) − W∞(λᵥ) − S∞(λᵥ)(λ − λᵥ)`: never negative for a convex curve,
/// and its dissipation `(λ − λᵥ) h/τ` never negative for a rising one. A
/// branch holding more than the curve's stress (`S∞(λ) − excess ≤ 0`) is
/// taken with `λᵥ` at slack.
fn branch_free_energy(law: &dyn FibreLaw, stretch: f64, here: &FibreResponse, excess: f64) -> f64 {
    let target = here.stress - excess;
    if target <= 0.0 {
        return here.energy;
    }
    // S∞ rises with λ: bisect for S∞(λᵥ) = target.
    let (mut low, mut high) = (0.5_f64.min(stretch), stretch.max(1.0));
    while law.response(high, 0.0).stress < target && high < 4.0 {
        high *= 1.1;
    }
    for _ in 0..80 {
        let mid = 0.5 * (low + high);
        if law.response(mid, 0.0).stress < target {
            low = mid;
        } else {
            high = mid;
        }
    }
    let inner = 0.5 * (low + high);
    let at = law.response(inner, 0.0);
    (here.energy - at.energy - at.stress * (stretch - inner)).max(0.0)
}

/// The fibre branches' stress at each Gauss point summed over the branches
/// and the matrix branches' Kirchhoff-norm, for diagnostics: the largest
/// `|Σ hᵢ|` (Pa) and `|Σ Qᵢ|` (Pa) of `state`.
pub fn largest_stresses(law: &BodyLaw, state: &BodyState) -> (f64, f64) {
    let (nm, nf) = (law.matrix_terms(), law.fibre_terms());
    let mut fibre: f64 = 0.0;
    if nf > 0 {
        for chunk in state.fibre.chunks(nf) {
            fibre = fibre.max(chunk.iter().sum::<f64>().abs());
        }
    }
    let mut matrix: f64 = 0.0;
    if nm > 0 {
        for chunk in state.matrix.chunks(nm) {
            matrix = matrix.max(chunk.iter().sum::<Matrix3<f64>>().norm());
        }
    }
    (fibre, matrix)
}

/// One body's share of the [`Viscoelastic`] term.
pub struct ViscoelasticBody<'a> {
    pub solid: &'a Solid,
    /// Index of the body's first node in the system's numbering.
    pub offset: usize,
    pub law: &'a BodyLaw,
    pub step: &'a BodyStep,
}

/// The Prony laws' term of one step or balance ([`self`]).
pub struct Viscoelastic<'a> {
    pub bodies: Vec<ViscoelasticBody<'a>>,
}

/// What one brick contributes.
struct BrickResponse {
    energy: f64,
    gradient: [Vector3<f64>; 8],
    hessian: Option<SMatrix<f64, 24, 24>>,
}

/// Adds the point's `P` and `A = ∂P/∂F`, times `volume`, to the brick's
/// gradient and 24 × 24 stiffness.
fn add_point(
    out: &mut BrickResponse,
    grads: &[Vector3<f64>; 8],
    volume: f64,
    stress: &Matrix3<f64>,
    stiffness: Option<&Stiffness>,
) {
    let p = stress * volume;
    for (slot, grad) in out.gradient.iter_mut().zip(grads) {
        *slot += p * grad;
    }
    let (Some(matrix), Some(a)) = (out.hessian.as_mut(), stiffness) else {
        return;
    };
    // K_ab[i][k] = Σ_jl A[(3i+j),(3k+l)] G_a[j] G_b[l].
    for (ca, ga) in grads.iter().enumerate() {
        // T[(i, 3k+l)] = Σ_j A[(3i+j),(3k+l)] G_a[j]
        let mut t = SMatrix::<f64, 3, 9>::zeros();
        for i in 0..3 {
            for col in 0..9 {
                t[(i, col)] = (0..3).map(|j| a[(3 * i + j, col)] * ga[j]).sum::<f64>();
            }
        }
        for (cb, gb) in grads.iter().enumerate() {
            for i in 0..3 {
                for k in 0..3 {
                    let value: f64 = (0..3).map(|l| t[(i, 3 * k + l)] * gb[l]).sum();
                    matrix[(3 * ca + i, 3 * cb + k)] += value * volume;
                }
            }
        }
    }
}

/// A brick's stiffness with its negative eigenvalues set to zero.
fn positive(hessian: &SMatrix<f64, 24, 24>) -> SMatrix<f64, 24, 24> {
    let shift = 1e-10 * hessian.trace().abs() / 24.0;
    if shift > 0.0
        && (hessian + SMatrix::<f64, 24, 24>::identity() * shift)
            .cholesky()
            .is_some()
    {
        return *hessian;
    }
    let sym = (hessian + hessian.transpose()) * 0.5;
    let eigen = sym.symmetric_eigen();
    let clamped = eigen.eigenvalues.map(|value| value.max(0.0));
    eigen.eigenvectors
        * SMatrix::<f64, 24, 24>::from_diagonal(&clamped)
        * eigen.eigenvectors.transpose()
}

impl ViscoelasticBody<'_> {
    fn brick(
        &self,
        index: usize,
        x: &[Vector3<f64>],
        hessian: Option<Curvature>,
    ) -> Result<Option<BrickResponse>, SolidError> {
        let reference = self.law.matrix_reference[index];
        let modulus = self.law.fibre_modulus[index];
        if reference == 0.0 && modulus == 0.0 {
            return Ok(None);
        }
        let element = &self.solid.elements()[index];
        let (brick, material) = self.solid.brick_and_material(index);
        let (gradients, _) = brick.gauss_points();
        let volumes = self.solid.point_volumes(index);
        let corners = element.nodes.map(|node| x[node + self.offset]);
        let mut out = BrickResponse {
            energy: 0.0,
            gradient: [Vector3::zeros(); 8],
            hessian: hessian.map(|_| SMatrix::<f64, 24, 24>::zeros()),
        };
        let with = hessian.is_some();
        for (g, grads) in gradients.iter().enumerate() {
            let p = 8 * index + g;
            let f = deformation_gradient(&corners, grads);
            if let (Some(m), true) = (&self.law.matrix, reference > 0.0) {
                let (w, mut stress, mut stiffness) = matrix_response(
                    &f,
                    m.shape,
                    &element.fibre,
                    reference * self.step.matrix_scale,
                    with,
                )
                .map_err(wrap(index))?;
                let mut energy = w;
                if m.branches == BranchStrain::Green {
                    // The Green branches: `c φ(E) + H : E` with `c = Σ gᵢ βᵢ`;
                    // stress `F S`, `S = c Ŝ_G(E) + H`.
                    let c = reference * self.step.branch_scale;
                    let h = self.step.matrix_history.get(p).copied().unwrap_or_default();
                    let e = (f.transpose() * f - Matrix3::identity()) * 0.5;
                    let s = green_unit_stress(&e, m.shape, &element.fibre) * c + h;
                    energy += c * green_unit_energy(&e, m.shape, &element.fibre)
                        + h.component_mul(&e).sum();
                    stress += f * s;
                    if let Some(a) = stiffness.as_mut() {
                        for k in 0..3 {
                            for l in 0..3 {
                                let mut df = Matrix3::zeros();
                                df[(k, l)] = 1.0;
                                let de = (df.transpose() * f + f.transpose() * df) * 0.5;
                                let dp = df * s
                                    + f * green_unit_stress(&de, m.shape, &element.fibre) * c;
                                for i in 0..3 {
                                    for j in 0..3 {
                                        a[(3 * i + j, 3 * k + l)] += dp[(i, j)];
                                    }
                                }
                            }
                        }
                    }
                } else if let Some(h) = self.step.matrix_history.get(p) {
                    // H : E, its stress F H and stiffness δ_ik H_lj.
                    let e = (f.transpose() * f - Matrix3::identity()) * 0.5;
                    energy += h.component_mul(&e).sum();
                    stress += f * h;
                    if let Some(a) = stiffness.as_mut() {
                        for i in 0..3 {
                            for j in 0..3 {
                                for l in 0..3 {
                                    a[(3 * i + j, 3 * i + l)] += h[(l, j)];
                                }
                            }
                        }
                    }
                }
                out.energy += volumes[g] * energy;
                add_point(&mut out, grads, volumes[g], &stress, stiffness.as_ref());
            }
            if let (Some(_), true) = (&self.law.fibre, modulus > 0.0) {
                let Some(law) = material.fibre_law.as_deref() else {
                    continue;
                };
                let scaled = Scaled {
                    law,
                    scale: self.step.fibre_scale,
                    linear: self.step.fibre_linear.get(p).copied().unwrap_or(0.0),
                };
                let response =
                    isochoric_response_with(&f, 0.0, Some((&element.fibre, &scaled, 0.0)), with)
                        .map_err(wrap(index))?;
                out.energy += volumes[g] * response.energy;
                add_point(
                    &mut out,
                    grads,
                    volumes[g],
                    &response.stress,
                    with.then_some(&response.stiffness),
                );
            }
        }
        if let (Some(matrix), Some(Curvature::Positive)) = (out.hessian.as_mut(), hessian) {
            *matrix = positive(matrix);
        }
        Ok(Some(out))
    }
}

impl EnergyTerm for Viscoelastic<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        if gradient.len() != x.len() {
            return Err(SolidError::WrongLength {
                expected: x.len(),
                found: gradient.len(),
            });
        }
        let mut energy = 0.0;
        for body in &self.bodies {
            let elements = body.solid.elements();
            if !body.law.valid(elements.len()) {
                return Err(SolidError::WrongLength {
                    expected: elements.len(),
                    found: body.law.matrix_reference.len(),
                });
            }
            let hessian = stiffness.as_ref().map(|_| curvature);
            let respond = |index: usize| body.brick(index, x, hessian);
            #[cfg(feature = "parallel")]
            let responses: Vec<Result<Option<BrickResponse>, SolidError>> = {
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

    fn viscoelastic(&self) -> Option<&Viscoelastic<'_>> {
        Some(self)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.bodies
            .iter()
            .flat_map(|body| {
                body.solid
                    .elements()
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| {
                        body.law.matrix_reference[*index] > 0.0
                            || body.law.fibre_modulus[*index] > 0.0
                    })
                    .map(move |(_, element)| element.nodes.map(|node| node + body.offset))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "prony_tests.rs"]
mod tests;
