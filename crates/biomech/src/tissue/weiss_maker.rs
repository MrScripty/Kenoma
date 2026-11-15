//! Ligament tissue: the transversely isotropic hyperelastic law of Weiss,
//! Maker and Govindjee (1996), in the form used for the human knee's medial
//! collateral ligament by Gardiner and Weiss (2003) and Ellis et al. (2006).
//!
//! # The law
//!
//! The strain energy per unit reference volume is (Ellis et al. 2006,
//! equation 1, `ellis2006`, read in full)
//!
//! ```text
//! W = F₁(Ĩ₁) + F₂(λ̃) + (K/2)(ln J)²
//! ```
//!
//! with `Ĩ₁` the first deviatoric invariant, `λ̃` the deviatoric stretch along
//! the fibres and `J` the volume ratio. The matrix is neo-Hookean,
//! `∂F₁/∂Ĩ₁ = C₁`, so `F₁ = C₁ (Ĩ₁ − 3)`: the ground substance of
//! [`super::material`] with shear modulus `μ = 2 C₁`. The fibres are defined
//! through `λ̃ ∂F₂/∂λ̃` (their equation 2):
//!
//! ```text
//! λ ∂F₂/∂λ = 0                              λ < 1
//!          = C₃ (exp(C₄ (λ − 1)) − 1)       1 ≤ λ < λ*
//!          = C₅ λ + C₆                      λ ≥ λ*
//! ```
//!
//! `C₃` scales the stress of the crimped fibres, `C₄` sets how fast they
//! uncrimp, `C₅` is the modulus of the straightened fibres and `λ*` the
//! stretch at which they are straight. `C₆` is not printed: it makes the
//! stress continuous at `λ*`, `C₆ = C₃ (exp(C₄ (λ* − 1)) − 1) − C₅ λ*`. The
//! volume-changing term is the brick's own (`(K/2)(ln θ)²` with the mean
//! volume ratio θ, [`super::element`]), which keeps the nearly
//! incompressible body from locking.
//!
//! # What [`super::material::FibreLaw`] receives
//!
//! The fibre law gives the energy `w`, the nominal fibre stress `dw/dλ` and
//! its derivative. Here `dw/dλ = (λ ∂F₂/∂λ) / λ`:
//!
//! ```text
//! dw/dλ = C₃ (exp(C₄ (λ − 1)) − 1) / λ      toe
//!       = C₅ + C₆ / λ                       straightened fibres
//! ```
//!
//! The toe's energy has no elementary closed form (it is an exponential
//! integral); it is integrated by the eight-point Gauss–Legendre rule on
//! panels no wider than [`TOE_PANEL`], on which the rule is exact to
//! rounding for this integrand. Beyond `λ*` the energy is closed:
//! `w(λ*) + C₅ (λ − λ*) + C₆ ln(λ/λ*)`.
//!
//! # Reference stretch
//!
//! A ligament in the body is stretched (or slack) in the pose its mesh is
//! drawn in. [`WeissMakerFibre::reference_stretch`] `λ₀` is the fibres'
//! stretch in that shape relative to their stress-free length: the law is
//! evaluated at `λ₀ λ`, where `λ` is the stretch from the mesh's shape. With
//! `λ₀ > 1` the fibres carry tension in the drawn pose, as the knee MCL's
//! measured in situ strain does (`ellis2006` applies it from stress-free
//! lengths measured after excision); with `λ₀ < 1` they are slack there.

use super::fibre::{gauss_panels, panels_for};
use super::material::{FibreLaw, FibreResponse};
use super::solid::Material;

/// Widest stretch one application of the eight-point rule covers in the toe
/// region. `C₄ × TOE_PANEL` is 0.24 for `C₄ = 48`; the rule's error on an
/// exponential that varies so little across a panel is far below rounding
/// (checked in this module's tests against a rule on panels a quarter as
/// wide).
pub const TOE_PANEL: f64 = 0.005;

/// Constants of the law that a structure shares: the matrix, the shape of
/// the fibres' toe, and the bulk modulus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeissMaker {
    /// Matrix coefficient `C₁`, in pascals.
    pub c1: f64,
    /// Fibre toe coefficient `C₃`, in pascals.
    pub c3: f64,
    /// Fibre uncrimping rate `C₄` (no units).
    pub c4: f64,
    /// Modulus of the straightened fibres `C₅`, in pascals.
    pub c5: f64,
    /// Stretch at which the fibres are straight, `λ*` (no units).
    pub lambda_star: f64,
    /// Bulk modulus `K`, in pascals.
    pub bulk_modulus: f64,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum WeissMakerError {
    #[error("{quantity} must be finite and positive, not {value}")]
    NotPositive { quantity: &'static str, value: f64 },
    #[error("the straightening stretch λ* must exceed 1, not {0}")]
    StraightBelowOne(f64),
}

impl WeissMaker {
    /// The population-average coefficients of the human knee MCL (Gardiner
    /// and Weiss 2003, `gardiner2003`, read as quoted in `ellis2006`):
    /// C₁ 1.44 MPa, C₃ 0.57 MPa, C₄ 48.0, C₅ 467.1 MPa, λ* 1.062, with the
    /// bulk modulus two orders of magnitude above C₁ (`ellis2006`).
    pub fn knee_mcl() -> Self {
        Self {
            c1: 1.44e6,
            c3: 0.57e6,
            c4: 48.0,
            c5: 467.1e6,
            lambda_star: 1.062,
            bulk_modulus: 100.0 * 1.44e6,
        }
    }

    /// The same law with both fibre coefficients `C₃` and `C₅` multiplied
    /// by `scale`: the shape of the toe (`C₄`, `λ*`) is kept and the fibres'
    /// stiffness changes in proportion, which is how a structure's fibres
    /// are calibrated to its measured bundle stiffness.
    pub fn with_fibre_scale(self, scale: f64) -> Self {
        Self {
            c3: self.c3 * scale,
            c5: self.c5 * scale,
            ..self
        }
    }

    /// Checks that every constant is usable.
    pub fn check(&self) -> Result<(), WeissMakerError> {
        for (quantity, value) in [
            ("C1", self.c1),
            ("C3", self.c3),
            ("C4", self.c4),
            ("C5", self.c5),
            ("the bulk modulus", self.bulk_modulus),
        ] {
            if !(value.is_finite() && value > 0.0) {
                return Err(WeissMakerError::NotPositive { quantity, value });
            }
        }
        if !(self.lambda_star.is_finite() && self.lambda_star > 1.0) {
            return Err(WeissMakerError::StraightBelowOne(self.lambda_star));
        }
        Ok(())
    }

    /// The fibre law with reference stretch `reference_stretch`.
    pub fn fibre(&self, reference_stretch: f64) -> Result<WeissMakerFibre, WeissMakerError> {
        self.check()?;
        if !(reference_stretch.is_finite() && reference_stretch > 0.0) {
            return Err(WeissMakerError::NotPositive {
                quantity: "the reference stretch",
                value: reference_stretch,
            });
        }
        Ok(WeissMakerFibre::new(
            self.c3,
            self.c4,
            self.c5,
            self.lambda_star,
            reference_stretch,
        ))
    }

    /// The tissue material: matrix of shear modulus `2 C₁`, the bulk
    /// modulus, and the fibre law with reference stretch `reference_stretch`.
    pub fn material(&self, reference_stretch: f64) -> Result<Material, WeissMakerError> {
        let fibre = self.fibre(reference_stretch)?;
        Ok(Material {
            shear_modulus: 2.0 * self.c1,
            bulk_modulus: self.bulk_modulus,
            fibre_law: Some(Box::new(fibre)),
        })
    }
}

/// The fibre term of the Weiss–Maker law; see the module description.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeissMakerFibre {
    pub c3: f64,
    pub c4: f64,
    pub c5: f64,
    pub lambda_star: f64,
    /// `C₆`, from continuity of the stress at `λ*`.
    pub c6: f64,
    /// Fibre stretch in the mesh's shape relative to the stress-free length.
    pub reference_stretch: f64,
    /// Energy stored per unit volume from stretch 1 to `λ*`, in pascals.
    toe_energy: f64,
}

impl WeissMakerFibre {
    /// The law with the given coefficients (pascals, except `c4`,
    /// `lambda_star` and `reference_stretch`, which have no units). The
    /// caller checks that they are positive and `lambda_star > 1`
    /// ([`WeissMaker::fibre`]).
    pub fn new(c3: f64, c4: f64, c5: f64, lambda_star: f64, reference_stretch: f64) -> Self {
        let c6 = c3 * ((c4 * (lambda_star - 1.0)).exp() - 1.0) - c5 * lambda_star;
        let mut law = Self {
            c3,
            c4,
            c5,
            lambda_star,
            c6,
            reference_stretch,
            toe_energy: 0.0,
        };
        law.toe_energy = law.toe_integral(lambda_star);
        law
    }

    /// `λ ∂F₂/∂λ` at stretch `stretch` from the stress-free length: the
    /// published branch function, a Cauchy stress along the fibres for an
    /// incompressible material.
    pub fn branch(&self, stretch: f64) -> f64 {
        if stretch < 1.0 {
            0.0
        } else if stretch < self.lambda_star {
            self.c3 * ((self.c4 * (stretch - 1.0)).exp() - 1.0)
        } else {
            self.c5 * stretch + self.c6
        }
    }

    /// Nominal stress `dF₂/dλ` and its derivative at stretch `stretch`
    /// from the stress-free length.
    pub fn nominal(&self, stretch: f64) -> (f64, f64) {
        if stretch < 1.0 {
            (0.0, 0.0)
        } else if stretch < self.lambda_star {
            let grow = (self.c4 * (stretch - 1.0)).exp();
            let stress = self.c3 * (grow - 1.0) / stretch;
            let slope = self.c3 * (self.c4 * grow * stretch - (grow - 1.0)) / (stretch * stretch);
            (stress, slope)
        } else {
            (self.c5 + self.c6 / stretch, -self.c6 / (stretch * stretch))
        }
    }

    /// `F₂` from stretch 1 to `stretch` within the toe.
    fn toe_integral(&self, stretch: f64) -> f64 {
        let to = stretch.clamp(1.0, self.lambda_star);
        if to <= 1.0 {
            return 0.0;
        }
        gauss_panels(1.0, to, panels_for(to - 1.0, TOE_PANEL), |s| {
            self.c3 * ((self.c4 * (s - 1.0)).exp() - 1.0) / s
        })
    }

    /// `F₂` at stretch `stretch` from the stress-free length, zero for
    /// slack fibres.
    pub fn energy_at(&self, stretch: f64) -> f64 {
        if stretch <= 1.0 {
            0.0
        } else if stretch < self.lambda_star {
            self.toe_integral(stretch)
        } else {
            self.toe_energy
                + self.c5 * (stretch - self.lambda_star)
                + self.c6 * (stretch / self.lambda_star).ln()
        }
    }

    /// Mean slope of the nominal stress between two stretches from the
    /// stress-free length, in pascals: the fibres' share of the tangent
    /// modulus of a bundle pulled along them over that range.
    pub fn secant_modulus(&self, from: f64, to: f64) -> f64 {
        (self.nominal(to).0 - self.nominal(from).0) / (to - from)
    }
}

impl FibreLaw for WeissMakerFibre {
    fn response(&self, stretch: f64, _activation: f64) -> FibreResponse {
        let scale = self.reference_stretch;
        let effective = scale * stretch;
        let (stress, slope) = self.nominal(effective);
        FibreResponse {
            energy: self.energy_at(effective),
            stress: scale * stress,
            stiffness: scale * scale * slope,
        }
    }
}

#[cfg(test)]
mod tests {
    use nalgebra::{Matrix3, Vector3};

    use super::*;
    use crate::tissue::material::isochoric_response;
    use crate::tissue::solid::{equilibrium, NewtonOptions, Solid};

    fn knee() -> WeissMakerFibre {
        match WeissMaker::knee_mcl().fibre(1.0) {
            Ok(law) => law,
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn the_stress_is_the_published_branch_function_over_the_stretch() {
        let law = knee();
        let c6 = 0.57e6 * ((48.0_f64 * 0.062).exp() - 1.0) - 467.1e6 * 1.062;
        assert!((law.c6 - c6).abs() < 1e-6 * c6.abs());
        for stretch in [0.9_f64, 0.999, 1.0, 1.01, 1.03, 1.061, 1.062, 1.08, 1.15] {
            let expected = if stretch < 1.0 {
                0.0
            } else if stretch < 1.062 {
                0.57e6 * ((48.0 * (stretch - 1.0)).exp() - 1.0)
            } else {
                467.1e6 * stretch + c6
            };
            let response = law.response(stretch, 0.0);
            assert!(
                (response.stress * stretch - expected).abs() < 1e-9 * expected.abs().max(1.0),
                "λ {stretch}: λ dW/dλ {} against {expected}",
                response.stress * stretch
            );
        }
        // The stress is continuous where the fibres straighten.
        let below = law.response(1.062 - 1e-12, 0.0).stress;
        let above = law.response(1.062 + 1e-12, 0.0).stress;
        assert!((below - above).abs() < 1e-3 * above);
    }

    #[test]
    fn stress_is_the_derivative_of_energy_and_stiffness_of_stress() {
        for reference in [1.0, 1.03, 0.9] {
            let law = match WeissMaker::knee_mcl().fibre(reference) {
                Ok(law) => law,
                Err(error) => panic!("{error}"),
            };
            for stretch in [0.95, 1.005, 1.02, 1.04, 1.06, 1.07, 1.12] {
                let step = 1e-7;
                let at = |s: f64| law.response(s, 0.0);
                let numeric =
                    (at(stretch + step).energy - at(stretch - step).energy) / (2.0 * step);
                let exact = at(stretch).stress;
                assert!(
                    (numeric - exact).abs() < 1e-6 * exact.abs().max(1e3),
                    "λ₀ {reference}, λ {stretch}: dW/dλ {numeric} against {exact}"
                );
                let numeric =
                    (at(stretch + step).stress - at(stretch - step).stress) / (2.0 * step);
                let exact = at(stretch).stiffness;
                assert!(
                    (numeric - exact).abs() < 1e-5 * exact.abs().max(1e3),
                    "λ₀ {reference}, λ {stretch}: d²W/dλ² {numeric} against {exact}"
                );
            }
        }
    }

    #[test]
    fn the_toe_energy_is_integrated_to_rounding() {
        let law = knee();
        for stretch in [1.003, 1.03, 1.0619, 1.062] {
            let fine = gauss_panels(
                1.0,
                stretch,
                4 * panels_for(stretch - 1.0, TOE_PANEL),
                |s| 0.57e6 * ((48.0 * (s - 1.0)).exp() - 1.0) / s,
            );
            assert!((law.energy_at(stretch) - fine).abs() < 1e-12 * fine);
        }
        assert_eq!(law.energy_at(0.98), 0.0);
    }

    #[test]
    fn a_reference_stretch_shifts_where_the_fibres_engage() {
        let slack = match WeissMaker::knee_mcl().fibre(0.95) {
            Ok(law) => law,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(slack.response(1.05, 0.0).stress, 0.0);
        assert!(slack.response(1.06, 0.0).stress > 0.0);
        let taut = match WeissMaker::knee_mcl().fibre(1.03) {
            Ok(law) => law,
            Err(error) => panic!("{error}"),
        };
        assert!(
            (taut.response(1.0, 0.0).stress - knee().response(1.03, 0.0).stress * 1.03).abs()
                < 1e-6
        );
    }

    /// Cauchy stress σₓₓ − σᵧᵧ of a material point stretched by `stretch`
    /// along its fibres at constant volume: for an incompressible material
    /// with this energy it is `2 C₁ (λ² − 1/λ) + λ ∂F₂/∂λ`.
    #[test]
    fn an_isochoric_stretch_along_the_fibres_gives_the_analytic_cauchy_stress() {
        let constants = WeissMaker::knee_mcl();
        let law = knee();
        let fibre = Vector3::x();
        for stretch in [1.0_f64, 1.02, 1.05, 1.08, 1.12] {
            let lateral = 1.0 / stretch.sqrt();
            let f = Matrix3::from_diagonal(&Vector3::new(stretch, lateral, lateral));
            let response =
                match isochoric_response(&f, 2.0 * constants.c1, Some((&fibre, &law, 0.0))) {
                    Ok(response) => response,
                    Err(error) => panic!("{error}"),
                };
            let cauchy = response.stress * f.transpose() / f.determinant();
            let expected =
                2.0 * constants.c1 * (stretch * stretch - 1.0 / stretch) + law.branch(stretch);
            let found = cauchy[(0, 0)] - cauchy[(1, 1)];
            assert!(
                (found - expected).abs() < 1e-9 * expected.abs().max(1.0),
                "λ {stretch}: {found} against {expected}"
            );
            assert!((cauchy[(1, 1)] - cauchy[(2, 2)]).abs() < 1e-6);
        }
    }

    /// Energy per unit reference volume of a uniform stretch `along` the
    /// fibres with `across` in both other directions, the law's own form
    /// written out independently of the element.
    fn uniform_energy(
        constants: &WeissMaker,
        law: &WeissMakerFibre,
        along: f64,
        across: f64,
    ) -> f64 {
        let j: f64 = along * across * across;
        let scale = j.powf(-2.0 / 3.0);
        let i1 = scale * (along * along + 2.0 * across * across);
        let fibre = scale.sqrt() * along;
        constants.c1 * (i1 - 3.0)
            + law.energy_at(fibre)
            + 0.5 * constants.bulk_modulus * j.ln().powi(2)
    }

    /// A block of tissue pulled along its fibres, free to narrow, reaches the
    /// nominal stress of the law's own uniaxial solution: the lateral
    /// stretch at which `∂W/∂μ = 0`, found by bisection, and `P = ∂W/∂λ`.
    #[test]
    fn a_block_pulled_along_its_fibres_matches_the_semi_analytic_uniaxial_stress() {
        let constants = WeissMaker::knee_mcl().with_fibre_scale(0.3);
        let law = match constants.fibre(1.0) {
            Ok(law) => law,
            Err(error) => panic!("{error}"),
        };
        let size = Vector3::new(4e-3, 2e-3, 1e-3);
        for stretch in [1.03, 1.07, 1.1] {
            let material = match constants.material(1.0) {
                Ok(material) => material,
                Err(error) => panic!("{error}"),
            };
            let solid =
                match Solid::block(Vector3::zeros(), size, [2, 1, 1], material, Vector3::x()) {
                    Ok(solid) => solid,
                    Err(error) => panic!("{error}"),
                };
            // Symmetry planes at x = 0, y = 0 and z = 0; the far end pulled.
            let mut x: Vec<Vector3<f64>> = solid.reference().to_vec();
            let mut held = vec![[false; 3]; x.len()];
            for (node, place) in x.iter_mut().enumerate() {
                let reference = solid.reference()[node];
                if reference.x.abs() < 1e-12 {
                    held[node][0] = true;
                }
                if (reference.x - size.x).abs() < 1e-12 {
                    held[node][0] = true;
                    place.x = size.x * stretch;
                }
                if reference.y.abs() < 1e-12 {
                    held[node][1] = true;
                }
                if reference.z.abs() < 1e-12 {
                    held[node][2] = true;
                }
            }
            let loads = vec![Vector3::zeros(); x.len()];
            let options = NewtonOptions {
                force_tolerance: 1e-9,
                max_iterations: 60,
                linear_tolerance: 1e-12,
                max_linear_iterations: 10_000,
            };
            let report = match equilibrium(&solid, &mut x, &held, &loads, &[0.0], &options) {
                Ok(report) => report,
                Err(error) => panic!("{error}"),
            };
            assert!(report.converged, "{report:?}");
            let state = match solid.assemble(&x, &[0.0], None) {
                Ok(state) => state,
                Err(error) => panic!("{error}"),
            };
            let pulled: f64 = solid
                .reference()
                .iter()
                .zip(&state.gradient)
                .filter(|(reference, _)| (reference.x - size.x).abs() < 1e-12)
                .map(|(_, force)| force.x)
                .sum();
            let nominal = pulled / (size.y * size.z);

            // The semi-analytic solution.
            let slope = |across: f64| {
                let h = 1e-7;
                (uniform_energy(&constants, &law, stretch, across + h)
                    - uniform_energy(&constants, &law, stretch, across - h))
                    / (2.0 * h)
            };
            let (mut low, mut high) = (0.8, 1.0);
            for _ in 0..80 {
                let middle = 0.5 * (low + high);
                if slope(middle) > 0.0 {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            let across = 0.5 * (low + high);
            let h = 1e-7;
            let expected = (uniform_energy(&constants, &law, stretch + h, across)
                - uniform_energy(&constants, &law, stretch - h, across))
                / (2.0 * h);
            assert!(
                (nominal - expected).abs() < 1e-5 * expected,
                "λ {stretch}: block {nominal} Pa against {expected} Pa"
            );
            // The block narrowed as the law says.
            let corner = x[x.len() - 1];
            assert!((corner.y / size.y - across).abs() < 1e-6);
        }
    }

    #[test]
    fn unusable_constants_are_refused() {
        let mut bad = WeissMaker::knee_mcl();
        bad.lambda_star = 1.0;
        assert_eq!(bad.check(), Err(WeissMakerError::StraightBelowOne(1.0)));
        assert!(WeissMaker::knee_mcl().fibre(0.0).is_err());
        assert!(WeissMaker::knee_mcl()
            .with_fibre_scale(-1.0)
            .check()
            .is_err());
    }
}
