//! The labs of the part on surfaces, sheets and tendons (contact patch
//! test, sliding strips, penalty against barrier). Each lab is checked
//! twice: its readouts reproduce the worked example of its chapter, and its
//! results agree with an answer worked out here without the lab's code: the
//! uniform stress of the patch test, the share of force that symmetry gives
//! two bonded strips, and the closed-form balance of a block pressed evenly
//! onto a table. The remeshing lab has its own file.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;

use biomech_labs::view::Frame;
use biomech_labs::{create, Lab};

type TestResult = Result<(), Box<dyn Error>>;

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

fn expect(lab: &dyn Lab, label: &str, expected: f64, tolerance: f64) -> TestResult {
    let actual = readout(&lab.frame(), label)?;
    if (actual - expected).abs() > tolerance {
        return Err(format!("{label}: expected {expected}, read {actual}").into());
    }
    Ok(())
}

fn set_all(lab: &mut dyn Lab, values: &[(&str, f64)]) -> TestResult {
    for (name, value) in values {
        lab.set(name, *value)?;
    }
    Ok(())
}

const STRESS_ERROR: &str = "Largest error of the stress in any quadrilateral";
const HANDED: &str = "Largest error of the loads a uniform p hands the other surface's nodes";

/// "Surfaces that touch everywhere", worked example: seven edges tested
/// against four. The upper block's eight nodes are the readings; the loads
/// they hand the lower block's nodes are wrong by 3.06 % (by hand: 3/98 of
/// one node's share), and the stress by 2.6 % of p.
#[test]
fn the_patch_test_reproduces_the_worked_example() -> TestResult {
    let mut lab = create("contact-patch-test")?;
    expect(lab.as_ref(), "Readings", 8.0, 0.0)?;
    expect(lab.as_ref(), HANDED, 300.0 / 98.0, 1e-9)?;
    expect(lab.as_ref(), STRESS_ERROR, 2.63, 0.01)?;
    expect(lab.as_ref(), "Force carried across the face", 0.4, 1e-12)?;
    // Testing the coarse surface instead: five readings, and the loads on
    // the fine one's nodes are wrong by 56 %.
    lab.set("tested", 1.0)?;
    expect(lab.as_ref(), "Readings", 5.0, 0.0)?;
    expect(lab.as_ref(), HANDED, 56.25, 1e-9)?;
    expect(lab.as_ref(), STRESS_ERROR, 34.89, 0.01)?;
    Ok(())
}

/// The exact answer of the patch test is a uniform stress −p and a uniform
/// contact pressure p, with the overlap p/k the penalty allows. Integration
/// over the pieces reaches it on any pair of meshes; every way reaches it
/// when the meshes match.
#[test]
fn segments_pass_the_patch_test_on_any_meshes() -> TestResult {
    let mut lab = create("contact-patch-test")?;
    lab.set("method", 3.0)?;
    for (upper, lower) in [(7.0, 4.0), (5.0, 8.0), (11.0, 3.0), (2.0, 12.0)] {
        for tested in [0.0, 1.0] {
            set_all(
                lab.as_mut(),
                &[("upper", upper), ("lower", lower), ("tested", tested)],
            )?;
            expect(lab.as_ref(), STRESS_ERROR, 0.0, 1e-7)?;
            expect(lab.as_ref(), HANDED, 0.0, 1e-9)?;
            expect(lab.as_ref(), "Lowest pressure at a reading", 1.0, 1e-9)?;
            expect(lab.as_ref(), "Highest pressure at a reading", 1.0, 1e-9)?;
            expect(lab.as_ref(), "Deepest overlap", 0.05, 1e-9)?;
        }
    }
    set_all(lab.as_mut(), &[("upper", 6.0), ("lower", 6.0)])?;
    for method in 0..4 {
        lab.set("method", f64::from(method))?;
        expect(lab.as_ref(), STRESS_ERROR, 0.0, 1e-7)?;
    }
    Ok(())
}

const AHEAD: &str = "A's end ahead of B's";

/// "Stuck, sliding, or free to part", worked example: A pulled with 50 mN
/// and B with 25 mN. Free to slide, A's end runs 1.107 mm ahead of B's;
/// bonded, 0.052 mm; the bounded shear lies between, at 0.228 mm (0.300 mm
/// with R13c's k_t of 1e6 Pa/m, before soft-tissue round ST1 set R14i's
/// 2e6; re-pinned by integration lane I1, 2026-11-28).
#[test]
fn the_strips_reproduce_the_worked_example() -> TestResult {
    let mut lab = create("sliding-subtendons")?;
    expect(lab.as_ref(), AHEAD, 0.0517, 1e-4)?;
    lab.set("join", 1.0)?;
    expect(lab.as_ref(), AHEAD, 1.1067, 1e-4)?;
    expect(
        lab.as_ref(),
        "Force passed across the interface",
        0.0,
        1e-12,
    )?;
    lab.set("join", 2.0)?;
    expect(lab.as_ref(), AHEAD, 0.2282, 1e-4)?;
    Ok(())
}

/// Two bonded strips act as one: by symmetry each carries the mean of the
/// two pulls, so the interface passes half their difference, 12.5 mN. Equal
/// pulls pass nothing and make no slip. The bounded shear never exceeds its
/// limit, and its result lies between the bonded and frictionless runs.
#[test]
fn bonded_strips_share_the_load_and_the_bounded_shear_is_bracketed() -> TestResult {
    let mut lab = create("sliding-subtendons")?;
    for (a, b) in [(50.0, 25.0), (80.0, 10.0), (0.0, 60.0)] {
        set_all(
            lab.as_mut(),
            &[("join", 0.0), ("force_a", a), ("force_b", b)],
        )?;
        expect(
            lab.as_ref(),
            "Force passed across the interface",
            0.5 * (a - b).abs(),
            1e-3,
        )?;
        lab.set("join", 2.0)?;
        for limit in [30.0, 300.0, 1000.0] {
            lab.set("limit", limit)?;
            let frame = lab.frame();
            let ahead = readout(&frame, AHEAD)?.abs();
            let bonded = readout(&frame, "The same, bonded")?.abs();
            let free = readout(&frame, "The same, frictionless")?.abs();
            assert!(bonded <= ahead && ahead <= free, "{bonded} {ahead} {free}");
            assert!(readout(&frame, "Largest shear on the interface")? <= limit * (1.0 + 1e-9));
        }
    }
    set_all(lab.as_mut(), &[("force_a", 30.0), ("force_b", 30.0)])?;
    expect(lab.as_ref(), AHEAD, 0.0, 1e-9)?;
    Ok(())
}

/// The block's constants and the controls of the worked example.
const YOUNG: f64 = 1.5e4;
const POISSON: f64 = 0.3;
const HEIGHT: f64 = 0.02;
const AREA: f64 = 0.04 * 0.04;

/// Stiffness of the block pressed evenly between frictionless faces in
/// plane strain, free to widen: E/(1 − ν²), in pascals.
fn confined() -> f64 {
    YOUNG / (1.0 - POISSON * POISSON)
}

/// "Barriers that never let surfaces cross", worked example: the plate
/// moves 1 mm down onto a block resting on the table, k = κ = 20 kPa/mm,
/// d̂ = 0.5 mm. By hand: the penalty lets in o = E′δ/(H k + E′) = 0.0396 mm
/// and carries 1.266 N; each augmented update multiplies the overlap by
/// E′/(H k + E′) = 0.0396, so two updates bring it under 0.001 mm; the
/// barrier holds the underside where κ(−b′(d)) = E′(δ + d)/H.
#[test]
fn the_table_reproduces_the_worked_example() -> TestResult {
    let mut lab = create("penalty-augmented-barrier")?;
    let (k, press) = (2.0e7, 1e-3);
    let ratio = confined() / (HEIGHT * k + confined());
    let overlap = press * ratio;
    expect(lab.as_ref(), "Deepest overlap", 1e3 * overlap, 1e-9)?;
    expect(
        lab.as_ref(),
        "Force carried by the table",
        k * overlap * AREA,
        1e-9,
    )?;
    expect(lab.as_ref(), "Force of the plate", k * overlap * AREA, 1e-9)?;

    lab.set("method", 1.0)?;
    expect(lab.as_ref(), "Balances solved", 3.0, 0.0)?;
    expect(
        lab.as_ref(),
        "Deepest overlap",
        1e3 * overlap * ratio * ratio,
        1e-9,
    )?;

    lab.set("method", 2.0)?;
    let reach: f64 = 5e-4;
    let pushed = |d: f64| 2.0 * (reach - d) * (reach / d).ln() + (reach - d).powi(2) / d;
    let (mut lo, mut hi) = (1e-12, reach);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if k * pushed(mid) > confined() * (press + mid) / HEIGHT {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let gap = 0.5 * (lo + hi);
    expect(
        lab.as_ref(),
        "Smallest gap (negative: overlap)",
        1e3 * gap,
        1e-8,
    )?;
    expect(
        lab.as_ref(),
        "Force of the plate",
        confined() * (press + gap) / HEIGHT * AREA,
        1e-6,
    )?;
    Ok(())
}

/// Whatever the stiffness, reach, starting gap or plate, the barrier never
/// lets the underside reach the table, and the table and plate carry the
/// same force.
#[test]
fn the_barrier_never_lets_the_block_touch_the_table() -> TestResult {
    let mut lab = create("penalty-augmented-barrier")?;
    lab.set("method", 2.0)?;
    for (stiffness, reach, gap, plate) in [
        (1.0, 0.05, 0.0, 0.0),
        (1000.0, 0.05, 0.0, 1.0),
        (20.0, 1.0, 0.5, 1.0),
        (300.0, 0.2, 1.0, 0.0),
    ] {
        set_all(
            lab.as_mut(),
            &[
                ("stiffness", stiffness),
                ("reach", reach),
                ("gap", gap),
                ("plate", plate),
                ("press", 2.0),
            ],
        )?;
        let frame = lab.frame();
        assert!(frame.notice.is_empty(), "{}", frame.notice);
        assert!(readout(&frame, "Smallest gap (negative: overlap)")? > 0.0);
        let (plate_force, table) = (
            readout(&frame, "Force of the plate")?,
            readout(&frame, "Force carried by the table")?,
        );
        assert!((plate_force - table).abs() < 1e-8 * plate_force.max(1.0));
    }
    Ok(())
}
