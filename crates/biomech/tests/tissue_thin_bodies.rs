//! Muscles thinner than one cube (lane T, stage F0, item 1; report R22b
//! section 7.1).
//!
//! Every one of the forearm's 21 muscles is thinner than one of the arm's
//! 8 mm cubes (2V/A 2.1 to 5.8 mm). A body built on cubes as thick as it is
//! cannot bend or vary across itself: inside a cube the trilinear map is
//! affine along each line of the lattice (R14k, R12a), and a fully
//! integrated brick bent across its thickness carries a parasitic shear
//! that stiffens it. What resolves a thin muscle is cubes finer than its
//! thickness, in that body alone: each body builds its own lattice
//! (`biomech_arm::tissue_arm::BodySettings::spacings`), and contact between
//! bodies is between their surfaces, so a body on finer cubes beside bodies
//! on coarser ones needs no constraint between the lattices (no hanging
//! nodes). That is local refinement by body.
//!
//! **The case with a closed form.** A strip of the muscle's ground
//! substance (shear modulus 5,230 Pa, `eby2015`; bulk modulus 1e8 Pa,
//! `models/arm/tissue-spec.toml`), 3 mm square in section (about the
//! thinnest forearm muscles' 2V/A) and 96 mm long, clamped at both ends,
//! one end moved across the strip by 0.1 mm without turning: a clamped and
//! guided beam, whose stiffness by Timoshenko's beam theory is
//!
//! ```text
//! k = 1 / ( L³ / (12 E I) + L / (κ G A) )
//! ```
//!
//! with `E = 9Kμ/(3K+μ)`, `G = μ`, `I = t⁴/12`, `A = t²` and the shear
//! factor of a rectangle, `κ = 5/6` (Timoshenko & Gere, *Mechanics of
//! Materials*; the shear term is 0.4 % of the bending term here). The strip
//! is built as the arm's bodies are: laid over a lattice from its surface,
//! each cube's energy over the tissue it holds, the outer nodes tied to the
//! whole cubes beside them.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::tissue::extension::Aggregation;
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::solid::{equilibrium, Material, NewtonOptions};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

/// The muscle's ground substance (`models/arm/tissue-spec.toml`).
const SHEAR: f64 = 5230.0;
const BULK: f64 = 1.0e8;
const THICKNESS: f64 = 0.003;
const LENGTH: f64 = 0.096;
const SHIFT: f64 = 1.0e-4;

/// Stiffness of the clamped and guided strip by beam theory, in N/m.
fn closed_form() -> f64 {
    let young = 9.0 * BULK * SHEAR / (3.0 * BULK + SHEAR);
    let inertia = THICKNESS.powi(4) / 12.0;
    let area = THICKNESS * THICKNESS;
    1.0 / (LENGTH.powi(3) / (12.0 * young * inertia) + LENGTH / (5.0 / 6.0 * SHEAR * area))
}

/// Stiffness of the strip on cubes of edge `spacing`, and the number of
/// nodes: the force that holds its moved end, over the move.
fn on_cubes(spacing: f64) -> Result<(f64, usize), Box<dyn Error>> {
    // One cube of grip beyond each end, so that the clamps lie on the
    // lattice's node planes at x = 0 and x = LENGTH (the lattice starts at
    // the surface's lowest corner).
    let min = Vector3::new(-spacing, 0.0, 0.0);
    let size = Vector3::new(LENGTH + 2.0 * spacing, THICKNESS, THICKNESS);
    let divisions = [(size.x / 0.0005).round() as usize, 6, 6];
    let mesh = tissue_shapes::box_surface(min, size, divisions)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
    let solid = lattice
        .solid(
            vec![Material {
                shear_modulus: SHEAR,
                bulk_modulus: BULK,
                fibre_law: None,
            }],
            |_| CellTissue {
                material: 0,
                fibre: Vector3::x(),
                activation_group: 0,
            },
        )?
        .with_point_shares(lattice.material_shares(&mesh)?)?;
    let tolerance = 1e-9 * spacing;
    let clamped: Vec<usize> = (0..lattice.nodes().len())
        .filter(|&n| lattice.nodes()[n].x <= tolerance)
        .collect();
    let moved: Vec<usize> = (0..lattice.nodes().len())
        .filter(|&n| lattice.nodes()[n].x >= LENGTH - tolerance)
        .collect();
    let bound: Vec<usize> = clamped.iter().chain(&moved).copied().collect();
    let solid = solid.with_extension(Aggregation::of(&lattice, &bound)?.extension)?;
    let mut x = lattice.nodes().to_vec();
    let mut held = vec![[false; 3]; x.len()];
    for &node in &bound {
        held[node] = [true; 3];
    }
    for &node in &moved {
        x[node].z += SHIFT;
    }
    let loads = vec![Vector3::zeros(); x.len()];
    let report = equilibrium(
        &solid,
        &mut x,
        &held,
        &loads,
        &[0.0],
        &NewtonOptions {
            // The end is held by 1.4e-7 N (beam theory); the search's floor
            // beside the bulk modulus is about 1e-12 N, and 2e-11 N is
            // 1.4e-4 of the holding force.
            force_tolerance: 2e-11,
            max_iterations: 50,
            linear_tolerance: 1e-12,
            max_linear_iterations: 100_000,
        },
    )?;
    if !report.converged {
        return Err(format!("{spacing} m: no balance ({} N left)", report.residual).into());
    }
    let mut gradient = solid.assemble(&x, &[0.0], None)?.gradient;
    solid.carry(&mut gradient);
    let force: f64 = moved.iter().map(|&node| gradient[node].z).sum();
    Ok((force / SHIFT, x.len()))
}

#[test]
fn a_strip_thinner_than_its_cubes_is_too_stiff_and_finer_cubes_converge_on_beam_theory(
) -> TestResult {
    let exact = closed_form();
    println!(
        "clamped and guided strip, {} mm square, {} mm long: beam theory {exact:.6e} N/m",
        THICKNESS * 1e3,
        LENGTH * 1e3
    );
    println!("cube (mm) | cubes across | nodes | stiffness (N/m) | over beam theory");
    let mut errors = Vec::new();
    for spacing in [
        0.008, 0.006, 0.004, 0.003, 0.002, 0.0015, 0.001, 0.00075, 0.0005,
    ] {
        let (stiffness, nodes) = on_cubes(spacing)?;
        let ratio = stiffness / exact;
        println!(
            "{:9.2} | {:12.2} | {nodes:5} | {stiffness:15.6e} | {ratio:.4}",
            spacing * 1e3,
            THICKNESS / spacing
        );
        errors.push((spacing, ratio - 1.0));
    }
    // One cube or less across: the strip cannot bend within its cube (the
    // trilinear map is affine across the cube), and it errs by more than
    // any lattice that resolves it.
    let worst_resolved = errors
        .iter()
        .filter(|(h, _)| *h <= THICKNESS / 2.0 + 1e-12)
        .map(|(_, e)| e.abs())
        .fold(0.0, f64::max);
    for &(spacing, error) in errors.iter().filter(|(h, _)| *h >= THICKNESS) {
        assert!(
            error.abs() > worst_resolved,
            "{spacing} m cubes: {error:+.3} against beam theory (resolved at worst {worst_resolved:.3})"
        );
    }
    // Resolved: from two cubes across, the error falls every time the
    // cubes shrink, and is within 5 % of beam theory throughout.
    let resolved: Vec<&(f64, f64)> = errors
        .iter()
        .filter(|(h, _)| *h <= THICKNESS / 2.0 + 1e-12)
        .collect();
    for pair in resolved.windows(2) {
        assert!(
            pair[1].1.abs() < pair[0].1.abs(),
            "{} m: {:+.4}, then {} m: {:+.4}",
            pair[0].0,
            pair[0].1,
            pair[1].0,
            pair[1].1
        );
    }
    assert!(resolved.iter().all(|(_, e)| e.abs() < 0.05));
    // The converged case: the last three lattices (1, 0.75, 0.5 mm) fitted
    // to e(h) = e₀ + C hᵖ (Richardson extrapolation). The strip converges,
    // and to beam theory within t / L, the size of the three-dimensional
    // effects at the clamped ends that beam theory leaves out (judgement).
    let at = |h: f64| {
        errors
            .iter()
            .find(|(spacing, _)| (spacing - h).abs() < 1e-12)
            .map(|(_, e)| *e)
            .ok_or("missing spacing")
    };
    let (h1, h2, h3) = (0.001, 0.00075, 0.0005);
    let (e1, e2, e3) = (at(h1)?, at(h2)?, at(h3)?);
    let ratio = (e1 - e2) / (e2 - e3);
    // Solve (h1ᵖ − h2ᵖ) / (h2ᵖ − h3ᵖ) = ratio for p by bisection.
    let gap = |p: f64| (h1.powf(p) - h2.powf(p)) / (h2.powf(p) - h3.powf(p)) - ratio;
    let (mut low, mut high) = (0.1, 6.0);
    if gap(low) * gap(high) > 0.0 {
        return Err(format!("no order fits the ratio {ratio}").into());
    }
    for _ in 0..100 {
        let middle = 0.5 * (low + high);
        if gap(low) * gap(middle) <= 0.0 {
            high = middle;
        } else {
            low = middle;
        }
    }
    let order = 0.5 * (low + high);
    let converged = e3 - (e2 - e3) * h3.powf(order) / (h2.powf(order) - h3.powf(order));
    println!(
        "observed order {order:.2}; converged stiffness {:.4} of beam theory; the finest lattice \
         {:+.4} from it",
        1.0 + converged,
        e3 - converged
    );
    assert!(order > 0.5, "order {order}");
    assert!(
        converged.abs() < THICKNESS / LENGTH,
        "converged {converged:+.4}"
    );
    assert!(
        (e3 - converged).abs() < 0.015,
        "finest {e3:+.4}, converged {converged:+.4}"
    );
    Ok(())
}
