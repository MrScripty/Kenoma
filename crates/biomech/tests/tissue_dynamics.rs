//! The tissue's weight and inertia (`biomech::tissue::dynamics`), on a
//! block of relaxed muscle bound by its base to a carriage that slides
//! along x.
//!
//! - its weight: the reaction at the base is the block's weight, and a
//!   column hanging from its top stretches as the linear theory says;
//! - free fall: with nothing bound, every integrator falls at `g`;
//! - free vibration: released from the shape its weight gave it sideways,
//!   the block rings at the frequency of its lowest mode; backward Euler
//!   damps the ringing by its known factor, the trapezoidal rule does not;
//!   the period converges at second order;
//! - a sudden stop of the carriage: the quasi-static block follows the
//!   carriage exactly, the block with inertia lags and rings; the momentum
//!   the carriage gives the block and the energy it puts in are accounted
//!   for.
//!
//! `--nocapture` prints the measured frequencies and damping.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::tissue::attached::Attachment;
use biomech::tissue::coupled::{CoupledTissue, CouplingSettings, TissueBody};
use biomech::tissue::dynamics::{BodyMass, InertiaOptions, Integrator, MassMatrix, TissueDynamics};
use biomech::tissue::solid::{Curvature, Material, NewtonOptions, Solid};
use biomech::tissue::system::System;
use nalgebra::{DMatrix, DVector, Matrix3, SymmetricEigen, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// Relaxed muscle: the ground substance's shear modulus (`eby2015`) and
/// the density of fresh muscle (Mendez and Keys 1960 as quoted by
/// Ward and Lieber 2005); the bulk modulus is held at a thousand times the
/// shear, enough to make the block nearly incompressible without making the
/// test slow.
const SHEAR: f64 = 5230.0;
const DENSITY: f64 = 1060.0;
const GRAVITY: f64 = 9.80665;
/// The block: 40 mm on each side, in 10 mm bricks.
const SIDE: f64 = 0.04;
const DIVISIONS: usize = 4;

fn material(shear: f64) -> Material {
    Material {
        shear_modulus: shear,
        bulk_modulus: 1000.0 * shear,
        fibre_law: None,
    }
}

/// One carriage sliding along x, with gravity `gravity`.
fn carriage(gravity: Vector3<f64>) -> Result<Multibody, Box<dyn Error>> {
    Ok(Multibody::new(
        &[LinkSpec {
            name: "carriage".into(),
            parent: None,
            joint: Joint::Prismatic { axis: Vector3::x() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: 1.0,
            com: Vector3::zeros(),
            inertia_about_com: Matrix3::identity() * 1e-3,
        }],
        gravity,
    )?)
}

fn settings() -> CouplingSettings {
    CouplingSettings::without_contact(
        NewtonOptions {
            force_tolerance: 1e-9,
            max_iterations: 100,
            linear_tolerance: 1e-12,
            max_linear_iterations: 10_000,
        },
        4,
    )
}

/// A block of `size` in `divisions` bricks with its corner at the origin,
/// bound to the carriage at its face `y = 0` when `base`, at its face
/// `y = size.y` when `top`.
fn block(
    size: Vector3<f64>,
    divisions: [usize; 3],
    shear: f64,
    (base, top): (bool, bool),
) -> Result<TissueBody, Box<dyn Error>> {
    let solid = Solid::block(
        Vector3::zeros(),
        size,
        divisions,
        material(shear),
        Vector3::y(),
    )?;
    let attachments = solid
        .reference()
        .iter()
        .enumerate()
        .filter(|(_, p)| (base && p.y.abs() < 1e-12) || (top && (p.y - size.y).abs() < 1e-12))
        .map(|(node, p)| Attachment {
            node,
            link: 0,
            location: *p,
        })
        .collect();
    let start = solid.reference().to_vec();
    Ok(TissueBody {
        solid,
        attachments,
        touch: None,
        start,
    })
}

fn cube(base: bool) -> Result<CoupledTissue, Box<dyn Error>> {
    let body = block(Vector3::repeat(SIDE), [DIVISIONS; 3], SHEAR, (base, false))?;
    let bricks = body.solid.elements().len();
    let mut tissue = CoupledTissue::new(vec![body], Vec::new(), &[], &[], settings())?;
    tissue.set_densities(0, &vec![DENSITY; bricks])?;
    Ok(tissue)
}

fn at(x: f64) -> DVector<f64> {
    DVector::from_element(1, x)
}

/// Index of the node at the middle of the block's top face.
fn top_middle(tissue: &CoupledTissue) -> usize {
    let positions = tissue.body(0).map(|b| b.solid.reference()).unwrap_or(&[]);
    positions
        .iter()
        .position(|p| {
            (p.x - SIDE / 2.0).abs() < 1e-12
                && (p.z - SIDE / 2.0).abs() < 1e-12
                && (p.y - SIDE).abs() < 1e-12
        })
        .unwrap_or(0)
}

#[test]
fn the_block_weighs_its_volume_times_its_density_and_its_base_carries_it() -> TestResult {
    let mut tissue = cube(true)?;
    let mass = tissue.body_mass(0).ok_or("no mass")?.total();
    let expected = DENSITY * SIDE.powi(3);
    assert!(
        (mass / expected - 1.0).abs() < 1e-12,
        "{mass} kg against {expected}"
    );
    // Hanging still under its weight, the base pulls the carriage down by
    // the weight, and the carriage's joint (along x) feels nothing.
    let gravity = Vector3::new(0.0, -GRAVITY, 0.0);
    tissue.dynamics.gravity = Some(gravity);
    let skeleton = carriage(gravity)?;
    let load = tissue.hold(&skeleton, &at(0.0), &[vec![0.0]])?;
    let force: Vector3<f64> = load.bodies[0].attachments.iter().map(|a| a.force).sum();
    assert!(
        (force - gravity * mass).norm() < 1e-7,
        "the base carries {force:?} against a weight of {:?}",
        gravity * mass
    );
    assert!(load.joint_forces[0].abs() < 1e-7);
    // Off, the block is weightless and nothing moves: the default path.
    let mut weightless = cube(true)?;
    let load = weightless.hold(&skeleton, &at(0.0), &[vec![0.0]])?;
    let force: Vector3<f64> = load.bodies[0].attachments.iter().map(|a| a.force).sum();
    assert!(force.norm() < 1e-12);
    Ok(())
}

#[test]
fn a_column_hanging_from_its_top_stretches_as_the_linear_theory_says() -> TestResult {
    // A column 10 × 100 × 10 mm hangs from its top face; stiff enough
    // (50 kPa) for its strain to be small. Linear theory for a bar under its
    // own weight: δ = ρ g L² / (2 E), with E = 3 μ for an incompressible
    // solid; the bound top face cannot narrow, which stiffens the column a
    // little near it.
    let (side, length, shear) = (0.01, 0.1, 5.0e4);
    let body = block(
        Vector3::new(side, length, side),
        [2, 20, 2],
        shear,
        (false, true),
    )?;
    let bricks = body.solid.elements().len();
    let bottom: Vec<usize> = (0..body.solid.node_count())
        .filter(|&n| body.solid.reference()[n].y.abs() < 1e-12)
        .collect();
    let mut tissue = CoupledTissue::new(vec![body], Vec::new(), &[], &[], settings())?;
    tissue.set_densities(0, &vec![DENSITY; bricks])?;
    let gravity = Vector3::new(0.0, -GRAVITY, 0.0);
    tissue.dynamics.gravity = Some(gravity);
    tissue.hold(&carriage(gravity)?, &at(0.0), &[vec![0.0]])?;
    let drop: f64 = bottom
        .iter()
        .map(|&n| -tissue.positions(0)[n].y)
        .sum::<f64>()
        / bottom.len() as f64;
    let theory = DENSITY * GRAVITY * length * length / (2.0 * 3.0 * shear);
    println!(
        "column under its own weight: bottom drops {:.4} mm, linear theory {:.4} mm",
        drop * 1e3,
        theory * 1e3
    );
    assert!(
        (drop / theory - 1.0).abs() < 0.1,
        "{drop} m against {theory} m"
    );
    Ok(())
}

#[test]
fn a_free_block_falls_at_g_with_every_integrator() -> TestResult {
    let gravity = Vector3::new(0.0, -GRAVITY, 0.0);
    let skeleton = carriage(gravity)?;
    let dt = 0.005;
    for integrator in [
        Integrator::BackwardEuler,
        Integrator::TRAPEZOIDAL,
        Integrator::bossak(0.5),
        Integrator::Bdf2,
    ] {
        for mass in [MassMatrix::Lumped, MassMatrix::Consistent] {
            let mut tissue = cube(false)?;
            let total = tissue.body_mass(0).ok_or("no mass")?.total();
            tissue.dynamics = TissueDynamics {
                gravity: Some(gravity),
                inertia: Some(InertiaOptions { integrator, mass }),
            };
            let steps = 10;
            for _ in 0..steps {
                tissue.step(&skeleton, &at(0.0), &[vec![0.0]], dt)?;
            }
            // Momentum after the steps: the weight times the time, exactly,
            // for backward Euler and BDF2 (whose first step is backward
            // Euler). A motion begins at rest with no acceleration, which is
            // right from a balance; begun out of balance, as here, the
            // Newmark family's first step takes the acceleration at its
            // start as zero and the block falls half a step late.
            let momentum = tissue.momentum();
            // (Exactly half a step for the trapezoidal rule; the Bossak
            // members settle to the same after a few steps.)
            let (late, tolerance) = match integrator {
                Integrator::Newmark { alpha_m, .. } if alpha_m != 0.0 => (0.5 * dt, 1e-3),
                Integrator::Newmark { .. } => (0.5 * dt, 1e-9),
                _ => (0.0, 1e-9),
            };
            let expected = gravity * total * (dt * steps as f64 - late);
            assert!(
                (momentum - expected).norm() < tolerance * expected.norm(),
                "{integrator:?} {mass:?}: momentum {momentum:?}, expected {expected:?}"
            );
        }
    }
    Ok(())
}

/// The discrete frequency of the block's lowest mode, in hertz: from the
/// stiffness at rest and the lumped mass, over the free coordinates.
fn lowest_frequency(tissue: &CoupledTissue) -> Result<f64, Box<dyn Error>> {
    let body = tissue.body(0).ok_or("no body")?;
    let solid = &body.solid;
    let mut system = System::new();
    let activations = [0.0];
    system.add_body(solid, &activations, None);
    let mut stiffness = system.stiffness_pattern();
    system.evaluate(solid.reference(), Some(&mut stiffness), Curvature::Exact)?;
    let bound: Vec<bool> = (0..solid.node_count())
        .map(|n| body.attachments.iter().any(|a| a.node == n))
        .collect();
    let free: Vec<usize> = (0..solid.node_count()).filter(|&n| !bound[n]).collect();
    let mut index = vec![usize::MAX; solid.node_count()];
    for (slot, &node) in free.iter().enumerate() {
        index[node] = slot;
    }
    let size = 3 * free.len();
    let mass = BodyMass::new(solid, &vec![DENSITY; solid.elements().len()])?;
    let mut matrix = DMatrix::<f64>::zeros(size, size);
    for (row, column, block) in stiffness.blocks() {
        let (i, j) = (index[row], index[column]);
        if i == usize::MAX || j == usize::MAX {
            continue;
        }
        let scale = 1.0 / (mass.lumped()[row] * mass.lumped()[column]).sqrt();
        for a in 0..3 {
            for b in 0..3 {
                matrix[(3 * i + a, 3 * j + b)] += block[(a, b)] * scale;
            }
        }
    }
    let eigen = SymmetricEigen::new(matrix);
    let smallest = eigen
        .eigenvalues
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    Ok(smallest.sqrt() / (2.0 * std::f64::consts::PI))
}

/// The block released from the shape a sideways weight gave it, stepped
/// `steps` times by `integrator` with mass matrix `mass`: the top middle
/// node's x displacement from rest after each step.
fn ring(
    integrator: Integrator,
    mass: MassMatrix,
    dt: f64,
    steps: usize,
) -> Result<Vec<f64>, Box<dyn Error>> {
    let mut tissue = cube(true)?;
    let skeleton = carriage(Vector3::zeros())?;
    let node = top_middle(&tissue);
    let rest = tissue.positions(0)[node].x;
    tissue.dynamics.gravity = Some(Vector3::new(GRAVITY, 0.0, 0.0));
    tissue.hold(&skeleton, &at(0.0), &[vec![0.0]])?;
    tissue.dynamics = TissueDynamics {
        gravity: None,
        inertia: Some(InertiaOptions { integrator, mass }),
    };
    let mut out = vec![tissue.positions(0)[node].x - rest];
    for _ in 0..steps {
        tissue.step(&skeleton, &at(0.0), &[vec![0.0]], dt)?;
        out.push(tissue.positions(0)[node].x - rest);
    }
    Ok(out)
}

/// Mean period, in seconds, from the upward zero crossings (interpolated),
/// and the mean ratio of each maximum to the one before.
fn period_and_decay(series: &[f64], dt: f64) -> (f64, f64) {
    let mut crossings = Vec::new();
    for (index, pair) in series.windows(2).enumerate() {
        if pair[0] < 0.0 && pair[1] >= 0.0 {
            crossings.push((index as f64 + pair[0] / (pair[0] - pair[1])) * dt);
        }
    }
    let period = match (crossings.first(), crossings.last()) {
        (Some(first), Some(last)) if crossings.len() > 1 => {
            (last - first) / (crossings.len() - 1) as f64
        }
        _ => f64::NAN,
    };
    let peaks: Vec<f64> = series
        .windows(3)
        .filter(|w| w[1] > w[0] && w[1] >= w[2] && w[1] > 0.0)
        .map(|w| w[1])
        .collect();
    let ratios: Vec<f64> = peaks.windows(2).map(|p| p[1] / p[0]).collect();
    let decay = if ratios.is_empty() {
        f64::NAN
    } else {
        ratios
            .iter()
            .product::<f64>()
            .powf(1.0 / ratios.len() as f64)
    };
    (period, decay)
}

#[test]
fn a_released_block_rings_at_its_lowest_mode_and_the_integrators_damp_it_as_known() -> TestResult {
    let tissue = cube(true)?;
    let frequency = lowest_frequency(&tissue)?;
    // Quarter-wave shear frequency of a layer as thick as the block.
    let layer = (SHEAR / DENSITY).sqrt() / (4.0 * SIDE);
    println!(
        "lowest mode of the 40 mm block of relaxed muscle: {frequency:.2} Hz (a shear layer as \
         thick: {layer:.2} Hz; the forearm's soft tissue, pain2002: 13.4 ± 2.2 Hz)"
    );
    let period = 1.0 / frequency;
    let dt = 0.005;
    let steps = (6.0 * period / dt).ceil() as usize;
    let omega_dt = 2.0 * std::f64::consts::PI * frequency * dt;
    println!("| integrator | period | decay of each peak | backward Euler's theory |");
    println!("|---|---|---|---|");
    let mut results = Vec::new();
    let lumped = MassMatrix::Lumped;
    for (name, integrator, mass) in [
        ("backward Euler", Integrator::BackwardEuler, lumped),
        ("trapezoidal", Integrator::TRAPEZOIDAL, lumped),
        ("Bossak ρ∞ = 0.8", Integrator::bossak(0.8), lumped),
        ("Bossak ρ∞ = 0.5", Integrator::bossak(0.5), lumped),
        ("BDF2", Integrator::Bdf2, lumped),
        (
            "trapezoidal, consistent mass",
            Integrator::TRAPEZOIDAL,
            MassMatrix::Consistent,
        ),
    ] {
        let series = ring(integrator, mass, dt, steps)?;
        let (measured, decay) = period_and_decay(&series, dt);
        let theory = (1.0 / (1.0 + omega_dt * omega_dt))
            .sqrt()
            .powf(measured / dt);
        println!(
            "| {name} | {:.2} ms ({:.2} Hz) | {decay:.3} | {theory:.3} |",
            measured * 1e3,
            1.0 / measured
        );
        results.push((name, measured, decay, theory));
    }
    // The trapezoidal rule keeps the amplitude and the period (to its
    // second-order error, about (ωΔt)²/12 = 0.9 % at 5 ms). The period is
    // that of the lumped mass's lowest mode; the consistent mass's is
    // shorter.
    let (_, trapezoid_period, trapezoid_decay, _) = results[1];
    assert!(
        trapezoid_decay > 0.98,
        "trapezoidal rule decays by {trapezoid_decay}"
    );
    assert!((trapezoid_period / period - 1.0).abs() < 0.03);
    // Backward Euler damps by its factor for the mode, within a few per
    // cent (the response holds a little of the higher modes too).
    let (_, _, euler_decay, euler_theory) = results[0];
    assert!(
        (euler_decay / euler_theory - 1.0).abs() < 0.1,
        "backward Euler decays by {euler_decay}, theory {euler_theory}"
    );
    Ok(())
}

#[test]
fn the_trapezoidal_period_converges_at_second_order() -> TestResult {
    let tissue = cube(true)?;
    let period = 1.0 / lowest_frequency(&tissue)?;
    let mut errors = Vec::new();
    for share in [8.0, 16.0, 32.0] {
        let dt = period / share;
        let series = ring(
            Integrator::TRAPEZOIDAL,
            MassMatrix::Lumped,
            dt,
            (4.0 * share).ceil() as usize + 2,
        )?;
        let (measured, _) = period_and_decay(&series, dt);
        errors.push((dt, (measured - period).abs() / period));
    }
    println!("trapezoidal period error against the step: {errors:?}");
    for pair in errors.windows(2) {
        let ratio = pair[0].1 / pair[1].1;
        // Fourfold in theory; the measured period also carries the
        // amplitude's small nonlinear shift and the interpolated crossings.
        assert!(
            ratio > 2.5,
            "error fell only by {ratio} on halving the step"
        );
    }
    Ok(())
}

/// The carriage's travel and speed at time `t` of a minimum-jerk move of
/// `distance` over `duration`, then held.
fn move_of(distance: f64, duration: f64, t: f64) -> f64 {
    let s = (t / duration).clamp(0.0, 1.0);
    distance * (10.0 * s.powi(3) - 15.0 * s.powi(4) + 6.0 * s.powi(5))
}

#[test]
fn a_sudden_stop_leaves_the_block_ringing_and_the_exchange_is_accounted_for() -> TestResult {
    // The carriage moves the block 20 mm in 60 ms (peak acceleration
    // 5.77 × 0.02 / 0.06² = 32 m/s²) and stops. The quasi-static block is
    // carried without deforming; the block with inertia lags and rings.
    let skeleton = carriage(Vector3::zeros())?;
    let (distance, duration, dt) = (0.02, 0.06, 0.0025);
    let steps = (0.25 / dt) as usize;
    let mut table = Vec::new();
    for (name, inertia) in [
        ("quasi-static", None),
        ("trapezoidal", Some(Integrator::TRAPEZOIDAL)),
        ("backward Euler", Some(Integrator::BackwardEuler)),
    ] {
        let mut tissue = cube(true)?;
        let node = top_middle(&tissue);
        let rest = tissue.positions(0)[node].x;
        tissue.hold(&skeleton, &at(0.0), &[vec![0.0]])?;
        tissue.dynamics.inertia = inertia.map(|integrator| InertiaOptions {
            integrator,
            mass: MassMatrix::Lumped,
        });
        let mut previous_force = 0.0;
        let mut previous_q = 0.0;
        let mut previous_momentum = tissue.momentum().x;
        let mut work = 0.0;
        let stored_before = tissue.passive_energy(&skeleton, &at(0.0))?;
        let (mut largest_lag, mut ringing, mut momentum_error) = (0.0_f64, 0.0_f64, 0.0_f64);
        for step in 1..=steps {
            let t = step as f64 * dt;
            let q = move_of(distance, duration, t);
            let load = tissue.step(&skeleton, &at(q), &[vec![0.0]], dt)?;
            // The tissue's force on the carriage, along x.
            let force = load.joint_forces[0];
            work -= 0.5 * (force + previous_force) * (q - previous_q);
            let momentum = tissue.momentum().x;
            if let Some(integrator) = inertia {
                // Momentum the carriage gave the block over the step.
                let given = match integrator {
                    Integrator::BackwardEuler => -force * dt,
                    _ => -0.5 * (force + previous_force) * dt,
                };
                momentum_error = momentum_error.max((momentum - previous_momentum - given).abs());
            }
            let lag = tissue.positions(0)[node].x - rest - q;
            largest_lag = largest_lag.max(lag.abs());
            if t > duration + 0.02 {
                ringing = ringing.max(lag.abs());
            }
            (previous_force, previous_q, previous_momentum) = (force, q, momentum);
        }
        let stored = tissue.passive_energy(&skeleton, &at(previous_q))? - stored_before;
        let kinetic = tissue.kinetic_energy();
        println!(
            "{name}: largest lag of the top {:.3} mm, ringing after the stop {:.3} mm; work by \
             the carriage {:.3e} J, kinetic {:.3e} J + stored {:.3e} J, left over {:+.2e} J; \
             momentum unaccounted at most {momentum_error:.2e} kg·m/s",
            largest_lag * 1e3,
            ringing * 1e3,
            work,
            kinetic,
            stored,
            work - kinetic - stored
        );
        table.push((
            name,
            largest_lag,
            ringing,
            work,
            kinetic + stored,
            momentum_error,
        ));
    }
    let (_, quasi_lag, _, _, _, _) = table[0];
    assert!(
        quasi_lag < 1e-9,
        "the quasi-static block deformed by {quasi_lag} m"
    );
    let (_, lag, ringing, work, gained, momentum) = table[1];
    assert!(
        lag > 1e-3 && ringing > 0.3e-3,
        "lag {lag} m, ringing {ringing} m"
    );
    assert!(momentum < 1e-9, "momentum unaccounted {momentum}");
    // The trapezoidal rule loses no energy of its own; the residual is its
    // error on this nonlinear solid at this step.
    assert!(
        (work - gained).abs() < 0.02 * work.abs(),
        "work {work} J, kinetic and stored {gained} J"
    );
    let (_, _, euler_ringing, _, _, euler_momentum) = table[2];
    assert!(
        euler_ringing < ringing,
        "backward Euler rings more than the trapezoidal rule"
    );
    assert!(euler_momentum < 1e-9);
    Ok(())
}
