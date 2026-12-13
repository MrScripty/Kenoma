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

use biomech::tissue::fibre_field::{FibreField, FibreFieldError};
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
