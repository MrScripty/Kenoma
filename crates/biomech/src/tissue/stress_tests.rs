//! Tests of [`super`]: patch tests, closed-form uniaxial and simple-shear
//! states, a balance check through a cut, and a refinement study.

use nalgebra::{Matrix3, Vector3};

use super::*;
use crate::muscle::curves::active_force_length;
use crate::spatial::rotation_about;
use crate::tissue::fibre::MuscleFibre;
use crate::tissue::lattice::EmbeddedPoint;
use crate::tissue::solid::{equilibrium, Element, Material, NewtonOptions, Solid};
use crate::tissue::sparse::Held;

const SHEAR: f64 = 3.0e3;
const BULK: f64 = 3.0e6;

fn passive() -> Material {
    Material {
        shear_modulus: SHEAR,
        bulk_modulus: BULK,
        fibre_law: None,
    }
}

fn muscle_fibre() -> MuscleFibre {
    MuscleFibre {
        peak_stress: 3.0e5,
        reference_norm_length: 1.0,
        passive_strain_at_peak: 0.6,
        velocity_multiplier: 1.0,
    }
}

fn block(divisions: [usize; 3], size: Vector3<f64>, material: Material) -> Solid {
    match Solid::block(Vector3::zeros(), size, divisions, material, Vector3::x()) {
        Ok(solid) => solid,
        Err(error) => panic!("{error}"),
    }
}

/// A block whose interior nodes are moved off the regular grid, so that its
/// bricks are not cubes: a distorted mesh for the patch test.
fn distorted_block(material: Material) -> Solid {
    let regular = block([3, 3, 3], Vector3::new(0.03, 0.03, 0.03), passive());
    let reference: Vec<Vector3<f64>> = regular
        .reference()
        .iter()
        .enumerate()
        .map(|(n, p)| {
            let inside = p.iter().all(|&c| c > 1e-9 && c < 0.03 - 1e-9);
            if inside {
                let n = n as f64;
                p + Vector3::new((1.3 * n).sin(), (2.1 * n).cos(), (0.7 * n).sin()) * 1.5e-3
            } else {
                *p
            }
        })
        .collect();
    let elements: Vec<Element> = regular.elements().to_vec();
    match Solid::new(reference, elements, vec![material]) {
        Ok(solid) => solid,
        Err(error) => panic!("{error}"),
    }
}

fn fibred() -> Material {
    Material {
        shear_modulus: SHEAR,
        bulk_modulus: BULK,
        fibre_law: Some(Box::new(muscle_fibre())),
    }
}

fn sampled(solid: &Solid, x: &[Vector3<f64>], activations: &[f64]) -> SampledStress {
    match sample(solid, x, activations, None) {
        Ok(s) => s,
        Err(error) => panic!("{error}"),
    }
}

fn recovered(solid: &Solid, sampled: &SampledStress, method: RecoveryMethod) -> NodalStress {
    let recovery = match Recovery::with(solid, method, DEFAULT_TISSUE_FLOOR) {
        Ok(r) => r,
        Err(error) => panic!("{error}"),
    };
    match recovery.recover(sampled) {
        Ok(n) => n,
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn a_homogeneous_deformation_is_recovered_exactly_on_a_distorted_mesh() {
    // The patch test: every Gauss point of every brick of a distorted mesh
    // carries the same stress, so the recovered field must be that stress
    // at every node, by either method; the error indicator and the
    // checkerboard are zero.
    let solid = distorted_block(fibred());
    let f = Matrix3::new(1.12, 0.07, -0.05, 0.03, 0.91, 0.11, -0.08, 0.04, 1.06);
    let x: Vec<Vector3<f64>> = solid.reference().iter().map(|p| f * p).collect();
    let raw = sampled(&solid, &x, &[0.6]);
    let expected = raw.elements[0].points[0].cauchy;
    for element in &raw.elements {
        for point in &element.points {
            assert!((point.cauchy - expected).norm() < 1e-9 * expected.norm());
        }
    }
    for method in [RecoveryMethod::Patch, RecoveryMethod::Average] {
        let nodal = recovered(&solid, &raw, method);
        for sigma in &nodal.cauchy {
            assert!(
                (sigma - expected).norm() < 1e-8 * expected.norm(),
                "{method:?}: {sigma} against {expected}"
            );
        }
        assert!(nodal.relative_error < 1e-8, "{}", nodal.relative_error);
        assert!(nodal.checkerboard.iter().all(|c| c.abs() < 1e-6));
        let active = raw.elements[0].points[0]
            .fibre
            .map_or(f64::NAN, |fibre| fibre.active);
        assert!(nodal
            .fibre_active
            .iter()
            .all(|a| (a - active).abs() < 1e-8 * active.abs()));
    }
}

#[test]
fn patch_recovery_reproduces_a_linear_field_at_every_node() {
    // Gauss-point values that are a linear function of the reference
    // position are fitted exactly, at the interior nodes and at the
    // boundary ones, where the fit extrapolates; the plain average is not
    // exact at the boundary.
    let solid = distorted_block(passive());
    let recovery = Recovery::new(&solid).unwrap_or_else(|error| panic!("{error}"));
    let field = |p: &Vector3<f64>| 2.0 + 30.0 * p.x - 50.0 * p.y + 70.0 * p.z;
    let gauss = 1.0 / 3.0_f64.sqrt();
    let mut values = Vec::new();
    for element in solid.elements() {
        for sign in &CORNER_SIGNS {
            let n = shape_values(&sign.map(|s| s * gauss));
            let place: Vector3<f64> = element
                .nodes
                .iter()
                .zip(&n)
                .map(|(&node, w)| solid.reference()[node] * *w)
                .sum();
            values.push(field(&place));
        }
    }
    let at_nodes = recovery.recover_points(&values);
    for (node, value) in at_nodes.iter().enumerate() {
        let exact = field(&solid.reference()[node]);
        assert!(
            (value - exact).abs() < 1e-9,
            "node {node}: {value} against {exact}"
        );
    }
    let averaged = Recovery::with(&solid, RecoveryMethod::Average, DEFAULT_TISSUE_FLOOR)
        .unwrap_or_else(|error| panic!("{error}"))
        .recover_points(&values);
    let worst = averaged
        .iter()
        .enumerate()
        .map(|(node, value)| (value - field(&solid.reference()[node])).abs())
        .fold(0.0, f64::max);
    assert!(worst > 0.1, "the average is exact too: {worst}");
}

#[test]
fn averaging_to_the_nodes_removes_a_checkerboard_pressure() {
    // Brick pressures alternating in sign over a uniform 4 × 4 × 4 lattice
    // average to zero at every interior node (four bricks of each sign
    // meet there), and the whole of each brick's pressure is reported as
    // its checkerboard part there.
    let solid = block([4, 4, 4], Vector3::new(0.04, 0.04, 0.04), passive());
    let recovery = Recovery::new(&solid).unwrap_or_else(|error| panic!("{error}"));
    let pressures: Vec<f64> = (0..64)
        .map(|e| {
            let (i, j, k) = (e % 4, (e / 4) % 4, e / 16);
            if (i + j + k) % 2 == 0 {
                1.0
            } else {
                -1.0
            }
        })
        .collect();
    let at_nodes = recovery.average_bricks(&pressures);
    for k in 1..4 {
        for j in 1..4 {
            for i in 1..4 {
                let node = i + 5 * (j + 5 * k);
                assert!(
                    at_nodes[node].abs() < 1e-12,
                    "node {node}: {}",
                    at_nodes[node]
                );
            }
        }
    }
}

#[test]
fn simple_shear_gives_the_closed_form_stress() {
    // F = I + γ e_x e_yᵀ keeps volume (J = 1, θ = 1, no pressure), and for
    // W = (μ/2)(Ī₁ − 3) the Cauchy stress is μ dev(F Fᵀ): σ_xy = μ γ,
    // σ_xx = 2μγ²/3, σ_yy = σ_zz = −μγ²/3.
    let gamma = 0.3;
    let solid = block([2, 2, 2], Vector3::new(0.02, 0.02, 0.02), passive());
    let x: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| Vector3::new(p.x + gamma * p.y, p.y, p.z))
        .collect();
    let nodal = recovered(&solid, &sampled(&solid, &x, &[]), RecoveryMethod::Patch);
    let mu = SHEAR;
    let expected = Matrix3::new(
        2.0 * mu * gamma * gamma / 3.0,
        mu * gamma,
        0.0,
        mu * gamma,
        -mu * gamma * gamma / 3.0,
        0.0,
        0.0,
        0.0,
        -mu * gamma * gamma / 3.0,
    );
    for sigma in &nodal.cauchy {
        assert!((sigma - expected).norm() < 1e-9 * mu, "{sigma}");
    }
    for node in 0..nodal.node_count() {
        assert!(nodal.value(Quantity::Pressure, node).abs() < 1e-6);
        let largest = nodal.value(Quantity::PrincipalMax, node);
        // Eigenvalues of the 2 × 2 block plus σ_zz.
        let (a, b, c) = (expected[(0, 0)], expected[(1, 1)], expected[(0, 1)]);
        let top = 0.5 * (a + b) + (0.25 * (a - b) * (a - b) + c * c).sqrt();
        assert!((largest - top).abs() < 1e-9 * mu);
    }
}

#[test]
fn stress_turns_with_the_body() {
    // Objectivity: rotating a deformed shape rotates the Cauchy stress,
    // σ(R F) = R σ(F) Rᵀ, and leaves the fibre tensions alone.
    let solid = distorted_block(fibred());
    let f = Matrix3::new(1.1, 0.06, -0.04, 0.02, 0.93, 0.08, -0.05, 0.03, 1.04);
    let x: Vec<Vector3<f64>> = solid.reference().iter().map(|p| f * p).collect();
    let r = rotation_about(&Vector3::new(0.0, 0.6, 0.8), 0.9);
    let turned: Vec<Vector3<f64>> = x.iter().map(|p| r * p).collect();
    let (a, b) = (
        sampled(&solid, &x, &[0.5]),
        sampled(&solid, &turned, &[0.5]),
    );
    for (ea, eb) in a.elements.iter().zip(&b.elements) {
        for (pa, pb) in ea.points.iter().zip(&eb.points) {
            assert!((r * pa.cauchy * r.transpose() - pb.cauchy).norm() < 1e-9 * SHEAR * 100.0);
            let (fa, fb) = (pa.fibre.map(|f| f.active), pb.fibre.map(|f| f.active));
            assert!(matches!((fa, fb), (Some(x), Some(y)) if (x - y).abs() < 1e-6));
        }
    }
}

fn options() -> NewtonOptions {
    NewtonOptions {
        force_tolerance: 1e-10,
        max_iterations: 60,
        linear_tolerance: 1e-12,
        max_linear_iterations: 20_000,
    }
}

/// Node `(i, j, k)` of a block of `divisions`.
fn node(divisions: [usize; 3], i: usize, j: usize, k: usize) -> usize {
    i + (divisions[0] + 1) * (j + (divisions[1] + 1) * k)
}

#[test]
fn a_bar_pulled_along_its_length_has_the_closed_form_axial_stress() {
    // A bar pulled to stretch λ between its end faces, its sides free and
    // its ends free to narrow (each end held only along the bar). In the
    // incompressible limit the neo-Hookean bar carries σ_xx = μ(λ² − 1/λ)
    // and nothing across its length; with κ = 1000 μ the volume changes by
    // about a thousandth and so do these.
    let divisions = [6, 2, 2];
    let (length, side) = (0.06, 0.02);
    let solid = block(divisions, Vector3::new(length, side, side), passive());
    let stretch = 1.25;
    let mut x = solid.reference().to_vec();
    let mut held: Vec<Held> = vec![[false; 3]; x.len()];
    for k in 0..=divisions[2] {
        for j in 0..=divisions[1] {
            for (i, at) in [(0, 0.0), (divisions[0], length * stretch)] {
                let n = node(divisions, i, j, k);
                held[n][0] = true;
                x[n].x = at;
            }
        }
    }
    // One corner fixed sideways, and one edge, to stop rigid motion.
    let corner = node(divisions, 0, 0, 0);
    held[corner] = [true; 3];
    held[node(divisions, 0, divisions[1], 0)][2] = true;
    // Interior nodes start on the stretched line.
    for p in &mut x {
        if p.x > 0.0 && p.x < length * stretch * 0.999 {
            p.x *= stretch;
        }
    }
    let loads = vec![Vector3::zeros(); x.len()];
    let report = equilibrium(&solid, &mut x, &held, &loads, &[], &options())
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(report.converged, "{report:?}");
    let nodal = recovered(&solid, &sampled(&solid, &x, &[]), RecoveryMethod::Patch);
    let expected = SHEAR * (stretch * stretch - 1.0 / stretch);
    for sigma in &nodal.cauchy {
        assert!(
            (sigma[(0, 0)] - expected).abs() < 5e-3 * expected,
            "σ_xx {} against {expected}",
            sigma[(0, 0)]
        );
        assert!(
            sigma[(1, 1)].abs() < 5e-3 * expected,
            "σ_yy {}",
            sigma[(1, 1)]
        );
        assert!(
            sigma[(2, 2)].abs() < 5e-3 * expected,
            "σ_zz {}",
            sigma[(2, 2)]
        );
    }
}

#[test]
fn fibre_stress_is_the_fibre_law_along_the_stretched_fibres() {
    // Fibres along x stretched by λ at constant volume, F = diag(λ, λ^-½,
    // λ^-½), activation 0.7: the nominal active fibre stress is σ₀ a
    // f_act(λ) (the force–length curve, from `muscle::curves`), the Cauchy
    // active tension λ times that, and the passive tension is what the law
    // gives at zero activation.
    let stretch: f64 = 1.1;
    let law = muscle_fibre();
    let solid = block(
        [2, 1, 1],
        Vector3::new(0.02, 0.01, 0.01),
        Material {
            shear_modulus: SHEAR,
            bulk_modulus: BULK,
            fibre_law: Some(Box::new(law)),
        },
    );
    let lateral = stretch.powf(-0.5);
    let x: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| Vector3::new(p.x * stretch, p.y * lateral, p.z * lateral))
        .collect();
    let activation = 0.7;
    let raw = sampled(&solid, &x, &[activation]);
    let nominal = law.peak_stress * activation * active_force_length(stretch).0;
    let passive = law.response(stretch, 0.0).stress;
    for element in &raw.elements {
        for point in &element.points {
            let fibre = point.fibre.unwrap_or_else(|| panic!("no fibres"));
            assert!((fibre.nominal_active - nominal).abs() < 1e-9 * nominal);
            assert!((fibre.active - stretch * nominal).abs() < 1e-9 * nominal);
            assert!((fibre.passive - stretch * passive).abs() < 1e-9 * law.peak_stress);
            assert!((fibre.direction - Vector3::x()).norm() < 1e-12);
        }
    }
    let nodal = recovered(&solid, &raw, RecoveryMethod::Patch);
    for n in 0..nodal.node_count() {
        let total = nodal.value(Quantity::FibreTotal, n);
        assert!((total - stretch * (nominal + passive)).abs() < 1e-8 * nominal);
        assert!(nodal.value(Quantity::FibreShear, n).abs() < 1e-6 * nominal);
    }
}

/// The force the material on the far side of the node plane `k` exerts on
/// the near side, `∫ σ* n da` over the deformed cut with `n` along +z, by
/// the 2 × 2 Gauss rule on each face of the cut, the recovered stress and
/// the position interpolated bilinearly from the nodes.
fn force_through_plane(
    divisions: [usize; 3],
    k: usize,
    x: &[Vector3<f64>],
    sigma: &[Matrix3<f64>],
) -> (Vector3<f64>, Vector3<f64>) {
    let mut force = Vector3::zeros();
    let mut moment = Vector3::zeros();
    let gauss = 1.0 / 3.0_f64.sqrt();
    for j in 0..divisions[1] {
        for i in 0..divisions[0] {
            let corners = [
                node(divisions, i, j, k),
                node(divisions, i + 1, j, k),
                node(divisions, i, j + 1, k),
                node(divisions, i + 1, j + 1, k),
            ];
            for (s, t) in [
                (-gauss, -gauss),
                (gauss, -gauss),
                (-gauss, gauss),
                (gauss, gauss),
            ] {
                let n = [
                    (1.0 - s) * (1.0 - t) / 4.0,
                    (1.0 + s) * (1.0 - t) / 4.0,
                    (1.0 - s) * (1.0 + t) / 4.0,
                    (1.0 + s) * (1.0 + t) / 4.0,
                ];
                let ds = [
                    -(1.0 - t) / 4.0,
                    (1.0 - t) / 4.0,
                    -(1.0 + t) / 4.0,
                    (1.0 + t) / 4.0,
                ];
                let dt = [
                    -(1.0 - s) / 4.0,
                    -(1.0 + s) / 4.0,
                    (1.0 - s) / 4.0,
                    (1.0 + s) / 4.0,
                ];
                let mut place = Vector3::zeros();
                let (mut along_s, mut along_t) = (Vector3::zeros(), Vector3::zeros());
                let mut stress = Matrix3::zeros();
                for c in 0..4 {
                    place += x[corners[c]] * n[c];
                    along_s += x[corners[c]] * ds[c];
                    along_t += x[corners[c]] * dt[c];
                    stress += sigma[corners[c]] * n[c];
                }
                let area = along_s.cross(&along_t);
                let traction = stress * area;
                force += traction;
                moment += place.cross(&traction);
            }
        }
    }
    (force, moment)
}

#[test]
fn the_recovered_stress_through_a_cut_balances_the_load() {
    // A bar clamped at z = 0 and loaded at its free end by a sideways force
    // P spread over the end nodes. Through the plane halfway along, the
    // recovered traction must add up to P (the shear force of the section)
    // with no axial force, and its moment about the clamp must be that of
    // P. The raw pressure is cell-constant and the shear is parabolic
    // across the section, so this checks the recovery, not only the solver.
    let divisions = [4, 4, 16];
    let (side, length) = (0.02, 0.08);
    let solid = block(divisions, Vector3::new(side, side, length), passive());
    let count = solid.node_count();
    let mut held: Vec<Held> = vec![[false; 3]; count];
    for j in 0..=divisions[1] {
        for i in 0..=divisions[0] {
            held[node(divisions, i, j, 0)] = [true; 3];
        }
    }
    let load = 2.0e-3; // newtons: a tip deflection of a few millimetres
    let tip: Vec<usize> = (0..=divisions[1])
        .flat_map(|j| (0..=divisions[0]).map(move |i| node(divisions, i, j, divisions[2])))
        .collect();
    let mut loads = vec![Vector3::zeros(); count];
    for &n in &tip {
        loads[n].x = load / tip.len() as f64;
    }
    let mut x = solid.reference().to_vec();
    let report = equilibrium(&solid, &mut x, &held, &loads, &[], &options())
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(report.converged, "{report:?}");
    let raw = sampled(&solid, &x, &[]);
    // The tip load acts on the deformed tip; its moment about the origin
    // is r × P summed over the tip nodes.
    let tip_moment: Vector3<f64> = tip.iter().map(|&n| x[n].cross(&loads[n])).sum();
    // Largest relative error of the shear force and of the moment found
    // with each recovery (measured: see the printout).
    for (method, pressure, shear_tolerance, moment_tolerance) in [
        (
            RecoveryMethod::Patch,
            PressureRecovery::Extended,
            0.02,
            0.01,
        ),
        (RecoveryMethod::Patch, PressureRecovery::Average, 0.02, 0.04),
        (
            RecoveryMethod::Average,
            PressureRecovery::Average,
            0.02,
            0.09,
        ),
    ] {
        let recovery = Recovery::with(&solid, method, DEFAULT_TISSUE_FLOOR)
            .unwrap_or_else(|error| panic!("{error}"))
            .with_pressure(pressure);
        let nodal = recovery
            .recover(&raw)
            .unwrap_or_else(|error| panic!("{error}"));
        let (force, moment) = force_through_plane(divisions, divisions[2] / 2, &x, &nodal.cauchy);
        let shear_error = (force.x - load).abs() / load;
        let moment_error = (moment - tip_moment).norm() / tip_moment.norm();
        println!(
            "{method:?}, pressure {pressure:?}: force through the cut {:.5} mN against {:.5} mN \
             ({:.2} %); moment error {:.2} %; axial {:.2e} N; relative error indicator {:.3}",
            force.x * 1e3,
            load * 1e3,
            100.0 * shear_error,
            100.0 * moment_error,
            force.z,
            nodal.relative_error
        );
        assert!(
            shear_error < shear_tolerance,
            "{method:?} shear {}",
            force.x
        );
        assert!(force.z.abs() < 0.02 * load && force.y.abs() < 0.02 * load);
        // The moment of the section about the origin equals the moment of
        // the load about it (the part beyond the cut is in balance).
        assert!(
            moment_error < moment_tolerance,
            "{method:?} {pressure:?} moment {moment:?} against {tip_moment:?}"
        );
    }
}

#[test]
fn values_at_embedded_points_interpolate_the_nodes() {
    let solid = block([2, 2, 2], Vector3::new(0.02, 0.02, 0.02), passive());
    let nodal: Vec<f64> = solid
        .reference()
        .iter()
        .map(|p| 1.0 + 100.0 * p.x - 40.0 * p.z)
        .collect();
    let points = [
        EmbeddedPoint {
            cell: 0,
            local: Vector3::new(0.25, 0.5, 0.75),
        },
        EmbeddedPoint {
            cell: 7,
            local: Vector3::new(1.0, 1.0, 1.0),
        },
    ];
    let values = at_points(&solid, &nodal, &points).unwrap_or_else(|error| panic!("{error}"));
    assert!((values[0] - (1.0 + 100.0 * 0.0025 - 40.0 * 0.0075)).abs() < 1e-12);
    assert!((values[1] - (1.0 + 100.0 * 0.02 - 40.0 * 0.02)).abs() < 1e-12);
    let outside = [EmbeddedPoint {
        cell: 8,
        local: Vector3::zeros(),
    }];
    assert_eq!(
        at_points(&solid, &nodal, &outside).err(),
        Some(StressError::UnknownBrick {
            point: 0,
            cell: 8,
            count: 8
        })
    );
    assert_eq!(
        at_points(&solid, &nodal[..3], &points).err(),
        Some(StressError::WrongLength {
            expected: 27,
            found: 3
        })
    );
    assert!(matches!(
        sample(&solid, &solid.reference()[..3], &[], None),
        Err(StressError::WrongLength { .. })
    ));
    assert_eq!(
        Recovery::with(&solid, RecoveryMethod::Patch, 1.0).err(),
        Some(StressError::InvalidFloor)
    );
}

#[test]
fn every_quantity_has_a_unit_and_a_definition() {
    for quantity in Quantity::ALL {
        assert_eq!(quantity.unit(), "Pa");
        assert!(quantity.definition().len() > 20, "{quantity:?}");
        assert!(!quantity.label().is_empty() && !quantity.key().contains(' '));
    }
    assert_eq!(Quantity::ALL.last(), Some(&Quantity::Error));
}

/// A bar of fibre-reinforced tissue, clamped at one end and bent by a
/// sideways load at the other, with fibres along its length `fibre_ratio`
/// times as stiff as the ground substance. Returns the tip deflection, the
/// largest passive fibre tension halfway along (patch-recovered), and the
/// relative error indicator.
fn bent_fibre_bar(cells_across: usize, fibre_ratio: f64) -> (f64, f64, f64) {
    use crate::tissue::fibre::TendonFibre;
    let divisions = [cells_across, cells_across, 8 * cells_across];
    let (side, length) = (0.01, 0.08);
    // A tendon-like law that is linear-ish near slack: reference stress
    // chosen so the small-strain fibre modulus is about fibre_ratio · 3μ.
    let law = TendonFibre {
        reference_stress: fibre_ratio * 3.0 * SHEAR * 0.033 * 3.0,
        strain_at_reference_stress: 0.033,
        reference_norm_length: 1.0,
    };
    let solid = match Solid::block(
        Vector3::zeros(),
        Vector3::new(side, side, length),
        divisions,
        Material {
            shear_modulus: SHEAR,
            bulk_modulus: 1000.0 * SHEAR,
            fibre_law: Some(Box::new(law)),
        },
        Vector3::z(),
    ) {
        Ok(solid) => solid,
        Err(error) => panic!("{error}"),
    };
    let count = solid.node_count();
    let mut held: Vec<Held> = vec![[false; 3]; count];
    for j in 0..=divisions[1] {
        for i in 0..=divisions[0] {
            held[node(divisions, i, j, 0)] = [true; 3];
        }
    }
    let tip: Vec<usize> = (0..=divisions[1])
        .flat_map(|j| (0..=divisions[0]).map(move |i| node(divisions, i, j, divisions[2])))
        .collect();
    let load = 2.0e-4;
    let mut loads = vec![Vector3::zeros(); count];
    for &n in &tip {
        loads[n].x = load / tip.len() as f64;
    }
    // Pre-stretch along the fibres so they are taut.
    let mut x: Vec<Vector3<f64>> = solid.reference().to_vec();
    let report = equilibrium(&solid, &mut x, &held, &loads, &[0.0], &options())
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(report.converged, "{report:?}");
    let deflection = tip
        .iter()
        .map(|&n| x[n].x - solid.reference()[n].x)
        .sum::<f64>()
        / tip.len() as f64;
    let raw = sampled(&solid, &x, &[0.0]);
    let nodal = recovered(&solid, &raw, RecoveryMethod::Patch);
    // At the plane halfway along, away from the clamp's corners, where the
    // stress is singular and no refinement settles it.
    let middle = (0..=divisions[1])
        .flat_map(|j| (0..=divisions[0]).map(move |i| node(divisions, i, j, divisions[2] / 2)))
        .map(|n| nodal.fibre_passive[n])
        .fold(0.0, f64::max);
    (deflection, middle, nodal.relative_error)
}

#[test]
#[ignore = "a refinement study that takes about a minute; run by hand"]
fn measure_fibre_stress_under_refinement() {
    // Q1/P0 bricks with stiff fibres can lock along the fibres
    // (karabelas2022): the answer then converges slowly, from too stiff.
    // A clamped bar bent by an end load, its fibres along it 10 and 300
    // times as stiff as the ground substance, on 1, 2, 4 and 8 bricks
    // across: tip deflection, largest fibre tension halfway along and the
    // relative error indicator.
    for ratio in [10.0, 300.0] {
        println!("\nfibres {ratio} × the ground substance");
        println!(
            "| bricks across | tip deflection (mm) | fibre tension halfway along (kPa) | ZZ relative |"
        );
        println!("|---|---|---|---|");
        for across in [1, 2, 4, 8] {
            let (deflection, root, error) = bent_fibre_bar(across, ratio);
            println!(
                "| {across} | {:.4} | {:.3} | {:.3} |",
                deflection * 1e3,
                root * 1e-3,
                error
            );
        }
    }
}

#[test]
fn the_known_normal_traction_replaces_the_pressure_and_keeps_the_deviator() {
    // Any recovered stress, any normal (not of unit length), a known
    // pressure: the result's normal traction is the known one, its
    // deviator and its shear traction on the surface are the recovered
    // ones, and its stress along the surface is the deviator's less the
    // deviator's normal part and the known pressure.
    let recovered = Matrix3::new(120.0, 30.0, -12.0, 30.0, -45.0, 8.0, -12.0, 8.0, 70.0);
    let normal = Vector3::new(0.3, -1.2, 0.7);
    let n = normal.normalize();
    let tangent = n.cross(&Vector3::x()).normalize();
    let deviator = |m: &Matrix3<f64>| m - Matrix3::identity() * (m.trace() / 3.0);
    let shear = |m: &Matrix3<f64>| {
        let t = m * n;
        t - n * n.dot(&t)
    };
    for pressing in [0.0, 250.0] {
        let Some(read) = with_known_normal_traction(&recovered, &normal, pressing) else {
            panic!("a valid normal");
        };
        assert!((n.dot(&(read.cauchy * n)) + pressing).abs() < 1e-12);
        assert!((deviator(&read.cauchy) - deviator(&recovered)).norm() < 1e-12);
        assert!((shear(&read.cauchy) - shear(&recovered)).norm() < 1e-12);
        let s = deviator(&recovered);
        let along = tangent.dot(&(read.cauchy * tangent));
        let expected = tangent.dot(&(s * tangent)) - n.dot(&(s * n)) - pressing;
        assert!((along - expected).abs() < 1e-12);
        assert!((read.recovered_pressure + recovered.trace() / 3.0).abs() < 1e-12);
        assert!((read.cauchy.trace() / -3.0 - read.pressure).abs() < 1e-12);
    }
    assert!(with_known_normal_traction(&recovered, &Vector3::zeros(), 0.0).is_none());
}
