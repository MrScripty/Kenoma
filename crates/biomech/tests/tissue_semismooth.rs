//! Contact solved by semismooth Newton (round P7, `tissue::semismooth`):
//! the pressures found with the displacements in one search close the gaps
//! that the penalty leaves open, and meet the complementarity condition.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::tissue::contact::{
    Augmented, ContactSettings, ContactSurface, ObstacleContact, RigidObstacle, Smooth,
    DEFAULT_PENETRATION_FRACTION,
};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::newton::{minimise, minimise_with, Factorisation, PathOptions};
use biomech::tissue::semismooth::{
    self, Complementarity, ContactLabel, LiveObstacle, Multipliers, Observer, Semismooth,
};
use biomech::tissue::solid::{Material, NewtonOptions, Solid};
use biomech::tissue::sparse::Held;
use biomech::tissue::system::System;
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

const SPACING: f64 = 0.005;
const WEIGHT: f64 = 8.0;

/// A rubber block 40 × 40 × 20 mm on 5 mm cubes, two surface points along
/// each cube edge, resting on a plate below z = 0 under `WEIGHT` newtons
/// spread over its top, held at its middle across x and y (the plate test
/// of `tests/tissue_contact.rs`).
struct Scene {
    solid: Solid,
    surface: ContactSurface,
    grid: SignedDistanceGrid,
    nodes: Vec<Vector3<f64>>,
    loads: Vec<Vector3<f64>>,
    held: Vec<Held>,
    /// A penalty sized for a twentieth of the weight's pressure, so that
    /// alone it lets the block sink twenty nominal depths.
    settings: ContactSettings,
}

fn scene() -> Result<Scene, Box<dyn Error>> {
    let size = Vector3::new(0.04, 0.04, 0.02);
    let divisions = [0, 1, 2].map(|axis| (size[axis] / SPACING).round() as usize * 2);
    let mesh = tissue_shapes::box_surface(Vector3::zeros(), size, divisions)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(SPACING))?;
    let solid = lattice.solid(
        vec![Material {
            shear_modulus: 1.0e4,
            bulk_modulus: 1.0e7,
            fibre_law: None,
        }],
        |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        },
    )?;
    let surface = ContactSurface::new(&lattice, &lattice.embed_surface(&mesh)?, 0);
    let plate = tissue_shapes::box_surface(
        Vector3::new(-0.03, -0.03, -0.02),
        Vector3::new(0.1, 0.1, 0.02),
        [1, 1, 1],
    )?;
    let grid = SignedDistanceGrid::build(
        &plate,
        &SdfSettings {
            spacing: 0.0025,
            padding: 0.01,
            narrow_band: None,
        },
    )?;
    let nodes = lattice.nodes().to_vec();
    let mut loads = vec![Vector3::zeros(); nodes.len()];
    for cell in lattice.cells() {
        let top: Vec<usize> = cell
            .nodes
            .iter()
            .copied()
            .filter(|&node| (nodes[node].z - size.z).abs() < 1e-9)
            .collect();
        for node in &top {
            loads[*node].z -= WEIGHT * SPACING * SPACING / (size.x * size.y) / top.len() as f64;
        }
    }
    let held = nodes
        .iter()
        .map(|p| [(p.x - 0.02).abs() < 1e-9, (p.y - 0.02).abs() < 1e-9, false])
        .collect();
    Ok(Scene {
        solid,
        surface,
        grid,
        nodes,
        loads,
        held,
        settings: ContactSettings::for_pressure(WEIGHT / 20.0 / (0.04 * 0.04), SPACING),
    })
}

fn options() -> NewtonOptions {
    NewtonOptions {
        force_tolerance: 1e-7,
        max_iterations: 80,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

/// What a search of the block found.
struct Found {
    x: Vec<Vector3<f64>>,
    deepest: f64,
    carried: f64,
    iterations: usize,
    /// How far the pressures miss `λ = max(0, λ − k g)`, in newtons.
    unmet: f64,
}

/// The block's balance with contact terms whose pressures the search may
/// change, the path being `options`.
fn solve_live(scene: &Scene, options_semismooth: Semismooth) -> Result<Found, Box<dyn Error>> {
    let multipliers = Multipliers::new(&[], scene.surface.points.len());
    let contact = LiveObstacle {
        contact: Smooth(ObstacleContact {
            surface: &scene.surface,
            obstacle: RigidObstacle::fixed(&scene.grid),
            settings: scene.settings,
        }),
        multipliers: &multipliers,
        observer: Observer::new(ContactLabel {
            body: 0,
            other: 0,
            bone: true,
        }),
    };
    let mut system = System::new();
    system.add_body(&scene.solid, &[], None);
    system.add_term(&contact);
    let mut x = start(scene);
    let path = PathOptions {
        semismooth: Some(options_semismooth),
        ..PathOptions::default()
    };
    let report = minimise_with(
        &system,
        &mut x,
        &scene.held,
        &scene.loads,
        &options(),
        &path,
        &mut Factorisation::default(),
    )?;
    assert!(report.converged, "{report:?}");
    let values = multipliers.values();
    let load = Augmented {
        contact: contact.contact.clone(),
        multipliers: &values,
    }
    .load(&x);
    let terms: [&dyn Complementarity; 1] = [&contact];
    let unmet = semismooth::residual(&terms, &x)?;
    Ok(Found {
        x,
        deepest: load.deepest,
        carried: -load.force.z,
        iterations: report.iterations,
        unmet,
    })
}

/// The block a tenth of a millimetre into the plate.
fn start(scene: &Scene) -> Vec<Vector3<f64>> {
    scene
        .nodes
        .iter()
        .map(|p| p - Vector3::new(0.0, 0.0, 1.0e-4))
        .collect()
}

/// The block's balance with the plain penalty.
fn solve_penalty(scene: &Scene) -> Result<Found, Box<dyn Error>> {
    let contact = Smooth(ObstacleContact {
        surface: &scene.surface,
        obstacle: RigidObstacle::fixed(&scene.grid),
        settings: scene.settings,
    });
    let mut system = System::new();
    system.add_body(&scene.solid, &[], None);
    system.add_term(&contact);
    let mut x = start(scene);
    let report = minimise(&system, &mut x, &scene.held, &scene.loads, &options())?;
    assert!(report.converged, "{report:?}");
    let load = contact.load(&x);
    Ok(Found {
        x,
        deepest: load.deepest,
        carried: -load.force.z,
        iterations: report.iterations,
        unmet: f64::NAN,
    })
}

#[test]
fn semismooth_contact_closes_the_gaps_the_penalty_leaves_open_in_one_search() -> TestResult {
    // The plain penalty lets the block sink about twenty nominal depths
    // (`tests/tissue_contact.rs`). Solved as a complementarity problem the
    // gaps close to rounding in one search, the plate carries the weight,
    // and every pressure meets `λ = max(0, λ − k g)` to the force
    // tolerance. Measured: 19.4 nominal depths in 10 iterations with the
    // penalty; 6e-6 in 6 iterations solved.
    let scene = scene()?;
    let nominal = DEFAULT_PENETRATION_FRACTION * SPACING;
    let penalty = solve_penalty(&scene)?;
    let solved = solve_live(&scene, Semismooth::default())?;
    println!(
        "penalty {:.3} nominal depths in {} iterations; semismooth {:.2e} nominal depths, {} \
         iterations, plate carries {:.9} N, complementarity residual {:.1e} N",
        penalty.deepest / nominal,
        penalty.iterations,
        solved.deepest / nominal,
        solved.iterations,
        solved.carried,
        solved.unmet
    );
    assert!(penalty.deepest > 10.0 * nominal);
    assert!(solved.deepest < 1e-3 * nominal, "{}", solved.deepest);
    assert!(
        (solved.carried - WEIGHT).abs() < 1e-5 * WEIGHT,
        "{}",
        solved.carried
    );
    assert!(solved.unmet <= 1e-7, "{}", solved.unmet);
    Ok(())
}

#[test]
fn watching_the_switching_changes_nothing_and_counts_it() -> TestResult {
    // Only watching the active set (`observe_only`) gives the plain
    // penalty's search bit for bit, and counts the points that came into
    // contact.
    let scene = scene()?;
    let penalty = solve_penalty(&scene)?;
    semismooth::take_switching();
    let watched = solve_live(&scene, Semismooth { observe_only: true })?;
    let switching = semismooth::take_switching();
    println!("{switching:?}");
    assert_eq!(penalty.iterations, watched.iterations);
    assert!(penalty.x.iter().zip(&watched.x).all(|(a, b)| a
        .iter()
        .zip(b.iter())
        .all(|(p, q)| p.to_bits() == q.to_bits())));
    assert_eq!(penalty.carried.to_bits(), watched.carried.to_bits());
    let (label, counted) = switching.first().ok_or("nothing counted")?;
    assert!(label.bone);
    // The counts are process-wide and the other test may add to them.
    assert!(
        counted.observations as usize > watched.iterations,
        "{counted:?}"
    );
    assert!(counted.entries > 0, "{counted:?}");
    Ok(())
}
