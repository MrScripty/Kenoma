//! One volume law per aggregate (`biomech::tissue::solid::Solid::with_aggregates`;
//! lane S1 after R34a, `docs/plans/accurate-arm-baseline/reports/r34a-traction-recovery.md`,
//! section 6 step 3): a root cube and the cut cubes joined to it share one
//! mean volume ratio and one volume energy. Checked here: the energy is
//! unchanged by a uniform deformation (every cube then has the same volume
//! ratio), its forces and stiffness are its derivatives through the ties,
//! the positive stiffness formed from the kept bricks is the evaluated one
//! bit for bit, a body without groups is the plain body bit for bit, and the
//! recovered pressure is one per aggregate.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::tissue::extension::Aggregation;
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::solid::{Curvature, Material, Solid, SolidError};
use biomech::tissue::sparse::BlockMatrix;
use biomech::tissue::stress;
use biomech::tissue::system::{KeptStiffness, System};
use nalgebra::{Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// A round bar 26 mm across and 60 mm long on 5 mm cubes, its outer nodes
/// tied (as `tests/tissue_extension.rs` builds it).
fn bar() -> Result<(Lattice, Aggregation), Box<dyn Error>> {
    let heights = tissue_shapes::evenly(0.0, 0.06, 13);
    let mesh = tissue_shapes::revolved(&heights, |_| 0.013, 64)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(0.005))?;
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

fn solids(lattice: &Lattice, aggregation: &Aggregation) -> Result<(Solid, Solid), Box<dyn Error>> {
    let tissue = |_| CellTissue {
        material: 0,
        fibre: Vector3::z(),
        activation_group: 0,
    };
    let plain = lattice
        .solid(vec![material()], tissue)?
        .with_extension(aggregation.extension.clone())?;
    let shared = lattice
        .solid(vec![material()], tissue)?
        .with_extension(aggregation.extension.clone())?
        .with_aggregates(&aggregation.roots)?;
    Ok((plain, shared))
}

/// A shape away from the reference with the tied nodes in their places.
fn bent(lattice: &Lattice, aggregation: &Aggregation) -> Vec<Vector3<f64>> {
    let mut x: Vec<Vector3<f64>> = lattice
        .nodes()
        .iter()
        .map(|p| p + Vector3::new(0.02 * p.z, 0.0, 0.05 * p.z + 3.0 * p.x * p.x))
        .collect();
    aggregation.extension.place(&mut x);
    x
}

#[test]
fn the_bar_has_aggregates_of_several_cubes_and_every_cube_is_in_at_most_one() -> TestResult {
    let (lattice, aggregation) = bar()?;
    let (_, shared) = solids(&lattice, &aggregation)?;
    let groups = shared.volume_groups();
    assert!(!groups.is_empty());
    let mut seen = vec![0_usize; lattice.cells().len()];
    for group in &groups {
        assert!(group.len() >= 2);
        let root = group[0];
        assert_eq!(aggregation.roots[root], Some(root));
        for &cube in group.iter() {
            assert_eq!(aggregation.roots[cube], Some(root));
            seen[cube] += 1;
        }
    }
    assert!(seen.iter().all(|&n| n <= 1));
    println!(
        "{} cubes, {} roots, {} aggregates of several cubes holding {} cubes",
        lattice.cells().len(),
        aggregation.interior_count(),
        groups.len(),
        seen.iter().sum::<usize>()
    );
    Ok(())
}

#[test]
fn a_uniform_deformation_stores_the_same_energy_with_one_volume_law_per_aggregate() -> TestResult {
    // Every cube of a uniformly deformed body has the same volume ratio, so
    // the aggregates' laws sum to the cubes' own.
    let (lattice, aggregation) = bar()?;
    let (plain, shared) = solids(&lattice, &aggregation)?;
    let f = Matrix3::new(1.04, 0.02, -0.01, 0.0, 0.97, 0.03, 0.01, -0.02, 1.02);
    let x: Vec<Vector3<f64>> = lattice.nodes().iter().map(|p| f * p).collect();
    let a = plain.assemble(&x, &[0.0], None)?;
    let b = shared.assemble(&x, &[0.0], None)?;
    assert!(
        (a.energy - b.energy).abs() < 1e-10 * a.energy.abs(),
        "{} against {}",
        a.energy,
        b.energy
    );
    let scale = a.gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
    for (p, q) in a.gradient.iter().zip(&b.gradient) {
        assert!((p - q).norm() < 1e-9 * scale);
    }
    Ok(())
}

#[test]
fn the_forces_and_stiffness_are_the_derivatives_of_the_aggregates_energy() -> TestResult {
    let (lattice, aggregation) = bar()?;
    let (_, shared) = solids(&lattice, &aggregation)?;
    let mut system = System::new();
    let activations = [0.0];
    system.add_body(&shared, &activations, None);
    let extension = system.extension();
    let x = bent(&lattice, &aggregation);
    let mut stiffness = system.stiffness_pattern();
    let state = system.evaluate(&x, Some(&mut stiffness), Curvature::Exact)?;
    let mut step: Vec<Vector3<f64>> = (0..x.len())
        .map(|node| {
            let t = node as f64;
            Vector3::new((0.3 * t).sin(), (0.7 * t).cos(), (1.1 * t).sin()) * 1e-7
        })
        .collect();
    extension.place(&mut step);
    let at =
        |s: f64| -> Vec<Vector3<f64>> { x.iter().zip(&step).map(|(p, d)| p + d * s).collect() };
    // The energy's change along the step against the forces.
    let up = system.evaluate(&at(1.0), None, Curvature::Exact)?;
    let down = system.evaluate(&at(-1.0), None, Curvature::Exact)?;
    let numeric = (up.energy - down.energy) / 2.0;
    let exact: f64 = state
        .gradient
        .iter()
        .zip(&step)
        .map(|(g, d)| g.dot(d))
        .sum();
    assert!(
        (numeric - exact).abs() < 1e-6 * exact.abs(),
        "{numeric} against {exact}"
    );
    // The forces' change against the stiffness.
    let predicted = stiffness.multiply(&step);
    let (mut worst, mut scale): (f64, f64) = (0.0, 0.0);
    for (node, predicted) in predicted.iter().enumerate() {
        if extension.is_tied(node) {
            continue;
        }
        let change = (up.gradient[node] - down.gradient[node]) / 2.0;
        worst = worst.max((change - predicted).norm());
        scale = scale.max(change.norm());
    }
    assert!(worst < 1e-5 * scale, "{worst} against {scale}");
    Ok(())
}

#[test]
fn the_positive_stiffness_from_the_kept_bricks_is_the_evaluated_one_with_aggregates() -> TestResult
{
    let (lattice, aggregation) = bar()?;
    let (_, shared) = solids(&lattice, &aggregation)?;
    let mut system = System::new();
    let activations = [0.0];
    system.add_body(&shared, &activations, None);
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
        .collect();
    system.extension().place(&mut x);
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
    Ok(())
}

#[test]
fn a_body_whose_aggregates_are_single_cubes_is_the_plain_body_bit_for_bit() -> TestResult {
    let (lattice, aggregation) = bar()?;
    let (plain, _) = solids(&lattice, &aggregation)?;
    // Every cube its own root: no group of several cubes.
    let own: Vec<Option<usize>> = (0..lattice.cells().len()).map(Some).collect();
    let alone = lattice
        .solid(vec![material()], |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        })?
        .with_extension(aggregation.extension.clone())?
        .with_aggregates(&own)?;
    assert!(!alone.has_aggregates());
    let x = bent(&lattice, &aggregation);
    let mut k1 = plain.stiffness_pattern();
    let mut k2 = alone.stiffness_pattern();
    let a = plain.assemble(&x, &[0.0], Some(&mut k1))?;
    let b = alone.assemble(&x, &[0.0], Some(&mut k2))?;
    assert_eq!(a.energy.to_bits(), b.energy.to_bits());
    for (p, q) in a.gradient.iter().zip(&b.gradient) {
        for axis in 0..3 {
            assert_eq!(p[axis].to_bits(), q[axis].to_bits());
        }
    }
    // A root that is not its own root is refused.
    let mut wrong = aggregation.roots.clone();
    let cut = (0..wrong.len())
        .find(|&cube| wrong[cube].is_some_and(|root| root != cube))
        .ok_or("no cut cube")?;
    let root = wrong[cut].ok_or("no root")?;
    wrong[root] = Some(cut);
    assert!(matches!(
        lattice
            .solid(vec![material()], |_| CellTissue {
                material: 0,
                fibre: Vector3::z(),
                activation_group: 0,
            })?
            .with_aggregates(&wrong),
        Err(SolidError::InvalidRoot { .. })
    ));
    Ok(())
}

#[test]
fn the_cubes_of_an_aggregate_carry_its_one_pressure() -> TestResult {
    let (lattice, aggregation) = bar()?;
    let (plain, shared) = solids(&lattice, &aggregation)?;
    let x = bent(&lattice, &aggregation);
    let own = stress::sample(&plain, &x, &[0.0], None)?;
    let one = stress::sample(&shared, &x, &[0.0], None)?;
    for group in shared.volume_groups() {
        let pressure = one.elements[group[0]].pressure;
        let (mut current, mut reference) = (0.0, 0.0);
        for &cube in group {
            assert_eq!(one.elements[cube].pressure.to_bits(), pressure.to_bits());
            // the brick's own volume ratio is unchanged
            assert_eq!(
                one.elements[cube].volume_ratio.to_bits(),
                own.elements[cube].volume_ratio.to_bits()
            );
            // its weighted tissue volume
            let volume: f64 = shared.point_volumes(cube).iter().sum();
            reference += volume;
            current += volume * own.elements[cube].volume_ratio;
        }
        let theta: f64 = current / reference;
        let expected = -1.0e6 * theta.ln() / theta;
        assert!((pressure - expected).abs() < 1e-9 * expected.abs().max(1.0));
    }
    // A cube in no group keeps its own.
    for cube in 0..lattice.cells().len() {
        if shared.volume_groups().iter().all(|g| !g.contains(&cube)) {
            assert_eq!(
                one.elements[cube].pressure.to_bits(),
                own.elements[cube].pressure.to_bits()
            );
        }
    }
    Ok(())
}

#[test]
fn a_system_reports_the_failing_body_of_several_with_aggregates() -> TestResult {
    // Two aggregated bodies, a brick of the second turned inside out: the
    // system reports the second body's own error, with and without the
    // stiffness, and not a miscount of the first body's bricks (the
    // threaded evaluation finds the failing brick first and evaluates no
    // other).
    let (lattice, aggregation) = bar()?;
    let (_, shared) = solids(&lattice, &aggregation)?;
    let mut system = System::new();
    let activations = [0.0];
    system.add_body(&shared, &activations, None);
    system.add_body(&shared, &activations, None);
    let mut x: Vec<Vector3<f64>> = bent(&lattice, &aggregation);
    x.extend(bent(&lattice, &aggregation));
    let second = shared.node_count();
    let nodes = shared.elements()[shared.elements().len() / 2].nodes;
    x[second + nodes[0]] = x[second + nodes[7]] + Vector3::new(1e-3, 1e-3, 1e-3);
    let alone = shared
        .assemble(&x[second..], &activations, None)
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
