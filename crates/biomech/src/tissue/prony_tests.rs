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

fn matrix_law(ratio: f64, branches: BranchStrain) -> BodyLaw {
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
            branches,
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
        (matrix_law(1.0, BranchStrain::Isochoric), false),
        (matrix_law(0.27, BranchStrain::Isochoric), false),
        (matrix_law(1.0, BranchStrain::Green), false),
        (matrix_law(0.27, BranchStrain::Green), false),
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
    for (law, with_fibre) in [
        (matrix_law(0.27, BranchStrain::Isochoric), false),
        (matrix_law(0.27, BranchStrain::Green), false),
        (fibre_law(), true),
    ] {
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
    // A small isochoric stretch along the fibres: the isotropic stiffness,
    // energy (3/2) ε² per unit modulus.
    let e: f64 = 1e-3;
    let l = 1.0 + e;
    let stretch = Matrix3::from_diagonal(&Vector3::new(l, 1.0 / l.sqrt(), 1.0 / l.sqrt()));
    assert!(
        (energy(&stretch) / (1.5 * e * e) - 1.0).abs() < 1e-2,
        "{}",
        energy(&stretch)
    );
}

#[test]
fn the_green_branches_have_the_shapes_small_strain_moduli() {
    // Per unit modulus, φ = ½ e : Ŝ_G(e): simple shear in a plane holding
    // the fibre stores γ²/2, across it r γ²/2, an isochoric stretch along
    // it (3/2) ε², as the neo-Hookean and transversely isotropic shapes do.
    let fibre = Vector3::new(1.0, 0.0, 0.0);
    let r = 0.27;
    let shape = MatrixShape {
        transverse_ratio: r,
    };
    let phi = |f: &Matrix3<f64>| {
        let e = (f.transpose() * f - Matrix3::identity()) * 0.5;
        green_unit_energy(&e, shape, &fibre)
    };
    let gamma = 1e-3;
    let mut along = Matrix3::identity();
    along[(1, 0)] = gamma;
    let mut across = Matrix3::identity();
    across[(1, 2)] = gamma;
    assert!((2.0 * phi(&along) / (gamma * gamma) - 1.0).abs() < 1e-3);
    assert!((2.0 * phi(&across) / (gamma * gamma) - r).abs() < 1e-3);
    let e: f64 = 1e-3;
    let l = 1.0 + e;
    let stretch = Matrix3::from_diagonal(&Vector3::new(l, 1.0 / l.sqrt(), 1.0 / l.sqrt()));
    assert!((phi(&stretch) / (1.5 * e * e) - 1.0).abs() < 1e-2);
    // A dilation stores nothing in the branches.
    assert!(phi(&(Matrix3::identity() * 1.3)).abs() < 1e-15);
    // The branch energy inverts 𝔸: for Q = 2g 𝔸 ε it is g ε : 𝔸 : ε.
    let mut eps = Matrix3::new(0.1, 0.03, -0.02, 0.03, -0.04, 0.05, -0.02, 0.05, -0.06);
    eps -= Matrix3::identity() * (eps.trace() / 3.0);
    let g = 700.0;
    let q = green_unit_stress(&eps, shape, &fibre) * g;
    let expected = g * green_unit_energy(&eps, shape, &fibre);
    let found = green_branch_energy(&q, g, shape, &fibre);
    assert!((found / expected - 1.0).abs() < 1e-12, "{found} {expected}");
}

/// Drives one brick of `law` through `shapes`, a step of `dt` each, and
/// returns per step the work of the term's forces (the ledger's mean of the
/// forces at the step's two ends, each with its own step's potential) and
/// the stored energy at its end, starting from the first shape at rest.
fn ledger_of(law: &BodyLaw, shapes: &[Vec<Vector3<f64>>], dt: f64) -> Vec<(f64, f64)> {
    let solid = unit_cube(false);
    let mut state = BodyState::relaxed(law);
    let force = |state: &BodyState, start: &[Vector3<f64>], x: &[Vector3<f64>]| {
        let step = match BodyStep::begin(law, state, &solid, start, Some(dt)) {
            Ok(step) => step,
            Err(error) => panic!("{error}"),
        };
        let mut gradient = vec![Vector3::zeros(); x.len()];
        {
            let term = Viscoelastic {
                bodies: vec![ViscoelasticBody {
                    solid: &solid,
                    offset: 0,
                    law,
                    step: &step,
                }],
            };
            if let Err(error) = term.accumulate(x, &mut gradient, None, Curvature::Exact) {
                panic!("{error}");
            }
        }
        (step, gradient)
    };
    let mut out = Vec::new();
    let mut last: Option<Vec<Vector3<f64>>> = None;
    for pair in shapes.windows(2) {
        let (x0, x1) = (&pair[0], &pair[1]);
        let (step, f1) = force(&state, x0, x1);
        let f0 = last.clone().unwrap_or_else(|| f1.clone());
        let mut work = 0.0;
        for a in 0..8 {
            work += (x1[a] - x0[a]).dot(&((f0[a] + f1[a]) * 0.5));
        }
        state = match advance(law, &state, &step, &solid, x0, x1) {
            Ok(next) => next,
            Err(error) => panic!("{error}"),
        };
        let stored = match stored_energy(law, &state, &solid, x1) {
            Ok(energy) => energy,
            Err(error) => panic!("{error}"),
        };
        out.push((work, stored));
        last = Some(f1);
    }
    out
}

/// A brick sheared, stretched and squeezed to a fifth of its volume and
/// back, in `n` shapes.
fn squeezed_cycle(n: usize) -> Vec<Vec<Vector3<f64>>> {
    (0..=n)
        .map(|k| {
            let s = (std::f64::consts::PI * k as f64 / (n as f64 / 2.0)).sin();
            let squeeze = 1.0 - 0.41 * s.max(0.0);
            (0..8)
                .map(|a| {
                    let p = Vector3::new(
                        0.01 * (a & 1) as f64,
                        0.01 * ((a >> 1) & 1) as f64,
                        0.01 * ((a >> 2) & 1) as f64,
                    );
                    Vector3::new(
                        squeeze * p.x + 0.6 * s * p.y,
                        squeeze * p.y + 0.2 * s * p.z,
                        (1.0 + 0.5 * s.min(0.0).abs()) * squeeze * p.z,
                    )
                })
                .collect()
        })
        .collect()
}

#[test]
fn the_green_branches_book_a_dissipation_that_is_never_negative_at_large_strain() {
    // With the Green branches the stored energy is never negative and never
    // more than the work done, and each step's work less the change of
    // stored energy (the dissipation) is not negative beyond the
    // quadrature's error, through shear, stretch and a squeeze to a fifth
    // of the volume, in 5 ms steps.
    for ratio in [1.0, 0.27] {
        let law = matrix_law(ratio, BranchStrain::Green);
        let lines = ledger_of(&law, &squeezed_cycle(120), 0.005);
        let mut before = 0.0;
        let mut work_total = 0.0;
        let scale = lines.iter().map(|(w, _)| w.abs()).fold(0.0, f64::max);
        let mut lowest = f64::INFINITY;
        for (work, stored) in &lines {
            work_total += work;
            let dissipated = work - (stored - before);
            lowest = lowest.min(dissipated / scale);
            assert!(*stored >= 0.0);
            assert!(
                *stored <= work_total + 1e-9 * scale,
                "{stored} {work_total}"
            );
            before = *stored;
        }
        assert!(
            lowest > -2e-3,
            "ratio {ratio}: lowest step's dissipation {lowest} of the largest work"
        );
        assert!(work_total > 0.0);
    }
    // Round P14's isochoric branches on the same cycle, for the record
    // (printed, not asserted): their stored-energy estimate is not a free
    // energy at this strain.
    let law = matrix_law(1.0, BranchStrain::Isochoric);
    let lines = ledger_of(&law, &squeezed_cycle(120), 0.005);
    let scale = lines.iter().map(|(w, _)| w.abs()).fold(0.0, f64::max);
    let (mut before, mut lowest, mut work_total, mut over) = (0.0, f64::INFINITY, 0.0, 0.0_f64);
    for (work, stored) in &lines {
        work_total += work;
        lowest = lowest.min((work - (stored - before)) / scale);
        over = over.max(stored - work_total);
        before = *stored;
    }
    println!(
        "isochoric branches: lowest step's dissipation {lowest:.3e} of the largest work; stored \
         above the work done by up to {:.3e} of it",
        over / scale
    );
}
