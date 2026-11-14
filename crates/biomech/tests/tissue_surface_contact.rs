//! Contact between two deformable bodies against the smooth surface
//! reconstructed from the other body (`biomech::tissue::surface_contact`):
//! its derivatives, its balance, its accuracy on a flat face, and its
//! smoothness where the cube-by-cube contact of `BodyContact` jumps.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::tissue::contact::{
    BodyContact, BodyObstacle, ContactPoint, ContactSettings, ContactSurface, Smooth,
};
use biomech::tissue::lattice::{Lattice, LatticeSettings};
use biomech::tissue::solid::Curvature;
use biomech::tissue::sparse::BlockMatrix;
use biomech::tissue::surface_contact::{CarriedSurface, SurfaceContact};
use biomech::tissue::system::EnergyTerm;
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;
/// Energy of a contact term and its gradient at every node.
type EnergyAndGradient = (f64, Vec<Vector3<f64>>);

/// A box on a lattice: the lattice, its surface's vertices as carried by the
/// system's nodes (from `node_offset`), its triangles and their areas.
struct Carried {
    lattice: Lattice,
    vertices: Vec<ContactPoint>,
    triangles: Vec<[u32; 3]>,
    areas: Vec<f64>,
    mesh: biomech::geometry::mesh::TriangleMesh,
}

fn carried_box(
    min: Vector3<f64>,
    size: Vector3<f64>,
    spacing: f64,
    per_cube: usize,
    node_offset: usize,
) -> Result<Carried, Box<dyn Error>> {
    let divisions = [0, 1, 2].map(|axis| (size[axis] / spacing).round() as usize * per_cube);
    let mesh = tissue_shapes::box_surface(min, size, divisions)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
    let embedded = lattice.embed_surface(&mesh)?;
    let vertices = ContactSurface::new(&lattice, &embedded, node_offset).points;
    let triangles = mesh.triangles().to_vec();
    let areas = triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|v| mesh.vertices()[v as usize]);
            0.5 * (b - a).cross(&(c - a)).norm()
        })
        .collect();
    Ok(Carried {
        lattice,
        vertices,
        triangles,
        areas,
        mesh,
    })
}

impl Carried {
    fn surface(&self, radius: f64) -> CarriedSurface<'_> {
        CarriedSurface {
            vertices: &self.vertices,
            triangles: &self.triangles,
            areas: &self.areas,
            radius,
        }
    }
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
fn surface_contact_forces_are_the_derivatives_of_its_energy_and_balance_exactly() -> TestResult {
    // Body B: a block of 20 × 20 × 10 mm on 5 mm cubes, nodes shaken by
    // 0.3 mm. Body A: a block of 10 × 10 × 6 mm on 2.5 mm cubes whose lower
    // face lies 1 mm inside B's upper face, shaken too. A's surface points
    // against B's reconstructed surface (radius 4 mm): central differences
    // of the energy against its gradient at every node of both bodies (1e-6
    // of the largest force); the forces on A and on B equal and opposite,
    // with no net moment (1e-9 of the force times the size). Then the same
    // with A 2.5 mm deep over a corner of B, where A's points are supported
    // by few triangles (on a flat face alone a fifth of full support at
    // 2.5 mm) and the contact fades.
    check_derivatives(Vector3::new(0.005, 0.006, 0.009), true)?;
    check_derivatives(Vector3::new(-0.004, -0.003, 0.0075), false)
}

fn check_derivatives(a_min: Vector3<f64>, in_the_middle: bool) -> TestResult {
    let b = carried_box(
        Vector3::zeros(),
        Vector3::new(0.02, 0.02, 0.01),
        0.005,
        2,
        0,
    )?;
    let b_count = b.lattice.nodes().len();
    let a_mesh = tissue_shapes::box_surface(a_min, Vector3::new(0.01, 0.01, 0.006), [8, 8, 4])?;
    let a_lattice = Lattice::from_surface(&a_mesh, &LatticeSettings::with_spacing(0.0025))?;
    let a_surface = ContactSurface::new(&a_lattice, &a_lattice.embed_surface(&a_mesh)?, b_count);
    let mut x = shaken(b.lattice.nodes(), 3.0e-4, 0.0);
    x.extend(shaken(a_lattice.nodes(), 2.0e-4, 7.0));
    let contact = SurfaceContact {
        surface: &a_surface,
        other: b.surface(0.004),
        settings: ContactSettings {
            stiffness: 1.0e8,
            offset: 0.0,
        },
    };
    let evaluate = |x: &[Vector3<f64>]| -> Result<EnergyAndGradient, Box<dyn Error>> {
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let energy = contact.accumulate(x, &mut gradient, None, Curvature::Exact)?;
        Ok((energy, gradient))
    };
    let (energy, gradient) = evaluate(&x)?;
    let load = contact.load(&x)?;
    assert!(energy > 0.0 && load.touching > 10, "{load:?}");
    if in_the_middle {
        assert!(
            (load.deepest - 0.001).abs() < 4e-4,
            "deepest {} m",
            load.deepest
        );
    }
    let largest = gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
    let h = 1e-8;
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
    // The load reported is the force on B: minus the energy's gradient
    // there.
    assert!((load.force + on_b).norm() < 1e-9 * on_b.norm());
    // The stiffness is positive semi-definite.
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
    Ok(())
}

#[test]
fn the_reconstructed_surface_is_exact_on_a_flat_face() -> TestResult {
    // Points above and below the middle of the upper face of an undeformed
    // block, further from its edges than the radius: the reconstructed
    // distance is the height above the face (1e-12 m), with unit gradient
    // straight up.
    let b = carried_box(
        Vector3::zeros(),
        Vector3::new(0.03, 0.03, 0.01),
        0.005,
        2,
        0,
    )?;
    let surface = b.surface(0.004);
    for (dx, dy, dz) in [
        (0.0, 0.0, -0.001),
        (0.0013, -0.0021, -0.0025),
        (-0.0031, 0.0017, 0.0008),
    ] {
        let point = Vector3::new(0.015 + dx, 0.015 + dy, 0.01 + dz);
        let found = surface
            .distance(b.lattice.nodes(), &point)
            .ok_or("no triangle within the radius")?;
        assert!(
            (found.value - dz).abs() < 1e-12,
            "{} against {dz}",
            found.value
        );
        assert!((found.gradient - Vector3::z()).norm() < 1e-9);
    }
    let _ = &b.mesh;
    Ok(())
}

/// The force on a probe point held `depth` inside the upper face of a block
/// whose lattice is deformed unevenly, as the probe slides along it: by the
/// cube-by-cube contact and by the reconstructed surface. Returns the two
/// series of forces.
#[allow(clippy::type_complexity)]
fn slide_probe() -> Result<(Vec<f64>, Vec<Vector3<f64>>, Vec<Vector3<f64>>), Box<dyn Error>> {
    let spacing = 0.005;
    let size = Vector3::new(0.04, 0.02, 0.01);
    let b = carried_box(Vector3::zeros(), size, spacing, 4, 0)?;
    let count = b.lattice.nodes().len();
    // The upper face waves: each node rises by 0.4 mm sin(2π X / 17 mm) in
    // proportion to its height, so the cubes tilt by different amounts.
    let mut x: Vec<Vector3<f64>> = b
        .lattice
        .nodes()
        .iter()
        .map(|p| {
            p + Vector3::new(
                0.0,
                0.0,
                4.0e-4 * (2.0 * std::f64::consts::PI * p.x / 0.017).sin() * p.z / size.z,
            )
        })
        .collect();
    x.push(Vector3::zeros());
    let probe = ContactSurface {
        points: vec![ContactPoint {
            nodes: [count; 8],
            weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            area: 1.0e-6,
        }],
    };
    let settings = ContactSettings {
        stiffness: 1.0e9,
        offset: 0.0,
    };
    let distance = SignedDistanceGrid::build(
        &b.mesh,
        &SdfSettings {
            spacing: 0.0005,
            padding: 0.006,
            narrow_band: None,
        },
    )?;
    let cubes = Smooth(BodyContact {
        surface: &probe,
        other: BodyObstacle {
            lattice: &b.lattice,
            node_offset: 0,
            distance: &distance,
        },
        settings,
    });
    let smooth = SurfaceContact {
        surface: &probe,
        other: b.surface(0.003),
        settings,
    };
    let force =
        |term: &dyn EnergyTerm, x: &[Vector3<f64>]| -> Result<Vector3<f64>, Box<dyn Error>> {
            let mut gradient = vec![Vector3::zeros(); x.len()];
            term.accumulate(x, &mut gradient, None, Curvature::Exact)?;
            Ok(-gradient[count])
        };
    let (mut places, mut by_cubes, mut by_surface) = (Vec::new(), Vec::new(), Vec::new());
    for step in 0..=400 {
        let along = 0.01 + 0.02 * f64::from(step) / 400.0;
        x[count] = Vector3::new(along, 0.0101, size.z - 5.0e-4);
        places.push(along);
        by_cubes.push(force(&cubes, &x)?);
        by_surface.push(force(&smooth, &x)?);
    }
    Ok((places, by_cubes, by_surface))
}

#[test]
fn the_force_of_the_reconstructed_surface_has_no_jump_where_cubes_meet() -> TestResult {
    // A probe point held 0.5 mm below the upper face of a block whose upper
    // face waves (0.4 mm, wavelength 17 mm) slides 20 mm along it in steps
    // of 0.05 mm, across four faces between cubes. Where the force changes
    // smoothly, the change from one step to the next is about the same
    // everywhere; at a jump it is many times the usual. For each contact,
    // the largest change of the force over a step against the median
    // change. Measured: the cube-by-cube contact jumps at the faces (the
    // largest change 32 times the median: 0.134 N against 0.0042 N), the
    // reconstructed surface does not (2.0 times). Asserted: above 10 and
    // below 4.
    let (places, by_cubes, by_surface) = slide_probe()?;
    let spikes = |forces: &[Vector3<f64>]| {
        let mut changes: Vec<f64> = forces.windows(2).map(|w| (w[1] - w[0]).norm()).collect();
        let largest = changes.iter().copied().fold(0.0, f64::max);
        changes.sort_by(f64::total_cmp);
        let median = changes[changes.len() / 2];
        (largest, median, largest / median)
    };
    let (cube_largest, cube_median, cube_ratio) = spikes(&by_cubes);
    let (surface_largest, surface_median, surface_ratio) = spikes(&by_surface);
    println!(
        "cube by cube: largest change {cube_largest:.3e} N, median {cube_median:.3e} N, ratio \
         {cube_ratio:.1}; reconstructed surface: largest {surface_largest:.3e} N, median \
         {surface_median:.3e} N, ratio {surface_ratio:.1}; {} places",
        places.len()
    );
    assert!(
        by_surface.iter().all(|f| f.z > 0.0),
        "the probe is pushed out"
    );
    assert!(cube_ratio > 10.0, "{cube_ratio}");
    assert!(surface_ratio < 4.0, "{surface_ratio}");
    Ok(())
}
