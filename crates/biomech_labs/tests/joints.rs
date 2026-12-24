//! The labs of the part on real joints. Each lab is checked twice: its
//! readouts must reproduce the worked example of its chapter, and its
//! results must agree with something worked out here without the lab's own
//! code: a closed form, a sum done by hand, the files the arm builder wrote
//! (`models/arm/elbow.json`, `elbow-report.md`), the values the arm's own
//! tests print (`crates/biomech_arm/tests/real_elbow.rs`), or published
//! measurements read from `reference/measurements/`.
//!
//! The last test is of numbers the chapter on the real elbow gives and no
//! lab shows: the muscles' moment arms on the real elbow beside the hinge's.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;
use std::f64::consts::PI;
use std::path::Path;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::real_elbow::{ElbowDefinition, ElbowOptions, Loads, RealElbow, ATLAS_ELBOW_JSON};
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use biomech_labs::view::{Frame, SeriesKind};
use biomech_labs::{create, Lab};
use nalgebra::{DVector, Vector3};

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

/// The points of one plotted series, found by the start of its label.
fn series(frame: &Frame, plot: &str, label: &str) -> Result<Vec<[f64; 2]>, String> {
    frame
        .plots
        .iter()
        .find(|p| p.name == plot)
        .and_then(|p| p.series.iter().find(|s| s.label.starts_with(label)))
        .map(|s| s.points.clone())
        .ok_or_else(|| format!("no series {label} in plot {plot}"))
}

/// The value of a curve at `x`, which must be one of its sample positions.
fn at(curve: &[[f64; 2]], x: f64) -> Result<f64, String> {
    curve
        .iter()
        .find(|point| (point[0] - x).abs() < 1e-9)
        .map(|point| point[1])
        .ok_or_else(|| format!("the curve has no sample at {x}"))
}

fn repository(relative: &str) -> Result<String, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    Ok(std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?)
}

fn model_file(name: &str) -> Result<serde_json::Value, Box<dyn Error>> {
    Ok(serde_json::from_str(&repository(&format!(
        "models/arm/{name}"
    ))?)?)
}

fn number(value: &serde_json::Value) -> Result<f64, String> {
    value
        .as_f64()
        .ok_or_else(|| format!("{value} is not a number"))
}

fn triple(value: &serde_json::Value) -> Result<[f64; 3], String> {
    Ok([number(&value[0])?, number(&value[1])?, number(&value[2])?])
}

/// Value and standard deviation of one row of the real-elbow measurements.
fn published(key: &str) -> Result<(f64, f64), Box<dyn Error>> {
    let table = repository("reference/measurements/j_real_elbow.csv")?;
    let row = table
        .lines()
        .find(|line| line.starts_with(&format!("{key},")))
        .ok_or_else(|| format!("no measurement {key}"))?;
    // The first field is the key and the second, a description, is free of
    // commas in the rows used here; value and spread follow the angle.
    let fields: Vec<&str> = row.split(',').collect();
    Ok((fields[3].parse()?, fields[4].parse().unwrap_or(f64::NAN)))
}

// ------------------------------------------------------------ six freedoms

#[test]
fn six_freedoms_lab_reproduces_the_worked_example() -> TestResult {
    // The wrist lies 25.4 cm from the elbow centre. Tipping the forearm by
    // 2° about an axis through that centre and square to the forearm moves
    // the wrist along a chord of 2 × 25.4 cm × sin 1° = 8.9 mm. (Re-measured
    // in the cleanup pass of 2026-11-19: carpus round 2 seated the hand and
    // moved the wrist centre; 25.26 cm before. Re-pinned in the book pass
    // 2026-11-28: 254.3 to 253.8 mm, joint rounds 15-16's ulna and carpus.)
    let arm = model_file("arm.json")?;
    let landmark = |name: &str| -> Result<[f64; 3], Box<dyn Error>> {
        let marks = arm["landmarks"].as_array().ok_or("no landmarks")?;
        let mark = marks
            .iter()
            .find(|mark| mark["name"] == name)
            .ok_or_else(|| format!("no landmark {name}"))?;
        Ok(triple(&mark["at"])?)
    };
    let (elbow, wrist) = (landmark("elbow_centre")?, landmark("wrist_centre")?);
    let forearm = (0..3)
        .map(|i| (wrist[i] - elbow[i]).powi(2))
        .sum::<f64>()
        .sqrt();
    assert!((forearm - 0.2538).abs() < 1e-4, "forearm {forearm} m");
    let lab = create("six-freedoms")?;
    expect(
        lab.as_ref(),
        "Moved freedom: tip outward (valgus)",
        2.0,
        0.0,
    )?;
    expect(
        lab.as_ref(),
        "Wrist: distance from its resting place",
        2e3 * forearm * 1.0_f64.to_radians().sin(),
        0.01,
    )?;
    // Six numbers place the forearm: a slide moves the wrist by its own length.
    let mut lab = create("six-freedoms")?;
    set_all(lab.as_mut(), &[("valgus", 0.0), ("lateral", 0.5)])?;
    expect(
        lab.as_ref(),
        "Wrist: distance from its resting place",
        0.5,
        1e-9,
    )?;
    Ok(())
}

#[test]
fn bending_is_free_and_the_other_five_freedoms_are_resisted() -> TestResult {
    let mut lab = create("six-freedoms")?;
    let push = "Push of cartilage and ligaments along the moved freedom";
    // In the resting pose nothing pushes along any of the six freedoms: that
    // is what resting means. The tolerance is the solver's, a millinewton.
    lab.set("valgus", 0.0)?;
    for bend in [30.0, 60.0, 90.0, 120.0] {
        lab.set("flexion", bend)?;
        for moved in 1..6 {
            lab.set("moved", f64::from(moved))?;
            let left = readout(&lab.frame(), push)?;
            assert!(
                left.abs() < 2e-3,
                "bend {bend}°, freedom {moved}: {left} left over"
            );
        }
    }
    // The push along a freedom is how fast the stored energy falls as that
    // freedom grows: −ΔU/Δx across one step of the slider either way.
    set_all(lab.as_mut(), &[("flexion", 90.0), ("moved", 3.0)])?;
    let total = |lab: &dyn Lab| -> Result<f64, String> {
        let frame = lab.frame();
        Ok(readout(&frame, "Energy stored in cartilage")?
            + readout(&frame, "Energy stored in ligaments")?)
    };
    lab.set("lateral", 0.35)?;
    let below = total(lab.as_ref())?;
    lab.set("lateral", 0.45)?;
    let above = total(lab.as_ref())?;
    lab.set("lateral", 0.4)?;
    // Millijoules per millimetre are newtons.
    let slope = -(above - below) / 0.1;
    let pushed = readout(&lab.frame(), push)?;
    assert!(pushed < -1.0, "the joint pushes back: {pushed} N");
    assert!(
        (slope - pushed).abs() < 0.03 * pushed.abs(),
        "−ΔU/Δx = {slope} N, push {pushed} N"
    );
    // Bending through the whole range stores far less than sliding the ulna
    // one millimetre towards the shoulder, into the humerus: more than
    // thirty times less since modelling round M-B (2026-11-16), whose
    // cartilage (6 MPa with Poisson's ratio 0.4, kahmann2023) squeezes at
    // 0.55 of the stiffness of the earlier 0.7 MPa and 0.495; it was more
    // than fifty times less before.
    set_all(lab.as_mut(), &[("lateral", 0.0), ("moved", 0.0)])?;
    let bending = series(&lab.frame(), "energy", "cartilage and ligaments together")?;
    let most_bending = bending.iter().map(|p| p[1]).fold(0.0, f64::max);
    lab.set("moved", 2.0)?;
    let sliding = series(&lab.frame(), "energy", "cartilage and ligaments together")?;
    let pressed_in = at(&sliding, 1.0)?;
    assert!(most_bending < 25.0, "bending stores {most_bending} mJ");
    assert!(
        pressed_in > 30.0 * most_bending,
        "{pressed_in} mJ against {most_bending} mJ"
    );
    Ok(())
}

// ----------------------------------------------------------- fitted shapes

/// The straight line through points `[x, y]` by the sums of the chapter:
/// slope and the value where the line crosses x = 0.
fn line_by_sums(points: &[[f64; 2]]) -> (f64, f64) {
    let n = points.len() as f64;
    let (mut sx, mut sxx, mut sy, mut sxy) = (0.0, 0.0, 0.0, 0.0);
    for [x, y] in points {
        sx += x;
        sxx += x * x;
        sy += y;
        sxy += x * y;
    }
    let slope = (n * sxy - sx * sy) / (n * sxx - sx * sx);
    (slope, (sy - slope * sx) / n)
}

#[test]
fn circle_fit_lab_reproduces_the_worked_example() -> TestResult {
    // The four points of the chapter: position along the axis and distance
    // from it, in millimetres.
    let points = [[-8.5, 4.9], [-3.5, 9.7], [3.4, 9.3], [8.5, 4.9]];
    let squared = points.map(|[s, rho]| [s, s * s + rho * rho]);
    let (slope, crossing) = line_by_sums(&squared);
    let centre = 0.5 * slope;
    let radius = (crossing + centre * centre).sqrt();
    // The numbers printed in the chapter.
    assert!((slope + 0.1717).abs() < 5e-5 && (crossing - 99.223).abs() < 5e-4);
    assert!((centre + 0.0858).abs() < 5e-5 && (radius - 9.961).abs() < 5e-4);
    let misfits = points.map(|[s, rho]| (s - centre).hypot(rho) - radius);
    let rms = (misfits.iter().map(|m| m * m).sum::<f64>() / 4.0).sqrt();

    let lab = create("circle-fit")?;
    let lab = lab.as_ref();
    expect(lab, "Points", 4.0, 0.0)?;
    expect(lab, "Line through the points: slope", slope, 1e-9)?;
    expect(
        lab,
        "Line through the points: value where it crosses zero",
        crossing,
        1e-9,
    )?;
    expect(lab, "Fitted centre, along the axis", centre, 1e-9)?;
    expect(lab, "Fitted radius", radius, 1e-9)?;
    expect(lab, "Misfit of the points (root mean square)", rms, 1e-9)?;
    expect(lab, "Largest misfit of a point", misfits[1].abs(), 1e-9)?;
    // The plotted points are the four of the example, as s² + ρ² against s.
    let plotted = series(&lab.frame(), "line", "the points")?;
    assert_eq!(plotted, squared.to_vec());
    Ok(())
}

#[test]
fn a_circle_is_found_from_exact_points_and_a_short_arc_is_a_poor_guide() -> TestResult {
    let mut lab = create("circle-fit")?;
    // Points on the true circle, recorded to a tenth of a millimetre: the
    // fit is within that recording error of the truth.
    set_all(
        lab.as_mut(),
        &[("scatter", 0.0), ("count", 30.0), ("span", 180.0)],
    )?;
    expect(lab.as_ref(), "Fitted radius", 10.0, 0.03)?;
    expect(lab.as_ref(), "Fitted centre, along the axis", 0.0, 0.03)?;
    // With errors of up to 0.3 mm, forty points over a wide arc pin the
    // centre down well. Over a narrow arc on top of the circle every point
    // is about one radius from the axis wherever the centre lies along it,
    // so the radius is still found but the centre is not. Averaged over
    // the four sets of errors, so that no one draw decides.
    let (mut wide, mut narrow, mut narrow_radius) = (0.0, 0.0, 0.0);
    for set in 0..4 {
        set_all(
            lab.as_mut(),
            &[("scatter", 0.3), ("count", 40.0), ("set", f64::from(set))],
        )?;
        lab.set("span", 180.0)?;
        wide += readout(&lab.frame(), "Fitted centre, along the axis")?.abs() / 4.0;
        lab.set("span", 20.0)?;
        let frame = lab.frame();
        narrow += readout(&frame, "Fitted centre, along the axis")?.abs() / 4.0;
        narrow_radius += (readout(&frame, "Fitted radius")? - 10.0).abs() / 4.0;
    }
    assert!(wide < 0.1, "wide arc: centre off by {wide} mm");
    assert!(narrow > 4.0 * wide, "narrow {narrow} mm, wide {wide} mm");
    assert!(
        narrow_radius < 0.1,
        "narrow arc: radius off by {narrow_radius} mm"
    );
    Ok(())
}

#[test]
fn surface_fit_lab_reproduces_the_fit_recorded_in_the_elbow_model() -> TestResult {
    // The chapter's numbers are the lab's defaults, and they are the fit
    // the arm builder recorded in models/arm/elbow.json.
    let elbow = model_file("elbow.json")?;
    let fits = &elbow["fits"];
    let lab = create("joint-surface-fit")?;
    let lab = lab.as_ref();
    expect(lab, "Degree of the profile", 6.0, 0.0)?;
    expect(
        lab,
        "Trochlea: points",
        number(&fits["trochlea_points"])?,
        0.0,
    )?;
    expect(
        lab,
        "Trochlea: misfit of the points (root mean square)",
        1e3 * number(&fits["trochlea_rms"])?,
        1e-5,
    )?;
    expect(
        lab,
        "Capitellum: points",
        number(&fits["capitellum_points"])?,
        0.0,
    )?;
    expect(
        lab,
        "Capitellum: misfit of the points (root mean square)",
        1e3 * number(&fits["capitellum_rms"])?,
        1e-5,
    )?;
    // The model file holds the cartilage surfaces: the bone lies one layer
    // of cartilage inside them (0.96 mm and 1.08 mm, Miyamura et al. 2019).
    let pair = &elbow["humeroulnar"];
    let coefficients: Vec<f64> = pair["profile_coefficients"]
        .as_array()
        .ok_or("no profile")?
        .iter()
        .map(number)
        .collect::<Result<_, _>>()?;
    let radius_at = |u: f64| 1e3 * coefficients.iter().rev().fold(0.0, |sum, c| sum * u + c) - 0.96;
    expect(
        lab,
        "Trochlea: radius at its medial edge",
        radius_at(-1.0),
        1e-4,
    )?;
    expect(
        lab,
        "Trochlea: radius at its lateral edge",
        radius_at(1.0),
        1e-4,
    )?;
    let groove = (0..=400)
        .map(|i| radius_at(-1.0 + f64::from(i) / 200.0))
        .fold(f64::INFINITY, f64::min);
    expect(
        lab,
        "Trochlea: radius at the bottom of the groove",
        groove,
        1e-4,
    )?;
    expect(
        lab,
        "Trochlea: width of the joint surface",
        2e3 * number(&pair["profile_half_width"])?,
        1e-9,
    )?;
    expect(
        lab,
        "Capitellum: radius of the fitted ball",
        1e3 * number(&elbow["humeroradial"]["radius"])? - 1.08,
        1e-4,
    )?;
    // The numbers the chapter prints.
    expect(lab, "Trochlea: radius at its medial edge", 12.6, 0.05)?;
    expect(
        lab,
        "Trochlea: radius at the bottom of the groove",
        7.8,
        0.05,
    )?;
    expect(lab, "Trochlea: radius at its lateral edge", 9.5, 0.05)?;
    expect(lab, "Capitellum: radius of the fitted ball", 10.34, 0.005)?;
    Ok(())
}

#[test]
fn a_higher_degree_fits_the_trochlea_better_and_degree_zero_is_a_cylinder() -> TestResult {
    let mut lab = create("joint-surface-fit")?;
    let misfit = series(&lab.frame(), "misfit", "root-mean-square")?;
    assert_eq!(misfit.len(), 9);
    assert!(misfit
        .windows(2)
        .all(|pair| pair[1][1] <= pair[0][1] + 1e-12));
    // Degree 0 is one radius for the whole surface: the mean distance of
    // the points from the axis, with their spread about it as the misfit.
    let radii: Vec<f64> =
        repository("crates/biomech_labs/assets/joints/humeral_surface_points.csv")?
            .lines()
            .filter_map(|line| line.strip_prefix("trochlea,"))
            .filter_map(|rest| rest.split(',').nth(1)?.parse().ok())
            .collect();
    assert_eq!(radii.len(), 142);
    let mean = radii.iter().sum::<f64>() / radii.len() as f64;
    let spread =
        (radii.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / radii.len() as f64).sqrt();
    lab.set("degree", 0.0)?;
    expect(
        lab.as_ref(),
        "Trochlea: radius at its medial edge",
        mean,
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Trochlea: radius at its lateral edge",
        mean,
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Trochlea: misfit of the points (root mean square)",
        spread,
        1e-9,
    )?;
    // A cylinder misses the surface by well over a millimetre; the degree
    // the model uses, by a quarter of one.
    assert!(spread > 1.5 && at(&misfit, 6.0)? < 0.27);
    Ok(())
}

// ------------------------------------------------------- cartilage contact

/// Stiffness of a thin layer that cannot spread sideways, from Young's
/// modulus and Poisson's ratio.
fn confined(modulus: f64, poisson: f64) -> f64 {
    (1.0 - poisson) * modulus / ((1.0 + poisson) * (1.0 - 2.0 * poisson))
}

#[test]
fn cartilage_contact_lab_reproduces_the_worked_example() -> TestResult {
    // A 10 mm ball pressed 0.2 mm into a 1.87 mm layer with E = 0.7 MPa and
    // ν = 0.495, in millimetres, newtons and megapascals.
    let squeeze = confined(0.7, 0.495);
    let per_overlap = squeeze / 1.87;
    let (radius, overlap) = (10.0, 0.2_f64);
    let lab = create("cartilage-contact")?;
    let lab = lab.as_ref();
    expect(
        lab,
        "Stiffness of the layer against being squeezed",
        squeeze,
        1e-9,
    )?;
    expect(lab, "Pressure per millimetre of overlap", per_overlap, 1e-9)?;
    expect(lab, "Greatest pressure", per_overlap * overlap, 2e-3)?;
    expect(
        lab,
        "Radius of the contact circle",
        (2.0 * radius * overlap).sqrt(),
        5e-3,
    )?;
    expect(lab, "Area in contact", 2.0 * PI * radius * overlap, 0.05)?;
    let force = PI * per_overlap * radius * overlap * overlap;
    expect(lab, "Force from the closed form", force, 1e-9)?;
    expect(lab, "Force from the simulator", force, 2e-3 * force)?;
    expect(lab, "Energy stored", force * overlap / 3.0, 2e-3)?;
    expect(
        lab,
        "Overlap as a share of the layer's thickness",
        100.0 * 0.2 / 1.87,
        1e-9,
    )?;
    // The numbers printed in the chapter.
    assert!((squeeze - 23.65).abs() < 0.005 && (per_overlap - 12.64).abs() < 0.005);
    assert!((force - 15.89).abs() < 0.005 && (force * overlap / 3.0 - 1.059).abs() < 5e-4);
    Ok(())
}

#[test]
fn the_simulators_contact_follows_the_closed_form_and_its_own_energy() -> TestResult {
    let mut lab = create("cartilage-contact")?;
    for (radius, thickness, modulus, overlap) in [
        (10.0, 1.87, 0.7, 0.05),
        (10.0, 1.87, 0.7, 0.4),
        (5.0, 3.0, 2.0, 0.3),
        (20.0, 1.6, 0.3, 0.12),
    ] {
        set_all(
            lab.as_mut(),
            &[
                ("radius", radius),
                ("thickness", thickness),
                ("modulus", modulus),
                ("overlap", overlap),
            ],
        )?;
        let frame = lab.frame();
        // π k R δ², with k the pressure per unit of overlap.
        let exact = PI * confined(modulus, 0.495) / thickness * radius * overlap * overlap;
        let found = readout(&frame, "Force from the simulator")?;
        assert!(
            (found - exact).abs() < 3e-3 * exact,
            "R {radius}, δ {overlap}: {found} N against {exact} N"
        );
        // The force is the rate at which the stored energy rises.
        let slope = readout(&frame, "Rise of the energy per unit of overlap")?;
        assert!(
            (slope - found).abs() < 2e-3 * found,
            "{slope} against {found}"
        );
        // The plotted curves agree along their whole length.
        let (model, closed) = (
            series(&frame, "force", "simulator")?,
            series(&frame, "force", "closed form")?,
        );
        for (a, b) in model.iter().zip(&closed).skip(5) {
            assert!((a[1] - b[1]).abs() < 5e-3 * b[1], "at {} mm", a[0]);
        }
    }
    // Lifted clear, the layer pushes with nothing.
    lab.set("overlap", 0.0)?;
    expect(lab.as_ref(), "Force from the simulator", 0.0, 1e-12)?;
    expect(lab.as_ref(), "Energy stored", 0.0, 1e-12)?;
    Ok(())
}

// ----------------------------------------------------------------- bundles

/// Strain of each bundle at 0°, 20°, … 140° of bending as the arm builder
/// reports it, in per cent, by the bundle's name in the model.
fn reported_strains(name: &str) -> Result<Vec<f64>, Box<dyn Error>> {
    let report = repository("models/arm/elbow-report.md")?;
    let line = report
        .lines()
        .find(|line| line.starts_with(&format!("- **{name}**")))
        .ok_or_else(|| format!("the report has no bundle {name}"))?;
    let listed = line
        .split("fitted axis:")
        .nth(1)
        .ok_or("the report lists no strains")?;
    Ok(listed
        .split(';')
        .filter_map(|entry| entry.split('°').nth(1))
        .filter_map(|text| text.trim().trim_end_matches('%').parse().ok())
        .collect())
}

#[test]
fn ligament_bundles_lab_reproduces_the_worked_example() -> TestResult {
    // The anterior band at 90°: 21.76 mm between its attachments, slack at
    // 20.40 mm, stiffness 21.35 N/mm, toe strain 0.03. Re-pinned in the
    // book pass 2026-11-28: the slack length 20.402 → 20.400 mm (joint
    // round 15's seated ulna), so the strain 6.23 → 6.24 % and the tension
    // 23.8 → 23.9 N. Re-pinned in elbow ligament round LG1 (2026-11-29; the
    // model's own values): the band's origin 1.20 mm from the disc's centre
    // on the pooled 25.0 mm² (1.36 mm on 32.3 mm²) and its stiffness half of
    // reynolds2024's derived 42.7 N/mm (36.15 before): 21.673 → 21.761 mm,
    // 20.400 → 20.403 mm, 6.24 → 6.66 %, 23.9 → 15.9 N.
    let (length, slack, stiffness, toe): (f64, f64, f64, f64) = (21.761, 20.403, 21.35, 0.03);
    let strain = (length - slack) / slack;
    // Beyond twice the toe strain the law is its straight part.
    assert!(strain > 2.0 * toe);
    let tension = stiffness * slack * (strain - toe);
    let lab = create("ligament-bundles")?;
    let lab = lab.as_ref();
    expect(lab, "Bend of the elbow", 90.0, 0.0)?;
    expect(
        lab,
        "Distance between the attachments of the anterior band",
        length,
        1e-3,
    )?;
    expect(lab, "Its slack length", slack, 1e-3)?;
    expect(lab, "Strain", 100.0 * strain, 0.01)?;
    expect(lab, "Tension", tension, 0.05)?;
    expect(
        lab,
        "Strain if the slack length were 0.5 mm shorter",
        100.0 * (length - slack + 0.5) / (slack - 0.5),
        0.01,
    )?;
    expect(
        lab,
        "Strain if the slack length were 0.5 mm longer",
        100.0 * (length - slack - 0.5) / (slack + 0.5),
        0.01,
    )?;
    // The numbers printed in the chapter.
    assert!((100.0 * strain - 6.66).abs() < 0.01 && (tension - 15.9).abs() < 0.1);
    Ok(())
}

#[test]
fn bundle_strains_match_the_builders_report_and_measured_lengths() -> TestResult {
    let mut lab = create("ligament-bundles")?;
    let frame = lab.frame();
    for (model_name, shown) in [
        ("mcl_anterior_bundle_anterior_band", "anterior band"),
        ("mcl_anterior_bundle_posterior_band", "posterior band"),
        ("mcl_posterior_bundle", "posterior bundle"),
        ("lcl_radial", "radial collateral"),
        ("lcl_lateral_ulnar", "lateral ulnar collateral"),
    ] {
        let reported = reported_strains(model_name)?;
        assert_eq!(reported.len(), 8, "{model_name}");
        let curve = series(&frame, "strain", shown)?;
        for (step, expected) in reported.iter().enumerate() {
            let found = at(&curve, 20.0 * step as f64)?;
            // The report prints one decimal.
            assert!(
                (found - expected).abs() < 0.06,
                "{shown} at {}°: {found} %, reported {expected} %",
                20 * step
            );
        }
    }
    // Camp et al. 2018, Table 3 (ten elbows): the anterior bundle between
    // the middles of its attachments, and the posterior bundle. The model's
    // two bands of the anterior bundle start either side of the middle of
    // its origin, so their mean is compared. The attachments were placed to
    // match these lengths, so this checks the placement, not the anatomy.
    let anterior = [20.3, 21.3, 22.3, 22.6];
    let (front, rear) = (
        series(&frame, "length", "anterior band")?,
        series(&frame, "length", "the other band")?,
    );
    let measured = series(&frame, "length", "anterior bundle, middle")?;
    for (index, expected) in anterior.iter().enumerate() {
        let bend = 30.0 * index as f64;
        assert_eq!(measured[index], [bend, *expected]);
        let mean = 0.5 * (at(&front, bend)? + at(&rear, bend)?);
        assert!(
            (mean - expected).abs() < 0.4,
            "anterior bundle at {bend}°: {mean} mm, measured {expected} mm"
        );
    }
    lab.set("bundle", 2.0)?;
    let frame = lab.frame();
    let posterior = series(&frame, "length", "posterior bundle: distance")?;
    for (index, expected) in [16.4, 15.5, 15.0, 16.0].iter().enumerate() {
        let found = at(&posterior, 30.0 * index as f64)?;
        assert!(
            (found - expected).abs() < 0.3,
            "{found} mm against {expected} mm"
        );
    }
    // Every published value plotted names its source.
    for plot in &frame.plots {
        for shown in &plot.series {
            assert_eq!(shown.kind == SeriesKind::Measured, shown.source.is_some());
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ Newton

#[test]
fn newton_lab_reproduces_the_worked_example() -> TestResult {
    // A load of 16 N on the ball of the contact chapter. The layer pushes
    // back with c δ², c = π k R, so one Newton step from δ is
    // δ + (16 − c δ²) / (2 c δ).
    let c = PI * confined(0.7, 0.495) / 1.87 * 10.0;
    assert!((c - 397.2).abs() < 0.05, "c = {c} N/mm²");
    let mut overlap: f64 = 0.5;
    let mut lab = create("newton-balance")?;
    for step in 0..5 {
        let push = c * overlap * overlap;
        let stride = (16.0 - push) / (2.0 * c * overlap);
        let frame = lab.frame();
        assert_eq!(readout(&frame, "Newton steps taken")?, f64::from(step));
        // The lab takes its forces and stiffness from the simulator's
        // contact element, which follows the closed form to a part in a
        // thousand.
        assert!((readout(&frame, "Overlap")? - overlap).abs() < 5e-4);
        assert!((readout(&frame, "Push of the layer")? - push).abs() < 2e-3 * push + 1e-3);
        assert!(
            (readout(&frame, "Stiffness of the layer here")? - 2.0 * c * overlap).abs() < 3e-3 * c
        );
        assert!((readout(&frame, "Step to take next")? - stride).abs() < 5e-4);
        overlap += stride;
        lab.advance(1.0)?;
    }
    // The numbers printed in the chapter: 0.5, 0.290, 0.214, 0.201, 0.2007.
    assert!(
        (overlap - 0.2007).abs() < 5e-5,
        "after five steps {overlap} mm"
    );
    let balance = (16.0 / c).sqrt();
    expect(
        lab.as_ref(),
        "Overlap at balance: closed form",
        balance,
        1e-9,
    )?;
    Ok(())
}

#[test]
fn newton_finds_the_balance_and_needs_stiffness_where_there_is_none() -> TestResult {
    let mut lab = create("newton-balance")?;
    let c = PI * confined(0.7, 0.495) / 1.87 * 10.0;
    let end = |lab: &mut dyn Lab| -> Result<Frame, Box<dyn Error>> {
        lab.advance(100.0)?;
        Ok(lab.frame())
    };
    for load in [4.0, 16.0, 50.0] {
        lab.set("load", load)?;
        let frame = end(lab.as_mut())?;
        let balance = (load / c).sqrt();
        // Newton's steps, the closed form and the simulator's own search agree.
        assert!((readout(&frame, "Overlap")? - balance).abs() < 2e-3 * balance);
        assert!(
            (readout(&frame, "Overlap at balance: the simulator's own search")? - balance).abs()
                < 2e-3 * balance
        );
        assert!(readout(&frame, "Out of balance: load minus the layer's push")?.abs() < 2e-4);
        assert!(
            frame.notice.starts_with("Balance after"),
            "{}",
            frame.notice
        );
    }
    // Started clear of the layer there is no stiffness and no step.
    set_all(lab.as_mut(), &[("load", 16.0), ("start", -0.1)])?;
    let frame = end(lab.as_mut())?;
    assert_eq!(readout(&frame, "Newton steps taken")?, 0.0);
    assert_eq!(readout(&frame, "Stiffness of the layer here")?, 0.0);
    assert!(
        frame.notice.contains("stiffness is zero"),
        "{}",
        frame.notice
    );
    // Added stiffness gets it moving, and it arrives at the same balance.
    lab.set("added", 200.0)?;
    let frame = end(lab.as_mut())?;
    let balance = (16.0_f64 / c).sqrt();
    assert!((readout(&frame, "Overlap")? - balance).abs() < 2e-3 * balance);
    let steps = readout(&frame, "Steps needed in all")?;
    assert!(steps > 6.0, "{steps} steps with added stiffness");
    // Started where the ball barely touches, the plain step is far too long.
    set_all(lab.as_mut(), &[("added", 0.0), ("start", 0.01)])?;
    let frame = end(lab.as_mut())?;
    assert!(
        frame.notice.contains("half-way through the layer"),
        "{}",
        frame.notice
    );
    // 16 N over a stiffness of 2 c × 0.01 mm is about two millimetres.
    let stride = readout(&frame, "Step to take next")?;
    assert!(
        (stride - 16.0 / (2.0 * c * 0.01)).abs() < 0.3,
        "step {stride} mm"
    );
    Ok(())
}

// ----------------------------------------------------------- joint balance

#[test]
fn joint_balance_lab_reproduces_the_worked_example() -> TestResult {
    // 2 N·m of valgus on the intact elbow at 60°. The search starts with the
    // whole moment out of balance, 2 N·m over the solver's step of 0.05 rad.
    let mut lab = create("joint-balance")?;
    expect(
        lab.as_ref(),
        "Out of balance: largest force times its step",
        2.0 * 0.05 * 1e3,
        1e-6,
    )?;
    expect(
        lab.as_ref(),
        "Opening from rest (valgus is positive)",
        0.0,
        0.0,
    )?;
    lab.advance(100.0)?;
    let frame = lab.frame();
    assert!(
        // 8 steps before elbow ligament round LG1 (the softer anterior
        // bundle takes two more).
        frame.notice.starts_with("Balance after 10 steps"),
        "{}",
        frame.notice
    );
    // The opening the arm's own test prints for this case (real_elbow.rs):
    // 3.09° since elbow ligament round LG1 (2.45° since the book pass of
    // 2026-11-28, 2.46° before).
    assert!((readout(&frame, "Opening from rest (valgus is positive)")? - 3.09).abs() < 0.005);
    assert!(readout(&frame, "Out of balance: largest force times its step")? <= 1e-6);
    // The couple that balances the moment: the anterior bundle pulls on the
    // medial side and the radius presses on the capitellum 47.7 mm away
    // (the band's origin lies 32.8 mm medial of the elbow centre in the
    // builder's report, the capitellum's centre 14.9 mm lateral of it).
    // Since elbow ligament round LG1 the softer bundle's posterior band
    // takes a share too (1.8 N beside the anterior band's 38.1 N), so the
    // two bands are summed; the anterior band alone carried 40.2 N before.
    let tension =
        readout(&frame, "Tension: anterior band")? + readout(&frame, "Tension: posterior band")?;
    assert!((tension - 2.0 / 0.0477).abs() < 3.0, "tension {tension} N");
    let radial = readout(&frame, "Push through cartilage: radius on humerus")?;
    assert!(radial > tension, "radius pushes {radial} N");
    // The lateral ligaments are slack: the joint has opened on the medial
    // side and closed on the lateral.
    assert_eq!(readout(&frame, "Tension: radial collateral")?, 0.0);
    assert_eq!(readout(&frame, "Tension: lateral ulnar collateral")?, 0.0);
    Ok(())
}

#[test]
fn opening_under_a_moment_matches_the_arm_tests_and_lies_near_measurement() -> TestResult {
    let mut lab = create("joint-balance")?;
    let opened = |lab: &mut dyn Lab| -> Result<(f64, String), Box<dyn Error>> {
        lab.advance(500.0)?;
        let frame = lab.frame();
        Ok((
            readout(&frame, "Opening from rest (valgus is positive)").unwrap_or(f64::NAN),
            frame.notice,
        ))
    };
    // Intact valgus and varus opening, and the opening with the anterior
    // bundle cut, as crates/biomech_arm/tests/real_elbow.rs prints them.
    for (bend, valgus, varus, cut) in [
        // Re-pinned in elbow ligament round LG1 (2026-11-29; the softer
        // anterior bundle): from 2.67, -3.79° at 30°, 2.45, -3.61° at 60°,
        // 2.27, -3.25° at 90° and 1.75, -2.95° at 120° (the cut joint does
        // not move: it has no anterior bundle).
        // Re-pinned in the book pass 2026-11-28 (joint rounds 13-16's ulna
        // and carpus): from 2.68, -3.80 and 29.47° at 30°, 2.46 and 12.93°
        // at 60°, 2.28° at 90° and 1.74, -2.96 and 4.15° at 120°.
        // Joint round 6: the large-strain cartilage law (bei2004) moved the
        // varus openings from -3.86, -3.69, -3.30 and -2.99° and the cut
        // joint from 29.31, 13.47, 8.53 and 4.29° (joint round 5's ramp had
        // moved 29.23° to 29.31°); the intact valgus at 120° from 1.75°.
        (30.0, 3.52, -3.82, 29.55),
        (60.0, 3.09, -3.68, 12.94),
        (90.0, 2.69, -3.33, 8.23),
        (120.0, 1.99, -3.07, 4.14),
    ] {
        set_all(
            lab.as_mut(),
            &[("flexion", bend), ("cut", 0.0), ("moment", 2.0)],
        )?;
        let (found, _) = opened(lab.as_mut())?;
        assert!((found - valgus).abs() < 0.01, "{bend}°: valgus {found}°");
        // Liu et al. 2022, Table 2: eight intact elbows under 2 N·m. The
        // gap between the model's joint surfaces was chosen with this
        // measurement in view, so the agreement is a calibration.
        let (measured, sd) = published(&format!("valgus_intact_{bend:.0}"))?;
        assert!(
            (found - measured).abs() <= 2.0 * sd,
            "{bend}°: {found}° against {measured}° (SD {sd})"
        );
        let marked = series(&lab.frame(), "opening", "measured")?;
        assert_eq!(marked[1], [marked[1][0], measured]);
        lab.set("moment", -2.0)?;
        let (found, _) = opened(lab.as_mut())?;
        assert!((found - varus).abs() < 0.01, "{bend}°: varus {found}°");
        set_all(lab.as_mut(), &[("moment", 2.0), ("cut", 1.0)])?;
        let (found, notice) = opened(lab.as_mut())?;
        assert!((found - cut).abs() < 0.02, "{bend}°: cut {found}°");
        assert!(notice.starts_with("Balance after"), "{notice}");
    }
    // With a whole collateral ligament cut nothing holds the joint against
    // the moment that opens that side.
    for (cut, moment) in [(2.0, 2.0), (3.0, -2.0)] {
        set_all(
            lab.as_mut(),
            &[("flexion", 60.0), ("cut", cut), ("moment", moment)],
        )?;
        let (_, notice) = opened(lab.as_mut())?;
        assert!(notice.starts_with("No balance exists"), "{notice}");
    }
    // The gap between the surfaces sets how far the intact joint opens
    // (1.37, 2.21 and 2.81° before elbow ligament round LG1; 1.38 and 2.82°
    // before the book pass of 2026-11-28; 1.39 and 2.22° before joint
    // round 6's large-strain law).
    for (gap, valgus) in [(1.0, 1.99), (2.0, 2.84), (3.0, 3.49)] {
        set_all(
            lab.as_mut(),
            &[
                ("cut", 0.0),
                ("moment", 2.0),
                ("flexion", 60.0),
                ("gap", gap),
            ],
        )?;
        let (found, _) = opened(lab.as_mut())?;
        assert!((found - valgus).abs() < 0.01, "gap choice {gap}: {found}°");
    }
    Ok(())
}

#[test]
fn valgus_stiffness_of_the_joint_lies_within_the_measured_spread() -> TestResult {
    // The intact elbow at 90° under 1 to 4 N·m of valgus.
    let mut lab = create("joint-balance")?;
    let mut opening = Vec::new();
    for moment in [1.0, 2.0, 3.0, 4.0] {
        set_all(lab.as_mut(), &[("flexion", 90.0), ("moment", moment)])?;
        lab.advance(500.0)?;
        opening.push(readout(
            &lab.frame(),
            "Opening from rest (valgus is positive)",
        )?);
    }
    // The values printed in the chapter (1.76, 2.27, 2.75 and 3.17° before
    // elbow ligament round LG1; 2.28, 2.76 and 3.18° before the book pass
    // of 2026-11-28; 3.19° at 4 N·m before joint round 6's large-strain
    // law).
    for (found, printed) in opening.iter().zip([1.92, 2.69, 3.34, 3.95]) {
        assert!(
            (found - printed).abs() < 0.006,
            "{found}° against {printed}°"
        );
    }
    // The first 2 N·m take up the joint's play and the toe of the ligament:
    // 0.74 N·m per degree (0.88 before elbow ligament round LG1), beside toe
    // stiffnesses of 0.83 (SD 0.38) and 0.81
    // (SD 0.30) N·m per degree in two groups of eight elbows (Huffman et
    // al. 2023, Table 1).
    let soft = 2.0 / opening[1];
    assert!(
        (soft - 0.83).abs() < 0.38 && (soft - 0.81).abs() < 0.30,
        "{soft}"
    );
    // From 2 to 4 N·m the joint is stiffer: 1.59 N·m per degree since elbow
    // ligament round LG1's softer anterior bundle (2.21 before; 2.19 before
    // joint round 6's large-strain law), beside 2.29 (SD 0.57) and 2.16
    // (SD 0.88) N·m per degree in two groups of ten elbows turned between
    // 0° and 5° of valgus (Roth et al. 2021, Table 1). Since LG1 it is
    // outside the first group's SD (-1.23 SD) and inside the second's: the
    // measured check is asserted last, after the model's own pins, so that
    // its failure does not hide them.
    let stiff = 2.0 / (opening[3] - opening[1]);
    let within_roth = (stiff - 2.29).abs() < 0.57 && (stiff - 2.16).abs() < 0.88;
    assert!((stiff - 1.59).abs() < 0.05, "{stiff}");
    // The gap between the joint surfaces was chosen with the measured
    // laxity in view. It sets the soft first slope (the play of the joint)
    // and leaves the slope beyond 2 N·m alone, so only the second is a
    // check that the choice of gap did not decide.
    // 1.72, 0.99 and 0.76 before elbow ligament round LG1; 1.71 and 0.98
    // before the book pass of 2026-11-28.
    for (gap, soft_slope) in [(1.0, 1.29), (2.0, 0.82), (3.0, 0.65)] {
        let mut opened = Vec::new();
        for moment in [2.0, 4.0] {
            set_all(
                lab.as_mut(),
                &[("gap", gap), ("flexion", 90.0), ("moment", moment)],
            )?;
            lab.advance(500.0)?;
            opened.push(readout(
                &lab.frame(),
                "Opening from rest (valgus is positive)",
            )?);
        }
        assert!(
            (2.0 / opened[0] - soft_slope).abs() < 0.01,
            "gap choice {gap}: {}",
            2.0 / opened[0]
        );
        let beyond = 2.0 / (opened[1] - opened[0]);
        assert!((beyond - stiff).abs() < 0.03, "gap choice {gap}: {beyond}");
    }
    assert!(
        within_roth,
        "{stiff} N·m/° against roth2021's 2.29 (SD 0.57) and 2.16 (SD 0.88)"
    );
    Ok(())
}

// -------------------------------------------------------------- real elbow

#[test]
fn real_elbow_lab_reproduces_the_worked_example() -> TestResult {
    // The stage's first check: 2 N·m of valgus at 60° of bending. The
    // values are those of the arm's own tests (real_elbow.rs): opening
    // 3.09°, and bundle strains of +11.8, +2.1, −7.1, −3.9 and −1.5 %.
    // Re-pinned in elbow ligament round LG1 (2026-11-29; the model's own
    // values, the anterior bundle at reynolds2024's derived 42.7 N/mm):
    // 2.45°, 8.45, -0.56, -8.91, -3.44 and -1.13 % before (and in the book
    // pass 2026-11-28: 2.46°, 8.47, -0.53, -8.86 and -3.43 % before joint
    // rounds 13-16 moved the ulna and the carpus).
    let lab = create("real-elbow")?;
    let lab = lab.as_ref();
    expect(lab, "Bend of the elbow", 60.0, 0.0)?;
    expect(
        lab,
        "Tip of the forearm from where it rests unloaded (valgus is positive)",
        3.09,
        0.005,
    )?;
    for (bundle, strain) in [
        ("anterior band", 11.75),
        ("posterior band", 2.08),
        ("posterior bundle", -7.10),
        ("radial collateral", -3.92),
        ("lateral ulnar collateral", -1.46),
    ] {
        expect(lab, &format!("Strain: {bundle}"), strain, 0.01)?;
    }
    // 11.75 % is 143 % of the pooled 8.2 % at which the anterior bundle
    // failed (97 % of 8.7 % before LG1): the lab says so.
    expect(
        lab,
        "Largest strain of a medial bundle, as a share of the strain at failure",
        143.3,
        0.5,
    )?;
    Ok(())
}

#[test]
fn the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured() -> TestResult {
    let mut lab = create("real-elbow")?;
    // Valgus opening against the measurement at the four measured angles.
    let frame = lab.frame();
    let model = series(&frame, "opening", "this joint")?;
    let measured = series(&frame, "opening", "measured")?;
    assert_eq!(measured.len(), 4);
    for point in &measured {
        let (mean, sd) = published(&format!("valgus_intact_{:.0}", point[0]))?;
        assert_eq!(point[1], mean);
        let found = at(&model, point[0])?;
        assert!((found - mean).abs() <= 2.0 * sd, "{}°: {found}°", point[0]);
    }
    // The model opens less than the measured mean up to 90° and its opening
    // falls with the bend, as the measured one does.
    assert!(at(&model, 30.0)? < 4.76 && at(&model, 30.0)? > at(&model, 120.0)?);

    // 134 N along the forearm: the joint surfaces carry at least that at
    // every bend (they also carry what the ligaments pull with), and the
    // radius carries most of it, as in a forearm tilted towards valgus.
    lab.set("load", 3.0)?;
    let frame = lab.frame();
    let total = series(&frame, "force", "both pairs")?;
    assert_eq!(total.len(), 14);
    let least = total.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
    // The least joint force the arm's test prints for this load is 150.0 N
    // (re-pinned in the book pass 2026-11-28 after joint rounds 13-16 moved
    // the wrist; 156.1 N in the cleanup pass of 2026-11-19, 147.1 N before
    // carpus round 2).
    assert!(
        least >= 134.0 && (least - 150.0).abs() < 0.5,
        "least {least} N"
    );
    let (ulnar, radial) = (
        series(&frame, "force", "ulna on humerus")?,
        series(&frame, "force", "radius on humerus")?,
    );
    assert!(radial.iter().zip(&ulnar).all(|(r, u)| r[1] > u[1]));

    // Holding 2 kg still: the joint carries many times the weight. At 110°
    // it is the 225 N at which the curl of the arm's test ends (218 N before
    // round P17's 85 mm medial head of triceps). The chapter
    // also reads the lab at 60° and at 25°, about the bend at which the
    // joint force of that curl is greatest. Since modelling round M-A of the
    // arm's muscles (before: 212.8, 243.6 and 254.6 N; the chapter is to
    // follow). Since tissue round 14 set the elbow muscles at their
    // measured shares (225.2, 280.2 and 304.0 N before): brachialis, now
    // the strongest flexor, pulls close to the joint with a short lever.
    // Re-measured in the cleanup pass of 2026-11-19, after carpus round 2,
    // the muscle refit and the lead's rulings (268.6, 327.8 and 340.2 N
    // before). Re-pinned in the book pass 2026-11-28, after joint rounds
    // 13-16 (the ulna and carpus) and the forearm share round (282.8, 349.7
    // and 341.4 N before; 261.7, 324.6 and 319.6 N before R26a's forearm
    // fibre lengths, merged later the same day).
    let weight = 2.0 * 9.80665;
    // 261.4, 322.7 and 318.3 N before R26b's pronator teres; 261.2, 321.3
    // and 316.0 N before carpus round 4 held ECU in its groove on the ulnar
    // head (re-pinned by integration lane I1, 2026-11-28).
    // Re-pinned in Q1 (2026-11-29) after passive round M1 (the relaxed
    // muscles on the measured passive curve): 261.3, 322.7 and 317.1 N
    // before. At 110° it is the 169 N at which the arm's curl now ends.
    // Re-pinned in elbow ligament round LG1 (2026-11-29; the softer anterior
    // bundle): 169.8, 259.7 and 234.4 N before.
    // Re-pinned in quotes lane Q2 (2026-11-30) on the merged model after
    // own-mesh stage 4b's measured elbow attachments (the model's own
    // values; the test already failed on its first number, 168 against 169
    // N, on the base before stage 4b): 168.6, 258.7 and 234.4 N before. The
    // extensors that now straighten the elbow from `bernholt2020`'s origins
    // and the triceps's larger levers are antagonists the flexors pull
    // against, so the joint carries more at 60° and 25°.
    // Re-pinned in elbow round E2 (2026-11-30; ECRB's line from the
    // proximal point of its measured footprint; the model's own value):
    // 168.0 N at 110° before (167.06 now; 270.62 and 248.47 N at 60° and
    // 25°, and 151.9 to 292.7 N over the bends, within the pins below).
    // Re-pinned in elbow round E4 (2026-11-30; the triceps wrapping the
    // olecranon on the ulna; the model's own value): 167.1 N at 110°
    // before (166.26 now), and 248.4 N at 25° (250.96 now).
    // Re-pinned for issue I54 (2026-12-23; the biceps's long head over the
    // humeral head, its tendon and the short head's set with the shoulder
    // blade turning; the model's own value): 166.3 N at 110°, 270.6 N at
    // 60° and 251.0 N at 25° before.
    for (bend, force) in [(110.0, 166.8), (60.0, 275.0), (25.0, 248.7)] {
        set_all(lab.as_mut(), &[("load", 5.0), ("flexion", bend)])?;
        let held = readout(&lab.frame(), "Push through cartilage: both together")?;
        println!("holding at {bend}°: {held:.2} N (quoted {force})");
        assert!((held - force).abs() < 1.5, "holding at {bend}°: {held} N");
        // As the chapter prints it, to the newton.
        assert_eq!(
            format!("{held:.0}"),
            format!("{force:.0}"),
            "at {bend}°: {held} N"
        );
    }
    // From 10° to 140° the force stays between 249 N and 387 N: more than
    // twelve and less than twenty times the weight (re-pinned in the book
    // pass 2026-11-28; 257 N, 371 N, thirteen and nineteen times in the
    // cleanup pass of 2026-11-19; 251 N, 351 N, twelve and eighteen times
    // before carpus round 2 and the muscle refit; 220 N, 305 N, ten
    // and sixteen times before tissue round 14; 207 N, 256 N and thirteen
    // times before modelling round M-A; 212 N and 303 N before round P17).
    let curve = series(&lab.frame(), "force", "both pairs")?;
    let (least, most) = curve
        .iter()
        .fold((f64::INFINITY, 0.0_f64), |(low, high), p| {
            (low.min(p[1]), high.max(p[1]))
        });
    let angle_of = |value: f64| curve.iter().find(|p| p[1] == value).map(|p| p[0]);
    println!(
        "holding: least {least:.2} N at {:?}°, most {most:.2} N at {:?}°",
        angle_of(least),
        angle_of(most)
    );
    assert!(
        // 248.6 and 386.5 N before R26a.
        // 246.8 and 389.9 N before R26b.
        // 246.7 and 363.9 N, more than twelve and less than twenty times
        // the weight, before passive round M1 (re-pinned in Q1, 2026-11-29);
        // the least is now at 140°, the most at 40°.
        // 144.6 and 272.9 N before elbow ligament round LG1; the least is
        // now at 130° (143.7 N; 143.9 N at 140°), the most at 40°.
        // 143.7 and 272.6 N before own-mesh stage 4b (re-pinned in quotes
        // lane Q2, 2026-11-30); the least is still at 130°, the most at 40°.
        // 153.1 and 292.4 N before elbow round E4 (the triceps wrapping the
        // olecranon on the ulna; re-pinned, model-own); the least is now at
        // 140°, the most at 40°.
        (least - 142.8).abs() < 1.5 && (most - 294.9).abs() < 1.5,
        "holding: {least} N to {most} N"
    );
    // Seven to fourteen times the weight until own-mesh stage 4b; seven to
    // fifteen since (7.8 and 14.9; a comparison of the model with itself,
    // re-pinned in quotes lane Q2). Elbow round E4: 7.3 and 15.03 times
    // (the same comparison of the model with itself, re-pinned).
    assert!(least > 7.0 * weight && most < 15.5 * weight);
    // With the muscles holding the weight the posterior bundle reaches 8.6 %
    // (re-measured in the cleanup pass of 2026-11-19; 8.5 % before carpus
    // round 2 and the muscle refit, 8.3 % before tissue round 14)
    // at 140° of bend. Until elbow ligament round LG1 that was short of the
    // 8.7 % at which the anterior bundle failed, and the lab said nothing;
    // against the pooled 8.2 % (paletta2006 via looney2026 with
    // jordan2021thesis) it is beyond, at 139° too. These comparisons with
    // the measured failure strain are collected and asserted last, so that
    // they do not hide the rest. Before modelling round M-A of the arm's
    // muscles it read 8.9 % there.
    let failure = 8.2;
    let mut beyond_failure = Vec::new();
    lab.set("flexion", 140.0)?;
    let frame = lab.frame();
    let strained = readout(&frame, "Strain: posterior bundle")?;
    assert!(
        // 8.54 since the book pass of 2026-11-28 (8.30 before it; 8.51
        // before the cleanup pass).
        // 8.49 since R26a (8.54 before).
        // 8.59 since passive round M1 (re-pinned in Q1, 2026-11-29).
        // 9.07 since own-mesh stage 4b's measured elbow attachments (the
        // model's own value, re-pinned in quotes lane Q2, 2026-11-30).
        (strained - 9.07).abs() < 0.05,
        "holding at 140°: {strained} %"
    );
    if !(strained < failure && frame.notice.is_empty()) {
        beyond_failure.push(format!(
            "holding at 140°: {strained:.2} % ({})",
            frame.notice
        ));
    }
    lab.set("flexion", 139.0)?;
    let frame = lab.frame();
    let strained = readout(&frame, "Strain: posterior bundle")?;
    if !(strained < failure && frame.notice.is_empty()) {
        beyond_failure.push(format!("holding at 139°: {strained:.2} %"));
    }

    // A varus moment near full bend strains the posterior bundle beyond the
    // strain at which the anterior bundle failed, and the lab says so.
    set_all(lab.as_mut(), &[("load", 1.0), ("flexion", 140.0)])?;
    let frame = lab.frame();
    assert!(readout(&frame, "Strain: posterior bundle")? > failure);
    assert!(
        frame.notice.contains("beyond the strain"),
        "{}",
        frame.notice
    );
    lab.set("flexion", 130.0)?;
    let strained = readout(&lab.frame(), "Strain: posterior bundle")?;
    if strained >= failure {
        beyond_failure.push(format!("varus at 130°: {strained:.2} %"));
    }

    // With the anterior bundle cut the joint opens far more than measured:
    // 29.5° at 30° against a measured gain of a few degrees (29.2° before
    // joint round 5's curvature ramp, 29.3° before joint round 6's
    // large-strain law).
    set_all(
        lab.as_mut(),
        &[("load", 0.0), ("cut", 1.0), ("flexion", 30.0)],
    )?;
    let frame = lab.frame();
    let cut = readout(
        &frame,
        "Tip of the forearm from where it rests unloaded (valgus is positive)",
    )?;
    // 29.55° since the book pass of 2026-11-28 (29.47° before).
    assert!((cut - 29.55).abs() < 0.05, "cut at 30°: {cut}°");
    // There the model is far outside what it is good for, and says so
    // (joint round J22: the notice names the pressure law's own bound, not
    // "a quarter", since the bound depends on the law).
    assert!(
        frame.notice.contains("beyond the strain")
            && frame.notice.contains("further than its pressure law")
    );
    let intact = series(&frame, "opening", "with every ligament intact")?;
    // 2.68° before elbow ligament round LG1.
    assert!((at(&intact, 30.0)? - 3.52).abs() < 0.01);
    assert!(
        beyond_failure.is_empty(),
        "the posterior bundle against the pooled failure strain {failure} %: {}",
        beyond_failure.join("; ")
    );
    Ok(())
}

#[test]
fn the_real_elbow_holds_2_kg_at_every_degree_of_its_bend_both_ways() -> TestResult {
    // Holding 2 kg the joint balances at every bend from 140° down to 10°
    // and back, one degree at a time, each search started from the bend
    // before. From 140° to 139° the first search stalls where a point of
    // the notch crosses the lateral crest of the trochlea's profile, and
    // the lab searches again from the joint resting at 139° (round P20).
    let mut lab = create("real-elbow")?;
    set_all(lab.as_mut(), &[("load", 5.0), ("flexion", 140.0)])?;
    let bends = (0..=130)
        .map(|k| 140.0 - f64::from(k))
        .chain((1..=130).map(|k| 10.0 + f64::from(k)));
    for bend in bends {
        lab.set("flexion", bend)?;
        let frame = lab.frame();
        assert!(
            !frame.notice.starts_with("No balance"),
            "at {bend}°: {}",
            frame.notice
        );
        readout(&frame, "Strain: posterior bundle")?;
    }
    Ok(())
}

// ------------------------------------------------ moment arms on the joint

/// Every joint of the arm but the elbow is held in the atlas pose, as in the
/// labs and in the arm's own tests.
const HELD: [&str; 6] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "forearm_pronation",
    "wrist_flexion",
    "wrist_deviation",
];

/// Distance of `point` from the line through `on_line` along the unit vector
/// `along`, in the units of the points.
fn distance_from_line(point: &Vector3<f64>, on_line: &Vector3<f64>, along: &Vector3<f64>) -> f64 {
    let offset = point - on_line;
    (offset - along * offset.dot(along)).norm()
}

#[test]
fn flexion_moment_arms_on_the_real_elbow_are_those_the_chapter_gives() -> TestResult {
    // The chapter of Stage 4 says how far each muscle's flexion moment arm
    // moves when the hinge is replaced by the real elbow. No lab shows that,
    // so it is worked out here from the arm model in the way of the arm's
    // own test (`flexion_moment_arms_match_the_hinged_arm` in
    // real_elbow.rs): on the hinge the path's own moment arm, and on the
    // real elbow minus the change of the path's length per radian of bend,
    // between two poses 2° apart with the other five freedoms settled.
    let arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let joint: ElbowDefinition = serde_json::from_str(ATLAS_ELBOW_JSON)?;
    let hinged = Arm::assemble(arm.clone().holding(&HELD), Tendon::Rigid)?;
    let real = RealElbow::assemble(
        arm.clone().holding(&HELD),
        joint.clone(),
        Tendon::Rigid,
        &ElbowOptions::cadaver(),
    )?;
    let c = real.coordinates;
    let bend = hinged
        .coordinate("elbow_flexion")
        .ok_or("the hinged arm has no elbow")?;
    let names: Vec<String> = hinged
        .model
        .muscles()
        .iter()
        .map(|muscle| muscle.name.clone())
        .collect();
    // Per muscle and angle: [on the hinge, on the real elbow], in millimetres.
    let mut arms: Vec<Vec<[f64; 2]>> = vec![Vec::new(); names.len()];
    for angle in [20.0_f64, 40.0, 60.0, 80.0, 100.0, 120.0] {
        let mut q = DVector::zeros(real.arm.coordinates.len());
        let mut settled = Vec::new();
        for degrees in [angle - 1.0, angle + 1.0] {
            q[c.flexion] = degrees.to_radians();
            q = real.settle(&q, &c.loose(), &Loads::default())?.q;
            settled.push(q.clone());
        }
        let turned = settled[1][c.flexion] - settled[0][c.flexion];
        let mut on_hinge = DVector::zeros(hinged.coordinates.len());
        on_hinge[bend] = angle.to_radians();
        for (name, list) in names.iter().zip(&mut arms) {
            let index = real
                .arm
                .muscle(name)
                .ok_or("a muscle is missing from the real elbow")?;
            let path = &real.arm.model.muscles()[index].path;
            let skeleton = real.arm.model.skeleton();
            let shortening = path.state(skeleton, &settled[0])?.length
                - path.state(skeleton, &settled[1])?.length;
            let index = hinged
                .muscle(name)
                .ok_or("a muscle is missing from the hinged arm")?;
            let hinge = hinged.model.muscles()[index]
                .path
                .state(hinged.model.skeleton(), &on_hinge)?
                .moment_arms[bend];
            list.push([1e3 * hinge, 1e3 * shortening / turned]);
        }
    }

    // Eighteen muscle paths cross the elbow; the others have no flexion
    // moment arm.
    let crossing: Vec<(&str, &[[f64; 2]])> = names
        .iter()
        .zip(&arms)
        .filter(|(_, list)| list.iter().any(|pair| pair[0].abs() > 1e-6))
        .map(|(name, list)| (name.as_str(), list.as_slice()))
        .collect();
    assert_eq!(crossing.len(), 18);
    let furthest = |list: &[[f64; 2]]| {
        list.iter()
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0_f64, f64::max)
    };
    // Fourteen of them keep their moment arm to within 2.0 mm at every
    // angle, at most 1.80 mm (extensor carpi radialis longus at 120°).
    // Re-pinned in the book pass 2026-11-28: twelve within 1.97 mm before
    // joint rounds 13-16 shortened and seated the ulna and re-seated the
    // carpus, which moved the hand's load the loose coordinates settle
    // under; the long and medial heads of triceps, 2.5 and 2.1 mm off at
    // 20° before, are now within 1.63 and 1.38 mm. (Fourteen within
    // 1.76 mm before carpus round 2; 1.9 mm before modelling round M-A.)
    // Re-pinned in quotes lane Q2 (2026-11-30) after own-mesh stage 4b's
    // measured elbow attachments (the model compared with itself): thirteen
    // within 1.68 mm (triceps long, now inserting 19.9 mm from the
    // olecranon's tip); fourteen within 1.80 mm (ECRL at 120°) before.
    // Pronator teres, from `frangiamore2018`'s centre on the medial
    // epicondyle, joins the four flexors from there.
    // Re-pinned in elbow round E2 (2026-11-30; the model compared with
    // itself): ECRB's line, from the proximal point of its measured
    // footprint, is now the furthest of the thirteen, 1.83 mm (at 120°);
    // triceps long's 1.68 mm was the furthest before.
    // Printed for the chapter's re-measurement (`--nocapture`).
    for (name, list) in &crossing {
        println!(
            "{name}: furthest {:.2} mm; [hinge, real] by angle {list:.2?}",
            furthest(list)
        );
    }
    let close: Vec<f64> = crossing
        .iter()
        .map(|(_, list)| furthest(list))
        .filter(|apart| *apart < 2.0)
        .collect();
    assert_eq!(close.len(), 13);
    let largest = close.iter().copied().fold(0.0_f64, f64::max);
    assert!((largest - 1.83).abs() < 0.02, "{largest} mm");
    // The other four are the wrist and finger flexors that arise from the
    // medial epicondyle. They agree to 1.9 mm up to 100°, and at 120° have
    // these moment arms on the hinge and on the real elbow, in millimetres.
    let expected = [
        // Since own-mesh stage 4b (quotes lane Q2, 2026-11-30).
        ("pronator_teres", 17.87, 15.75, 5, 1.9),
        // Re-pinned in the book pass 2026-11-28 (the ulna and carpus of
        // joint rounds 13-16): FCR 9.77 and 7.27, FCU 9.41 and 6.34, FDS
        // 3.83 and 1.05 before. On the real elbow 7.29, 6.35, 7.28 and
        // 1.08 mm before modelling rounds M-A (muscles) and M-B
        // (kahmann2023's cartilage).
        ("flexor_carpi_radialis", 9.75, 7.24, 5, 1.9),
        ("flexor_carpi_ulnaris", 9.40, 6.32, 5, 1.9),
        ("palmaris_longus", 10.31, 7.26, 5, 1.9),
        ("flexor_digitorum_superficialis", 3.84, 1.05, 5, 1.9),
    ];
    let far: Vec<(&str, &[[f64; 2]])> = crossing
        .iter()
        .copied()
        .filter(|(_, list)| furthest(list) >= 2.0)
        .collect();
    assert_eq!(far.len(), expected.len());
    for ((name, list), (expected_name, hinge, on_joint, at, within)) in far.iter().zip(expected) {
        assert_eq!(*name, expected_name);
        let pair = list[at];
        assert!(
            (pair[0] - hinge).abs() < 0.02 && (pair[1] - on_joint).abs() < 0.02,
            "{name} at {}°: {pair:?} mm",
            20 * (at + 1)
        );
        let others: Vec<[f64; 2]> = list
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != at)
            .map(|(_, pair)| *pair)
            .collect();
        assert!(
            furthest(&others) < within,
            "{name} away from {}°",
            20 * (at + 1)
        );
    }
    // Only these five (the four flexors and, since own-mesh stage 4b,
    // pronator teres) reach this far out along the axis; pronator teres's
    // origin lies 29.3 mm along it, where the axes are 1.77 mm apart and the
    // origin 1.66 mm nearer the fitted axis.
    let far: Vec<(&str, &[[f64; 2]])> = far
        .into_iter()
        .filter(|(name, _)| !name.starts_with("triceps"))
        .collect();

    // Where those four begin: on the humerus, 28 to 34 mm from the elbow's
    // centre along the hinge axis, on the side of the body. No other path
    // that crosses the elbow begins as far out. The axis of the joint
    // surfaces passes within half a millimetre of the hinge's centre; at
    // these origins it lies 1.7 to 2.0 mm from the hinge axis, and each
    // origin is 1.3 to 1.8 mm nearer to it than to the hinge axis. No
    // surface at the elbow guides these paths.
    let ulna = arm
        .bodies
        .iter()
        .find(|body| body.name == joint.ulna)
        .ok_or("the arm has no ulna")?;
    let centre = Vector3::from(ulna.joint_centre);
    let hinge_axis =
        Vector3::from(ulna.joints.first().ok_or("the ulna has no joint")?.axis).normalize();
    let fitted_point = Vector3::from(joint.humeroulnar.axis_point);
    let fitted_axis = Vector3::from(joint.humeroulnar.axis).normalize();
    assert!(distance_from_line(&centre, &fitted_point, &fitted_axis) < 0.5e-3);
    for (name, _) in &crossing {
        let muscle = arm
            .muscles
            .iter()
            .find(|muscle| muscle.name == *name)
            .ok_or("a muscle is missing from the definition")?;
        let origin = Vector3::from(muscle.points.first().ok_or("a path without points")?.at);
        let along = (origin - centre).dot(&hinge_axis);
        if far.iter().any(|(other, _)| other == name) {
            println!("{name}: origin {:.2} mm along the hinge axis", 1e3 * along);
            assert!(
                (-0.0345..-0.028).contains(&along),
                "{name}: {along} m along the axis"
            );
            let abreast = centre + hinge_axis * along;
            let apart = 1e3 * distance_from_line(&abreast, &fitted_point, &fitted_axis);
            println!("{name}: the axes {apart:.2} mm apart there");
            assert!(
                (1.7..2.01).contains(&apart),
                "{name}: the axes are {apart} mm apart"
            );
            let nearer = 1e3
                * (distance_from_line(&origin, &centre, &hinge_axis)
                    - distance_from_line(&origin, &fitted_point, &fitted_axis));
            println!("{name}: {nearer:.2} mm nearer the fitted axis");
            assert!(
                (1.29..1.82).contains(&nearer),
                "{name}: {nearer} mm nearer the fitted axis"
            );
            // Pronator teres alone among them has an elbow cylinder on the
            // humerus (13.6 mm, the build report), and still departs 2.1 mm
            // at 120° (quotes lane Q2, 2026-11-30).
            if *name != "pronator_teres" {
                assert!(muscle.wraps.iter().all(|wrap| wrap.body != joint.humerus));
            }
        } else {
            // 23 mm until own-mesh stage 4b put extensor digitorum and
            // extensor digiti minimi on `bernholt2020`'s footprint, 23.5 mm
            // along (quotes lane Q2, 2026-11-30).
            // 24 mm until own-mesh stage 11 (2026-12-02) put the biceps short
            // head's origin at its measured site on the coracoid
            // (`arm_origins`), 25.2 mm along (model-own; still short of the
            // five's 28 mm).
            assert!(along.abs() < 0.026, "{name}: {along} m along the axis");
        }
    }
    Ok(())
}
