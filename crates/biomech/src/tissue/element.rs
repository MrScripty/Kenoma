//! The eight-node brick element with mean dilatation.
//!
//! Positions are interpolated trilinearly between the eight corners. The
//! shape-changing energy is sampled at the 2×2×2 Gauss points. The
//! volume-changing energy uses one number per element, the mean volume ratio
//! `θ = (current volume)/(reference volume)`, which stops the element from
//! locking when the material is nearly incompressible (the mean dilatation
//! method of Nagtegaal, Parks & Rice 1974 in the finite-strain form of Simo,
//! Taylor & Pister 1985; see Bonet & Wood, *Nonlinear Continuum Mechanics for
//! Finite Element Analysis*, 2nd ed., section 8.6.5).
//!
//! The volumetric energy per unit reference volume is `U(θ) = (κ/2)(ln θ)²`
//! with bulk modulus `κ`.

use nalgebra::{Matrix3, SMatrix, SVector, Vector3};

use super::material::{invertible, isochoric_response_with, FibreLaw, MaterialError, OverStep};

/// Corner `n` sits at local coordinates `(±1, ±1, ±1)` with signs taken from
/// the bits of `n`: bit 0 for x, bit 1 for y, bit 2 for z.
const CORNER_SIGNS: [[f64; 3]; 8] = [
    [-1.0, -1.0, -1.0],
    [1.0, -1.0, -1.0],
    [-1.0, 1.0, -1.0],
    [1.0, 1.0, -1.0],
    [-1.0, -1.0, 1.0],
    [1.0, -1.0, 1.0],
    [-1.0, 1.0, 1.0],
    [1.0, 1.0, 1.0],
];

/// Why an element could not be set up.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ElementError {
    #[error("the reference shape is degenerate or inside-out at a Gauss point")]
    DegenerateReference,
}

/// Reference geometry of one brick: shape-function gradients and volumes at
/// its eight Gauss points.
#[derive(Clone, Debug)]
pub struct Brick {
    /// `gradients[g][a]` is the reference-space gradient of corner `a`'s shape function at Gauss point `g`.
    gradients: [[Vector3<f64>; 8]; 8],
    /// Reference volume belonging to each Gauss point.
    weights: [f64; 8],
}

impl Brick {
    /// A brick whose reference shape is given by its eight corners.
    pub fn new(corners: &[Vector3<f64>; 8]) -> Result<Self, ElementError> {
        let point = 1.0 / 3.0_f64.sqrt();
        let mut gradients = [[Vector3::zeros(); 8]; 8];
        let mut weights = [0.0; 8];
        for (g, gauss) in CORNER_SIGNS.iter().enumerate() {
            let xi = [gauss[0] * point, gauss[1] * point, gauss[2] * point];
            // Derivatives of the shape functions with respect to local coordinates.
            let mut local = [Vector3::zeros(); 8];
            let mut jacobian = Matrix3::zeros();
            for (a, sign) in CORNER_SIGNS.iter().enumerate() {
                let factor = [
                    1.0 + sign[0] * xi[0],
                    1.0 + sign[1] * xi[1],
                    1.0 + sign[2] * xi[2],
                ];
                local[a] = Vector3::new(
                    sign[0] * factor[1] * factor[2],
                    factor[0] * sign[1] * factor[2],
                    factor[0] * factor[1] * sign[2],
                ) / 8.0;
                jacobian += corners[a] * local[a].transpose();
            }
            let determinant = jacobian.determinant();
            let Some(inverse) = jacobian.try_inverse() else {
                return Err(ElementError::DegenerateReference);
            };
            if determinant.is_nan() || determinant <= 0.0 {
                return Err(ElementError::DegenerateReference);
            }
            for a in 0..8 {
                gradients[g][a] = inverse.transpose() * local[a];
            }
            weights[g] = determinant; // Gauss weight is 1 for the two-point rule.
        }
        Ok(Self { gradients, weights })
    }

    /// An axis-aligned box with the given edge lengths.
    pub fn axis_aligned(size: &Vector3<f64>) -> Result<Self, ElementError> {
        let mut corners = [Vector3::zeros(); 8];
        for (corner, sign) in corners.iter_mut().zip(CORNER_SIGNS.iter()) {
            *corner = Vector3::new(
                0.5 * (sign[0] + 1.0) * size.x,
                0.5 * (sign[1] + 1.0) * size.y,
                0.5 * (sign[2] + 1.0) * size.z,
            );
        }
        Self::new(&corners)
    }

    pub fn reference_volume(&self) -> f64 {
        self.weights.iter().sum()
    }

    /// Reference volume belonging to each Gauss point, in the order of the
    /// corners nearest them.
    pub fn point_volumes(&self) -> [f64; 8] {
        self.weights
    }

    /// The reference-space shape-function gradients at each Gauss point
    /// (`[g][a]`, corner `a`) and the reference volume each Gauss point
    /// stands for: what [`super::stress`] reads to recover the stress the
    /// element carries.
    pub(super) fn gauss_points(&self) -> (&[[Vector3<f64>; 8]; 8], &[f64; 8]) {
        (&self.gradients, &self.weights)
    }
}

/// The deformation gradient at a Gauss point whose shape-function gradients
/// are `grads`, with the corners at `x`.
fn deformation_gradient(x: &[Vector3<f64>; 8], grads: &[Vector3<f64>; 8]) -> Matrix3<f64> {
    let mut f = Matrix3::zeros();
    for (corner, grad) in x.iter().zip(grads) {
        f += corner * grad.transpose();
    }
    f
}

/// Material of one element.
pub struct ElementMaterial<'a> {
    /// Shear modulus of the ground substance, in pascals.
    pub shear_modulus: f64,
    /// Bulk modulus, in pascals.
    pub bulk_modulus: f64,
    /// Unit fibre direction in the reference shape, the fibre law and the activation (0–1).
    pub fibre: Option<(Vector3<f64>, &'a dyn FibreLaw, f64)>,
}

/// Energy of one element and its derivatives with respect to the corner
/// positions, ordered `(corner 0 x, y, z, corner 1 x, …)`.
#[derive(Clone, Debug)]
pub struct ElementResponse {
    /// Stored energy, in joules.
    pub energy: f64,
    /// Derivative of the energy: minus the force the element exerts on its corners, in newtons.
    pub gradient: SVector<f64, 24>,
    /// Second derivative of the energy, in newtons per metre.
    pub hessian: SMatrix<f64, 24, 24>,
    /// Mean volume ratio `θ`.
    pub volume_ratio: f64,
    /// Smallest volume ratio at any Gauss point.
    pub min_point_volume_ratio: f64,
    /// Mean isochoric fibre stretch over the Gauss points (1 without fibres).
    pub fibre_stretch: f64,
    /// Isochoric fibre stretch at each Gauss point (1 without fibres).
    pub point_fibre_stretch: [f64; 8],
    /// Derivative of the mean volume ratio `θ` with respect to the corner
    /// positions, in the order of [`Self::gradient`].
    pub dilatation_gradient: SVector<f64, 24>,
    /// `V U''(θ)`, `V` the element's (shared) reference volume: the
    /// stiffness has the part `V U''(θ) ∇θ ∇θᵀ`, whose condensed pressure
    /// a mixed displacement–pressure solve keeps as an unknown
    /// ([`super::multigrid::mixed`]).
    pub volumetric_curvature: f64,
    /// Second derivative of the mean volume ratio `θ` with respect to the
    /// corner positions (its geometric part, in the order of
    /// [`Self::gradient`]): given only by [`Brick::evaluate_volume_apart`]
    /// with the stiffness, for a volume law shared by several bricks
    /// ([`super::solid::Solid::with_aggregates`]); `None` otherwise.
    pub dilatation_hessian: Option<Box<SMatrix<f64, 24, 24>>>,
}

/// The time step an element is evaluated over, for fibre laws that depend
/// on the rate of stretch.
#[derive(Clone, Copy, Debug)]
pub struct FibreStep<'a> {
    /// Isochoric fibre stretch at each Gauss point when the step began.
    pub previous_stretch: &'a [f64; 8],
    /// Length of the step, in seconds.
    pub time_step: f64,
}

impl Brick {
    /// Evaluates the element at the current corner positions `x`, with the
    /// fibres held still (no dependence on rate).
    pub fn evaluate(
        &self,
        x: &[Vector3<f64>; 8],
        material: &ElementMaterial<'_>,
    ) -> Result<ElementResponse, MaterialError> {
        self.evaluate_over_step(x, material, None)
    }

    /// The error [`Self::evaluate_part`] returns for corner positions `x`,
    /// if it fails, found without evaluating the material: the first Gauss
    /// point whose deformation is not invertible. Every response the
    /// material gives is otherwise defined.
    pub fn inversion(&self, x: &[Vector3<f64>; 8]) -> Option<MaterialError> {
        self.gradients
            .iter()
            .find_map(|grads| invertible(&deformation_gradient(x, grads)).err())
    }

    /// The isochoric fibre stretch `J^(-1/3) |F a₀|` at each Gauss point for
    /// corner positions `x` and reference fibre direction `direction`.
    pub fn fibre_stretches(
        &self,
        x: &[Vector3<f64>; 8],
        direction: &Vector3<f64>,
    ) -> Result<[f64; 8], MaterialError> {
        let mut stretches = [1.0; 8];
        for (stretch, grads) in stretches.iter_mut().zip(&self.gradients) {
            let mut f = Matrix3::zeros();
            for (corner, grad) in x.iter().zip(grads) {
                f += corner * grad.transpose();
            }
            let j = f.determinant();
            if j.is_nan() || j <= 0.0 {
                return Err(MaterialError::Inverted(j));
            }
            *stretch = j.powf(-1.0 / 3.0) * (f * direction).norm();
        }
        Ok(stretches)
    }

    /// Evaluates the element at the current corner positions `x`. When
    /// `step` is given, the fibre law is evaluated over that time step
    /// ([`FibreLaw::response_over_step`]) from the stretch each Gauss point
    /// had when the step began.
    pub fn evaluate_over_step(
        &self,
        x: &[Vector3<f64>; 8],
        material: &ElementMaterial<'_>,
        step: Option<&FibreStep<'_>>,
    ) -> Result<ElementResponse, MaterialError> {
        self.evaluate_shared(x, material, step, &[1.0; 8])
    }

    /// As [`Self::evaluate_over_step`], with the volume each Gauss point
    /// stands for multiplied by `shares[g]` (in the order of the corners:
    /// the Gauss point nearest corner `g`). Shares that average one keep the
    /// element's volume and move its tissue among its eight parts: give a
    /// brick the surface cuts the share of its material that lies in each
    /// eighth, so that its energy is that of the material it holds rather
    /// than of the whole brick (see [`super::lattice::Lattice::material_shares`]).
    pub fn evaluate_shared(
        &self,
        x: &[Vector3<f64>; 8],
        material: &ElementMaterial<'_>,
        step: Option<&FibreStep<'_>>,
        shares: &[f64; 8],
    ) -> Result<ElementResponse, MaterialError> {
        self.evaluate_part(x, material, step, shares, true)
    }

    /// As [`Self::evaluate_shared`]; without `with_hessian` the second
    /// derivative is not formed and is returned as zero, which is most of
    /// the cost of an evaluation (a search's line search needs only the
    /// energy and its derivative).
    pub fn evaluate_part(
        &self,
        x: &[Vector3<f64>; 8],
        material: &ElementMaterial<'_>,
        step: Option<&FibreStep<'_>>,
        shares: &[f64; 8],
        with_hessian: bool,
    ) -> Result<ElementResponse, MaterialError> {
        self.evaluate_inner(x, material, step, shares, with_hessian, false)
    }

    /// As [`Self::evaluate_part`] without the brick's own volume law (its
    /// bulk modulus is not read): the energy, forces and stiffness are the
    /// shape-changing and fibre parts alone, and the mean volume ratio `θ`
    /// comes with its first derivative and, with the stiffness, its second
    /// ([`ElementResponse::dilatation_hessian`]), so that a volume law over
    /// a group of bricks can be added from them
    /// ([`super::solid::Solid::with_aggregates`]).
    pub fn evaluate_volume_apart(
        &self,
        x: &[Vector3<f64>; 8],
        material: &ElementMaterial<'_>,
        step: Option<&FibreStep<'_>>,
        shares: &[f64; 8],
        with_hessian: bool,
    ) -> Result<ElementResponse, MaterialError> {
        self.evaluate_inner(x, material, step, shares, with_hessian, true)
    }

    fn evaluate_inner(
        &self,
        x: &[Vector3<f64>; 8],
        material: &ElementMaterial<'_>,
        step: Option<&FibreStep<'_>>,
        shares: &[f64; 8],
        with_hessian: bool,
        volume_apart: bool,
    ) -> Result<ElementResponse, MaterialError> {
        let weights: [f64; 8] = std::array::from_fn(|g| self.weights[g] * shares[g]);
        let volume: f64 = weights.iter().sum();
        let mut energy = 0.0;
        let mut gradient = SVector::<f64, 24>::zeros();
        let mut hessian = SMatrix::<f64, 24, 24>::zeros();
        // Derivative of θ with respect to the corner positions, and the
        // geometric part of its second derivative.
        let mut dilatation_gradient = SVector::<f64, 24>::zeros();
        let mut dilatation_hessian = SMatrix::<f64, 24, 24>::zeros();
        let mut current_volume = 0.0;
        let mut min_point_volume_ratio = f64::INFINITY;
        let mut fibre_stretch = 0.0;
        let mut point_fibre_stretch = [1.0; 8];

        for (g, (grads, &weight)) in self.gradients.iter().zip(&weights).enumerate() {
            let f = deformation_gradient(x, grads);
            let over_step = match (&material.fibre, step) {
                (Some((_, law, _)), Some(step)) => Some(OverStep {
                    law: *law,
                    previous_stretch: step.previous_stretch[g],
                    time_step: step.time_step,
                }),
                _ => None,
            };
            let fibre = material.fibre.as_ref().map(|(direction, law, activation)| {
                let law: &dyn FibreLaw = match &over_step {
                    Some(stepped) => stepped,
                    None => *law,
                };
                (direction, law, *activation)
            });
            let point = isochoric_response_with(&f, material.shear_modulus, fibre, with_hessian)?;
            let j = point.volume_ratio;
            // F is invertible because J > 0 was checked by `isochoric_response`.
            let h = f
                .try_inverse()
                .map_or_else(Matrix3::zeros, |inverse| inverse.transpose());

            energy += weight * point.energy;
            current_volume += weight * j;
            min_point_volume_ratio = min_point_volume_ratio.min(j);
            fibre_stretch += weight * point.fibre_stretch / volume;
            point_fibre_stretch[g] = point.fibre_stretch;

            // H gₐ for every corner: the derivative of J / J, and the
            // factor of the geometric part of its second derivative.
            let pushed: [Vector3<f64>; 8] = std::array::from_fn(|a| h * grads[a]);
            for a in 0..8 {
                let force = point.stress * grads[a];
                let volume_force = pushed[a] * j;
                for i in 0..3 {
                    gradient[3 * a + i] += weight * force[i];
                    dilatation_gradient[3 * a + i] += weight * volume_force[i] / volume;
                }
            }
            if !with_hessian {
                continue;
            }
            // Σ_j S(3i + j, 3k + l) gₐⱼ for every corner, row i and column
            // (k, l), so that the stiffness of corners a and b is
            // Σ_l of it times g_bl.
            let contracted: [[[f64; 9]; 3]; 8] = std::array::from_fn(|a| {
                std::array::from_fn(|i| {
                    std::array::from_fn(|column| {
                        (0..3)
                            .map(|jj| point.stiffness[(3 * i + jj, column)] * grads[a][jj])
                            .sum()
                    })
                })
            });
            for a in 0..8 {
                for b in 0..8 {
                    for i in 0..3 {
                        for k in 0..3 {
                            let stiffness: f64 = (0..3)
                                .map(|l| contracted[a][i][3 * k + l] * grads[b][l])
                                .sum();
                            // ∂²J/∂F_ij∂F_kl = J (H_ij H_kl − H_il H_kj), so
                            // Σ_jl of it gₐⱼ g_bl = J ((H gₐ)ᵢ (H g_b)ₖ −
                            // (H g_b)ᵢ (H gₐ)ₖ).
                            let geometric =
                                j * (pushed[a][i] * pushed[b][k] - pushed[b][i] * pushed[a][k]);
                            hessian[(3 * a + i, 3 * b + k)] += weight * stiffness;
                            dilatation_hessian[(3 * a + i, 3 * b + k)] +=
                                weight * geometric / volume;
                        }
                    }
                }
            }
        }

        let theta = current_volume / volume;
        let log_theta = theta.ln();
        let kappa = if volume_apart {
            0.0
        } else {
            material.bulk_modulus
        };
        // U = (κ/2)(ln θ)², U' = κ ln θ / θ, U'' = κ (1 − ln θ)/θ².
        let pressure = kappa * log_theta / theta;
        let curvature = kappa * (1.0 - log_theta) / (theta * theta);
        energy += volume * 0.5 * kappa * log_theta * log_theta;
        gradient += dilatation_gradient * (volume * pressure);
        if with_hessian {
            hessian += dilatation_gradient * dilatation_gradient.transpose() * (volume * curvature)
                + dilatation_hessian * (volume * pressure);
        }

        Ok(ElementResponse {
            energy,
            gradient,
            hessian,
            volume_ratio: theta,
            min_point_volume_ratio,
            fibre_stretch,
            point_fibre_stretch,
            dilatation_gradient,
            volumetric_curvature: volume * curvature,
            dilatation_hessian: (volume_apart && with_hessian)
                .then(|| Box::new(dilatation_hessian)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spatial::rotation_about;
    use crate::tissue::material::FibreResponse;

    struct TestFibre;

    impl FibreLaw for TestFibre {
        fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
            let e = stretch - 1.0;
            FibreResponse {
                energy: 2.0e4 * e * e + activation * 1.5e5 * e,
                stress: 4.0e4 * e + activation * 1.5e5,
                stiffness: 4.0e4,
            }
        }
    }

    fn material(law: &TestFibre) -> ElementMaterial<'_> {
        ElementMaterial {
            shear_modulus: 3.0e3,
            bulk_modulus: 1.0e6,
            fibre: Some((Vector3::new(0.0, 0.6, 0.8), law, 0.5)),
        }
    }

    fn reference() -> [Vector3<f64>; 8] {
        // A slightly skewed brick, about 12 × 10 × 8 mm.
        let mut corners = [Vector3::zeros(); 8];
        for (n, sign) in CORNER_SIGNS.iter().enumerate() {
            corners[n] = Vector3::new(
                0.006 * sign[0] + 0.0007 * sign[1] * sign[2],
                0.005 * sign[1] - 0.0004 * sign[0],
                0.004 * sign[2] + 0.0003 * sign[0] * sign[1],
            );
        }
        corners
    }

    fn deformed() -> [Vector3<f64>; 8] {
        let gradient = Matrix3::new(1.1, 0.06, -0.04, 0.02, 0.93, 0.08, -0.05, 0.03, 1.04);
        let mut x = reference();
        for (n, point) in x.iter_mut().enumerate() {
            // A homogeneous deformation plus a small per-corner disturbance.
            let wobble = Vector3::new(
                (n as f64 * 1.7).sin(),
                (n as f64 * 2.3).cos(),
                (n as f64 * 0.9).sin(),
            ) * 2.0e-4;
            *point = gradient * *point + wobble;
        }
        x
    }

    fn evaluate(x: &[Vector3<f64>; 8]) -> ElementResponse {
        let brick = match Brick::new(&reference()) {
            Ok(brick) => brick,
            Err(error) => panic!("{error}"),
        };
        let law = TestFibre;
        match brick.evaluate(x, &material(&law)) {
            Ok(response) => response,
            Err(error) => panic!("{error}"),
        }
    }

    fn perturbed(x: &[Vector3<f64>; 8], index: usize, amount: f64) -> [Vector3<f64>; 8] {
        let mut out = *x;
        out[index / 3][index % 3] += amount;
        out
    }

    #[test]
    fn gradient_is_the_derivative_of_energy() {
        let x = deformed();
        let exact = evaluate(&x).gradient;
        let step = 1e-8;
        for index in 0..24 {
            let numeric = (evaluate(&perturbed(&x, index, step)).energy
                - evaluate(&perturbed(&x, index, -step)).energy)
                / (2.0 * step);
            assert!(
                (numeric - exact[index]).abs() < 1e-5 * exact.norm(),
                "dof {index}: numeric {numeric}, exact {}",
                exact[index]
            );
        }
    }

    #[test]
    fn hessian_is_the_derivative_of_the_gradient() {
        let x = deformed();
        let exact = evaluate(&x).hessian;
        let step = 1e-8;
        for column in 0..24 {
            let numeric = (evaluate(&perturbed(&x, column, step)).gradient
                - evaluate(&perturbed(&x, column, -step)).gradient)
                / (2.0 * step);
            for row in 0..24 {
                assert!(
                    (numeric[row] - exact[(row, column)]).abs() < 1e-5 * exact.norm(),
                    "K[{row}][{column}]: numeric {}, exact {}",
                    numeric[row],
                    exact[(row, column)]
                );
            }
        }
        assert!((exact - exact.transpose()).norm() < 1e-9 * exact.norm());
    }

    #[test]
    fn the_volume_apart_and_its_derivatives_make_up_the_brick_with_its_own_volume_law() {
        // The brick without its volume law, plus `V U(θ)` from the θ, ∇θ
        // and ∇²θ it returns, is the brick with it; and ∇²θ is the
        // derivative of ∇θ.
        let brick = match Brick::new(&reference()) {
            Ok(brick) => brick,
            Err(error) => panic!("{error}"),
        };
        let law = TestFibre;
        let apart = |x: &[Vector3<f64>; 8]| match brick.evaluate_volume_apart(
            x,
            &material(&law),
            None,
            &[1.0; 8],
            true,
        ) {
            Ok(response) => response,
            Err(error) => panic!("{error}"),
        };
        let x = deformed();
        let whole = evaluate(&x);
        let part = apart(&x);
        let Some(second) = part.dilatation_hessian.as_deref() else {
            panic!("no second derivative of θ");
        };
        assert!(whole.dilatation_hessian.is_none());
        let volume = brick.reference_volume();
        let kappa = material(&law).bulk_modulus;
        let theta = part.volume_ratio;
        let (log, u1) = (theta.ln(), kappa * theta.ln() / theta);
        let u2 = kappa * (1.0 - log) / (theta * theta);
        let energy = part.energy + volume * 0.5 * kappa * log * log;
        assert!((energy - whole.energy).abs() < 1e-12 * whole.energy.abs());
        let gradient = part.gradient + part.dilatation_gradient * (volume * u1);
        assert!((gradient - whole.gradient).norm() < 1e-10 * whole.gradient.norm());
        let hessian = part.hessian
            + part.dilatation_gradient * part.dilatation_gradient.transpose() * (volume * u2)
            + second * (volume * u1);
        assert!((hessian - whole.hessian).norm() < 1e-10 * whole.hessian.norm());
        let step = 1e-8;
        for column in 0..24 {
            let numeric = (apart(&perturbed(&x, column, step)).dilatation_gradient
                - apart(&perturbed(&x, column, -step)).dilatation_gradient)
                / (2.0 * step);
            for row in 0..24 {
                assert!(
                    (numeric[row] - second[(row, column)]).abs() < 1e-5 * second.norm(),
                    "∇²θ[{row}][{column}]"
                );
            }
        }
    }

    #[test]
    fn the_inversion_found_without_the_material_is_the_error_of_the_evaluation() {
        // Corners pushed through the brick one at a time, further each
        // time: wherever the evaluation fails, the check finds the same
        // error (the same Gauss point's determinant, to the bit), and
        // wherever it succeeds, the check finds nothing.
        let brick = match Brick::new(&reference()) {
            Ok(brick) => brick,
            Err(error) => panic!("{error}"),
        };
        let law = TestFibre;
        let mut failures = 0;
        for corner in 0..8 {
            for step in 0..12 {
                let mut x = deformed();
                let through = x[7 - corner] - x[corner];
                x[corner] += through * (0.15 * step as f64);
                let evaluated = brick.evaluate(&x, &material(&law)).err();
                let checked = brick.inversion(&x);
                match (evaluated, checked) {
                    (None, None) => {}
                    (Some(MaterialError::Inverted(a)), Some(MaterialError::Inverted(b))) => {
                        assert_eq!(a.to_bits(), b.to_bits());
                        failures += 1;
                    }
                    other => panic!("corner {corner}, step {step}: {other:?}"),
                }
            }
        }
        assert!(failures > 10, "{failures} failures");
    }

    #[test]
    fn rigid_motion_stores_no_energy_and_needs_no_force() {
        let brick = match Brick::new(&reference()) {
            Ok(brick) => brick,
            Err(error) => panic!("{error}"),
        };
        let rotation = rotation_about(&Vector3::new(0.0, 0.6, 0.8), 0.9);
        let mut x = reference();
        for point in &mut x {
            *point = rotation * *point + Vector3::new(0.3, -0.1, 0.2);
        }
        let passive = ElementMaterial {
            shear_modulus: 3.0e3,
            bulk_modulus: 1.0e6,
            fibre: None,
        };
        let response = match brick.evaluate(&x, &passive) {
            Ok(response) => response,
            Err(error) => panic!("{error}"),
        };
        assert!(response.energy.abs() < 1e-12);
        assert!(response.gradient.norm() < 1e-9);
        assert!((response.volume_ratio - 1.0).abs() < 1e-12);
    }

    #[test]
    fn uniform_swelling_stores_only_volumetric_energy() {
        let size = Vector3::new(0.01, 0.02, 0.015);
        let brick = match Brick::axis_aligned(&size) {
            Ok(brick) => brick,
            Err(error) => panic!("{error}"),
        };
        let scale: f64 = 1.05;
        let mut x = [Vector3::zeros(); 8];
        for (corner, sign) in x.iter_mut().zip(CORNER_SIGNS.iter()) {
            *corner = Vector3::new(
                0.5 * (sign[0] + 1.0) * size.x,
                0.5 * (sign[1] + 1.0) * size.y,
                0.5 * (sign[2] + 1.0) * size.z,
            ) * scale;
        }
        let passive = ElementMaterial {
            shear_modulus: 3.0e3,
            bulk_modulus: 1.0e6,
            fibre: None,
        };
        let response = match brick.evaluate(&x, &passive) {
            Ok(response) => response,
            Err(error) => panic!("{error}"),
        };
        let volume = size.x * size.y * size.z;
        let expected = volume * 0.5 * 1.0e6 * (scale.powi(3)).ln().powi(2);
        assert!((brick.reference_volume() - volume).abs() < 1e-15);
        assert!((response.volume_ratio - scale.powi(3)).abs() < 1e-12);
        assert!((response.energy - expected).abs() < 1e-9 * expected);
    }
}
