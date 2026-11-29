//! What the tissue's equilibrium solve costs, and what limits it.
//!
//! The measurements are the two ignored tests. Run them in an optimised
//! build (the first takes about ten minutes and 5 GB of memory):
//!
//! ```text
//! cargo test -p biomech --release --test tissue_cost -- --ignored --nocapture
//! cargo test -p biomech --release --features parallel --test tissue_cost -- --ignored --nocapture side_by_side
//! ```
//!
//! # Measured
//!
//! A block of muscle with both ends held, activated fully from rest
//! (isometric contraction, the belly bulging), solved to 1 µN with the
//! direct solver on one thread of a 24-thread desktop processor, optimised
//! build. Each solve took 3 Newton iterations, the first with the positive
//! stiffness.
//!
//! | nodes  | free coordinates | assembly with stiffness | symbolic analysis | numeric factorisation and solve | whole solve | peak memory |
//! |--------|------------------|-------------------------|-------------------|---------------------------------|-------------|-------------|
//! | 5,577  | 15,717           | 0.15 s                  | 0.05 s            | 0.32 s                          | 2.4 s       | 0.18 GB     |
//! | 21,609 | 62,181           | 0.65 s                  | 0.25 s            | 5.9 s                           | 24 s        | 1.0 GB      |
//! | 61,393 | 179,133          | 1.8 s                   | 1.1 s             | 88 s                            | 471 s       | 4.6 GB      |
//!
//! Assembling forces alone (one line-search trial) costs about as much as
//! assembling with the stiffness; the positive stiffness, which needs the
//! eigenvalues of every element's 24 × 24 matrix, half as much again.
//!
//! What limits the solve is the numeric factorisation: the Cholesky factor
//! of a three-dimensional lattice fills in, so its memory grows roughly as
//! the number of nodes to the power 4/3 and its time as the square. Up to
//! about 20,000 nodes a body is solved in seconds per iteration; at 60,000
//! each factorisation takes a minute and a half and the factor several
//! gigabytes, and a solve needs four or five of them (one failed attempt on
//! the exact stiffness, one on the positive stiffness, then one an
//! iteration). Assembly grows only in proportion to the nodes and stays
//! below 2 s.
//!
//! Reusing the symbolic analysis within a solve ([`DirectSolver`]) saves
//! the analysis on every factorisation after the first: 14% of a
//! factorisation at 5,000 nodes, 4% at 20,000 and 1% at 60,000.
//!
//! `faer`'s own threaded factorisation (its `rayon` feature) made things
//! much worse on this machine: 8.4 s instead of 0.32 s per factorisation at
//! 5,000 nodes, 46 s instead of 5.9 s at 20,000, 122 s instead of 88 s at
//! 60,000. It is therefore left off. Solving separate bodies side by side
//! ([`minimise_each`] with the crate's `parallel` feature) is what uses the
//! other threads: four bodies of 5,577 nodes took 13.1 s one after another
//! and 4.0 s side by side.

#![cfg(not(target_arch = "wasm32"))]
#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::time::{Duration, Instant};

use biomech::tissue::direct::{self, DirectSolver};
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::newton::{minimise, minimise_each, Problem};
use biomech::tissue::solid::{equilibrium, Material, NewtonOptions, Solid};
use biomech::tissue::sparse::Held;
use biomech::tissue::system::System;
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

/// Edge of the bricks, in metres.
const SPACING: f64 = 0.005;

/// A block of muscle of `divisions` bricks of 5 mm with fibres along z, at
/// 0.85 of optimal length in its reference shape.
fn muscle_block(divisions: [usize; 3]) -> Result<Solid, Box<dyn Error>> {
    let material = Material {
        shear_modulus: 3.0e3,
        bulk_modulus: 1.0e8,
        fibre_law: Some(Box::new(MuscleFibre {
            peak_stress: 3.0e5,
            reference_norm_length: 0.85,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        })),
    };
    let size = Vector3::new(
        divisions[0] as f64 * SPACING,
        divisions[1] as f64 * SPACING,
        divisions[2] as f64 * SPACING,
    );
    Ok(Solid::block(
        Vector3::zeros(),
        size,
        divisions,
        material,
        Vector3::z(),
    )?)
}

/// Both end faces of the block held entirely: an isometric contraction in
/// which the belly bulges.
fn held_ends(solid: &Solid, divisions: [usize; 3]) -> Vec<Held> {
    let top = divisions[2] as f64 * SPACING;
    solid
        .reference()
        .iter()
        .map(|p| [p.z < 1e-9 || (p.z - top).abs() < 1e-9; 3])
        .collect()
}

fn options() -> NewtonOptions {
    NewtonOptions {
        force_tolerance: 1e-6,
        max_iterations: 60,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

/// Peak resident memory of this process so far, in megabytes (Linux only;
/// zero elsewhere).
fn peak_memory_megabytes() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("VmHWM:"))
                .and_then(|line| line.split_whitespace().nth(1)?.parse::<f64>().ok())
        })
        .map_or(0.0, |kilobytes| kilobytes / 1024.0)
}

fn seconds(duration: Duration) -> f64 {
    duration.as_secs_f64()
}

#[test]
fn bodies_solved_side_by_side_come_out_as_when_solved_alone() -> TestResult {
    // `minimise_each` on three unrelated blocks gives, for each, exactly the
    // shape and the iteration count that `minimise` gives for it alone, bit
    // for bit, with or without the `parallel` feature: the solves share
    // nothing and each runs on one thread.
    let sizes = [[2, 2, 4], [3, 2, 3], [2, 3, 5]];
    let activations = [1.0];
    let solids: Vec<Solid> = sizes
        .iter()
        .map(|&divisions| muscle_block(divisions))
        .collect::<Result<_, _>>()?;
    let systems: Vec<System<'_>> = solids
        .iter()
        .map(|solid| {
            let mut system = System::new();
            system.add_body(solid, &activations, None);
            system
        })
        .collect();
    let held: Vec<Vec<Held>> = solids
        .iter()
        .zip(sizes)
        .map(|(solid, divisions)| held_ends(solid, divisions))
        .collect();
    let loads: Vec<Vec<Vector3<f64>>> = solids
        .iter()
        .map(|solid| vec![Vector3::zeros(); solid.node_count()])
        .collect();

    let mut alone: Vec<Vec<Vector3<f64>>> = solids
        .iter()
        .map(|solid| solid.reference().to_vec())
        .collect();
    let mut reports = Vec::new();
    for (index, x) in alone.iter_mut().enumerate() {
        reports.push(minimise(
            &systems[index],
            x,
            &held[index],
            &loads[index],
            &options(),
        )?);
    }
    let mut together: Vec<Vec<Vector3<f64>>> = solids
        .iter()
        .map(|solid| solid.reference().to_vec())
        .collect();
    let mut problems: Vec<Problem<'_>> = together
        .iter_mut()
        .enumerate()
        .map(|(index, x)| Problem {
            system: &systems[index],
            x,
            held: &held[index],
            loads: &loads[index],
            options: options(),
        })
        .collect();
    let results = minimise_each(&mut problems);
    drop(problems);
    for (index, result) in results.into_iter().enumerate() {
        let report = result?;
        assert!(report.converged, "{report:?}");
        assert_eq!(report.iterations, reports[index].iterations);
        assert_eq!(together[index], alone[index]);
    }
    Ok(())
}

#[test]
fn a_reused_analysis_solves_as_a_fresh_one() -> TestResult {
    // The direct solver with its symbolic analysis kept from an earlier
    // matrix of the same pattern gives the same solution as analysing
    // afresh (1e-12 relative), and says when an analysis no longer applies.
    let divisions = [3, 3, 4];
    let solid = muscle_block(divisions)?;
    let held = held_ends(&solid, divisions);
    let mut stiffness = solid.stiffness_pattern();
    solid.assemble(solid.reference(), &[0.0], Some(&mut stiffness))?;
    let solver = DirectSolver::analyse(&stiffness, &held).ok_or("analysis failed")?;
    assert_eq!(solver.free_coordinates(), 3 * 4 * 4 * 3);
    // A different matrix with the same pattern: the block stretched 5% at
    // constant volume.
    let side = 1.05_f64.powf(-0.5);
    let stretched: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| Vector3::new(side * p.x, side * p.y, 1.05 * p.z))
        .collect();
    solid.assemble(&stretched, &[0.0], Some(&mut stiffness))?;
    assert!(solver.matches(&stiffness, &held));
    let rhs: Vec<Vector3<f64>> = (0..solid.node_count())
        .map(|n| Vector3::new((1.3 * n as f64).sin(), 0.5, (0.7 * n as f64).cos()))
        .collect();
    let reused = solver
        .solve(&stiffness, &rhs)
        .ok_or("not positive definite")?;
    let fresh = direct::solve(&stiffness, &rhs, &held).ok_or("not positive definite")?;
    let scale = fresh.iter().map(|v| v.norm()).fold(0.0, f64::max);
    for (a, b) in reused.iter().zip(&fresh) {
        assert!((a - b).norm() < 1e-12 * scale);
    }
    // Other held coordinates: the analysis does not apply.
    let mut freer = held.clone();
    freer[0] = [false; 3];
    assert!(!solver.matches(&stiffness, &freer));
    Ok(())
}

#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_the_cost_of_the_equilibrium_solve() -> TestResult {
    // About 5,000, 20,000 and 60,000 nodes.
    for divisions in [[12, 12, 32], [20, 20, 48], [28, 28, 72]] {
        let solid = muscle_block(divisions)?;
        let held = held_ends(&solid, divisions);
        let loads = vec![Vector3::zeros(); solid.node_count()];
        let mut stiffness = solid.stiffness_pattern();

        let start = Instant::now();
        solid.assemble(solid.reference(), &[0.0], Some(&mut stiffness))?;
        let assembly = seconds(start.elapsed());
        let start = Instant::now();
        solid.assemble(solid.reference(), &[0.0], None)?;
        let forces_only = seconds(start.elapsed());
        let start = Instant::now();
        solid.assemble_positive(solid.reference(), &[0.0], &mut stiffness)?;
        let positive_assembly = seconds(start.elapsed());
        // The factorisation is timed on the positive stiffness (with the
        // small shift the solver gives it), which is always positive
        // definite; the exact stiffness of the unbalanced reference shape
        // need not be.
        stiffness.add_to_diagonal(1e-9 * stiffness.largest_diagonal());

        let start = Instant::now();
        let solver = DirectSolver::analyse(&stiffness, &held).ok_or("analysis failed")?;
        let analysis = seconds(start.elapsed());
        let rhs = vec![Vector3::new(0.0, 0.0, 1.0); solid.node_count()];
        let start = Instant::now();
        solver
            .solve(&stiffness, &rhs)
            .ok_or("not positive definite")?;
        let factorisation = seconds(start.elapsed());

        let mut x = solid.reference().to_vec();
        let start = Instant::now();
        let report = equilibrium(&solid, &mut x, &held, &loads, &[1.0], &options())?;
        let solve = seconds(start.elapsed());
        assert!(report.converged, "{report:?}");
        println!(
            "{} nodes ({} free coordinates, {} bricks): assembly with stiffness {assembly:.3} s, forces only {forces_only:.3} s, positive stiffness {positive_assembly:.3} s; symbolic analysis {analysis:.3} s; numeric factorisation and solve {factorisation:.3} s; equilibrium {solve:.2} s in {} Newton iterations ({} with the positive stiffness); peak memory {:.0} MB",
            solid.node_count(),
            solver.free_coordinates(),
            solid.elements().len(),
            report.iterations,
            report.positive_steps,
            peak_memory_megabytes()
        );
    }

    Ok(())
}

#[test]
#[ignore = "a measurement that takes about a minute"]
fn measure_bodies_solved_side_by_side() -> TestResult {
    // Four bodies of about 5,000 nodes: one after another, and through
    // `minimise_each`. Measured, optimised build with the `parallel`
    // feature: 13.1 s one after another, 4.0 s side by side (3.3 times
    // faster on four bodies). Without the feature the two are the same.
    println!(
        "side-by-side solves use {}",
        if cfg!(feature = "parallel") {
            "several threads (feature `parallel`)"
        } else {
            "one thread"
        }
    );
    let divisions = [12, 12, 32];
    let activations = [1.0];
    let solids: Vec<Solid> = (0..4)
        .map(|_| muscle_block(divisions))
        .collect::<Result<_, _>>()?;
    let systems: Vec<System<'_>> = solids
        .iter()
        .map(|solid| {
            let mut system = System::new();
            system.add_body(solid, &activations, None);
            system
        })
        .collect();
    let held = held_ends(&solids[0], divisions);
    let loads = vec![Vector3::zeros(); solids[0].node_count()];
    let mut shapes: Vec<Vec<Vector3<f64>>> = solids
        .iter()
        .map(|solid| solid.reference().to_vec())
        .collect();
    let start = Instant::now();
    for (system, x) in systems.iter().zip(shapes.iter_mut()) {
        minimise(system, x, &held, &loads, &options())?;
    }
    let in_turn = seconds(start.elapsed());
    let mut shapes: Vec<Vec<Vector3<f64>>> = solids
        .iter()
        .map(|solid| solid.reference().to_vec())
        .collect();
    let mut problems: Vec<Problem<'_>> = systems
        .iter()
        .zip(shapes.iter_mut())
        .map(|(system, x)| Problem {
            system,
            x,
            held: &held,
            loads: &loads,
            options: options(),
        })
        .collect();
    let start = Instant::now();
    for result in minimise_each(&mut problems) {
        result?;
    }
    let side_by_side = seconds(start.elapsed());
    println!(
        "four bodies of {} nodes: {in_turn:.2} s one after another, {side_by_side:.2} s with minimise_each",
        solids[0].node_count()
    );
    Ok(())
}
