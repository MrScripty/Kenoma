//! Fibres from a broad origin onto an internal tendon
//! (`biomech::tissue::internal_tendon`) and the fibre field that conducts
//! more along a direction (`FibreField::solve_along`), on a slab of muscle
//! 120 mm long, 22 mm thick and 30 mm wide on 5 mm cubes, lined up with the
//! lattice but for its far face, which cuts the last layer of cubes: the
//! origin is the proximal half of its deep face, the insertion its distal
//! end, as for a muscle like brachialis.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::tissue::fibre_field::{FibreField, FibreFieldError, OriginCondition};
use biomech::tissue::internal_tendon::{self, Band, InternalTendonError};
use biomech::tissue::lattice::{Lattice, LatticeSettings};
use biomech::tissue::regions::{Region, Regions};
use biomech::tissue::solid::DEFAULT_MIN_FILL;
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

const LENGTH: f64 = 0.12;
const THICKNESS: f64 = 0.022;
const WIDTH: f64 = 0.03;
const SPACING: f64 = 0.005;

struct Slab {
    lattice: Lattice,
    origin: Vec<usize>,
    insertion: Vec<usize>,
}

fn slab() -> Result<Slab, Box<dyn Error>> {
    let mesh = tissue_shapes::box_surface(
        Vector3::zeros(),
        Vector3::new(LENGTH, THICKNESS, WIDTH),
        [24, 4, 6],
    )?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(SPACING))?;
    let origin = lattice.nodes_where(|p| p.y < 1e-9 && p.x < 0.5 * LENGTH + 1e-9);
    let insertion = lattice.nodes_where(|p| p.x > LENGTH - 1e-9);
    Ok(Slab {
        lattice,
        origin,
        insertion,
    })
}

/// Volume-weighted mean angle of the fibres to the slab's length, and the
/// median fibre path, over the cubes whose centres lie in the distal half.
fn distal_fibres(slab: &Slab, field: &FibreField) -> Result<(f64, f64), FibreFieldError> {
    let stations = field.stations(&slab.lattice, 24)?;
    let lengths = field.line_lengths(&slab.lattice, &stations, 0.0, 1.0);
    let (mut angle, mut weight, mut paths) = (0.0, 0.0, Vec::new());
    for (cell, cube) in slab.lattice.cells().iter().enumerate() {
        let centre = slab.lattice.cell_corner(cell) + Vector3::repeat(0.5 * SPACING);
        if centre.x < 0.5 * LENGTH {
            continue;
        }
        angle += field.directions()[cell].x.abs().clamp(0.0, 1.0).acos() * cube.fill;
        weight += cube.fill;
        paths.push(lengths[cell]);
    }
    paths.sort_by(f64::total_cmp);
    Ok((angle / weight, paths[paths.len() / 2]))
}

#[test]
fn conduction_along_one_direction_lays_the_fibres_along_it() -> TestResult {
    // The deep face's proximal half to the distal half of the far face
    // (the internal tendon, set by hand) and the distal end: with equal
    // conduction the fibres of the distal half cross the slab steeply; the
    // more the field conducts along the slab, the flatter they run (each
    // tenfold step lowers their mean angle), and at a ratio of 1 the field
    // is the plain one to rounding. Their median path is printed: it need
    // not grow with the ratio, as flatter fibres from the proximal origin
    // reach the tendon's nearer end.
    let slab = slab()?;
    let tendon = slab
        .lattice
        .nodes_where(|p| p.y > THICKNESS - 1e-9 && p.x > 0.5 * LENGTH - 1e-9);
    let mut end = slab.insertion.clone();
    end.extend(tendon.iter().copied().filter(|n| !slab.origin.contains(n)));
    end.sort_unstable();
    end.dedup();
    let along = vec![Vector3::x(); slab.lattice.cells().len()];
    let plain = FibreField::solve(&slab.lattice, &slab.origin, &end, DEFAULT_MIN_FILL)?;
    let same = FibreField::solve_along(
        &slab.lattice,
        &slab.origin,
        &end,
        DEFAULT_MIN_FILL,
        &along,
        1.0,
    )?;
    for (a, b) in plain.potential().iter().zip(same.potential()) {
        assert!((a - b).abs() < 1e-12);
    }
    let mut previous = distal_fibres(&slab, &plain)?;
    println!(
        "ratio 1: mean angle {:.1}°, median path {:.1} mm",
        previous.0.to_degrees(),
        previous.1 * 1e3
    );
    for ratio in [10.0, 100.0] {
        let field = FibreField::solve_along(
            &slab.lattice,
            &slab.origin,
            &end,
            DEFAULT_MIN_FILL,
            &along,
            ratio,
        )?;
        let now = distal_fibres(&slab, &field)?;
        println!(
            "ratio {ratio}: mean angle {:.1}°, median path {:.1} mm",
            now.0.to_degrees(),
            now.1 * 1e3
        );
        assert!(now.0 < previous.0);
        previous = now;
    }
    // A ratio below 1 or a direction that is not a unit vector is refused.
    assert_eq!(
        FibreField::solve_along(
            &slab.lattice,
            &slab.origin,
            &end,
            DEFAULT_MIN_FILL,
            &along,
            0.5
        )
        .err(),
        Some(FibreFieldError::Ratio(0.5))
    );
    assert!(matches!(
        FibreField::solve_along(
            &slab.lattice,
            &slab.origin,
            &end,
            DEFAULT_MIN_FILL,
            &along[1..],
            2.0
        ),
        Err(FibreFieldError::Directions { .. })
    ));
    Ok(())
}

#[test]
fn the_internal_tendon_lies_within_its_reach_and_band_and_the_fibres_end_on_it() -> TestResult {
    // The field from origin to insertion runs along the slab's length: a
    // whole belly (no tendon by area). A tendon reaching 40 mm from the
    // insertion takes only cubes whose centres lie within 40 mm of the
    // distal end: (a) as a core 10 mm wide, the cubes whose centres lie
    // within 5 mm of the slab's middle line (the two middle layers of cubes
    // across its thickness and width); (b) away from points under the deep
    // face and half a cube deep, the outer layer of cubes of the far face
    // only. Neither touches the origin.
    // The fibre field onto the core ends on it: 1 on every node of the
    // core, 0 on the origin.
    let slab = slab()?;
    let line = FibreField::solve(
        &slab.lattice,
        &slab.origin,
        &slab.insertion,
        DEFAULT_MIN_FILL,
    )?;
    let stations = line.stations(&slab.lattice, 24)?;
    let regions = Regions::from_area(&slab.lattice, &line, &stations, 0.01)?;
    assert!(regions.cells.iter().all(|r| *r == Region::Muscle));
    let start = internal_tendon::origin_set(&slab.lattice, &regions, &slab.origin);
    let centre = |cell: usize| slab.lattice.cell_corner(cell) + Vector3::repeat(0.5 * SPACING);
    let core = internal_tendon::cells(
        &slab.lattice,
        &line,
        &stations,
        &regions,
        0.04,
        &Band::Core { width: 0.01 },
        &start,
    )?;
    assert!(!core.is_empty());
    for &cell in &core {
        let c = centre(cell);
        // The stations of the slab's length are not quite even (the origin
        // covers only half of one face), so allow half a cube at the reach.
        assert!(c.x > LENGTH - 0.04 - 0.5 * SPACING, "{c:?}");
        assert!((c.y - 0.5 * THICKNESS).abs() <= 0.005 + 1e-9, "{c:?}");
        assert!((c.z - 0.5 * WIDTH).abs() <= 0.005 + 1e-9, "{c:?}");
    }
    let deep: Vec<Vector3<f64>> = (0..25)
        .map(|i| Vector3::new(f64::from(i) * 0.005, -0.01, 0.5 * WIDTH))
        .collect();
    let face = internal_tendon::cells(
        &slab.lattice,
        &line,
        &stations,
        &regions,
        0.04,
        &Band::AwayFrom {
            points: deep,
            half_angle: std::f64::consts::FRAC_PI_4,
            depth: 0.5 * SPACING,
        },
        &start,
    )?;
    assert!(!face.is_empty());
    for &cell in face.iter().chain(&core) {
        assert!(slab.lattice.cells()[cell]
            .nodes
            .iter()
            .all(|n| start.binary_search(n).is_err()));
    }
    for &cell in &face {
        assert!(centre(cell).y > THICKNESS - SPACING, "{:?}", centre(cell));
    }
    let (with, field) = internal_tendon::fibre_field(
        &slab.lattice,
        &regions,
        &core,
        (&slab.origin, &slab.insertion),
        DEFAULT_MIN_FILL,
        None,
        OriginCondition::Potential,
    )?;
    for &cell in &core {
        assert_eq!(with.cells[cell], Region::InternalTendon);
        for &node in &slab.lattice.cells()[cell].nodes {
            assert_eq!(field.potential()[node], 1.0);
        }
    }
    for &node in &slab.origin {
        assert_eq!(field.potential()[node], 0.0);
    }
    // A reach of nothing, or a band that faces away from no points, is a
    // typed error.
    assert_eq!(
        internal_tendon::cells(
            &slab.lattice,
            &line,
            &stations,
            &regions,
            0.0,
            &Band::Core { width: 0.01 },
            &start
        ),
        Err(InternalTendonError::Reach(0.0))
    );
    assert_eq!(
        internal_tendon::cells(
            &slab.lattice,
            &line,
            &stations,
            &regions,
            0.04,
            &Band::AwayFrom {
                points: Vec::new(),
                half_angle: 0.5,
                depth: 0.005,
            },
            &start
        ),
        Err(InternalTendonError::NoPoints)
    );
    Ok(())
}

#[test]
fn the_fibres_insert_along_the_aponeurosis_and_all_reach_a_tendon() -> TestResult {
    // Tissue round T26. The slab as a pennate muscle: the origin on the
    // proximal half of its deep face, an aponeurosis on its far face over
    // the distal 60 mm, the insertion at its distal end. Each cube's share
    // of its station's cross-section (`FibreField::crossing_shares`) sums to
    // one; carried along the fibre field's flux
    // (`FibreField::carried_to_ends`), all of it reaches the insertion's set
    // and none is lost; and it lands along the aponeurosis, not at one
    // place: a part on its proximal half and a part on its distal half, so
    // the force the aponeurosis carries builds along it from its tip
    // (herzog2019-series, scott-loeb-1995). The origin lies under the
    // proximal half only, so most fibres reach the aponeurosis's proximal
    // half (0.88 of the force, and 0.09 its distal half, when written).
    let slab = slab()?;
    let line = FibreField::solve(
        &slab.lattice,
        &slab.origin,
        &slab.insertion,
        DEFAULT_MIN_FILL,
    )?;
    let stations = line.stations(&slab.lattice, 24)?;
    let regions = Regions::from_area(&slab.lattice, &line, &stations, 0.01)?;
    let start = internal_tendon::origin_set(&slab.lattice, &regions, &slab.origin);
    let deep: Vec<Vector3<f64>> = (0..25)
        .map(|i| Vector3::new(f64::from(i) * 0.005, -0.01, 0.5 * WIDTH))
        .collect();
    let reach = 0.06;
    let face = internal_tendon::cells(
        &slab.lattice,
        &line,
        &stations,
        &regions,
        reach,
        &Band::AwayFrom {
            points: deep,
            half_angle: std::f64::consts::FRAC_PI_4,
            depth: 0.5 * SPACING,
        },
        &start,
    )?;
    let (_, field) = internal_tendon::fibre_field(
        &slab.lattice,
        &regions,
        &face,
        (&slab.origin, &slab.insertion),
        DEFAULT_MIN_FILL,
        None,
        OriginCondition::Potential,
    )?;
    let fibre_stations = field.stations(&slab.lattice, 24)?;
    let shares = field.crossing_shares(&slab.lattice, &fibre_stations);
    assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert!(shares.iter().all(|&share| share >= 0.0));
    let carried = field.carried_to_ends(&slab.lattice, DEFAULT_MIN_FILL, &shares);
    let arrived: f64 = carried.arrived.iter().sum();
    assert!(carried.lost.abs() < 1e-12, "lost {}", carried.lost);
    assert!((arrived - 1.0).abs() < 1e-9, "arrived {arrived}");
    for (node, &amount) in carried.arrived.iter().enumerate() {
        assert!(amount == 0.0 || field.potential()[node] >= 1.0);
    }
    let mut on_face = vec![false; slab.lattice.nodes().len()];
    for &cell in &face {
        for &node in &slab.lattice.cells()[cell].nodes {
            on_face[node] = true;
        }
    }
    let tip = LENGTH - reach;
    let (mut proximal, mut distal) = (0.0, 0.0);
    for (node, &amount) in carried.arrived.iter().enumerate() {
        let x = slab.lattice.nodes()[node].x;
        if on_face[node] && x < LENGTH - 1e-9 {
            if x < tip + 0.5 * reach {
                proximal += amount;
            } else {
                distal += amount;
            }
        }
    }
    println!("on the aponeurosis: proximal half {proximal:.3}, distal half {distal:.3}");
    assert!(proximal > 0.5 && distal > 0.05, "{proximal} {distal}");
    Ok(())
}

/// The part of the muscle's force that crosses each layer of cubes square
/// to the slab's length, when a cube of [`FibreField::bundle_areas`]' area
/// `A` carries the stress `F / A` along its fibres.
fn carried_by_layer(slab: &Slab, field: &FibreField) -> Vec<f64> {
    let layers = (LENGTH / SPACING).round() as usize;
    let mut carried = vec![0.0; layers];
    let areas = field.bundle_areas(&slab.lattice);
    for (cell, cube) in slab.lattice.cells().iter().enumerate() {
        let centre = slab.lattice.cell_corner(cell) + Vector3::repeat(0.5 * SPACING);
        let layer = ((centre.x / SPACING) as usize).min(layers - 1);
        carried[layer] += cube.fill * SPACING.powi(2) * field.directions()[cell].x / areas[cell];
    }
    carried
}

#[test]
fn a_bundle_of_fibres_carries_one_force_and_can_leave_the_origin_at_a_slant() -> TestResult {
    // The field from the deep face's proximal half to the distal end. Beyond
    // the origin every layer must carry the whole muscle, whatever the
    // condition at the origin. Under an even inflow the layers over the
    // origin must carry the part of the origin above them, and the fibres
    // that touch the origin leave it flatter than under a potential, which
    // makes them leave it square.
    let slab = slab()?;
    let along = vec![Vector3::x(); slab.lattice.cells().len()];
    let solve = |condition| {
        FibreField::solve_from(
            &slab.lattice,
            &slab.origin,
            &slab.insertion,
            DEFAULT_MIN_FILL,
            &along,
            10.0,
            condition,
        )
    };
    let mut slants = Vec::new();
    for condition in [OriginCondition::Potential, OriginCondition::Inflow] {
        let field = solve(condition)?;
        let carried = carried_by_layer(&slab, &field);
        println!("{condition:?}: {carried:.3?}");
        for part in &carried[13..23] {
            assert!((part - 1.0).abs() < 0.03, "{condition:?}: {part}");
        }
        if condition == OriginCondition::Inflow {
            for (layer, part) in carried.iter().enumerate().take(11).skip(1) {
                let above = (layer as f64 + 0.5) / 12.0;
                assert!((part - above).abs() < 0.05, "layer {layer}: {part}");
            }
            assert!(field.potential().iter().all(|u| (0.0..=1.0).contains(u)));
        }
        let (mut slant, mut count) = (0.0, 0.0);
        for (cell, cube) in slab.lattice.cells().iter().enumerate() {
            let centre = slab.lattice.cell_corner(cell) + Vector3::repeat(0.5 * SPACING);
            let near = cube.nodes.iter().any(|node| slab.origin.contains(node));
            if near && (0.2 * LENGTH..0.4 * LENGTH).contains(&centre.x) {
                slant += field.directions()[cell]
                    .y
                    .clamp(-1.0, 1.0)
                    .asin()
                    .to_degrees();
                count += 1.0;
            }
        }
        slants.push(slant / count);
    }
    println!("out of the origin, mean angle: {slants:.1?}°");
    assert!(slants[1] < 0.5 * slants[0]);
    Ok(())
}

#[test]
fn a_staircase_of_tendon_cubes_is_joined_through_faces_and_nothing_else_is_added() -> TestResult {
    // A sheet one cube thick that climbs one cube per cube along the slab:
    // each cube meets the next along an edge only. Joined, one cube fills
    // each step, every step then passes through a face, and joining again
    // adds nothing. A flat sheet is left as it is.
    let slab = slab()?;
    let cell = |x: usize, y: usize, z: usize| slab.lattice.cell_at([x, y, z]).ok_or("no cube");
    let regions = Regions {
        cells: vec![Region::Muscle; slab.lattice.cells().len()],
        origin_boundary: 0.0,
        insertion_boundary: 1.0,
        origin_tendon_length: 0.0,
        insertion_tendon_length: 0.0,
        belly_length: LENGTH,
        largest_area: THICKNESS * WIDTH,
    };
    let mut stairs = vec![cell(14, 0, 2)?, cell(15, 1, 2)?, cell(16, 2, 2)?];
    stairs.sort_unstable();
    let joined = internal_tendon::joined(&slab.lattice, &regions, &stairs, &slab.origin);
    assert_eq!(joined.len(), 5);
    assert!(stairs.iter().all(|cube| joined.contains(cube)));
    assert_eq!(
        internal_tendon::joined(&slab.lattice, &regions, &joined, &slab.origin),
        joined
    );
    let mut flat = vec![cell(14, 2, 2)?, cell(15, 2, 2)?, cell(15, 2, 3)?];
    flat.sort_unstable();
    assert_eq!(
        internal_tendon::joined(&slab.lattice, &regions, &flat, &slab.origin),
        flat
    );
    Ok(())
}

#[test]
fn chords_join_the_ends_of_the_field_lines() -> TestResult {
    // From one end of the slab to the other the field is even and its lines
    // straight: every chord is the slab's length along it. From the deep
    // face's proximal half to the far end the lines bow, and each chord is
    // shorter than its line but no shorter than nine tenths of it.
    let slab = slab()?;
    let near = slab.lattice.nodes_where(|p| p.x < 1e-9);
    let even = FibreField::solve(&slab.lattice, &near, &slab.insertion, DEFAULT_MIN_FILL)?;
    for chord in even.chords(&slab.lattice) {
        let chord = chord.ok_or("no chord")?;
        assert!(
            (chord - Vector3::x() * LENGTH).norm() < 0.3 * SPACING,
            "{chord}"
        );
    }
    let bowed = FibreField::solve(
        &slab.lattice,
        &slab.origin,
        &slab.insertion,
        DEFAULT_MIN_FILL,
    )?;
    let stations = bowed.stations(&slab.lattice, 24)?;
    let lines = bowed.line_lengths(&slab.lattice, &stations, 0.0, 1.0);
    let mut shares: Vec<f64> = bowed
        .chords(&slab.lattice)
        .iter()
        .zip(&lines)
        .filter_map(|(chord, line)| chord.map(|chord| chord.norm() / line))
        .collect();
    shares.sort_by(f64::total_cmp);
    let median = shares[shares.len() / 2];
    println!("chord over line, median {median:.3}");
    assert!((0.9..1.0).contains(&median));
    Ok(())
}
