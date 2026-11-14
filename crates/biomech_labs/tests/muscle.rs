//! The muscle–tendon laboratories. Each lab reproduces its chapter's worked
//! example through its readouts, and agrees with a result obtained another
//! way: the model definition's computed checkpoints, a closed-form answer, or
//! the transcribed measurement tables.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;
use std::path::PathBuf;

use biomech::muscle::curves::{active_force_length, passive_force_length, tendon_force};
use biomech_labs::view::{Frame, Series, SeriesKind};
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

fn close(found: f64, expected: f64, tolerance: f64, what: &str) -> Result<(), String> {
    if (found - expected).abs() <= tolerance {
        Ok(())
    } else {
        Err(format!(
            "{what}: found {found}, expected {expected} ± {tolerance}"
        ))
    }
}

fn series<'a>(frame: &'a Frame, plot: &str, label_start: &str) -> Result<&'a Series, String> {
    frame
        .plots
        .iter()
        .find(|p| p.name == plot)
        .and_then(|p| p.series.iter().find(|s| s.label.starts_with(label_start)))
        .ok_or_else(|| format!("no series starting `{label_start}` in plot {plot}"))
}

/// A lab with some controls changed from their defaults.
fn lab_with(name: &str, settings: &[(&str, f64)]) -> Result<Box<dyn Lab>, Box<dyn Error>> {
    let mut lab = create(name)?;
    for (control, value) in settings {
        lab.set(control, *value)?;
    }
    Ok(lab)
}

fn reference(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../reference")
        .join(path)
}

/// Splits one CSV line, honouring double-quoted cells.
fn cells(line: &str) -> Vec<String> {
    let (mut out, mut cell, mut quoted) = (Vec::new(), String::new(), false);
    for character in line.chars() {
        match character {
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cell)),
            other => cell.push(other),
        }
    }
    out.push(cell);
    out
}

/// A value computed from the published model definition
/// (`reference/muscle-models/checkpoints.csv`, formulation `degroote2016`
/// unless another is named).
fn checkpoint(
    formulation: &str,
    curve: &str,
    variant: &str,
    x1: f64,
    x2: Option<f64>,
) -> Result<f64, Box<dyn Error>> {
    let text = std::fs::read_to_string(reference("muscle-models/checkpoints.csv"))?;
    for line in text.lines().skip(1) {
        let row = cells(line);
        if row.len() < 11 || row[0] != formulation || row[1] != curve || row[2] != variant {
            continue;
        }
        let same =
            |cell: &str, value: f64| cell.parse::<f64>().is_ok_and(|v| (v - value).abs() < 1e-12);
        if same(&row[4], x1) && x2.is_none_or(|value| same(&row[6], value)) {
            return Ok(row[10].parse()?);
        }
    }
    Err(format!("no checkpoint {formulation}/{curve}/{variant} at {x1}, {x2:?}").into())
}

/// Values of one column of a measurement table for the rows of one source.
fn measured_column(file: &str, source: &str, column: &str) -> Result<Vec<f64>, Box<dyn Error>> {
    let text = std::fs::read_to_string(reference("measurements").join(file))?;
    let mut lines = text.lines();
    let header = cells(lines.next().ok_or("empty table")?);
    let position = |name: &str| {
        header
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| format!("{file} has no column {name}"))
    };
    let (source_at, value_at) = (position("source_id")?, position(column)?);
    Ok(lines
        .map(cells)
        .filter(|row| row.get(source_at).is_some_and(|id| id == source))
        .filter_map(|row| row.get(value_at).and_then(|cell| cell.parse().ok()))
        .collect())
}

// ------------------------------------------------------------- sarcomere

#[test]
fn sarcomere_lab_reproduces_the_worked_example() -> TestResult {
    // At 2.95 µm half of the greatest overlap is left, the frog fibre gave half
    // of its greatest tension, and the model's active factor is 0.408.
    let frame = create("sarcomere")?.frame();
    close(readout(&frame, "Sarcomere length")?, 2.95, 1e-12, "length")?;
    close(
        readout(&frame, "Overlap, each half")?,
        0.35,
        1e-12,
        "overlap",
    )?;
    close(
        readout(&frame, "Overlap ÷ greatest overlap")?,
        50.0,
        1e-9,
        "overlap share",
    )?;
    close(
        readout(&frame, "Measured force, frog fibre")?,
        50.0,
        1e-9,
        "measured",
    )?;
    close(
        readout(&frame, "Length ÷ optimal length")?,
        1.385,
        5e-4,
        "normalised",
    )?;
    let model = readout(&frame, "Model active force")?;
    close(
        model,
        100.0 * active_force_length(2.95 / 2.13).0,
        1e-9,
        "model",
    )?;
    close(model, 40.8, 0.05, "model as printed in the chapter")?;
    Ok(())
}

#[test]
fn sarcomere_lab_agrees_with_the_published_frog_measurements() -> TestResult {
    // Gordon, Huxley & Julian 1966: tension falls on a straight line from its
    // greatest value at 2.25 µm to zero at 3.65 µm, which is the line the
    // overlap of the filaments follows.
    for length in [2.25, 2.6, 2.95, 3.3, 3.65] {
        let frame = lab_with("sarcomere", &[("start", length)])?.frame();
        let line = 100.0 * (3.65 - length) / (3.65 - 2.25);
        close(
            readout(&frame, "Overlap ÷ greatest overlap")?,
            line,
            1e-9,
            "overlap",
        )?;
        close(
            readout(&frame, "Measured force, frog fibre")?,
            line,
            1e-9,
            "measured",
        )?;
    }
    let frame = create("sarcomere")?.frame();
    // The corners of their Fig. 12, as plotted markers.
    let corners = series(&frame, "force-length", "measured in frog fibres")?;
    assert_eq!(corners.kind, SeriesKind::Measured);
    assert_eq!(corners.source.as_deref(), Some("gordon1966"));
    let printed = [
        [1.27, 0.0],
        [1.67, 0.84],
        [2.0, 1.0],
        [2.25, 1.0],
        [3.65, 0.0],
    ];
    assert_eq!(corners.points, printed);
    // Their Table 1 means near the plateau: the model stays within 1.5 points.
    let means = series(&frame, "plateau", "measured in frog fibres")?;
    let table = [97.09, 98.60, 99.87, 100.0, 100.09, 98.85, 97.06];
    assert_eq!(means.points.len(), table.len());
    for (point, tension) in means.points.iter().zip(table) {
        close(point[1], tension, 1e-12, "table value")?;
        let model = 100.0 * active_force_length(point[0] / 2.13).0;
        close(model, tension, 1.5, "model against measured plateau")?;
    }
    // Stretching past 3.65 µm leaves no overlap; the run stops at 3.8 µm.
    let mut lab = create("sarcomere")?;
    lab.advance(60.0)?;
    let end = lab.frame();
    close(
        readout(&end, "Sarcomere length")?,
        3.8,
        1e-12,
        "end of stretch",
    )?;
    close(
        readout(&end, "Overlap, each half")?,
        0.0,
        1e-12,
        "no overlap",
    )?;
    assert!(!end.notice.is_empty());
    Ok(())
}

// ------------------------------------------------------------ fibre-load

#[test]
fn fibre_load_lab_reproduces_the_worked_example() -> TestResult {
    // 175 N on fibres with F0 = 350 N and l0 = 128 mm (greatest speed 1.28 m/s):
    // they shorten at 0.293 m/s and deliver 51.3 W.
    let mut lab = lab_with("fibre-load", &[("playback", 1.0)])?;
    let frame = lab.frame();
    close(
        readout(&frame, "Load ÷ greatest isometric force")?,
        0.5,
        1e-12,
        "load",
    )?;
    close(readout(&frame, "Shortening speed")?, 0.2933, 5e-5, "speed")?;
    close(
        readout(&frame, "Power delivered to the load")?,
        51.34,
        5e-3,
        "power",
    )?;
    close(
        readout(&frame, "Greatest power this fibre can deliver")?,
        55.89,
        5e-3,
        "peak power",
    )?;
    close(
        readout(&frame, "Load at which power is greatest")?,
        120.0,
        0.01,
        "peak load",
    )?;
    // After 20 ms at that speed the fibres are 5.87 mm shorter.
    lab.advance(0.02)?;
    close(
        readout(&lab.frame(), "Fibre length")?,
        128.0 - 5.867,
        1e-3,
        "length",
    )?;
    // A load above the greatest isometric force stretches the fibres.
    let heavy = lab_with("fibre-load", &[("load", 420.0)])?.frame();
    close(
        readout(&heavy, "Shortening speed")?,
        -0.1231,
        5e-5,
        "stretch speed",
    )?;
    Ok(())
}

#[test]
fn fibre_load_lab_agrees_with_the_model_checkpoints_and_hills_numbers() -> TestResult {
    for load in [0.0, 0.25, 0.5, 0.75, 1.0, 1.2, 1.4] {
        let frame = lab_with("fibre-load", &[("load", 350.0 * load)])?.frame();
        let velocity = checkpoint(
            "degroote2016",
            "force_velocity_inverse",
            "opensim_4.6",
            load,
            None,
        )?;
        close(
            readout(&frame, "Shortening speed ÷ greatest speed")?,
            -velocity,
            1e-9,
            "speed for load",
        )?;
    }
    // Hill 1938: with a/P0 = 0.25 the hyperbola gives 1.25 P0 when stretched at
    // b/6, and the greatest power with a load of about 0.31 P0.
    let frame = create("fibre-load")?.frame();
    let hill = series(&frame, "force-velocity", "Hill")?;
    assert_eq!(hill.source.as_deref(), Some("hill1938-paper"));
    let first = hill.points.first().ok_or("empty Hill curve")?;
    close(first[0], -0.25 / 6.0, 1e-12, "stretch speed b/6")?;
    close(first[1], 1.25, 1e-12, "force at b/6")?;
    let power = series(&frame, "power", "Hill")?;
    let best = power
        .points
        .iter()
        .copied()
        .fold([0.0, 0.0], |best, p| if p[1] > best[1] { p } else { best });
    // Power in watts divided by speed gives the load; 448 W is F0 × greatest speed.
    let load_at_peak = best[1] / (448.0 * best[0]);
    close(load_at_peak, 0.31, 0.006, "Hill's load for greatest power")?;
    Ok(())
}

// ------------------------------------------------------------ activation

#[test]
fn activation_lab_reproduces_the_worked_example() -> TestResult {
    // 15 ms and 60 ms with a sharp switch: half of full activation 9.5 ms after
    // switch-on, back to half 27.2 ms after switch-off.
    let mut lab = lab_with("activation", &[("playback", 1.0)])?;
    let start = lab.frame();
    close(
        readout(&start, "Switch-on: time to reach half the pulse level")?,
        9.47,
        0.01,
        "rise",
    )?;
    close(
        readout(&start, "Switch-off: time to fall back to half")?,
        27.18,
        0.01,
        "fall",
    )?;
    close(
        readout(&start, "Activation")?,
        0.01,
        1e-12,
        "resting activation",
    )?;
    // The pulse runs from 50 ms to 350 ms; by its end activation is complete.
    lab.advance(0.35)?;
    let end = lab.frame();
    close(
        readout(&end, "Activation")?,
        1.0,
        1e-3,
        "activation at the end of the pulse",
    )?;
    // 50 ms later it has fallen to a third, and the run stops after one second.
    lab.advance(0.05)?;
    close(
        readout(&lab.frame(), "Activation")?,
        0.33,
        5e-3,
        "activation 50 ms after switch-off",
    )?;
    lab.advance(5.0)?;
    close(lab.frame().time, 1.0, 1e-12, "end of recording")?;
    Ok(())
}

#[test]
fn activation_lab_agrees_with_the_model_checkpoints_and_the_closed_form() -> TestResult {
    // The rate at the instant the pulse arrives (activation 0.01, excitation 1).
    for (blend, variant) in [
        (0.0, "b_10_code_recommended"),
        (1.0, "b_0.1_paper_and_code_default"),
    ] {
        let mut lab = lab_with("activation", &[("playback", 1.0), ("blend", blend)])?;
        lab.advance(0.05)?;
        let rate = checkpoint(
            "degroote2016",
            "activation_dynamics",
            variant,
            0.01,
            Some(1.0),
        )?;
        close(
            readout(&lab.frame(), "Rate of change of activation")?,
            rate,
            1e-6,
            "rate at switch-on",
        )?;
    }
    // With two separate rates the equation can be integrated by hand.
    // Rising towards e = 1:  t = τ [ −1.5 (a − a0) − 2 ln((1 − a)/(1 − a0)) ].
    // Falling towards e:     t = τ/(0.5 + 1.5 e) · ln[ (a0 − e)(0.5 + 1.5 a) / ((a − e)(0.5 + 1.5 a0)) ].
    for (rise, fall) in [(15.0, 60.0), (10.0, 40.0), (30.0, 120.0)] {
        let frame = lab_with("activation", &[("rise", rise), ("fall", fall)])?.frame();
        let exact_rise = rise * (-1.5 * (0.5 - 0.01) - 2.0 * (0.5_f64 / 0.99).ln());
        let exact_fall = fall / (0.5 + 1.5 * 0.01)
            * ((1.0_f64 - 0.01) * (0.5 + 1.5 * 0.5) / ((0.5 - 0.01) * (0.5 + 1.5))).ln();
        close(
            readout(&frame, "Switch-on: time to reach half the pulse level")?,
            exact_rise,
            0.02,
            "rise against closed form",
        )?;
        close(
            readout(&frame, "Switch-off: time to fall back to half")?,
            exact_fall,
            0.02,
            "fall against closed form",
        )?;
    }
    Ok(())
}

// ----------------------------------------------------------- fibre-force

#[test]
fn fibre_force_lab_reproduces_the_worked_example() -> TestResult {
    // Half activation, 0.9 optimal lengths, shortening at a tenth of the greatest
    // speed: 350 N × (0.5 × 0.937 × 0.745 + 0.009) = 125.5 N.
    let frame = create("fibre-force")?.frame();
    close(
        readout(&frame, "Length factor")?,
        0.937,
        5e-4,
        "length factor",
    )?;
    close(
        readout(&frame, "Speed factor")?,
        0.745,
        5e-4,
        "speed factor",
    )?;
    close(
        readout(&frame, "Activation × length factor × speed factor")?,
        0.349,
        5e-4,
        "product",
    )?;
    close(
        readout(&frame, "Passive factor")?,
        0.0093,
        5e-5,
        "passive factor",
    )?;
    close(readout(&frame, "Fibre force")?, 125.5, 0.05, "force")?;
    close(readout(&frame, "Fibre speed")?, -0.128, 1e-9, "speed")?;
    Ok(())
}

#[test]
fn fibre_force_lab_agrees_with_the_model_checkpoints() -> TestResult {
    let value = |curve: &str, x: f64| checkpoint("degroote2016", curve, "opensim_4.6", x, None);
    for (activation, length, speed) in [
        (1.0, 1.0, 0.0),
        (0.5, 0.8, -0.25),
        (0.75, 1.2, 0.25),
        (0.25, 1.4, -0.5),
        (1.0, 1.6, 0.5),
        (0.0, 1.4, 0.0),
    ] {
        let frame = lab_with(
            "fibre-force",
            &[
                ("activation", activation),
                ("length", length),
                ("speed", speed),
            ],
        )?
        .frame();
        let (fl, fv, fp) = (
            value("active_force_length", length)?,
            value("force_velocity", speed)?,
            value("passive_force_length", length)?,
        );
        close(
            readout(&frame, "Length factor")?,
            fl,
            1e-12,
            "length factor",
        )?;
        close(readout(&frame, "Speed factor")?, fv, 1e-12, "speed factor")?;
        close(
            readout(&frame, "Passive factor")?,
            fp,
            1e-12,
            "passive factor",
        )?;
        close(
            readout(&frame, "Fibre force")?,
            350.0 * (activation * fl * fv + fp),
            1e-9,
            "force",
        )?;
    }
    // Moving at the chosen speed changes the length: −0.1 of 10 lengths per
    // second for 0.2 s takes the fibres from 0.9 to 0.7 optimal lengths.
    let mut lab = lab_with("fibre-force", &[("playback", 1.0)])?;
    lab.advance(0.2)?;
    close(
        readout(&lab.frame(), "Fibre length ÷ optimal length")?,
        0.7,
        1e-12,
        "length after moving",
    )?;
    Ok(())
}

// ------------------------------------------------------------- pennation

#[test]
fn pennation_lab_reproduces_the_worked_example() -> TestResult {
    // Pronator teres, 13° at an optimal length of 55 mm: thickness 12.37 mm.
    let frame = create("pennation")?.frame();
    close(readout(&frame, "Pennation angle")?, 13.0, 1e-9, "angle")?;
    close(
        readout(&frame, "Belly thickness")?,
        12.37,
        5e-3,
        "thickness",
    )?;
    close(
        readout(&frame, "Belly length along the tendon")?,
        53.59,
        5e-3,
        "belly",
    )?;
    close(readout(&frame, "Fibre force")?, 399.1, 0.05, "fibre force")?;
    close(
        readout(&frame, "Force along the tendon")?,
        388.9,
        0.05,
        "tendon force",
    )?;
    // Shortened by 23 mm the fibres are at 0.6 optimal lengths and 22.0°.
    let short = lab_with("pennation", &[("shortening", 23.0)])?.frame();
    close(
        readout(&short, "Fibre length ÷ optimal length")?,
        0.600,
        5e-4,
        "length",
    )?;
    close(
        readout(&short, "Pennation angle")?,
        22.0,
        0.05,
        "angle when short",
    )?;
    close(
        readout(&short, "Fibre force")?,
        118.8,
        0.05,
        "fibre force when short",
    )?;
    close(
        readout(&short, "Force along the tendon")?,
        110.1,
        0.05,
        "tendon force when short",
    )?;
    close(
        readout(&short, "Share of the fibre force that reaches the tendon")?,
        92.7,
        0.05,
        "share",
    )?;
    Ok(())
}

#[test]
fn pennation_lab_agrees_with_checkpoints_and_the_published_planar_prediction() -> TestResult {
    let l0 = 55.0_f64;
    // Belly shortening, in mm, that brings the fibres to `fraction` of optimal length.
    let shortening = |angle: f64, fraction: f64| {
        l0 * angle.cos() - l0 * (fraction * fraction - angle.sin().powi(2)).sqrt()
    };
    // Checkpoints computed for the same constant-thickness geometry with 12° at optimal length.
    let variant = "alpha0_0.20943951_lopt_1";
    let alpha0 = 0.209_439_51_f64;
    for fraction in [0.5, 0.75, 1.0] {
        let frame = lab_with(
            "pennation",
            &[
                ("angle", alpha0.to_degrees()),
                ("shortening", shortening(alpha0, fraction)),
            ],
        )?
        .frame();
        close(
            readout(&frame, "Pennation angle")?.to_radians(),
            checkpoint("thelen2003", "pennation_angle", variant, fraction, None)?,
            1e-9,
            "angle",
        )?;
        close(
            readout(&frame, "Share of the fibre force that reaches the tendon")? / 100.0,
            checkpoint("thelen2003", "pennation_cos", variant, fraction, None)?,
            1e-9,
            "cosine",
        )?;
    }
    // Herbert & Gandevia 1995, p. 530: from 9.1° at rest, fibres that shorten by
    // 30 % should gain only about 4° on this model.
    let resting = 9.1_f64.to_radians();
    let frame = lab_with(
        "pennation",
        &[("angle", 9.1), ("shortening", shortening(resting, 0.7))],
    )?
    .frame();
    close(
        readout(&frame, "Fibre length ÷ optimal length")?,
        0.7,
        1e-9,
        "shortened by 30 %",
    )?;
    close(
        readout(&frame, "Pennation angle")? - 9.1,
        4.0,
        0.05,
        "gain in angle",
    )?;
    // The plotted cadaver angles are those of the measurement table.
    let table: Vec<f64> = measured_column(
        "a_murray2000_table2_elbow_muscle_summary.csv",
        "murray2000",
        "pennation_mean_orig",
    )?;
    let plotted = series(&frame, "angle", "elbow muscles")?;
    assert_eq!(plotted.source.as_deref(), Some("murray2000"));
    for point in &plotted.points {
        assert!(
            table.iter().any(|angle| (angle - point[1]).abs() < 1e-12),
            "{} ° is not in the table",
            point[1]
        );
    }
    Ok(())
}

// -------------------------------------------------------- tendon-stretch

#[test]
fn tendon_lab_reproduces_the_worked_example() -> TestResult {
    // A 229 mm tendon at 4.9 % strain carries the muscle's 350 N.
    let frame = create("tendon-stretch")?.frame();
    close(readout(&frame, "Strain")?, 4.9, 1e-12, "strain")?;
    close(
        readout(&frame, "Stretch beyond slack length")?,
        11.22,
        5e-3,
        "stretch",
    )?;
    close(readout(&frame, "Tendon force")?, 350.0, 1e-9, "force")?;
    close(readout(&frame, "Stiffness")?, 67.1, 0.05, "stiffness")?;
    close(readout(&frame, "Stress")?, 15.2, 0.05, "stress")?;
    close(readout(&frame, "Tangent modulus")?, 0.668, 5e-4, "modulus")?;
    close(readout(&frame, "Stored energy")?, 1.41, 5e-3, "energy")?;
    Ok(())
}

#[test]
fn tendon_lab_agrees_with_checkpoints_closed_forms_and_the_measurement_tables() -> TestResult {
    let (f0, slack) = (350.0, 0.229);
    for percent in [1.0, 2.0, 3.0, 4.0, 6.0] {
        let frame = lab_with("tendon-stretch", &[("start", percent)])?.frame();
        let norm = checkpoint(
            "degroote2016",
            "tendon_force_length",
            "opensim_4.6_strain_0.049",
            1.0 + percent / 100.0,
            None,
        )?;
        close(
            readout(&frame, "Force ÷ muscle's greatest isometric force")?,
            norm,
            1e-9,
            "force at strain",
        )?;
        // Stiffness is the slope of force against length; energy is the area under it.
        let strain = percent / 100.0;
        let h = 1e-6;
        let slope = f0
            * (tendon_force(1.0 + strain + h, 0.049).0 - tendon_force(1.0 + strain - h, 0.049).0)
            / (2.0 * h * slack);
        close(
            readout(&frame, "Stiffness")?,
            1e-3 * slope,
            1e-5,
            "stiffness",
        )?;
        let k = 6.0_f64.ln() / 0.049;
        let area = f0 * slack * 0.2 * (((k * strain).exp() - 1.0) / k - strain);
        close(readout(&frame, "Stored energy")?, area, 1e-9, "energy")?;
    }
    // Every plotted measurement is a value of the transcribed tables.
    let frame = create("tendon-stretch")?.frame();
    let in_percent = |values: Vec<f64>| values.into_iter().map(|v| 100.0 * v).collect::<Vec<_>>();
    let tables = [
        (
            "finger flexor",
            "ward2006",
            in_percent(measured_column(
                "d_ward2006_table1_digital_flexor_tendons.csv",
                "ward2006",
                "tendon_strain_at_p0_frac",
            )?),
        ),
        (
            "tibialis anterior",
            "maganaris1999",
            in_percent(measured_column(
                "d_multi_tendon_properties.csv",
                "maganaris1999",
                "strain_frac",
            )?),
        ),
        (
            "calf",
            "magnusson2001",
            in_percent(measured_column(
                "d_multi_tendon_properties.csv",
                "magnusson2001",
                "strain_frac",
            )?),
        ),
    ];
    for (label, source, table) in tables {
        let plotted = series(&frame, "force-strain", label)?;
        assert_eq!(plotted.kind, SeriesKind::Measured);
        assert_eq!(plotted.source.as_deref(), Some(source));
        assert!(!table.is_empty(), "{source}: no table values");
        for point in &plotted.points {
            assert!(
                table.iter().any(|strain| (strain - point[0]).abs() < 1e-9),
                "{source}: {} % is not in the table",
                point[0]
            );
            close(
                point[1],
                1.0,
                1e-12,
                "measured at the muscle's greatest force",
            )?;
        }
    }
    assert_eq!(
        series(&frame, "force-strain", "finger flexor")?
            .points
            .len(),
        8
    );
    Ok(())
}

// -------------------------------------------------- fibre-tendon-balance

#[test]
fn balance_lab_reproduces_the_worked_example() -> TestResult {
    // The biceps unit held at 357 mm. Relaxed: 9.6 N. Fully active: 336.1 N,
    // fibres 117.0 mm, tendon 240.0 mm.
    let mut lab = create("fibre-tendon-balance")?;
    let relaxed = lab.frame();
    close(
        readout(&relaxed, "Force on the bones")?,
        9.6,
        0.05,
        "relaxed force",
    )?;
    close(
        readout(&relaxed, "Fibre length")?,
        127.2,
        0.05,
        "relaxed fibres",
    )?;
    close(
        readout(&relaxed, "Tendon length")?,
        229.8,
        0.05,
        "relaxed tendon",
    )?;
    lab.advance(10.0)?;
    let active = lab.frame();
    close(readout(&active, "Activation")?, 1.0, 1e-12, "activation")?;
    close(
        readout(&active, "Force on the bones")?,
        336.1,
        0.05,
        "force",
    )?;
    close(readout(&active, "Fibre length")?, 117.0, 0.05, "fibres")?;
    close(readout(&active, "Tendon length")?, 240.0, 0.05, "tendon")?;
    close(readout(&active, "Tendon strain")?, 4.81, 5e-3, "strain")?;
    close(
        readout(&active, "Fibre shortening since relaxed")?,
        10.2,
        0.05,
        "shortening",
    )?;
    close(
        readout(&active, "Force if the tendon could not stretch")?,
        356.4,
        0.05,
        "rigid force",
    )?;
    close(
        readout(&active, "Error of the rigid-tendon shortcut")?,
        6.0,
        0.05,
        "rigid error",
    )?;
    Ok(())
}

#[test]
fn balance_lab_holds_fibre_and_tendon_forces_equal() -> TestResult {
    // At the reported lengths, the tendon curve and the fibre curves of the
    // model definition must give the same force, and the lengths must add up.
    let (f0, l0, slack) = (350.0, 128.0, 229.0);
    for (activation, length, reference) in [
        (0.01, 357.0, 4.9),
        (0.5, 357.0, 4.9),
        (1.0, 357.0, 4.9),
        (1.0, 345.0, 4.9),
        (0.3, 372.0, 4.9),
        (0.8, 360.0, 2.0),
        (1.0, 357.0, 10.0),
    ] {
        let frame = lab_with(
            "fibre-tendon-balance",
            &[
                ("start", activation),
                ("length", length),
                ("reference", reference),
            ],
        )?
        .frame();
        let (fibre, tendon) = (
            readout(&frame, "Fibre length")?,
            readout(&frame, "Tendon length")?,
        );
        close(fibre + tendon, length, 1e-9, "lengths add up")?;
        let norm = fibre / l0;
        let fibre_force =
            f0 * (activation * active_force_length(norm).0 + passive_force_length(norm, 0.6).0);
        let tendon_pull = f0 * tendon_force(tendon / slack, reference / 100.0).0;
        let reported = readout(&frame, "Force on the bones")?;
        close(reported, tendon_pull, 1e-6, "tendon curve")?;
        close(reported, fibre_force, 1e-6, "fibre curves")?;
        // The plotted cursor sits where the two curves cross.
        let balance = frame
            .plots
            .iter()
            .find(|p| p.name == "balance")
            .ok_or("no balance plot")?;
        let cursor = balance.cursor.ok_or("no cursor")?;
        close(cursor[0], tendon, 1e-9, "cursor length")?;
        close(cursor[1], reported, 1e-9, "cursor force")?;
    }
    // A tendon about ten times stiffer than the default behaves almost as a rigid one.
    let stiff = lab_with(
        "fibre-tendon-balance",
        &[("start", 1.0), ("reference", 0.5)],
    )?
    .frame();
    assert!(readout(&stiff, "Error of the rigid-tendon shortcut")? < 0.5);
    let soft = lab_with(
        "fibre-tendon-balance",
        &[("start", 1.0), ("reference", 10.0)],
    )?
    .frame();
    assert!(readout(&soft, "Error of the rigid-tendon shortcut")? > 10.0);
    Ok(())
}
