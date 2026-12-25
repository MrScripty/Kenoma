//! The outer nodes of a lattice's cut cubes tied to the whole cubes beside
//! them (`biomech::tissue::extension`, the aggregated unfitted finite
//! element method of `badia2018-aggregated-unfitted`): which cubes are
//! roots, that a tied body still represents a uniform deformation exactly,
//! that forces and stiffness are carried consistently, and what is left
//! free where a body is thinner than a cube.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::tissue::economy::{self, EconomyOptions};
use biomech::tissue::extension::{
    Aggregation, Extension, ExtensionError, TiedNode, MAX_AGGREGATION_STEPS,
};
use biomech::tissue::fallback::{Continuation, FallbackOptions};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::near_balance::NearBalanceOptions;
use biomech::tissue::newton::{
    minimise_reusing, minimise_with, Factorisation, PathOptions, Shift, ShiftMetric,
};
use biomech::tissue::solid::{equilibrium, Curvature, Material, NewtonOptions, SolidError};
use biomech::tissue::sparse::{BlockMatrix, Held};
use biomech::tissue::system::{KeptStiffness, NodeSpring, NodeSprings, System};
use nalgebra::{Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// A round bar 26 mm across and 60 mm long on 5 mm cubes: its radius is no
/// whole number of cubes, so its side cuts cubes, and the cubes of its
/// middle are whole.
fn bar(radius: f64, spacing: f64) -> Result<(Lattice, Aggregation), Box<dyn Error>> {
    let heights = tissue_shapes::evenly(0.0, 0.06, 13);
    let mesh = tissue_shapes::revolved(&heights, |_| radius, 64)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
    let aggregation = Aggregation::of(&lattice, &[])?;
    Ok((lattice, aggregation))
}

fn material() -> Material {
    Material {
        shear_modulus: 5230.0,
        bulk_modulus: 1.0e6,
        fibre_law: None,
    }
}

#[test]
fn the_cut_cubes_of_a_bar_near_a_whole_cube_reach_it_and_only_outer_nodes_are_tied() -> TestResult {
    let (lattice, aggregation) = bar(0.013, 0.005)?;
    let cells = lattice.cells();
    let whole = |cell: usize| cells[cell].fill >= 1.0 - 1e-9;
    assert!(aggregation.interior_count() > 0);
    // Fewest face steps from each cube to a whole cube, through the lattice.
    let mut distance: Vec<usize> = (0..cells.len())
        .map(|cell| if whole(cell) { 0 } else { usize::MAX })
        .collect();
    for _ in 0..cells.len() {
        let mut changed = false;
        for cell in 0..cells.len() {
            for axis in 0..3 {
                for side in [-1_i64, 1] {
                    let mut at = cells[cell].index.map(|i| i as i64);
                    at[axis] += side;
                    if at[axis] < 0 {
                        continue;
                    }
                    if let Some(other) = lattice.cell_at(at.map(|i| i as usize)) {
                        let through = distance[other].saturating_add(1);
                        if through < distance[cell] {
                            distance[cell] = through;
                            changed = true;
                        }
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    for (index, root) in aggregation.roots.iter().enumerate() {
        // A cube has a root exactly when a whole cube is within the reach,
        // and its root is whole and within that many face steps.
        assert_eq!(
            root.is_some(),
            distance[index] <= MAX_AGGREGATION_STEPS,
            "cube {index}"
        );
        if let Some(root) = *root {
            assert!(whole(root));
            let steps: usize = (0..3)
                .map(|axis| cells[index].index[axis].abs_diff(cells[root].index[axis]))
                .sum();
            assert!(
                steps <= MAX_AGGREGATION_STEPS,
                "cube {index}: {steps} steps"
            );
        }
    }
    // A node is tied exactly when no whole cube has it as a corner and a
    // cube with a root does.
    let mut on_whole = vec![false; lattice.nodes().len()];
    let mut on_reached = vec![false; lattice.nodes().len()];
    for (index, cell) in cells.iter().enumerate() {
        for &node in &cell.nodes {
            on_whole[node] |= whole(index);
            on_reached[node] |= aggregation.roots[index].is_some();
        }
    }
    for node in 0..on_whole.len() {
        assert_eq!(
            aggregation.extension.is_tied(node),
            !on_whole[node] && on_reached[node],
            "node {node}"
        );
    }
    println!(
        "{} cubes, {} whole, {} not reached; {} nodes tied, {} outer nodes left free",
        cells.len(),
        aggregation.interior_count(),
        aggregation.unreached_count(),
        aggregation.extension.tied().len(),
        aggregation.free_outer.len()
    );
    Ok(())
}

#[test]
fn tied_nodes_follow_any_affine_map_of_their_roots_exactly() -> TestResult {
    // The roots' shape functions continued outward reproduce every affine
    // map, so a uniform deformation of the body is represented exactly.
    let (lattice, aggregation) = bar(0.013, 0.005)?;
    let map = Matrix3::new(1.1, 0.2, -0.05, 0.03, 0.9, 0.1, -0.2, 0.07, 1.3);
    let shift = Vector3::new(0.01, -0.02, 0.005);
    let affine: Vec<Vector3<f64>> = lattice.nodes().iter().map(|p| map * p + shift).collect();
    let mut placed = affine.clone();
    // Spoil the tied nodes first: placing must put them back.
    for entry in aggregation.extension.tied() {
        placed[entry.node] = Vector3::zeros();
    }
    aggregation.extension.place(&mut placed);
    let worst = placed
        .iter()
        .zip(&affine)
        .map(|(a, b)| (a - b).norm())
        .fold(0.0, f64::max);
    assert!(worst < 1e-15, "{worst} m");
    Ok(())
}

#[test]
fn carrying_forces_to_the_roots_keeps_their_sum_and_moment() -> TestResult {
    let (lattice, aggregation) = bar(0.013, 0.005)?;
    let x = lattice.nodes();
    let forces: Vec<Vector3<f64>> = (0..x.len())
        .map(|node| {
            let t = node as f64;
            Vector3::new((0.7 * t).sin(), (1.3 * t).cos(), (0.31 * t).sin())
        })
        .collect();
    let mut carried = forces.clone();
    aggregation.extension.carry(&mut carried);
    let sum = |list: &[Vector3<f64>]| list.iter().sum::<Vector3<f64>>();
    let moment = |list: &[Vector3<f64>]| {
        list.iter()
            .zip(x)
            .map(|(force, at)| at.cross(force))
            .sum::<Vector3<f64>>()
    };
    assert!((sum(&forces) - sum(&carried)).norm() < 1e-12);
    assert!((moment(&forces) - moment(&carried)).norm() < 1e-13);
    for entry in aggregation.extension.tied() {
        assert_eq!(carried[entry.node], Vector3::zeros());
    }
    Ok(())
}

#[test]
fn the_reduced_stiffness_is_the_derivative_of_the_carried_forces() -> TestResult {
    // Move the unknowns of a tied bar a little and compare the change in the
    // carried forces with the reduced stiffness times the move.
    let (lattice, aggregation) = bar(0.013, 0.005)?;
    let solid = lattice
        .solid(vec![material()], |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        })?
        .with_extension(aggregation.extension.clone())?;
    let mut system = System::new();
    let activations = [0.0];
    system.add_body(&solid, &activations, None);
    let extension = system.extension();
    // A shape away from the reference, with the tied nodes in their places.
    let mut x: Vec<Vector3<f64>> = lattice
        .nodes()
        .iter()
        .map(|p| p + Vector3::new(0.02 * p.z, 0.0, 0.05 * p.z + 3.0 * p.x * p.x))
        .collect();
    extension.place(&mut x);
    let mut stiffness = system.stiffness_pattern();
    let state = system.evaluate(&x, Some(&mut stiffness), Curvature::Exact)?;
    let mut step: Vec<Vector3<f64>> = (0..x.len())
        .map(|node| {
            let t = node as f64;
            Vector3::new((0.3 * t).sin(), (0.7 * t).cos(), (1.1 * t).sin()) * 1e-7
        })
        .collect();
    extension.place(&mut step);
    let moved: Vec<Vector3<f64>> = x.iter().zip(&step).map(|(p, d)| p + d).collect();
    let after = system.evaluate(&moved, None, Curvature::Exact)?;
    let predicted = stiffness.multiply(&step);
    let mut worst: f64 = 0.0;
    let mut scale: f64 = 0.0;
    for (node, predicted) in predicted.iter().enumerate() {
        if extension.is_tied(node) {
            assert_eq!(after.gradient[node], Vector3::zeros());
            continue;
        }
        let change = after.gradient[node] - state.gradient[node];
        worst = worst.max((change - predicted).norm());
        scale = scale.max(change.norm());
    }
    assert!(worst < 1e-4 * scale, "{worst} against {scale}");
    Ok(())
}

#[test]
fn the_positive_stiffness_from_the_kept_bricks_is_the_evaluated_one_bit_for_bit() -> TestResult {
    // Two tied bars, one squeezed and twisted so that many of its bricks
    // have negative curvature, and springs on some nodes (a term, whose
    // part is evaluated again). The positive stiffness formed from the
    // bricks' stiffnesses kept by the exact evaluation is the one a
    // positive evaluation gives, to the last bit; and it is not the exact
    // stiffness.
    let (lattice, aggregation) = bar(0.013, 0.005)?;
    let solid = lattice
        .solid(vec![material()], |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        })?
        .with_extension(aggregation.extension.clone())?;
    let count = lattice.nodes().len();
    let springs = NodeSprings {
        springs: (0..2 * count)
            .step_by(7)
            .map(|node| NodeSpring {
                node,
                anchor: Vector3::new(0.001, 0.0, 0.0),
                stiffness: Vector3::new(10.0, 20.0, 30.0),
            })
            .collect(),
    };
    let mut system = System::new();
    let activations = [0.0];
    system.add_body(&solid, &activations, None);
    system.add_body(&solid, &activations, None);
    system.add_term(&springs);
    let extension = system.extension();
    let mut x: Vec<Vector3<f64>> = lattice
        .nodes()
        .iter()
        .map(|p| {
            let turn = 30.0 * p.z;
            Vector3::new(
                p.x * turn.cos() - p.y * turn.sin(),
                p.x * turn.sin() + p.y * turn.cos(),
                0.7 * p.z + 0.002 * (900.0 * p.x).sin(),
            )
        })
        .chain(
            lattice
                .nodes()
                .iter()
                .map(|p| p + Vector3::new(0.03, 0.0, 0.0)),
        )
        .collect();
    extension.place(&mut x);
    let mut exact = system.stiffness_pattern();
    let mut kept = KeptStiffness::default();
    let state = system.evaluate_keeping(&x, &mut exact, &mut kept)?;
    let mut evaluated = system.stiffness_pattern();
    let again = system.evaluate(&x, Some(&mut evaluated), Curvature::Positive)?;
    assert_eq!(state.energy.to_bits(), again.energy.to_bits());
    let mut formed = system.stiffness_pattern();
    system.positive_stiffness(&x, &kept, &mut formed)?;
    let bits = |matrix: &BlockMatrix| -> Vec<(usize, usize, Vec<u64>)> {
        matrix
            .blocks()
            .map(|(row, column, block)| (row, column, block.iter().map(|v| v.to_bits()).collect()))
            .collect()
    };
    assert_eq!(bits(&evaluated), bits(&formed));
    assert_ne!(bits(&evaluated), bits(&exact));
    // Kept in another shape, the stiffnesses are not used.
    let moved: Vec<Vector3<f64>> = x.iter().map(|p| p * 1.001).collect();
    let mut elsewhere = system.stiffness_pattern();
    system.evaluate(&moved, Some(&mut elsewhere), Curvature::Positive)?;
    let mut formed = system.stiffness_pattern();
    system.positive_stiffness(&moved, &kept, &mut formed)?;
    assert_eq!(bits(&elsewhere), bits(&formed));
    Ok(())
}

#[test]
fn a_system_of_bodies_sums_each_body_as_the_body_alone_does_bit_for_bit() -> TestResult {
    // Three bodies of different sizes in different shapes, one of them
    // stepped over time (its fibres' rate counts). The system's energy is
    // the bodies' energies added in order, and its forces and stiffness on
    // each body's nodes are the body's own, to the last bit, whether the
    // bricks of all bodies are evaluated together (the `parallel` feature)
    // or body by body.
    let (lattice, _) = bar(0.013, 0.005)?;
    let (small, _) = bar(0.009, 0.004)?;
    let tissue = |_| CellTissue {
        material: 0,
        fibre: Vector3::z(),
        activation_group: 0,
    };
    let solids = [
        lattice.solid(vec![material()], tissue)?,
        small.solid(vec![material()], tissue)?,
        lattice.solid(vec![material()], tissue)?,
    ];
    let shapes: Vec<Vec<Vector3<f64>>> = solids
        .iter()
        .enumerate()
        .map(|(index, solid)| {
            let k = 1.0 + index as f64;
            solid
                .reference()
                .iter()
                .map(|p| p + Vector3::new(0.01 * k * p.z, 0.0, 0.03 * p.z + k * p.x * p.x))
                .collect()
        })
        .collect();
    let history = solids[1].fibre_history(solids[1].reference(), 0.005)?;
    let activations = [0.3];
    let mut system = System::new();
    for (index, solid) in solids.iter().enumerate() {
        system.add_body(solid, &activations, (index == 1).then_some(&history));
    }
    let x: Vec<Vector3<f64>> = shapes.iter().flatten().copied().collect();
    let mut stiffness = system.stiffness_pattern();
    // A property of the CPU's evaluation: checked on the CPU whatever back
    // end `KENOMA_SOLVER` selects (the GPU's agrees with it to rounding,
    // `tests/tissue_cuda_bricks.rs`).
    let state = biomech::tissue::backend::on_this_thread(
        biomech::tissue::backend::SolverBackend::Cpu,
        || system.evaluate(&x, Some(&mut stiffness), Curvature::Exact),
    )?;
    let mut energy = 0.0;
    let mut offset = 0;
    for (index, (solid, shape)) in solids.iter().zip(&shapes).enumerate() {
        let mut own = solid.stiffness_pattern();
        let alone = if index == 1 {
            solid.assemble_over_step(shape, &activations, &history, Some(&mut own))?
        } else {
            solid.assemble(shape, &activations, Some(&mut own))?
        };
        energy += alone.energy;
        for (node, force) in alone.gradient.iter().enumerate() {
            for axis in 0..3 {
                assert_eq!(
                    force[axis].to_bits(),
                    state.gradient[offset + node][axis].to_bits()
                );
            }
        }
        for (row, column, block) in own.blocks() {
            let found = stiffness
                .blocks()
                .find(|(r, c, _)| (*r, *c) == (row + offset, column + offset))
                .map(|(_, _, found)| *found)
                .ok_or("a block of the body is missing")?;
            for (a, b) in block.iter().zip(found.iter()) {
                assert_eq!(a.to_bits(), b.to_bits());
            }
        }
        offset += solid.node_count();
    }
    assert_eq!(energy.to_bits(), state.energy.to_bits());

    // A brick turned inside out in the second body and another in the
    // third: the system reports the second body's, as that body alone
    // reports it, with and without the stiffness.
    let mut x = x;
    let second = solids[0].node_count();
    let third = second + solids[1].node_count();
    for (offset, solid) in [(second, &solids[1]), (third, &solids[2])] {
        let nodes = solid.elements()[solid.elements().len() / 2].nodes;
        x[offset + nodes[0]] = x[offset + nodes[7]] + Vector3::new(1e-3, 1e-3, 1e-3);
    }
    let alone = solids[1]
        .assemble_over_step(&x[second..third], &activations, &history, None)
        .err()
        .ok_or("the second body fails")?;
    for with_stiffness in [false, true] {
        let mut matrix = system.stiffness_pattern();
        let found = system
            .evaluate(&x, with_stiffness.then_some(&mut matrix), Curvature::Exact)
            .err()
            .ok_or("the system fails")?;
        assert_eq!(found, alone);
    }
    Ok(())
}

#[test]
fn every_path_changing_way_reaches_the_balance_of_a_twisted_bar() -> TestResult {
    // A tied bar whose ends are turned against each other and pulled, in
    // two searches, the second from the first's balance (where the
    // predictor has a factor to start from). The bar has one balance: each
    // way of choosing the steps (round P2's prototypes and round P3's) reaches
    // it, to well within what the force tolerance allows; the default way is
    // the one `minimise_reusing` takes, bit for bit, and so is the way that
    // only probes the curvature.
    let (lattice, _) = bar(0.013, 0.005)?;
    let ends = lattice.nodes_where(|p| p.z < 1e-9 || p.z > 0.06 - 1e-9);
    let aggregation = Aggregation::of(&lattice, &ends)?;
    let solid = lattice
        .solid(vec![material()], |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        })?
        .with_extension(aggregation.extension.clone())?;
    let mut system = System::new();
    let activations = [0.0];
    system.add_body(&solid, &activations, None);
    let mut held: Vec<Held> = vec![[false; 3]; lattice.nodes().len()];
    for &node in &ends {
        held[node] = [true; 3];
    }
    let loads = vec![Vector3::zeros(); held.len()];
    let options = NewtonOptions {
        force_tolerance: 1e-6,
        max_iterations: 200,
        linear_tolerance: 1e-12,
        max_linear_iterations: 20_000,
    };
    // The far end turned by `angle` about the bar's axis and pulled.
    let moved = |x: &mut [Vector3<f64>], angle: f64, pull: f64| {
        for &node in &ends {
            let p = lattice.nodes()[node];
            if p.z > 0.03 {
                let (sin, cos) = angle.sin_cos();
                x[node] = Vector3::new(p.x * cos - p.y * sin, p.x * sin + p.y * cos, p.z + pull);
            }
        }
    };
    // The balance reached, and the iterations it took.
    type Reached = (Vec<Vector3<f64>>, usize);
    let solve = |path: &PathOptions| -> Result<Reached, Box<dyn Error>> {
        let mut factorisation = Factorisation::default();
        let mut x = lattice.nodes().to_vec();
        let mut iterations = 0;
        for (angle, pull) in [(0.6, 0.004), (1.2, 0.008)] {
            moved(&mut x, angle, pull);
            let report = minimise_with(
                &system,
                &mut x,
                &held,
                &loads,
                &options,
                path,
                &mut factorisation,
            )?;
            assert!(report.converged, "{path:?}: {report:?}");
            iterations += report.iterations;
        }
        Ok((x, iterations))
    };
    let (reference, _) = solve(&PathOptions::default())?;
    let mut plain = lattice.nodes().to_vec();
    let mut factorisation = Factorisation::default();
    for (angle, pull) in [(0.6, 0.004), (1.2, 0.008)] {
        moved(&mut plain, angle, pull);
        minimise_reusing(
            &system,
            &mut plain,
            &held,
            &loads,
            &options,
            &mut factorisation,
        )?;
    }
    let (probed, _) = solve(&PathOptions {
        diagnose: true,
        ..PathOptions::default()
    })?;
    // Round P11's diagnosis of the failures changes nothing either.
    let (examined, _) = solve(&PathOptions {
        fallback: FallbackOptions {
            why: true,
            ..FallbackOptions::default()
        },
        ..PathOptions::default()
    })?;
    // Round P16's record of the iterations changes nothing either.
    let (observed, _) = solve(&PathOptions {
        near: NearBalanceOptions {
            observe: true,
            ..NearBalanceOptions::default()
        },
        ..PathOptions::default()
    })?;
    let recorded = biomech::tissue::near_balance::take_iterations();
    assert!(!recorded.is_empty());
    let failures = biomech::tissue::indefinite::take_records();
    println!(
        "{} failures of the exact stiffness examined",
        failures.len()
    );
    for (a, b) in reference
        .iter()
        .zip(&plain)
        .chain(reference.iter().zip(&probed))
        .chain(reference.iter().zip(&examined))
        .chain(reference.iter().zip(&observed))
    {
        for axis in 0..3 {
            assert_eq!(a[axis].to_bits(), b[axis].to_bits());
        }
    }
    let shift = |metric: ShiftMetric, size: f64, adapt: bool| PathOptions {
        shift: Some(Shift {
            metric,
            size,
            adapt,
            remember: !adapt,
        }),
        ..PathOptions::default()
    };
    let fallback = |fallback: FallbackOptions| PathOptions {
        fallback,
        ..PathOptions::default()
    };
    let continuation = |metric: ShiftMetric, size: f64| FallbackOptions {
        continuation: Some(Continuation { metric, size }),
        ..FallbackOptions::default()
    };
    for path in [
        PathOptions {
            positive_steps_after_failure: 4,
            ..PathOptions::default()
        },
        PathOptions {
            absolute_eigenvalues: true,
            ..PathOptions::default()
        },
        PathOptions {
            predictor: true,
            ..PathOptions::default()
        },
        shift(ShiftMetric::Identity, 1.0, false),
        shift(ShiftMetric::Identity, 1.0, true),
        shift(ShiftMetric::LumpedMass, 1.0 / (0.005 * 0.005), false),
        shift(ShiftMetric::LumpedMass, 1.0 / (0.005 * 0.005), true),
        PathOptions {
            interpolate: true,
            ..PathOptions::default()
        },
        PathOptions {
            reuse: 3,
            ..PathOptions::default()
        },
        PathOptions {
            positive_shift: Some(1.0),
            ..PathOptions::default()
        },
        PathOptions {
            nested_dissection: true,
            ..PathOptions::default()
        },
        // Round P11's ways.
        fallback(FallbackOptions {
            newton_cg: true,
            ..FallbackOptions::default()
        }),
        fallback(FallbackOptions {
            trust: true,
            ..FallbackOptions::default()
        }),
        fallback(FallbackOptions {
            negative_curvature: true,
            ..FallbackOptions::default()
        }),
        fallback(FallbackOptions {
            newton_cg: true,
            negative_curvature: true,
            ..FallbackOptions::default()
        }),
        fallback(FallbackOptions {
            partial: true,
            ..FallbackOptions::default()
        }),
        fallback(continuation(ShiftMetric::Identity, 1.0)),
        fallback(continuation(ShiftMetric::LumpedMass, 1.0 / (0.005 * 0.005))),
        // Round P16's ways near the balance.
        PathOptions {
            near: NearBalanceOptions {
                force_merit: true,
                ..NearBalanceOptions::default()
            },
            ..PathOptions::default()
        },
        PathOptions {
            near: NearBalanceOptions {
                stretch: true,
                ..NearBalanceOptions::default()
            },
            ..PathOptions::default()
        },
        PathOptions {
            near: NearBalanceOptions {
                exact_first: true,
                ..NearBalanceOptions::default()
            },
            ..fallback(continuation(ShiftMetric::Identity, 1.0))
        },
        // Round P19's cubic line search.
        PathOptions {
            economy: EconomyOptions {
                cubic: true,
                ..EconomyOptions::default()
            },
            ..PathOptions::default()
        },
    ] {
        let (x, iterations) = solve(&path)?;
        let apart = x
            .iter()
            .zip(&reference)
            .map(|(a, b)| (a - b).norm())
            .fold(0.0, f64::max);
        println!("{path:?}: {iterations} iterations, {apart:.2e} m from the default's balance");
        assert!(apart < 1e-7, "{path:?}: {apart} m");
    }
    Ok(())
}

#[test]
fn the_tangent_prediction_of_a_bound_move_starts_nearer_its_balance() -> TestResult {
    // Round P19 (`economy::bound_predictor`): a tied bar balanced with its
    // far end pulled by 2 mm, then pulled on to 4 mm. Moving the
    // bound nodes alone leaves the bricks beside them sheared; the tangent
    // prediction carries the free nodes with them, so the search starts
    // with a smaller unbalanced force and needs fewer iterations to the
    // same balance.
    let (lattice, _) = bar(0.013, 0.005)?;
    let ends = lattice.nodes_where(|p| p.z < 1e-9 || p.z > 0.06 - 1e-9);
    let aggregation = Aggregation::of(&lattice, &ends)?;
    let solid = lattice
        .solid(vec![material()], |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        })?
        .with_extension(aggregation.extension.clone())?;
    let mut system = System::new();
    let activations = [0.0];
    system.add_body(&solid, &activations, None);
    let mut held: Vec<Held> = vec![[false; 3]; lattice.nodes().len()];
    for &node in &ends {
        held[node] = [true; 3];
    }
    let loads = vec![Vector3::zeros(); held.len()];
    let options = NewtonOptions {
        force_tolerance: 1e-6,
        max_iterations: 200,
        linear_tolerance: 1e-12,
        max_linear_iterations: 20_000,
    };
    // Pulled from 2 to 4 mm. (Under a twist the tangent's straight-line
    // motion of a turning node changes the nearly incompressible bricks'
    // volume to second order, and the prediction is worse than the bound
    // nodes moved alone: 0.17 against 0.05 N from 0.30 to 0.35 rad.)
    let (first, second) = ((0.0, 0.002), (0.0, 0.004));
    let far_end = |(angle, pull): (f64, f64)| -> Vec<(usize, Vector3<f64>)> {
        ends.iter()
            .filter(|&&node| lattice.nodes()[node].z > 0.03)
            .map(|&node| {
                let p = lattice.nodes()[node];
                let (sin, cos) = angle.sin_cos();
                (
                    node,
                    Vector3::new(p.x * cos - p.y * sin, p.x * sin + p.y * cos, p.z + pull),
                )
            })
            .collect()
    };
    let largest_force = |x: &[Vector3<f64>]| -> Result<f64, SolidError> {
        let state = system.evaluate(x, None, Curvature::Exact)?;
        Ok(state
            .gradient
            .iter()
            .zip(&held)
            .flat_map(|(g, flags)| (0..3).filter(|&a| !flags[a]).map(move |a| g[a].abs()))
            .fold(0.0, f64::max))
    };
    let mut start = lattice.nodes().to_vec();
    for (node, target) in far_end(first) {
        start[node] = target;
    }
    let path = PathOptions::default();
    let report = minimise_with(
        &system,
        &mut start,
        &held,
        &loads,
        &options,
        &path,
        &mut Factorisation::default(),
    )?;
    assert!(report.converged);
    let targets = far_end(second);
    let mut jumped = start.clone();
    for (node, target) in &targets {
        jumped[*node] = *target;
    }
    let mut predicted = economy::bound_predictor(&system, &start, &targets, &held, &loads, false)
        .ok_or("no prediction")?;
    for (node, target) in &targets {
        assert_eq!(predicted[*node], *target);
    }
    let (before, after) = (largest_force(&jumped)?, largest_force(&predicted)?);
    println!("largest force: bound nodes moved alone {before:.3e} N, predicted {after:.3e} N");
    assert!(after < 0.2 * before, "{after} against {before}");
    let mut reports = Vec::new();
    for x in [&mut jumped, &mut predicted] {
        reports.push(minimise_with(
            &system,
            x,
            &held,
            &loads,
            &options,
            &path,
            &mut Factorisation::default(),
        )?);
    }
    println!(
        "iterations: from the moved shape {}, from the prediction {}",
        reports[0].iterations, reports[1].iterations
    );
    assert!(reports.iter().all(|report| report.converged));
    assert!(reports[1].iterations < reports[0].iterations);
    let apart = jumped
        .iter()
        .zip(&predicted)
        .map(|(a, b)| (a - b).norm())
        .fold(0.0, f64::max);
    assert!(apart < 1e-7, "{apart} m");
    Ok(())
}

#[test]
fn a_tied_bar_pulled_at_its_ends_balances_with_its_tied_nodes_in_place() -> TestResult {
    let (lattice, aggregation) = bar(0.013, 0.005)?;
    let ends = lattice.nodes_where(|p| p.z < 1e-9 || p.z > 0.06 - 1e-9);
    let aggregation_kept = Aggregation::of(&lattice, &ends)?;
    assert!(aggregation_kept.extension.tied().len() < aggregation.extension.tied().len());
    let solid = lattice
        .solid(vec![material()], |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        })?
        .with_extension(aggregation_kept.extension.clone())?;
    let mut x = lattice.nodes().to_vec();
    let mut held: Vec<Held> = vec![[false; 3]; x.len()];
    for &node in &ends {
        held[node] = [true; 3];
        if x[node].z > 0.03 {
            x[node].z += 0.006;
        }
    }
    let loads = vec![Vector3::zeros(); x.len()];
    let report = equilibrium(
        &solid,
        &mut x,
        &held,
        &loads,
        &[0.0],
        &NewtonOptions {
            force_tolerance: 1e-6,
            max_iterations: 50,
            linear_tolerance: 1e-12,
            max_linear_iterations: 20_000,
        },
    )?;
    assert!(report.converged, "{report:?}");
    let mut placed = x.clone();
    aggregation_kept.extension.place(&mut placed);
    let off = placed
        .iter()
        .zip(&x)
        .map(|(a, b)| (a - b).norm())
        .fold(0.0, f64::max);
    assert!(off < 1e-15, "{off} m");
    // The forces on the two ends balance.
    let mut state = solid.assemble(&x, &[0.0], None)?;
    solid.carry(&mut state.gradient);
    let (mut low, mut high) = (0.0, 0.0);
    for &node in &ends {
        if lattice.nodes()[node].z > 0.03 {
            high += state.gradient[node].z;
        } else {
            low += state.gradient[node].z;
        }
    }
    assert!(
        high > 0.0 && (high + low).abs() < 1e-5 * high,
        "{low} N and {high} N"
    );

    // Holding a tied node is refused.
    let tied_node = aggregation.extension.tied()[0].node;
    let tied_solid = lattice
        .solid(vec![material()], |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        })?
        .with_extension(aggregation.extension.clone())?;
    let mut held = vec![[false; 3]; x.len()];
    held[tied_node] = [true, false, false];
    let refused = equilibrium(
        &tied_solid,
        &mut lattice.nodes().to_vec(),
        &held,
        &vec![Vector3::zeros(); x.len()],
        &[0.0],
        &NewtonOptions {
            force_tolerance: 1e-6,
            max_iterations: 5,
            linear_tolerance: 1e-12,
            max_linear_iterations: 100,
        },
    );
    assert!(matches!(refused, Err(SolidError::HeldTiedNode { node }) if node == tied_node));
    Ok(())
}

#[test]
fn a_bar_thinner_than_a_cube_has_no_root_and_keeps_every_node_free() -> TestResult {
    // 6 mm across on 5 mm cubes: no cube is whole, as in a tendon, so
    // nothing is tied and the body is as it is without the method.
    let (_, aggregation) = bar(0.003, 0.005)?;
    assert_eq!(aggregation.interior_count(), 0);
    assert_eq!(aggregation.unreached_count(), aggregation.roots.len());
    assert!(aggregation.extension.is_empty());
    Ok(())
}

#[test]
fn an_extension_refuses_a_master_that_is_itself_tied() {
    let entry = |node: usize, masters: [usize; 8]| TiedNode {
        node,
        masters,
        weights: [0.125; 8],
    };
    assert_eq!(
        Extension::new(
            10,
            vec![
                entry(8, [0, 1, 2, 3, 4, 5, 6, 7]),
                entry(9, [8, 1, 2, 3, 4, 5, 6, 7])
            ]
        ),
        Err(ExtensionError::MasterTied { node: 9, master: 8 })
    );
    assert_eq!(
        Extension::new(
            10,
            vec![
                entry(8, [0, 1, 2, 3, 4, 5, 6, 7]),
                entry(8, [0, 1, 2, 3, 4, 5, 6, 7])
            ]
        ),
        Err(ExtensionError::TiedTwice { node: 8 })
    );
    let mut uneven = entry(8, [0, 1, 2, 3, 4, 5, 6, 7]);
    uneven.weights[0] = 0.5;
    assert_eq!(
        Extension::new(10, vec![uneven]),
        Err(ExtensionError::InvalidWeights { node: 8 })
    );
}
