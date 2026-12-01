//! The GPU factorisation against known answers, on small matrices. Run with
//! the `cuda` feature on a machine with an NVIDIA GPU and cuDSS
//! (`tools/cuda/install.sh`); elsewhere each test prints why it did not run
//! and passes, so that the workspace's tests pass on machines without a GPU
//! (CI).

#![allow(clippy::indexing_slicing)]

use biomech_cuda::{CudaError, LowerPattern, SparseCholesky};

/// The device, or `None` (with the reason printed) where there is none.
fn device() -> Option<&'static biomech_cuda::Device> {
    match biomech_cuda::device() {
        Ok(device) => Some(device),
        Err(error) => {
            eprintln!("skipped: {error}");
            None
        }
    }
}

/// The 1-D Laplacian of `n` unknowns with `shift` on the diagonal, as a
/// lower triangle in compressed columns: (2 + shift) on the diagonal, −1
/// below it.
fn laplacian(n: usize, shift: f64) -> (Vec<usize>, Vec<usize>, Vec<f64>) {
    let mut starts = vec![0];
    let mut rows = Vec::new();
    let mut values = Vec::new();
    for j in 0..n {
        rows.push(j);
        values.push(2.0 + shift);
        if j + 1 < n {
            rows.push(j + 1);
            values.push(-1.0);
        }
        starts.push(rows.len());
    }
    (starts, rows, values)
}

fn multiply(starts: &[usize], rows: &[usize], values: &[f64], x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; x.len()];
    for j in 0..x.len() {
        for k in starts[j]..starts[j + 1] {
            let i = rows[k];
            y[i] += values[k] * x[j];
            if i != j {
                y[j] += values[k] * x[i];
            }
        }
    }
    y
}

#[test]
fn a_positive_definite_system_is_solved_to_rounding() -> Result<(), CudaError> {
    let Some(device) = device() else {
        return Ok(());
    };
    let n = 500;
    let (starts, rows, values) = laplacian(n, 0.01);
    let pattern = LowerPattern {
        n,
        column_start: &starts,
        row_index: &rows,
    };
    let solver = SparseCholesky::analyse(device, pattern, None)?;
    let Some(factor) = solver.factorise(&values)? else {
        panic!("the shifted Laplacian is positive definite");
    };
    let rhs: Vec<f64> = (0..n).map(|i| (i as f64 * 0.37).sin()).collect();
    let x = factor.solve(&rhs)?;
    let residual = multiply(&starts, &rows, &values, &x);
    let error = residual
        .iter()
        .zip(&rhs)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max);
    assert!(error < 1e-12, "largest residual {error}");
    Ok(())
}

#[test]
fn a_matrix_that_is_not_positive_definite_is_reported() -> Result<(), CudaError> {
    let Some(device) = device() else {
        return Ok(());
    };
    let n = 200;
    // A shift of −0.01 makes the smallest eigenvalue of the Laplacian,
    // 2 − 2 cos(π/(n+1)) ≈ 2.4e-4, negative.
    let (starts, rows, values) = laplacian(n, -0.01);
    let pattern = LowerPattern {
        n,
        column_start: &starts,
        row_index: &rows,
    };
    let solver = SparseCholesky::analyse(device, pattern, None)?;
    assert!(solver.factorise(&values)?.is_none());
    // The same pattern, shifted back to positive definite, factorises.
    let (_, _, positive) = laplacian(n, 0.01);
    assert!(solver.factorise(&positive)?.is_some());
    Ok(())
}

#[test]
fn a_kept_factor_survives_later_factorisations() -> Result<(), CudaError> {
    let Some(device) = device() else {
        return Ok(());
    };
    let n = 300;
    let (starts, rows, first) = laplacian(n, 1.0);
    let (_, _, second) = laplacian(n, 3.0);
    let (_, _, indefinite) = laplacian(n, -0.5);
    let pattern = LowerPattern {
        n,
        column_start: &starts,
        row_index: &rows,
    };
    let solver = SparseCholesky::analyse(device, pattern, None)?;
    let rhs: Vec<f64> = (0..n).map(|i| 1.0 + i as f64 * 1e-3).collect();
    let Some(kept) = solver.factorise(&first)? else {
        panic!("positive definite");
    };
    let before = kept.solve(&rhs)?;
    // A failed and a successful factorisation while `kept` lives.
    assert!(solver.factorise(&indefinite)?.is_none());
    let Some(other) = solver.factorise(&second)? else {
        panic!("positive definite");
    };
    let after = kept.solve(&rhs)?;
    assert_eq!(before, after);
    let residual = multiply(&starts, &rows, &second, &other.solve(&rhs)?);
    for (a, b) in residual.iter().zip(&rhs) {
        assert!((a - b).abs() < 1e-12);
    }
    // Both slots share the first order of elimination.
    assert_eq!(solver.permutation().len(), n);
    Ok(())
}

#[test]
fn a_given_order_is_used_and_checked() -> Result<(), CudaError> {
    let Some(device) = device() else {
        return Ok(());
    };
    let n = 50;
    let (starts, rows, values) = laplacian(n, 0.5);
    let pattern = LowerPattern {
        n,
        column_start: &starts,
        row_index: &rows,
    };
    let reversed: Vec<usize> = (0..n).rev().collect();
    let solver = SparseCholesky::analyse(device, pattern, Some(&reversed))?;
    assert_eq!(solver.permutation(), reversed);
    assert!(solver.factorise(&values)?.is_some());
    let repeated = vec![0; n];
    assert!(matches!(
        SparseCholesky::analyse(device, pattern, Some(&repeated)),
        Err(CudaError::InvalidPattern(_))
    ));
    Ok(())
}

/// A shift formed on the device ([`SparseCholesky::factorise_shifted`])
/// gives the factor of the same shift formed on the host, bit for bit, and
/// the same verdict on positive definiteness, try after try.
#[test]
fn a_shift_on_the_device_is_the_shift_on_the_host() -> Result<(), CudaError> {
    let Some(device) = device() else {
        return Ok(());
    };
    let n = 300;
    let (starts, rows, values) = laplacian(n, -0.02);
    let pattern = LowerPattern {
        n,
        column_start: &starts,
        row_index: &rows,
    };
    let solver = SparseCholesky::analyse(device, pattern, None)?;
    // Uneven weights on every diagonal entry, as a lumped-mass metric.
    let positions: Vec<u32> = (0..n).map(|j| starts[j] as u32).collect();
    let weights: Vec<f64> = (0..n).map(|j| 0.5 + (j % 7) as f64 * 0.1).collect();
    let base = solver.shift_base(&values, &positions, &weights)?;
    let rhs: Vec<f64> = (0..n).map(|i| ((i * 13) % 11) as f64 - 5.0).collect();
    for size in [1e-3, 0.03, 0.3] {
        let mut shifted = values.clone();
        for (&place, &weight) in positions.iter().zip(&weights) {
            let amount = size * weight;
            shifted[place as usize] += amount;
        }
        let on_host = solver.factorise(&shifted)?;
        let on_device = solver.factorise_shifted(&base, size)?;
        assert_eq!(
            on_host.is_some(),
            on_device.is_some(),
            "verdicts differ at {size}"
        );
        if let (Some(host), Some(gpu)) = (on_host, on_device) {
            let (a, b) = (host.solve(&rhs)?, gpu.solve(&rhs)?);
            assert!(a.iter().zip(&b).all(|(p, q)| p.to_bits() == q.to_bits()));
        }
    }
    // A position named twice is refused.
    assert!(solver.shift_base(&values, &[0, 0], &[1.0, 1.0]).is_err());
    Ok(())
}

/// Lane GPU3: a factor in single precision, its solve refined in double,
/// solves as well as the factor in double: the free-ended chain of 400
/// unknowns with a shift of 0.05 (κ ≈ 80), 10⁻⁶ (κ ≈ 4 × 10⁶, `κ u₃₂` ≈
/// 0.25: nine steps) and 10⁻⁸ (κ ≈ 4 × 10⁸, beyond `1 / u₃₂`: the factor in
/// single precision fails, or its solve falls back on the factor in
/// double).
#[test]
fn a_single_factor_refined_in_double_solves_as_the_double_one() -> Result<(), CudaError> {
    let Some(device) = device() else {
        return Ok(());
    };
    let n = 400;
    for shift in [0.05, 1e-6, 1e-8] {
        // The chain with free ends (singular) plus `shift` on its diagonal:
        // its smallest eigenvalue is `shift`.
        let (starts, rows, mut values) = laplacian(n, shift);
        values[starts[0]] = 1.0 + shift;
        values[starts[n - 1]] = 1.0 + shift;
        let pattern = LowerPattern {
            n,
            column_start: &starts,
            row_index: &rows,
        };
        let rhs: Vec<f64> = (0..n).map(|i| (i as f64 * 0.37).sin()).collect();
        let residual_of = |x: &[f64]| {
            multiply(&starts, &rows, &values, x)
                .iter()
                .zip(&rhs)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max)
        };
        let double = SparseCholesky::analyse(device, pattern, None)?;
        let single = SparseCholesky::analyse_in(
            device,
            pattern,
            Some(&double.permutation()),
            biomech_cuda::Precision::Single,
        )?;
        let Some(by_double) = double.factorise(&values)? else {
            panic!("the shifted chain is positive definite");
        };
        let Some(by_single) = single.factorise(&values)? else {
            // Single precision may find a pivot that is not positive where
            // double does not, beyond `κ u₃₂ ≈ 1`; reported, not hidden.
            println!("shift {shift}: not positive definite in single precision");
            assert!(
                shift < 1e-6,
                "a well-conditioned chain fails in single precision"
            );
            continue;
        };
        let exact = by_double.solve(&rhs)?;
        let refined = by_single.solve(&rhs)?;
        let size = exact.iter().fold(0.0_f64, |high, v| high.max(v.abs()));
        let apart = exact
            .iter()
            .zip(&refined)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(
            apart <= 1e-9 * size,
            "shift {shift}: {apart} apart of {size}"
        );
        assert!(
            residual_of(&refined) <= 10.0 * residual_of(&exact).max(1e-14),
            "shift {shift}: residual {} against {}",
            residual_of(&refined),
            residual_of(&exact)
        );
        println!("shift {shift}: {:?}", biomech_cuda::mixed_counts());
    }
    Ok(())
}
