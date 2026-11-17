//! The multigrid on problems with known solutions: a Laplacian, linear
//! elasticity of a block, and the mixed form of a nearly incompressible
//! block.

use nalgebra::Vector3;

use super::csr::Csr;
use super::hierarchy::{Hierarchy, MultigridOptions};
use super::krylov;
use super::mixed::MixedSystem;
use super::{solve, stiffness_hierarchy};
use crate::tissue::solid::{Material, Solid};
use crate::tissue::sparse::{BlockMatrix, Held};

/// The seven-point Laplacian on an `n³` grid of interior points of the
/// unit cube, held at zero on its boundary (scaled by h², which changes
/// nothing).
fn laplacian(n: usize) -> Csr {
    let index = |i: usize, j: usize, k: usize| i + n * (j + n * k);
    let mut rows = Vec::with_capacity(n * n * n);
    for k in 0..n {
        for j in 0..n {
            for i in 0..n {
                let mut row = Vec::new();
                if k > 0 {
                    row.push((index(i, j, k - 1), -1.0));
                }
                if j > 0 {
                    row.push((index(i, j - 1, k), -1.0));
                }
                if i > 0 {
                    row.push((index(i - 1, j, k), -1.0));
                }
                row.push((index(i, j, k), 6.0));
                if i + 1 < n {
                    row.push((index(i + 1, j, k), -1.0));
                }
                if j + 1 < n {
                    row.push((index(i, j + 1, k), -1.0));
                }
                if k + 1 < n {
                    row.push((index(i, j, k + 1), -1.0));
                }
                rows.push(row);
            }
        }
    }
    Csr::from_rows(n * n * n, rows)
}

fn poisson_hierarchy(n: usize) -> (Csr, Hierarchy) {
    let a = laplacian(n);
    let size = a.rows();
    let Ok(hierarchy) = Hierarchy::new(
        a.clone(),
        (0..=size).collect(),
        vec![1.0; size],
        1,
        &MultigridOptions::default(),
    ) else {
        panic!("the Laplacian is positive definite");
    };
    (a, hierarchy)
}

/// Rate of the cycle as a stationary iteration: the residual's mean
/// reduction per cycle over cycles 5 to 15, after the start has settled.
fn rate(history: &[f64]) -> f64 {
    (history[14] / history[4]).powf(0.1)
}

#[test]
fn the_cycle_converges_on_a_laplacian_at_a_rate_that_does_not_grow_with_refinement() {
    let mut rates = Vec::new();
    for n in [12, 24] {
        let (a, hierarchy) = poisson_hierarchy(n);
        let truth: Vec<f64> = (0..a.rows())
            .map(|i| ((i * 7919) % 101) as f64 / 101.0)
            .collect();
        let b = a.multiply(&truth);
        let precondition = |r: &[f64], z: &mut [f64]| hierarchy.apply(r, z);
        let history = krylov::stationary(&a, &b, &precondition, 15);
        rates.push(rate(&history));
        let (x, report) = krylov::conjugate_gradient(&a, &b, &precondition, 1e-10, 100);
        assert!(report.converged, "{report:?}");
        assert!(
            report.iterations <= 20,
            "{n}: {} iterations",
            report.iterations
        );
        let error = x
            .iter()
            .zip(&truth)
            .map(|(p, q)| (p - q).abs())
            .fold(0.0, f64::max);
        assert!(error < 1e-7, "{error}");
    }
    // A rate well below one, much the same on both grids.
    assert!(rates.iter().all(|&r| r < 0.5), "{rates:?}");
    assert!((rates[1] - rates[0]).abs() < 0.15, "{rates:?}");
}

/// A block of `divisions` bricks of 8 mm with a neo-Hookean material of
/// Poisson's ratio `nu` (shear modulus 5.23 kPa, the arm's muscle's), held
/// on its face `z = 0`, and its exact stiffness at the reference shape.
fn elastic_block(divisions: [usize; 3], nu: f64) -> (Solid, BlockMatrix, Vec<Held>) {
    let shear = 5230.0;
    let bulk = 2.0 * shear * (1.0 + nu) / (3.0 * (1.0 - 2.0 * nu));
    let h = 0.008;
    let size = Vector3::new(
        divisions[0] as f64 * h,
        divisions[1] as f64 * h,
        divisions[2] as f64 * h,
    );
    let material = Material {
        shear_modulus: shear,
        bulk_modulus: bulk,
        fibre_law: None,
    };
    let Ok(solid) = Solid::block(Vector3::zeros(), size, divisions, material, Vector3::z()) else {
        panic!("a valid block");
    };
    let mut k = solid.stiffness_pattern();
    if solid
        .assemble(solid.reference(), &[], Some(&mut k))
        .is_err()
    {
        panic!("the reference shape evaluates");
    }
    let held: Vec<Held> = solid.reference().iter().map(|p| [p.z < 1e-9; 3]).collect();
    (solid, k, held)
}

/// A smooth displacement, zero where the block is held.
fn smooth_field(points: &[Vector3<f64>]) -> Vec<Vector3<f64>> {
    points
        .iter()
        .map(|p| {
            let s = p.z * 10.0;
            Vector3::new(s * (p.y * 30.0).sin(), s * s, -s * (p.x * 20.0).cos())
        })
        .collect()
}

#[test]
fn linear_elasticity_recovers_a_known_displacement() {
    let (solid, k, held) = elastic_block([4, 4, 10], 0.3);
    let truth = smooth_field(solid.reference());
    let rhs = k.multiply(&truth);
    let Ok(hierarchy) =
        stiffness_hierarchy(&k, &held, solid.reference(), &MultigridOptions::default())
    else {
        panic!("the stiffness is positive definite with one face held");
    };
    let (found, report) = solve(&hierarchy, &rhs, &held, 1e-11, 200);
    assert!(report.converged && !report.truncated, "{report:?}");
    assert!(report.iterations <= 40, "{} iterations", report.iterations);
    let (mut error, mut size) = (0.0_f64, 0.0_f64);
    for (f, t) in found.iter().zip(&truth) {
        error = error.max((f - t).norm());
        size = size.max(t.norm());
    }
    assert!(error < 1e-7 * size, "{error} of {size}");
    // Held coordinates stay at zero.
    for (f, flags) in found.iter().zip(&held) {
        if flags[0] {
            assert_eq!(f.norm(), 0.0);
        }
    }
}

#[test]
fn the_mixed_split_is_the_condensed_stiffness_and_solves_a_nearly_incompressible_block() {
    let (solid, k, held) = elastic_block([4, 4, 10], 0.4999);
    let Ok(mixed) = MixedSystem::for_solid(&solid, solid.reference(), &[], &held, 1e-3) else {
        panic!("the split is made");
    };
    // K u is A' u + Bᵀ C₁ B u.
    let probe = smooth_field(solid.reference());
    let Ok(hierarchy) = stiffness_hierarchy(
        &mixed.displacement,
        &held,
        solid.reference(),
        &MultigridOptions::default(),
    ) else {
        panic!("the displacement block is positive definite");
    };
    let Some(a) = hierarchy.matrix() else {
        panic!("a matrix");
    };
    let flat = super::flatten(&probe, &held);
    let split = mixed.condensed_multiply(a, &flat);
    let whole = super::flatten(&k.multiply(&probe), &held);
    let scale = whole.iter().map(|v| v.abs()).fold(0.0, f64::max);
    for (p, q) in split.iter().zip(&whole) {
        assert!((p - q).abs() < 1e-9 * scale, "{p} {q}");
    }
    let rhs = k.multiply(&probe);
    let (found, report, residual) = mixed.solve_with(&hierarchy, &rhs, 1e-10, 500);
    assert!(report.converged, "{report:?}");
    assert!(residual < 1e-6, "{residual}");
    let (mut error, mut size) = (0.0_f64, 0.0_f64);
    for (f, t) in found.iter().zip(&probe) {
        error = error.max((f - t).norm());
        size = size.max(t.norm());
    }
    assert!(error < 1e-5 * size, "{error} of {size}");
}

/// A block of the arm's fibre-reinforced muscle, 3 × 3 × 8 bricks of
/// 8 mm, its fibres along z at activation 0.5, held at `z = 0` and with its
/// top face pressed down by 4 % and moved sideways by 2 mm.
fn pressed_block() -> (Solid, Vec<Vector3<f64>>, Vec<Held>) {
    use crate::tissue::fibre::MuscleFibre;
    let divisions = [3, 3, 8];
    let h = 0.008;
    let material = Material {
        shear_modulus: 5230.0,
        bulk_modulus: 1e8,
        fibre_law: Some(Box::new(MuscleFibre {
            peak_stress: 5.08e5,
            reference_norm_length: 0.85,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        })),
    };
    let size = Vector3::new(3.0 * h, 3.0 * h, 8.0 * h);
    let Ok(solid) = Solid::block(Vector3::zeros(), size, divisions, material, Vector3::z()) else {
        panic!("a valid block");
    };
    let top = size.z;
    let mut x = solid.reference().to_vec();
    let mut held = vec![[false; 3]; x.len()];
    for (p, flags) in x.iter_mut().zip(held.iter_mut()) {
        if p.z < 1e-9 {
            *flags = [true; 3];
        } else if (p.z - top).abs() < 1e-9 {
            *flags = [true; 3];
            p.z -= 0.04 * top;
            p.x += 0.002;
        }
    }
    (solid, x, held)
}

#[test]
fn newton_with_the_multigrid_reaches_the_direct_balance_and_the_shadow_changes_nothing() {
    use crate::tissue::newton::{minimise_with, Factorisation, LinearSolver, PathOptions};
    use crate::tissue::solid::NewtonOptions;
    use crate::tissue::system::System;
    let (solid, start, held) = pressed_block();
    let activations = [0.5];
    let mut system = System::new();
    system.add_body(&solid, &activations, None);
    let loads = vec![Vector3::zeros(); start.len()];
    let options = NewtonOptions {
        force_tolerance: 1e-7,
        max_iterations: 60,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    };
    let run = |solver: LinearSolver| {
        let mut x = start.clone();
        let path = PathOptions {
            linear_solver: solver,
            ..PathOptions::default()
        };
        let report = minimise_with(
            &system,
            &mut x,
            &held,
            &loads,
            &options,
            &path,
            &mut Factorisation::default(),
        );
        match report {
            Ok(report) => (x, report),
            Err(error) => panic!("{solver:?}: {error}"),
        }
    };
    let (direct, direct_report) = run(LinearSolver::Direct);
    let (iterative, iterative_report) = run(LinearSolver::Multigrid);
    let (shadowed, shadow_report) = run(LinearSolver::MultigridShadow);
    assert!(
        direct_report.converged && iterative_report.converged,
        "{direct_report:?} {iterative_report:?}"
    );
    // The same balance, to what the force tolerance allows.
    let largest = direct
        .iter()
        .zip(&iterative)
        .map(|(a, b)| (a - b).norm())
        .fold(0.0, f64::max);
    assert!(largest < 1e-7, "{largest} m apart");
    // The shadow mode is the direct search, bit for bit.
    assert_eq!(shadow_report.iterations, direct_report.iterations);
    for (a, b) in shadowed.iter().zip(&direct) {
        for axis in 0..3 {
            assert_eq!(a[axis].to_bits(), b[axis].to_bits());
        }
    }
    let records = super::record::take();
    assert!(records.iter().any(|r| r.direct_seconds.is_some()));
}

#[cfg(feature = "parallel")]
#[test]
fn the_multigrid_gives_the_same_bits_on_one_thread_and_on_several() {
    // The setup and the solve on a pool of one thread and on one of five
    // give the same answer to the last bit (`par.rs`).
    let (solid, k, held) = elastic_block([4, 4, 12], 0.45);
    let rhs = k.multiply(&smooth_field(solid.reference()));
    let run = |threads: usize| {
        let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(threads).build() else {
            panic!("a pool");
        };
        pool.install(|| {
            let Ok(hierarchy) =
                stiffness_hierarchy(&k, &held, solid.reference(), &MultigridOptions::default())
            else {
                panic!("positive definite");
            };
            solve(&hierarchy, &rhs, &held, 1e-10, 200)
        })
    };
    let (one, one_report) = run(1);
    let (five, five_report) = run(5);
    assert_eq!(one_report, five_report);
    for (a, b) in one.iter().zip(&five) {
        for axis in 0..3 {
            assert_eq!(a[axis].to_bits(), b[axis].to_bits());
        }
    }
}
