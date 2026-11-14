//! The laboratories of the chapters on bodies from surfaces, on fibres that
//! feel their own speed and on contact. Each lab is checked twice: its
//! readouts must reproduce the worked example of its chapter, and its
//! results must agree with an independent answer worked out here without
//! the lab's own code: a closed form, a conservation law, a second route to
//! the same shape, or the simulator's tissue code driven directly.
//!
//! The last section checks the numbers that the three chapters quote from
//! the simulator and that no laboratory shows.
//!
//! # How long the laboratories take in the browser
//!
//! The browser build has no direct solver, so every search for a balanced
//! shape there solves its linear systems by conjugate gradients. Measured
//! in the WebAssembly build under Node on the development machine, for the
//! body sizes the labs use:
//!
//! | Laboratory | Body | First picture | A change of a control |
//! |---|---|---|---|
//! | `lattice-from-surface` | 64 to 2,456 bricks, none solved | 30 ms | 15 to 60 ms; the muscle on 4 mm bricks 330 ms |
//! | `fibre-field` | 540 to 1,371 bricks; one potential each | 60 ms | first choice of a shape 90 to 240 ms; the threshold under 1 ms |
//! | `falling-side-block` | 16 bricks, 45 nodes | 15 ms | a time step 7 to 13 ms; one hard step above the limit 320 ms |
//! | `shortening-block` | 16 bricks, 45 nodes | 220 ms | a time step 5 ms; a new activation 210 ms |
//! | `ball-contact` | 216 bricks, 343 nodes | 250 ms | an indentation 130 to 350 ms; a penalty 100 ms |
//! | `cylinder-squeeze` | 2 × 32 bricks, 150 nodes | 130 ms | a quarter-millimetre of squeeze 30 ms; the whole range 300 ms |

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;
use std::f64::consts::PI;

use biomech::geometry::mesh::TriangleMesh;
use biomech::muscle::curves::{active_force_length, force_velocity, passive_force_length};
use biomech::muscle::unit::MuscleParameters;
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::newton::minimise;
use biomech::tissue::rate::{step, RateMuscleFibre};
use biomech::tissue::solid::{
    equilibrium, Element, Material, NewtonOptions, Solid, DEFAULT_MIN_FILL,
};
use biomech::tissue::sparse::{conjugate_gradient, Held};
use biomech::tissue::system::{NodeSpring, NodeSprings, System};
use biomech_labs::view::{Frame, Item, SeriesKind};
use biomech_labs::{create, Lab};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

/// Tissue of the labs: shear modulus of relaxed muscle and the bulk modulus
/// of the published biceps model, in pascals.
const SHEAR: f64 = 5.0e3;
const BULK: f64 = 1.0e7;
/// Greatest active fibre stress, and the force it gives on the example
/// block's cross-section of 4 cm².
const PEAK_STRESS: f64 = 3.0e5;
const STRONGEST: f64 = PEAK_STRESS * 4.0e-4;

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

/// Presses the viewer's Step button `presses` times.
fn press(lab: &mut dyn Lab, presses: usize) -> TestResult {
    let seconds = 6.0 * lab.describe().frame_seconds;
    for _ in 0..presses {
        lab.advance(seconds)?;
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

/// The value at `x` of a series of points in order of x, between its points.
fn between(points: &[[f64; 2]], x: f64) -> Result<f64, String> {
    points
        .windows(2)
        .find(|pair| pair[0][0] <= x && x <= pair[1][0])
        .map(|pair| {
            let share = (x - pair[0][0]) / (pair[1][0] - pair[0][0]);
            pair[0][1] + share * (pair[1][1] - pair[0][1])
        })
        .ok_or_else(|| format!("{x} lies outside the series"))
}

/// The surface a lab lists under `name`, as the simulator's own mesh.
fn asset_mesh(lab: &dyn Lab, name: &str) -> Result<TriangleMesh, Box<dyn Error>> {
    let asset = lab
        .assets()
        .into_iter()
        .find(|asset| asset.name == name)
        .ok_or_else(|| format!("no asset named {name}"))?;
    Ok(TriangleMesh::new(
        asset
            .vertices
            .iter()
            .map(|&[x, y, z]| Vector3::new(x, y, z))
            .collect(),
        asset.triangles,
    )?)
}

fn options(force_tolerance: f64) -> NewtonOptions {
    NewtonOptions {
        force_tolerance,
        max_iterations: 80,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

// ------------------------------------------------------ a shape on a lattice

#[test]
fn lattice_lab_reproduces_the_worked_example() -> TestResult {
    // A ball of radius 20 mm on bricks of 10 mm. The lattice is 4 × 4 × 4:
    // 64 bricks, 64 cm³ counted whole. A brick is wholly inside when its
    // farthest corner is: the 8 round the centre have theirs at √3 × 10 =
    // 17.3 mm, inside 20 mm; every other brick has a corner at 20 mm or
    // more along some axis and so is cut. The ball holds (4/3) π 2³ =
    // 33.51 cm³; the lab's ball, 3,968 flat triangles, holds 0.4% less.
    let lab = create("lattice-from-surface")?;
    let ball: f64 = 4.0 / 3.0 * PI * 2.0_f64.powi(3);
    expect(lab.as_ref(), "Lattice spacing", 10.0, 1e-12)?;
    expect(lab.as_ref(), "Bricks", 64.0, 0.0)?;
    expect(lab.as_ref(), "Bricks wholly inside the surface", 8.0, 0.0)?;
    expect(lab.as_ref(), "Bricks cut by the surface", 56.0, 0.0)?;
    expect(
        lab.as_ref(),
        "Volume of the bricks counted whole",
        64.0,
        1e-9,
    )?;
    let surface = read(lab.as_ref(), "Volume inside the surface")?;
    assert!(
        (surface - 33.376).abs() < 1e-3,
        "surface holds {surface} cm³"
    );
    assert!((surface / ball - 1.0).abs() < 5e-3);
    expect(
        lab.as_ref(),
        "Error of the bricks counted whole",
        100.0 * (64.0 / surface - 1.0),
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Error of the bricks counted whole",
        91.75,
        0.01,
    )?;
    expect(lab.as_ref(), "Volume by filled fractions", 33.607, 1e-3)?;
    expect(lab.as_ref(), "Error of the filled fractions", 0.692, 1e-3)?;
    // The eight corner bricks hold 1.6% of a brick each, less than the
    // minimum weight of 2%, which therefore adds 8 × (0.02 − 0.0157) cm³.
    expect(lab.as_ref(), "Smallest filled fraction", 0.01568, 1e-5)?;
    expect(
        lab.as_ref(),
        "Bricks filled less than the minimum weight of 0.02",
        8.0,
        0.0,
    )?;
    expect(lab.as_ref(), "Volume the minimum weight adds", 34.55, 0.01)?;

    // The filled fractions themselves, from a lattice built here: by the
    // ball's symmetry the bricks come in four kinds, and the chapter's sum
    // 8 × 1 + 24 × 0.8242 + 24 × 0.2376 + 8 × 0.0157 = 33.61 is theirs.
    let mesh = asset_mesh(lab.as_ref(), "ball")?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(0.01))?;
    let mut kinds = [(0_usize, 0.0_f64); 4];
    for cell in lattice.cells() {
        // How many of the brick's three grid coordinates are on the outside
        // (0 or 3): none for the centre bricks, three for the corners.
        let outer = cell.index.iter().filter(|&&i| i == 0 || i == 3).count();
        kinds[outer].0 += 1;
        kinds[outer].1 += cell.fill;
    }
    let mean = kinds.map(|(count, sum)| sum / count as f64);
    assert_eq!(kinds.map(|(count, _)| count), [8, 24, 24, 8]);
    for (found, expected) in mean.iter().zip([1.0, 0.8242, 0.2376, 0.0157]) {
        assert!((found - expected).abs() < 5e-4, "fractions {mean:?}");
    }
    let sum: f64 = kinds.iter().map(|(_, sum)| sum).sum();
    assert!((sum - 33.607).abs() < 1e-3, "fractions add up to {sum}");
    Ok(())
}

#[test]
fn lattice_lab_agrees_with_closed_forms_and_with_a_lattice_built_here() -> TestResult {
    // Independent of the lab: (1) the surfaces are what the lab says they
    // are, by their closed-form volumes: (4/3) π r³, π r² l, and for the
    // tube π r² times the length of its centre line (a quarter circle of
    // radius 60 mm), each within 0.7% for surfaces of flat triangles;
    // (2) every readout of volume is what a lattice built here from the
    // same surface gives; (3) the curves under the lab are that lattice's
    // numbers at every recorded spacing; (4) halving the spacing from 6 mm
    // to 3 mm at least halves the error of the filled fractions on every
    // shape (it falls with the square of the spacing on a smooth surface),
    // while bricks counted whole are still more than 15% out at 2 mm.
    let mut lab = create("lattice-from-surface")?;
    let closed_forms = [
        Some(4.0 / 3.0 * PI * 0.02_f64.powi(3)),
        Some(PI * 0.012 * 0.012 * 0.06),
        Some(PI * 0.012 * 0.012 * 0.06 * 0.5 * PI),
        None,
    ];
    let names = ["ball", "cylinder", "bent-tube", "biceps-long-head"];
    for (shape, (name, closed_form)) in names.iter().zip(closed_forms).enumerate() {
        let mesh = asset_mesh(lab.as_ref(), name)?;
        let exact = mesh.signed_volume();
        if let Some(closed_form) = closed_form {
            assert!(
                (exact / closed_form - 1.0).abs() < 7e-3,
                "{name} holds {exact} m³, closed form {closed_form} m³"
            );
        }
        lab.set("shape", shape as f64)?;
        for spacing in [12.0, 7.5, 5.0] {
            lab.set("spacing", spacing)?;
            let h = 1e-3 * spacing;
            let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(h))?;
            let bricks = lattice.cells().len();
            expect(lab.as_ref(), "Bricks", bricks as f64, 0.0)?;
            expect(lab.as_ref(), "Volume inside the surface", 1e6 * exact, 1e-9)?;
            expect(
                lab.as_ref(),
                "Volume of the bricks counted whole",
                1e6 * bricks as f64 * h.powi(3),
                1e-9,
            )?;
            expect(
                lab.as_ref(),
                "Volume by filled fractions",
                1e6 * lattice.filled_volume(),
                1e-9,
            )?;
            // What the minimum weight adds: (minimum − fraction) of a brick
            // for every brick emptier than the minimum.
            let added: f64 = lattice
                .cells()
                .iter()
                .map(|cell| (DEFAULT_MIN_FILL - cell.fill).max(0.0) * h.powi(3))
                .sum();
            expect(
                lab.as_ref(),
                "Volume the minimum weight adds",
                1e9 * added,
                1e-6,
            )?;
            // The filled fractions are within 1.5% of the closed form even
            // on the coarsest lattice; whole bricks are not within 25%.
            let filled = read(lab.as_ref(), "Error of the filled fractions")?;
            let whole = read(lab.as_ref(), "Error of the bricks counted whole")?;
            assert!(filled.abs() < 1.9 && whole > 25.0, "{name} at {spacing} mm");
        }
        let frame = lab.frame();
        let recorded_whole = series(&frame, "whole", "this shape")?;
        let recorded_filled = series(&frame, "filled", "this shape")?;
        assert_eq!(recorded_whole.len(), 10);
        for (whole, filled) in recorded_whole.iter().zip(&recorded_filled) {
            let h = 1e-3 * whole[0];
            let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(h))?;
            let counted = lattice.cells().len() as f64 * h.powi(3);
            assert!(
                (whole[1] - 100.0 * (counted / exact - 1.0)).abs() < 1e-3,
                "{name} at {} mm: recorded {}",
                whole[0],
                whole[1]
            );
            assert!(
                (filled[1] - 100.0 * (lattice.filled_volume() / exact - 1.0)).abs() < 1e-3,
                "{name} at {} mm: recorded {}",
                filled[0],
                filled[1]
            );
            assert!(whole[1] > 15.0);
        }
        let at = |spacing: f64| {
            recorded_filled
                .iter()
                .find(|point| point[0] == spacing)
                .map(|point| point[1])
                .ok_or("spacing not recorded")
        };
        assert!(at(3.0)? < 0.5 * at(6.0)?, "{name}");
    }
    Ok(())
}

#[test]
fn lattice_lab_draws_the_surface_or_the_staircase_and_refines_while_it_plays() -> TestResult {
    let mut lab = create("lattice-from-surface")?;
    let placed = |frame: &Frame| {
        frame
            .scene
            .iter()
            .filter(|item| matches!(item, Item::Asset { .. }))
            .count()
    };
    let meshes = |frame: &Frame| {
        frame
            .scene
            .iter()
            .filter(|item| matches!(item, Item::Mesh { .. }))
            .count()
    };
    // Filled fractions: the smooth surface inside the outline of its bricks.
    assert_eq!((placed(&lab.frame()), meshes(&lab.frame())), (1, 1));
    // Whole bricks: the staircase alone.
    lab.set("count", 1.0)?;
    assert_eq!((placed(&lab.frame()), meshes(&lab.frame())), (0, 1));
    // Play starts at the coarsest lattice and refines it to the finest.
    lab.advance(0.01)?;
    expect(lab.as_ref(), "Lattice spacing", 12.0, 1e-12)?;
    lab.advance(20.0)?;
    expect(lab.as_ref(), "Lattice spacing", 4.0, 1e-12)?;
    assert!(!lab.frame().notice.is_empty());
    lab.reset();
    expect(lab.as_ref(), "Lattice spacing", 10.0, 1e-12)?;
    Ok(())
}

#[test]
fn lattice_lab_reads_what_the_steps_of_the_chapter_quote() -> TestResult {
    let mut lab = create("lattice-from-surface")?;
    // The ball on 4 mm bricks: its emptiest brick holds a thousandth of a
    // brick, and 24 bricks are below the minimum weight.
    lab.set("spacing", 4.0)?;
    expect(lab.as_ref(), "Smallest filled fraction", 9.76e-4, 5e-7)?;
    expect(
        lab.as_ref(),
        "Bricks filled less than the minimum weight of 0.02",
        24.0,
        0.0,
    )?;
    // The bent tube on 5 mm bricks has a brick three billionths full.
    set_all(lab.as_mut(), &[("shape", 2.0), ("spacing", 5.0)])?;
    expect(lab.as_ref(), "Smallest filled fraction", 2.96e-9, 5e-12)?;
    // The long head of the biceps: the atlas surface with its repeated
    // vertices merged and two specks dropped, 1,416 triangles holding
    // 95.46 cm³. On 6 mm bricks it has 886 bricks, 184 of them whole,
    // holding 191.4 cm³ counted whole and 95.88 cm³ by filled fractions;
    // on 4 mm bricks, the finest the lab builds, 2,456 bricks.
    assert_eq!(
        asset_mesh(lab.as_ref(), "biceps-long-head")?
            .triangles()
            .len(),
        1416
    );
    set_all(lab.as_mut(), &[("shape", 3.0), ("spacing", 6.0)])?;
    expect(lab.as_ref(), "Bricks", 886.0, 0.0)?;
    expect(lab.as_ref(), "Bricks wholly inside the surface", 184.0, 0.0)?;
    expect(lab.as_ref(), "Volume inside the surface", 95.46, 5e-3)?;
    expect(
        lab.as_ref(),
        "Volume of the bricks counted whole",
        191.4,
        0.05,
    )?;
    expect(lab.as_ref(), "Volume by filled fractions", 95.88, 5e-3)?;
    lab.set("spacing", 4.0)?;
    expect(lab.as_ref(), "Bricks", 2456.0, 0.0)?;
    Ok(())
}

// ------------------------------------------------- fibres from the shape alone

#[test]
fn fibre_field_lab_reproduces_the_worked_example() -> TestResult {
    // A straight bar of radius 12 mm and length 60 mm held at potential 0
    // on one end and 1 on the other: the potential is distance ÷ length,
    // every fibre lies along the bar, and every cross-section is π × 12² =
    // 452.4 mm², above a quarter of itself, so nothing is tendon.
    let lab = create("fibre-field")?;
    expect(lab.as_ref(), "Length along the fibres", 60.0, 1e-6)?;
    expect(
        lab.as_ref(),
        "Largest cross-section",
        PI * 144.0,
        1e-3 * PI * 144.0,
    )?;
    expect(lab.as_ref(), "Tendon at the origin end", 0.0, 1e-9)?;
    expect(lab.as_ref(), "Muscle belly", 60.0, 1e-6)?;
    expect(lab.as_ref(), "Tendon at the insertion end", 0.0, 1e-9)?;
    expect(lab.as_ref(), "Bricks of tendon", 0.0, 0.0)?;
    expect(
        lab.as_ref(),
        "Greatest angle between a brick's fibre and the exact direction",
        0.0,
        1e-6,
    )?;
    let frame = lab.frame();
    for [distance, potential] in series(&frame, "potential", "potential")? {
        assert!((potential - distance / 60.0).abs() < 1e-9);
    }
    for [_, area] in series(&frame, "area", "cross-section")? {
        assert!((area / (PI * 144.0) - 1.0).abs() < 1e-3);
    }
    Ok(())
}

#[test]
fn fibre_field_lab_finds_the_thin_ends_of_a_bar_where_its_profile_says() -> TestResult {
    // The bar with thin ends: radius 5 mm for 20 mm, then growing by 7 mm
    // over 28 mm to 12 mm, a belly of 24 mm, and the same back down.
    //
    // Tendon is where the cross-section is below a quarter of π × 12²,
    // that is where the radius is below 6 mm: 4 mm up the taper, 24 mm
    // from each end, leaving a belly of 72 mm. At a half, the radius is
    // 12/√2 = 8.485 mm, 13.94 mm up the taper: 33.94 mm from each end.
    // The lab's bricks are 4 mm, and it must agree within a quarter of one.
    let mut lab = create("fibre-field")?;
    lab.set("shape", 1.0)?;
    expect(lab.as_ref(), "Tendon at the origin end", 24.0, 1.0)?;
    expect(lab.as_ref(), "Tendon at the insertion end", 24.0, 1.0)?;
    expect(lab.as_ref(), "Muscle belly", 72.0, 1.0)?;
    expect(lab.as_ref(), "Tendon at the origin end", 24.50, 0.01)?;
    expect(lab.as_ref(), "Muscle belly", 72.26, 0.01)?;
    expect(
        lab.as_ref(),
        "Largest cross-section",
        PI * 144.0,
        2e-3 * PI * 144.0,
    )?;
    expect(
        lab.as_ref(),
        "Cross-section below which the body is tendon",
        0.25 * PI * 144.0,
        0.2,
    )?;
    let frame = lab.frame();
    // The potential by the rule that the same flow crosses every section,
    // so that the potential falls along the bar in proportion to 1 ÷ area.
    // Summing length ÷ area: an end 20 ÷ (π 5²) = 0.2546, a taper
    // (4/π)(1/5 − 1/12) = 0.1485, the belly 24 ÷ (π 12²) = 0.0531; in all
    // 0.8594. The potential is therefore 0.2546 ÷ 0.8594 = 0.296 where the
    // thin end stops, and 0.469 where the belly begins.
    let end = 20.0 / (PI * 25.0);
    let taper = 4.0 / PI * (1.0 / 5.0 - 1.0 / 12.0);
    let belly = 24.0 / (PI * 144.0);
    let total = 2.0 * (end + taper) + belly;
    assert!((total - 0.8594).abs() < 1e-4);
    let potential = series(&frame, "potential", "potential")?;
    assert!((between(&potential, 20.0)? - end / total).abs() < 0.01);
    assert!((between(&potential, 48.0)? - (end + taper) / total).abs() < 0.012);
    // The thin end's own section, π × 5² = 78.5 mm², within 1%.
    let area = series(&frame, "area", "cross-section")?;
    assert!((between(&area, 10.0)? / (PI * 25.0) - 1.0).abs() < 0.01);

    lab.set("threshold", 0.5)?;
    expect(lab.as_ref(), "Tendon at the origin end", 33.94, 1.0)?;
    expect(lab.as_ref(), "Tendon at the insertion end", 33.94, 1.0)?;
    Ok(())
}

#[test]
fn fibre_field_lab_follows_a_bend_and_reports_the_muscle_the_chapter_quotes() -> TestResult {
    // A tube bent through a right angle on an arc of radius 60 mm: the
    // exact fibre at any point is the tangent of the circle through it
    // round the bend's axis, the sections are π × 12² and the centre line
    // is (π/2) × 60 = 94.25 mm long. On 4 mm bricks: every brick's fibre
    // within 2.5° of the tangent, the length within 0.1%, every slice's
    // section within 0.5%.
    let mut lab = create("fibre-field")?;
    lab.set("shape", 2.0)?;
    let worst = read(
        lab.as_ref(),
        "Greatest angle between a brick's fibre and the exact direction",
    )?;
    assert!(worst > 0.0 && worst < 2.5, "worst angle {worst}°");
    expect(lab.as_ref(), "Length along the fibres", 30.0 * PI, 0.1)?;
    expect(lab.as_ref(), "Bricks of tendon", 0.0, 0.0)?;
    for [_, area] in series(&lab.frame(), "area", "cross-section")? {
        assert!((area / (PI * 144.0) - 1.0).abs() < 5e-3);
    }

    // The long head of the biceps from the atlas on 5 mm bricks, as the
    // chapter quotes it: with a quarter as the threshold, 123.9 mm of
    // tendon at the shoulder end, a belly of 161.1 mm and 92.4 mm of
    // tendon at the elbow end, 377.4 mm in all. The surface is the atlas
    // file with its repeated vertices merged and two specks dropped: 1,416
    // triangles.
    lab.set("shape", 3.0)?;
    assert_eq!(
        asset_mesh(lab.as_ref(), "biceps-long-head")?
            .triangles()
            .len(),
        1416
    );
    expect(lab.as_ref(), "Length along the fibres", 377.4, 0.05)?;
    expect(lab.as_ref(), "Largest cross-section", 744.5, 0.05)?;
    expect(lab.as_ref(), "Tendon at the origin end", 123.9, 0.05)?;
    expect(lab.as_ref(), "Muscle belly", 161.1, 0.05)?;
    expect(lab.as_ref(), "Tendon at the insertion end", 92.4, 0.05)?;
    // The three parts are the whole, and a higher threshold calls more of
    // the body tendon. The chapter quotes the two tendons at a tenth and at
    // a half, and their sum at 0.3 beside cadaver arms: 224.9 mm.
    let quoted = [
        (0.1, [111.3, 73.3]),
        (0.25, [123.9, 92.4]),
        (0.3, [129.6, 95.3]),
        (0.5, [142.0, 111.6]),
    ];
    let mut tendon = 0.0;
    for (threshold, [origin_end, insertion_end]) in quoted {
        lab.set("threshold", threshold)?;
        expect(lab.as_ref(), "Tendon at the origin end", origin_end, 0.05)?;
        expect(
            lab.as_ref(),
            "Tendon at the insertion end",
            insertion_end,
            0.05,
        )?;
        let parts = read(lab.as_ref(), "Tendon at the origin end")?
            + read(lab.as_ref(), "Muscle belly")?
            + read(lab.as_ref(), "Tendon at the insertion end")?;
        assert!((parts - read(lab.as_ref(), "Length along the fibres")?).abs() < 1e-9);
        let now = parts - read(lab.as_ref(), "Muscle belly")?;
        assert!(now > tendon, "threshold {threshold}: tendon {now} mm");
        tendon = now;
        if threshold == 0.3 {
            assert!((now - 224.9).abs() < 0.05, "tendon {now} mm");
        }
    }
    // Play raises the threshold from the smallest to the largest value.
    lab.advance(0.01)?;
    expect(
        lab.as_ref(),
        "Tendon below this fraction of the largest cross-section",
        0.05,
        1e-9,
    )?;
    lab.advance(30.0)?;
    expect(
        lab.as_ref(),
        "Tendon below this fraction of the largest cross-section",
        0.95,
        1e-9,
    )?;
    Ok(())
}

// --------------------------------------------- fibres that feel their own speed

/// Slope of the fibres' stress with stretch when held still, and the rise of
/// their stress for each unit of stretch rate per second, both per unit of
/// peak stress, at normalised length `length` and full activation.
fn fibre_slopes(length: f64) -> (f64, f64) {
    let (active, active_slope) = active_force_length(length);
    let (_, passive_slope) = passive_force_length(length, 0.6);
    (
        active_slope + passive_slope,
        active * force_velocity(0.0).1 / 10.0,
    )
}

#[test]
fn falling_side_lab_reproduces_the_worked_example() -> TestResult {
    // Fully active fibres at 1.3 of their optimal length: length factor
    // 0.5812 with slope −2.1553, passive slope 0.9023, so the stress falls
    // with stretch at 1.2530 peak stresses per unit of stretch. The speed
    // factor's slope at rest is 2.4511, and the greatest shortening
    // velocity 10 per second, so the stress rises by 0.5812 × 2.4511 ÷ 10 =
    // 0.14246 peak stresses for each unit of stretch rate. The limit is
    // their ratio, 0.14246 ÷ 1.2530 = 0.1137 s, and a step of 10 ms
    // multiplies an unevenness by 1 ÷ (1 − 10 ÷ 113.7) = 1.0964.
    let (slope, resistance) = fibre_slopes(1.3);
    assert!((active_force_length(1.3).0 - 0.5812).abs() < 5e-5);
    assert!((slope + 1.2530).abs() < 5e-5 && (resistance - 0.14246).abs() < 5e-6);
    assert!((force_velocity(0.0).1 - 2.4511).abs() < 5e-5);
    let limit = resistance / -slope;
    let mut lab = create("falling-side-block")?;
    expect(
        lab.as_ref(),
        "Longest time step with a single answer, fibres alone",
        1e3 * limit,
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Longest time step with a single answer, fibres alone",
        113.7,
        0.05,
    )?;
    expect(
        lab.as_ref(),
        "The same ratio in the two-part model",
        1.0 / (1.0 - 0.01 / limit),
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "The same ratio in the two-part model",
        1.0964,
        5e-5,
    )?;
    // The one-dimensional muscle held still at this length:
    // 120 × (0.5812 + 0.1353) + 5 kPa × 4 cm² × (1.3 − 1/1.69) = 87.39 N.
    expect(
        lab.as_ref(),
        "One-dimensional muscle held still at this length",
        STRONGEST * (active_force_length(1.3).0 + passive_force_length(1.3, 0.6).0)
            + SHEAR * 4.0e-4 * (1.3 - 1.0 / 1.69),
        1e-9,
    )?;
    // Relaxed, the two halves are alike.
    expect(lab.as_ref(), "Unevenness", 0.0, 1e-9)?;
    // Ten steps of 10 ms, then twenty, then thirty: the halves drift apart
    // as the chapter says, and the pull stays at the one-dimensional
    // muscle's within 0.4 N.
    for (presses, near, far) in [
        (10, 1.2965, 1.3027),
        (10, 1.2895, 1.3098),
        (10, 1.2733, 1.3260),
    ] {
        press(lab.as_mut(), presses)?;
        expect(
            lab.as_ref(),
            "Fibre length ÷ optimal, near half",
            near,
            1e-4,
        )?;
        expect(lab.as_ref(), "Fibre length ÷ optimal, far half", far, 1e-4)?;
        expect(lab.as_ref(), "Pull on the plates", 87.39, 0.6)?;
    }
    expect(lab.as_ref(), "Time since switch-on", 300.0, 1e-9)?;
    // By then each step multiplies the unevenness by the two-part model's
    // factor, within half a percent.
    expect(lab.as_ref(), "Unevenness now ÷ one step ago", 1.0964, 5e-3)?;
    Ok(())
}

#[test]
fn falling_side_lab_jumps_above_the_limit_and_stays_even_where_fibres_stiffen() -> TestResult {
    // (1) A step of 150 ms, longer than the limit of 113.7 ms: one step
    // takes the halves to 1.212 and 1.384, an unevenness of 0.086, where
    // the first 10 ms step makes one of 0.0002; and the search has to fall
    // back on the repaired stiffness, which it never does below the limit
    // once the block has been switched on.
    let mut lab = create("falling-side-block")?;
    press(lab.as_mut(), 1)?;
    let small = read(lab.as_ref(), "Unevenness")?;
    assert!(small > 0.0 && small < 5e-4, "first 10 ms step: {small}");
    for _ in 0..20 {
        press(lab.as_mut(), 1)?;
        expect(
            lab.as_ref(),
            "Of those, steps that needed the repaired stiffness",
            0.0,
            0.0,
        )?;
    }
    lab.set("step", 150.0)?;
    assert!(lab.frame().notice.contains("longer than the limit"));
    press(lab.as_mut(), 1)?;
    expect(
        lab.as_ref(),
        "Fibre length ÷ optimal, near half",
        1.2118,
        2e-3,
    )?;
    expect(
        lab.as_ref(),
        "Fibre length ÷ optimal, far half",
        1.3838,
        2e-3,
    )?;
    assert!(read(lab.as_ref(), "Unevenness")? > 100.0 * small);
    assert!(
        read(
            lab.as_ref(),
            "Of those, steps that needed the repaired stiffness"
        )? >= 1.0
    );

    // (2) Below optimal length (0.9) the fibres stiffen with stretch: no
    // limit, and even with a step of 200 ms the unevenness settles at the
    // small value at which the two halves pull alike, the stronger half
    // 0.006 shorter than the weaker. Two separate halves in a row would
    // settle further apart, at half the difference in active stress over
    // the slope of the stress, ½ × 0.01 × f_l(0.9) ÷ slope = 0.0046; in
    // the block the halves also hold each other's width where they meet.
    set_all(lab.as_mut(), &[("length", 0.9), ("step", 200.0)])?;
    assert!(read(
        lab.as_ref(),
        "Longest time step with a single answer, fibres alone"
    )
    .is_err());
    press(lab.as_mut(), 60)?;
    assert!(lab.frame().notice.contains("stopped changing"));
    let (slope, _) = fibre_slopes(0.9);
    let apart = 0.5 * 0.01 * active_force_length(0.9).0 / slope;
    assert!(slope > 0.0 && (apart - 0.0046).abs() < 1e-4);
    expect(lab.as_ref(), "Unevenness", 0.0032, 2e-4)?;
    assert!(read(lab.as_ref(), "Unevenness")? < apart);

    // (3) Far beyond optimal length (1.5) the passive fibres stiffen faster
    // than the active ones weaken, and again any step will do.
    lab.set("length", 1.5)?;
    press(lab.as_mut(), 30)?;
    assert!(read(lab.as_ref(), "Unevenness")?.abs() < 1e-3);
    Ok(())
}

/// Whether the stiffness of `solid` in shape `x`, over a time step of
/// `time_step` seconds that begins in that same shape, is positive definite
/// on the free coordinates: conjugate gradients on an arbitrary right-hand
/// side meet no direction of negative curvature.
fn step_stiffness_is_positive(
    solid: &Solid,
    x: &[Vector3<f64>],
    held: &[Held],
    time_step: f64,
) -> Result<bool, Box<dyn Error>> {
    let history = solid.fibre_history(x, time_step)?;
    let mut stiffness = solid.stiffness_pattern();
    solid.assemble_over_step(x, &[1.0], &history, Some(&mut stiffness))?;
    let rhs: Vec<Vector3<f64>> = (0..x.len())
        .map(|n| {
            let n = n as f64;
            Vector3::new((1.3 * n).sin(), (2.1 * n).cos(), (0.7 * n).sin())
        })
        .collect();
    let (_, report) = conjugate_gradient(&stiffness, &rhs, held, 1e-12, 5_000);
    Ok(!report.truncated)
}

#[test]
fn the_block_of_bricks_loses_its_single_answer_a_little_before_its_fibres_alone() -> TestResult {
    // The lab's block built here: 40 × 20 × 20 mm in 4 × 2 × 2 bricks,
    // fibres along its length, held between plates at 1.3 of optimal
    // length, evenly and fully switched on and stepped until it has
    // settled. The longest step for which its stiffness is still positive
    // definite, by bisection: 98 ms, 14% short of the fibres' own 113.7 ms.
    // (The stresses already in the tissue shift the block's limit.)
    let law = RateMuscleFibre {
        fibre: MuscleFibre {
            peak_stress: PEAK_STRESS,
            reference_norm_length: 1.0,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        },
        max_shortening_velocity: 10.0,
    };
    let solid = Solid::block(
        Vector3::new(0.0, -0.01, -0.01),
        Vector3::new(0.04, 0.02, 0.02),
        [4, 2, 2],
        Material {
            shear_modulus: SHEAR,
            bulk_modulus: 1.0e8,
            fibre_law: Some(Box::new(law)),
        },
        Vector3::x(),
    )?;
    let held: Vec<Held> = solid
        .reference()
        .iter()
        .map(|p| {
            [
                p.x == 0.0 || (p.x - 0.04).abs() < 1e-12,
                p.y.abs() < 1e-12,
                p.z.abs() < 1e-12,
            ]
        })
        .collect();
    let loads = vec![Vector3::zeros(); solid.node_count()];
    let mut x: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| Vector3::new(1.3 * p.x, p.y / 1.3_f64.sqrt(), p.z / 1.3_f64.sqrt()))
        .collect();
    let report = equilibrium(&solid, &mut x, &held, &loads, &[0.0], &options(1e-8))?;
    assert!(report.converged, "{report:?}");
    for _ in 0..20 {
        let history = solid.fibre_history(&x, 0.01)?;
        let report = step(
            &solid,
            &history,
            &mut x,
            &held,
            &loads,
            &[1.0],
            &options(1e-8),
        )?;
        assert!(report.converged, "{report:?}");
    }
    let (mut low, mut high) = (1e-3, 1.0);
    assert!(step_stiffness_is_positive(&solid, &x, &held, low)?);
    assert!(!step_stiffness_is_positive(&solid, &x, &held, high)?);
    for _ in 0..30 {
        let middle = (low * high).sqrt();
        if step_stiffness_is_positive(&solid, &x, &held, middle)? {
            low = middle;
        } else {
            high = middle;
        }
    }
    let fibres = law
        .critical_time_step(1.3, 0.0, 1.0)
        .ok_or("no limit on the falling side")?;
    assert!((fibres - 0.1137).abs() < 5e-5);
    assert!((low - 0.098).abs() < 1.5e-3, "block limit {low} s");
    Ok(())
}

/// Force of the one-dimensional muscle with the example block's parameters
/// (maximum isometric force 120 N, optimal fibre length 40 mm, greatest
/// shortening velocity 10 lengths per second, a tendon too short and stiff
/// to matter), plus the pull of the block's ground substance.
fn one_dimensional_pull(
    stretch: f64,
    velocity: f64,
    activation: f64,
) -> Result<f64, Box<dyn Error>> {
    let slack = 0.01;
    let unit = MuscleParameters::new(STRONGEST, 0.04, slack, 0.0);
    let state = unit.rigid_tendon(
        slack + stretch * 0.04,
        velocity * unit.max_contraction_velocity * 0.04,
        activation,
    )?;
    Ok(state.tendon_force + SHEAR * 4.0e-4 * (stretch - stretch.powi(-2)))
}

#[test]
fn shortening_lab_reproduces_the_worked_example() -> TestResult {
    // The block shortened at a quarter of its greatest speed: the far plate
    // moves at 0.25 × 10 × 40 mm = 100 mm/s, 1 mm in each step of 10 ms,
    // from 44 mm to 40 mm in four steps. There the length factor is 1, the
    // speed factor 0.4708 and the passive factor 0.0182, so the
    // one-dimensional muscle pulls 120 × (0.4708 + 0.0182) = 58.69 N. The
    // block pulls the same within 0.01 N.
    let mut lab = create("shortening-block")?;
    assert!((force_velocity(-0.25).0 - 0.4708).abs() < 5e-5);
    assert!((passive_force_length(1.0, 0.6).0 - 0.0182).abs() < 5e-5);
    expect(
        lab.as_ref(),
        "Block length ÷ optimal fibre length",
        1.1,
        1e-12,
    )?;
    // Held still at 1.1 the block pulls as the one-dimensional muscle
    // does there: 119.2 N.
    expect(lab.as_ref(), "Pull of the block", 119.2, 0.05)?;
    press(lab.as_mut(), 4)?;
    expect(lab.as_ref(), "Steps taken by the plate", 4.0, 0.0)?;
    expect(lab.as_ref(), "Speed of the far plate", -100.0, 1e-9)?;
    expect(
        lab.as_ref(),
        "Block length ÷ optimal fibre length",
        1.0,
        1e-12,
    )?;
    expect(
        lab.as_ref(),
        "One-dimensional muscle at this length and speed",
        STRONGEST * (force_velocity(-0.25).0 + passive_force_length(1.0, 0.6).0),
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "One-dimensional muscle at this length and speed",
        58.69,
        5e-3,
    )?;
    expect(lab.as_ref(), "Pull of the block", 58.69, 0.01)?;
    // Its bricks' fibres are as long as the block.
    expect(
        lab.as_ref(),
        "Mean fibre length in the bricks ÷ optimal",
        1.0,
        5e-4,
    )?;
    press(lab.as_mut(), 10)?;
    expect(lab.as_ref(), "Steps taken by the plate", 8.0, 0.0)?;
    expect(
        lab.as_ref(),
        "Block length ÷ optimal fibre length",
        0.9,
        1e-12,
    )?;
    assert!(!lab.frame().notice.is_empty());
    Ok(())
}

#[test]
fn shortening_lab_follows_the_one_dimensional_muscle_at_every_speed() -> TestResult {
    // The one-dimensional muscle model itself (not the lab's copy of its
    // curves), with the block's parameters, at the block's length, speed
    // and activation after every step of the plate. From the second step
    // on the two agree within 0.25% of the maximum isometric force, for
    // shortening and lengthening up to 0.6 of the greatest speed and for
    // full and half activation; the first step, in which the speed jumps,
    // within 0.5%.
    let mut lab = create("shortening-block")?;
    let mut worst: f64 = 0.0;
    for activation in [1.0, 0.5] {
        lab.set("activation", activation)?;
        for velocity in [-0.6, -0.3, -0.1, 0.0, 0.1, 0.3, 0.6] {
            lab.set("velocity", velocity)?;
            for count in 1..=8 {
                press(lab.as_mut(), 1)?;
                let length = read(lab.as_ref(), "Block length ÷ optimal fibre length")?;
                assert!((length - (1.0 + velocity * 0.1 * f64::from(count - 4))).abs() < 1e-9);
                let expected = one_dimensional_pull(length, velocity, activation)?;
                expect(
                    lab.as_ref(),
                    "One-dimensional muscle at this length and speed",
                    expected,
                    1e-6,
                )?;
                let difference =
                    (read(lab.as_ref(), "Pull of the block")? - expected).abs() / STRONGEST;
                if count == 1 {
                    assert!(difference < 5e-3, "first step differs by {difference}");
                } else {
                    worst = worst.max(difference);
                }
            }
        }
        // The curve under the lab: the block as it passes its optimal
        // length at seven speeds, each within 0.25% of the one-dimensional
        // muscle there.
        for [velocity, pull] in series(&lab.frame(), "curve", "the block")? {
            let expected = one_dimensional_pull(1.0, velocity, activation)?;
            assert!(
                (pull - expected).abs() < 2.5e-3 * STRONGEST,
                "{velocity}: {pull} N against {expected} N"
            );
        }
    }
    assert!(worst < 2.5e-3, "largest difference {worst} of the maximum");
    Ok(())
}

// ------------------------------------------------------- tissues that touch

/// Hertz's force, in newtons, for a rigid ball of radius `radius` pressed
/// `indentation` into a flat body with the labs' shear and bulk moduli:
/// (4/3) E* √R δ^(3/2), with E* = E ÷ (1 − ν²) (source
/// `bower-solids-contact`).
fn hertz_force(radius: f64, indentation: f64) -> f64 {
    let young = 9.0 * BULK * SHEAR / (3.0 * BULK + SHEAR);
    let poisson = (3.0 * BULK - 2.0 * SHEAR) / (2.0 * (3.0 * BULK + SHEAR));
    4.0 / 3.0 * young / (1.0 - poisson * poisson) * radius.sqrt() * indentation.powf(1.5)
}

#[test]
fn ball_lab_reproduces_the_worked_example() -> TestResult {
    // A ball of radius 40 mm pressed 1 mm into tissue with μ = 5 kPa and
    // κ = 10 MPa. Young's modulus 9κμ ÷ (3κ + μ) = 14.9975 kPa, Poisson's
    // ratio 0.49975, so E* = 14.9975 ÷ (1 − 0.49975²) = 19.99 kPa. Radius
    // of the contact √(40 × 1) = 6.325 mm; force (4/3) × 19.99 kPa ×
    // √0.04 m × (0.001 m)^1.5 = 168.6 mN; peak pressure 3 × 168.6 mN ÷
    // (2π × 6.325² mm²) = 2.012 kPa. A penalty of 40 kPa per millimetre
    // lets that pressure in by 2.012 ÷ 40 = 0.050 mm.
    let lab = create("ball-contact")?;
    let force = hertz_force(0.04, 0.001);
    assert!((1e3 * force - 168.6).abs() < 0.05);
    expect(lab.as_ref(), "Ball pressed in by", 1.0, 1e-12)?;
    expect(
        lab.as_ref(),
        "Hertz's force for this indentation",
        1e3 * force,
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Radius of the contact by Hertz's law",
        40.0_f64.sqrt(),
        1e-9,
    )?;
    let peak = 3.0 * force / (2.0 * PI * 0.04 * 0.001);
    expect(
        lab.as_ref(),
        "Peak pressure by Hertz's law",
        1e-3 * peak,
        1e-9,
    )?;
    expect(lab.as_ref(), "Peak pressure by Hertz's law", 2.012, 5e-4)?;
    expect(lab.as_ref(), "Penalty stiffness", 40.0, 1e-12)?;
    expect(
        lab.as_ref(),
        "Overlap the penalty allows at that peak pressure",
        0.0503,
        5e-5,
    )?;
    // What the block of 216 bricks does: 182.0 mN, 8% more than Hertz's
    // law, with its surface up to 0.091 mm inside the ball.
    expect(lab.as_ref(), "Force of the block on the ball", 182.0, 0.1)?;
    expect(lab.as_ref(), "Force ÷ Hertz's force", 1.080, 1e-3)?;
    expect(lab.as_ref(), "Deepest overlap found", 0.0908, 5e-4)?;
    // The recorded comparison on larger blocks, as measured natively.
    let frame = lab.frame();
    let recorded: Vec<_> = frame
        .plots
        .iter()
        .filter(|plot| plot.name == "hertz")
        .flat_map(|plot| &plot.series)
        .filter(|series| series.kind == SeriesKind::Measured)
        .map(|series| series.points.clone())
        .collect();
    assert_eq!(
        recorded,
        [
            vec![[6.0, 1.092], [8.0, 1.068], [12.0, 1.044]],
            vec![[6.0, 1.069]]
        ]
    );
    Ok(())
}

#[test]
fn ball_lab_trades_overlap_against_stiffness_and_forgets_how_it_was_loaded() -> TestResult {
    let mut lab = create("ball-contact")?;
    // (1) A stiffer penalty lets the surface less far into the ball and
    // carries more force; none of them lets it in by more than the allowed
    // overlap plus what a 4 mm brick edge bows away from a ball of radius
    // 40 mm, 4² ÷ (8 × 40) = 0.05 mm.
    let mut last = (f64::INFINITY, 0.0);
    for (penalty, deepest) in [(20.0, 0.121), (40.0, 0.091), (80.0, 0.068), (200.0, 0.043)] {
        lab.set("penalty", penalty)?;
        let found = read(lab.as_ref(), "Deepest overlap found")?;
        let force = read(lab.as_ref(), "Force of the block on the ball")?;
        let allowed = read(
            lab.as_ref(),
            "Overlap the penalty allows at that peak pressure",
        )?;
        assert!((found - deepest).abs() < 1e-3, "{penalty}: {found} mm");
        assert!(found < last.0 && force > last.1);
        assert!(found > allowed && found < allowed + 0.05);
        last = (found, force);
    }
    lab.set("penalty", 40.0)?;
    // (2) The force rises faster than the indentation, as Hertz's law says
    // it must (as its power 3/2), and stays within 20% of the law over the
    // whole range; where the contact is small beside the block, within 10%.
    let mut forces = Vec::new();
    for depth in [0.5, 1.0, 2.0] {
        lab.set("indentation", depth)?;
        let force = read(lab.as_ref(), "Force of the block on the ball")?;
        let ratio = force / (1e3 * hertz_force(0.04, 1e-3 * depth));
        expect(lab.as_ref(), "Force ÷ Hertz's force", ratio, 1e-9)?;
        assert!((ratio - 1.0).abs() < if depth < 1.5 { 0.1 } else { 0.2 });
        forces.push(force);
    }
    assert!(forces[1] / forces[0] > 2.0 && forces[2] / forces[1] > 2.0);
    for (found, quoted) in forces.iter().zip([65.0, 182.0, 559.4]) {
        assert!((found - quoted).abs() < 0.1, "{found} mN");
    }
    // (3) Elastic and without friction, the block keeps no memory: back at
    // 1 mm after 2 mm and 0.2 mm, the force is the first one again, as
    // closely as each search balances the block (a ten-thousandth of
    // Hertz's force, 0.02 mN).
    set_all(lab.as_mut(), &[("indentation", 0.2), ("indentation", 1.0)])?;
    expect(
        lab.as_ref(),
        "Force of the block on the ball",
        forces[1],
        0.02,
    )?;
    // (4) Play presses the ball in from nothing, a tenth of a millimetre
    // at a time, and stops at the indentation set.
    press(lab.as_mut(), 3)?;
    expect(lab.as_ref(), "Ball pressed in by", 0.3, 1e-9)?;
    press(lab.as_mut(), 20)?;
    expect(lab.as_ref(), "Ball pressed in by", 1.0, 1e-9)?;
    expect(
        lab.as_ref(),
        "Force of the block on the ball",
        forces[1],
        0.02,
    )?;
    let trace = series(&lab.frame(), "force", "this block")?;
    assert_eq!(trace.len(), 10);
    assert!(trace.windows(2).all(|pair| pair[1][1] > pair[0][1]));
    Ok(())
}

#[test]
fn cylinder_lab_reproduces_the_worked_example() -> TestResult {
    // Two cylinders 20 mm across between plates 1 mm closer than their
    // combined height. Each loses 0.46 mm of height and gains 0.14 mm of
    // width; the plates and the contact each carry 18.16 mN.
    let lab = create("cylinder-squeeze")?;
    expect(
        lab.as_ref(),
        "Plates closer than the cylinders' height by",
        1.0,
        1e-12,
    )?;
    expect(
        lab.as_ref(),
        "Overlap still allowed between the cylinders",
        0.0,
        0.0,
    )?;
    expect(
        lab.as_ref(),
        "Force of the lower cylinder on the lower plate",
        18.16,
        5e-3,
    )?;
    expect(
        lab.as_ref(),
        "Height of the lower cylinder at mid-length",
        19.536,
        1e-3,
    )?;
    expect(
        lab.as_ref(),
        "Width of the lower cylinder at mid-length",
        20.136,
        1e-3,
    )?;
    expect(
        lab.as_ref(),
        "Deepest overlap between the cylinders",
        0.032,
        1e-3,
    )?;
    expect(lab.as_ref(), "Deepest overlap with a plate", 0.034, 1e-3)?;
    Ok(())
}

#[test]
fn cylinder_lab_balances_its_forces_and_reaches_one_shape_by_two_routes() -> TestResult {
    let mut lab = create("cylinder-squeeze")?;
    let mut last = 0.0;
    let mut final_shapes = Vec::new();
    for squeeze in [0.5, 1.0, 2.0, 3.0] {
        lab.set("squeeze", squeeze)?;
        let frame = lab.frame();
        let on_lower = readout(&frame, "Force of the lower cylinder on the lower plate")?;
        let across = readout(
            &frame,
            "Force of the lower cylinder on the upper, across their contact",
        )?;
        let on_upper = readout(&frame, "Force of the upper cylinder on the upper plate")?;
        // Each cylinder is in balance, so the three forces are one force
        // (to a millionth), and it grows with the squeeze.
        assert!(
            (across / on_lower - 1.0).abs() < 1e-6,
            "{across} {on_lower}"
        );
        assert!((on_upper / on_lower - 1.0).abs() < 1e-6);
        assert!(on_lower > last);
        last = on_lower;
        // The arrangement is its own mirror image in the plane where the
        // cylinders meet: both are flattened and widened alike.
        let lower = readout(&frame, "Height of the lower cylinder at mid-length")?;
        let upper = readout(&frame, "Height of the upper cylinder at mid-length")?;
        assert!((lower - upper).abs() < 1e-6);
        assert!(
            (readout(&frame, "Width of the lower cylinder at mid-length")?
                - readout(&frame, "Width of the upper cylinder at mid-length")?)
            .abs()
                < 1e-6
        );
        // The plates are 40 mm less the squeeze apart. The two heights add
        // up to that plus the overlaps the penalty lets in at the plates
        // and between the cylinders, each below 0.1 mm.
        let overlaps = 2.0 * readout(&frame, "Deepest overlap with a plate")?
            + readout(&frame, "Deepest overlap between the cylinders")?;
        assert!(overlaps < 0.3);
        assert!(
            (lower + upper - (40.0 - squeeze) - overlaps).abs() < 0.08,
            "heights {lower} and {upper} mm at a squeeze of {squeeze} mm"
        );
        final_shapes.push((squeeze, on_lower, lower));
    }
    for (found, quoted) in final_shapes.iter().zip([8.89, 18.16, 50.91, 83.95]) {
        assert!((found.1 - quoted).abs() < 0.01, "{} mN", found.1);
    }

    // The second route: the cylinders start overlapping by the whole
    // squeeze between plates that are already closed, and the overlap that
    // the contact lets be is reduced to nothing in steps of a quarter of a
    // millimetre. Nothing is pushed apart at once: after the first step the
    // force is a small part of the final one. The end is the shape the
    // closing plates gave, to a millionth of the force and a nanometre.
    lab.set("start", 1.0)?;
    for &(squeeze, force, height) in &final_shapes {
        lab.set("squeeze", squeeze)?;
        let stages = (squeeze / 0.25).round() as usize;
        press(lab.as_mut(), 1)?;
        expect(
            lab.as_ref(),
            "Overlap still allowed between the cylinders",
            squeeze - 0.25,
            1e-9,
        )?;
        if stages > 2 {
            let first = read(
                lab.as_ref(),
                "Force of the lower cylinder on the lower plate",
            )?;
            assert!(first > 0.0 && first < 0.6 * force);
        }
        press(lab.as_mut(), stages)?;
        expect(
            lab.as_ref(),
            "Overlap still allowed between the cylinders",
            0.0,
            0.0,
        )?;
        expect(
            lab.as_ref(),
            "Force of the lower cylinder on the lower plate",
            force,
            1e-6 * force,
        )?;
        expect(
            lab.as_ref(),
            "Height of the lower cylinder at mid-length",
            height,
            1e-6,
        )?;
        let frame = lab.frame();
        assert!(frame.notice.contains("complete"));
        // The plots hold both routes against the plates' closing less the
        // overlap still let be: one point for each stage of the release,
        // the last of them on the curve the closing plates drew.
        let closing = series(&frame, "force", "the plates closing in")?;
        let release = series(&frame, "force", "the overlap being let out")?;
        assert_eq!(release.len(), stages);
        let end = release.last().ok_or("no release was drawn")?;
        assert!((end[0] - squeeze).abs() < 1e-9 && (end[1] - force).abs() < 1e-6 * force);
        assert!(closing
            .iter()
            .any(|p| (p[0] - end[0]).abs() < 1e-9 && (p[1] - end[1]).abs() < 1e-6 * force));
        assert!(release.windows(2).all(|pair| pair[1][1] > pair[0][1]));
    }
    // Setting a control leaves the release behind.
    lab.set("start", 0.0)?;
    assert!(series(&lab.frame(), "force", "the overlap being let out")?.is_empty());
    Ok(())
}

// ------------------------------- numbers the chapters quote from the simulator

/// Pull per unit reference area of one whole brick of the labs' ground
/// substance stretched to `stretch` with its sides free, and its sideways
/// stretch.
fn whole_brick_stress(stretch: f64) -> Result<(f64, f64), Box<dyn Error>> {
    let side = 0.01;
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::repeat(side),
        [1, 1, 1],
        ground_substance(),
        Vector3::x(),
    )?;
    let mut x: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| Vector3::new(stretch * p.x, p.y, p.z))
        .collect();
    let held: Vec<Held> = solid
        .reference()
        .iter()
        .map(|p| [true, p.y == 0.0, p.z == 0.0])
        .collect();
    let loads = vec![Vector3::zeros(); x.len()];
    let report = equilibrium(&solid, &mut x, &held, &loads, &[], &options(1e-11))?;
    assert!(report.converged, "{report:?}");
    let state = solid.assemble(&x, &[], None)?;
    let pull: f64 = solid
        .reference()
        .iter()
        .zip(&state.gradient)
        .filter(|(p, _)| p.x == side)
        .map(|(_, force)| force.x)
        .sum();
    let sideways = x.iter().map(|p| p.y).fold(0.0, f64::max) / side;
    Ok((pull / (side * side), sideways))
}

fn ground_substance() -> Material {
    Material {
        shear_modulus: SHEAR,
        bulk_modulus: BULK,
        fibre_law: None,
    }
}

#[test]
fn filled_fractions_give_a_round_bar_its_own_stiffness_and_whole_bricks_too_much() -> TestResult {
    // The round bar of the lattice lab (radius 12 mm, 60 mm long) on bricks
    // of 4 mm, 36 to a layer, pulled to 1.2 times its length with its
    // sides free. A bar in simple tension has one stress everywhere, so
    // with weights that do not change along it every corner must follow
    // the one even stretch (to a hundred-millionth of a brick) and the pull
    // must be that stress times the weighted cross-section (to a
    // millionth). With filled fractions the weighted section is the
    // surface's own within 0.2% and the pull 1.143 N; with every brick
    // whole it is 36 × 16 mm² = 576 mm², and the pull 27% too large.
    let lab = create("lattice-from-surface")?;
    let mesh = asset_mesh(lab.as_ref(), "cylinder")?;
    let spacing = 0.004;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
    assert_eq!(lattice.cells_per_axis(), [15, 6, 6]);
    assert_eq!(lattice.cells().len(), 15 * 36);
    let filled = lattice.solid(vec![ground_substance()], |_| CellTissue {
        material: 0,
        fibre: Vector3::x(),
        activation_group: 0,
    })?;
    let whole = Solid::new(
        lattice.nodes().to_vec(),
        lattice
            .cells()
            .iter()
            .map(|cell| Element {
                nodes: cell.nodes,
                material: 0,
                fibre: Vector3::x(),
                activation_group: 0,
                fill: 1.0,
            })
            .collect(),
        vec![ground_substance()],
    )?;
    let stretch = 1.2;
    let (stress, sideways) = whole_brick_stress(stretch)?;
    // The closed form for a solid that keeps its volume exactly,
    // μ (λ − 1/λ²) = 2.528 kPa, within 0.1%.
    assert!((stress / (SHEAR * (stretch - stretch.powi(-2))) - 1.0).abs() < 1e-3);
    let on = |value: f64, plane: f64| (value - plane).abs() < 1e-9;
    let held: Vec<Held> = lattice
        .nodes()
        .iter()
        .map(|p| [on(p.x.abs(), 0.03), on(p.y, 0.0), on(p.z, 0.0)])
        .collect();
    let loads = vec![Vector3::zeros(); lattice.nodes().len()];
    let section = mesh.signed_volume() / 0.06;
    let mut pulls = Vec::new();
    for (solid, name) in [(&filled, "filled fractions"), (&whole, "whole bricks")] {
        // Start from the right length and the wrong width.
        let mut x: Vec<Vector3<f64>> = lattice
            .nodes()
            .iter()
            .map(|p| Vector3::new(stretch * p.x, p.y, p.z))
            .collect();
        let report = equilibrium(solid, &mut x, &held, &loads, &[], &options(1e-10))?;
        assert!(report.converged, "{name}: {report:?}");
        for (found, start) in x.iter().zip(lattice.nodes()) {
            let even = Vector3::new(stretch * start.x, sideways * start.y, sideways * start.z);
            assert!(
                (found - even).norm() < 1e-8 * spacing,
                "{name}: a corner is {} m from the even stretch",
                (found - even).norm()
            );
        }
        let state = solid.assemble(&x, &[], None)?;
        let pull: f64 = lattice
            .nodes()
            .iter()
            .zip(&state.gradient)
            .filter(|(p, _)| on(p.x, 0.03))
            .map(|(_, force)| force.x)
            .sum();
        let weighted_section = solid.reference_volume() / 0.06;
        assert!(
            (pull / (stress * weighted_section) - 1.0).abs() < 1e-6,
            "{name}: pull {pull} N"
        );
        pulls.push((pull, weighted_section));
    }
    let [(filled_pull, filled_section), (whole_pull, whole_section)] = pulls[..] else {
        return Err("two bars were pulled".into());
    };
    assert!((filled_section / section - 1.0).abs() < 2e-3);
    assert!((whole_section - 576.0e-6).abs() < 1e-12);
    assert!((filled_pull - 1.143).abs() < 2e-3, "pull {filled_pull} N");
    assert!((whole_pull / filled_pull - 1.27).abs() < 5e-3);
    Ok(())
}

#[test]
fn a_block_released_against_a_spring_takes_its_time_and_ends_at_the_static_answer() -> TestResult {
    // What the chapter on speed quotes: a block 20 × 20 × 60 mm in
    // 2 × 2 × 3 bricks, fibres along its length and at 0.85 of optimal
    // length when unloaded (the rising side, where the static problem has
    // one answer), pulling on a spring of 16 N/mm on its free end. The
    // static solver shortens it by 5.98 mm. Switched on fully at time zero
    // and stepped at 10 ms, it covers 40% of that in the first step, 93% by
    // 60 ms, and after 0.6 s every corner is within a tenth of a micrometre
    // of the static shape.
    let law = RateMuscleFibre {
        fibre: MuscleFibre {
            peak_stress: PEAK_STRESS,
            reference_norm_length: 0.85,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        },
        max_shortening_velocity: 10.0,
    };
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::new(0.02, 0.02, 0.06),
        [2, 2, 3],
        Material {
            shear_modulus: 3.0e3,
            bulk_modulus: 1.0e8,
            fibre_law: Some(Box::new(law)),
        },
        Vector3::z(),
    )?;
    let held: Vec<Held> = solid
        .reference()
        .iter()
        .map(|p| [p.x == 0.0, p.y == 0.0, p.z == 0.0])
        .collect();
    // The spring, shared among the nodes of the free end by the area each
    // stands for: a corner node a sixteenth, an edge node an eighth, the
    // middle node a quarter.
    let top: Vec<(usize, f64)> = solid
        .reference()
        .iter()
        .enumerate()
        .filter(|(_, p)| p.z == 0.06)
        .map(|(node, p)| {
            let along = |value: f64| {
                if value == 0.0 || value == 0.02 {
                    0.25
                } else {
                    0.5
                }
            };
            (node, along(p.x) * along(p.y))
        })
        .collect();
    assert!((top.iter().map(|(_, share)| share).sum::<f64>() - 1.0).abs() < 1e-12);
    let springs = NodeSprings {
        springs: top
            .iter()
            .map(|&(node, share)| NodeSpring {
                node,
                anchor: solid.reference()[node],
                stiffness: Vector3::new(0.0, 0.0, 1.6e4 * share),
            })
            .collect(),
    };
    let shortening = |x: &[Vector3<f64>]| -> f64 {
        0.06 - top
            .iter()
            .map(|&(node, share)| x[node].z * share)
            .sum::<f64>()
    };
    let loads = vec![Vector3::zeros(); solid.node_count()];
    let activations = [1.0];

    let mut settled = solid.reference().to_vec();
    let mut system = System::new();
    system.add_body(&solid, &activations, None);
    system.add_term(&springs);
    let report = minimise(&system, &mut settled, &held, &loads, &options(1e-9))?;
    assert!(report.converged, "{report:?}");
    let whole = shortening(&settled);
    assert!(
        (whole - 5.98e-3).abs() < 1e-5,
        "static shortening {whole} m"
    );

    let mut x = solid.reference().to_vec();
    let mut covered = Vec::new();
    for _ in 0..60 {
        let history = solid.fibre_history(&x, 0.01)?;
        let mut system = System::new();
        system.add_body(&solid, &activations, Some(&history));
        system.add_term(&springs);
        let report = minimise(&system, &mut x, &held, &loads, &options(1e-9))?;
        assert!(report.converged, "{report:?}");
        covered.push(shortening(&x) / whole);
    }
    assert!(
        (covered[0] - 0.40).abs() < 0.01,
        "first step {}",
        covered[0]
    );
    assert!(
        (covered[5] - 0.926).abs() < 0.01,
        "sixth step {}",
        covered[5]
    );
    assert!(covered.windows(2).all(|pair| pair[1] >= pair[0] - 1e-12));
    let apart = x
        .iter()
        .zip(&settled)
        .map(|(a, b)| (a - b).norm())
        .fold(0.0, f64::max);
    assert!(
        apart < 1e-7,
        "stepped and static shapes differ by {apart} m"
    );
    Ok(())
}
