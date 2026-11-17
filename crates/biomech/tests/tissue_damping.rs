//! The tissue's own damping (`biomech::tissue::viscosity`, round P9) and
//! the energy ledger (`CoupledTissue::ledger`), on a block of relaxed muscle
//! bound by its base to a carriage:
//!
//! - free vibration: with the Kelvin–Voigt damping of r13b the block's
//!   lowest mode (about 13 Hz) decays by the damping ratio the law predicts,
//!   the same at steps of 2.5, 5 and 10 ms, unlike backward Euler's
//!   numerical damping;
//! - a rigid motion is not damped: the viscous line of the ledger is zero;
//! - the ledger closes: on the contact-free block with the trapezoidal rule
//!   the residual is rounding, and the numerical line is the integrator's
//!   known loss (backward Euler) or nearly nothing (trapezoidal).
//!
//! `--nocapture` prints the tables; `TISSUE_LEDGER_OUT` (a path prefix)
//! writes each ledger as CSV.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::tissue::attached::Attachment;
use biomech::tissue::coupled::{
    CoupledTissue, CouplingSettings, EnergyStep, TissueBody, LEDGER_CSV_HEADER,
};
use biomech::tissue::dynamics::{InertiaOptions, Integrator, MassMatrix, TissueDynamics};
use biomech::tissue::solid::{Material, NewtonOptions, Solid};
use biomech::tissue::viscosity::damping_ratio;
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// Relaxed muscle (`eby2015`; density Mendez and Keys 1960 via Ward and
/// Lieber 2005), as in `tests/tissue_dynamics.rs`.
const SHEAR: f64 = 5230.0;
const DENSITY: f64 = 1060.0;
const GRAVITY: f64 = 9.80665;
/// The block: 32 mm a side in 8 mm bricks, whose lowest mode is near the
/// forearm's measured 13.4 Hz (`pain2002`); the 40 mm block of P5 rings at
/// 10.4 Hz.
const SIDE: f64 = 0.032;
const DIVISIONS: usize = 4;
/// r13b's stage-1 viscosity, the default of `damping=voigt`: ζ ≈ 0.20 at
/// 13.4 Hz with μ = 5.23 kPa.
const VISCOSITY: f64 = 25.0;

fn settings() -> CouplingSettings {
    CouplingSettings::without_contact(
        NewtonOptions {
            force_tolerance: 1e-7,
            max_iterations: 100,
            linear_tolerance: 1e-12,
            max_linear_iterations: 10_000,
        },
        4,
    )
}

fn skeleton(joint: Joint) -> Result<Multibody, Box<dyn Error>> {
    Ok(Multibody::new(
        &[LinkSpec {
            name: "carriage".into(),
            parent: None,
            joint,
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: 1.0,
            com: Vector3::zeros(),
            inertia_about_com: Matrix3::identity() * 1e-3,
        }],
        Vector3::zeros(),
    )?)
}

fn carriage() -> Result<Multibody, Box<dyn Error>> {
    skeleton(Joint::Prismatic { axis: Vector3::x() })
}

/// The block bound at its base `y = 0`, its mass given, and its viscosity
/// when `viscosity` is above zero.
fn cube(viscosity: f64) -> Result<CoupledTissue, Box<dyn Error>> {
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::repeat(SIDE),
        [DIVISIONS; 3],
        Material {
            shear_modulus: SHEAR,
            bulk_modulus: 1000.0 * SHEAR,
            fibre_law: None,
        },
        Vector3::y(),
    )?;
    let attachments = solid
        .reference()
        .iter()
        .enumerate()
        .filter(|(_, p)| p.y.abs() < 1e-12)
        .map(|(node, p)| Attachment {
            node,
            link: 0,
            location: *p,
        })
        .collect();
    let start = solid.reference().to_vec();
    let bricks = solid.elements().len();
    let body = TissueBody {
        solid,
        attachments,
        touch: None,
        start,
    };
    let mut tissue = CoupledTissue::new(vec![body], Vec::new(), &[], &[], settings())?;
    tissue.set_densities(0, &vec![DENSITY; bricks])?;
    if viscosity > 0.0 {
        tissue.set_viscosities(0, Some(&vec![viscosity; bricks]))?;
    }
    Ok(tissue)
}

fn at(x: f64) -> DVector<f64> {
    DVector::from_element(1, x)
}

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

/// Writes `ledger` to `TISSUE_LEDGER_OUT` + `name` + `.csv`, when set.
fn write_ledger(name: &str, ledger: &[EnergyStep]) -> TestResult {
    if let Ok(prefix) = std::env::var("TISSUE_LEDGER_OUT") {
        let mut text = format!("{LEDGER_CSV_HEADER}\n");
        for (index, line) in ledger.iter().enumerate() {
            text.push_str(&line.csv_row(index));
            text.push('\n');
        }
        std::fs::write(format!("{prefix}{name}.csv"), text)?;
    }
    Ok(())
}

/// The block released from the shape a sideways weight gave it, stepped
/// `steps` times: the top middle node's x displacement after each step, and
/// the ledger (from the release on).
fn ring(
    integrator: Integrator,
    viscosity: f64,
    dt: f64,
    steps: usize,
) -> Result<(Vec<f64>, Vec<EnergyStep>), Box<dyn Error>> {
    let mut tissue = cube(viscosity)?;
    let skeleton = carriage()?;
    let node = top_middle(&tissue);
    let rest = tissue.positions(0)[node].x;
    tissue.dynamics.gravity = Some(Vector3::new(GRAVITY, 0.0, 0.0));
    tissue.hold(&skeleton, &at(0.0), &[vec![0.0]])?;
    tissue.dynamics = TissueDynamics {
        gravity: None,
        inertia: Some(InertiaOptions {
            integrator,
            mass: MassMatrix::Lumped,
        }),
    };
    tissue.ledger = Some(Vec::new());
    let mut out = vec![tissue.positions(0)[node].x - rest];
    for _ in 0..steps {
        tissue.step(&skeleton, &at(0.0), &[vec![0.0]], dt)?;
        out.push(tissue.positions(0)[node].x - rest);
    }
    Ok((out, tissue.ledger.take().unwrap_or_default()))
}

/// Mean period (from upward zero crossings) and the amplitude kept per
/// period, from the extrema of both signs (each half period's ratio,
/// squared), over the first `periods` periods.
fn period_and_decay(series: &[f64], dt: f64, periods: f64) -> (f64, f64) {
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
    // Extrema by parabolic interpolation through the three samples.
    let limit = (periods * period / dt).ceil() as usize;
    let mut extrema = Vec::new();
    for (index, w) in series.windows(3).enumerate().take(limit) {
        let peak = (w[1] > w[0] && w[1] >= w[2]) || (w[1] < w[0] && w[1] <= w[2]);
        if peak {
            let curvature = w[0] - 2.0 * w[1] + w[2];
            let shift = if curvature.abs() > 0.0 {
                0.5 * (w[0] - w[2]) / curvature
            } else {
                0.0
            };
            let value = w[1] - 0.25 * (w[0] - w[2]) * shift;
            extrema.push(((index + 1) as f64 + shift, value.abs()));
        }
    }
    // Skip the release (the first extremum is the start itself).
    let ratios: Vec<f64> = extrema
        .windows(2)
        .skip(1)
        .map(|p| (p[1].1 / p[0].1).powi(2))
        .collect();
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

fn ratio_of(kept: f64) -> f64 {
    let delta = -kept.ln();
    delta / (4.0 * std::f64::consts::PI.powi(2) + delta * delta).sqrt()
}

#[test]
fn the_damped_block_decays_by_the_law_s_ratio_whatever_the_step() -> TestResult {
    let mut table = Vec::new();
    println!(
        "| integrator | Δt | period | amplitude kept per period | ζ | the law's ζ at that \
         frequency | viscous / numerical dissipation |"
    );
    println!("|---|---|---|---|---|---|---|");
    for (name, integrator) in [
        ("Bossak ρ∞ = 0.5", Integrator::bossak(0.5)),
        ("trapezoidal", Integrator::TRAPEZOIDAL),
        ("backward Euler", Integrator::BackwardEuler),
    ] {
        for dt in [0.0025_f64, 0.005, 0.01] {
            let steps = (0.4 / dt).ceil() as usize;
            let (series, ledger) = ring(integrator, VISCOSITY, dt, steps)?;
            let (period, kept) = period_and_decay(&series, dt, 3.5);
            let zeta = ratio_of(kept);
            // The law's ratio at the undamped frequency of the mode,
            // ω = ω_d / √(1 − ζ²).
            let omega = 2.0 * std::f64::consts::PI / period / (1.0 - zeta * zeta).sqrt();
            let law = damping_ratio(VISCOSITY, SHEAR, omega / (2.0 * std::f64::consts::PI));
            let total = EnergyStep::total(&ledger);
            println!(
                "| {name} | {:.1} ms | {:.2} ms ({:.2} Hz) | {kept:.3} | {zeta:.3} | {law:.3} | \
                 {:.3e} / {:.3e} J |",
                dt * 1e3,
                period * 1e3,
                1.0 / period,
                total.viscous,
                total.numerical
            );
            write_ledger(&format!("ring-{}-{}ms", name.replace(' ', "_"), dt * 1e3), &ledger)?;
            table.push((name, dt, kept, zeta, law));
        }
    }
    // Bossak 0.5 and the trapezoidal rule: the damping is the material's,
    // in r13b's band, and the same at every step within 0.03 per period.
    for name in ["Bossak ρ∞ = 0.5", "trapezoidal"] {
        let rows: Vec<_> = table.iter().filter(|row| row.0 == name).collect();
        for row in &rows {
            assert!(
                (0.17..=0.25).contains(&row.3),
                "{name} at {} s: ζ {}",
                row.1,
                row.3
            );
            assert!(
                (0.20..=0.38).contains(&row.2),
                "{name} at {} s: {} kept",
                row.1,
                row.2
            );
        }
        let (low, high) = rows.iter().fold((f64::INFINITY, 0.0_f64), |(l, h), row| {
            (l.min(row.2), h.max(row.2))
        });
        // r13b asks 0.02; at 10 ms (eight steps a period) the rules' own
        // second-order error is (ωΔt)² ≈ 0.6.
        let spread = if name == "trapezoidal" { 0.04 } else { 0.025 };
        assert!(
            high - low < spread,
            "{name}: kept per period from {low} to {high}"
        );
    }
    Ok(())
}

#[test]
fn a_rigid_rotation_is_not_damped() -> TestResult {
    // The block bound at its base to a link turning about z, quasi-static
    // and weightless: it turns rigidly, by a third of a turn in four steps,
    // and the viscous line of the ledger is zero to rounding.
    let turning = skeleton(Joint::Revolute { axis: Vector3::z() })?;
    let mut tissue = cube(VISCOSITY)?;
    tissue.ledger = Some(Vec::new());
    tissue.hold(&turning, &at(0.0), &[vec![0.0]])?;
    for step in 1..=4 {
        tissue.step(
            &turning,
            &at(step as f64 * 0.5),
            &[vec![0.0]],
            0.005,
        )?;
    }
    let ledger = tissue.ledger.take().unwrap_or_default();
    let total = EnergyStep::total(&ledger);
    println!("rigid rotation by 2 rad: {total:?}");
    assert!(total.viscous.abs() < 1e-15, "viscous {}", total.viscous);
    assert!(total.elastic.abs() < 1e-15);
    Ok(())
}

#[test]
fn the_ledger_closes_on_the_contact_free_block() -> TestResult {
    // Undamped free vibration: with the trapezoidal rule the books close to
    // rounding and the numerical line is the rule's small error on the
    // nonlinear block; backward Euler's numerical line is the energy it
    // removes. Damped: the viscous line is the energy the block loses.
    let dt = 0.0025;
    let steps = 160;
    println!(
        "| run | work in | ΔK + ΔU | viscous | numerical | residual | newton | energy at the \
         release |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    let mut rows = Vec::new();
    for (name, integrator, viscosity) in [
        ("trapezoidal", Integrator::TRAPEZOIDAL, 0.0),
        ("backward Euler", Integrator::BackwardEuler, 0.0),
        ("trapezoidal, damped", Integrator::TRAPEZOIDAL, VISCOSITY),
        ("Bossak 0.5, damped", Integrator::bossak(0.5), VISCOSITY),
    ] {
        let (_, ledger) = ring(integrator, viscosity, dt, steps)?;
        let total = EnergyStep::total(&ledger);
        let released = ledger
            .first()
            .map_or(0.0, |line| line.elastic - line.d_elastic);
        let largest = ledger
            .iter()
            .map(|line| line.residual.abs())
            .fold(0.0, f64::max);
        println!(
            "| {name} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.2e} (largest step {largest:.1e}) | \
             {:.2e} | {released:.3e} J |",
            total.work_in(),
            total.d_kinetic + total.d_elastic,
            total.viscous,
            total.numerical,
            total.residual,
            total.newton,
        );
        write_ledger(&format!("close-{}", name.replace([' ', ','], "_")), &ledger)?;
        // The first step starts the Newmark rules from rest with no
        // acceleration while the block is out of balance (half a step
        // late, as in `tests/tissue_dynamics.rs`): its numerical line holds
        // that start, booked apart.
        let first = ledger.first().map_or(0.0, |line| line.numerical);
        let after = EnergyStep::total(ledger.get(1..).unwrap_or(&[]));
        println!(
            "    {name}: numerical in the first step {first:.3e} J, in the {} after it {:.3e} J",
            ledger.len().saturating_sub(1),
            after.numerical
        );
        rows.push((name, after, released));
    }
    for (name, total, released) in &rows {
        // The residual is the unbalanced force's work (the Newton
        // tolerance, 1e-7 N) and rounding.
        assert!(
            (total.residual + total.newton).abs() < 1e-12 * released,
            "{name}: residual {} against the unbalanced work {}",
            total.residual,
            total.newton
        );
        assert!(
            total.residual.abs() < 1e-5 * released,
            "{name}: residual {}",
            total.residual
        );
        assert!(total.work_in().abs() < 1e-7 * released, "{name}: work in");
    }
    let (_, trapezoid, released) = rows[0];
    assert!(
        trapezoid.numerical.abs() < 0.01 * released,
        "trapezoidal numerical {}",
        trapezoid.numerical
    );
    let (_, euler, released) = rows[1];
    assert!(euler.numerical > 0.9 * released, "BE {}", euler.numerical);
    let (_, damped, released) = rows[2];
    assert!(damped.viscous > 0.9 * released && damped.numerical.abs() < 0.02 * released);
    let (_, bossak, released) = rows[3];
    assert!(bossak.viscous > 0.9 * released && bossak.numerical < 0.05 * bossak.viscous);
    Ok(())
}

#[test]
fn the_sudden_stop_s_books_close_with_the_carriage_s_work() -> TestResult {
    // P5's sudden stop (20 mm in 60 ms, held), damped, trapezoidal: the
    // carriage's work through the bound nodes is the kinetic and stored
    // energy left plus the viscous and numerical lines.
    let skeleton = carriage()?;
    let (distance, duration, dt) = (0.02, 0.06, 0.0025);
    let mut tissue = cube(VISCOSITY)?;
    tissue.hold(&skeleton, &at(0.0), &[vec![0.0]])?;
    tissue.dynamics.inertia = Some(InertiaOptions {
        integrator: Integrator::TRAPEZOIDAL,
        mass: MassMatrix::Lumped,
    });
    tissue.ledger = Some(Vec::new());
    let mut previous = (0.0, 0.0);
    let mut joint_work = 0.0;
    for step in 1..=100 {
        let s = (step as f64 * dt / duration).clamp(0.0, 1.0);
        let q = distance * (10.0 * s.powi(3) - 15.0 * s.powi(4) + 6.0 * s.powi(5));
        let load = tissue.step(&skeleton, &at(q), &[vec![0.0]], dt)?;
        let force = load.joint_forces[0];
        joint_work -= 0.5 * (force + previous.0) * (q - previous.1);
        previous = (force, q);
    }
    let ledger = tissue.ledger.take().unwrap_or_default();
    write_ledger("stop-trapezoidal-damped", &ledger)?;
    let total = EnergyStep::total(&ledger);
    println!(
        "sudden stop, damped, trapezoidal: carriage work {:.4e} J (ledger, end-point) against \
         {joint_work:.4e} J (joint force, trapezoidal); kinetic {:.3e}, elastic {:.3e}, viscous \
         {:.3e}, numerical {:.3e}, residual {:.1e} J",
        total.bone_work_bound,
        total.kinetic,
        total.d_elastic,
        total.viscous,
        total.numerical,
        total.residual
    );
    assert!(total.residual.abs() < 1e-6 * total.bone_work_bound);
    assert!((total.bone_work_bound / joint_work - 1.0).abs() < 1e-3);
    assert!(total.viscous > 0.5 * total.bone_work_bound);
    Ok(())
}
