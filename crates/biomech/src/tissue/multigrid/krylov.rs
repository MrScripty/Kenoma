//! Krylov iterations accelerated by a multigrid cycle: conjugate gradients
//! for the symmetric positive definite stiffness, truncated where they meet
//! negative curvature, and MINRES for the symmetric indefinite mixed
//! (displacement–pressure) system; and the plain cycle repeated, whose
//! residual ratio is the rate of the multigrid itself.

use super::csr::Csr;
use super::par;

/// Outcome of an iteration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KrylovReport {
    /// Iterations taken (products with the matrix); each applies the
    /// preconditioner once, and one more is applied at the start.
    pub iterations: usize,
    /// Residual norm over the right-hand side's (for MINRES, in the norm of
    /// the preconditioner's inverse).
    pub relative_residual: f64,
    /// The iteration met a direction of non-positive curvature, or a
    /// preconditioner that is not positive, and stopped there.
    pub truncated: bool,
    /// It stopped because the preconditioner was not positive (`rᵀ M⁻¹ r ≤ 0`),
    /// which says nothing about the matrix.
    pub preconditioner_failed: bool,
    /// The tolerance was met.
    pub converged: bool,
}

/// Solves `A x = b` by conjugate gradients with the symmetric positive
/// definite preconditioner `precondition` (`z ← M⁻¹ r`), to a residual of
/// `tolerance` times that of `b` in the Euclidean norm.
///
/// A direction of non-positive curvature stops the iteration with what it
/// has, which is a direction downhill for the quadratic whose Hessian is
/// `A`; on the first iteration that is the preconditioned steepest-descent
/// direction (Steihaug 1983, `steihaug-1983`), as
/// [`crate::tissue::sparse::conjugate_gradient`] does.
pub fn conjugate_gradient(
    a: &Csr,
    b: &[f64],
    precondition: &dyn Fn(&[f64], &mut [f64]),
    tolerance: f64,
    max_iterations: usize,
) -> (Vec<f64>, KrylovReport) {
    let n = b.len();
    let mut x = vec![0.0; n];
    let mut report = KrylovReport {
        iterations: 0,
        relative_residual: 1.0,
        truncated: false,
        preconditioner_failed: false,
        converged: false,
    };
    let b_norm = par::dot(b, b).sqrt();
    if b_norm == 0.0 {
        report.relative_residual = 0.0;
        report.converged = true;
        return (x, report);
    }
    let mut r = b.to_vec();
    let mut z = vec![0.0; n];
    precondition(&r, &mut z);
    let mut rz = par::dot(&r, &z);
    if rz.is_nan() || rz <= 0.0 {
        // Not a positive preconditioner here: steepest descent.
        report.truncated = true;
        report.preconditioner_failed = true;
        return (r, report);
    }
    let mut p = z.clone();
    let mut ap = vec![0.0; n];
    for iteration in 0..max_iterations {
        a.multiply_into(&p, &mut ap);
        let curvature = par::dot(&p, &ap);
        if curvature.is_nan() || curvature <= 0.0 {
            if iteration == 0 {
                x = p;
            }
            report.truncated = true;
            return (x, report);
        }
        let alpha = rz / curvature;
        par::axpy(alpha, &p, &mut x);
        par::axpy(-alpha, &ap, &mut r);
        report.iterations = iteration + 1;
        report.relative_residual = par::dot(&r, &r).sqrt() / b_norm;
        if report.relative_residual <= tolerance {
            report.converged = true;
            return (x, report);
        }
        precondition(&r, &mut z);
        let next = par::dot(&r, &z);
        if next.is_nan() || next <= 0.0 {
            report.truncated = true;
            report.preconditioner_failed = true;
            return (x, report);
        }
        let beta = next / rz;
        rz = next;
        par::fill_chunks(&mut p, |first, piece| {
            for (offset, value) in piece.iter_mut().enumerate() {
                *value = z[first + offset] + beta * *value;
            }
        });
    }
    (x, report)
}

/// The cycle `precondition` repeated as a stationary iteration
/// `x ← x + M⁻¹ (b − A x)` from `x = 0`: the relative residual after each
/// of `cycles` cycles. Their ratio from one cycle to the next settles to
/// the multigrid's rate of convergence.
pub fn stationary(
    a: &Csr,
    b: &[f64],
    precondition: &dyn Fn(&[f64], &mut [f64]),
    cycles: usize,
) -> Vec<f64> {
    let n = b.len();
    let b_norm = par::dot(b, b).sqrt().max(f64::MIN_POSITIVE);
    let mut x = vec![0.0; n];
    let mut r = b.to_vec();
    let mut z = vec![0.0; n];
    let mut ax = vec![0.0; n];
    let mut history = Vec::with_capacity(cycles);
    for _ in 0..cycles {
        precondition(&r, &mut z);
        par::axpy(1.0, &z, &mut x);
        a.multiply_into(&x, &mut ax);
        for ((value, rhs), product) in r.iter_mut().zip(b).zip(&ax) {
            *value = rhs - product;
        }
        history.push(par::dot(&r, &r).sqrt() / b_norm);
    }
    history
}

/// Solves the symmetric (possibly indefinite) system `A x = b`, given as the
/// product `multiply` (`y ← A x`), by MINRES with the symmetric positive
/// definite preconditioner `precondition` (Paige & Saunders 1975,
/// `paige-saunders-1975`; the preconditioned form of Elman, Silvester &
/// Wathen 2014, `elman-silvester-wathen-2014`, algorithm 4.1). It stops
/// when the residual in the norm of `M⁻¹` has fallen by `tolerance`.
pub fn minres(
    multiply: &dyn Fn(&[f64], &mut [f64]),
    b: &[f64],
    precondition: &dyn Fn(&[f64], &mut [f64]),
    tolerance: f64,
    max_iterations: usize,
) -> (Vec<f64>, KrylovReport) {
    let n = b.len();
    let mut x = vec![0.0; n];
    let mut report = KrylovReport {
        iterations: 0,
        relative_residual: 1.0,
        truncated: false,
        preconditioner_failed: false,
        converged: false,
    };
    let mut v_old = vec![0.0; n];
    let mut v = b.to_vec();
    let mut z = vec![0.0; n];
    precondition(&v, &mut z);
    let gamma_first = par::dot(&z, &v);
    if gamma_first.is_nan() || gamma_first < 0.0 {
        report.truncated = true;
        return (x, report);
    }
    let gamma_first = gamma_first.sqrt();
    if gamma_first == 0.0 {
        report.relative_residual = 0.0;
        report.converged = true;
        return (x, report);
    }
    let (mut gamma_old, mut gamma) = (1.0, gamma_first);
    let mut eta = gamma_first;
    let (mut s_old, mut s) = (0.0, 0.0);
    let (mut c_old, mut c) = (1.0, 1.0);
    let mut w_old = vec![0.0; n];
    let mut w = vec![0.0; n];
    let mut az = vec![0.0; n];
    let mut z_next = vec![0.0; n];
    for iteration in 0..max_iterations {
        for value in &mut z {
            *value /= gamma;
        }
        multiply(&z, &mut az);
        let delta = par::dot(&az, &z);
        // v_next = A z − (δ/γ) v − (γ/γ_old) v_old, kept in v_old.
        let (a1, a2) = (delta / gamma, gamma / gamma_old);
        for ((next, current), product) in v_old.iter_mut().zip(&v).zip(&az) {
            *next = product - a1 * current - a2 * *next;
        }
        std::mem::swap(&mut v_old, &mut v);
        precondition(&v, &mut z_next);
        let gamma_next = par::dot(&z_next, &v);
        if gamma_next.is_nan() || gamma_next < 0.0 {
            report.truncated = true;
            return (x, report);
        }
        let gamma_next = gamma_next.sqrt();
        let alpha0 = c * delta - c_old * s * gamma;
        let alpha1 = (alpha0 * alpha0 + gamma_next * gamma_next).sqrt();
        let alpha2 = s * delta + c_old * c * gamma;
        let alpha3 = s_old * gamma;
        let (c_next, s_next) = (alpha0 / alpha1, gamma_next / alpha1);
        // w_next = (z − α3 w_old − α2 w)/α1, kept in w_old.
        for ((next, current), zi) in w_old.iter_mut().zip(&w).zip(&z) {
            *next = (zi - alpha3 * *next - alpha2 * current) / alpha1;
        }
        std::mem::swap(&mut w_old, &mut w);
        par::axpy(c_next * eta, &w, &mut x);
        eta *= -s_next;
        report.iterations = iteration + 1;
        report.relative_residual = eta.abs() / gamma_first;
        (gamma_old, gamma) = (gamma, gamma_next);
        (c_old, c) = (c, c_next);
        (s_old, s) = (s, s_next);
        std::mem::swap(&mut z, &mut z_next);
        if report.relative_residual <= tolerance || gamma == 0.0 {
            report.converged = true;
            return (x, report);
        }
    }
    (x, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-dimensional Laplacian with `n` unknowns (fixed ends).
    fn laplacian(n: usize) -> Csr {
        let rows = (0..n)
            .map(|i| {
                let mut row = Vec::new();
                if i > 0 {
                    row.push((i - 1, -1.0));
                }
                row.push((i, 2.0));
                if i + 1 < n {
                    row.push((i + 1, -1.0));
                }
                row
            })
            .collect();
        Csr::from_rows(n, rows)
    }

    #[test]
    fn conjugate_gradients_and_minres_solve_a_laplacian() {
        let a = laplacian(50);
        let truth: Vec<f64> = (0..50).map(|i| (i as f64 * 0.3).sin()).collect();
        let b = a.multiply(&truth);
        let identity = |r: &[f64], z: &mut [f64]| z.copy_from_slice(r);
        let (x, report) = conjugate_gradient(&a, &b, &identity, 1e-12, 200);
        assert!(report.converged && !report.truncated);
        let multiply = |x: &[f64], y: &mut [f64]| a.multiply_into(x, y);
        let (y, minres_report) = minres(&multiply, &b, &identity, 1e-12, 200);
        assert!(minres_report.converged);
        for ((p, q), t) in x.iter().zip(&y).zip(&truth) {
            assert!((p - t).abs() < 1e-8 && (q - t).abs() < 1e-8);
        }
    }

    #[test]
    fn minres_solves_a_symmetric_indefinite_system() {
        // A saddle point: [[2, 0, 1], [0, 3, 1], [1, 1, -0.5]].
        let a = Csr::from_rows(
            3,
            vec![
                vec![(0, 2.0), (2, 1.0)],
                vec![(1, 3.0), (2, 1.0)],
                vec![(0, 1.0), (1, 1.0), (2, -0.5)],
            ],
        );
        let truth = [1.0, -2.0, 0.5];
        let b = a.multiply(&truth);
        let multiply = |x: &[f64], y: &mut [f64]| a.multiply_into(x, y);
        let identity = |r: &[f64], z: &mut [f64]| z.copy_from_slice(r);
        let (x, report) = minres(&multiply, &b, &identity, 1e-13, 20);
        assert!(report.converged);
        for (p, t) in x.iter().zip(&truth) {
            assert!((p - t).abs() < 1e-10, "{p} {t}");
        }
    }

    #[test]
    fn negative_curvature_truncates_conjugate_gradients_downhill() {
        let a = Csr::from_rows(2, vec![vec![(0, -2.0)], vec![(1, 1.0)]]);
        let b = [1.0, 0.0];
        let identity = |r: &[f64], z: &mut [f64]| z.copy_from_slice(r);
        let (x, report) = conjugate_gradient(&a, &b, &identity, 1e-12, 10);
        assert!(report.truncated);
        assert!(x[0] * b[0] > 0.0);
    }
}
