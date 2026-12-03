//! The blocks between bodies kept on the GPU (feature `cuda`, lane GPU5):
//! a stiffness assembled on the device whose contact blocks outside the
//! fixed pattern stay there, merged with the host's terms' blocks outside
//! it, gives in the search's operations (its product with a vector, the
//! shifts of its diagonal, its factorisation) exactly what the host gives
//! with the same matrix copied back.
//!
//! Two bodies, the first's outer nodes tied (so that its blocks are spread
//! over the nodes it follows), held apart against planes of each other's
//! triangles. The test's binary sets the GPU's
//! size thresholds to zero before anything reads them, so that the small
//! system is assembled and factorised there; it holds this one test so
//! that no other reads them first. Without a CUDA device it says so and
//! passes: there is nothing to compare.

#![cfg(feature = "cuda")]
#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::tissue::backend::{self, SolverBackend};
use biomech::tissue::contact::{ContactSettings, ContactSurface};
use biomech::tissue::extension::Aggregation;

use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::mesh_contact::{CarriedMesh, MeshContact, SampleSurface};
use biomech::tissue::solid::{Curvature, Material, Solid};
use biomech::tissue::system::System;
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

/// A block of ground substance on `lattice`, its outer nodes tied when
/// `tied`.
fn solid(lattice: &Lattice, tied: bool) -> Result<Solid, Box<dyn Error>> {
    let materials = vec![Material {
        shear_modulus: 3000.0,
        bulk_modulus: 1.0e6,
        fibre_law: None,
    }];
    let solid = lattice.solid(materials, |_| CellTissue {
        material: 0,
        fibre: Vector3::z(),
        activation_group: 0,
    })?;
    if !tied {
        return Ok(solid);
    }
    let aggregation = Aggregation::of(lattice, &[])?;
    Ok(solid
        .with_extension(aggregation.extension.clone())?
        .with_aggregates(&aggregation.roots)?)
}

fn shaken(nodes: &[Vector3<f64>], amount: f64, phase: f64) -> Vec<Vector3<f64>> {
    nodes
        .iter()
        .enumerate()
        .map(|(n, p)| {
            let n = n as f64 + phase;
            p + Vector3::new((1.3 * n).sin(), (2.1 * n).cos(), (0.7 * n).sin()) * amount
        })
        .collect()
}

#[test]
fn the_blocks_between_bodies_kept_on_the_gpu_give_the_hosts_operations() -> TestResult {
    // Every system on the GPU, however small (read once, below).
    std::env::set_var("KENOMA_CUDA_MIN_UNKNOWNS", "0");
    std::env::set_var("KENOMA_CUDA_ASSEMBLY_MIN_UNKNOWNS", "0");
    if let Err(error) = backend::check(SolverBackend::Cuda) {
        println!("no CUDA device ({error}); nothing to compare");
        return Ok(());
    }
    // Body A: 20 × 20 × 10 mm on 4 mm cubes, its outer nodes tied; body B:
    // 10 × 10 × 6 mm on 2.5 mm cubes, its lower face 1 mm inside A's upper
    // face.
    let a_mesh =
        tissue_shapes::box_surface(Vector3::zeros(), Vector3::new(0.02, 0.02, 0.01), [8, 8, 4])?;
    let a_lattice = Lattice::from_surface(&a_mesh, &LatticeSettings::with_spacing(0.004))?;
    let a_count = a_lattice.nodes().len();
    let a_surface = ContactSurface::new(&a_lattice, &a_lattice.embed_surface(&a_mesh)?, 0);
    let a_carried = CarriedMesh::new(a_surface.points.clone(), a_mesh.triangles().to_vec());
    let b_mesh = tissue_shapes::box_surface(
        Vector3::new(0.005, 0.006, 0.009),
        Vector3::new(0.01, 0.01, 0.006),
        [8, 8, 4],
    )?;
    let b_lattice = Lattice::from_surface(&b_mesh, &LatticeSettings::with_spacing(0.0025))?;
    let b_surface = ContactSurface::new(&b_lattice, &b_lattice.embed_surface(&b_mesh)?, a_count);
    let b_samples = SampleSurface::from_contact(&b_surface);
    let a_solid = solid(&a_lattice, true)?;
    let b_solid = solid(&b_lattice, false)?;
    let mut reference: Vec<Vector3<f64>> = a_lattice.nodes().to_vec();
    reference.extend_from_slice(b_lattice.nodes());
    let mut x = shaken(&reference, 2.0e-4, 0.0);
    let extension = a_solid.extension().ok_or("no extension")?;
    extension.place(&mut x[..a_count]);

    // B's points held against A's planes, some pressing. (A tether would
    // declare its couplings in the fixed pattern; the planes do not, so
    // their blocks between the bodies fall outside it.)
    let free = MeshContact {
        surface: &b_samples,
        other: &a_carried,
        settings: ContactSettings {
            stiffness: 1.0e8,
            offset: 0.0,
        },
        reach: 0.004,
        multipliers: &[],
        frozen: None,
    };
    let (planes, _) = free.freeze(&reference, &[])?;
    let plane_multipliers: Vec<f64> = (0..planes.len())
        .map(|plane| if plane % 4 == 1 { 3.0e4 } else { 0.0 })
        .collect();
    let mesh = MeshContact {
        multipliers: &plane_multipliers,
        frozen: Some(&planes),
        ..free
    };
    let mut system = System::new();
    system.add_body(&a_solid, &[], None);
    system.add_body(&b_solid, &[], None);
    system.add_term(&mesh);

    let kept = backend::on_this_thread(SolverBackend::Cuda, || {
        let mut stiffness = system.stiffness_pattern();
        system
            .evaluate(&x, Some(&mut stiffness), Curvature::Exact)
            .map(|_| stiffness)
    })?;
    let work = backend::cuda_work().unwrap_or_default();
    println!("{work}");
    assert!(
        kept.extra_block_count() > 0,
        "the bodies share no block outside the pattern"
    );
    assert!(
        !work.contains("matrices keeping them 0,"),
        "no matrix kept its blocks outside the pattern on the GPU"
    );
    let probe: Vec<Vector3<f64>> = (0..x.len())
        .map(|n| Vector3::new((n as f64 * 0.37).sin(), 1.0, -0.5 + (n % 7) as f64))
        .collect();
    let shifts = [(1, 2.0), (4, -1.0), (x.len() - 1, 1e3)];
    // On the device first, before anything copies the matrix back.
    let product = kept.multiply(&probe);
    let mut shifted = kept.clone();
    shifted.add_to_diagonal(3.5e3);
    shifted.add_identity_to_nodes(&shifts);
    let shifted_product = shifted.multiply(&probe);
    // The same on the host, with the blocks copied back.
    let mut host = system.stiffness_pattern();
    for (row, column, block) in kept.blocks() {
        host.add(row, column, block);
    }
    assert_eq!(host.extra_block_count(), kept.extra_block_count());
    let same = |a: &[Vector3<f64>], b: &[Vector3<f64>]| {
        a.iter()
            .zip(b)
            .all(|(p, q)| (0..3).all(|i| p[i].to_bits() == q[i].to_bits()))
    };
    assert!(
        same(&product, &host.multiply(&probe)),
        "the products differ"
    );
    let mut host_shifted = host.clone();
    host_shifted.add_to_diagonal(3.5e3);
    host_shifted.add_identity_to_nodes(&shifts);
    assert!(
        same(&shifted_product, &host_shifted.multiply(&probe)),
        "the shifted products differ"
    );
    // The factorisation puts the kept blocks in its values on the device;
    // the host's copy is gathered on the host: one matrix, one solution.
    let mut held = vec![[false; 3]; x.len()];
    for entry in extension.tied() {
        held[entry.node] = [true; 3];
    }
    let rhs: Vec<Vector3<f64>> = probe.iter().map(|v| v * 1e-3).collect();
    let solved = backend::on_this_thread(SolverBackend::Cuda, || {
        let solver = biomech::tissue::direct::DirectSolver::analyse(&shifted, &held)?;
        Some((
            solver.solve(&shifted, &rhs),
            solver.solve(&host_shifted, &rhs),
        ))
    });
    match solved {
        Some((Some(a), Some(b))) => assert!(same(&a, &b), "the solutions differ"),
        Some((None, None)) => println!("not positive definite on either"),
        other => panic!(
            "the two factorisations disagree: {:?}",
            other.map(|(a, b)| (a.is_some(), b.is_some()))
        ),
    }
    Ok(())
}
