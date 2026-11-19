//! The labs of the chapters on tissue pulling on bone
//! (`book/src/tissue/attachment.md`, lab `binding-rules`) and on the whole
//! arm in three dimensions (`book/src/arm/whole-arm-3d.md`, lab
//! `elbow-set-sizes`).
//!
//! Every number those chapters quote about the model is held here as the lab
//! shows it, beside an independent check: a count of cubes worked out by
//! hand, an area bound, or the published measurement the line model was
//! scaled to.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use biomech_labs::view::{Frame, PlotData, SeriesKind};
use biomech_labs::{create, Lab};

type Failure = Box<dyn std::error::Error>;
type TestResult = Result<(), Failure>;

fn readout(frame: &Frame, label: &str) -> Result<f64, Failure> {
    frame
        .readouts
        .iter()
        .find(|readout| readout.label == label)
        .map(|readout| readout.value)
        .ok_or_else(|| format!("no readout `{label}`").into())
}

fn plot<'a>(frame: &'a Frame, name: &str) -> Result<&'a PlotData, Failure> {
    frame
        .plots
        .iter()
        .find(|plot| plot.name == name)
        .ok_or_else(|| format!("no plot `{name}`").into())
}

fn lab_with(name: &str, settings: &[(&str, f64)]) -> Result<Box<dyn Lab>, Failure> {
    let mut lab = create(name)?;
    for (control, value) in settings {
        lab.set(control, *value)?;
    }
    let frame = lab.frame();
    assert!(frame.notice.is_empty(), "{name}: {}", frame.notice);
    println!("--- {name} {settings:?}");
    for item in &frame.readouts {
        println!("{}: {:.4} {}", item.label, item.value, item.unit);
    }
    Ok(lab)
}

/// `found` rounds to `printed` at the chapter's last digit (`unit`).
fn quoted(found: f64, printed: f64, unit: f64) -> bool {
    (found - printed).abs() <= 0.5 * unit + 1e-9
}

// ---------------------------------------------------------------- binding-rules

#[test]
fn binding_rules_reproduces_the_worked_example() -> TestResult {
    // tissue/attachment.md: a sheet 66 mm by 44 mm on 8 mm cubes, its lower
    // face triangulated at 24 mm.
    let frame = lab_with("binding-rules", &[])?.frame();
    assert!(quoted(
        readout(&frame, "Footprint: area of the lower face")?,
        2904.0,
        1.0
    ));
    assert_eq!(readout(&frame, "Footprint: triangle corners in it")?, 12.0);
    assert_eq!(readout(&frame, "Cubes the footprint touches")?, 54.0);
    assert_eq!(readout(&frame, "By vertex: cubes bound")?, 12.0);
    assert_eq!(readout(&frame, "By vertex: nodes bound")?, 96.0);
    assert_eq!(readout(&frame, "By area: cubes bound")?, 54.0);
    assert_eq!(readout(&frame, "By area: nodes bound")?, 140.0);
    assert!(quoted(
        readout(&frame, "By area: least area a cube must hold")?,
        6.4,
        0.1
    ));
    // Worked by hand. The corners lie at x = 0, 22, 44, 66 mm and z = 0, 22,
    // 44 mm: in cube columns 0, 2, 5, 8 and rows 0, 2, 5 (a corner on the far
    // edge belongs to the last cube), so 4 × 3 = 12 cubes. Their nodes take
    // node columns {0, 1, 2, 3, 5, 6, 8, 9} and node rows {0, 1, 2, 3, 5, 6},
    // on both faces of the one layer of cubes: 8 × 6 × 2 = 96. The sheet
    // covers ceil(66/8) × ceil(44/8) = 9 × 6 = 54 cubes, with
    // 10 × 7 × 2 = 140 nodes.
    let cube = |mm: f64, last: usize| ((mm / 8.0).floor() as usize).min(last);
    let columns: Vec<usize> = [0.0, 22.0, 44.0, 66.0].map(|mm| cube(mm, 8)).to_vec();
    let rows: Vec<usize> = [0.0, 22.0, 44.0].map(|mm| cube(mm, 5)).to_vec();
    assert_eq!(columns, vec![0, 2, 5, 8]);
    assert_eq!(rows, vec![0, 2, 5]);
    let node_lines = |cubes: &[usize]| {
        let mut lines: Vec<usize> = cubes.iter().flat_map(|&c| [c, c + 1]).collect();
        lines.sort_unstable();
        lines.dedup();
        lines.len()
    };
    assert_eq!(columns.len() * rows.len(), 12);
    assert_eq!(node_lines(&columns) * node_lines(&rows) * 2, 96);
    Ok(())
}

#[test]
fn binding_rules_try_it_steps() -> TestResult {
    // Step 2: fine triangles bind every cube by either rule.
    let frame = lab_with("binding-rules", &[("triangle", 2.0)])?.frame();
    assert_eq!(readout(&frame, "By vertex: cubes bound")?, 54.0);
    assert_eq!(readout(&frame, "By vertex: nodes bound")?, 140.0);
    assert_eq!(readout(&frame, "By area: nodes bound")?, 140.0);
    // Step 3: the vertex rule keeps every node down to 20 mm triangles and
    // loses 44 of them from 22 mm; binding by area keeps all 140 throughout.
    let frame = lab_with("binding-rules", &[])?.frame();
    let nodes = plot(&frame, "nodes")?;
    for point in &nodes.series[0].points {
        let expected = if point[0] >= 22.0 { 96.0 } else { 140.0 };
        assert_eq!(point[1], expected, "by vertex at {} mm", point[0]);
    }
    assert!(nodes.series[1].points.iter().all(|point| point[1] == 140.0));
    let frame = lab_with("binding-rules", &[("triangle", 20.0)])?.frame();
    assert_eq!(readout(&frame, "By vertex: cubes bound")?, 20.0);
    assert_eq!(readout(&frame, "By vertex: nodes bound")?, 140.0);
    // Step 4: half a cube face is more than the narrow last column holds.
    let frame = lab_with("binding-rules", &[("share", 0.5)])?.frame();
    assert_eq!(readout(&frame, "By area: cubes bound")?, 50.0);
    assert_eq!(readout(&frame, "By area: nodes bound")?, 134.0);
    Ok(())
}

#[test]
fn binding_by_area_binds_no_more_cubes_than_its_area_allows() -> TestResult {
    // The bound proved in proofs/Kenoma/Attachment.lean: when every cube
    // bound holds at least t of the footprint's area, the cubes bound times t
    // cannot exceed the footprint's whole area.
    for size in [2.0, 6.0, 12.0, 24.0] {
        for share in [0.02, 0.1, 0.25, 0.5] {
            let frame = lab_with("binding-rules", &[("triangle", size), ("share", share)])?.frame();
            let cubes = readout(&frame, "By area: cubes bound")?;
            let least = readout(&frame, "By area: least area a cube must hold")?;
            let area = readout(&frame, "Footprint area, as binding by area counts it")?;
            assert!(cubes * least <= area + 1e-9, "{size} mm, share {share}");
            // The area the rule counts is the lower face and a rim of the side
            // walls, shared out by nearest corner: never less than the face.
            assert!(area >= 2904.0 - 1e-6, "{size} mm: {area}");
        }
    }
    Ok(())
}

// -------------------------------------------------------------- elbow-set-sizes

#[test]
fn elbow_set_sizes_reproduces_the_worked_example() -> TestResult {
    // arm/whole-arm-3d.md: biceps and brachialis in the two arms.
    // Re-measured in the cleanup pass of 2026-11-19: the bodies now have the
    // line muscles' measured sizes and 58.7 N/cm², so the two arms agree.
    // Before it, at the atlas's sizes and 50.8 N/cm², the tissue arm's biceps
    // was 169.5 cm³, 25.1 %, 703 N and 3.8 SD, its brachialis 76.7 cm³,
    // 11.4 %, 453 N and -3.3 SD; the line model's 522 and 757 N.
    let frame = lab_with("elbow-set-sizes", &[("row", 0.0)])?.frame();
    let check = |label: &str, printed: f64, unit: f64| -> TestResult {
        let found = readout(&frame, label)?;
        assert!(
            quoted(found, printed, unit),
            "{label}: {found} against {printed}"
        );
        Ok(())
    };
    check("Tissue arm: volume its strength stands for", 125.8, 0.1)?;
    check("Tissue arm: share of the elbow set", 18.8, 0.1)?;
    check("Tissue arm: peak force", 603.0, 1.0)?;
    check("Line model: volume its strength stands for", 125.8, 0.1)?;
    check("Line model: share of the elbow set", 18.8, 0.1)?;
    check("Line model: peak force", 603.0, 1.0)?;
    check("Measured share (mean)", 18.8, 0.1)?;
    check("Measured share (one standard deviation)", 1.7, 0.1)?;
    check("Tissue arm: distance from the measured share", 0.0, 0.1)?;
    let frame = lab_with("elbow-set-sizes", &[("row", 1.0)])?.frame();
    let check = |label: &str, printed: f64, unit: f64| -> TestResult {
        let found = readout(&frame, label)?;
        assert!(
            quoted(found, printed, unit),
            "{label}: {found} against {printed}"
        );
        Ok(())
    };
    check("Tissue arm: volume its strength stands for", 128.1, 0.1)?;
    check("Tissue arm: share of the elbow set", 19.1, 0.1)?;
    check("Tissue arm: peak force", 874.0, 1.0)?;
    check("Line model: volume its strength stands for", 128.1, 0.1)?;
    check("Line model: share of the elbow set", 19.1, 0.1)?;
    check("Line model: peak force", 874.0, 1.0)?;
    check("Tissue arm: distance from the measured share", 0.0, 0.1)?;
    // Try it, steps 2 and 3: brachioradialis, pronator teres and triceps.
    for (row, tissue, line, z) in [
        // 11.7, 3.2 and 48.5 % and 2.0, -2.7 and -0.1 SD in the tissue arm
        // before the cleanup pass of 2026-11-19.
        (2.0, 8.4, 8.4, 0.0),
        (3.0, 5.0, 5.0, 0.0),
        (4.0, 48.8, 48.8, 0.0),
    ] {
        let frame = lab_with("elbow-set-sizes", &[("row", row)])?.frame();
        for (label, printed) in [
            ("Tissue arm: share of the elbow set", tissue),
            ("Line model: share of the elbow set", line),
            ("Tissue arm: distance from the measured share", z),
        ] {
            let found = readout(&frame, label)?;
            assert!(quoted(found, printed, 0.1), "row {row}, {label}: {found}");
        }
    }
    Ok(())
}

#[test]
fn the_line_models_elbow_set_takes_the_measured_shares() -> TestResult {
    // Independent check against the publication: holzbaur2007vol, Table 2,
    // the five rows' volume fractions 5.6, 5.7, 2.5, 1.5 and 14.5 % of the
    // arm. Scaled to them in tissue round 14, the line model holds each share
    // to within a tenth of a percentage point (triceps was left at its atlas
    // size, 0.4 % from its factor). Both arms have the same triceps, and each
    // arm's shares add up to the whole set.
    let measured: [f64; 5] = [5.6, 5.7, 2.5, 1.5, 14.5];
    let total: f64 = measured.iter().sum();
    let frame = create("elbow-set-sizes")?.frame();
    let shares = plot(&frame, "shares")?;
    let tissue = &shares.series[0].points;
    let line = &shares.series[1].points;
    let mut expected: Vec<f64> = measured.iter().map(|m| 100.0 * m / total).collect();
    expected.sort_by(f64::total_cmp);
    for (point, share) in line.iter().zip(&expected) {
        assert!((point[0] - share).abs() < 1e-9);
        assert!((point[1] - share).abs() < 0.12, "{point:?} against {share}");
    }
    let sum = |points: &[[f64; 2]]| points.iter().map(|p| p[1]).sum::<f64>();
    assert!((sum(line) - 100.0).abs() < 1e-9);
    assert!((sum(tissue) - 100.0).abs() < 1e-9);
    assert!(shares
        .series
        .iter()
        .any(|series| series.kind == SeriesKind::Measured
            && series.source.as_deref() == Some("holzbaur2007vol")));
    let frame = lab_with("elbow-set-sizes", &[("row", 4.0)])?.frame();
    let (a, b) = (
        readout(&frame, "Tissue arm: volume its strength stands for")?,
        readout(&frame, "Line model: volume its strength stands for")?,
    );
    assert!((a - b).abs() < 0.01, "{a} against {b}");
    Ok(())
}
