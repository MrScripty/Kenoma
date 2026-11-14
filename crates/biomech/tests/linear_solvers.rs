//! The two ways the simulator solves the tissue's linear systems, compared
//! on one block as its bulk modulus is raised: conjugate gradients, whose
//! iteration count climbs, and sparse Cholesky factorisation, which is
//! indifferent. Native builds only: the direct solver is not built for the
//! browser.

#![cfg(not(target_arch = "wasm32"))]
#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::time::Instant;

use biomech::tissue::direct;
use biomech::tissue::solid::{Material, Solid};
use biomech::tissue::sparse::{conjugate_gradient, BlockMatrix, Held};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

/// The block: 2 cm square and 4 cm long, in 8 × 8 × 16 bricks.
const SIZE: [f64; 3] = [0.02, 0.02, 0.04];
const BRICKS: [usize; 3] = [8, 8, 16];
/// Shear modulus, in pascals, and the pull on the top face, in newtons.
const SHEAR: f64 = 3.0e3;
const PULL: f64 = 0.1;

/// The linear system of the block's first Newton step under a gentle pull.
struct System {
    stiffness: BlockMatrix,
    loads: Vec<Vector3<f64>>,
    held: Vec<Held>,
    /// Index of the top corner farthest from the three smooth walls.
    corner: usize,
}

/// The block standing on a smooth table against two smooth walls, pulled
/// evenly on its top face, with bulk modulus `ratio` times the shear modulus.
fn system(ratio: f64) -> Result<System, Box<dyn Error>> {
    let [nx, ny, nz] = BRICKS;
    let material = Material {
        shear_modulus: SHEAR,
        bulk_modulus: SHEAR * ratio,
        fibre_law: None,
    };
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::from(SIZE),
        BRICKS,
        material,
        Vector3::z(),
    )?;
    let mut stiffness = solid.stiffness_pattern();
    solid.assemble(solid.reference(), &[], Some(&mut stiffness))?;
    let node = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
    let mut held = vec![[false; 3]; solid.node_count()];
    let mut loads = vec![Vector3::zeros(); solid.node_count()];
    for k in 0..=nz {
        for j in 0..=ny {
            for i in 0..=nx {
                held[node(i, j, k)] = [i == 0, j == 0, k == 0];
            }
        }
    }
    for j in 0..ny {
        for i in 0..nx {
            for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                loads[node(i + di, j + dj, nz)].z += PULL / (4 * nx * ny) as f64;
            }
        }
    }
    Ok(System {
        stiffness,
        loads,
        held,
        corner: node(nx, ny, nz),
    })
}

#[test]
fn conjugate_gradients_slow_as_the_bulk_modulus_rises_and_factorisation_does_not() -> TestResult {
    let mut iterations = Vec::new();
    for ratio in [1.0, 100.0, 31_623.0] {
        let block = system(ratio)?;
        let unknowns = block.held.iter().flatten().filter(|held| !**held).count();
        let clock = Instant::now();
        let (iterated, report) =
            conjugate_gradient(&block.stiffness, &block.loads, &block.held, 1e-8, 200_000);
        let iterating = clock.elapsed();
        let clock = Instant::now();
        let factored = direct::solve(&block.stiffness, &block.loads, &block.held)
            .ok_or("the stiffness could not be factorised")?;
        let factoring = clock.elapsed();
        println!(
            "bulk ÷ shear {ratio}: {unknowns} unknowns; conjugate gradients {} iterations in \
             {:.0} ms; factorisation {:.0} ms",
            report.iterations,
            iterating.as_secs_f64() * 1e3,
            factoring.as_secs_f64() * 1e3,
        );
        assert!(!report.truncated && report.relative_residual <= 1e-8);
        assert_eq!(unknowns, 3744);
        // The two methods find the same displacements.
        let largest = factored.iter().map(Vector3::norm).fold(0.0, f64::max);
        for (a, b) in iterated.iter().zip(&factored) {
            assert!((a - b).norm() < 1e-6 * largest);
        }
        // And both find the stretch small-strain elasticity gives a bar
        // pulled along its length with free sides: σ (3κ + μ) / (9κμ) per
        // unit length, for stress σ, bulk modulus κ and shear modulus μ.
        let stress = PULL / (SIZE[0] * SIZE[1]);
        let bulk = SHEAR * ratio;
        let stretch = stress * (3.0 * bulk + SHEAR) / (9.0 * bulk * SHEAR) * SIZE[2];
        assert!((factored[block.corner].z / stretch - 1.0).abs() < 1e-8);
        assert!((iterated[block.corner].z / stretch - 1.0).abs() < 1e-6);
        iterations.push(report.iterations);
    }
    // Tissue as hard to squeeze as muscle (bulk modulus tens of thousands of
    // times the shear modulus) takes conjugate gradients more than twenty
    // times the iterations of tissue that squeezes as easily as it shears.
    assert!(iterations[1] > 4 * iterations[0], "{iterations:?}");
    assert!(iterations[2] > 20 * iterations[0], "{iterations:?}");
    Ok(())
}
