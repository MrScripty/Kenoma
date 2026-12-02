//! The laboratory of the chapter "Even triangles". Its readouts must
//! reproduce the chapter's worked example and steps, and the remeshing must
//! agree with an independent answer: a sphere, whose surface, volume and
//! distance are known exactly.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;
use std::f64::consts::PI;

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::remesh::{hausdorff_distance, remesh, smallest_angles, Options};
use biomech_labs::view::Frame;
use biomech_labs::{create, Lab};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

/// A ball of radius `radius` as `rings` rings of `segments` vertices
/// between two poles: the triangles at the poles are long and thin, as
/// the atlas's are.
fn globe(radius: f64, rings: usize, segments: usize) -> Result<TriangleMesh, Box<dyn Error>> {
    let mut vertices = vec![Vector3::new(0.0, 0.0, radius)];
    for ring in 1..rings {
        let theta = PI * ring as f64 / rings as f64;
        for s in 0..segments {
            let phi = 2.0 * PI * s as f64 / segments as f64;
            vertices.push(
                Vector3::new(
                    theta.sin() * phi.cos(),
                    theta.sin() * phi.sin(),
                    theta.cos(),
                ) * radius,
            );
        }
    }
    vertices.push(Vector3::new(0.0, 0.0, -radius));
    let south = (vertices.len() - 1) as u32;
    let at = |ring: usize, s: usize| (1 + (ring - 1) * segments + s % segments) as u32;
    let mut triangles = Vec::new();
    for s in 0..segments {
        triangles.push([0, at(1, s), at(1, s + 1)]);
        triangles.push([south, at(rings - 1, s + 1), at(rings - 1, s)]);
    }
    for ring in 1..rings - 1 {
        for s in 0..segments {
            triangles.push([at(ring, s), at(ring + 1, s), at(ring + 1, s + 1)]);
            triangles.push([at(ring, s), at(ring + 1, s + 1), at(ring, s + 1)]);
        }
    }
    let mesh = TriangleMesh::new(vertices, triangles)?;
    Ok(if mesh.signed_volume() < 0.0 {
        mesh.flipped()
    } else {
        mesh
    })
}

/// Remeshing a ball drawn with slivers at its poles: the new surface is
/// closed, its corners lie on the old surface and so within the old
/// surface's sag of the true ball, its volume stays within the sag of the
/// ball's, and the slivers are gone. All of this is checked against the
/// ball itself, not against the remesher's own measures.
#[test]
fn remeshing_a_ball_keeps_it_round_and_removes_its_slivers() -> TestResult {
    let radius = 0.02;
    let globe = globe(radius, 24, 48)?;
    let options = Options {
        target_edge: 0.003,
        keep_regions: false,
    };
    let surfaces = remesh(&globe, &[], options, 6)?;
    let (ball, _) = surfaces.last().ok_or("no surface")?;
    assert!(ball.topology().is_closed_and_oriented());
    // The globe's own facets stand off the ball by at most the sag of its
    // longest edge, L²/8R; every corner of the remeshed ball lies on them.
    let longest = biomech::geometry::remesh::edge_lengths(&globe)
        .last()
        .copied()
        .ok_or("no edges")?;
    let sag = longest * longest / (8.0 * radius);
    for v in ball.vertices() {
        let r = v.norm();
        assert!(r <= radius + 1e-12 && r >= radius - sag - 1e-12, "{r}");
    }
    let exact = 4.0 / 3.0 * PI * radius.powi(3);
    let new_edge = biomech::geometry::remesh::edge_lengths(ball)
        .last()
        .copied()
        .ok_or("no edges")?;
    // Corners no further out than R enclose no more than the ball. A
    // triangle with corners at least r₀ from the centre and sides of at
    // most e has a circumradius of at most e/√3, so its plane passes at
    // least √(r₀² − e²/3) from the centre, and the surface encloses the
    // ball of that radius.
    let r0 = radius - sag;
    let least = 4.0 / 3.0 * PI * (r0 * r0 - new_edge * new_edge / 3.0).powf(1.5);
    let volume = ball.signed_volume();
    assert!(
        volume <= exact && volume >= least,
        "{volume} not in {least}..{exact}"
    );
    let slivers = |mesh: &TriangleMesh| {
        smallest_angles(mesh).iter().filter(|&&a| a < 20.0).count() as f64
            / mesh.triangles().len() as f64
    };
    assert!(slivers(&globe) > 0.04, "the globe has slivers at its poles");
    assert!(slivers(ball) < 0.01, "{}", slivers(ball));
    let edges = biomech::geometry::remesh::edge_lengths(ball);
    let median = biomech::geometry::remesh::percentile(&edges, 0.5);
    assert!(median > 0.6 * 0.003 && median < 1.2 * 0.003, "{median}");
    assert!(hausdorff_distance(ball, &globe)? < 2.0 * sag + 1e-9);
    Ok(())
}

fn near(value: f64, expected: f64, tolerance: f64, what: &str) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value}, expected {expected} ± {tolerance}"
    );
}

/// The chapter's worked example and the steps of its "Try it" section,
/// read from the laboratory's readouts.
#[test]
fn the_laboratory_reproduces_the_chapter() -> TestResult {
    let mut lab = create("remesh")?;
    // At rest the laboratory shows its default: 4 mm, five iterations,
    // the attachments kept. Re-measured in the cleanup pass of 2026-11-19:
    // the lab rebuilds the surface the tissue arm uses, and since the
    // owner's ruling of that day the bodies have the line muscles' measured
    // sizes, so the long head of biceps is the atlas's surface narrowed
    // across its axis to 70.9 cm³ (95.5 cm³ before; 2630 triangles, 4.05
    // and 6.25 mm, 52.3°, 1.29 %, 2.64 mm, −2.49 %, 0.132 mm and −11.4 % on
    // the atlas-sized surface). Re-pinned in the book pass 2026-11-28: the
    // surface the tissue arm uses changed with the merged model (its area
    // 16,905 → 16,860 mm²); before it 2344 triangles, 4.05 and 6.38 mm,
    // 51.7°, 1.71 %, 2.99 mm, −3.33 %, 0.148 mm and −11.5 %; the atlas
    // 48.30 mm, 52.7 and 80.2 %; free 0.45 %; at 8 mm −11.8 % and 7.02 mm.
    // Re-pinned in Q1 (2026-11-29) after passive round M1 and tissue round
    // 20 (the bodies are built from the line muscles' re-derived lengths,
    // and the biceps' origin area follows its fibre length): before, 2320
    // triangles, 4.07 and 9.04 mm, 1.64 %, 2.70 mm, −3.32 %, 0.148 mm; the
    // atlas 48.23 mm; free 0.32 %; at 8 mm −11.1 % and 5.39 mm.
    // Re-pinned in tissue round 22 (2026-12-01): the builder's relaxation
    // now ends within its tolerance (twelve stages), which moved the long
    // head of biceps' surface (area 16,860 → 17,050 mm²); before, 2360
    // triangles, 4.05 and 6.38 mm, 51.8°, 1.40 %, 2.66 mm, −3.12 %,
    // 0.138 mm; the atlas 48.22 mm and 80.3 %; free 0.31 %; at 8 mm
    // −11.4 %, 4.77 mm and 644; one iteration 5232, 3.09 mm and 24.8 %; ten
    // 2266 and 1.46 %; at 3 mm 4162, −1.9 % and 2.14 mm.
    // Re-pinned in tissue round 23 (2026-12-02): the tissue arm's bodies are
    // now built from remeshed surfaces, so the laboratory starts from the
    // atlas's own long head as the builder does
    // (`models/arm/tissue-atlas-biceps-long.json`: 95.5 cm³, not narrowed,
    // its attachments projected from tissue.json). Before, 2328 triangles,
    // 4.06 and 9.04 mm, 52.2°, 1.68 %, 3.10 mm, −3.40 %, 0.152 mm and
    // −11.3 % (the insertion); the atlas 47.61 mm, 53.1 and 80.1 %, 17,050
    // mm², 2461 ideal; free 0.36 %; at 8 mm −11.8 %, 5.28 mm and 646; one
    // iteration 5238, 3.08 mm and 24.4 %; ten 2240 and 1.96 %; at 3 mm 4160,
    // −1.95 % and 2.45 mm. Model-own values, all.
    let frame = lab.frame();
    near(readout(&frame, "Iteration shown")?, 5.0, 0.0, "iteration");
    let triangles = readout(&frame, "Triangles")?;
    near(triangles, 2588.0, 0.0, "triangles");
    near(readout(&frame, "Median edge")?, 4.09, 0.005, "median edge");
    near(
        readout(&frame, "Longest edge")?,
        6.91,
        0.005,
        "longest edge",
    );
    near(
        readout(&frame, "Median smallest angle")?,
        52.9,
        0.05,
        "median angle",
    );
    near(
        readout(&frame, "Triangles with smallest angle under 20°")?,
        1.70,
        0.005,
        "under 20°",
    );
    near(
        readout(
            &frame,
            "Farthest distance between the new and the atlas surface",
        )?,
        3.47,
        0.005,
        "distance",
    );
    near(readout(&frame, "Change of volume")?, -2.78, 0.005, "volume");
    near(
        readout(
            &frame,
            "Offset of the whole surface that would restore the volume",
        )?,
        0.148,
        0.0005,
        "offset",
    );
    near(
        readout(&frame, "Change of the area of the insertion on the radius")?,
        1.1,
        0.05,
        "insertion",
    );
    // The worked example: a surface of 188.4 cm² in equilateral triangles
    // of side 4 mm needs area ÷ (√3/4 × 16 mm²) triangles. The remeshed
    // surface comes within 5 % of that count.
    let mut atlas = create("remesh")?;
    atlas.set("iterations", 0.0)?;
    let first = atlas.frame();
    near(
        readout(&first, "Triangles")?,
        1416.0,
        0.0,
        "atlas triangles",
    );
    near(
        readout(&first, "Longest edge")?,
        48.91,
        0.005,
        "atlas longest edge",
    );
    near(
        readout(&first, "Triangles with smallest angle under 10°")?,
        49.7, // 53.0 before passive round M1 (Q1); 53.1 before tissue round 23
        0.05,
        "atlas under 10°",
    );
    near(
        readout(&first, "Triangles with smallest angle under 20°")?,
        78.3,
        0.05,
        "atlas under 20°",
    );
    let area = 100.0 * readout(&first, "Area of the surface")?; // mm²
    near(area, 18_838.0, 1.0, "atlas area");
    let ideal = area / (3f64.sqrt() / 4.0 * 16.0);
    near(ideal, 2719.0, 1.0, "ideal count");
    // Within 5 % of the ideal count (6 % from tissue round 22, when the
    // relaxed surface's count came 5.4 % short, to tissue round 23, when the
    // atlas's own surface came 4.8 % short; a model-own figure).
    assert!((triangles - ideal).abs() < 0.05 * ideal);
    // Step 3: with the boundaries free the insertion's triangles are lost.
    lab.set("attachments", 1.0)?;
    let free = lab.frame();
    near(
        readout(&free, "Change of the area of the insertion on the radius")?,
        -100.0,
        1e-9,
        "insertion, free",
    );
    near(
        readout(&free, "Triangles with smallest angle under 20°")?,
        0.44,
        0.005,
        "free under 20°",
    );
    // Step 4: on 8 mm triangles the thin tendons are lost.
    lab.set("attachments", 0.0)?;
    lab.set("edge", 8.0)?;
    let coarse = lab.frame();
    near(
        readout(&coarse, "Change of volume")?,
        -8.76,
        0.05,
        "volume at 8 mm",
    );
    near(
        readout(
            &coarse,
            "Farthest distance between the new and the atlas surface",
        )?,
        5.59,
        0.005,
        "distance at 8 mm",
    );
    near(
        readout(&coarse, "Triangles")?,
        722.0,
        0.0,
        "triangles at 8 mm",
    );
    // Steps 2 and 5, newly pinned in Q1 (2026-11-29; the chapter printed
    // 5,210, 3.09 mm and 25.0 %; 2,242 and 1.78 %; 4,152, 1.9 % and 2.40 mm
    // from before passive round M1).
    lab.set("edge", 4.0)?;
    lab.set("iterations", 1.0)?;
    let one = lab.frame();
    near(readout(&one, "Triangles")?, 5358.0, 0.0, "one iteration");
    near(
        readout(&one, "Median edge")?,
        3.15,
        0.005,
        "one: median edge",
    );
    near(
        readout(&one, "Triangles with smallest angle under 20°")?,
        17.8,
        0.05,
        "one: under 20°",
    );
    lab.set("iterations", 10.0)?;
    let ten = lab.frame();
    near(readout(&ten, "Triangles")?, 2520.0, 0.0, "ten iterations");
    near(
        readout(&ten, "Triangles with smallest angle under 20°")?,
        1.55,
        0.005,
        "ten: under 20°",
    );
    lab.set("iterations", 5.0)?;
    lab.set("edge", 3.0)?;
    let fine = lab.frame();
    near(
        readout(&fine, "Triangles")?,
        4662.0,
        0.0,
        "triangles at 3 mm",
    );
    near(
        readout(&fine, "Change of volume")?,
        -1.43,
        0.05,
        "volume at 3 mm",
    );
    near(
        readout(
            &fine,
            "Farthest distance between the new and the atlas surface",
        )?,
        2.22,
        0.005,
        "distance at 3 mm",
    );
    Ok(())
}

fn print_all(lab: &dyn Lab) {
    for r in lab.frame().readouts {
        println!("{}: {} {}", r.label, r.value, r.unit);
    }
}

/// Prints the readouts for the settings the chapter uses (run by hand with
/// `--ignored --nocapture`).
#[test]
#[ignore = "a measurement for the chapter, printed"]
fn measure_the_remeshing_for_the_chapter() -> TestResult {
    let mut lab = create("remesh")?;
    for (edge, iterations, attachments) in [
        (4.0, 0.0, 0.0),
        (4.0, 1.0, 0.0),
        (4.0, 5.0, 0.0),
        (4.0, 10.0, 0.0),
        (4.0, 5.0, 1.0),
        (3.0, 5.0, 0.0),
        (8.0, 5.0, 0.0),
    ] {
        let start = std::time::Instant::now();
        lab.set("edge", edge)?;
        lab.set("iterations", iterations)?;
        lab.set("attachments", attachments)?;
        println!(
            "== edge {edge} iterations {iterations} attachments {attachments} ({:?} for three rebuilds)",
            start.elapsed()
        );
        print_all(lab.as_ref());
    }
    Ok(())
}
