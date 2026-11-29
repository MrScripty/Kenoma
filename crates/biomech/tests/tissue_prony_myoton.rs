//! R14c's Myoton laboratory (test 4, round P14): an 18 g probe, 3 mm
//! across, on a layer of fat over relaxed muscle bound to bone, both with
//! R14c's Prony matrix law. A 0.18 N preload, then a 0.42 N tap for 15 ms;
//! the probe's free oscillation gives the frequency `F`, the decrement
//! `D = ln(a₁/a₃)` (successive maxima one period apart) and the dynamic
//! stiffness `S = m a_max / Δl`, as the MyotonPRO computes them (its
//! manual, Rev. 39, Appendix 2; R14c section 4.1).
//!
//! Against Mooney et al. 2013's biceps (21 men): F 14.8 ± 0.9 Hz, D 1.06 ±
//! 0.12, S 225 ± 28 N/m.
//!
//! **What the model leaves out** (R14c section 4.2): skin and its
//! pre-tension (28–92 kPa, `flynn2011b`), which R14c judges the main source
//! of the probe's stiffness; the muscle's fibres; the wave radiation beyond
//! the 12 mm block (R14c: Δζ ≈ 0.017, here partly reflected instead).
//! The probe is a square of 3 mm side (the lattice's 0.75 mm cells), not a
//! disc: 27 % more contact area.
//!
//! Ignored, long (about 1,200 time steps of 4,096 bricks):
//! `cargo test --release -p biomech --test tissue_prony_myoton -- --ignored --nocapture`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::f64::consts::PI;

use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::tissue::attached::Attachment;
use biomech::tissue::coupled::{CoupledTissue, CouplingSettings, TissueBody};
use biomech::tissue::dynamics::{InertiaOptions, Integrator, MassMatrix};
use biomech::tissue::prony::{BranchStrain, MatrixLaw, MatrixShape, PronySeries, PronyTerm};
use biomech::tissue::solid::{Material, NewtonOptions, Solid};
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

const MUSCLE: f64 = 5230.0;
const DENSITY: f64 = 1060.0;
const FAT_DENSITY: f64 = 920.0;
const CELL: f64 = 0.00075;
const SIDE_CELLS: usize = 16;
const FAT_CELLS: usize = 5; // 3.75 mm (R9: 3–6 mm over the biceps)
const PROBE_MASS: f64 = 0.018;

fn series() -> PronySeries {
    PronySeries {
        equilibrium: 448.0 / MUSCLE,
        terms: [
            (1e-4, 4178.0),
            (1e-3, 2021.0),
            (1e-2, 1325.0),
            (0.1, 828.0),
            (1.0, 522.0),
            (10.0, 348.0),
            (100.0, 105.0),
        ]
        .iter()
        .map(|&(time, g)| PronyTerm {
            time,
            modulus: g / MUSCLE,
        })
        .collect(),
    }
}

#[test]
#[ignore = "R14c's Myoton laboratory: long"]
fn measure_the_myoton_tap_on_fat_over_muscle() -> TestResult {
    let law = series();
    // Fat: the same law (`geerligs2010`'s exponent 0.21 against 0.20),
    // scaled so that G′(90 Hz) is the thigh's in vivo 1.61 kPa (MRE
    // 70–110 Hz, `debernard2013`; derived).
    let fat_reference = 1610.0 / law.storage(90.0);
    let side = CELL * SIDE_CELLS as f64;
    let block = Solid::block(
        Vector3::zeros(),
        Vector3::repeat(side),
        [SIDE_CELLS; 3],
        Material {
            shear_modulus: MUSCLE,
            bulk_modulus: 1000.0 * MUSCLE,
            fibre_law: None,
        },
        Vector3::x(),
    )?;
    let reference = block.reference().to_vec();
    let mut elements = block.elements().to_vec();
    let top = side - CELL * FAT_CELLS as f64;
    for element in &mut elements {
        let y = element.nodes.iter().map(|&n| reference[n].y).sum::<f64>() / 8.0;
        element.material = usize::from(y > top);
    }
    let solid = Solid::new(
        reference.clone(),
        elements.clone(),
        vec![
            Material {
                shear_modulus: MUSCLE,
                bulk_modulus: 1000.0 * MUSCLE,
                fibre_law: None,
            },
            Material {
                shear_modulus: fat_reference,
                bulk_modulus: 1000.0 * MUSCLE,
                fibre_law: None,
            },
        ],
    )?;
    let centre = 0.5 * side;
    let attachments: Vec<Attachment> = reference
        .iter()
        .enumerate()
        .filter_map(|(node, p)| {
            if p.y.abs() < 1e-12 {
                Some(Attachment {
                    node,
                    link: 0,
                    location: *p,
                })
            } else if (p.y - side).abs() < 1e-12
                && (p.x - centre).abs() <= 1.5e-3 + 1e-9
                && (p.z - centre).abs() <= 1.5e-3 + 1e-9
            {
                Some(Attachment {
                    node,
                    link: 1,
                    location: *p,
                })
            } else {
                None
            }
        })
        .collect();
    let link = |name: &str, joint: Joint| LinkSpec {
        name: name.into(),
        parent: None,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass: 1.0,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::identity() * 1e-3,
    };
    let skeleton = Multibody::new(
        &[
            link("bone", Joint::Fixed),
            link("probe", Joint::Prismatic { axis: Vector3::y() }),
        ],
        Vector3::zeros(),
    )?;
    let bricks = elements.len();
    let densities: Vec<f64> = elements
        .iter()
        .map(|e| {
            if e.material == 1 {
                FAT_DENSITY
            } else {
                DENSITY
            }
        })
        .collect();
    let body = TissueBody {
        solid,
        attachments,
        touch: None,
        start: reference,
    };
    let settings = CouplingSettings::without_contact(
        NewtonOptions {
            force_tolerance: 1e-7,
            max_iterations: 100,
            linear_tolerance: 1e-12,
            max_linear_iterations: 10_000,
        },
        4,
    );
    let mut tissue = CoupledTissue::new(vec![body], Vec::new(), &[], &[], settings)?;
    tissue.set_densities(0, &densities)?;
    tissue.set_viscoelastic(
        0,
        Some((
            MatrixLaw {
                series: law.clone(),
                shape: MatrixShape::ISOTROPIC,
                branches: BranchStrain::Green,
            },
            &vec![true; bricks],
        )),
        None,
    )?;
    let q = |y: f64| DVector::from_element(1, y);
    tissue.hold(&skeleton, &q(0.0), &[vec![0.0]])?;
    tissue.dynamics.inertia = Some(InertiaOptions {
        integrator: Integrator::bossak(0.5),
        mass: MassMatrix::Lumped,
    });
    // The probe: m ÿ = τ_tissue + F(t), F downward: preload ramped over
    // 0.3 s and held, the tap at 0.8 s for 15 ms.
    let force = |t: f64| -> f64 {
        let preload = 0.18 * (t / 0.3).min(1.0);
        let tap = if (0.8..0.815).contains(&t) { 0.42 } else { 0.0 };
        -(preload + tap)
    };
    let (mut y, mut v, mut a) = (0.0, 0.0, 0.0);
    let mut t = 0.0;
    let mut record: Vec<(f64, f64, f64)> = Vec::new();
    while t < 1.2 - 1e-12 {
        let dt = if t < 0.79 { 0.002 } else { 0.0005 };
        let y1 = y + dt * v + 0.5 * dt * dt * a;
        let load = tissue.step(&skeleton, &q(y1), &[vec![0.0]], dt)?;
        let tau = load.joint_forces[0];
        let a1 = (tau + force(t + dt)) / PROBE_MASS;
        v += 0.5 * dt * (a + a1);
        y = y1;
        a = a1;
        t += dt;
        if t > 0.815 {
            record.push((t, y, a));
        }
    }
    // The oscillation after the tap, about the preloaded position (the
    // mean of the last 100 ms).
    let tail: Vec<_> = record.iter().filter(|r| r.0 > 1.1).collect();
    let rest = tail.iter().map(|r| r.1).sum::<f64>() / tail.len().max(1) as f64;
    let rest_a = tail.iter().map(|r| r.2).sum::<f64>() / tail.len().max(1) as f64;
    let x: Vec<(f64, f64, f64)> = record
        .iter()
        .map(|&(t, y, a)| (t, y - rest, a - rest_a))
        .collect();
    let maxima = |pick: fn(&(f64, f64, f64)) -> f64| -> Vec<(f64, f64)> {
        x.windows(3)
            .filter(|w| {
                pick(&w[1]) > pick(&w[0]) && pick(&w[1]) >= pick(&w[2]) && pick(&w[1]) > 0.0
            })
            .map(|w| (w[1].0, pick(&w[1])))
            .collect()
    };
    let peaks = maxima(|r| r.2);
    let period = if peaks.len() > 2 {
        (peaks[2].0 - peaks[0].0) / 2.0
    } else {
        f64::NAN
    };
    let frequency = 1.0 / period;
    let decrement = if peaks.len() > 1 {
        (peaks[0].1 / peaks[1].1).ln()
    } else {
        f64::NAN
    };
    let a_max = x.iter().map(|r| r.2.abs()).fold(0.0, f64::max);
    let dl = x.iter().map(|r| r.1.abs()).fold(0.0, f64::max);
    let stiffness = PROBE_MASS * a_max / dl;
    println!(
        "preloaded indentation {:.3} mm; after the tap: F {frequency:.2} Hz (Mooney 14.8 ± 0.9: {}), \
         D {decrement:.3} (1.06 ± 0.12: {}), S {stiffness:.1} N/m (225 ± 28: {}); the law's tan δ at F: \
         {:.3}",
        -rest * 1e3,
        if (frequency - 14.8).abs() <= 0.9 { "PASS" } else { "FAIL" },
        if (decrement - 1.06).abs() <= 0.12 { "PASS" } else { "FAIL" },
        if (stiffness - 225.0).abs() <= 28.0 { "PASS" } else { "FAIL" },
        law.loss(frequency) / law.storage(frequency)
    );
    println!(
        "acceleration maxima: {:?}",
        peaks.iter().take(4).collect::<Vec<_>>()
    );
    let _ = PI;
    Ok(())
}
