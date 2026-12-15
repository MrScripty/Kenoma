//! Lane V1 (XR1's proposal K3): the cut cubes' exact filled fractions
//! against the sampled ones the model uses.
//!
//! Each of the arm's ten bodies is laid on its lattice as the model lays it
//! (`MuscleBody::build`: `Lattice::from_surface` on the atlas surface at the
//! body's spacing, 3³ samples per cube). Every cube's exact fill and first
//! moment is then found by clipping the surface against the cubes
//! (`biomech::tissue::exact_fill`), and each eighth's exact fill likewise on
//! the grid of half the spacing. Printed: each body's volume by the samples,
//! exactly and by the surface's own signed volume; the distribution of the
//! per-cube differences; the cubes that cross the 0.02 floor in either
//! direction; the cubes the samples put below 10⁻⁴; cubes with tissue that
//! the lattice leaves out; how far the Gauss-point shares move; and, as an
//! independent check of the clipping, the same fills sampled at 9³.
//!
//! A census only: nothing in the model changes. Run with
//!
//!     cargo test --profile measure -p biomech_arm --test exact_fills -- --ignored --nocapture
//!
//! (`TISSUE_SPACING` sets the spacing, 8 mm by default; `V1_FILLS_CSV=FILE`
//! writes every cube's fills.)

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::fmt::Write as _;

use biomech::tissue::exact_fill::{grid_moments, CubeMoments};
use biomech::tissue::lattice::{Lattice, LatticeSettings};
use biomech::tissue::solid::DEFAULT_MIN_FILL;
use biomech_arm::tissue_arm::BodySettings;
use biomech_arm::tissue_definition::TissueDefinition;
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

/// The Gauss-point shares from a cube's eighths' fills, as
/// `Lattice::material_shares` forms them from its sampled ones.
fn shares(eighths: [f64; 8]) -> [f64; 8] {
    let mean = eighths.iter().sum::<f64>() / 8.0;
    if mean <= 0.0 {
        return [1.0; 8];
    }
    let floored = eighths.map(|eighth| (eighth / mean).max(DEFAULT_MIN_FILL));
    let scale = 8.0 / floored.iter().sum::<f64>();
    floored.map(|share| share * scale)
}

/// The value at `fraction` of the sorted `values`.
fn quantile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let at = ((sorted.len() - 1) as f64 * fraction).round() as usize;
    sorted[at.min(sorted.len() - 1)]
}

#[derive(Default)]
struct Totals {
    cubes: usize,
    cut: usize,
    differences: Vec<f64>,
    fine_differences: Vec<f64>,
    below: [[usize; 3]; 2],
    floor_up: usize,
    floor_down: usize,
    tiny_exact: Vec<f64>,
    left_out: usize,
    left_out_volume: f64,
    share_moves: Vec<f64>,
    share_moves_above: Vec<f64>,
    centroid_moves: Vec<f64>,
    exact_eighth_centroid_moves: Vec<f64>,
    floored_volume: [f64; 2],
}

#[test]
#[ignore = "a census that takes seconds"]
fn measure_exact_fills() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    let spacing = std::env::var("TISSUE_SPACING")
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0.008);
    let settings = BodySettings::with_spacing(spacing);
    let edges = [1e-4, 1e-3, DEFAULT_MIN_FILL];
    let mut csv =
        String::from("body,i,j,k,sampled,exact,fine,centroid_x,centroid_y,centroid_z,share_move\n");
    let mut all = Totals::default();
    println!(
        "| body | cubes | cut | sampled (cm³) | exact (cm³) | surface (cm³) | sampled − exact | \
         <1e-4 sampled, exact | <1e-3 | <0.02 | over 0.02 → under | under → over | left out (cubes, mm³) |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for muscle in &tissue.muscles {
        let mesh = muscle.surface.mesh()?;
        let h = settings.spacing_for(muscle);
        let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(h))?;
        let fine = Lattice::from_surface(
            &mesh,
            &LatticeSettings {
                samples_per_axis: 9,
                ..LatticeSettings::with_spacing(h)
            },
        )?;
        let origin = lattice.origin();
        let cells = lattice.cells_per_axis();
        let [nx, ny, _] = cells;
        let exact = grid_moments(&mesh, &origin, h, cells);
        let halves = grid_moments(&mesh, &origin, 0.5 * h, cells.map(|n| 2 * n));
        let sampled_shares = lattice.material_shares(&mesh)?;
        let slot = |[i, j, k]: [usize; 3]| i + nx * (j + ny * k);
        let fine_fill: std::collections::HashMap<[usize; 3], f64> =
            fine.cells().iter().map(|c| (c.index, c.fill)).collect();

        let cube_volume = h.powi(3);
        let sampled_volume = lattice.filled_volume();
        let exact_volume: f64 = exact.iter().map(|c| c.volume).sum();
        let surface_volume = mesh.signed_volume();
        let mut body = Totals::default();
        let mut in_lattice = vec![false; exact.len()];
        for (cell, sampled_share) in lattice.cells().iter().zip(&sampled_shares) {
            let index = cell.index;
            in_lattice[slot(index)] = true;
            let moments: CubeMoments = exact[slot(index)];
            let exact_fill = moments.fill(h);
            let sampled = cell.fill;
            body.cubes += 1;
            if sampled < 1.0 - 1e-12 || exact_fill < 1.0 - 1e-12 {
                body.cut += 1;
            }
            body.differences.push(sampled - exact_fill);
            let fine_value = fine_fill.get(&index).copied().unwrap_or(0.0);
            body.fine_differences.push(fine_value - exact_fill);
            for (bin, edge) in edges.iter().enumerate() {
                body.below[0][bin] += usize::from(sampled < *edge);
                body.below[1][bin] += usize::from(exact_fill < *edge);
            }
            if sampled >= DEFAULT_MIN_FILL && exact_fill < DEFAULT_MIN_FILL {
                body.floor_down += 1;
            }
            if sampled < DEFAULT_MIN_FILL && exact_fill >= DEFAULT_MIN_FILL {
                body.floor_up += 1;
            }
            if sampled < 1e-4 {
                body.tiny_exact.push(exact_fill);
            }
            body.floored_volume[0] += sampled.max(DEFAULT_MIN_FILL) * cube_volume;
            body.floored_volume[1] += exact_fill.max(DEFAULT_MIN_FILL) * cube_volume;
            // The eighths, exactly, on the grid of half the spacing.
            let [i, j, k] = index;
            let eighths: [f64; 8] = std::array::from_fn(|g| {
                let (a, b, c) = (
                    2 * i + (g & 1),
                    2 * j + ((g >> 1) & 1),
                    2 * k + ((g >> 2) & 1),
                );
                halves[a + 2 * nx * (b + 2 * ny * c)].fill(0.5 * h)
            });
            let exact_shares = if sampled >= 1.0 - 1e-12 {
                // The model gives a cube it samples as whole even shares.
                [1.0; 8]
            } else {
                shares(eighths)
            };
            let share_move = exact_shares
                .iter()
                .zip(sampled_share)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max);
            body.share_moves.push(share_move);
            if exact_fill >= DEFAULT_MIN_FILL && sampled < 1.0 - 1e-12 {
                body.share_moves_above.push(share_move);
            }
            // The centroid the sampled shares imply (each eighth's share
            // at its eighth's centre), against the exact one.
            let implied_by = |shares: &[f64; 8]| {
                (0..8).fold(Vector3::zeros(), |sum: Vector3<f64>, g| {
                    let centre = Vector3::new(
                        0.25 + 0.5 * (g & 1) as f64,
                        0.25 + 0.5 * ((g >> 1) & 1) as f64,
                        0.25 + 0.5 * ((g >> 2) & 1) as f64,
                    );
                    sum + centre * (shares[g] / 8.0)
                })
            };
            let implied = implied_by(sampled_share);
            let centroid = moments.centroid(h);
            if let Some(centroid) = centroid {
                if sampled < 1.0 - 1e-12 && exact_fill >= DEFAULT_MIN_FILL {
                    body.centroid_moves.push((implied - centroid).norm());
                    // The same with the exact eighths: what the eighths
                    // cannot say however well they are measured.
                    body.exact_eighth_centroid_moves
                        .push((implied_by(&shares(eighths)) - centroid).norm());
                }
            }
            let c = centroid.unwrap_or_else(|| Vector3::repeat(f64::NAN));
            writeln!(
                csv,
                "{},{i},{j},{k},{sampled:.9e},{exact_fill:.9e},{fine_value:.9e},{:.6},{:.6},{:.6},{share_move:.6}",
                muscle.name, c.x, c.y, c.z
            )?;
        }
        // Cubes with tissue the lattice leaves out (no sample inside them
        // and no vertex of the surface).
        for (index, moments) in exact.iter().enumerate() {
            if !in_lattice[index] && moments.fill(h) > 1e-12 {
                body.left_out += 1;
                body.left_out_volume += moments.volume;
            }
        }
        let mut differences = body.differences.clone();
        differences.sort_by(f64::total_cmp);
        let tiny_exact_zero = body.tiny_exact.iter().filter(|&&f| f <= 1e-12).count();
        println!(
            "| {} | {} | {} | {:.3} | {:.3} | {:.3} | {:+.3} % | {}, {} ({} exactly empty) | {}, {} | {}, {} | {} | {} | {}, {:.2} |",
            muscle.name,
            body.cubes,
            body.cut,
            sampled_volume * 1e6,
            exact_volume * 1e6,
            surface_volume * 1e6,
            100.0 * (sampled_volume - exact_volume) / exact_volume,
            body.below[0][0],
            body.below[1][0],
            tiny_exact_zero,
            body.below[0][1],
            body.below[1][1],
            body.below[0][2],
            body.below[1][2],
            body.floor_down,
            body.floor_up,
            body.left_out,
            body.left_out_volume * 1e9,
        );
        // The clipping's own check: its total is the surface's volume.
        let closure = (exact_volume - surface_volume).abs() / surface_volume;
        assert!(
            closure < 1e-9,
            "{}: exact total off the surface's volume by {closure:e}",
            muscle.name
        );
        all.cubes += body.cubes;
        all.cut += body.cut;
        all.differences.extend(body.differences);
        all.fine_differences.extend(body.fine_differences);
        for side in 0..2 {
            for bin in 0..3 {
                all.below[side][bin] += body.below[side][bin];
            }
            all.floored_volume[side] += body.floored_volume[side];
        }
        all.floor_up += body.floor_up;
        all.floor_down += body.floor_down;
        all.tiny_exact.extend(body.tiny_exact);
        all.left_out += body.left_out;
        all.left_out_volume += body.left_out_volume;
        all.share_moves.extend(body.share_moves);
        all.share_moves_above.extend(body.share_moves_above);
        all.centroid_moves.extend(body.centroid_moves);
        all.exact_eighth_centroid_moves
            .extend(body.exact_eighth_centroid_moves);
    }

    let report = |name: &str, values: &[f64]| {
        let mut sorted: Vec<f64> = values.to_vec();
        sorted.sort_by(f64::total_cmp);
        let mut magnitudes: Vec<f64> = values.iter().map(|v| v.abs()).collect();
        magnitudes.sort_by(f64::total_cmp);
        let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
        println!(
            "{name}: n {}, mean {mean:+.3e}, min {:+.3e}, 1 % {:+.3e}, 50 % {:+.3e}, 99 % {:+.3e}, max {:+.3e}; \
             |·| 50 % {:.3e}, 90 % {:.3e}, 99 % {:.3e}, max {:.3e}",
            values.len(),
            quantile(&sorted, 0.0),
            quantile(&sorted, 0.01),
            quantile(&sorted, 0.5),
            quantile(&sorted, 0.99),
            quantile(&sorted, 1.0),
            quantile(&magnitudes, 0.5),
            quantile(&magnitudes, 0.9),
            quantile(&magnitudes, 0.99),
            quantile(&magnitudes, 1.0),
        );
    };
    println!("\nAll bodies: {} cubes, {} cut", all.cubes, all.cut);
    report("sampled 3³ − exact fill", &all.differences);
    report("sampled 9³ − exact fill", &all.fine_differences);
    let cut_differences: Vec<f64> = all
        .differences
        .iter()
        .copied()
        .filter(|d| d.abs() > 0.0)
        .collect();
    println!(
        "cubes whose sampled fill differs from the exact: {}",
        cut_differences.len()
    );
    println!(
        "below 1e-4: sampled {}, exact {}; below 1e-3: {}, {}; below 0.02: {}, {}",
        all.below[0][0],
        all.below[1][0],
        all.below[0][1],
        all.below[1][1],
        all.below[0][2],
        all.below[1][2]
    );
    println!(
        "across the 0.02 floor: {} sampled at or above it are exactly below; {} sampled below are exactly at or above",
        all.floor_down, all.floor_up
    );
    let mut tiny = all.tiny_exact.clone();
    tiny.sort_by(f64::total_cmp);
    println!(
        "the {} cubes sampled below 1e-4, exactly: {} empty (≤ 1e-12), {} below 1e-4, {} 1e-4 to 0.02, {} at or above 0.02; \
         median {:.3e}, max {:.3e}",
        tiny.len(),
        tiny.iter().filter(|&&f| f <= 1e-12).count(),
        tiny.iter().filter(|&&f| f > 1e-12 && f < 1e-4).count(),
        tiny.iter().filter(|&&f| (1e-4..DEFAULT_MIN_FILL).contains(&f)).count(),
        tiny.iter().filter(|&&f| f >= DEFAULT_MIN_FILL).count(),
        quantile(&tiny, 0.5),
        quantile(&tiny, 1.0),
    );
    println!(
        "left out of the lattices: {} cubes holding {:.3} mm³",
        all.left_out,
        all.left_out_volume * 1e9
    );
    println!(
        "weighted volume with the 0.02 floor: sampled {:.3} cm³, exact {:.3} cm³",
        all.floored_volume[0] * 1e6,
        all.floored_volume[1] * 1e6
    );
    report(
        "largest share change per cube, exact eighths − sampled",
        &all.share_moves,
    );
    report(
        "largest share change per cut cube exactly at or above 0.02",
        &all.share_moves_above,
    );
    report(
        "centroid implied by the sampled shares − exact centroid, cut cubes at or above 0.02 (in spacings)",
        &all.centroid_moves,
    );
    report(
        "centroid implied by the exact eighths' shares − exact centroid, same cubes (in spacings)",
        &all.exact_eighth_centroid_moves,
    );
    if let Ok(path) = std::env::var("V1_FILLS_CSV") {
        std::fs::write(&path, csv)?;
        println!("wrote {path}");
    }
    Ok(())
}

/// Lane F1: the lattices the model builds since F1 (`CubeFill::Exact`)
/// against the sampled ones it built before: cubes kept, cubes only one
/// side has, cubes kept for a vertex with no tissue (`UNRESOLVED_FILL`),
/// whole cubes (the aggregation's roots, `extension::INTERIOR_FILL`), and
/// the volume with and without the 0.02 floor.
#[test]
#[ignore = "a census that takes seconds"]
fn measure_the_exact_lattices() -> TestResult {
    use biomech::tissue::extension::INTERIOR_FILL;
    use biomech::tissue::lattice::{EXACT_FILL_ROUNDING, UNRESOLVED_FILL};
    let tissue = TissueDefinition::atlas()?;
    let settings = BodySettings::with_spacing(0.008);
    println!(
        "| body | cubes sampled, exact | only sampled | only exact | kept for a vertex sampled, exact | \
         whole sampled, exact | volume sampled, exact (cm³) | with the floor sampled, exact (cm³) |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    let mut totals = [0.0_f64; 12];
    for muscle in &tissue.muscles {
        let mesh = muscle.surface.mesh()?;
        let h = settings.spacing_for(muscle);
        let sampled = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(h))?;
        let exact = Lattice::from_surface(&mesh, &LatticeSettings::exact(h))?;
        assert_eq!(sampled.origin(), exact.origin());
        assert_eq!(sampled.cells_per_axis(), exact.cells_per_axis());
        // Every vertex is held by the exact lattice, and every share is
        // finite and positive.
        exact.embed_surface(&mesh)?;
        for share in exact.material_shares(&mesh)? {
            assert!(share.iter().all(|s| s.is_finite() && *s > 0.0));
        }
        let set = |lattice: &Lattice| -> std::collections::HashSet<[usize; 3]> {
            lattice.cells().iter().map(|c| c.index).collect()
        };
        let (a, b) = (set(&sampled), set(&exact));
        let unresolved = |l: &Lattice| {
            l.cells()
                .iter()
                .filter(|c| c.fill <= UNRESOLVED_FILL)
                .count()
        };
        let whole = |l: &Lattice| l.cells().iter().filter(|c| c.fill >= INTERIOR_FILL).count();
        let floored = |l: &Lattice| {
            l.cells()
                .iter()
                .map(|c| c.fill.max(DEFAULT_MIN_FILL))
                .sum::<f64>()
                * h.powi(3)
        };
        let row = [
            a.len() as f64,
            b.len() as f64,
            a.difference(&b).count() as f64,
            b.difference(&a).count() as f64,
            unresolved(&sampled) as f64,
            unresolved(&exact) as f64,
            whole(&sampled) as f64,
            whole(&exact) as f64,
            sampled.filled_volume() * 1e6,
            exact.filled_volume() * 1e6,
            floored(&sampled) * 1e6,
            floored(&exact) * 1e6,
        ];
        for (total, value) in totals.iter_mut().zip(row) {
            *total += value;
        }
        let r = row;
        println!(
            "| {} | {}, {} | {} | {} | {}, {} | {}, {} | {:.3}, {:.3} | {:.3}, {:.3} |",
            muscle.name, r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8], r[9], r[10], r[11]
        );
        // The lattice holds the surface's volume, less what rounding or
        // the surface's own folds leave in cubes outside it (exact fills
        // at or below `EXACT_FILL_ROUNDING`, negative ones included).
        let grid = grid_moments(&mesh, &exact.origin(), h, exact.cells_per_axis());
        let outside: Vec<f64> = grid
            .iter()
            .map(|c| c.fill(h))
            .filter(|&f| f <= EXACT_FILL_ROUNDING)
            .collect();
        let dropped = outside.iter().sum::<f64>() * h.powi(3);
        let lowest = outside.iter().copied().fold(0.0, f64::min);
        let closure =
            (exact.filled_volume() + dropped - mesh.signed_volume()).abs() / mesh.signed_volume();
        println!(
            "    {}: lattice − surface {:+.3e} of the volume; cubes left out at or below {EXACT_FILL_ROUNDING:e} hold {:+.3e} mm³, the lowest fill {lowest:+.3e}; closure with them {closure:.1e}",
            muscle.name,
            exact.filled_volume() / mesh.signed_volume() - 1.0,
            dropped * 1e9,
        );
        assert!(closure < 1e-9, "{}: {closure:e}", muscle.name);
    }
    let t = totals;
    println!(
        "| all | {}, {} | {} | {} | {}, {} | {}, {} | {:.3}, {:.3} | {:.3}, {:.3} |",
        t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8], t[9], t[10], t[11]
    );
    Ok(())
}

/// Round F1's diagnostic of the triceps' stall at 120°: the cubes around
/// chosen nodes of the exact lattices (`F1_NODES`, e.g.
/// `triceps_medial:593,573;triceps_lateral:441`), each with its exact and
/// sampled fill and its exact and sampled eighths.
#[test]
#[ignore = "a diagnostic; seconds"]
fn measure_the_cubes_around_nodes() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    let settings = BodySettings::with_spacing(0.008);
    let wanted = std::env::var("F1_NODES").unwrap_or_default();
    let eighths = |s: &[f64; 8]| s.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(" ");
    for entry in wanted.split(';').filter(|e| !e.is_empty()) {
        let (name, nodes) = entry.split_once(':').ok_or("name:nodes")?;
        let muscle = tissue
            .muscles
            .iter()
            .find(|m| m.name == name)
            .ok_or("no such muscle")?;
        let mesh = muscle.surface.mesh()?;
        let h = settings.spacing_for(muscle);
        let sampled = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(h))?;
        let exact = Lattice::from_surface(&mesh, &LatticeSettings::exact(h))?;
        let sampled_shares = sampled.material_shares(&mesh)?;
        let exact_shares = exact.material_shares(&mesh)?;
        // Contact points (`F1_POINTS`, the same form): the surface's
        // vertices, then its triangles' centres; each vertex with the cube
        // that holds it in either lattice.
        let points = std::env::var("F1_POINTS").unwrap_or_default();
        let only = |a: &Lattice, b: &Lattice| -> Vec<[usize; 3]> {
            a.cells()
                .iter()
                .map(|c| c.index)
                .filter(|i| b.cell_at(*i).is_none())
                .collect()
        };
        println!(
            "{name}: {} vertices, {} triangles; cubes only sampled {:?}, only exact {:?}",
            mesh.vertices().len(),
            mesh.triangles().len(),
            only(&sampled, &exact),
            only(&exact, &sampled)
        );
        let (on_sampled, on_exact) = (sampled.embed_surface(&mesh)?, exact.embed_surface(&mesh)?);
        for index in only(&sampled, &exact) {
            let cell = sampled.cell_at(index).ok_or("no cube")?;
            let corner = sampled.cell_corner(cell);
            let held: Vec<usize> = on_sampled
                .points
                .iter()
                .enumerate()
                .filter(|(_, p)| p.cell == cell)
                .map(|(v, _)| v)
                .collect();
            println!(
                "  only sampled {index:?}: corner ({:.4}, {:.4}, {:.4}) m (reference), nodes {:?}, \
                 holds vertices {held:?}",
                corner.x,
                corner.y,
                corner.z,
                sampled.cells()[cell].nodes
            );
        }
        for entry in points.split(';').filter(|e| e.starts_with(name)) {
            for point in entry.split_once(':').map_or("", |p| p.1).split(',') {
                let point: usize = point.trim().parse()?;
                let n = mesh.vertices().len();
                let vertices: Vec<usize> = if point < n {
                    vec![point]
                } else {
                    mesh.triangles()[point - n].iter().map(|&v| v as usize).collect()
                };
                for v in vertices {
                    let (s, e) = (on_sampled.points[v], on_exact.points[v]);
                    let (cs, ce) = (&sampled.cells()[s.cell], &exact.cells()[e.cell]);
                    println!(
                        "  point {point} vertex {v}: exact cube {:?} fill {:.3e} [{}] local {:.2?}; \
                         sampled cube {:?} fill {:.3e} [{}] local {:.2?}",
                        ce.index,
                        ce.fill,
                        eighths(&exact_shares[e.cell]),
                        e.local.as_slice(),
                        cs.index,
                        cs.fill,
                        eighths(&sampled_shares[s.cell]),
                        s.local.as_slice()
                    );
                }
            }
        }
        for node in nodes.split(',').filter(|n| !n.trim().is_empty()) {
            let node: usize = node.trim().parse()?;
            let at = exact.nodes()[node];
            println!(
                "{name} node {node} at ({:.5}, {:.5}, {:.5}) m (reference)",
                at.x, at.y, at.z
            );
            for (index, cell) in exact.cells().iter().enumerate() {
                if !cell.nodes.contains(&node) {
                    continue;
                }
                let other = sampled.cell_at(cell.index);
                println!(
                    "  cube {index} {:?}: exact fill {:.3e} [{}]; sampled fill {} [{}]",
                    cell.index,
                    cell.fill,
                    eighths(&exact_shares[index]),
                    other.map_or("absent".to_owned(), |o| format!(
                        "{:.3e}",
                        sampled.cells()[o].fill
                    )),
                    other.map_or(String::new(), |o| eighths(&sampled_shares[o]))
                );
            }
        }
    }
    Ok(())
}
