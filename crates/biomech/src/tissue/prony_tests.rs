//! Unit tests of [`super`]: the term's force and stiffness against its
//! energy, rigid motion, the small-strain moduli of the matrix shapes, and
//! the branch recursion against the analytic spectrum (R14c test 1 and
//! R14d tests T1, T6 and T10 on one brick).

use super::*;
use crate::tissue::fibre::TendonFibre;
use crate::tissue::solid::{Element, Material};
use nalgebra::Rotation3;

fn unit_cube(fibre_law: bool) -> Solid {
    let reference: Vec<Vector3<f64>> = (0..8)
        .map(|a| {
            Vector3::new(
                0.01 * (a & 1) as f64,
                0.01 * ((a >> 1) & 1) as f64,
                0.01 * ((a >> 2) & 1) as f64,
            )
        })
        .collect();
    let law: Option<Box<dyn FibreLaw + Send + Sync>> = fibre_law.then(|| {
        Box::new(TendonFibre {
            reference_stress: 3.0e7,
            strain_at_reference_stress: 0.049,
            reference_norm_length: 1.0,
        }) as Box<dyn FibreLaw + Send + Sync>
    });
    match Solid::new(
        reference,
        vec![Element {
            nodes: [0, 1, 2, 3, 4, 5, 6, 7],
            material: 0,
            fibre: Vector3::new(0.6, 0.0, 0.8),
            activation_group: 0,
            fill: 1.0,
        }],
        vec![Material {
            shear_modulus: 5230.0,
            bulk_modulus: 5.23e6,
            fibre_law: law,
        }],
    ) {
        Ok(solid) => solid,
        Err(error) => panic!("{error}"),
    }
}

fn matrix_law(ratio: f64) -> BodyLaw {
    BodyLaw {
        matrix: Some(MatrixLaw {
            series: PronySeries {
                equilibrium: 448.0 / 5230.0,
                terms: [(1e-3, 2021.0), (1e-2, 1325.0), (0.1, 828.0)]
                    .iter()
                    .map(|&(time, g)| PronyTerm {
                        time,
                        modulus: g / 5230.0,
                    })
                    .collect(),
            },
            shape: MatrixShape {
                transverse_ratio: ratio,
            },
        }),
        matrix_reference: vec![5230.0],
        fibre: None,
        fibre_modulus: vec![0.0],
    }
}

fn fibre_law() -> BodyLaw {
    BodyLaw {
        matrix: None,
        matrix_reference: vec![0.0],
        fibre: Some(FibreBranches {
            series: PronySeries {
                equilibrium: 0.0,
                terms: [
                    (1e-3, 0.0977),
                    (1e-2, 0.0806),
                    (0.1, 0.0766),
                    (1.0, 0.075),
                    (10.0, 0.0489),
                ]
                .iter()
                .map(|&(time, modulus)| PronyTerm { time, modulus })
                .collect(),
            },
            relaxed: 0.8,
        }),
        fibre_modulus: vec![1.0e9],
    }
}

fn shape(scale: f64, along: f64) -> Vec<Vector3<f64>> {
    (0..8)
        .map(|a| {
            let p = Vector3::new(
                0.01 * (a & 1) as f64,
                0.01 * ((a >> 1) & 1) as f64,
                0.01 * ((a >> 2) & 1) as f64,
            );
            let fibre = Vector3::new(0.6, 0.0, 0.8);
            p + Vector3::new(
                scale * (0.3 * p.y + 0.1 * p.z) + 1e-4 * (a as f64).sin() * scale,
                scale * (-0.2 * p.x + 0.15 * p.z),
                scale * 0.05 * p.x,
            ) + fibre * (along * fibre.dot(&p))
        })
        .collect()
}

/// A state with every branch loaded, from a step out of the reference.
fn loaded(law: &BodyLaw, solid: &Solid) -> BodyState {
    let state = BodyState::relaxed(law);
    let start = solid.reference().to_vec();
    let end = shape(0.2, 0.03);
    let step = match BodyStep::begin(law, &state, solid, &start, Some(0.004)) {
        Ok(step) => step,
        Err(error) => panic!("{error}"),
    };
    match advance(law, &state, &step, solid, &start, &end) {
        Ok(next) => next,
        Err(error) => panic!("{error}"),
    }
}

fn evaluate(
    term: &Viscoelastic<'_>,
    x: &[Vector3<f64>],
    curvature: Curvature,
) -> (f64, Vec<Vector3<f64>>, SMatrix<f64, 24, 24>) {
    let mut gradient = vec![Vector3::zeros(); x.len()];
    let mut matrix = BlockMatrix::for_elements(x.len(), &term.couplings());
    let energy = match term.accumulate(x, &mut gradient, Some(&mut matrix), curvature) {
        Ok(energy) => energy,
        Err(error) => panic!("{error}"),
    };
    let mut dense = SMatrix::<f64, 24, 24>::zeros();
    for (row, column, block) in matrix.blocks() {
        for i in 0..3 {
            for k in 0..3 {
                dense[(3 * row + i, 3 * column + k)] += block[(i, k)];
            }
        }
    }
    (energy, gradient, dense)
}

#[test]
fn the_force_is_the_derivative_of_the_energy_and_the_stiffness_of_the_force() {
    for (law, with_fibre) in [
        (matrix_law(1.0), false),
        (matrix_law(0.27), false),
        (fibre_law(), true),
    ] {
        let solid = unit_cube(with_fibre);
        let state = loaded(&law, &solid);
        let start = shape(0.2, 0.03);
        let step = match BodyStep::begin(&law, &state, &solid, &start, Some(0.005)) {
            Ok(step) => step,
            Err(error) => panic!("{error}"),
        };
        let term = Viscoelastic {
            bodies: vec![ViscoelasticBody {
                solid: &solid,
                offset: 0,
                law: &law,
                step: &step,
            }],
        };
        let x = shape(0.35, 0.045);
        let (_, gradient, matrix) = evaluate(&term, &x, Curvature::Exact);
        let scale = gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
        assert!(scale > 0.0);
        let h = 1e-7;
        for a in 0..8 {
            for i in 0..3 {
                let (mut plus, mut minus) = (x.clone(), x.clone());
                plus[a][i] += h;
                minus[a][i] -= h;
                let (up, gu, _) = evaluate(&term, &plus, Curvature::Exact);
                let (down, gd, _) = evaluate(&term, &minus, Curvature::Exact);
                let numeric = (up - down) / (2.0 * h);
                assert!(
                    (numeric - gradient[a][i]).abs() < 1e-6 * scale,
                    "energy slope {numeric}, force {}",
                    gradient[a][i]
                );
                for b in 0..8 {
                    for k in 0..3 {
                        let numeric = (gu[b][k] - gd[b][k]) / (2.0 * h);
                        let exact = matrix[(3 * b + k, 3 * a + i)];
                        assert!(
                            (numeric - exact).abs() < 1e-5 * scale / 0.01,
                            "({b},{k})-({a},{i}): {numeric} against {exact}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_rigid_motion_of_the_loaded_branches_moves_no_energy_and_no_net_force() {
    for (law, with_fibre) in [(matrix_law(0.27), false), (fibre_law(), true)] {
        let solid = unit_cube(with_fibre);
        let state = loaded(&law, &solid);
        let start = shape(0.2, 0.03);
        let before = match stored_energy(&law, &state, &solid, &start) {
            Ok(energy) => energy,
            Err(error) => panic!("{error}"),
        };
        for angle in [0.5, 2.0] {
            let rotation = Rotation3::from_axis_angle(
                &nalgebra::Unit::new_normalize(Vector3::new(1.0, 2.0, -0.5)),
                angle,
            );
            let moved: Vec<Vector3<f64>> = start
                .iter()
                .map(|p| rotation * p + Vector3::new(0.3, -0.1, 0.02))
                .collect();
            // R14d T6: a rigid motion in four steps dissipates nothing.
            let mut state_now = state.clone();
            let mut x_now = start.clone();
            for quarter in 1..=4 {
                let partial = Rotation3::from_axis_angle(
                    &nalgebra::Unit::new_normalize(Vector3::new(1.0, 2.0, -0.5)),
                    angle * quarter as f64 / 4.0,
                );
                let x_next: Vec<Vector3<f64>> = start
                    .iter()
                    .map(|p| partial * p + Vector3::new(0.3, -0.1, 0.02) * (quarter as f64 / 4.0))
                    .collect();
                let step = match BodyStep::begin(&law, &state_now, &solid, &x_now, Some(1e-9)) {
                    Ok(step) => step,
                    Err(error) => panic!("{error}"),
                };
                state_now = match advance(&law, &state_now, &step, &solid, &x_now, &x_next) {
                    Ok(next) => next,
                    Err(error) => panic!("{error}"),
                };
                x_now = x_next;
            }
            let after = match stored_energy(&law, &state_now, &solid, &moved) {
                Ok(energy) => energy,
                Err(error) => panic!("{error}"),
            };
            // The same four steps held still: the branches relax alike, so
            // the rigid motion itself stores and dissipates nothing.
            let mut held = state.clone();
            for _ in 0..4 {
                let step = match BodyStep::begin(&law, &held, &solid, &start, Some(1e-9)) {
                    Ok(step) => step,
                    Err(error) => panic!("{error}"),
                };
                held = match advance(&law, &held, &step, &solid, &start, &start) {
                    Ok(next) => next,
                    Err(error) => panic!("{error}"),
                };
            }
            let still = match stored_energy(&law, &held, &solid, &start) {
                Ok(energy) => energy,
                Err(error) => panic!("{error}"),
            };
            assert!(
                still <= before && before - still < 1e-4 * before.abs(),
                "{before} {still}"
            );
            assert!(
                (after - still).abs() < 1e-12 * before.abs().max(1e-9),
                "{before} J held {still} J, turned {after} J"
            );
            // The term's forces on the rotated shape have no resultant.
            let step = match BodyStep::begin(&law, &state, &solid, &start, Some(0.005)) {
                Ok(step) => step,
                Err(error) => panic!("{error}"),
            };
            let term = Viscoelastic {
                bodies: vec![ViscoelasticBody {
                    solid: &solid,
                    offset: 0,
                    law: &law,
                    step: &step,
                }],
            };
            let (_, gradient, _) = evaluate(&term, &moved, Curvature::Exact);
            let net: Vector3<f64> = gradient.iter().sum();
            let size = gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
            assert!(net.norm() < 1e-9 * size.max(1e-12), "net {net}");
        }
    }
}

#[test]
fn the_anisotropic_shape_has_the_two_shear_moduli() {
    // Small simple shears at the reference, fibre along x: in the x–y
    // plane (containing the fibre) the modulus is 1, in the y–z plane r.
    let fibre = Vector3::new(1.0, 0.0, 0.0);
    let r = 0.27;
    let shape = MatrixShape {
        transverse_ratio: r,
    };
    let energy = |f: &Matrix3<f64>| match matrix_response(f, shape, &fibre, 1.0, false) {
        Ok((w, _, _)) => w,
        Err(error) => panic!("{error}"),
    };
    let gamma = 1e-3;
    let mut along = Matrix3::identity();
    along[(1, 0)] = gamma; // displacement along y varying with x: shear in x–y
    let mut across = Matrix3::identity();
    across[(1, 2)] = gamma; // shear in the y–z plane
    assert!((2.0 * energy(&along) / (gamma * gamma) - 1.0).abs() < 1e-3);
    assert!((2.0 * energy(&across) / (gamma * gamma) - r).abs() < 1e-3);
    // No energy from the anisotropic part under stretch along the fibres.
    let stretch = Matrix3::from_diagonal(&Vector3::new(
        1.2,
        1.0 / 1.2_f64.sqrt(),
        1.0 / 1.2_f64.sqrt(),
    ));
    let iso = match matrix_response(&stretch, MatrixShape::ISOTROPIC, &fibre, r, false) {
        Ok((w, _, _)) => w,
        Err(error) => panic!("{error}"),
    };
    assert!((energy(&stretch) - iso).abs() < 1e-12);
}
