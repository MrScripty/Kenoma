//! The contact terms evaluated on the GPU (feature `cuda`, lane GPU4)
//! against each term's own evaluation on the CPU: the bones' contact (a
//! body's surface points against a rigid obstacle's signed distance, read
//! through the smooth interpolant, with pressures), the muscles' (a body's
//! points held against the planes of another body's triangles), and the
//! tethers between them (the saturating shear towards an anchor); lane
//! GPU6 added the bonded interface, the frictionless one on held pairings
//! (the deep fascia's slides in the arm) and the sliding ones on held
//! pairings (the arm's sliding pair laws). The loose sliding law is held to
//! the tether's bound: its shear uses the device's `tanh`, and its blocks
//! add the shear's and the tied normal's parts in the other order.
//!
//! With no tied nodes the two contacts' energy, forces and blocks are the
//! CPU's bit for bit: the device repeats every operation in the Rust's
//! order. The tether's law uses `tanh`, `exp` and `log1p`, whose device
//! versions may differ from the host's in the last digit, so it agrees to
//! a few parts in 10¹⁶ of the largest value instead.
//! With tied nodes the forces are still the CPU's bit for bit, and the
//! blocks over the unknowns are the CPU's matrix spread over them (checked
//! through the energy norm of shapes the tied nodes follow, to rounding).
//! Without a CUDA device the tests say so and pass: there is nothing to
//! compare.

#![cfg(feature = "cuda")]
#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::collections::BTreeMap;
use std::error::Error;

use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::tissue::contact::{
    Augmented, ContactSettings, ContactSurface, ObstacleContact, RigidObstacle, Smooth,
};
use biomech::tissue::extension::Aggregation;
use biomech::tissue::interface::{
    InterfaceLaw, InterfacePatch, InterfaceSettings, SharedInterface, Tangential,
};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::mesh_contact::{CarriedMesh, MeshContact, SampleSurface};
use biomech::tissue::solid::{Curvature, Material, Solid};
use biomech::tissue::sparse::BlockMatrix;
use biomech::tissue::system::{EnergyTerm, System};
use nalgebra::{Matrix3, Rotation3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;
/// A term's energy, forces and blocks on the CPU.
type TermOnCpu = (f64, Vec<Vector3<f64>>, BlockMatrix);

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

/// The term's energy, forces and blocks on the CPU, alone.
fn on_the_cpu(
    term: &dyn EnergyTerm,
    x: &[Vector3<f64>],
    curvature: Curvature,
) -> Result<TermOnCpu, Box<dyn Error>> {
    let mut gradient = vec![Vector3::zeros(); x.len()];
    let mut matrix = BlockMatrix::for_elements::<[usize; 0]>(x.len(), &[]);
    let energy = term.accumulate(x, &mut gradient, Some(&mut matrix), curvature)?;
    Ok((energy, gradient, matrix))
}

/// The blocks of `matrix` that hold anything, by row and column.
fn nonzero(matrix: &BlockMatrix) -> BTreeMap<(usize, usize), Matrix3<f64>> {
    matrix
        .blocks()
        .filter(|(_, _, block)| block.iter().any(|&value| value != 0.0))
        .map(|(row, column, block)| ((row, column), *block))
        .collect()
}

/// Two bodies with a ball against the first and the second pressed into
/// it, and the shape to evaluate them at; then each term on the GPU
/// against the same term on the CPU, with `tied` the first body's outer
/// nodes tied.
fn compare(tied: bool) -> TestResult {
    if biomech_device_missing() {
        return Ok(());
    }
    // Body A: a block of 20 × 20 × 10 mm on 4 mm cubes; body B: a block of
    // 10 × 10 × 6 mm on 2.5 mm cubes whose lower face lies 1 mm inside A's
    // upper face; a ball of radius 8 mm whose lowest point lies 2.5 mm
    // inside A's upper face.
    let a_mesh =
        tissue_shapes::box_surface(Vector3::zeros(), Vector3::new(0.02, 0.02, 0.01), [8, 8, 4])?;
    let a_lattice = Lattice::from_surface(&a_mesh, &LatticeSettings::with_spacing(0.004))?;
    let a_count = a_lattice.nodes().len();
    let a_embedded = a_lattice.embed_surface(&a_mesh)?;
    let a_surface = ContactSurface::new(&a_lattice, &a_embedded, 0);
    let a_carried = CarriedMesh::new(a_surface.points.clone(), a_mesh.triangles().to_vec());
    let b_mesh = tissue_shapes::box_surface(
        Vector3::new(0.005, 0.006, 0.009),
        Vector3::new(0.01, 0.01, 0.006),
        [8, 8, 4],
    )?;
    let b_lattice = Lattice::from_surface(&b_mesh, &LatticeSettings::with_spacing(0.0025))?;
    let b_surface = ContactSurface::new(&b_lattice, &b_lattice.embed_surface(&b_mesh)?, a_count);
    let b_samples = SampleSurface::from_contact(&b_surface);
    let ball = SignedDistanceGrid::build(
        &tissue_shapes::sphere(0.008, 32, 64)?,
        &SdfSettings {
            spacing: 0.001,
            padding: 0.004,
            narrow_band: None,
        },
    )?;
    let a_solid = solid(&a_lattice, tied)?;
    let b_solid = solid(&b_lattice, false)?;
    let mut reference: Vec<Vector3<f64>> = a_lattice.nodes().to_vec();
    reference.extend_from_slice(b_lattice.nodes());
    let mut x = shaken(&reference, 2.0e-4, 0.0);
    if let Some(extension) = a_solid.extension() {
        extension.place(&mut x[..a_count]);
    }

    // The bones' contact, with pressures on some of the points.
    let obstacle_multipliers: Vec<f64> = (0..a_surface.points.len())
        .map(|point| {
            if point % 3 == 0 {
                2.0e4 * (point % 7) as f64
            } else {
                0.0
            }
        })
        .collect();
    let obstacle = Augmented {
        contact: Smooth(ObstacleContact {
            surface: &a_surface,
            obstacle: RigidObstacle {
                distance: &ball,
                rotation: *Rotation3::from_euler_angles(0.3, -0.2, 0.5).matrix(),
                translation: Vector3::new(0.0101, 0.0098, 0.0155),
            },
            settings: ContactSettings {
                stiffness: 1.0e8,
                offset: 1.0e-4,
            },
        }),
        multipliers: &obstacle_multipliers,
    };
    // The muscles' contact: B's points held against A's planes, taken at
    // the reference shape, with pressures on some of them.
    let settings = ContactSettings {
        stiffness: 1.0e8,
        offset: 0.0,
    };
    let free = MeshContact {
        surface: &b_samples,
        other: &a_carried,
        settings,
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
    assert!(planes.len() > 20, "{} planes", planes.len());
    // The tether: B's points anchored on A's surface at rest.
    let tether = SharedInterface::pair(
        &b_samples.points,
        InterfacePatch {
            vertices: a_surface.points.clone(),
            triangles: a_mesh.triangles().to_vec(),
            closed: true,
        },
        &reference,
        InterfaceSettings {
            law: InterfaceLaw::loose_tether(),
            stiffness: 1.0e6,
            reach: 0.004,
        },
    )?;
    assert!(
        tether.points.len() > 20,
        "{} tethered points",
        tether.points.len()
    );
    // Lane GPU6: the same points bonded to their anchors, and held without
    // friction against the planes through their closest points at rest
    // (the deep fascia's two laws in the arm).
    let pair_with = |law: InterfaceLaw| {
        SharedInterface::pair(
            &b_samples.points,
            InterfacePatch {
                vertices: a_surface.points.clone(),
                triangles: a_mesh.triangles().to_vec(),
                closed: true,
            },
            &reference,
            InterfaceSettings {
                law,
                stiffness: 1.0e8,
                reach: 0.004,
            },
        )
    };
    let bonded = pair_with(InterfaceLaw::Bonded)?;
    let mut touching = pair_with(InterfaceLaw::Touching)?;
    touching.renew(&reference)?;
    // And sliding on held pairings, free and with the loose tissue's
    // saturating shear (the arm's sliding pair laws), a few points left
    // unpaired (they keep the shear alone).
    let mut free = pair_with(InterfaceLaw::Sliding(Tangential::Free))?;
    free.renew(&reference)?;
    let mut sliding = pair_with(InterfaceLaw::Sliding(Tangential::loose_tissue()))?;
    sliding.renew(&reference)?;
    if let Some(held) = sliding.held.as_mut() {
        for pairing in held.iter_mut().step_by(7) {
            *pairing = None;
        }
    }

    for (name, term, exact) in [
        ("obstacle", &obstacle as &dyn EnergyTerm, true),
        ("mesh", &mesh as &dyn EnergyTerm, true),
        ("tether", &tether as &dyn EnergyTerm, false),
        ("bonded", &bonded as &dyn EnergyTerm, true),
        ("touching", &touching as &dyn EnergyTerm, true),
        ("sliding, free", &free as &dyn EnergyTerm, true),
        ("sliding, loose", &sliding as &dyn EnergyTerm, false),
    ] {
        let mut system = System::new();
        system.add_body(&a_solid, &[], None);
        system.add_body(&b_solid, &[], None);
        system.add_term(term);
        for curvature in [Curvature::Exact, Curvature::Positive] {
            let (energy, gradient, matrix) = on_the_cpu(term, &x, curvature)?;
            let parts = system.device_contact_parts(&x, curvature)?;
            let device_energy = parts.energies[0].ok_or("the term was not on the device")?;
            println!(
                "{name} ({curvature:?}, tied {tied}): energy {energy:e} on the CPU, \
                 {device_energy:e} on the GPU; {} blocks",
                parts.blocks.len()
            );
            assert!(!parts.blocks.is_empty(), "{name}: nothing presses");
            let gpu: BTreeMap<(usize, usize), Matrix3<f64>> = parts
                .blocks
                .iter()
                .map(|(row, column, block)| ((*row, *column), *block))
                .collect();
            if !exact {
                // To the last digits of the law's functions.
                let largest_force = gradient.iter().map(|g| g.amax()).fold(0.0, f64::max);
                let force_error = gradient
                    .iter()
                    .zip(&parts.forces)
                    .map(|(a, b)| (a - b).amax())
                    .fold(0.0, f64::max);
                println!(
                    "  energy differs by {:e}, forces by {:e} of the largest",
                    (energy - device_energy).abs() / energy.abs(),
                    force_error / largest_force
                );
                assert!(
                    (energy - device_energy).abs() <= 1e-14 * energy.abs(),
                    "{name}: energy"
                );
                assert!(force_error <= 1e-13 * largest_force, "{name}: forces");
                if !tied {
                    let cpu = nonzero(&matrix);
                    let largest = cpu.values().map(|b| b.amax()).fold(0.0, f64::max);
                    let mut error = 0.0_f64;
                    for (key, a) in &cpu {
                        let b = gpu.get(key).copied().unwrap_or_else(Matrix3::zeros);
                        error = error.max((a - b).amax());
                    }
                    for (key, b) in &gpu {
                        if !cpu.contains_key(key) {
                            error = error.max(b.amax());
                        }
                    }
                    println!("  blocks differ by {:e} of the largest", error / largest);
                    assert!(error <= 1e-13 * largest, "{name}: blocks");
                    continue;
                }
            } else {
                assert_eq!(energy.to_bits(), device_energy.to_bits(), "{name}: energy");
                for (node, (cpu, gpu)) in gradient.iter().zip(&parts.forces).enumerate() {
                    for axis in 0..3 {
                        assert_eq!(
                        cpu[axis].to_bits(),
                        gpu[axis].to_bits(),
                        "{name}: force at node {node} axis {axis}: {} on the CPU, {} on the GPU",
                        cpu[axis],
                        gpu[axis]
                    );
                    }
                }
            }
            if !tied {
                let cpu = nonzero(&matrix);
                let keys: std::collections::BTreeSet<(usize, usize)> =
                    cpu.keys().chain(gpu.keys()).copied().collect();
                for key in keys {
                    let a = cpu.get(&key).copied().unwrap_or_else(Matrix3::zeros);
                    let b = gpu.get(&key).copied().unwrap_or_else(Matrix3::zeros);
                    for (u, v) in a.iter().zip(b.iter()) {
                        assert_eq!(
                            u.to_bits(),
                            v.to_bits(),
                            "{name}: block {key:?}: {a} on the CPU, {b} on the GPU"
                        );
                    }
                }
                continue;
            }
            // Over the unknowns: uᵀ K u for shapes whose tied nodes follow
            // their masters is the same on the CPU's full matrix and the
            // GPU's spread one.
            let extension = a_solid.extension().ok_or("no extension")?;
            for phase in [0.0, 3.0, 11.0] {
                let mut u = shaken(&vec![Vector3::zeros(); x.len()], 1.0, phase);
                extension.place(&mut u[..a_count]);
                let quadratic = |blocks: &mut dyn Iterator<Item = (usize, usize, Matrix3<f64>)>| {
                    blocks
                        .map(|(row, column, block)| u[row].dot(&(block * u[column])))
                        .sum::<f64>()
                };
                let full = quadratic(&mut matrix.blocks().map(|(r, c, b)| (r, c, *b)));
                let spread = quadratic(&mut parts.blocks.iter().copied());
                let scale = matrix
                    .blocks()
                    .map(|(_, _, block)| block.abs().max())
                    .fold(0.0, f64::max)
                    * u.iter().map(|v| v.norm_squared()).sum::<f64>();
                println!("  uᵀ K u: {full:e} full, {spread:e} over the unknowns");
                assert!(
                    (full - spread).abs() <= 1e-12 * scale,
                    "{name}: {full} on the CPU's matrix, {spread} on the GPU's"
                );
            }
        }
    }
    Ok(())
}

/// Whether there is no CUDA device to compare with (said, so that the
/// tests pass without one).
fn biomech_device_missing() -> bool {
    match biomech::tissue::backend::check(biomech::tissue::backend::SolverBackend::Cuda) {
        Ok(()) => false,
        Err(error) => {
            println!("no CUDA device ({error}); nothing to compare");
            true
        }
    }
}

#[test]
fn the_gpu_evaluates_the_contact_terms_as_the_cpu_does() -> TestResult {
    compare(false)
}

#[test]
fn the_gpu_spreads_the_contact_terms_over_the_unknowns() -> TestResult {
    compare(true)
}
