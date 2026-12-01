//! Estimates of the condition number of the matrices the direct solver
//! factorises (lane GPU3), for the question whether a factor in single
//! precision could serve: `KENOMA_CONDITION=n` estimates every `n`-th
//! matrix factorised on the CPU and prints one line for it. Off by
//! default; it never changes a result.
//!
//! The 2-norm condition number `κ = λ_max / λ_min` of a symmetric positive
//! definite `K` is estimated by Lanczos's method: [`STEPS`] steps on `K`
//! for `λ_max`, and as many on `K⁻¹` (solves with the factor just made)
//! for `1 / λ_min`. The Ritz values of a Krylov space lie inside the
//! spectrum and converge first at its ends, so both estimates are from
//! inside: the estimate of `κ` is a lower bound, close for the extreme
//! eigenvalues that separate from the rest. The same is done for the
//! matrix with its diagonal scaled to one (`D^-½ K D^-½`), the condition
//! that bounds a factorisation's relative error when the diagonal varies
//! by orders of magnitude.

use std::sync::atomic::{AtomicU64, Ordering};

use faer::sparse::SparseColMat;
use faer::Mat;
use nalgebra::{DMatrix, SymmetricEigen};

/// The variable that asks for the estimates, and how often.
pub(super) const VARIABLE: &str = "KENOMA_CONDITION";

/// Lanczos steps for each extreme eigenvalue.
const STEPS: usize = 60;

/// Every how many factorisations an estimate is made (0: never).
fn every() -> u64 {
    static EVERY: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *EVERY.get_or_init(|| {
        std::env::var(VARIABLE)
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(0)
    })
}

/// Whether this factorisation is one to estimate.
pub(super) fn wanted() -> bool {
    let every = every();
    if every == 0 {
        return false;
    }
    static SEEN: AtomicU64 = AtomicU64::new(0);
    SEEN.fetch_add(1, Ordering::Relaxed).is_multiple_of(every)
}

/// `y = K x` for `K` given by its lower triangle in compressed columns.
fn product(lower: &SparseColMat<usize, f64>, x: &[f64]) -> Vec<f64> {
    let n = x.len();
    let mut y = vec![0.0; n];
    let symbolic = lower.symbolic();
    let (starts, rows, values) = (symbolic.col_ptr(), symbolic.row_idx(), lower.val());
    for column in 0..n {
        for place in starts[column]..starts[column + 1] {
            let (row, value) = (rows[place], values[place]);
            y[row] += value * x[column];
            if row != column {
                y[column] += value * x[row];
            }
        }
    }
    y
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(p, q)| p * q).sum()
}

/// The largest eigenvalue of the symmetric operator `apply` on vectors of
/// length `n`, estimated by [`STEPS`] Lanczos steps with full
/// reorthogonalisation from a fixed start.
fn largest(n: usize, apply: &mut dyn FnMut(&[f64]) -> Vec<f64>) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let steps = STEPS.min(n);
    // A fixed start with every component non-zero.
    let mut q: Vec<f64> = (0..n)
        .map(|i| 1.0 + 0.5 * ((i as f64) * 0.618_033_988_75).fract())
        .collect();
    let norm = dot(&q, &q).sqrt();
    q.iter_mut().for_each(|v| *v /= norm);
    let mut basis: Vec<Vec<f64>> = vec![q];
    let mut alpha = Vec::new();
    let mut beta: Vec<f64> = Vec::new();
    for k in 0..steps {
        let mut w = apply(&basis[k]);
        let a = dot(&w, &basis[k]);
        alpha.push(a);
        // Full reorthogonalisation, twice.
        for _ in 0..2 {
            for v in &basis {
                let c = dot(&w, v);
                w.iter_mut().zip(v).for_each(|(x, y)| *x -= c * y);
            }
        }
        let b = dot(&w, &w).sqrt();
        // A vanishing or non-finite next vector ends the space.
        if k + 1 == steps || b <= 1e-300 || !b.is_finite() {
            break;
        }
        beta.push(b);
        basis.push(w.iter().map(|x| x / b).collect());
    }
    let m = alpha.len();
    let tridiagonal = DMatrix::from_fn(m, m, |i, j| {
        if i == j {
            alpha[i]
        } else if i + 1 == j {
            beta[i]
        } else if j + 1 == i {
            beta[j]
        } else {
            0.0
        }
    });
    SymmetricEigen::new(tridiagonal)
        .eigenvalues
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max)
}

/// Estimates and prints the condition of the matrix whose `lower` triangle
/// was just factorised; `solve` solves with its factor in place.
pub(super) fn report(lower: &SparseColMat<usize, f64>, solve: &dyn Fn(&mut Mat<f64>)) {
    let n = lower.ncols();
    let solve_vector = |x: &[f64]| -> Vec<f64> {
        let mut column = Mat::<f64>::zeros(n, 1);
        for (i, v) in x.iter().enumerate() {
            column[(i, 0)] = *v;
        }
        solve(&mut column);
        (0..n).map(|i| column[(i, 0)]).collect()
    };
    let lambda_max = largest(n, &mut |x| product(lower, x));
    let inverse_max = largest(n, &mut |x| solve_vector(x));
    // The diagonal, for the scaled matrix.
    let mut diagonal = vec![0.0; n];
    {
        let symbolic = lower.symbolic();
        let (starts, rows, values) = (symbolic.col_ptr(), symbolic.row_idx(), lower.val());
        for column in 0..n {
            for place in starts[column]..starts[column + 1] {
                if rows[place] == column {
                    diagonal[column] = values[place];
                }
            }
        }
    }
    let scale: Vec<f64> = diagonal.iter().map(|d| 1.0 / d.abs().sqrt()).collect();
    let scaled_max = largest(n, &mut |x| {
        let inner: Vec<f64> = x.iter().zip(&scale).map(|(v, s)| v * s).collect();
        product(lower, &inner)
            .iter()
            .zip(&scale)
            .map(|(v, s)| v * s)
            .collect()
    });
    let scaled_inverse_max = largest(n, &mut |x| {
        // (D^-½ K D^-½)⁻¹ = D^½ K⁻¹ D^½.
        let inner: Vec<f64> = x.iter().zip(&scale).map(|(v, s)| v / s).collect();
        solve_vector(&inner)
            .iter()
            .zip(&scale)
            .map(|(v, s)| v / s)
            .collect()
    });
    let (smallest_diagonal, largest_diagonal) = diagonal
        .iter()
        .fold((f64::INFINITY, 0.0_f64), |(low, high), d| {
            (low.min(*d), high.max(*d))
        });
    eprintln!(
        "condition: n {n}, entries {}, λ_max {lambda_max:.4e} N/m, λ_min {:.4e} N/m, κ {:.3e}; \
         diagonal {smallest_diagonal:.3e} to {largest_diagonal:.3e}; scaled κ {:.3e}",
        lower.val().len(),
        1.0 / inverse_max,
        lambda_max * inverse_max,
        scaled_max * scaled_inverse_max,
    );
}

#[cfg(test)]
mod tests {
    use faer::sparse::Triplet;

    use super::*;

    #[test]
    fn the_estimate_finds_a_diagonal_matrix_s_condition() {
        // diag(1, 2, ..., 50) scaled by 10⁶ at its end: κ = 5 × 10⁷.
        let n = 50;
        let triplets: Vec<Triplet<usize, usize, f64>> = (0..n)
            .map(|i| {
                let value = if i == n - 1 { 5e7 } else { (i + 1) as f64 };
                Triplet::new(i, i, value)
            })
            .collect();
        let Ok(lower) = SparseColMat::<usize, f64>::try_new_from_triplets(n, n, &triplets) else {
            panic!("the matrix is built");
        };
        let high = largest(n, &mut |x| product(&lower, x));
        assert!((high - 5e7).abs() < 1e-6 * 5e7);
        let low = largest(n, &mut |x| {
            x.iter()
                .enumerate()
                .map(|(i, v)| v / if i == n - 1 { 5e7 } else { (i + 1) as f64 })
                .collect()
        });
        assert!((1.0 / low - 1.0).abs() < 1e-9);
    }
}
