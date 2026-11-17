//! The multigrid solver against the direct one on round R12c's block of
//! muscle, 40 × 40 × 200 mm, and its rate of convergence against Poisson's
//! ratio and cell size (`docs/plans/accurate-arm-baseline/reports/
//! p4-multigrid.md`). Ignored measurements; run them optimised:
//!
//! ```text
//! cargo measure -p biomech --test multigrid_cost -- --ignored --nocapture --test-threads 1
//! ```
//!
//! Every timing is paired with counts that do not depend on what else the
//! machine is doing: iterations, cycles, stored entries, operations and
//! bytes. The direct solver and the multigrid are timed one after the other
//! on the same matrix, alternately, best of three each. `MULTIGRID_SIZES`
//! (millimetres, comma-separated) narrows the cell sizes.

#![allow(clippy::indexing_slicing)]

use std::time::Instant;

use biomech::tissue::direct::DirectSolver;
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::multigrid::krylov;
use biomech::tissue::multigrid::mixed::MixedSystem;
use biomech::tissue::multigrid::{self, Csr, MultigridOptions};
use biomech::tissue::solid::{Material, Solid};
use biomech::tissue::sparse::{BlockMatrix, Held};
use faer::sparse::linalg::cholesky::{factorize_symbolic_cholesky, SymbolicCholeskyRaw};
use faer::sparse::{Pair, SymbolicSparseColMat};
use faer::Side;
use nalgebra::Vector3;

/// The block's cell sizes, in millimetres, and its divisions.
const CASES: [(f64, [usize; 3]); 6] = [
    (8.0, [5, 5, 25]),
    (6.0, [7, 7, 33]),
    (5.0, [8, 8, 40]),
    (4.0, [10, 10, 50]),
    (3.0, [13, 13, 67]),
    (2.0, [20, 20, 100]),
];

/// The arm's muscle (R12c): shear 5.23 kPa, bulk 1e8 Pa, the arm's fibre law.
fn muscle(bulk: f64, fibres: bool) -> Material {
    Material {
        shear_modulus: 5230.0,
        bulk_modulus: bulk,
        fibre_law: fibres.then(|| {
            Box::new(MuscleFibre {
                peak_stress: 5.08e5,
                reference_norm_length: 0.85,
                passive_strain_at_peak: 0.6,
                velocity_multiplier: 1.0,
            }) as Box<dyn biomech::tissue::material::FibreLaw + Send + Sync>
        }),
    }
}

fn block(divisions: [usize; 3], h: f64, material: Material) -> Solid {
    let size = Vector3::new(
        divisions[0] as f64 * h,
        divisions[1] as f64 * h,
        divisions[2] as f64 * h,
    );
    match Solid::block(Vector3::zeros(), size, divisions, material, Vector3::z()) {
        Ok(solid) => solid,
        Err(error) => panic!("block: {error}"),
    }
}

/// Both end faces held, as in R12c.
fn ends_held(solid: &Solid) -> Vec<Held> {
    let top = solid
        .reference()
        .iter()
        .map(|p| p.z)
        .fold(f64::NEG_INFINITY, f64::max);
    solid
        .reference()
        .iter()
        .map(|p| [p.z < 1e-9 || (p.z - top).abs() < 1e-9; 3])
        .collect()
}

/// R12c's matrix: the positive stiffness at the reference shape fully
/// active, with the Newton search's diagonal shift.
fn positive_stiffness(solid: &Solid, activation: f64) -> BlockMatrix {
    let mut k = solid.stiffness_pattern();
    if solid
        .assemble_positive(solid.reference(), &[activation], &mut k)
        .is_err()
    {
        panic!("the reference shape evaluates");
    }
    k.add_to_diagonal(1e-9 * k.largest_diagonal());
    k
}

/// R12c's right-hand side.
fn load(solid: &Solid) -> Vec<Vector3<f64>> {
    solid
        .reference()
        .iter()
        .map(|p| Vector3::new(1.0, 0.3 * p.z, -0.5))
        .collect()
}

/// Entries of the factor and multiply–adds of the factorisation faer's
/// analysis (AMD ordering, as `DirectSolver` uses) gives for the free part
/// of `a`: `Σ_j c_j²`, `c_j` the entries of the factor's column `j`.
fn factor_cost(a: &Csr, held: &[Held]) -> (usize, f64) {
    let mut index = vec![usize::MAX; a.rows()];
    let mut count = 0;
    for (node, flags) in held.iter().enumerate() {
        for axis in 0..3 {
            if !flags[axis] {
                index[3 * node + axis] = count;
                count += 1;
            }
        }
    }
    let pairs: Vec<Pair<usize, usize>> = a
        .entries()
        .filter_map(|(row, column, _)| {
            let (i, j) = (index[row], index[column]);
            (i != usize::MAX && j != usize::MAX && i >= j).then(|| Pair::new(i, j))
        })
        .collect();
    let Ok((structure, _)) = SymbolicSparseColMat::try_new_from_indices(count, count, &pairs)
    else {
        panic!("a valid pattern");
    };
    let Ok(symbolic) = factorize_symbolic_cholesky(
        structure.as_ref(),
        Side::Lower,
        Default::default(),
        Default::default(),
    ) else {
        panic!("the analysis succeeds");
    };
    let mut flops = 0.0;
    match symbolic.raw() {
        SymbolicCholeskyRaw::Simplicial(simplicial) => {
            let pointers = simplicial.col_ptr();
            for j in 0..count {
                let c = (pointers[j + 1] - pointers[j]) as f64;
                flops += c * c;
            }
        }
        SymbolicCholeskyRaw::Supernodal(supernodal) => {
            let (begin, end) = (supernodal.supernode_begin(), supernodal.supernode_end());
            let rows = supernodal.col_ptr_for_row_idx();
            for s in 0..supernodal.n_supernodes() {
                let width = end[s] - begin[s];
                let below = rows[s + 1] - rows[s];
                for k in 0..width {
                    let c = (width - k + below) as f64;
                    flops += c * c;
                }
            }
        }
    }
    (symbolic.len_val(), flops)
}

/// The multigrid's settings, the defaults unless `MULTIGRID_THETA`
/// (strength threshold), `MULTIGRID_DEGREE` (Chebyshev degree) or
/// `MULTIGRID_COARSE` (largest coarsest level) say otherwise.
fn options() -> MultigridOptions {
    let read = |name: &str| {
        std::env::var(name)
            .ok()
            .and_then(|text| text.parse::<f64>().ok())
    };
    let mut options = MultigridOptions::default();
    if let Some(theta) = read("MULTIGRID_THETA") {
        options.strength_threshold = theta;
    }
    if let Some(degree) = read("MULTIGRID_DEGREE") {
        options.smoother_degree = degree as usize;
    }
    if let Some(coarse) = read("MULTIGRID_COARSE") {
        options.coarse_size = coarse as usize;
    }
    options
}

fn sizes() -> Vec<(f64, [usize; 3])> {
    let wanted: Option<Vec<f64>> = std::env::var("MULTIGRID_SIZES")
        .ok()
        .map(|list| list.split(',').filter_map(|s| s.parse().ok()).collect());
    CASES
        .iter()
        .copied()
        .filter(|(mm, _)| wanted.as_ref().is_none_or(|list| list.contains(mm)))
        .collect()
}

fn relative_difference(a: &[Vector3<f64>], b: &[Vector3<f64>]) -> f64 {
    let (mut num, mut den) = (0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        num += (x - y).norm_squared();
        den += y.norm_squared();
    }
    (num / den).sqrt()
}

#[test]
#[ignore = "a measurement: about ten minutes optimised"]
fn measure_the_block_against_the_direct_solver() {
    // R12c's block and matrix at each cell size: the direct solver's
    // analysis and factorisation with its solve, against the multigrid's
    // setup and its conjugate gradients to 1e-6 and to 1e-2, alternately.
    let options = options();
    println!(
        "| cell | free | direct: analyse s | factorise+solve s | factor entries | factor flops | \
         MG setup s | levels | op. complexity | MG bytes | cycle flops | CG 1e-6: it, s, diff | \
         CG 1e-2: it, s, diff |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    println!("{options:?}");
    for (mm, divisions) in sizes() {
        let solid = block(divisions, mm * 1e-3, muscle(1e8, true));
        let held = ends_held(&solid);
        let k = positive_stiffness(&solid, 1.0);
        let rhs = load(&solid);
        let started = Instant::now();
        let Some(direct) = DirectSolver::analyse(&k, &held) else {
            panic!("analysis");
        };
        let analyse = started.elapsed().as_secs_f64();
        let (entries, flops) = factor_cost(&Csr::from_blocks(&k, &held), &held);
        let (mut best_direct, mut best_setup) = (f64::INFINITY, f64::INFINITY);
        let mut best_solve = [f64::INFINITY; 2];
        let mut reference = Vec::new();
        let mut found = Vec::new();
        let mut reports = Vec::new();
        let mut complexity = None;
        let repeats = if mm < 3.0 { 1 } else { 3 };
        for _ in 0..repeats {
            let started = Instant::now();
            let Some(x) = direct.solve(&k, &rhs) else {
                panic!("positive definite");
            };
            best_direct = best_direct.min(started.elapsed().as_secs_f64());
            reference = x;
            let started = Instant::now();
            let hierarchy =
                match multigrid::stiffness_hierarchy(&k, &held, solid.reference(), &options) {
                    Ok(h) => h,
                    Err(error) => panic!("setup: {error}"),
                };
            best_setup = best_setup.min(started.elapsed().as_secs_f64());
            complexity = Some(hierarchy.complexity());
            found.clear();
            reports.clear();
            for (slot, tolerance) in [1e-6, 1e-2].into_iter().enumerate() {
                let started = Instant::now();
                let (x, report) = multigrid::solve(&hierarchy, &rhs, &held, tolerance, 2000);
                best_solve[slot] = best_solve[slot].min(started.elapsed().as_secs_f64());
                found.push(x);
                reports.push(report);
            }
        }
        let Some(complexity) = complexity else {
            panic!("measured");
        };
        println!(
            "| {mm} mm | {} | {analyse:.4} | {best_direct:.4} | {entries} | {flops:.3e} | \
             {best_setup:.4} | {} | {:.2} | {} | {:.3e} | {}, {:.4}, {:.1e} | {}, {:.4}, {:.1e} |",
            direct.free_coordinates(),
            complexity.sizes.len(),
            complexity.operator_complexity,
            complexity.bytes,
            complexity.cycle_flops,
            reports[0].iterations,
            best_solve[0],
            relative_difference(&found[0], &reference),
            reports[1].iterations,
            best_solve[1],
            relative_difference(&found[1], &reference),
        );
        println!("    levels {:?}", complexity.sizes);
    }
}

/// Bulk modulus for Poisson's ratio `nu` at shear modulus 5.23 kPa.
fn bulk_for(nu: f64) -> f64 {
    2.0 * 5230.0 * (1.0 + nu) / (3.0 * (1.0 - 2.0 * nu))
}

/// The fraction of each brick's bulk stiffness the mixed form leaves in
/// its displacement block: `β μ/κ`, at most a half, `β` from
/// `MIXED_AUGMENTATION` (1 unless given), given `μ/κ`.
fn augmentation(shear_over_bulk: f64) -> f64 {
    let beta: f64 = std::env::var("MIXED_AUGMENTATION")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(1.0);
    (beta * shear_over_bulk).min(0.5)
}

/// The stationary cycle's mean rate over cycles 10 to 20.
fn cycle_rate(history: &[f64]) -> f64 {
    (history[19] / history[9]).powf(0.1)
}

#[test]
#[ignore = "a measurement: a few minutes optimised"]
fn measure_the_rate_against_poisson_ratio_and_cell_size() {
    // A block without fibres (linear elasticity at the reference shape),
    // one end held, a load over it; for each ν and cell size: the rate of
    // the displacement multigrid's cycle, its conjugate-gradient
    // iterations to 1e-8, and the mixed form's MINRES iterations to 1e-8
    // with its condensed residual.
    let options = options();
    let ratios = [0.3, 0.4, 0.45, 0.49, 0.499, 0.4999, 0.49997];
    println!(
        "| cell | ν | κ/μ | cycle rate | CG it. to 1e-8 | diff vs direct | mixed: MINRES it. to 1e-8 | \
         condensed residual | diff vs direct |"
    );
    println!("|---|---|---|---|---|---|---|---|---|");
    for (mm, divisions) in sizes() {
        if mm < 3.0 {
            continue;
        }
        for nu in ratios {
            let solid = block(divisions, mm * 1e-3, muscle(bulk_for(nu), false));
            let held: Vec<Held> = solid.reference().iter().map(|p| [p.z < 1e-9; 3]).collect();
            let mut k = solid.stiffness_pattern();
            if solid
                .assemble(solid.reference(), &[], Some(&mut k))
                .is_err()
            {
                panic!("evaluates");
            }
            let rhs = load(&solid);
            let Some(reference) = DirectSolver::analyse(&k, &held).and_then(|d| d.solve(&k, &rhs))
            else {
                panic!("direct");
            };
            let hierarchy =
                match multigrid::stiffness_hierarchy(&k, &held, solid.reference(), &options) {
                    Ok(h) => h,
                    Err(error) => panic!("setup: {error}"),
                };
            let Some(a) = hierarchy.matrix() else {
                panic!("matrix");
            };
            let b = multigrid::flatten(&rhs, &held);
            let precondition = |r: &[f64], z: &mut [f64]| hierarchy.apply(r, z);
            let history = krylov::stationary(a, &b, &precondition, 20);
            let (x, report) = multigrid::solve(&hierarchy, &rhs, &held, 1e-8, 5000);
            let mixed = match MixedSystem::for_solid(
                &solid,
                solid.reference(),
                &[],
                &held,
                augmentation(5230.0 / bulk_for(nu)),
            ) {
                Ok(m) => m,
                Err(error) => panic!("split: {error}"),
            };
            let (y, mixed_report, residual) =
                match mixed.solve(&rhs, solid.reference(), &options, 1e-8, 5000) {
                    Ok(result) => result,
                    Err(error) => panic!("mixed: {error}"),
                };
            println!(
                "| {mm} mm | {nu} | {:.3e} | {:.3} | {} | {:.1e} | {} | {:.1e} | {:.1e} |",
                bulk_for(nu) / 5230.0,
                cycle_rate(&history),
                report.iterations,
                relative_difference(&x, &reference),
                mixed_report.iterations,
                residual,
                relative_difference(&y, &reference),
            );
        }
    }
}

#[test]
#[ignore = "a measurement: several minutes optimised"]
fn measure_the_mixed_form_on_the_block() {
    // R12c's block with the arm's fibres, both ends held,
    // its exact stiffness at the reference shape: the displacement
    // multigrid's conjugate gradients against the mixed form's MINRES (β
    // from `MIXED_AUGMENTATION`), to 1e-6 and 1e-2, each against the
    // direct answer. The fibres' activation is `MIXED_ACTIVATION` (0): fully
    // active, the exact stiffness at the reference is not positive definite.
    let options = options();
    let activation: f64 = std::env::var("MIXED_ACTIVATION")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(0.0);
    println!("activation {activation}");
    println!("{options:?}");
    println!(
        "| cell | free | direct s | CG 1e-6: it, s, diff | CG 1e-2: it, s, diff | MINRES 1e-6: it, s, \
         diff | MINRES 1e-2: it, s, diff |"
    );
    println!("|---|---|---|---|---|---|---|");
    for (mm, divisions) in sizes() {
        let solid = block(divisions, mm * 1e-3, muscle(1e8, true));
        let held = ends_held(&solid);
        let mut k = solid.stiffness_pattern();
        if solid
            .assemble(solid.reference(), &[activation], Some(&mut k))
            .is_err()
        {
            panic!("evaluates");
        }
        let rhs = load(&solid);
        let started = Instant::now();
        let Some(direct) = DirectSolver::analyse(&k, &held) else {
            panic!("analysis");
        };
        let Some(reference) = direct.solve(&k, &rhs) else {
            println!("| {mm} mm | the exact stiffness is not positive definite |");
            continue;
        };
        let direct_seconds = started.elapsed().as_secs_f64();
        let mut line = format!(
            "| {mm} mm | {} | {direct_seconds:.3} |",
            direct.free_coordinates()
        );
        let hierarchy = match multigrid::stiffness_hierarchy(&k, &held, solid.reference(), &options)
        {
            Ok(h) => h,
            Err(error) => panic!("setup: {error}"),
        };
        for tolerance in [1e-6, 1e-2] {
            let started = Instant::now();
            let (x, report) = multigrid::solve(&hierarchy, &rhs, &held, tolerance, 5000);
            line += &format!(
                " {}, {:.3}, {:.1e} |",
                report.iterations,
                started.elapsed().as_secs_f64(),
                relative_difference(&x, &reference)
            );
        }
        let mixed = match MixedSystem::for_solid(
            &solid,
            solid.reference(),
            &[activation],
            &held,
            augmentation(5230.0 / 1e8),
        ) {
            Ok(m) => m,
            Err(error) => panic!("split: {error}"),
        };
        let started = Instant::now();
        let mixed_hierarchy = match multigrid::stiffness_hierarchy(
            &mixed.displacement,
            &held,
            solid.reference(),
            &options,
        ) {
            Ok(h) => h,
            Err(error) => panic!("mixed setup: {error}"),
        };
        let setup = started.elapsed().as_secs_f64();
        for tolerance in [1e-6, 1e-2] {
            let started = Instant::now();
            let (y, report, _) = mixed.solve_with(&mixed_hierarchy, &rhs, tolerance, 5000);
            line += &format!(
                " {}, {:.3} (+{setup:.3} setup), {:.1e} |",
                report.iterations,
                started.elapsed().as_secs_f64(),
                relative_difference(&y, &reference)
            );
        }
        println!("{line}");
    }
}

#[test]
#[ignore = "a measurement: several minutes optimised"]
fn measure_newton_on_a_pressed_block() {
    // R12c's block, the arm's fibres at activation 1, held at both ends,
    // its top pressed down by 4 % and moved 2 mm sideways: a Newton search
    // with the direct solver against one with the multigrid
    // (`LinearSolver::Multigrid`), its time, iterations, positive steps and
    // linear iterations, and how far apart the two balances are.
    use biomech::tissue::multigrid::record;
    use biomech::tissue::newton::{minimise_with, Factorisation, LinearSolver, PathOptions};
    use biomech::tissue::solid::NewtonOptions;
    use biomech::tissue::system::System;
    println!(
        "| cell | free | solver | s | Newton it. | positive steps | linear it. | MG flops | residual N | \
         largest distance from direct mm |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|");
    for (mm, divisions) in sizes() {
        let solid = block(divisions, mm * 1e-3, muscle(1e8, true));
        let held = ends_held(&solid);
        let top = solid.reference().iter().map(|p| p.z).fold(0.0, f64::max);
        // Every node moved by the same affine map as the top face, so that
        // no brick starts inside out.
        let start: Vec<Vector3<f64>> = solid
            .reference()
            .iter()
            .map(|p| {
                let t = p.z / top;
                p + Vector3::new(0.002 * t, 0.0, -0.04 * top * t)
            })
            .collect();
        let activations = [1.0];
        let mut system = System::new();
        system.add_body(&solid, &activations, None);
        let loads = vec![Vector3::zeros(); start.len()];
        let newton = NewtonOptions {
            force_tolerance: 1e-3,
            max_iterations: 200,
            linear_tolerance: 1e-10,
            max_linear_iterations: 20_000,
        };
        let free = held.iter().flatten().filter(|&&h| !h).count();
        let mut direct_answer = Vec::new();
        for solver in [LinearSolver::Direct, LinearSolver::Multigrid] {
            let mut x = start.clone();
            let path = PathOptions {
                linear_solver: solver,
                ..PathOptions::default()
            };
            record::take();
            let started = Instant::now();
            let report = match minimise_with(
                &system,
                &mut x,
                &held,
                &loads,
                &newton,
                &path,
                &mut Factorisation::default(),
            ) {
                Ok(report) => report,
                Err(error) => panic!("{solver:?}: {error}"),
            };
            let seconds = started.elapsed().as_secs_f64();
            let flops: f64 = record::take()
                .iter()
                .map(|r| r.cycle_flops * (r.iterations + 1) as f64)
                .sum();
            let distance = if direct_answer.is_empty() {
                direct_answer = x.clone();
                0.0
            } else {
                x.iter()
                    .zip(&direct_answer)
                    .map(|(a, b)| (a - b).norm())
                    .fold(0.0, f64::max)
            };
            println!(
                "| {mm} mm | {free} | {solver:?} | {seconds:.2} | {}{} | {} | {} | {flops:.3e} | {:.1e} | \
                 {:.2e} |",
                report.iterations,
                if report.converged { "" } else { " (not converged)" },
                report.positive_steps,
                report.linear_iterations,
                report.residual,
                distance * 1e3
            );
        }
    }
}
