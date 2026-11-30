//! Times the sparse Cholesky factorisation of saved tissue stiffness
//! matrices on the CPU (`faer`, one thread, as `biomech::tissue::direct`)
//! and on the GPU (cuDSS), and compares their solutions.
//!
//! ```text
//! cargo run --release -p biomech_cuda --features cuda --example cholesky_bench -- FILE...
//! ```
//!
//! Each file holds one matrix's lower triangle in compressed columns, as
//! little-endian 64-bit words: `n`, the number of entries, the `n + 1`
//! column starts, the row indices, then the values as doubles.

#![allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::expect_used)]

use std::time::Instant;

use faer::linalg::solvers::Solve;
use faer::sparse::linalg::solvers::{Llt, SymbolicLlt};
use faer::sparse::{SparseColMat, SymbolicSparseColMat};
use faer::{Mat, Side};

fn read(path: &str) -> (usize, Vec<usize>, Vec<usize>, Vec<f64>) {
    let bytes = std::fs::read(path).expect("the file reads");
    let word = |i: usize| u64::from_le_bytes(bytes[8 * i..8 * i + 8].try_into().unwrap());
    let n = word(0) as usize;
    let nnz = word(1) as usize;
    let starts: Vec<usize> = (0..=n).map(|i| word(2 + i) as usize).collect();
    let rows: Vec<usize> = (0..nnz).map(|i| word(3 + n + i) as usize).collect();
    let values: Vec<f64> = (0..nnz)
        .map(|i| f64::from_bits(word(3 + n + nnz + i)))
        .collect();
    (n, starts, rows, values)
}

/// `y = K x` for the symmetric matrix given by its lower triangle.
fn multiply(n: usize, starts: &[usize], rows: &[usize], values: &[f64], x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; n];
    for j in 0..n {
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

fn main() {
    let device = match biomech_cuda::device() {
        Ok(device) => device,
        Err(error) => {
            eprintln!("no GPU: {error}");
            return;
        }
    };
    println!("{}", device.describe());
    for path in std::env::args().skip(1) {
        let (n, starts, rows, values) = read(&path);
        let rhs: Vec<f64> = (0..n)
            .map(|i| ((i * 7919) % 1000) as f64 * 1e-3 - 0.5)
            .collect();
        // CPU, as `direct.rs` does it.
        let structure = SymbolicSparseColMat::new_checked(n, n, starts.clone(), None, rows.clone());
        let matrix = SparseColMat::new(structure.clone(), values.clone());
        let started = Instant::now();
        let symbolic = SymbolicLlt::try_new(structure.as_ref(), Side::Lower).unwrap();
        let cpu_analysis = started.elapsed().as_secs_f64();
        let started = Instant::now();
        let cpu = Llt::try_new_with_symbolic(symbolic, matrix.as_ref(), Side::Lower);
        let cpu_factor = started.elapsed().as_secs_f64();
        let cpu_solution = cpu.as_ref().ok().map(|factor| {
            let mut x = Mat::<f64>::zeros(n, 1);
            for i in 0..n {
                x[(i, 0)] = rhs[i];
            }
            let started = Instant::now();
            factor.solve_in_place(&mut x);
            let seconds = started.elapsed().as_secs_f64();
            ((0..n).map(|i| x[(i, 0)]).collect::<Vec<f64>>(), seconds)
        });
        // GPU.
        let pattern = biomech_cuda::LowerPattern {
            n,
            column_start: &starts,
            row_index: &rows,
        };
        let started = Instant::now();
        let gpu = biomech_cuda::SparseCholesky::analyse(device, pattern, None).unwrap();
        let gpu_analysis = started.elapsed().as_secs_f64();
        let mut gpu_factor_times = Vec::new();
        let mut factor = None;
        for _ in 0..5 {
            let started = Instant::now();
            factor = gpu.factorise(&values).unwrap();
            gpu_factor_times.push(started.elapsed().as_secs_f64());
        }
        let gpu_solution = factor.as_ref().map(|factor| {
            let started = Instant::now();
            let x = factor.solve(&rhs).unwrap();
            (x, started.elapsed().as_secs_f64())
        });
        // Repeatability: the same matrix analysed and factorised again gives
        // the same solution bit for bit; the digest compares processes.
        if let Some((x, _)) = &gpu_solution {
            let again = biomech_cuda::SparseCholesky::analyse(device, pattern, None).unwrap();
            let y = again
                .factorise(&values)
                .unwrap()
                .unwrap()
                .solve(&rhs)
                .unwrap();
            let same = x.iter().zip(&y).all(|(a, b)| a.to_bits() == b.to_bits());
            let digest = x.iter().fold(0u64, |h, v| h.rotate_left(5) ^ v.to_bits());
            println!("repeat in this process bit for bit: {same}; digest {digest:016x}");
        }
        // A second slot, while the first factor is kept.
        let started = Instant::now();
        let second = gpu.factorise(&values).unwrap();
        println!(
            "second slot (analysed in the first's order) and factor: {:.1} ms; kept {}",
            started.elapsed().as_secs_f64() * 1e3,
            second.is_some()
        );
        drop(second);
        // A negated copy is not positive definite: both must say so.
        let negated: Vec<f64> = values.iter().map(|v| -v).collect();
        let gpu_negated = gpu.factorise(&negated).unwrap().is_some();
        let residual = |x: &[f64]| {
            let kx = multiply(n, &starts, &rows, &values, x);
            let r: f64 = kx
                .iter()
                .zip(&rhs)
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f64>()
                .sqrt();
            let b: f64 = rhs.iter().map(|b| b * b).sum::<f64>().sqrt();
            r / b
        };
        // Single precision: the factor's time, whether it agrees on
        // positive definiteness, and how many steps of refinement in double
        // precision (x += K32⁻¹ (b − K x)) bring it to the double factor's
        // residual.
        let single = biomech_cuda::SparseCholesky::analyse_in(
            device,
            pattern,
            Some(&gpu.permutation()),
            biomech_cuda::Precision::Single,
        )
        .unwrap();
        let _ = single.factorise(&values).unwrap();
        let started = Instant::now();
        let single_factor = single.factorise(&values).unwrap();
        let single_time = started.elapsed().as_secs_f64();
        let refinement = single_factor.as_ref().map(|factor| {
            let target: f64 = gpu_solution
                .as_ref()
                .map_or(1e-12, |s| residual(&s.0))
                .max(1e-15);
            let mut x = vec![0.0; n];
            let mut steps = Vec::new();
            for _ in 0..8 {
                let kx = multiply(n, &starts, &rows, &values, &x);
                let r: Vec<f64> = rhs.iter().zip(&kx).map(|(b, k)| b - k).collect();
                let d = factor.solve(&r).unwrap();
                for (xi, di) in x.iter_mut().zip(&d) {
                    *xi += di;
                }
                steps.push(residual(&x));
                if residual(&x) <= 2.0 * target {
                    break;
                }
            }
            steps
        });
        println!(
            "single precision: factor {:.1} ms ({}); refinement residuals {:?}",
            single_time * 1e3,
            if single_factor.is_some() {
                "PD"
            } else {
                "not PD"
            },
            refinement.map(|steps| steps.iter().map(|r| format!("{r:.1e}")).collect::<Vec<_>>())
        );
        println!(
            "{path}: n {n}, entries {}; CPU analysis {:.1} ms, factor {:.1} ms ({}), solve {:.2} ms, \
             residual {:.2e}; GPU analysis {:.1} ms (factor entries {}), factor {:?} ms ({}), solve {:.2} \
             ms, residual {:.2e}; negated factorises: {gpu_negated}; |x_gpu - x_cpu|/|x_cpu| {:.2e}",
            rows.len(),
            cpu_analysis * 1e3,
            cpu_factor * 1e3,
            if cpu.is_ok() { "PD" } else { "not PD" },
            cpu_solution.as_ref().map_or(f64::NAN, |s| s.1 * 1e3),
            cpu_solution.as_ref().map_or(f64::NAN, |s| residual(&s.0)),
            gpu_analysis * 1e3,
            gpu.factor_entries().unwrap_or(-1),
            gpu_factor_times
                .iter()
                .map(|t| (t * 1e4).round() / 10.0)
                .collect::<Vec<_>>(),
            if factor.is_some() { "PD" } else { "not PD" },
            gpu_solution.as_ref().map_or(f64::NAN, |s| s.1 * 1e3),
            gpu_solution.as_ref().map_or(f64::NAN, |s| residual(&s.0)),
            match (&cpu_solution, &gpu_solution) {
                (Some(c), Some(g)) => {
                    let d: f64 = c.0.iter().zip(&g.0).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
                    let s: f64 = c.0.iter().map(|a| a * a).sum::<f64>().sqrt();
                    d / s
                }
                _ => f64::NAN,
            }
        );
    }
}
