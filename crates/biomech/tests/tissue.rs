//! The deformable-tissue solver checked against closed-form solid mechanics.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::muscle::unit::MuscleParameters;
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::material::{FibreLaw, FibreResponse};
use biomech::tissue::solid::{equilibrium, Material, NewtonOptions, Solid};
use biomech::tissue::sparse::Held;
use nalgebra::{Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// Fibres with a linear passive spring and a constant active stress.
struct LinearFibre {
    modulus: f64,
    active_stress: f64,
}

impl FibreLaw for LinearFibre {
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
        let e = stretch - 1.0;
        FibreResponse {
            energy: 0.5 * self.modulus * e * e + activation * self.active_stress * e,
            stress: self.modulus * e + activation * self.active_stress,
            stiffness: self.modulus,
        }
    }
}

const SHEAR: f64 = 1.0e4;
const BULK: f64 = 1.0e7; // a thousand times the shear modulus: nearly incompressible

fn passive() -> Material {
    Material {
        shear_modulus: SHEAR,
        bulk_modulus: BULK,
        fibre_law: None,
    }
}

/// Bulk modulus for the fibre tests. It must be large compared with the
/// active stress (150 kPa here) as well as the shear modulus, or the active
/// stress itself changes the volume noticeably.
const FIBRE_BULK: f64 = 1.0e8;

fn fibrous(active_stress: f64) -> Material {
    Material {
        shear_modulus: SHEAR,
        bulk_modulus: FIBRE_BULK,
        fibre_law: Some(Box::new(LinearFibre {
            modulus: 4.0e4,
            active_stress,
        })),
    }
}

struct Block {
    solid: Solid,
    divisions: [usize; 3],
    size: Vector3<f64>,
}

impl Block {
    fn new(
        size: Vector3<f64>,
        divisions: [usize; 3],
        material: Material,
    ) -> Result<Self, Box<dyn Error>> {
        let solid = Solid::block(Vector3::zeros(), size, divisions, material, Vector3::z())?;
        Ok(Self {
            solid,
            divisions,
            size,
        })
    }

    fn node(&self, i: usize, j: usize, k: usize) -> usize {
        let [nx, ny, _] = self.divisions;
        i + (nx + 1) * (j + (ny + 1) * k)
    }

    /// Indices of the nodes on the face where coordinate `axis` equals `layer`.
    fn face(&self, axis: usize, layer: usize) -> Vec<usize> {
        let [nx, ny, nz] = self.divisions;
        let mut nodes = Vec::new();
        for k in 0..=nz {
            for j in 0..=ny {
                for i in 0..=nx {
                    if [i, j, k][axis] == layer {
                        nodes.push(self.node(i, j, k));
                    }
                }
            }
        }
        nodes
    }

    /// Rollers on the three faces through the origin, plus the top face held in z.
    #[allow(clippy::needless_range_loop)] // `axis` names a coordinate, not just an index
    fn roller_supports(&self) -> Vec<Held> {
        let mut held = vec![[false; 3]; self.solid.node_count()];
        for axis in 0..3 {
            for node in self.face(axis, 0) {
                held[node][axis] = true;
            }
        }
        for node in self.face(2, self.divisions[2]) {
            held[node][2] = true;
        }
        held
    }

    /// A total force along z spread over the top face in proportion to each node's share of the area.
    fn top_load(&self, total: f64) -> Vec<Vector3<f64>> {
        let [nx, ny, nz] = self.divisions;
        let mut loads = vec![Vector3::zeros(); self.solid.node_count()];
        let per_corner = total / (4.0 * (nx * ny) as f64);
        for j in 0..ny {
            for i in 0..nx {
                for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    loads[self.node(i + di, j + dj, nz)].z += per_corner;
                }
            }
        }
        loads
    }

    fn area(&self) -> f64 {
        self.size.x * self.size.y
    }
}

fn options(force_tolerance: f64) -> NewtonOptions {
    NewtonOptions {
        force_tolerance,
        max_iterations: 60,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

#[test]
fn stretched_rubber_block_matches_the_incompressible_neo_hookean_formula() -> TestResult {
    // An incompressible neo-Hookean bar stretched to λ carries the nominal
    // stress μ(λ − λ⁻²) (Treloar 1975; Holzapfel 2000, eq. 6.153 with one
    // constant). The block here is nearly incompressible, so it should agree
    // to about μ/κ = 0.1 %.
    let block = Block::new(Vector3::new(0.02, 0.02, 0.04), [2, 2, 4], passive())?;
    let stretch: f64 = 1.3;
    let held = block.roller_supports();
    // Start from a poor guess: stretched along z with no sideways contraction.
    let mut x: Vec<Vector3<f64>> = block
        .solid
        .reference()
        .iter()
        .map(|p| Vector3::new(p.x, p.y, stretch * p.z))
        .collect();
    let loads = vec![Vector3::zeros(); x.len()];
    let report = equilibrium(&block.solid, &mut x, &held, &loads, &[], &options(1e-8))?;
    assert!(report.converged, "{report:?}");

    let state = block.solid.assemble(&x, &[], None)?;
    let reaction: f64 = block.face(2, 4).iter().map(|&n| state.gradient[n].z).sum();
    let expected = block.area() * SHEAR * (stretch - stretch.powi(-2));
    assert!(
        (reaction / expected - 1.0).abs() < 3e-3,
        "reaction {reaction} N, formula {expected} N"
    );

    // Volume is kept, so the sides draw in by λ^(-1/2).
    assert!((state.total_volume_ratio - 1.0).abs() < 1e-3);
    let corner = x[block.node(2, 2, 4)];
    assert!((corner.x / 0.02 - stretch.powf(-0.5)).abs() < 1e-3);
    Ok(())
}

#[test]
fn active_fibres_held_at_rest_length_pull_with_area_times_active_stress() -> TestResult {
    // With the ends held on rollers the block stays uniform, the sides are
    // free of traction, and the axial force must be area × activation × stress.
    let block = Block::new(Vector3::new(0.02, 0.02, 0.04), [2, 2, 4], fibrous(1.5e5))?;
    let held = block.roller_supports();
    let mut x = block.solid.reference().to_vec();
    let loads = vec![Vector3::zeros(); x.len()];
    let activation = 0.8;
    let report = equilibrium(
        &block.solid,
        &mut x,
        &held,
        &loads,
        &[activation],
        &options(1e-7),
    )?;
    assert!(report.converged, "{report:?}");
    println!("isometric: {report:?}");
    let state = block.solid.assemble(&x, &[activation], None)?;
    let reaction: f64 = block.face(2, 4).iter().map(|&n| state.gradient[n].z).sum();
    let expected = block.area() * activation * 1.5e5;
    assert!(
        (reaction / expected - 1.0).abs() < 2e-3,
        "reaction {reaction} N, expected {expected} N"
    );
    Ok(())
}

#[test]
fn a_contracting_block_shortens_and_bulges_while_keeping_its_volume() -> TestResult {
    // Fibres along z are switched on against a weight hanging from the top
    // face. For a uniform incompressible block the axial stretch λ solves
    //   μ(λ − λ⁻²) + E_f(λ − 1) + a·σ = load / area,
    // and the sides must grow by λ^(-1/2) to keep the volume.
    let block = Block::new(Vector3::new(0.02, 0.02, 0.04), [2, 2, 4], fibrous(1.5e5))?;
    let mut held = block.roller_supports();
    for node in block.face(2, 4) {
        held[node][2] = false; // the top face is free to move
    }
    let (activation, load) = (0.5, 28.0); // 28 N on 4 cm² is 70 kPa
    let loads = block.top_load(load);
    let mut x = block.solid.reference().to_vec();
    let report = equilibrium(
        &block.solid,
        &mut x,
        &held,
        &loads,
        &[activation],
        &options(1e-7),
    )?;
    assert!(report.converged, "{report:?}");

    let balance = |stretch: f64| {
        SHEAR * (stretch - stretch.powi(-2)) + 4.0e4 * (stretch - 1.0) + activation * 1.5e5
            - load / block.area()
    };
    let (mut low, mut high) = (0.5, 1.0);
    for _ in 0..80 {
        let middle = 0.5 * (low + high);
        if balance(middle) > 0.0 {
            high = middle;
        } else {
            low = middle;
        }
    }
    let expected = 0.5 * (low + high);
    assert!(
        expected < 0.95,
        "the test is meant to shorten the block; λ = {expected}"
    );

    let top = x[block.node(2, 2, 4)];
    let axial = top.z / 0.04;
    let lateral = top.x / 0.02;
    assert!(
        (axial / expected - 1.0).abs() < 2e-3,
        "axial stretch {axial}, expected {expected}"
    );
    assert!(
        (lateral / expected.powf(-0.5) - 1.0).abs() < 2e-3,
        "lateral stretch {lateral}"
    );
    let state = block.solid.assemble(&x, &[activation], None)?;
    assert!((state.total_volume_ratio - 1.0).abs() < 1e-3);
    Ok(())
}

#[test]
fn nearly_incompressible_cantilever_bends_as_beam_theory_predicts() -> TestResult {
    // A slender bar clamped at one end and loaded sideways at the other
    // deflects by F L³ / (3 E I) with E = 3μ for an incompressible material
    // (Gere & Timoshenko, Mechanics of Materials). An element that locked
    // under the volume constraint would deflect far less.
    let (width, length) = (0.01, 0.1);
    let block = Block::new(Vector3::new(width, width, length), [2, 2, 20], passive())?;
    let mut held = vec![[false; 3]; block.solid.node_count()];
    for node in block.face(2, 0) {
        held[node] = [true; 3];
    }
    let tip = block.face(2, 20);
    let force = 1.5e-4;
    let mut loads = vec![Vector3::zeros(); block.solid.node_count()];
    for &node in &tip {
        loads[node].x = force / tip.len() as f64;
    }
    let mut x = block.solid.reference().to_vec();
    let report = equilibrium(&block.solid, &mut x, &held, &loads, &[], &options(1e-10))?;
    assert!(report.converged, "{report:?}");

    let deflection: f64 = tip
        .iter()
        .map(|&n| x[n].x - block.solid.reference()[n].x)
        .sum::<f64>()
        / tip.len() as f64;
    let inertia = width.powi(4) / 12.0;
    let beam = force * length.powi(3) / (3.0 * 3.0 * SHEAR * inertia);
    let ratio = deflection / beam;
    assert!(
        (0.85..1.05).contains(&ratio),
        "deflection {deflection} m is {ratio} of beam theory {beam} m"
    );
    Ok(())
}

#[test]
fn a_uniform_deformation_is_reproduced_exactly_on_an_irregular_mesh() -> TestResult {
    // Patch test: if the boundary of any mesh is moved by a uniform
    // deformation, the interior nodes must follow the same deformation.
    let regular = Solid::block(
        Vector3::zeros(),
        Vector3::new(0.03, 0.03, 0.03),
        [3, 3, 3],
        fibrous(0.0),
        Vector3::z(),
    )?;
    let node = |i: usize, j: usize, k: usize| i + 4 * (j + 4 * k);
    let interior = |i: usize, j: usize, k: usize| [i, j, k].iter().all(|&c| c > 0 && c < 3);
    // Shift the interior nodes of the reference shape so the bricks are skewed.
    let mut reference = regular.reference().to_vec();
    for k in 1..3 {
        for j in 1..3 {
            for i in 1..3 {
                let n = node(i, j, k) as f64;
                reference[node(i, j, k)] +=
                    Vector3::new((1.3 * n).sin(), (2.1 * n).cos(), (0.7 * n).sin()) * 1.5e-3;
            }
        }
    }
    let solid = Solid::new(
        reference.clone(),
        regular.elements().to_vec(),
        vec![fibrous(0.0)],
    )?;

    let gradient = Matrix3::new(1.15, 0.08, -0.03, 0.02, 0.9, 0.06, -0.04, 0.05, 1.07);
    let map = |p: &Vector3<f64>| gradient * p + Vector3::new(0.01, -0.02, 0.005);
    let mut x: Vec<Vector3<f64>> = reference.iter().map(map).collect();
    let mut held = vec![[true; 3]; x.len()];
    for k in 0..4 {
        for j in 0..4 {
            for i in 0..4 {
                if interior(i, j, k) {
                    held[node(i, j, k)] = [false; 3];
                    x[node(i, j, k)] += Vector3::new(4e-4, -3e-4, 2e-4); // start off the answer
                }
            }
        }
    }
    let loads = vec![Vector3::zeros(); x.len()];
    let report = equilibrium(&solid, &mut x, &held, &loads, &[0.0], &options(1e-9))?;
    assert!(report.converged, "{report:?}");
    for (found, start) in x.iter().zip(&reference) {
        assert!(
            (found - map(start)).norm() < 1e-9,
            "node off by {} m",
            (found - map(start)).norm()
        );
    }
    Ok(())
}

#[test]
fn a_block_of_muscle_tissue_pulls_like_the_one_dimensional_muscle_model() -> TestResult {
    // A uniform block with fibres along z, cross-section 4 cm², and a peak
    // stress of 300 kPa is a muscle with maximum isometric force 120 N. Held
    // at a range of lengths and activations, its end force must equal the
    // force of the one-dimensional model with the same parameters, apart from
    // the small contribution of the ground substance, μ(λ − λ⁻²) × area.
    let peak_stress = 3.0e5;
    let size = Vector3::new(0.02, 0.02, 0.06);
    let material = Material {
        shear_modulus: 3.0e3,
        bulk_modulus: 1.0e8,
        fibre_law: Some(Box::new(MuscleFibre {
            peak_stress,
            reference_norm_length: 1.0,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        })),
    };
    let block = Block::new(size, [2, 2, 3], material)?;
    let area = block.area();
    // Optimal fibre length equals the block's length; a tiny, effectively
    // rigid tendon makes the unit's length the fibre length plus a constant.
    let slack = 0.01;
    let one_dimensional = MuscleParameters::new(peak_stress * area, size.z, slack, 0.0);
    let held = block.roller_supports();
    let loads = vec![Vector3::zeros(); block.solid.node_count()];
    let mut worst: f64 = 0.0;
    // Active fibres longer than optimal lie on the falling side of the
    // force–length curve, where a uniform block held at fixed length is not a
    // stable equilibrium (a fibre that lengthens gets weaker and lengthens
    // more). The comparison therefore covers active tissue up to optimal
    // length, and passive tissue beyond it.
    let cases: [(f64, &[f64]); 5] = [
        (0.7, &[0.0, 0.5, 1.0]),
        (0.85, &[0.0, 0.5, 1.0]),
        (1.0, &[0.0, 0.5, 1.0]),
        (1.15, &[0.0]),
        (1.3, &[0.0]),
    ];
    for (stretch, activations) in cases {
        for &activation in activations {
            // Start from the volume-preserving guess for this stretch.
            let side = f64::powf(stretch, -0.5);
            let mut x: Vec<Vector3<f64>> = block
                .solid
                .reference()
                .iter()
                .map(|p| Vector3::new(side * p.x, side * p.y, stretch * p.z))
                .collect();
            let report = equilibrium(
                &block.solid,
                &mut x,
                &held,
                &loads,
                &[activation],
                &options(1e-7),
            )?;
            assert!(
                report.converged,
                "stretch {stretch}, activation {activation}: {report:?}"
            );
            let state = block.solid.assemble(&x, &[activation], None)?;
            let reaction: f64 = block.face(2, 3).iter().map(|&n| state.gradient[n].z).sum();
            let matrix = area * 3.0e3 * (stretch - f64::powi(stretch, -2));
            let hill = one_dimensional.rigid_tendon(slack + stretch * size.z, 0.0, activation)?;
            let difference = (reaction - matrix - hill.tendon_force).abs() / (peak_stress * area);
            worst = worst.max(difference);
        }
    }
    assert!(
        worst < 3e-3,
        "largest difference {worst} of the maximum isometric force"
    );
    Ok(())
}
