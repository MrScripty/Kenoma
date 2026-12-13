//! Stress and stiffness of the shape-changing response at one material point.
//!
//! Notation: `F` is the deformation gradient, `J = det F`, `a₀` the unit fibre
//! direction in the reference shape. The isochoric invariants are
//! `Ī₁ = J^(-2/3) tr(FᵀF)` and `Ī₄ = J^(-2/3) |F a₀|²`; the isochoric fibre
//! stretch is `λ̄ = √Ī₄`. The energy per unit reference volume is
//!
//! ```text
//! W = (μ/2)(Ī₁ − 3) + w(λ̄, activation)
//! ```
//!
//! with shear modulus `μ` of the ground substance and fibre energy `w`. The
//! first Piola–Kirchhoff stress is `P = ∂W/∂F` and the stiffness `A = ∂P/∂F`.

use nalgebra::{Matrix3, SMatrix, Vector3};

/// Stiffness tensor `∂P/∂F` with `F` flattened row by row (`F[i][j]` at `3i + j`).
pub type Stiffness = SMatrix<f64, 9, 9>;

/// Energy density and its first two derivatives with respect to fibre stretch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FibreResponse {
    /// Energy per unit reference volume, in pascals (J/m³).
    pub energy: f64,
    /// Nominal fibre stress `dw/dλ`, in pascals.
    pub stress: f64,
    /// `d²w/dλ²`, in pascals.
    pub stiffness: f64,
}

/// How a family of fibres stores energy as it is stretched and activated.
pub trait FibreLaw {
    /// The response of fibres held still at `stretch`.
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse;

    /// The response at the end of a time step of `time_step` seconds that
    /// began with the fibres at `previous_stretch`, for laws whose stress
    /// depends on how fast the fibres change length. The rate is the
    /// backward difference `(stretch − previous_stretch) / time_step`.
    /// During the step the previous stretch is a fixed number, so the
    /// stress is a function of the current stretch alone and has a
    /// potential; `energy` is that potential (to within a constant that
    /// depends only on the previous stretch) and `stiffness` the derivative
    /// of the stress with respect to the current stretch, rate term
    /// included.
    ///
    /// A law that does not depend on rate need not implement this: by
    /// default the step is ignored.
    fn response_over_step(
        &self,
        stretch: f64,
        activation: f64,
        _previous_stretch: f64,
        _time_step: f64,
    ) -> FibreResponse {
        self.response(stretch, activation)
    }

    /// The law as the CUDA back end's kernels evaluate it, for the laws
    /// they know (lane GPU3); `None`, the default, keeps the law on the
    /// host.
    fn device_law(&self) -> Option<DeviceFibreLaw> {
        None
    }
}

/// A fibre law the CUDA back end evaluates on the device itself (lane GPU3;
/// `biomech_cuda`'s `kernels/fibre.cu` repeats each law's arithmetic in its
/// order). Plain numbers, so that it exists in every build.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DeviceFibreLaw {
    /// [`super::belly::BellyFibre`]: `[peak_stress, reference_extent,
    /// length_gain, width, passive shape, passive strain at one,
    /// max_shortening_velocity, d1, d2, d3, d4]`.
    Belly([f64; 11]),
    /// [`super::fibre::TendonFibre`]: `[reference_stress,
    /// strain_at_reference_stress, reference_norm_length]`.
    Tendon([f64; 3]),
    /// [`super::fibre::ToeLinearTendon`] (tissue round T27): `[modulus,
    /// toe_strain, toe_shape, reference_norm_length]`.
    ToeLinearTendon([f64; 4]),
}

/// A fibre law during one time step that began at a known stretch: the law
/// [`isochoric_response`] sees when the tissue is stepped through time.
pub(super) struct OverStep<'a> {
    pub(super) law: &'a dyn FibreLaw,
    pub(super) previous_stretch: f64,
    pub(super) time_step: f64,
}

impl FibreLaw for OverStep<'_> {
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
        self.law
            .response_over_step(stretch, activation, self.previous_stretch, self.time_step)
    }
}

/// Why a deformation cannot be evaluated.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum MaterialError {
    #[error("the deformation gradient has non-positive determinant {0}")]
    Inverted(f64),
}

/// The determinant and inverse of a deformation gradient, or the error
/// [`isochoric_response`] reports for it: the only way a point's response
/// fails.
pub fn invertible(f: &Matrix3<f64>) -> Result<(f64, Matrix3<f64>), MaterialError> {
    let j = f.determinant();
    if j.is_nan() || j <= 0.0 {
        return Err(MaterialError::Inverted(j));
    }
    let Some(inverse) = f.try_inverse() else {
        return Err(MaterialError::Inverted(j));
    };
    Ok((j, inverse))
}

/// The shape-changing response evaluated at one point.
#[derive(Clone, Copy, Debug)]
pub struct PointResponse {
    /// Energy per unit reference volume, in pascals.
    pub energy: f64,
    /// First Piola–Kirchhoff stress, in pascals.
    pub stress: Matrix3<f64>,
    pub stiffness: Stiffness,
    /// Volume ratio `J`.
    pub volume_ratio: f64,
    /// Isochoric fibre stretch `λ̄` (1 when there are no fibres).
    pub fibre_stretch: f64,
}

/// `φ = J^(-2/3) I` and its gradient with respect to `F`, where `I` is an
/// invariant with value `value` and gradient `grad`.
fn isochoric_value(
    value: f64,
    grad: &Matrix3<f64>,
    scale: f64,
    inverse_transpose: &Matrix3<f64>,
) -> (f64, Matrix3<f64>) {
    let phi = scale * value;
    let grad_phi = grad * scale - inverse_transpose * (2.0 / 3.0 * phi);
    (phi, grad_phi)
}

/// The Hessian with respect to `F` of `φ = J^(-2/3) I`
/// ([`isochoric_value`]'s `phi` and `grad_phi`), where `I` has gradient
/// `grad` and Hessian `hess`.
fn isochoric_hessian(
    phi: f64,
    grad: &Matrix3<f64>,
    grad_phi: &Matrix3<f64>,
    hess: &Stiffness,
    scale: f64,
    inverse_transpose: &Matrix3<f64>,
) -> Stiffness {
    let h = inverse_transpose;
    let mut hess_phi = hess * scale;
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                for l in 0..3 {
                    hess_phi[(3 * i + j, 3 * k + l)] +=
                        -2.0 / 3.0 * scale * h[(k, l)] * grad[(i, j)]
                            - 2.0 / 3.0 * grad_phi[(k, l)] * h[(i, j)]
                            + 2.0 / 3.0 * phi * h[(i, l)] * h[(k, j)];
                }
            }
        }
    }
    hess_phi
}

fn outer(a: &Matrix3<f64>, b: &Matrix3<f64>) -> Stiffness {
    let mut out = Stiffness::zeros();
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                for l in 0..3 {
                    out[(3 * i + j, 3 * k + l)] = a[(i, j)] * b[(k, l)];
                }
            }
        }
    }
    out
}

/// Evaluates the shape-changing response of a ground substance with shear
/// modulus `shear_modulus` (Pa), reinforced along `fibre` (direction and law)
/// when one is given.
pub fn isochoric_response(
    f: &Matrix3<f64>,
    shear_modulus: f64,
    fibre: Option<(&Vector3<f64>, &dyn FibreLaw, f64)>,
) -> Result<PointResponse, MaterialError> {
    isochoric_response_with(f, shear_modulus, fibre, true)
}

/// [`isochoric_response`], with the stiffness formed only when
/// `with_stiffness` (otherwise it is returned as zero). The energy, stress,
/// volume ratio and fibre stretch are the same, bit for bit, either way:
/// round SOLVE2 measured the 9 × 9 stiffness as most of a point's cost, and
/// a line search's trials need only the energy and the stress.
pub fn isochoric_response_with(
    f: &Matrix3<f64>,
    shear_modulus: f64,
    fibre: Option<(&Vector3<f64>, &dyn FibreLaw, f64)>,
    with_stiffness: bool,
) -> Result<PointResponse, MaterialError> {
    let (j, inverse) = invertible(f)?;
    let h = inverse.transpose();
    let scale = j.powf(-2.0 / 3.0);

    // First invariant: I₁ = F:F, ∂I₁/∂F = 2F, ∂²I₁/∂F² = 2·identity.
    let grad_i1 = f * 2.0;
    let (i1_bar, grad1) = isochoric_value(f.norm_squared(), &grad_i1, scale, &h);
    let mut energy = 0.5 * shear_modulus * (i1_bar - 3.0);
    let mut stress = grad1 * (0.5 * shear_modulus);
    let mut stiffness = if with_stiffness {
        isochoric_hessian(
            i1_bar,
            &grad_i1,
            &grad1,
            &(Stiffness::identity() * 2.0),
            scale,
            &h,
        ) * (0.5 * shear_modulus)
    } else {
        Stiffness::zeros()
    };
    let mut fibre_stretch = 1.0;

    if let Some((direction, law, activation)) = fibre {
        // Fourth invariant: I₄ = |F a₀|², ∂I₄/∂F = 2 (F a₀) a₀ᵀ.
        let fa = f * direction;
        let grad_i4 = fa * direction.transpose() * 2.0;
        let (i4_bar, grad4) = isochoric_value(fa.norm_squared(), &grad_i4, scale, &h);
        let stretch = i4_bar.sqrt();
        let response = law.response(stretch, activation);
        // w as a function of Ī₄: g' = w'/(2λ̄), g'' = (w''λ̄ − w')/(4λ̄³).
        let g1 = response.stress / (2.0 * stretch);
        energy += response.energy;
        stress += grad4 * g1;
        if with_stiffness {
            let mut hess_i4 = Stiffness::zeros();
            for i in 0..3 {
                for j2 in 0..3 {
                    for l in 0..3 {
                        hess_i4[(3 * i + j2, 3 * i + l)] = 2.0 * direction[j2] * direction[l];
                    }
                }
            }
            let hess4 = isochoric_hessian(i4_bar, &grad_i4, &grad4, &hess_i4, scale, &h);
            let g2 = (response.stiffness * stretch - response.stress) / (4.0 * stretch.powi(3));
            stiffness += hess4 * g1 + outer(&grad4, &grad4) * g2;
        }
        fibre_stretch = stretch;
    }
    Ok(PointResponse {
        energy,
        stress,
        stiffness,
        volume_ratio: j,
        fibre_stretch,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spatial::rotation_about;

    /// A fibre law with a simple closed form: quadratic passive energy plus a
    /// constant active stress, so derivatives can be checked by hand.
    struct TestFibre {
        modulus: f64,
        active_stress: f64,
    }

    impl FibreLaw for TestFibre {
        fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
            let e = stretch - 1.0;
            FibreResponse {
                energy: 0.5 * self.modulus * e * e + activation * self.active_stress * e,
                stress: self.modulus * e + activation * self.active_stress,
                stiffness: self.modulus,
            }
        }
    }

    fn sample_gradient() -> Matrix3<f64> {
        Matrix3::new(1.12, 0.07, -0.05, 0.03, 0.91, 0.11, -0.08, 0.04, 1.06)
    }

    fn evaluate(f: &Matrix3<f64>, with_fibre: bool) -> PointResponse {
        let law = TestFibre {
            modulus: 4.0e4,
            active_stress: 2.5e5,
        };
        let direction = Vector3::new(0.36, 0.48, 0.8);
        let fibre: Option<(&Vector3<f64>, &dyn FibreLaw, f64)> = if with_fibre {
            Some((&direction, &law, 0.7))
        } else {
            None
        };
        match isochoric_response(f, 3.0e3, fibre) {
            Ok(response) => response,
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn stress_is_the_derivative_of_energy() {
        for with_fibre in [false, true] {
            let f = sample_gradient();
            let exact = evaluate(&f, with_fibre).stress;
            let step = 1e-6;
            for i in 0..3 {
                for j in 0..3 {
                    let (mut plus, mut minus) = (f, f);
                    plus[(i, j)] += step;
                    minus[(i, j)] -= step;
                    let numeric = (evaluate(&plus, with_fibre).energy
                        - evaluate(&minus, with_fibre).energy)
                        / (2.0 * step);
                    let scale = exact.norm().max(1.0);
                    assert!(
                        (numeric - exact[(i, j)]).abs() < 1e-6 * scale,
                        "P[{i}][{j}] numeric {numeric} exact {}",
                        exact[(i, j)]
                    );
                }
            }
        }
    }

    #[test]
    fn stiffness_is_the_derivative_of_stress() {
        for with_fibre in [false, true] {
            let f = sample_gradient();
            let exact = evaluate(&f, with_fibre).stiffness;
            let step = 1e-6;
            for k in 0..3 {
                for l in 0..3 {
                    let (mut plus, mut minus) = (f, f);
                    plus[(k, l)] += step;
                    minus[(k, l)] -= step;
                    let numeric = (evaluate(&plus, with_fibre).stress
                        - evaluate(&minus, with_fibre).stress)
                        / (2.0 * step);
                    for i in 0..3 {
                        for j in 0..3 {
                            let value = exact[(3 * i + j, 3 * k + l)];
                            assert!(
                                (numeric[(i, j)] - value).abs() < 1e-5 * exact.norm(),
                                "A[{i}{j},{k}{l}] numeric {} exact {value}",
                                numeric[(i, j)]
                            );
                        }
                    }
                }
            }
            assert!((exact - exact.transpose()).norm() < 1e-9 * exact.norm());
        }
    }

    /// Round SOLVE2: leaving the stiffness out changes nothing else, to the
    /// last bit, so that a line search's trials give the energies the
    /// stiffness's evaluation would.
    #[test]
    fn the_response_without_stiffness_is_the_same_bit_for_bit() {
        let law = TestFibre {
            modulus: 4.0e4,
            active_stress: 2.5e5,
        };
        let direction = Vector3::new(0.36, 0.48, 0.8);
        for with_fibre in [false, true] {
            let fibre: Option<(&Vector3<f64>, &dyn FibreLaw, f64)> =
                with_fibre.then_some((&direction, &law, 0.7));
            let f = sample_gradient();
            let (Ok(full), Ok(part)) = (
                isochoric_response_with(&f, 3.0e3, fibre, true),
                isochoric_response_with(&f, 3.0e3, fibre, false),
            ) else {
                panic!("the gradient is invertible");
            };
            assert_eq!(full.energy.to_bits(), part.energy.to_bits());
            for (a, b) in full.stress.iter().zip(part.stress.iter()) {
                assert_eq!(a.to_bits(), b.to_bits());
            }
            assert_eq!(full.volume_ratio.to_bits(), part.volume_ratio.to_bits());
            assert_eq!(full.fibre_stretch.to_bits(), part.fibre_stretch.to_bits());
            assert_eq!(part.stiffness, Stiffness::zeros());
            assert!(full.stiffness.norm() > 0.0);
        }
    }

    #[test]
    fn energy_ignores_rigid_rotation_and_pure_volume_change() {
        let f = sample_gradient();
        let base = evaluate(&f, true);
        // Objectivity: rotating the deformed shape changes nothing.
        let rotation = rotation_about(&Vector3::new(0.6, 0.0, 0.8), 1.3);
        let rotated = evaluate(&(rotation * f), true);
        assert!((rotated.energy - base.energy).abs() < 1e-9 * base.energy.abs());
        assert!((rotated.stress - rotation * base.stress).norm() < 1e-9 * base.stress.norm());
        // The isochoric response does not see a uniform change of volume.
        let scaled = evaluate(&(f * 1.3), true);
        assert!((scaled.energy - base.energy).abs() < 1e-9 * base.energy.abs());
    }

    #[test]
    fn undeformed_tissue_has_zero_energy_and_only_active_fibre_stress() {
        let passive = evaluate(&Matrix3::identity(), false);
        assert!(passive.energy.abs() < 1e-12 && passive.stress.norm() < 1e-9);
        // With fibres at rest length, the only stress is the active stress
        // 0.7 × 250 kPa along the fibre, with its volume-changing part removed.
        let active = evaluate(&Matrix3::identity(), true);
        let direction = Vector3::new(0.36, 0.48, 0.8);
        let expected =
            (direction * direction.transpose() - Matrix3::identity() / 3.0) * (0.7 * 2.5e5);
        assert!((active.stress - expected).norm() < 1e-6 * expected.norm());
        assert!((active.fibre_stretch - 1.0).abs() < 1e-12);
    }

    #[test]
    fn inverted_deformation_is_rejected() {
        let mut f = Matrix3::identity();
        f[(0, 0)] = -1.0;
        assert_eq!(
            isochoric_response(&f, 1.0, None).err(),
            Some(MaterialError::Inverted(-1.0))
        );
    }
}
