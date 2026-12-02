//! The labs on leverage, load sharing and ligaments. Each lab is checked
//! twice: its readouts must reproduce the worked example of its chapter, and
//! its results must agree with something worked out here without the lab's
//! own code: a closed form, a conservation law, the same model built from
//! OpenSim's description, or published measurements read from
//! `reference/measurements/`.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

// The helpers the simulator's own tests use to build the Arm26 model from
// OpenSim's description of it.
#[path = "../../biomech/tests/common/mod.rs"]
mod common;

use std::collections::HashMap;
use std::error::Error;
use std::f64::consts::PI;
use std::path::Path;

use biomech::integrate::{dopri5, Tolerance};
use biomech::model::{Model, ModelError, Tendon};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::task::{Target, Tracking};
use biomech_labs::view::{Frame, Item, SeriesKind};
use biomech_labs::{create, Lab};
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

/// Checks one readout of the lab's current frame against an expected value.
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

/// Rows of a table under `reference/`, as maps from column name to text.
/// Fields may be quoted and may then contain commas.
fn table(relative: &str) -> Result<Vec<HashMap<String, String>>, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../reference")
        .join(relative);
    let text = std::fs::read_to_string(path)?;
    let split = |line: &str| -> Vec<String> {
        let (mut fields, mut field, mut quoted) = (Vec::new(), String::new(), false);
        let mut characters = line.chars().peekable();
        while let Some(c) = characters.next() {
            match c {
                '"' if quoted && characters.peek() == Some(&'"') => {
                    field.push('"');
                    characters.next();
                }
                '"' => quoted = !quoted,
                ',' if !quoted => fields.push(std::mem::take(&mut field)),
                _ => field.push(c),
            }
        }
        fields.push(field);
        fields
    };
    let mut lines = text.lines();
    let header = split(lines.next().ok_or("empty table")?);
    Ok(lines
        .filter(|line| !line.is_empty())
        .map(|line| header.iter().cloned().zip(split(line)).collect())
        .collect())
}

/// One number from the row of a table whose `key` column equals `name`.
fn cell(
    rows: &[HashMap<String, String>],
    key: &str,
    name: &str,
    column: &str,
) -> Result<f64, Box<dyn Error>> {
    let row = rows
        .iter()
        .find(|row| row.get(key).is_some_and(|value| value == name))
        .ok_or_else(|| format!("no row with {key} = {name}"))?;
    Ok(row
        .get(column)
        .ok_or_else(|| format!("no column {column}"))?
        .parse()?)
}

// ------------------------------------------------------------ moment arms

/// Length of the straight line from a point `a` above a hinge to a point `b`
/// below it when the hinge is flexed by `theta`: the law of cosines.
fn triangle_length(a: f64, b: f64, theta: f64) -> f64 {
    (a * a + b * b + 2.0 * a * b * theta.cos()).sqrt()
}

/// Distance from the hinge to that line: twice the triangle's area over its base.
fn triangle_moment_arm(a: f64, b: f64, theta: f64) -> f64 {
    a * b * theta.sin() / triangle_length(a, b, theta)
}

#[test]
fn path_lab_reproduces_the_worked_example() -> TestResult {
    // Origin 20 cm above the elbow, insertion 4.5 cm below, elbow at 90°: a
    // 9-40-41 triangle. Length 20.5 cm; moment arm 20 × 4.5 ÷ 20.5 cm; from
    // the straight elbow the path has shortened by 24.5 − 20.5 = 4 cm.
    let mut lab = create("path-moment-arm")?;
    expect(lab.as_ref(), "Path length", 20.5, 1e-9)?;
    expect(
        lab.as_ref(),
        "Moment arm: torque per unit of tension",
        90.0 / 20.5,
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Torque from 100 N of tension",
        0.9 / 0.205,
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Shortening since the straight elbow",
        4.0,
        1e-9,
    )?;
    // Between 85° and 95° the path shortens from 20.879 to 20.114 cm, which
    // over 10° is 4.385 cm per radian.
    let (before, after) = (
        triangle_length(20.0, 4.5, 85.0_f64.to_radians()),
        triangle_length(20.0, 4.5, 95.0_f64.to_radians()),
    );
    assert!((before - 20.879).abs() < 5e-4 && (after - 20.114).abs() < 5e-4);
    expect(
        lab.as_ref(),
        "Moment arm: shortening ÷ angle turned",
        (before - after) / 10.0_f64.to_radians(),
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Moment arm: shortening ÷ angle turned",
        4.385,
        5e-4,
    )?;
    // The straight line passes through the hinge when the elbow is straight;
    // a via point 3 cm in front and 5 cm above keeps it 1.355 cm away.
    lab.set("angle", 0.0)?;
    expect(
        lab.as_ref(),
        "Moment arm: torque per unit of tension",
        0.0,
        1e-12,
    )?;
    lab.set("path", 1.0)?;
    let span = (3.0_f64.powi(2) + 9.5_f64.powi(2)).sqrt();
    expect(
        lab.as_ref(),
        "Moment arm: torque per unit of tension",
        3.0 * 4.5 / span,
        1e-9,
    )?;
    Ok(())
}

#[test]
fn moment_arm_is_the_limit_of_the_slope_and_follows_the_triangle() -> TestResult {
    let mut lab = create("path-moment-arm")?;
    for (a, b) in [(20.0, 4.5), (30.0, 4.7), (10.0, 2.6), (7.7, 23.0)] {
        set_all(
            lab.as_mut(),
            &[("origin", a), ("insertion", b), ("path", 0.0)],
        )?;
        for degrees in [0.0_f64, 15.0, 60.0, 90.0, 125.0, 140.0] {
            lab.set("angle", degrees)?;
            let theta = degrees.to_radians();
            expect(
                lab.as_ref(),
                "Path length",
                triangle_length(a, b, theta),
                1e-9,
            )?;
            expect(
                lab.as_ref(),
                "Moment arm: torque per unit of tension",
                triangle_moment_arm(a, b, theta),
                1e-9,
            )?;
            // The slope over a shrinking step closes on the torque per unit
            // of tension; the error falls with the square of the step.
            let exact = readout(&lab.frame(), "Moment arm: torque per unit of tension")?;
            let mut last = f64::INFINITY;
            for step in [40.0, 10.0, 1.0] {
                lab.set("step", step)?;
                let error =
                    (readout(&lab.frame(), "Moment arm: shortening ÷ angle turned")? - exact).abs();
                assert!(error <= last + 1e-12, "{a}/{b} at {degrees}°, step {step}°");
                last = error;
            }
            assert!(last < 2e-4 * a.min(b), "{a}/{b} at {degrees}°: {last} cm");
        }
        // The largest moment arm is the shorter of the two distances, reached
        // where the muscle meets the shorter side at a right angle; and the
        // average over a range is the shortening divided by the angle turned.
        let frame = lab.frame();
        let (short, long) = (a.min(b), a.max(b));
        assert!((readout(&frame, "Largest moment arm, 0° to 140°")? - short).abs() < 1e-4);
        let peak_angle = 90.0 + (short / long).asin().to_degrees();
        assert!(
            (readout(&frame, "Elbow angle of the largest moment arm")? - peak_angle).abs() <= 0.25
        );
        let average = (triangle_length(a, b, 20.0_f64.to_radians())
            - triangle_length(a, b, 120.0_f64.to_radians()))
            / 100.0_f64.to_radians();
        assert!((readout(&frame, "Average moment arm, 20° to 120°")? - average).abs() < 1e-9);
    }
    // With a via point the two ways of finding the moment arm still agree.
    set_all(lab.as_mut(), &[("path", 1.0), ("step", 1.0)])?;
    for degrees in [0.0, 40.0, 110.0] {
        lab.set("angle", degrees)?;
        let frame = lab.frame();
        let exact = readout(&frame, "Moment arm: torque per unit of tension")?;
        let slope = readout(&frame, "Moment arm: shortening ÷ angle turned")?;
        assert!((exact - slope).abs() < 1e-3, "via point at {degrees}°");
    }
    Ok(())
}

#[test]
fn straight_paths_compared_with_measured_elbow_moment_arms() -> TestResult {
    // Ten arms measured by Murray et al.: peak moment arm and its elbow
    // angle (2002, Table 3) and the average over 20°–120° (2000, Table 2).
    let peaks = table("measurements/a_murray2002_table3_peak_moment_arms.csv")?;
    let averages = table("measurements/a_murray2000_table2_elbow_muscle_summary.csv")?;
    // Straight paths whose shorter distance from the hinge is the measured
    // mean peak; the longer distance is a plain choice (see the chapter).
    // (muscle, row of the 2000 table, origin cm, insertion cm, whether the
    // model's peak angle falls inside the range of the ten arms).
    let cases = [
        (
            "biceps brachii",
            "moment-arm row for whole muscle",
            30.0,
            4.7,
            false,
        ),
        ("brachialis", "muscle", 10.0, 2.6, false),
        ("brachioradialis", "muscle", 7.7, 23.0, true),
    ];
    let mut lab = create("path-moment-arm")?;
    for (muscle, kind, origin, insertion, angle_in_range) in cases {
        set_all(
            lab.as_mut(),
            &[("origin", origin), ("insertion", insertion)],
        )?;
        let frame = lab.frame();
        let get = |column: &str| cell(&peaks, "muscle", muscle, column);
        // The peak is the shorter distance by construction.
        let peak = readout(&frame, "Largest moment arm, 0° to 140°")?;
        assert!((peak - get("peak_moment_arm_mean_orig")?).abs() < 1e-3);
        // The average over 20°–120° lies within one standard deviation of the measured mean.
        let row = averages
            .iter()
            .find(|row| row["muscle"] == muscle && row["row_kind"] == kind)
            .ok_or("no such muscle in the 2000 table")?;
        let (mean, sd): (f64, f64) = (
            row["average_moment_arm_mean_orig"].parse()?,
            row["average_moment_arm_sd_orig"].parse()?,
        );
        let average = readout(&frame, "Average moment arm, 20° to 120°")?;
        assert!(
            (average - mean).abs() <= sd,
            "{muscle}: {average} cm, measured {mean} ± {sd}"
        );
        // The angle of the peak is always beyond 90° for a straight path.
        // It falls in the measured range for brachioradialis and comes 6°
        // and 3° after the last specimen for biceps and brachialis.
        let angle = readout(&frame, "Elbow angle of the largest moment arm")?;
        let (low, high) = (
            get("angle_of_peak_min_orig")?,
            get("angle_of_peak_max_orig")?,
        );
        assert_eq!(
            (low..=high).contains(&angle),
            angle_in_range,
            "{muscle}: {angle}° against {low}°–{high}°"
        );
        assert!(angle > 90.0 && angle - high < 7.0, "{muscle}: {angle}°");
        println!(
            "{muscle}: peak {peak:.2} cm at {angle:.1}° (measured {:.1} cm at {:.0}°, {low:.0}–{high:.0}°); \
             average {average:.2} cm (measured {mean} ± {sd})",
            get("peak_moment_arm_mean_orig")?,
            get("angle_of_peak_mean_orig")?
        );
    }
    Ok(())
}

// --------------------------------------------------------------- wrapping

#[test]
fn wrapping_lab_reproduces_the_worked_example() -> TestResult {
    // Flexor from 20 cm above the hinge to 4.5 cm below, round a cylinder of
    // radius 1.5 cm, elbow at 10°: the two attachments are 170° apart at
    // the hinge. Tangents √(20² − 1.5²) and √(4.5² − 1.5²) cm; arc angle
    // 170° − acos(1.5/20) − acos(1.5/4.5) = 13.77°.
    let lab = create("wrapping")?;
    let arc = 170.0_f64.to_radians() - (1.5_f64 / 20.0).acos() - (1.5_f64 / 4.5).acos();
    assert!((arc.to_degrees() - 13.772).abs() < 1e-3);
    let length = (400.0_f64 - 2.25).sqrt() + (20.25_f64 - 2.25).sqrt() + 1.5 * arc;
    assert!((length - 24.547).abs() < 1e-3);
    expect(
        lab.as_ref(),
        "Arc on the cylinder: angle",
        arc.to_degrees(),
        1e-9,
    )?;
    expect(lab.as_ref(), "Arc on the cylinder: length", 1.5 * arc, 1e-9)?;
    expect(
        lab.as_ref(),
        "Round the cylinder: path length",
        length,
        1e-9,
    )?;
    expect(lab.as_ref(), "Round the cylinder: moment arm", 1.5, 1e-9)?;
    let theta = 10.0_f64.to_radians();
    expect(
        lab.as_ref(),
        "Straight line: path length",
        triangle_length(20.0, 4.5, theta),
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Straight line: moment arm",
        triangle_moment_arm(20.0, 4.5, theta),
        1e-9,
    )?;
    assert!((triangle_moment_arm(20.0, 4.5, theta) - 0.639).abs() < 1e-3);
    Ok(())
}

#[test]
fn a_path_on_the_cylinder_has_the_radius_as_moment_arm_and_parts_smoothly() -> TestResult {
    let mut lab = create("wrapping")?;
    for radius in [0.5, 1.5, 2.3] {
        lab.set("radius", radius)?;
        // The straight line clears the cylinder once its own moment arm
        // exceeds the radius: solve a b sin θ = R L(θ) for the parting angle.
        let (mut low, mut high) = (0.0_f64, 90.0_f64.to_radians());
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            if triangle_moment_arm(20.0, 4.5, middle) < radius {
                low = middle;
            } else {
                high = middle;
            }
        }
        let parting = low.to_degrees();
        expect(
            lab.as_ref(),
            "Elbow angle where path and cylinder part",
            parting,
            1e-6,
        )?;
        let mut last_length = f64::NAN;
        for step in 0..=280 {
            let degrees = 0.5 * f64::from(step);
            lab.set("angle", degrees)?;
            let frame = lab.frame();
            let theta = degrees.to_radians();
            let arm = readout(&frame, "Round the cylinder: moment arm")?;
            let length = readout(&frame, "Round the cylinder: path length")?;
            if degrees < parting {
                // On the cylinder: a cord over a pulley.
                assert!(
                    (arm - radius).abs() < 1e-9,
                    "R {radius} at {degrees}°: {arm}"
                );
                let arc = PI - theta - (radius / 20.0).acos() - (radius / 4.5).acos();
                let formula = (400.0 - radius * radius).sqrt()
                    + (20.25 - radius * radius).sqrt()
                    + radius * arc;
                assert!((length - formula).abs() < 1e-9);
                assert!(
                    (readout(&frame, "Arc on the cylinder: angle")? - arc.to_degrees()).abs()
                        < 1e-7
                );
            } else {
                assert!((arm - triangle_moment_arm(20.0, 4.5, theta)).abs() < 1e-9);
                assert!((length - triangle_length(20.0, 4.5, theta)).abs() < 1e-9);
                assert_eq!(readout(&frame, "Arc on the cylinder: angle")?, 0.0);
            }
            // The taut path is never shorter than the straight line, and its
            // length changes by no more than the largest moment arm allows.
            assert!(length >= readout(&frame, "Straight line: path length")? - 1e-12);
            if step > 0 {
                assert!((length - last_length).abs() <= 4.5 * 0.5_f64.to_radians() + 1e-9);
            }
            last_length = length;
        }
    }
    Ok(())
}

#[test]
fn a_wrapped_extensor_compared_with_the_measured_triceps_moment_arm() -> TestResult {
    let peaks = table("measurements/a_murray2002_table3_peak_moment_arms.csv")?;
    let averages = table("measurements/a_murray2000_table2_elbow_muscle_summary.csv")?;
    let get = |column: &str| cell(&peaks, "muscle", "triceps brachii", column);
    let mut lab = create("wrapping")?;
    set_all(lab.as_mut(), &[("muscle", 1.0), ("radius", 2.0)])?;
    let (mut peak, mut peak_angle, mut sum, mut count, mut straight_at_120) =
        (0.0_f64, 0.0, 0.0, 0.0, 0.0);
    for degrees in 0..=140 {
        lab.set("angle", f64::from(degrees))?;
        let frame = lab.frame();
        let arm = readout(&frame, "Round the cylinder: moment arm")?;
        assert!(
            arm < 0.0,
            "an extensor extends at every angle: {arm} at {degrees}°"
        );
        if -arm > peak {
            (peak, peak_angle) = (-arm, f64::from(degrees));
        }
        if (30..=120).contains(&degrees) {
            sum -= arm;
            count += 1.0;
        }
        if degrees >= 62 {
            // Beyond 61.4° the tendon lies on the cylinder.
            assert!((arm + 2.0).abs() < 1e-9);
        }
        if degrees == 120 {
            straight_at_120 = readout(&frame, "Straight line: moment arm")?;
        }
    }
    // The peak is the distance of the insertion from the hinge, inside the
    // range of the ten measured arms (the table gives signed values).
    assert!((peak - 0.022_f64.hypot(0.010) * 100.0).abs() < 1e-3);
    let (strongest, weakest) = (
        -get("peak_moment_arm_range_to_orig")?,
        -get("peak_moment_arm_range_from_orig")?,
    );
    assert!((weakest..=strongest).contains(&peak), "peak {peak} cm");
    // It comes earlier than in any measured arm.
    assert!(peak_angle < get("angle_of_peak_min_orig")?);
    // The average over 30°–120° is within one standard deviation of the measured mean.
    let row = averages
        .iter()
        .find(|row| row["muscle"] == "triceps brachii")
        .ok_or("no triceps row")?;
    let (mean, sd): (f64, f64) = (
        row["average_moment_arm_mean_orig"].parse()?,
        row["average_moment_arm_sd_orig"].parse()?,
    );
    let average = sum / count;
    assert!((average - mean).abs() <= sd, "average {average} cm");
    // Without the cylinder the straight line slips towards the hinge and
    // most of the leverage is lost by 120°.
    assert!(straight_at_120.abs() < 0.5, "{straight_at_120} cm");
    println!(
        "extensor round a 2 cm cylinder: peak {peak:.2} cm at {peak_angle}° (measured {:.1} cm at {}°), \
         average 30–120° {average:.2} cm (measured {mean} ± {sd}); straight line at 120°: {straight_at_120:.2} cm",
        -get("peak_moment_arm_mean_orig")?,
        get("angle_of_peak_mean_orig")?
    );
    Ok(())
}

// ----------------------------------------------------------- load sharing

/// Torque of each muscle of the load-sharing lab at full activation, in N·m:
/// biceps, brachialis, brachioradialis, triceps.
const CAPACITY: [f64; 4] = [24.0, 12.0, 8.0, -30.0];
const NAMES: [&str; 4] = ["biceps", "brachialis", "brachioradialis", "triceps"];

fn activations(frame: &Frame) -> Result<[f64; 4], String> {
    let mut out = [0.0; 4];
    for (slot, name) in out.iter_mut().zip(NAMES) {
        *slot = readout(frame, &format!("Activation: {name}"))?;
    }
    Ok(out)
}

#[test]
fn load_sharing_lab_reproduces_the_worked_example() -> TestResult {
    // Wanted 9.8 N·m of flexion from flexors worth 24, 12 and 8 N·m:
    // 24² + 12² + 8² = 784, so each activation is 9.8 k ÷ 784 = k ÷ 80.
    let mut lab = create("load-sharing")?;
    let frame = lab.frame();
    let found = activations(&frame)?;
    for (a, expected) in found.iter().zip([0.3, 0.15, 0.1, 0.0]) {
        assert!((a - expected).abs() < 1e-9, "{found:?}");
    }
    assert!((readout(&frame, "Torque delivered")? - 9.8).abs() < 1e-9);
    assert!((readout(&frame, "Effort: sum of squared activations")? - 0.1225).abs() < 1e-9);
    // 0.3 × 600 + 0.15 × 600 + 0.1 × 160 N.
    assert!((readout(&frame, "Sum of the muscle tensions")? - 286.0).abs() < 1e-6);

    // Triceps held at 0.2 takes away 6 N·m, so the flexors must give 15.8.
    lab.set("opposing", 0.2)?;
    let frame = lab.frame();
    let found = activations(&frame)?;
    for (a, k) in found.iter().zip(CAPACITY).take(3) {
        assert!((a - 15.8 * k / 784.0).abs() < 1e-9);
    }
    assert!((found[3] - 0.2).abs() < 1e-12);
    assert!((readout(&frame, "Torque delivered")? - 9.8).abs() < 1e-9);
    let effort = 15.8 * 15.8 / 784.0 + 0.04;
    assert!((readout(&frame, "Effort: sum of squared activations")? - effort).abs() < 1e-9);
    assert!((readout(&frame, "Effort of the least-effort pattern")? - 0.1225).abs() < 1e-9);
    assert!(readout(&frame, "Sum of the muscle tensions")? > 2.5 * 286.0);

    // Beyond 784 ÷ 24 = 32.7 N·m biceps is fully on and the other two share
    // the rest: at 34.4 N·m they give 10.4 N·m with 10.4 k ÷ (12² + 8²).
    set_all(lab.as_mut(), &[("opposing", 0.0), ("torque", 34.4)])?;
    let found = activations(&lab.frame())?;
    for (a, expected) in found.iter().zip([1.0, 0.6, 0.4, 0.0]) {
        assert!((a - expected).abs() < 1e-9, "{found:?}");
    }
    // The flexors can give 44 N·m in all; a request for 50 falls 6 short.
    lab.set("torque", 50.0)?;
    expect(lab.as_ref(), "Torque delivered", 44.0, 1e-9)?;
    expect(lab.as_ref(), "Shortfall", 6.0, 1e-9)?;
    Ok(())
}

#[test]
fn the_shared_pattern_has_the_least_effort_of_all_that_deliver_the_torque() -> TestResult {
    let mut lab = create("load-sharing")?;
    // A simple generator of repeatable pseudo-random numbers in 0–1.
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    for tenth in (-300..=440).step_by(37) {
        let wanted = f64::from(tenth) / 10.0;
        lab.set("torque", wanted)?;
        let frame = lab.frame();
        let best = activations(&frame)?;
        let delivered: f64 = best.iter().zip(CAPACITY).map(|(a, k)| a * k).sum();
        assert!((delivered - wanted).abs() < 1e-8, "at {wanted} N·m");
        assert!(best.iter().all(|a| (0.0..=1.0).contains(a)));
        // No muscle that opposes the wanted torque is used.
        for (a, k) in best.iter().zip(CAPACITY) {
            assert!(k * wanted > 0.0 || *a < 1e-9);
        }
        // Muscles that are neither off nor fully on are used in proportion
        // to what they can give; a muscle that is fully on would be asked
        // for more than it has by that proportion.
        let helping: Vec<(f64, f64)> = best
            .iter()
            .zip(CAPACITY)
            .filter(|(_, k)| k * wanted > 0.0)
            .map(|(a, k)| (*a, k.abs()))
            .collect();
        let inside: Vec<f64> = helping
            .iter()
            .filter(|(a, _)| *a < 1.0 - 1e-9)
            .map(|(a, k)| a / k)
            .collect();
        if let Some(first) = inside.first() {
            assert!(inside.iter().all(|ratio| (ratio - first).abs() < 1e-9));
            for (a, k) in &helping {
                assert!(*a < 1.0 - 1e-9 || first * k >= 1.0 - 1e-9);
            }
        }
        // Any other pattern that delivers the same torque costs more effort.
        let least: f64 = best.iter().map(|a| a * a).sum();
        assert!((readout(&frame, "Effort: sum of squared activations")? - least).abs() < 1e-12);
        let mut tried = 0;
        while tried < 200 {
            let mut other = [random(), random(), random(), random()];
            // Adjust biceps (or triceps) so that the torque comes out right.
            let adjust = if wanted >= 0.0 { 0 } else { 3 };
            let rest: f64 = other
                .iter()
                .zip(CAPACITY)
                .enumerate()
                .filter(|(index, _)| *index != adjust)
                .map(|(_, (a, k))| a * k)
                .sum();
            other[adjust] = (wanted - rest) / CAPACITY[adjust];
            if (0.0..=1.0).contains(&other[adjust]) {
                tried += 1;
                let effort: f64 = other.iter().map(|a| a * a).sum();
                assert!(
                    effort >= least - 1e-9,
                    "{other:?} beats {best:?} at {wanted} N·m"
                );
            } else if random() < 0.02 {
                tried += 1; // some torques leave little room for other patterns
            }
        }
    }
    Ok(())
}

#[test]
fn the_lab_muscles_have_the_measured_ratio_of_flexing_to_extending_strength() -> TestResult {
    // Eleven men at 90°: greatest flexing torque ÷ greatest extending torque
    // was 1.45 with a standard error of 0.18 (Buchanan 1995).
    let values = table("measurements/c_buchanan1995_text_values.csv")?;
    let row = values
        .iter()
        .find(|row| row["quantity"].starts_with("ratio of maximum isometric elbow flexion"))
        .ok_or("no ratio row")?;
    let measured: f64 = row["value"].parse()?;
    assert!(row["context"].contains("standard error 0.18"));
    let mut lab = create("load-sharing")?;
    lab.set("torque", 50.0)?;
    let flexing = readout(&lab.frame(), "Torque delivered")?;
    lab.set("torque", -35.0)?;
    let extending = -readout(&lab.frame(), "Torque delivered")?;
    assert!((flexing - 44.0).abs() < 1e-9 && (extending - 30.0).abs() < 1e-9);
    assert!((flexing / extending - measured).abs() < 0.18);
    Ok(())
}

// ------------------------------------------------------------- reach task

fn run(lab: &mut dyn Lab, seconds: f64) -> TestResult {
    let frames = (seconds * 60.0).round() as usize;
    for _ in 0..frames {
        lab.advance(1.0 / 60.0)?;
    }
    Ok(())
}

#[test]
fn reach_lab_reproduces_the_worked_example() -> TestResult {
    // A 2 kg load 0.35 m from the elbow is lifted from 20° to 100° in 1 s.
    // Half-way through, the smoothest move is half-way there: 60°.
    let mut lab = create("reach-task")?;
    expect(lab.as_ref(), "Target elbow angle", 20.0, 1e-9)?;
    expect(lab.as_ref(), "Elbow angle", 20.0, 1e-9)?;
    run(lab.as_mut(), 0.5)?;
    expect(lab.as_ref(), "Target elbow angle", 60.0, 1e-6)?;
    // A quarter of the way through it has covered 10/64 − 15/256 + 6/1024
    // = 0.1035 of the 80°.
    lab.reset();
    run(lab.as_mut(), 0.25)?;
    expect(
        lab.as_ref(),
        "Target elbow angle",
        20.0 + 80.0 * 0.103_515_625,
        1e-6,
    )?;
    lab.reset();
    run(lab.as_mut(), 1.5)?;
    let frame = lab.frame();
    assert!((readout(&frame, "Elbow angle")? - 100.0).abs() < 0.05);
    assert!(readout(&frame, "Largest distance from the target so far")? < 0.5);
    assert!(readout(&frame, "Largest torque the muscles fell short by")? < 1e-6);
    // The load rises by 0.35 (cos 20° − cos 100°) = 0.390 m, less a little
    // because the elbow's hinge is not quite level, and gains m g h.
    let rise = 0.35 * (20.0_f64.to_radians().cos() - 100.0_f64.to_radians().cos());
    assert!((rise - 0.390).abs() < 5e-4);
    let raised = readout(&frame, "Height gained by the load")?;
    assert!((raised - rise).abs() < 0.002 * rise, "raised {raised} m");
    expect(
        lab.as_ref(),
        "Energy the load gained with that height",
        2.0 * 9.8066 * raised,
        1e-9,
    )?;
    assert!((2.0 * 9.8066 * raised - 7.63).abs() < 0.01);
    // The fibres did more work than that: they also raised the forearm,
    // stretched passive tissue and fed the damping at the joint.
    let work = readout(&frame, "Work done by the active fibres")?;
    assert!(work > 2.0 * 9.8066 * raised);
    assert!(!frame.notice.is_empty(), "the finished run says so");
    Ok(())
}

/// The lift of the reach lab, computed directly from OpenSim's description of
/// the arm: final angle (rad), fibre work, damping loss and energy gained (J).
fn lift_from_the_opensim_description(
    load: f64,
    duration: f64,
    final_degrees: f64,
    hold: f64,
) -> Result<[f64; 4], Box<dyn Error>> {
    let locked = HashMap::from([("r_shoulder_elev".to_string(), 0.0)]);
    let description = common::facts("arm26-nowrap")?;
    let built = common::skeleton(&description, &locked)?;
    let forearm = *built
        .link_of_body
        .get("r_ulna_radius_hand")
        .ok_or("no forearm link")?;
    let (mut specs, _, _) = common::link_specs(&description, &locked)?;
    specs.push(LinkSpec {
        name: "load".into(),
        parent: Some(forearm),
        joint: Joint::Fixed,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::new(0.0, -0.35, 0.0),
        mass: load,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::zeros(),
    });
    let skeleton = Multibody::new(&specs, *built.multibody.gravity())?;
    let arm = Model::new(
        skeleton,
        common::muscles(&description, &built)?,
        Tendon::Rigid,
    )
    .with_damping(DVector::from_element(1, 0.2))?;
    let from = DVector::from_element(1, 20.0_f64.to_radians());
    let to = DVector::from_element(1, final_degrees.to_radians());
    let tracking = Tracking::critically_damped(25.0, 0.02);
    let resting = arm.pack(&from, &DVector::zeros(1), &[0.02; 6], &[])?;
    let still = Target::hold(from.clone());
    let holding = arm
        .track_ahead(&resting, &still, &still, tracking)?
        .wanted_activations;
    let start = arm.pack(&from, &DVector::zeros(1), &holding, &[])?;
    let n = start.len();
    let mut augmented = DVector::zeros(n + 2);
    augmented.rows_mut(0, n).copy_from(&start);
    let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let state = y.rows(0, n).into_owned();
        let target = Target::minimum_jerk(&from, &to, duration, t);
        let ahead = Target::minimum_jerk(&from, &to, duration, t + tracking.activation_horizon);
        let command = arm.track_ahead(&state, &target, &ahead, tracking)?;
        let evaluation = arm.evaluate(&state, &command.excitations)?;
        let mut dy = DVector::zeros(n + 2);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.active_power;
        dy[n + 1] = evaluation.damping_power;
        Ok(dy)
    };
    let tolerance = Tolerance {
        absolute: 1e-11,
        relative: 1e-11,
    };
    let end = dopri5(
        &mut derivative,
        0.0,
        duration + hold,
        &augmented,
        tolerance,
        &mut |_, _| {},
    )?;
    let gained = arm.energy(&end.rows(0, n).into_owned())?.total() - arm.energy(&start)?.total();
    Ok([end[0], end[n], end[n + 1], gained])
}

#[test]
fn reach_lab_conserves_energy_and_matches_the_arm_built_from_the_opensim_description() -> TestResult
{
    for (load, duration, final_degrees) in [(2.0, 1.0, 100.0), (4.0, 0.6, 120.0), (0.0, 1.5, 60.0)]
    {
        let mut lab = create("reach-task")?;
        set_all(
            lab.as_mut(),
            &[
                ("load", load),
                ("duration", duration),
                ("final", final_degrees),
            ],
        )?;
        run(lab.as_mut(), duration + 0.5)?;
        let frame = lab.frame();
        let work = readout(&frame, "Work done by the active fibres")?;
        let gained = readout(&frame, "Energy gained by arm, load and stretched fibres")?;
        let lost = readout(&frame, "Energy lost to damping at the joint")?;
        // Every joule the fibres delivered is either still in the arm or
        // was taken by the damping.
        assert!(lost > 0.0 && work > 0.0);
        assert!(
            (work - gained - lost).abs() < 1e-6 * work,
            "work {work} J, gained {gained} J, lost {lost} J"
        );
        assert!(
            (readout(&frame, "Work − energy gained − energy lost")? - (work - gained - lost)).abs()
                < 1e-6
        );
        // The numbers written into the lab are the ones in OpenSim's
        // description of the model: the same lift computed from that file
        // ends in the same place with the same energies.
        let [angle, direct_work, direct_lost, direct_gained] =
            lift_from_the_opensim_description(load, duration, final_degrees, 0.5)?;
        assert!((readout(&frame, "Elbow angle")?.to_radians() - angle).abs() < 1e-6);
        assert!(
            (work - direct_work).abs() < 1e-5,
            "work {work} against {direct_work}"
        );
        assert!((lost - direct_lost).abs() < 1e-5);
        assert!((gained - direct_gained).abs() < 1e-5);
        println!(
            "load {load} kg, {duration} s to {final_degrees}°: work {work:.3} J, gained {gained:.3} J, \
             lost {lost:.3} J, largest error {:.3}°",
            readout(&frame, "Largest distance from the target so far")?
        );
    }
    Ok(())
}

/// The numbers a chapter quotes from a lab's runs, each set beside what the
/// lab shows, rounded to the digits quoted. Every number is printed, and
/// every one that differs is reported together.
#[derive(Default)]
struct Quotes {
    differ: Vec<String>,
}

impl Quotes {
    fn check(&mut self, what: &str, found: f64, quoted: f64, decimals: usize) {
        let finer = decimals + 2;
        println!("{what}: {found:.finer$} (quoted {quoted:.decimals$})");
        let (found, said) = (
            format!("{found:.decimals$}"),
            format!("{quoted:.decimals$}"),
        );
        if found != said {
            self.differ.push(format!("{what}: {found} against {said}"));
        }
    }

    fn result(self) -> TestResult {
        if self.differ.is_empty() {
            Ok(())
        } else {
            Err(self.differ.join("; ").into())
        }
    }
}

/// The points of one curve of one of the lab's plots.
fn curve(frame: &Frame, plot: &str, label: &str) -> Result<Vec<[f64; 2]>, String> {
    frame
        .plots
        .iter()
        .find(|found| found.name == plot)
        .and_then(|found| found.series.iter().find(|series| series.label == label))
        .map(|series| series.points.clone())
        .ok_or_else(|| format!("no curve `{label}` in the plot `{plot}`"))
}

/// Prints how far the arm has strayed from its target motion so far and
/// how far from the target it is now.
fn report(lab: &dyn Lab) -> TestResult {
    let frame = lab.frame();
    println!(
        "strayed {:.4}° at most, now {:.4}° from the target",
        readout(&frame, "Largest distance from the target so far")?,
        readout(&frame, "Elbow angle")? - readout(&frame, "Target elbow angle")?
    );
    Ok(())
}

#[test]
fn reach_lab_gives_the_numbers_its_chapter_quotes() -> TestResult {
    // The steps of "Try it: lifting a load along a target" in "Many
    // muscles, one joint", run as a reader runs them.
    let mut quotes = Quotes::default();
    let mut lab = create("reach-task")?;
    let flexors = ["biceps, long head", "biceps, short head", "brachialis"];
    let triceps = "triceps, most active head";

    // Steps 1 to 3: the worked example.
    run(lab.as_mut(), 1.5)?;
    report(lab.as_ref())?;
    let frame = lab.frame();
    quotes.check(
        "elbow at the end, °",
        readout(&frame, "Elbow angle")?,
        100.0,
        1,
    );
    let strayed = readout(&frame, "Largest distance from the target so far")?;
    quotes.check("largest distance from the target, °", strayed, 0.01, 2);
    let raised = readout(&frame, "Height gained by the load")?;
    quotes.check("load raised, m", raised, 0.389, 3);
    let load_energy = readout(&frame, "Energy the load gained with that height")?;
    quotes.check("load's energy of height, J", load_energy, 7.63, 2);
    let work = readout(&frame, "Work done by the active fibres")?;
    quotes.check("fibre work, J", work, 11.58, 2);
    let gained = readout(&frame, "Energy gained by arm, load and stretched fibres")?;
    quotes.check("energy gained, J", gained, 11.02, 2);
    let lost = readout(&frame, "Energy lost to damping at the joint")?;
    quotes.check("damping loss, J", lost, 0.56, 2);
    for (flexor, (start, end)) in flexors
        .iter()
        .zip([(0.14, 0.24), (0.13, 0.13), (0.07, 0.18)])
    {
        let points = curve(&frame, "activation", flexor)?;
        let (first, last) = (points.first(), points.last());
        let (first, last) = first.zip(last).ok_or("no activations")?;
        quotes.check(&format!("{flexor} at 20°"), first[1], start, 2);
        quotes.check(&format!("{flexor} at 100°"), last[1], end, 2);
    }
    let most = curve(&frame, "activation", triceps)?
        .iter()
        .map(|point| point[1])
        .fold(0.0, f64::max);
    quotes.check("triceps, most active head", most, 0.01, 2);
    let pull = frame
        .scene
        .iter()
        .find_map(|item| match item {
            Item::Label { text, .. } => text.strip_prefix("triceps pulls "),
            _ => None,
        })
        .ok_or("no label for triceps")?;
    println!("triceps pulls {pull} (quoted 132 N)");
    assert_eq!(pull, "132 N");

    // Step 4: no load.
    lab.set("load", 0.0)?;
    run(lab.as_mut(), 1.5)?;
    report(lab.as_ref())?;
    let work = readout(&lab.frame(), "Work done by the active fibres")?;
    quotes.check("no load: fibre work, J", work, 3.94, 2);

    // Step 5: a fast lift.
    set_all(lab.as_mut(), &[("load", 2.0), ("duration", 0.4)])?;
    run(lab.as_mut(), 0.9)?;
    report(lab.as_ref())?;
    let frame = lab.frame();
    let strayed = readout(&frame, "Largest distance from the target so far")?;
    // 0.34 before tissue round 24, when the controller came to reckon the
    // fibres at the target's speed by default (0.327 now; model-own,
    // re-pinned).
    quotes.check("fast: largest distance, °", strayed, 0.33, 2);
    // The muscles are never short of what stage 2 asks for.
    let short = readout(&frame, "Largest torque the muscles fell short by")?;
    assert_eq!(short, 0.0, "fast: the muscles fell {short} N·m short");
    let work = curve(&frame, "energy", "work done by the active fibres")?;
    let most = work.iter().map(|point| point[1]).fold(0.0, f64::max);
    let last = work.last().ok_or("no work")?[1];
    println!("fast: fibre work at most {most:.2} J, at the end {last:.2} J");
    assert!(most > 13.0, "{most}");
    quotes.check("fast: fibre work at the end, J", last, 12.4, 1);
    // The flexors rise above 0.7 and fall almost to nothing, while triceps
    // switches on.
    let mut flexing: f64 = 0.0;
    let mut least_after = f64::INFINITY;
    for flexor in flexors {
        let points = curve(&frame, "activation", flexor)?;
        let (top, at_top) = points.iter().fold((0.0, 0.0), |(top, at), point| {
            if point[1] > top {
                (point[1], point[0])
            } else {
                (top, at)
            }
        });
        flexing = flexing.max(top);
        let after = points
            .iter()
            .filter(|point| point[0] > at_top)
            .map(|point| point[1])
            .fold(f64::INFINITY, f64::min);
        least_after = least_after.min(after);
    }
    let braking = curve(&frame, "activation", triceps)?
        .iter()
        .map(|point| point[1])
        .fold(0.0, f64::max);
    println!(
        "fast: flexors up to {flexing:.2}, then down to {least_after:.3}; triceps up to {braking:.2}"
    );
    assert!(flexing > 0.7 && least_after < 0.05 && braking > 0.1);

    // Step 6: heavy loads, in a second.
    for (load, short) in [(9.0, false), (10.0, true)] {
        set_all(lab.as_mut(), &[("duration", 1.0), ("load", load)])?;
        run(lab.as_mut(), 1.5)?;
        report(lab.as_ref())?;
        let frame = lab.frame();
        let found = readout(&frame, "Largest torque the muscles fell short by")?;
        let strayed = readout(&frame, "Largest distance from the target so far")?;
        println!("{load} kg: shortfall {found:.3} N·m, largest distance {strayed:.2}°");
        assert_eq!(found > 0.0, short, "{load} kg");
        if !short {
            assert!(strayed < 1.0, "{load} kg");
        }
    }
    lab.set("load", 12.0)?;
    run(lab.as_mut(), 1.5)?;
    report(lab.as_ref())?;
    let frame = lab.frame();
    let strayed = readout(&frame, "Largest distance from the target so far")?;
    quotes.check("12 kg: largest distance, °", strayed, 9.0, 0);
    assert!(
        frame.notice.starts_with("The lift is complete"),
        "{}",
        frame.notice
    );
    quotes.result()
}

#[test]
fn a_load_beyond_the_muscles_strength_leaves_a_shortfall() -> TestResult {
    let mut lab = create("reach-task")?;
    lab.set("load", 12.0)?;
    run(lab.as_mut(), 1.5)?;
    let frame = lab.frame();
    assert!(readout(&frame, "Largest torque the muscles fell short by")? > 1.0);
    assert!(readout(&frame, "Largest distance from the target so far")? > 2.0);
    // The account still balances.
    let work = readout(&frame, "Work done by the active fibres")?;
    assert!(readout(&frame, "Work − energy gained − energy lost")?.abs() < 1e-6 * work);
    // With a second to do it the arm still arrives; with 0.4 s to reach
    // 130° it does not, and the lab says so when the time is up.
    assert!(frame.notice.starts_with("The lift is complete"));
    set_all(lab.as_mut(), &[("duration", 0.4), ("final", 130.0)])?;
    run(lab.as_mut(), 0.9)?;
    let frame = lab.frame();
    assert!((readout(&frame, "Elbow angle")? - 130.0).abs() > 1.0);
    assert!(frame.notice.contains("not strong enough"));
    Ok(())
}

// -------------------------------------------------------------- ligaments

/// The ligament force law written out independently, in the units of the
/// lab: lengths in mm, stiffness in N/mm, toe strain as a fraction.
fn ligament_tension(length: f64, slack: f64, stiffness: f64, toe: f64) -> f64 {
    let strain = (length - slack) / slack;
    let per_strain = stiffness * slack;
    if strain <= 0.0 {
        0.0
    } else if strain <= 2.0 * toe {
        per_strain * strain * strain / (4.0 * toe)
    } else {
        per_strain * (strain - toe)
    }
}

#[test]
fn ligament_law_lab_reproduces_the_worked_example() -> TestResult {
    // Slack length 20 mm, 72.3 N/mm, toe strain 3%: 72.3 × 20 = 1446 N per
    // unit of strain.
    let mut lab = create("ligament-law")?;
    for (length, strain, tension, stiffness) in [
        (19.5, -2.5, 0.0, 0.0),
        (20.6, 3.0, 1446.0 * 0.0075, 36.15), // toe: 1446 × 0.03² ÷ (4 × 0.03)
        (21.2, 6.0, 1446.0 * 0.03, 72.3),    // where toe and line meet
        (22.0, 10.0, 1446.0 * 0.07, 72.3),   // line: 1446 × (0.10 − 0.03)
    ] {
        lab.set("length", length)?;
        expect(lab.as_ref(), "Strain", strain, 1e-9)?;
        expect(lab.as_ref(), "Tension", tension, 1e-9)?;
        expect(lab.as_ref(), "Stiffness at this length", stiffness, 1e-9)?;
    }
    expect(lab.as_ref(), "Tension", 101.22, 1e-9)?;
    expect(
        lab.as_ref(),
        "Length at which the straight part begins",
        21.2,
        1e-12,
    )?;
    // One millimetre of slack length either way: strain 4.76% or 15.8%.
    expect(
        lab.as_ref(),
        "Tension if the slack length were 1 mm longer",
        ligament_tension(22.0, 21.0, 72.3, 0.03),
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Tension if the slack length were 1 mm shorter",
        ligament_tension(22.0, 19.0, 72.3, 0.03),
        1e-9,
    )?;
    assert!((ligament_tension(22.0, 21.0, 72.3, 0.03) - 28.69).abs() < 5e-3);
    assert!((ligament_tension(22.0, 19.0, 72.3, 0.03) - 175.69).abs() < 5e-3);
    Ok(())
}

#[test]
fn ligament_energy_is_the_area_under_the_tension_and_stiffness_is_its_slope() -> TestResult {
    let mut lab = create("ligament-law")?;
    for (slack, stiffness, toe) in [(20.0, 72.3, 3.0), (21.3, 36.2, 1.0), (19.0, 100.0, 5.0)] {
        set_all(
            lab.as_mut(),
            &[("slack", slack), ("stiffness", stiffness), ("toe", toe)],
        )?;
        // Sum the work of stretching from 18 mm in steps of 0.1 mm by
        // Simpson's rule, taking the tension at the middle of each step from
        // the law written out above, and compare with the stored energy the
        // lab reports.
        let mut area = 0.0;
        let mut previous: Option<(f64, f64)> = None;
        for step in 0..=80 {
            let length = 18.0 + 0.1 * f64::from(step);
            lab.set("length", length)?;
            let frame = lab.frame();
            let tension = readout(&frame, "Tension")?;
            assert!(
                (tension - ligament_tension(length, slack, stiffness, toe / 100.0)).abs() < 1e-9,
                "{slack}/{stiffness}/{toe} at {length} mm"
            );
            let slope = readout(&frame, "Stiffness at this length")?;
            if let Some((last_tension, last_slope)) = previous {
                let middle = ligament_tension(length - 0.05, slack, stiffness, toe / 100.0);
                area += (last_tension + 4.0 * middle + tension) * 0.1 / 6.0;
                // Stiffness is the slope of the tension: over a step that
                // does not cross a join of the law, the tension rises by the
                // mean of the stiffness at its two ends times the step.
                let toe_end = slack * (1.0 + 2.0 * toe / 100.0);
                let crosses = |join: f64| length - 0.1 < join + 1e-9 && join - 1e-9 < length;
                if !crosses(slack) && !crosses(toe_end) {
                    let rise = 0.05 * (slope + last_slope);
                    assert!(
                        (tension - last_tension - rise).abs() < 1e-8 * stiffness,
                        "{slack}/{stiffness}/{toe} at {length} mm"
                    );
                }
            }
            previous = Some((tension, slope));
            // mJ = N × mm.
            let stored = readout(&frame, "Energy stored")?;
            assert!(
                (stored - area).abs() < 2e-3 + 1e-6 * stored,
                "at {length} mm: stored {stored} mJ, area {area} mJ"
            );
        }
    }
    Ok(())
}

#[test]
fn restraint_lab_reproduces_the_worked_example() -> TestResult {
    // A 2 N·m valgus torque on a tie 3 cm from the pivot needs 2 ÷ 0.03 =
    // 66.7 N. The tie is 21.8 mm long with 72.3 N/mm, so 1576 N per unit of
    // strain: strain 66.7 ÷ 1576 + 0.03 = 7.23%, stretch 1.58 mm, and the
    // joint opens by 1.58 ÷ 30 rad = 3.0°.
    let lab = create("ligament-restraint")?;
    let per_strain = 72.3 * 21.8;
    let tension = 2.0 / 0.03;
    let strain = tension / per_strain + 0.03;
    let opening = (strain * 21.8 / 30.0_f64).to_degrees();
    assert!((per_strain - 1576.1).abs() < 0.1 && (strain - 0.0723).abs() < 1e-4);
    assert!((opening - 3.01).abs() < 0.01);
    // The lab keeps the exact geometry, in which the tie's lever shortens a
    // little as the joint opens; it agrees with the hand calculation to 2%.
    let frame = lab.frame();
    assert!(
        (readout(&frame, "Joint opening (valgus is positive)")? - opening).abs() < 0.02 * opening
    );
    assert!((readout(&frame, "Medial tie: tension")? - tension).abs() < 0.02 * tension);
    assert!(
        (readout(&frame, "Medial tie: strain")? - 100.0 * strain).abs() < 0.02 * 100.0 * strain
    );
    expect(lab.as_ref(), "Lateral tie: tension", 0.0, 1e-12)?;
    Ok(())
}

#[test]
fn the_ties_balance_the_torque_and_follow_the_law_at_every_setting() -> TestResult {
    let mut lab = create("ligament-restraint")?;
    for lever in [2.5, 3.0, 4.6] {
        for slack in [-1.0, 0.0, 1.5] {
            for torque in [-10.0, -3.0, 0.5, 2.0, 10.0] {
                set_all(
                    lab.as_mut(),
                    &[("lever", lever), ("slack", slack), ("torque", torque)],
                )?;
                let frame = lab.frame();
                let opening = readout(&frame, "Joint opening (valgus is positive)")?.to_radians();
                // Length of each tie from the positions of its two ends: one
                // on the fixed bone, the other turned with the forearm.
                let half = 10.9;
                let tie = |x: f64| {
                    let (dx, dy) = (
                        x * opening.cos() - half * opening.sin() - x,
                        -x * opening.sin() - half * opening.cos() - half,
                    );
                    dx.hypot(dy)
                };
                let (medial, lateral) = (tie(10.0 * lever), tie(-10.0 * lever));
                assert!((readout(&frame, "Medial tie: length")? - medial).abs() < 1e-9);
                let law = |length: f64, stiffness: f64| {
                    ligament_tension(length, 21.8 + slack, stiffness, 0.03)
                };
                let (pull_medial, pull_lateral) = (law(medial, 72.3), law(lateral, 72.5));
                assert!((readout(&frame, "Medial tie: tension")? - pull_medial).abs() < 1e-6);
                assert!((readout(&frame, "Lateral tie: tension")? - pull_lateral).abs() < 1e-6);
                // Balance of torques by virtual work: the applied torque
                // equals each tension times the rate at which its tie
                // lengthens with the opening.
                let rate = |x: f64| -> f64 {
                    let step = 1e-6;
                    let at = |q: f64| {
                        let (dx, dy) = (
                            x * q.cos() - half * q.sin() - x,
                            -x * q.sin() - half * q.cos() - half,
                        );
                        dx.hypot(dy)
                    };
                    (at(opening + step) - at(opening - step)) / (2.0 * step)
                };
                let resisting = (pull_medial * rate(10.0 * lever)
                    + pull_lateral * rate(-10.0 * lever))
                    / 1000.0;
                assert!(
                    (resisting - torque).abs() < 1e-6,
                    "lever {lever}, slack {slack}, torque {torque}: ties give {resisting}"
                );
            }
        }
    }
    // One extra millimetre of slack lets the joint open about 1 mm ÷ 3 cm
    // = 1.9° further under the same load.
    set_all(
        lab.as_mut(),
        &[("lever", 3.0), ("slack", 0.0), ("torque", 2.0)],
    )?;
    let tight = readout(&lab.frame(), "Joint opening (valgus is positive)")?;
    lab.set("slack", 1.0)?;
    let loose = readout(&lab.frame(), "Joint opening (valgus is positive)")?;
    assert!((loose - tight - (1.0_f64 / 30.0).to_degrees()).abs() < 0.2);
    // With the medial tie cut nothing resists a valgus torque.
    set_all(lab.as_mut(), &[("slack", 0.0), ("cut", 1.0)])?;
    let frame = lab.frame();
    assert_eq!(readout(&frame, "Joint opening (valgus is positive)")?, 25.0);
    assert!(frame.notice.contains("Nothing in this model resists"));
    // A varus torque is still held, by the lateral tie.
    lab.set("torque", -2.0)?;
    let frame = lab.frame();
    assert!(readout(&frame, "Joint opening (valgus is positive)")? > -4.0);
    assert!(frame.notice.is_empty());
    Ok(())
}

#[test]
fn joint_stiffness_from_one_tie_compared_with_the_measured_valgus_stiffness() -> TestResult {
    // Twenty elbows at 90° of flexion: 2.72 ± 0.48 N·m per degree (Beason et
    // al. 2025), read here from the laboratory's own measured series.
    let mut lab = create("ligament-restraint")?;
    lab.set("torque", 10.0)?;
    let frame = lab.frame();
    let plot = frame
        .plots
        .iter()
        .find(|plot| plot.name == "stiffness")
        .ok_or("no stiffness plot")?;
    let series = plot
        .series
        .iter()
        .find(|series| series.kind == SeriesKind::Measured)
        .ok_or("no measured series")?;
    assert_eq!(series.source.as_deref(), Some("beason2025"));
    let values: Vec<f64> = series.points.iter().map(|point| point[1]).collect();
    let stability = table("joints/ligaments.csv")?;
    let row = stability
        .iter()
        .find(|row| row["quantity"] == "valgus rotational stiffness at 90 deg flexion")
        .ok_or("no stiffness row")?;
    let mean: f64 = row["value"].parse()?;
    assert_eq!(row["source_id"], "beason2025");
    assert_eq!(row["read_level"], "FULL");
    assert!(row["spread_sd_or_range"].contains("0.48"));
    for (value, expected) in values.iter().zip([mean - 0.48, mean, mean + 0.48]) {
        assert!((value - expected).abs() < 1e-12);
    }
    assert_eq!(values.len(), 3);

    // On the straight part of the law one tie of stiffness k at lever d
    // resists with k d² per radian. At 3 cm that is 65 N·m/rad = 1.14 N·m
    // per degree, and the lab's exact geometry gives a little less: under
    // half of what was measured.
    let simple = (72_300.0 * 0.03_f64.powi(2)).to_radians();
    assert!((simple - 1.136).abs() < 1e-3);
    let at_three = readout(&frame, "Stiffness of the joint at this load")?;
    assert!(at_three < simple && at_three > 0.85 * simple, "{at_three}");
    assert!(at_three < 0.45 * mean);
    // A lever of 4.6 cm would bring the model within one standard deviation.
    lab.set("lever", 4.6)?;
    let at_longer = readout(&lab.frame(), "Stiffness of the joint at this load")?;
    assert!((at_longer - mean).abs() < 0.48, "{at_longer}");
    println!(
        "joint stiffness at 10 N·m: {at_three:.2} N·m/° with a 3 cm lever, {at_longer:.2} with 4.6 cm; \
         measured {mean} ± 0.48"
    );
    Ok(())
}
