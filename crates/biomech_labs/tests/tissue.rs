//! The deformable-tissue labs. Each lab is checked twice: its readouts must
//! reproduce the worked example of its chapter, and its results must agree
//! with an independent answer worked out here without the lab's own code: a
//! closed form, a conservation law or the one-dimensional muscle curves.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

// Where a viewer would show each point and label of a scene.
mod layout;

use std::error::Error;

use biomech::muscle::curves::{active_force_length, passive_force_length, tendon_force};
use biomech_labs::view::{Frame, Item, SeriesKind};
use biomech_labs::{create, Lab};
use layout::{
    bounding_box, check_labels_fit, check_view_in, convex_hull, in_pixels, label_items,
    overlaps_polygon, phone_view, ruler_labels, view_of, PHONE_VIEW_WIDTHS, TYPICAL_LETTER_WIDTH,
};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

/// The example block: 40 mm long and 20 mm square.
const LENGTH: f64 = 0.04;
const AREA: f64 = 4.0e-4;
const VOLUME: f64 = 1.6e-5;
/// Muscle tissue of the labs: shear modulus, greatest active stress, and the
/// force that stress gives on the block's cross-section.
const SHEAR: f64 = 5.0e3;
const PEAK_STRESS: f64 = 3.0e5;
const STRONGEST: f64 = PEAK_STRESS * AREA;

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

fn read(lab: &dyn Lab, label: &str) -> Result<f64, String> {
    readout(&lab.frame(), label)
}

/// Checks one readout of the lab's current frame against an expected value.
fn expect(lab: &dyn Lab, label: &str, expected: f64, tolerance: f64) -> TestResult {
    let actual = read(lab, label)?;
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

/// Points of the series of a plot whose label starts with `label`.
fn series(frame: &Frame, plot: &str, label: &str) -> Result<Vec<[f64; 2]>, String> {
    frame
        .plots
        .iter()
        .find(|p| p.name == plot)
        .and_then(|p| p.series.iter().find(|s| s.label.starts_with(label)))
        .map(|s| s.points.clone())
        .ok_or_else(|| format!("no series {label} in plot {plot}"))
}

/// The root of `f` between `low` and `high`, where `f` rises through zero.
fn bisect(f: impl Fn(f64) -> f64, mut low: f64, mut high: f64) -> f64 {
    for _ in 0..100 {
        let middle = 0.5 * (low + high);
        if f(middle) > 0.0 {
            high = middle;
        } else {
            low = middle;
        }
    }
    0.5 * (low + high)
}

/// Nominal stress of an incompressible neo-Hookean bar, per unit shear modulus.
fn rubber_stress(stretch: f64) -> f64 {
    stretch - stretch.powi(-2)
}

/// Nominal stress along the fibres of the labs' muscle tissue held still:
/// the one-dimensional curves times the peak stress, plus the ground substance.
fn muscle_stress(stretch: f64, activation: f64) -> f64 {
    PEAK_STRESS
        * (activation * active_force_length(stretch).0 + passive_force_length(stretch, 0.6).0)
        + SHEAR * rubber_stress(stretch)
}

/// Every tissue lab draws its body as a mesh of the brick lattice's outer
/// faces, with every triangle naming vertices that exist.
#[test]
fn tissue_bodies_are_drawn_as_meshes_of_the_brick_lattice() -> TestResult {
    for (name, nodes, faces) in [
        ("deformation-gradient", 45, 40),
        ("stress-stretch", 45, 40),
        ("muscle-bulge", 45, 40),
        ("fibre-block", 45, 40),
        ("tendon-block", 45, 40),
        ("brick-bending", 117, 104),
        ("newton-one-variable", 45, 40),
        ("newton-steps", 45, 40),
    ] {
        let frame = create(name)?.frame();
        let mesh = frame.scene.iter().find_map(|item| match item {
            Item::Mesh {
                vertices,
                triangles,
                ..
            } => Some((vertices, triangles)),
            _ => None,
        });
        let (vertices, triangles) = mesh.ok_or_else(|| format!("{name} draws no mesh"))?;
        assert_eq!(vertices.len(), nodes, "{name}");
        // Two triangles for each outer face of the lattice.
        assert_eq!(triangles.len(), 2 * faces, "{name}");
        assert!(triangles
            .iter()
            .flatten()
            .all(|&index| (index as usize) < vertices.len()));
    }
    Ok(())
}

/// The labs with fibres show their direction: lines beyond the brick edges.
#[test]
fn fibre_directions_are_drawn_on_the_bodies_that_have_fibres() -> TestResult {
    let lines = |name: &str| -> Result<usize, Box<dyn Error>> {
        Ok(create(name)?
            .frame()
            .scene
            .iter()
            .filter(|item| matches!(item, Item::Line { .. }))
            .count())
    };
    // The passive block of the stress lab has the same lattice and no fibres.
    let plain = lines("stress-stretch")?;
    for name in ["muscle-bulge", "fibre-block", "newton-steps"] {
        // Two fibre lines on each of the 32 brick faces that lie along the fibres.
        assert_eq!(lines(name)?, plain + 64, "{name}");
    }
    Ok(())
}

// ------------------------------------------------- measuring a change of shape

#[test]
fn deformation_lab_reproduces_the_worked_example() -> TestResult {
    // Stretch 1.3 along the length and 0.9 across: F = diag(1.3, 0.9, 0.9),
    // J = 1.3 × 0.9² = 1.053, so 16 cm³ becomes 16.848 cm³. The arrow
    // (20, 15) mm, 25 mm long, becomes (26, 13.5) mm, √858.25 mm long.
    let lab = create("deformation-gradient")?;
    expect(lab.as_ref(), "F: row 1, column 1", 1.3, 1e-12)?;
    expect(lab.as_ref(), "F: row 1, column 2", 0.0, 1e-12)?;
    expect(lab.as_ref(), "F: row 2, column 1", 0.0, 1e-12)?;
    expect(lab.as_ref(), "F: row 2, column 2", 0.9, 1e-12)?;
    expect(lab.as_ref(), "F: row 3, column 3", 0.9, 1e-12)?;
    expect(lab.as_ref(), "Volume ratio: determinant of F", 1.053, 1e-12)?;
    expect(
        lab.as_ref(),
        "Volume ratio measured on the bricks",
        1.053,
        1e-12,
    )?;
    expect(lab.as_ref(), "Volume at rest", 16.0, 1e-9)?;
    expect(lab.as_ref(), "Volume now", 16.848, 1e-9)?;
    expect(lab.as_ref(), "Arrow at rest: length", 25.0, 1e-9)?;
    expect(lab.as_ref(), "Arrow now: part along x", 26.0, 1e-9)?;
    expect(lab.as_ref(), "Arrow now: part along y", 13.5, 1e-9)?;
    expect(lab.as_ref(), "Arrow now: length", 858.25_f64.sqrt(), 1e-9)?;
    expect(
        lab.as_ref(),
        "Stretch ratio along the arrow",
        858.25_f64.sqrt() / 25.0,
        1e-12,
    )?;
    Ok(())
}

#[test]
fn deformation_lab_volume_and_stretch_ignore_a_rigid_turn() -> TestResult {
    // The volume ratio is stretch × across², whatever the shear and the turn,
    // and the stretch along an arrow depends on the stretch and shear alone:
    // for the arrow (a, b), its image before turning is (λa + kμb, μb) with
    // λ, μ the stretches and k the shear.
    let mut lab = create("deformation-gradient")?;
    for (along, across, shear, arrow) in [
        (1.3, 0.9, 0.0, (20.0, 15.0)),
        (0.8, 1.2, 0.3, (30.0, 5.0)),
        (1.6, 0.6, -0.5, (10.0, 15.0)),
        (1.0, 1.0, 0.5, (5.0, 0.0)),
    ] {
        set_all(
            lab.as_mut(),
            &[
                ("along", along),
                ("across", across),
                ("shear", shear),
                ("arrow-along", arrow.0),
                ("arrow-up", arrow.1),
            ],
        )?;
        let image: (f64, f64) = (along * arrow.0 + shear * across * arrow.1, across * arrow.1);
        let stretch = image.0.hypot(image.1) / arrow.0.hypot(arrow.1);
        let mut entries = Vec::new();
        for turn in [0.0, 25.0, 60.0] {
            lab.set("turn", turn)?;
            expect(
                lab.as_ref(),
                "Volume ratio measured on the bricks",
                along * across * across,
                1e-12,
            )?;
            expect(
                lab.as_ref(),
                "Stretch ratio along the arrow",
                stretch,
                1e-12,
            )?;
            entries.push(read(lab.as_ref(), "F: row 2, column 1")?);
        }
        // The matrix itself does change: its entry in row 2, column 1 is
        // stretch × sin(turn).
        assert!((entries[0]).abs() < 1e-12);
        assert!((entries[2] - along * 60.0_f64.to_radians().sin()).abs() < 1e-12);
    }
    // Play carries the block from rest to the shape set and stops there.
    // Halfway through, each setting is halfway from its rest value.
    set_all(
        lab.as_mut(),
        &[
            ("along", 1.3),
            ("across", 0.9),
            ("shear", 0.0),
            ("turn", 0.0),
        ],
    )?;
    lab.advance(1.0)?;
    expect(
        lab.as_ref(),
        "Volume ratio: determinant of F",
        1.15 * 0.95 * 0.95,
        1e-12,
    )?;
    lab.advance(5.0)?;
    expect(lab.as_ref(), "Volume ratio: determinant of F", 1.053, 1e-12)?;
    Ok(())
}

/// The text of every label item of a frame.
fn label_texts(frame: &Frame) -> Vec<&str> {
    frame
        .scene
        .iter()
        .filter_map(|item| match item {
            Item::Label { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn deformation_lab_lays_its_labels_out_for_a_phone() -> TestResult {
    // In a view narrower than 400 pixels, as on a phone, the view is taller;
    // each ruler has a number every 20 mm without the unit, which is
    // written once by the ruler; and the numbers of both arrows and of the
    // volume are four short lines below the block, in place of two long
    // lines and the label at the purple arrow's tip. In views from the
    // narrowest a phone gives to the widest, at the worked example and at
    // corners of the sliders' ranges: every label and ruler number is inside
    // the view and apart from the others, none but the outline's own label
    // lies over the block, and the lines give the readouts' numbers.
    let mut lab = create("deformation-gradient")?;
    let corners: [[(&str, f64); 6]; 5] = [
        [
            ("along", 1.3),
            ("across", 0.9),
            ("shear", 0.0),
            ("turn", 0.0),
            ("arrow-along", 20.0),
            ("arrow-up", 15.0),
        ],
        [
            ("along", 1.6),
            ("across", 1.4),
            ("shear", 0.5),
            ("turn", 60.0),
            ("arrow-along", 30.0),
            ("arrow-up", 15.0),
        ],
        [
            ("along", 1.6),
            ("across", 1.4),
            ("shear", -0.5),
            ("turn", 0.0),
            ("arrow-along", 5.0),
            ("arrow-up", 15.0),
        ],
        [
            ("along", 0.5),
            ("across", 0.6),
            ("shear", -0.5),
            ("turn", 60.0),
            ("arrow-along", 30.0),
            ("arrow-up", 0.0),
        ],
        [
            ("along", 1.6),
            ("across", 0.6),
            ("shear", -0.5),
            ("turn", 30.0),
            ("arrow-along", 30.0),
            ("arrow-up", 15.0),
        ],
    ];
    for width in PHONE_VIEW_WIDTHS {
        lab.set_view_width(width);
        let camera = view_of(lab.as_ref());
        let size = phone_view(&camera, width);
        assert!(size[1] > 1.3 * width, "a view taller than it is wide");
        for settings in &corners {
            set_all(lab.as_mut(), settings)?;
            let state = format!("{width} px wide, {settings:?}");
            let frame = lab.frame();
            check_view_in(lab.as_ref(), &[], &state, &[size])?;
            let mut shown = label_items(&frame, &camera, size, TYPICAL_LETTER_WIDTH);
            shown.extend(ruler_labels(
                &frame,
                &camera,
                camera.azimuth,
                size,
                TYPICAL_LETTER_WIDTH,
            ));
            check_labels_fit(&shown, size, &state)?;
            // The block as drawn: the outline round its corners on screen,
            // which is convex, as the block is.
            let corners: Vec<[f64; 2]> = frame
                .scene
                .iter()
                .filter_map(|item| match item {
                    Item::Mesh { vertices, .. } => Some(vertices),
                    _ => None,
                })
                .flatten()
                .filter_map(|at| in_pixels(&camera, size, &Vector3::from(*at)))
                .collect();
            let block = bounding_box(&corners).ok_or("no block")?;
            assert!(
                block[0] >= 0.0 && block[2] <= size[0] && block[1] >= 0.0 && block[3] <= size[1],
                "{state}: the block reaches outside the view"
            );
            let outline = convex_hull(&corners);
            for label in shown.iter().filter(|label| label.text != "at rest") {
                assert!(
                    !overlaps_polygon(label.edges, &outline),
                    "{state}: `{}` lies over the block",
                    label.text
                );
            }
            for item in &frame.scene {
                if let Item::Arrow { label, .. } = item {
                    assert!(label.is_empty(), "{state}: an arrow is labelled `{label}`");
                }
            }
            let texts = label_texts(&frame).join("\n");
            let millimetres = |label: &str| read(lab.as_ref(), label);
            for expected in [
                format!("at rest: ({:.1}, {:.1}) mm", settings[4].1, settings[5].1),
                format!(
                    "now: ({:.1}, {:.1}) mm",
                    millimetres("Arrow now: part along x")?,
                    millimetres("Arrow now: part along y")?
                ),
                format!("{:.2} mm, now", millimetres("Arrow at rest: length")?),
                format!("now {:.2} mm", millimetres("Arrow now: length")?),
                format!("volume {:.2} cm³", millimetres("Volume now")?),
                format!(
                    "{:.4} times at rest",
                    millimetres("Volume ratio: determinant of F")?
                ),
            ] {
                assert!(
                    texts.contains(&expected),
                    "{state}: no `{expected}` in {texts}"
                );
            }
        }
    }
    // In a view as wide as the book's the purple arrow is labelled again.
    lab.set_view_width(460.0);
    set_all(lab.as_mut(), &corners[0])?;
    let frame = lab.frame();
    assert!(frame.scene.iter().any(|item| matches!(
        item,
        Item::Arrow { label, .. } if label == "now (26.0, 13.5) mm, 29.30 mm long"
    )));
    assert!(label_texts(&frame).contains(&"grey arrow, at rest: (20.0, 15.0) mm, 25.00 mm long"));
    Ok(())
}

// ------------------------------------------------------ stored energy and stress

#[test]
fn stress_lab_reproduces_the_worked_example() -> TestResult {
    // μ = 5 kPa and λ = 1.3: stress 5 (1.3 − 1/1.69) = 3.541 kPa on 4 cm²
    // is 1.416 N; energy 2.5 kPa × (1.69 + 2/1.3 − 3) × 16 cm³ = 9.138 mJ;
    // sides drawn in by 1/√1.3 = 0.877.
    let lab = create("stress-stretch")?;
    let stress: f64 = 5.0 * (1.3 - 1.0 / 1.69);
    let energy: f64 = 2.5e3 * (1.69 + 2.0 / 1.3 - 3.0) * VOLUME * 1000.0;
    assert!((stress - 3.541).abs() < 1e-3 && (energy - 9.138).abs() < 1e-3);
    expect(lab.as_ref(), "Closed form: μ (λ − 1/λ²)", stress, 1e-9)?;
    expect(
        lab.as_ref(),
        "Closed form: volume × (μ/2)(λ² + 2/λ − 3)",
        energy,
        1e-9,
    )?;
    // The simulated block keeps its volume to one part in a thousand, so it
    // agrees with the closed form to about that.
    expect(
        lab.as_ref(),
        "Stress: pull ÷ cross-section at rest",
        stress,
        0.005,
    )?;
    expect(lab.as_ref(), "Pull on the moving plate", 1.416, 0.002)?;
    expect(lab.as_ref(), "Stored energy", energy, 0.01)?;
    expect(
        lab.as_ref(),
        "Width ÷ width at rest",
        1.3_f64.powf(-0.5),
        5e-4,
    )?;
    expect(lab.as_ref(), "Volume ÷ volume at rest", 1.0, 5e-4)?;
    Ok(())
}

#[test]
fn stress_lab_matches_the_closed_form_and_stores_the_work_done_on_it() -> TestResult {
    let mut lab = create("stress-stretch")?;
    for modulus in [1.0, 5.0, 20.0] {
        lab.set("shear-modulus", modulus)?;
        for stretch in [0.6, 0.8, 1.0, 1.3, 1.6] {
            lab.set("stretch", stretch)?;
            // Closed form for a bar that keeps its volume: μ (λ − λ⁻²), in kPa.
            let exact = modulus * rubber_stress(stretch);
            expect(
                lab.as_ref(),
                "Stress: pull ÷ cross-section at rest",
                exact,
                3e-3 * modulus,
            )?;
            expect(
                lab.as_ref(),
                "Width ÷ width at rest",
                stretch.powf(-0.5),
                1e-3,
            )?;
            expect(lab.as_ref(), "Volume ÷ volume at rest", 1.0, 1e-3)?;
        }
    }
    // Conservation of energy: moving the plate a little further does work
    // equal to the pull times the distance, and that work is the rise in
    // stored energy. Checked with the plate moved 2 mm either side of 1.3.
    lab.set("shear-modulus", 5.0)?;
    let step = 0.05;
    lab.set("stretch", 1.3 + step)?;
    let above = read(lab.as_ref(), "Stored energy")?;
    lab.set("stretch", 1.3 - step)?;
    let below = read(lab.as_ref(), "Stored energy")?;
    lab.set("stretch", 1.3)?;
    let pull = read(lab.as_ref(), "Pull on the moving plate")?;
    // mJ per metre of plate travel is millinewtons.
    let work_rate = (above - below) / (2.0 * step * LENGTH) / 1000.0;
    assert!(
        (work_rate - pull).abs() < 0.01 * pull,
        "energy rises at {work_rate} N, pull {pull} N"
    );
    // The plotted points of the simulator lie on the plotted closed form.
    let frame = lab.frame();
    let model = series(&frame, "stress", "the simulated block")?;
    assert_eq!(model.len(), 21);
    for [stretch, stress] in model {
        assert!((stress - 5.0 * rubber_stress(stretch)).abs() < 0.015);
    }
    // Play pulls the block from its rest length to the stretch set.
    lab.advance(1.0)?;
    expect(lab.as_ref(), "Stretch ratio along the length", 1.15, 1e-9)?;
    lab.advance(3.0)?;
    expect(lab.as_ref(), "Stretch ratio along the length", 1.3, 1e-9)?;
    Ok(())
}

// ------------------------------------------------------ tissue keeps its volume

#[test]
fn bulge_lab_reproduces_the_worked_example() -> TestResult {
    // At activation 0.2 against 12 N the block shortens to 0.676 of its
    // length, 27.05 mm. Keeping 16 cm³ then needs a width of
    // 20 mm ÷ √0.676 = 24.32 mm.
    let lab = create("muscle-bulge")?;
    let length_ratio = read(lab.as_ref(), "Length ÷ optimal fibre length")?;
    assert!((length_ratio - 0.676).abs() < 1e-3, "{length_ratio}");
    expect(lab.as_ref(), "Length", 27.05, 0.03)?;
    expect(lab.as_ref(), "Width", 20.0 / 0.676_f64.sqrt(), 0.03)?;
    expect(
        lab.as_ref(),
        "Width ratio that keeps the volume: 1 ÷ √(length ratio)",
        length_ratio.powf(-0.5),
        1e-12,
    )?;
    expect(lab.as_ref(), "Width ÷ width at optimal length", 1.216, 1e-3)?;
    // The published bulk modulus lets the volume grow by 7 parts in 10,000.
    expect(lab.as_ref(), "Volume", 16.01, 0.005)?;
    expect(
        lab.as_ref(),
        "Volume ÷ volume at optimal length",
        1.0007,
        1e-4,
    )?;
    Ok(())
}

#[test]
fn bulge_lab_follows_the_fibre_curves_and_the_volume_rule() -> TestResult {
    let mut lab = create("muscle-bulge")?;
    for (activation, weight) in [
        (0.0, 12.0),
        (0.05, 12.0),
        (0.2, 12.0),
        (1.0, 12.0),
        (1.0, 4.0),
        (0.3, 24.0),
        (0.0, 24.0),
    ] {
        set_all(
            lab.as_mut(),
            &[("activation", activation), ("weight", weight)],
        )?;
        // A uniform block that keeps its volume balances the weight where the
        // stress along its fibres equals weight ÷ reference cross-section.
        let expected = bisect(
            |stretch| muscle_stress(stretch, activation) - weight / AREA,
            0.3,
            1.8,
        );
        expect(
            lab.as_ref(),
            "Length ÷ optimal fibre length",
            expected,
            2e-3,
        )?;
        // The pull on the block is spread over three directions when it
        // comes to changing the volume: with bulk modulus κ = 10 MPa the
        // volume ratio J obeys κ ln J = (weight ÷ area) × λ ÷ 3.
        let volume_ratio = (weight / AREA * expected / (3.0 * 1.0e7)).exp();
        expect(
            lab.as_ref(),
            "Volume ÷ volume at optimal length",
            volume_ratio,
            1e-4,
        )?;
        // It thickens by 1/√λ, apart from that small change of volume.
        expect(
            lab.as_ref(),
            "Width ÷ width at optimal length",
            (volume_ratio / expected).sqrt(),
            1e-3,
        )?;
    }
    // Play raises the activation from zero; every shape on the way lies on
    // the curve width = 1/√length, and the run ends where the settings say.
    set_all(lab.as_mut(), &[("activation", 0.2), ("weight", 12.0)])?;
    let settled = read(lab.as_ref(), "Length")?;
    for _ in 0..240 {
        lab.advance(1.0 / 60.0)?;
    }
    expect(lab.as_ref(), "Activation", 0.2, 1e-12)?;
    expect(lab.as_ref(), "Length", settled, 1e-3)?;
    let trace = series(&lab.frame(), "bulge", "the simulated block")?;
    assert!(trace.len() > 100, "{} shapes recorded", trace.len());
    let (longest, shortest) = trace.iter().fold((0.0_f64, 9.0_f64), |(high, low), p| {
        (high.max(p[0]), low.min(p[0]))
    });
    assert!(longest > 1.2 && shortest < 0.68, "{shortest} to {longest}");
    for [length, width] in trace {
        assert!((width - length.powf(-0.5)).abs() < 2e-3);
    }
    Ok(())
}

// ------------------------------------------------------ fibres in three dimensions

#[test]
fn fibre_lab_reproduces_the_worked_example() -> TestResult {
    // Half active at 0.9 of optimal length: 120 N × (0.5 × 0.937 + 0.009)
    // = 57.3 N from the fibres, less 5 kPa × (0.9 − 1/0.81) × 4 cm² = 0.67 N
    // of ground substance pushing back.
    let lab = create("fibre-block")?;
    expect(lab.as_ref(), "Fibre length ÷ optimal length", 0.9, 1e-9)?;
    expect(
        lab.as_ref(),
        "One-dimensional model: fibre force",
        57.3,
        0.1,
    )?;
    expect(
        lab.as_ref(),
        "Ground substance: μ (λ − 1/λ²) × area",
        -0.669,
        1e-3,
    )?;
    expect(
        lab.as_ref(),
        "One-dimensional model plus ground substance",
        56.68,
        0.01,
    )?;
    expect(
        lab.as_ref(),
        "Pull of the block on its end plates",
        56.68,
        0.05,
    )?;
    Ok(())
}

#[test]
fn fibre_lab_block_pulls_as_the_one_dimensional_curves_say() -> TestResult {
    let mut lab = create("fibre-block")?;
    let mut worst: f64 = 0.0;
    for activation in [0.0, 0.5, 1.0] {
        lab.set("activation", activation)?;
        for length in [0.6, 0.75, 0.9, 1.0, 1.15, 1.4] {
            lab.set("length", length)?;
            // Worked out here from the force–length curves themselves.
            let expected = muscle_stress(length, activation) * AREA;
            let pull = read(lab.as_ref(), "Pull of the block on its end plates")?;
            worst = worst.max((pull - expected).abs() / STRONGEST);
            // The fibres are as long as the block, and the volume is kept.
            expect(lab.as_ref(), "Fibre length ÷ optimal length", length, 1e-9)?;
            expect(lab.as_ref(), "Volume ÷ volume at optimal length", 1.0, 2e-3)?;
        }
    }
    assert!(
        worst < 3e-3,
        "largest difference {worst} of the maximum isometric force"
    );
    // The plotted pulls of the block lie on the plotted one-dimensional curve.
    set_all(lab.as_mut(), &[("activation", 0.5), ("length", 0.9)])?;
    let frame = lab.frame();
    let block = series(&frame, "force-length", "the simulated block")?;
    assert_eq!(block.len(), 17);
    for [length, pull] in block {
        assert!((pull - muscle_stress(length, 0.5) * AREA).abs() < 3e-3 * STRONGEST);
    }
    assert!(frame
        .plots
        .iter()
        .flat_map(|p| &p.series)
        .any(|s| s.kind == SeriesKind::Exact));
    Ok(())
}

#[test]
fn fibre_lab_fibres_across_the_block_push_its_plates_apart() -> TestResult {
    // With the fibres turned across the block the one-dimensional model still
    // reports a pull, but the block's fibres shorten across it and the plates
    // are pushed apart.
    let mut lab = create("fibre-block")?;
    set_all(
        lab.as_mut(),
        &[("length", 1.0), ("activation", 0.5), ("direction", 1.0)],
    )?;
    let pull = read(lab.as_ref(), "Pull of the block on its end plates")?;
    let fibres = read(lab.as_ref(), "Fibre length ÷ optimal length")?;
    let model = read(lab.as_ref(), "One-dimensional model: fibre force")?;
    assert!(pull < -1.0, "the block pulls with {pull} N");
    assert!(fibres < 0.7, "fibres at {fibres} of their optimal length");
    assert!((model - STRONGEST * (0.5 + passive_force_length(1.0, 0.6).0)).abs() < 1e-6);
    expect(lab.as_ref(), "Volume ÷ volume at optimal length", 1.0, 2e-3)?;
    assert!(lab.frame().notice.contains("across"));
    // Relaxed, the fibres still carry the 1.8 % passive stress the curves
    // give at optimal length, so the push does not quite vanish, while the
    // one-dimensional model reports that passive force as a pull.
    lab.set("activation", 0.0)?;
    let relaxed = read(lab.as_ref(), "Pull of the block on its end plates")?;
    assert!(relaxed < 0.0 && relaxed > -1.0, "{relaxed} N");
    expect(
        lab.as_ref(),
        "One-dimensional model: fibre force",
        STRONGEST * passive_force_length(1.0, 0.6).0,
        1e-9,
    )?;
    Ok(())
}

#[test]
fn tendon_lab_reproduces_the_worked_example() -> TestResult {
    // The tendon of the long head of the biceps at 2.5 % strain carries
    // 0.299 × 350 N = 104.6 N, a stress of 104.6 N ÷ 23 mm² = 4.5 MPa.
    let lab = create("tendon-block")?;
    expect(lab.as_ref(), "Stretch beyond slack length", 2.5, 1e-12)?;
    expect(lab.as_ref(), "One-dimensional tendon curve", 104.6, 0.05)?;
    expect(
        lab.as_ref(),
        "Pull of the tendon on its end plates",
        104.6,
        0.5,
    )?;
    expect(
        lab.as_ref(),
        "Stress: pull ÷ cross-section at rest",
        4.5,
        0.05,
    )?;
    Ok(())
}

#[test]
fn tendon_lab_follows_the_tendon_curve_and_is_slack_below_slack_length() -> TestResult {
    let mut lab = create("tendon-block")?;
    // Values of the tendon curve printed in the tendon chapter.
    for (percent, fraction) in [
        (1.0, 0.088),
        (2.0, 0.216),
        (3.0, 0.399),
        (4.0, 0.663),
        (6.0, 1.594),
    ] {
        lab.set("strain", percent)?;
        let curve = 350.0 * tendon_force(1.0 + 0.01 * percent, 0.049).0;
        assert!((curve - 350.0 * fraction).abs() < 0.2, "{percent} %");
        let stretch: f64 = 1.0 + 0.01 * percent;
        let ground = 5.0e4 * rubber_stress(stretch) * 23.0e-6;
        let pull = read(lab.as_ref(), "Pull of the tendon on its end plates")?;
        // Within 1 % of the curve: the fibre law sees the stretch with the
        // small change of volume taken out.
        assert!(
            (pull - curve - ground).abs() < 0.01 * curve,
            "{percent} %: block {pull} N, curve {curve} N"
        );
        expect(lab.as_ref(), "Volume ÷ volume at rest", 1.0, 1e-3)?;
    }
    // Shorter than its slack length the tendon's fibres carry nothing; only
    // the ground substance pushes back, with a fraction of a newton.
    lab.set("strain", -2.0)?;
    expect(lab.as_ref(), "One-dimensional tendon curve", 0.0, 1e-12)?;
    let pull = read(lab.as_ref(), "Pull of the tendon on its end plates")?;
    assert!(pull < 0.0 && pull > -0.2, "{pull} N");
    Ok(())
}

// --------------------------------------------------------- cutting a body into bricks

/// Beam theory for the lab's rubber bar, in millimetres: F L³ / (3 E I) with
/// E = 9κμ/(3κ + μ), μ = 0.4 MPa and I = side⁴ / 12.
fn beam_deflection(load: f64, bulk_over_shear: f64) -> f64 {
    let shear = 4.0e5;
    let bulk = bulk_over_shear * shear;
    let young = 9.0 * bulk * shear / (3.0 * bulk + shear);
    let inertia = 0.01_f64.powi(4) / 12.0;
    1000.0 * load * 0.06_f64.powi(3) / (3.0 * young * inertia)
}

#[test]
fn bending_lab_reproduces_the_worked_example() -> TestResult {
    // 0.05 N on a 60 mm bar, 10 mm square, of rubber with μ = 0.4 MPa that
    // keeps its volume: E = 1.2 MPa, I = 833 mm⁴, deflection 3.60 mm.
    let mut lab = create("brick-bending")?;
    assert!((beam_deflection(0.05, 1000.0) - 3.601).abs() < 1e-3);
    expect(
        lab.as_ref(),
        "Young's modulus from the two moduli",
        1.2,
        1e-3,
    )?;
    expect(
        lab.as_ref(),
        "Deflection of the free end: beam theory",
        3.601,
        1e-3,
    )?;
    // The simulator's bricks bend to within 6 % of that.
    expect(lab.as_ref(), "Bricks ÷ beam theory", 0.945, 0.01)?;
    expect(
        lab.as_ref(),
        "Deflection of the free end: bricks",
        3.40,
        0.03,
    )?;
    // Bricks that hold the volume at every sample point lock: about a
    // quarter of the deflection.
    lab.set("brick", 1.0)?;
    expect(lab.as_ref(), "Bricks ÷ beam theory", 0.262, 0.01)?;
    expect(
        lab.as_ref(),
        "Deflection of the free end: bricks",
        0.945,
        0.03,
    )?;
    Ok(())
}

#[test]
fn bending_lab_agrees_with_beam_theory_unless_the_brick_locks() -> TestResult {
    let mut lab = create("brick-bending")?;
    // The averaged brick stays within 7 % of beam theory at every bulk
    // modulus and keeps the volume of the bar.
    for (choice, ratio) in [(0.0, 1000.0), (1.0, 100.0), (2.0, 10.0), (3.0, 1.0)] {
        set_all(lab.as_mut(), &[("brick", 0.0), ("bulk", choice)])?;
        let theory = beam_deflection(0.05, ratio);
        expect(
            lab.as_ref(),
            "Deflection of the free end: beam theory",
            theory,
            1e-9,
        )?;
        let bricks = read(lab.as_ref(), "Deflection of the free end: bricks")?;
        assert!(
            (0.93..1.0).contains(&(bricks / theory)),
            "bulk ÷ shear {ratio}: {}",
            bricks / theory
        );
        expect(lab.as_ref(), "Volume ÷ volume at rest", 1.0, 1e-3)?;
    }
    // The pointwise brick is nearly as good while the material may change
    // volume, and worse with every step up in bulk modulus.
    let mut ratios = Vec::new();
    for (choice, ratio) in [(3.0, 1.0), (2.0, 10.0), (1.0, 100.0), (0.0, 1000.0)] {
        set_all(lab.as_mut(), &[("brick", 1.0), ("bulk", choice)])?;
        let bricks = read(lab.as_ref(), "Deflection of the free end: bricks")?;
        ratios.push(bricks / beam_deflection(0.05, ratio));
    }
    assert!(ratios[0] > 0.88, "{ratios:?}");
    assert!(
        ratios.windows(2).all(|pair| pair[1] < pair[0]),
        "{ratios:?}"
    );
    assert!(ratios[3] < 0.3, "{ratios:?}");
    // The plot holds the same eight comparisons.
    let frame = lab.frame();
    let averaged = series(&frame, "ratio", "one average")?;
    let pointwise = series(&frame, "ratio", "a volume ratio at each")?;
    assert!(averaged.iter().all(|p| (0.93..1.0).contains(&p[1])));
    assert!((pointwise[0][1] - ratios[3]).abs() < 1e-3 && pointwise[0][0] == 3.0);
    // A small deflection is in proportion to the load.
    set_all(
        lab.as_mut(),
        &[("brick", 0.0), ("bulk", 0.0), ("load", 0.01)],
    )?;
    let one = read(lab.as_ref(), "Deflection of the free end: bricks")?;
    lab.set("load", 0.02)?;
    let two = read(lab.as_ref(), "Deflection of the free end: bricks")?;
    assert!((two / one - 2.0).abs() < 0.01, "{}", two / one);
    // Play raises the load from zero to the value set.
    lab.set("load", 0.05)?;
    let settled = read(lab.as_ref(), "Deflection of the free end: bricks")?;
    for _ in 0..150 {
        lab.advance(1.0 / 60.0)?;
    }
    expect(lab.as_ref(), "Load on the free end", 0.05, 1e-12)?;
    expect(
        lab.as_ref(),
        "Deflection of the free end: bricks",
        settled,
        1e-3,
    )?;
    Ok(())
}

// ------------------------------------------------- finding the shape that balances

/// Potential energy of the one-variable lab's block in millijoules: shear
/// modulus × volume is 80 mJ, and the load is `load` newtons on 40 mm.
fn line_potential(stretch: f64, load: f64) -> f64 {
    80.0 * 0.5 * (stretch * stretch + 2.0 / stretch - 3.0) - 1000.0 * load * LENGTH * stretch
}

#[test]
fn newton_line_lab_reproduces_the_worked_example() -> TestResult {
    // A push of 4 N from the rest length. Slope 80 (λ − 1/λ²) + 160 = 160 mJ,
    // curvature 80 (1 + 2/λ³) = 240 mJ, so the full step is −2/3 and lands
    // at λ = 1/3, where the energy is 177.8 mJ: higher than the 160 mJ it
    // left. Half the step lands at 2/3 with 124.4 mJ.
    let mut lab = create("newton-one-variable")?;
    expect(lab.as_ref(), "Stretch ratio", 1.0, 1e-12)?;
    expect(lab.as_ref(), "Potential energy", 160.0, 1e-6)?;
    expect(lab.as_ref(), "Slope of the potential energy", 160.0, 1e-6)?;
    expect(
        lab.as_ref(),
        "Curvature of the potential energy",
        240.0,
        1e-3,
    )?;
    expect(
        lab.as_ref(),
        "Full Newton step: −slope ÷ curvature",
        -2.0 / 3.0,
        1e-6,
    )?;
    lab.advance(0.5)?;
    expect(lab.as_ref(), "Steps taken", 1.0, 1e-12)?;
    expect(lab.as_ref(), "Stretch ratio", 1.0 / 3.0, 1e-6)?;
    expect(lab.as_ref(), "Potential energy", 177.78, 0.01)?;
    expect(
        lab.as_ref(),
        "Rise in potential energy over the last step",
        17.78,
        0.01,
    )?;
    // With the line search the same step is halved once.
    lab.set("line-search", 1.0)?;
    lab.advance(0.5)?;
    expect(lab.as_ref(), "Stretch ratio", 2.0 / 3.0, 1e-6)?;
    expect(
        lab.as_ref(),
        "Share of the full step taken last",
        0.5,
        1e-12,
    )?;
    expect(lab.as_ref(), "Potential energy", 124.44, 0.01)?;
    // Both searches end at the same balance: λ − 1/λ² = −2 has the root
    // (√5 − 1)/2.
    let golden = 0.5 * (5.0_f64.sqrt() - 1.0);
    for choice in [0.0, 1.0] {
        lab.set("line-search", choice)?;
        lab.advance(20.0)?;
        expect(lab.as_ref(), "Stretch ratio", golden, 1e-8)?;
        assert!(lab.frame().notice.starts_with("Balanced after"));
    }
    Ok(())
}

#[test]
fn newton_line_lab_line_search_never_lets_the_energy_rise() -> TestResult {
    let mut lab = create("newton-one-variable")?;
    for (load, start) in [
        (-8.0, 1.0),
        (-4.0, 1.6),
        (4.0, 0.4),
        (2.0, 1.0),
        (-6.0, 1.0),
    ] {
        set_all(
            lab.as_mut(),
            &[("line-search", 1.0), ("load", load), ("start", start)],
        )?;
        let mut last = read(lab.as_ref(), "Potential energy")?;
        assert!((last - line_potential(start, load)).abs() < 1e-6);
        for _ in 0..30 {
            lab.advance(0.5)?;
            let now = read(lab.as_ref(), "Potential energy")?;
            assert!(
                now <= last + 1e-9,
                "load {load}: energy rose {last} → {now}"
            );
            last = now;
        }
        // The balance is where the closed-form slope λ − 1/λ² − load/(2 N)
        // vanishes.
        let root = bisect(|stretch| rubber_stress(stretch) - load / 2.0, 0.05, 3.0);
        expect(lab.as_ref(), "Stretch ratio", root, 1e-8)?;
        expect(
            lab.as_ref(),
            "Potential energy",
            line_potential(root, load),
            1e-6,
        )?;
    }
    // Without the line search a push of 6 N or more from the rest length
    // asks for a stretch of zero or less, and the lab stops and says so.
    set_all(
        lab.as_mut(),
        &[("line-search", 0.0), ("load", -6.0), ("start", 1.0)],
    )?;
    lab.advance(5.0)?;
    expect(lab.as_ref(), "Steps taken", 0.0, 1e-12)?;
    assert!(lab.frame().notice.contains("inside out"));
    Ok(())
}

#[test]
fn newton_lab_reproduces_the_worked_example() -> TestResult {
    // The relaxed block under 12 N is 49.6 mm long. Switching the fibres on
    // to 0.2 leaves 2.85 N unbalanced on the worst node; the search ends
    // with less than a millionth of a newton, at the 27.05 mm of the block
    // of the volume chapter.
    let mut lab = create("newton-steps")?;
    expect(lab.as_ref(), "Steps taken", 0.0, 1e-12)?;
    expect(lab.as_ref(), "Length", 49.6, 0.05)?;
    expect(lab.as_ref(), "Largest unbalanced force", 2.85, 0.01)?;
    // One press of Step is six frames, and one step of the search.
    for _ in 0..6 {
        lab.advance(0.5 / 6.0)?;
    }
    expect(lab.as_ref(), "Steps taken", 1.0, 1e-12)?;
    lab.advance(30.0)?;
    let steps = read(lab.as_ref(), "Steps taken")?;
    assert!((3.0..=20.0).contains(&steps), "{steps} steps");
    let residual = read(lab.as_ref(), "Largest unbalanced force")?;
    assert!(residual <= 1e-6, "{residual} N left unbalanced");
    expect(lab.as_ref(), "Length", 27.05, 0.03)?;
    expect(lab.as_ref(), "Width", 24.33, 0.03)?;
    assert!(lab.frame().notice.starts_with("Balanced after"));
    Ok(())
}

#[test]
fn newton_lab_energy_only_falls_and_the_answer_does_not_depend_on_the_start() -> TestResult {
    let mut lab = create("newton-steps")?;
    let mut lengths = Vec::new();
    for (start, activation, weight) in [
        (0.0, 0.2, 12.0),
        (1.0, 0.2, 12.0),
        (0.0, 1.0, 24.0),
        (1.0, 1.0, 4.0),
        (1.0, 0.05, 24.0),
    ] {
        set_all(
            lab.as_mut(),
            &[
                ("start", start),
                ("activation", activation),
                ("weight", weight),
            ],
        )?;
        let mut last = read(
            lab.as_ref(),
            "Potential energy: stored energy − weight × length",
        )?;
        for _ in 0..60 {
            lab.advance(0.5)?;
            let now = read(
                lab.as_ref(),
                "Potential energy: stored energy − weight × length",
            )?;
            // The line search accepts a step only if the potential falls.
            assert!(
                now <= last + 1e-9 * last.abs().max(1.0),
                "potential rose from {last} to {now} mJ"
            );
            last = now;
        }
        assert!(
            read(lab.as_ref(), "Largest unbalanced force")? <= 1e-6,
            "start {start}, activation {activation}, weight {weight} did not balance"
        );
        // The balanced length is the one the fibre curves give for a uniform
        // block that keeps its volume.
        let expected = bisect(
            |stretch| muscle_stress(stretch, activation) - weight / AREA,
            0.3,
            1.8,
        );
        expect(lab.as_ref(), "Length", 1000.0 * expected * LENGTH, 0.08)?;
        lengths.push(read(lab.as_ref(), "Length")?);
        // The plotted history has one point for the start and one per step.
        let steps = read(lab.as_ref(), "Steps taken")?;
        let history = series(&lab.frame(), "potential", "the search")?;
        assert_eq!(history.len() as f64, steps + 1.0);
    }
    // Two different starting shapes, one answer.
    assert!((lengths[0] - lengths[1]).abs() < 1e-6);
    Ok(())
}
