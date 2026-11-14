//! Contact between two deformable bodies against the other body's deformed
//! triangles (`biomech::tissue::mesh_contact`): its derivatives, its
//! balance, its distance on a face, and the side it reads against the
//! winding number of the closed surface.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::geometry::winding::WindingTree;
use biomech::tissue::contact::{ContactSettings, ContactSurface};
use biomech::tissue::lattice::{Lattice, LatticeSettings};
use biomech::tissue::mesh_contact::{CarriedMesh, MeshContact};
use biomech::tissue::solid::Curvature;
use biomech::tissue::sparse::BlockMatrix;
use biomech::tissue::system::EnergyTerm;
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;
/// Energy of a contact term and its gradient at every node.
type EnergyAndGradient = (f64, Vec<Vector3<f64>>);

/// A closed surface on a lattice, as the system's nodes (from
/// `node_offset`) carry it.
fn carried(
    mesh: &biomech::geometry::mesh::TriangleMesh,
    spacing: f64,
    node_offset: usize,
) -> Result<(Lattice, CarriedMesh), Box<dyn Error>> {
    let lattice = Lattice::from_surface(mesh, &LatticeSettings::with_spacing(spacing))?;
    let embedded = lattice.embed_surface(mesh)?;
    let vertices = ContactSurface::new(&lattice, &embedded, node_offset).points;
    Ok((
        lattice,
        CarriedMesh::new(vertices, mesh.triangles().to_vec()),
    ))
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
fn mesh_contact_forces_are_the_derivatives_of_its_energy_and_balance_exactly() -> TestResult {
    // Body B: a block of 20 × 20 × 10 mm (triangles 2.5 mm across) on 5 mm
    // cubes, nodes shaken by 0.3 mm. Body A: a block of 10 × 10 × 6 mm on
    // 2.5 mm cubes whose lower face lies 1 mm inside B's upper face, shaken
    // too; then the same over a corner of B. Central differences of the
    // energy against its gradient at every node of both bodies (1e-6 of the
    // largest force); the forces on A and on B equal and opposite, with no
    // net moment (1e-9 of the force times the size); the stiffness given to
    // the search positive.
    for (a_min, deepest) in [
        (Vector3::new(0.005, 0.006, 0.009), Some(0.001)),
        (Vector3::new(-0.004, -0.003, 0.0085), None),
    ] {
        let b_mesh = tissue_shapes::box_surface(
            Vector3::zeros(),
            Vector3::new(0.02, 0.02, 0.01),
            [8, 8, 4],
        )?;
        let (b_lattice, b) = carried(&b_mesh, 0.005, 0)?;
        let b_count = b_lattice.nodes().len();
        let a_mesh = tissue_shapes::box_surface(a_min, Vector3::new(0.01, 0.01, 0.006), [8, 8, 4])?;
        let a_lattice = Lattice::from_surface(&a_mesh, &LatticeSettings::with_spacing(0.0025))?;
        let a_surface =
            ContactSurface::new(&a_lattice, &a_lattice.embed_surface(&a_mesh)?, b_count);
        let mut x = shaken(b_lattice.nodes(), 3.0e-4, 0.0);
        x.extend(shaken(a_lattice.nodes(), 2.0e-4, 7.0));
        let contact = MeshContact {
            surface: &a_surface,
            other: &b,
            settings: ContactSettings {
                stiffness: 1.0e8,
                offset: 0.0,
            },
            reach: 0.004,
        };
        let evaluate = |x: &[Vector3<f64>]| -> Result<EnergyAndGradient, Box<dyn Error>> {
            let mut gradient = vec![Vector3::zeros(); x.len()];
            let energy = contact.accumulate(x, &mut gradient, None, Curvature::Exact)?;
            Ok((energy, gradient))
        };
        let (energy, gradient) = evaluate(&x)?;
        let load = contact.load(&x)?;
        assert!(energy > 0.0 && load.touching > 10, "{load:?}");
        if let Some(expected) = deepest {
            assert!(
                (load.deepest - expected).abs() < 6e-4,
                "deepest {} m",
                load.deepest
            );
        }
        let largest = gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
        let h = 1e-9;
        for node in 0..x.len() {
            for axis in 0..3 {
                let (mut plus, mut minus) = (x.clone(), x.clone());
                plus[node][axis] += h;
                minus[node][axis] -= h;
                let slope = (evaluate(&plus)?.0 - evaluate(&minus)?.0) / (2.0 * h);
                assert!(
                    (slope - gradient[node][axis]).abs() < 1e-6 * largest,
                    "node {node} axis {axis}: energy slope {slope}, gradient {}",
                    gradient[node][axis]
                );
            }
        }
        let on_b: Vector3<f64> = gradient[..b_count].iter().sum();
        let on_a: Vector3<f64> = gradient[b_count..].iter().sum();
        assert!(
            (on_a + on_b).norm() < 1e-9 * on_a.norm(),
            "{on_a:?} {on_b:?}"
        );
        let moment: Vector3<f64> = gradient.iter().zip(&x).map(|(g, p)| p.cross(g)).sum();
        assert!(moment.norm() < 1e-9 * on_a.norm() * 0.02, "{moment:?}");
        assert!((load.force + on_b).norm() < 1e-9 * on_b.norm());
        let groups: Vec<[usize; 8]> = Vec::new();
        let mut matrix = BlockMatrix::for_elements(x.len(), &groups);
        let mut scratch = vec![Vector3::zeros(); x.len()];
        contact.accumulate(&x, &mut scratch, Some(&mut matrix), Curvature::Exact)?;
        let direction: Vec<Vector3<f64>> = (0..x.len())
            .map(|n| {
                let n = n as f64;
                Vector3::new((0.9 * n).cos(), (1.7 * n).sin(), (2.9 * n).cos())
            })
            .collect();
        let product = matrix.multiply(&direction);
        let curvature: f64 = direction.iter().zip(&product).map(|(d, k)| d.dot(k)).sum();
        assert!(curvature > 0.0);
    }
    Ok(())
}

#[test]
fn the_distance_is_exact_on_a_face_and_its_side_agrees_with_the_winding_number() -> TestResult {
    // On the upper face of an undeformed block the distance is the height
    // above it (1e-12 m). On a sphere of radius 10 mm drawn with 24 bands
    // of 32 triangles, at 2000 points within 3 mm of its surface (many of
    // them closest to an edge or a vertex), the side read from the closest
    // feature's normal is the side the winding number gives.
    let block = tissue_shapes::box_surface(
        Vector3::zeros(),
        Vector3::new(0.03, 0.03, 0.01),
        [12, 12, 4],
    )?;
    let (lattice, b) = carried(&block, 0.005, 0)?;
    let nothing = ContactSurface { points: Vec::new() };
    let contact = MeshContact {
        surface: &nothing,
        other: &b,
        settings: ContactSettings {
            stiffness: 1.0,
            offset: 0.0,
        },
        reach: 0.005,
    };
    for (dx, dy, dz) in [
        (0.0, 0.0, -0.001),
        (0.0013, -0.0021, -0.0025),
        (-0.0031, 0.0017, 0.0008),
    ] {
        let point = Vector3::new(0.015 + dx, 0.015 + dy, 0.01 + dz);
        let found = contact
            .distance(lattice.nodes(), &point)
            .ok_or("beyond the reach")?;
        assert!((found - dz).abs() < 1e-12, "{found} against {dz}");
    }

    let sphere = tissue_shapes::sphere(0.010, 24, 32)?;
    let (lattice, b) = carried(&sphere, 0.004, 0)?;
    let winding = WindingTree::new(&sphere)?;
    let contact = MeshContact {
        other: &b,
        ..contact
    };
    let mut disagreements = 0;
    let mut tested = 0;
    for k in 0..2000 {
        let k = f64::from(k);
        let direction = Vector3::new((1.7 * k).sin(), (2.3 * k).cos(), (0.37 * k).sin())
            .try_normalize(1e-12)
            .ok_or("no direction")?;
        let radius = 0.010 + 0.003 * (0.91 * k).sin();
        let point = direction * radius;
        let Some(found) = contact.distance(lattice.nodes(), &point) else {
            continue;
        };
        tested += 1;
        if (found < 0.0) != winding.inside(&point) {
            disagreements += 1;
        }
    }
    assert!(tested > 1500, "{tested} points tested");
    assert_eq!(disagreements, 0, "of {tested} points");
    Ok(())
}
