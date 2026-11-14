//! A belly built from a surface, with the fibres of
//! `biomech::tissue::belly`, against the one-dimensional muscle it is made
//! consistent with: its isometric force at full activation and its passive
//! force, over the range of fibre lengths each can be held at, on a prism
//! and on a spindle whose thinnest section is a sixth of its thickest.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;
use std::f64::consts::PI;

use biomech::muscle::curves::{active_force_length, passive_force_length};
use biomech::tissue::belly::BellyArchitecture;
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::fibre_field::{FibreField, Stations};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::material::FibreLaw;
use biomech::tissue::solid::{equilibrium, Material, NewtonOptions, Solid, DEFAULT_MIN_FILL};
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

/// Specific tension used to size the one-dimensional muscle, in pascals
/// (saul2015's 50.8 N/cm², as in the arm).
const SPECIFIC_TENSION: f64 = 5.08e5;

/// Ground substance as in the arm (`models/arm/tissue-spec.toml`).
const SHEAR: f64 = 5230.0;
const BULK: f64 = 1.0e8;

/// Lattice spacing, in metres. The shapes' largest radii are whole numbers
/// of spacings, so that a line of nodes runs along the axis.
const SPACING: f64 = 0.005;

/// Length of each shape along its axis, in metres: a whole number of
/// spacings, so that its ends are planes of nodes.
const LENGTH: f64 = 0.12;

/// A shape built into a lattice with fibres from its lower end to its upper.
struct Shape {
    lattice: Lattice,
    field: FibreField,
    stations: Stations,
    origin: Vec<usize>,
    insertion: Vec<usize>,
    volume: f64,
}

fn shape(radius: impl Fn(f64) -> f64) -> Result<Shape, Box<dyn Error>> {
    // A ring at each layer's middle, and one half way along, where the
    // spindle is widest.
    let mut heights = vec![0.0];
    let layers = (LENGTH / SPACING).round() as usize;
    heights.extend((0..layers).map(|layer| (layer as f64 + 0.5) * SPACING));
    heights.push(LENGTH);
    heights.push(0.5 * LENGTH);
    heights.sort_by(f64::total_cmp);
    let mesh = tissue_shapes::revolved(&heights, radius, 96)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(SPACING))?;
    let origin = lattice.nodes_where(|p| p.z < 1e-9);
    let insertion = lattice.nodes_where(|p| p.z > LENGTH - 1e-9);
    let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)?;
    let stations = field.stations(&lattice, layers)?;
    let volume = lattice.filled_volume();
    Ok(Shape {
        lattice,
        field,
        stations,
        origin,
        insertion,
        volume,
    })
}

/// The one-dimensional muscle of a shape: optimal fibre length 0.6 of the
/// belly (so the fibres are shorter than the belly, as a real muscle's
/// are), pennation 10°, fibres at optimal length in the reference shape,
/// and the peak force of `SPECIFIC_TENSION` on the volume over the optimal
/// fibre length.
fn one_dimensional(shape: &Shape) -> BellyArchitecture {
    let belly = shape.stations.length();
    let optimal = 0.6 * belly;
    BellyArchitecture {
        peak_force: SPECIFIC_TENSION * shape.volume / optimal,
        optimal_fibre_length: optimal,
        pennation_at_optimal: 10.0_f64.to_radians(),
        reference_norm_length: 1.0,
        belly_length: belly,
        passive_strain_at_peak: 0.6,
        max_shortening_velocity: 10.0,
    }
}

/// Force along the path of the one-dimensional muscle with its fibres'
/// extent changed by `change` metres from the reference, at `activation`.
fn line_force(muscle: &BellyArchitecture, change: f64, activation: f64) -> f64 {
    let width = muscle.pennation_at_optimal.sin();
    let reference = (muscle.reference_norm_length.powi(2) - width * width).sqrt();
    let extent = reference + change / muscle.optimal_fibre_length;
    let length = (extent * extent + width * width).sqrt();
    muscle.peak_force
        * (activation * active_force_length(length).0
            + passive_force_length(length, muscle.passive_strain_at_peak).0)
        * extent
        / length
}

/// A solid of `shape` in which each cube carries the fibre law `law(k)` of
/// its station `k`.
fn solid(
    shape: &Shape,
    law: impl Fn(usize) -> Result<Box<dyn FibreLaw + Send + Sync>, Box<dyn Error>>,
) -> Result<Solid, Box<dyn Error>> {
    let materials = (0..shape.stations.count())
        .map(|station| {
            Ok(Material {
                shear_modulus: SHEAR,
                bulk_modulus: BULK,
                fibre_law: Some(law(station)?),
            })
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
    Ok(shape.lattice.solid(materials, |cell| CellTissue {
        material: shape
            .stations
            .station_of(shape.field.potential_at_centre(&shape.lattice, cell)),
        fibre: shape.field.directions()[cell],
        activation_group: 0,
    })?)
}

/// The pull of `solid` on its upper end, with both ends held flat and the
/// upper moved by `change` metres along the axis, at `activation`. The ends
/// are free to narrow: their nodes are held along the axis only, and two
/// nodes of the lower end, on the axis and beside it, are held across it as
/// well, which stops the body sliding or turning without holding it where
/// an even stretch would move it.
fn pull(shape: &Shape, solid: &Solid, change: f64, activation: f64) -> Result<f64, Box<dyn Error>> {
    // Start from the evenly stretched shape.
    let stretch = 1.0 + change / LENGTH;
    let mut x: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| Vector3::new(p.x, p.y, stretch * p.z))
        .collect();
    let mut held: Vec<Held> = vec![[false; 3]; x.len()];
    for &node in shape.origin.iter().chain(&shape.insertion) {
        held[node] = [false, false, true];
    }
    let near = |at: Vector3<f64>| {
        shape
            .origin
            .iter()
            .copied()
            .find(|&node| (solid.reference()[node] - at).norm() < 1e-9)
            .ok_or("no node there")
    };
    held[near(Vector3::zeros())?] = [true; 3];
    held[near(Vector3::new(SPACING, 0.0, 0.0))?] = [false, true, true];
    for &node in &shape.insertion {
        x[node] = solid.reference()[node] + Vector3::z() * change;
    }
    let loads = vec![Vector3::zeros(); x.len()];
    let report = equilibrium(
        solid,
        &mut x,
        &held,
        &loads,
        &[activation],
        &NewtonOptions {
            force_tolerance: 1e-3,
            max_iterations: 200,
            linear_tolerance: 1e-12,
            max_linear_iterations: 20_000,
        },
    )?;
    if !report.converged {
        return Err(format!("no balance at a change of {change} m: {report:?}").into());
    }
    let state = solid.assemble(&x, &[activation], None)?;
    Ok(shape
        .insertion
        .iter()
        .map(|&node| state.gradient[node].z)
        .sum())
}

/// Changes of length, in metres, that put the one-dimensional muscle's
/// fibres at the normalised lengths `lengths` (with its pennation).
fn changes_for(muscle: &BellyArchitecture, lengths: &[f64]) -> Vec<f64> {
    let width = muscle.pennation_at_optimal.sin();
    let reference = (muscle.reference_norm_length.powi(2) - width * width).sqrt();
    lengths
        .iter()
        .map(|&length| {
            ((length * length - width * width).sqrt() - reference) * muscle.optimal_fibre_length
        })
        .collect()
}

/// Pull of the ground substance of `shape` at an even stretch `stretch`
/// along its axis: uniaxial tension of the incompressible neo-Hookean
/// solid, `μ (λ − λ⁻²)` per unit of reference area, on the stations in
/// series (the harmonic mean of their areas). The one-dimensional muscle
/// has no such term.
fn ground_substance_pull(shape: &Shape, stretch: f64) -> f64 {
    let stations = &shape.stations;
    let compliance: f64 = (0..stations.count())
        .map(|k| stations.thickness[k] / stations.area[k])
        .sum();
    SHEAR * (stretch - stretch.powi(-2)) * stations.length() / compliance
}

/// Largest relative differences between the body's pull and the line
/// muscle's plus the ground substance's: fully active at the normalised
/// fibre lengths `active`, and relaxed at 1.15, 1.30 and 1.45; with the
/// table printed.
fn worst_against_the_line(
    name: &str,
    shape: &Shape,
    active: &[f64],
) -> Result<(f64, f64), Box<dyn Error>> {
    let muscle = one_dimensional(shape);
    let body = solid(shape, |station| {
        Ok(Box::new(muscle.fibre(shape.stations.area[station])?))
    })?;
    let mut worst = [0.0_f64; 2];
    println!(
        "| shape | activation | normalised fibre length | body pull | line pull | ground \
         substance | body ÷ (line + ground substance) |"
    );
    println!("|---|---|---|---|---|---|---|");
    let passive = [1.15, 1.3, 1.45];
    for (slot, activation, lengths) in [(0, 1.0, active), (1, 0.0, &passive[..])] {
        for (length, change) in lengths.iter().zip(changes_for(&muscle, lengths)) {
            let body_pull = pull(shape, &body, change, activation)?;
            let line_pull = line_force(&muscle, change, activation);
            let matrix = ground_substance_pull(shape, 1.0 + change / shape.stations.length());
            let ratio = body_pull / (line_pull + matrix);
            println!(
                "| {name} | {activation} | {length:.2} | {body_pull:.2} N | {line_pull:.2} N | \
                 {matrix:+.2} N | {ratio:.4} |"
            );
            worst[slot] = worst[slot].max((ratio - 1.0).abs());
        }
    }
    Ok((worst[0], worst[1]))
}

#[test]
fn a_prism_with_belly_fibres_pulls_as_its_one_dimensional_muscle() -> TestResult {
    // A round prism 30 mm in diameter: every station alike, every fibre
    // straight. Within 1 % of the line muscle (with the ground substance's
    // own pull) at every length, active on the rising side and at the
    // optimum, passive beyond it.
    let prism = shape(|_| 0.015)?;
    let (active, passive) = worst_against_the_line("prism", &prism, &[0.7, 0.85, 1.0])?;
    assert!(
        active < 0.01 && passive < 0.01,
        "the prism is {active} (active) and {passive} (passive) from the line muscle"
    );
    Ok(())
}

#[test]
fn a_spindle_with_belly_fibres_pulls_nearly_as_its_one_dimensional_muscle_and_one_with_the_specific_tension_does_not(
) -> TestResult {
    // A spindle 9.5 mm in radius at its ends and 15 mm in the middle: its
    // thinnest station has less than half the area of its thickest, about
    // the range of the arm's bellies away from their ends.
    let spindle = shape(|z| 0.0095 + 0.0055 * (PI * z / LENGTH).sin())?;
    let areas = &spindle.stations.area;
    let (smallest, largest) = (
        areas.iter().copied().fold(f64::INFINITY, f64::min),
        areas.iter().copied().fold(0.0, f64::max),
    );
    assert!(
        smallest / largest < 0.45,
        "areas {smallest} to {largest} m²"
    );

    // With the belly law: relaxed within 5 % of the line muscle (4.0 % at 1.45,
    // 1.2 % at 1.15); fully active
    // on the rising side at 0.85 of optimal length, within 6 %. Fully active,
    // the stations' fibres are all at one length, but shorter than the
    // shortening of the whole belly gives: the active tension straightens
    // the spindle's bowed fibres (its thick middle narrows, its ends
    // thicken), a change of shape that a line muscle does not have. At 0.70
    // the shortfall is 10 %; held still at the optimum, the active belly has
    // no stable even stretch at all (its stations part to either side of the
    // optimum, as on the falling side: `biomech::tissue::rate`), and a finer
    // lattice does not bring the static solve at 0.70 to balance.
    let (active, passive) = worst_against_the_line("spindle", &spindle, &[0.85])?;
    assert!(
        active < 0.06 && passive < 0.05,
        "the spindle is {active} (active) and {passive} (passive) from the line muscle"
    );

    // The same spindle with the fibre law the arm used before: the specific
    // tension as the peak stress everywhere and the fibres stretching with
    // the belly. At the same length it pulls with less than half of the
    // line muscle's force (0.46; the belly law 0.95): its stations are only as strong as the
    // specific tension on their own area, and its fibres are as long as the
    // belly, so they have shortened less.
    let muscle = one_dimensional(&spindle);
    let uniform = solid(&spindle, |_| {
        Ok(Box::new(MuscleFibre {
            peak_stress: SPECIFIC_TENSION,
            reference_norm_length: 1.0,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        }))
    })?;
    let change = changes_for(&muscle, &[0.85])[0];
    let before = pull(&spindle, &uniform, change, 1.0)?;
    let line = line_force(&muscle, change, 1.0);
    println!(
        "spindle with the specific tension as its peak stress, at 0.85 of optimal length: \
         {before:.1} N against the line muscle's {line:.1} N"
    );
    assert!(before < 0.5 * line);
    Ok(())
}
