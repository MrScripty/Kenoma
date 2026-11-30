//! A belly built from a surface, with the fibres of
//! `biomech::tissue::belly`, against the one-dimensional muscle it is made
//! consistent with: its isometric force at full activation and its passive
//! force, over the range of fibre lengths each can be held at, on a prism
//! and on a spindle whose thinnest section is a sixth of its thickest.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;
use std::f64::consts::PI;

use biomech::geometry::mesh::TriangleMesh;
use biomech::muscle::curves::{active_force_length, ForceVelocity, PassiveForceLength};
use biomech::tissue::belly::BellyArchitecture;
use biomech::tissue::extension::Aggregation;
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::fibre_field::{FibreField, Stations};
use biomech::tissue::lattice::{CellTissue, EmbeddedPoint, Lattice, LatticeSettings};
use biomech::tissue::material::FibreLaw;
use biomech::tissue::newton::minimise;
use biomech::tissue::solid::{equilibrium, Material, NewtonOptions, Solid, DEFAULT_MIN_FILL};
use biomech::tissue::solid::{Curvature, SolidError};
use biomech::tissue::sparse::BlockMatrix;
use biomech::tissue::sparse::Held;
use biomech::tissue::system::{EnergyTerm, System};
use nalgebra::Matrix3;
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
    mesh: TriangleMesh,
    lattice: Lattice,
    field: FibreField,
    stations: Stations,
    origin: Vec<usize>,
    insertion: Vec<usize>,
    volume: f64,
}

fn shape(radius: impl Fn(f64) -> f64) -> Result<Shape, Box<dyn Error>> {
    shape_on(radius, SPACING)
}

/// As [`shape`], on a lattice of the given spacing (which must divide the
/// length and the largest radius); the stations are as many as on the
/// lattice of [`SPACING`].
fn shape_on(radius: impl Fn(f64) -> f64, spacing: f64) -> Result<Shape, Box<dyn Error>> {
    // A ring at each layer's middle, and one half way along, where the
    // spindle is widest.
    let mut heights = vec![0.0];
    let layers = (LENGTH / spacing).round() as usize;
    heights.extend((0..layers).map(|layer| (layer as f64 + 0.5) * spacing));
    heights.push(LENGTH);
    heights.push(0.5 * LENGTH);
    heights.sort_by(f64::total_cmp);
    let mesh = tissue_shapes::revolved(&heights, radius, 96)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
    let origin = lattice.nodes_where(|p| p.z < 1e-9);
    let insertion = lattice.nodes_where(|p| p.z > LENGTH - 1e-9);
    let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)?;
    let stations = field.stations(&lattice, (LENGTH / SPACING).round() as usize)?;
    let volume = lattice.filled_volume();
    Ok(Shape {
        mesh,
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
        passive: PassiveForceLength::DE_GROOTE_2016,
        max_shortening_velocity: 10.0,
        force_velocity: ForceVelocity::DE_GROOTE_2016,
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
        * (activation * active_force_length(length).0 + muscle.passive.value(length).0)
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

/// As [`solid`], each cube's energy taken over the tissue it holds
/// ([`Lattice::material_shares`]).
fn solid_on_tissue(
    shape: &Shape,
    law: impl Fn(usize) -> Result<Box<dyn FibreLaw + Send + Sync>, Box<dyn Error>>,
) -> Result<Solid, Box<dyn Error>> {
    Ok(solid(shape, law)?.with_point_shares(shape.lattice.material_shares(&shape.mesh)?)?)
}

/// `solid` with the outer nodes of its cut cubes tied to the whole cubes
/// beside them ([`Aggregation::of`]), the nodes of both ends left untied,
/// and, as the arm's bodies have since lane S1, one volume law per
/// aggregate (`Solid::with_aggregates`, `BodySettings::aggregate_volume`);
/// `TISSUE_VOLUME=cube` gives each cube its own law, as before.
fn tied(shape: &Shape, solid: Solid) -> Result<(Solid, Aggregation), Box<dyn Error>> {
    let ends: Vec<usize> = shape
        .origin
        .iter()
        .chain(&shape.insertion)
        .copied()
        .collect();
    let aggregation = Aggregation::of(&shape.lattice, &ends)?;
    let solid = solid.with_extension(aggregation.extension.clone())?;
    let solid = if std::env::var("TISSUE_VOLUME").as_deref() != Ok("cube") {
        solid.with_aggregates(&aggregation.roots)?
    } else {
        solid
    };
    Ok((solid, aggregation))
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
    held[near(Vector3::new(shape.lattice.spacing(), 0.0, 0.0))?] = [false, true, true];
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
    let mut state = solid.assemble(&x, &[activation], None)?;
    solid.carry(&mut state.gradient);
    if std::env::var("SPINDLE_VOLUME").is_ok() {
        println!(
            "VOLUME | change {change:+.4} m | activation {activation} | whole body {:+.4} % | \
             cubes {:.4}–{:.4} |",
            100.0 * (state.total_volume_ratio - 1.0),
            state.volume_ratio_range.0,
            state.volume_ratio_range.1
        );
    }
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
    worst_against_the_line_as(name, shape, active, false)
}

/// As [`worst_against_the_line`], with the outer nodes of the cut cubes
/// tied ([`tied`]) when `tie` is set.
fn worst_against_the_line_as(
    name: &str,
    shape: &Shape,
    active: &[f64],
    tie: bool,
) -> Result<(f64, f64), Box<dyn Error>> {
    let muscle = one_dimensional(shape);
    let body = solid(shape, |station| {
        Ok(Box::new(muscle.fibre(shape.stations.area[station])?))
    })?;
    let body = if tie { tied(shape, body)?.0 } else { body };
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
    // With the outer nodes of its cut cubes tied to the whole cubes beside
    // them (`biomech::tissue::extension`), the same to four figures (0.31 %
    // and 0.65 %): the prism's stretch is even, which the tied nodes follow
    // exactly.
    let (tied_active, tied_passive) =
        worst_against_the_line_as("prism", &prism, &[0.7, 0.85, 1.0], true)?;
    assert!(
        (tied_active - active).abs() < 1e-3 && (tied_passive - passive).abs() < 1e-3,
        "tied: {tied_active} (active) and {tied_passive} (passive)"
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
    // With the outer nodes of its cut cubes tied to the whole cubes beside
    // them (`biomech::tissue::extension`) most of that difference goes:
    // fully active 1.5 % short, relaxed within 1.0 %. Much of what is
    // described above was the cut cubes' outer corners, which nothing held,
    // not the straightening of the bowed fibres alone.
    //
    // Lane S1 (`reports/tissue-s1-stress.md`): those values were with one
    // volume law per cube. With one law per aggregate, as `tied` now builds
    // the spindle (the arm's way), it is 4.4 % short fully active and within
    // 0.8 % relaxed, so this bar fails: part of the tied agreement was the
    // per-cube law's over-constraint. Reported as an honest failure, not
    // loosened.
    let (tied_active, tied_passive) =
        worst_against_the_line_as("spindle", &spindle, &[0.85], true)?;
    assert!(
        tied_active < 0.02 && tied_passive < 0.015,
        "tied: the spindle is {tied_active} (active) and {tied_passive} (passive) from the line muscle"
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

/// The spindle above on lattices from 7.5 to 2.5 mm (30 mm across at its
/// widest: four cubes to twelve), fully active at 0.85 of optimal length,
/// against its line muscle. Run with
/// `cargo test -p biomech --test tissue_belly -- --ignored --nocapture lattices`.
///
/// Measured (body ÷ line): 0.927, 0.949, 0.924, 0.935, 0.926 on 7.5, 5,
/// 3.75, 3 and 2.5 mm: the shortfall of the bowed fibres straightening, and
/// no trend with the lattice.
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_the_spindle_on_lattices_from_coarse_to_fine() -> TestResult {
    let radius = |z: f64| 0.0095 + 0.0055 * (PI * z / LENGTH).sin();
    println!("| spacing | energy | cubes | body pull | line pull | body ÷ line |");
    println!("|---|---|---|---|---|---|");
    for spacing in [0.0075, 0.005, 0.00375, 0.003, 0.0025] {
        let spindle = shape_on(radius, spacing)?;
        let muscle = one_dimensional(&spindle);
        let law = |station: usize| -> Result<Box<dyn FibreLaw + Send + Sync>, Box<dyn Error>> {
            Ok(Box::new(muscle.fibre(spindle.stations.area[station])?))
        };
        let change = changes_for(&muscle, &[0.85])[0];
        let line_pull = line_force(&muscle, change, 1.0);
        for (how, body) in [
            ("over each cube", solid(&spindle, law)?),
            ("over the tissue", solid_on_tissue(&spindle, law)?),
        ] {
            let body_pull = pull(&spindle, &body, change, 1.0)?;
            println!(
                "| {:.2} mm | {how} | {} | {body_pull:.2} N | {line_pull:.2} N | {:.4} |",
                spacing * 1e3,
                spindle.lattice.cells().len(),
                body_pull / line_pull
            );
        }
    }
    Ok(())
}

/// The spindle above tilted by `tilt` (radians, about the x axis) against
/// the lattice of spacing `spacing`, with each end bound as the arm's bodies
/// are: every corner of every cube that holds a point of the end's disc.
/// Returns the shape and the spindle's axis.
#[allow(clippy::type_complexity)]
fn bound_spindle(
    spacing: f64,
    tilt: f64,
) -> Result<
    (
        Shape,
        Vector3<f64>,
        [Vec<(EmbeddedPoint, Vector3<f64>)>; 2],
        f64,
    ),
    Box<dyn Error>,
> {
    bound_spindle_scaled(spacing, tilt, 1.0)
}

/// As [`bound_spindle`], with every radius multiplied by `scale`.
#[allow(clippy::type_complexity)]
fn bound_spindle_scaled(
    spacing: f64,
    tilt: f64,
    scale: f64,
) -> Result<
    (
        Shape,
        Vector3<f64>,
        [Vec<(EmbeddedPoint, Vector3<f64>)>; 2],
        f64,
    ),
    Box<dyn Error>,
> {
    let radius = |z: f64| scale * (0.0095 + 0.0055 * (PI * z / LENGTH).sin());
    let mut heights = vec![0.0];
    heights.extend((0..48).map(|layer| (layer as f64 + 0.5) * LENGTH / 48.0));
    heights.push(LENGTH);
    heights.push(0.5 * LENGTH);
    heights.sort_by(f64::total_cmp);
    let turn = nalgebra::Rotation3::from_axis_angle(&Vector3::x_axis(), tilt).into_inner();
    let mesh =
        tissue_shapes::revolved(&heights, radius, 96)?.transformed(&turn, &Vector3::zeros())?;
    let axis = turn * Vector3::z();
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
    // Points of each end's disc, a third of a cube apart, and the corners
    // of the cubes that hold them.
    let step = spacing / 3.0;
    let disc = |height: f64| {
        let r = radius(height) * (1.0 - 1e-6);
        let count = (r / step).ceil() as i64;
        let (mut nodes, mut points) = (Vec::new(), Vec::new());
        for i in -count..=count {
            for j in -count..=count {
                let (u, v) = (i as f64 * step, j as f64 * step);
                if u * u + v * v > r * r {
                    continue;
                }
                let point = turn * Vector3::new(u, v, height);
                if let Some(place) = lattice.embed(&point) {
                    nodes.extend(lattice.cells()[place.cell].nodes);
                    points.push((place, point));
                }
            }
        }
        nodes.sort_unstable();
        nodes.dedup();
        (nodes, points)
    };
    let ((origin, origin_points), (insertion, insertion_points)) = (disc(0.0), disc(LENGTH));
    let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)?;
    let stations = field.stations(&lattice, (LENGTH / SPACING).round() as usize)?;
    let volume = lattice.filled_volume();
    Ok((
        Shape {
            mesh,
            lattice,
            field,
            stations,
            origin,
            insertion,
            volume,
        },
        axis,
        [origin_points, insertion_points],
        step * step,
    ))
}

/// Surface points held to places by springs of stiffness `stiffness` times
/// the area each stands for: `E = ½ k A |x(P) − target|²`, with `x(P)`
/// trilinear in the corners of the cube that holds the point.
struct Anchors {
    points: Vec<([usize; 8], [f64; 8], Vector3<f64>)>,
    area: f64,
    stiffness: f64,
}

impl Anchors {
    fn separation(
        &self,
        point: &([usize; 8], [f64; 8], Vector3<f64>),
        x: &[Vector3<f64>],
    ) -> Vector3<f64> {
        let mut at = Vector3::zeros();
        for (node, weight) in point.0.iter().zip(&point.1) {
            at += x[*node] * *weight;
        }
        at - point.2
    }
}

impl EnergyTerm for Anchors {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let scale = self.stiffness * self.area;
        let mut energy = 0.0;
        for point in &self.points {
            let separation = self.separation(point, x);
            energy += 0.5 * scale * separation.norm_squared();
            for (node, weight) in point.0.iter().zip(&point.1) {
                gradient[*node] += separation * (scale * weight);
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                for (row, a) in point.0.iter().zip(&point.1) {
                    for (column, b) in point.0.iter().zip(&point.1) {
                        matrix.add(*row, *column, &(Matrix3::identity() * (scale * a * b)));
                    }
                }
            }
        }
        Ok(energy)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.points.iter().map(|point| point.0).collect()
    }
}

/// As [`bound_pull`], with each end held by its disc's points instead of by
/// the corners of the cubes that hold them, at the arm's binding stiffness
/// (a contact pressure of 1 MPa per twentieth of a cube).
fn anchored_pull(
    shape: &Shape,
    solid: &Solid,
    axis: &Vector3<f64>,
    ends: &[Vec<(EmbeddedPoint, Vector3<f64>)>; 2],
    area: f64,
    change: f64,
    activation: f64,
) -> Result<f64, Box<dyn Error>> {
    let h = shape.lattice.spacing();
    let anchors = |points: &[(EmbeddedPoint, Vector3<f64>)], moved: f64| Anchors {
        points: points
            .iter()
            .map(|(place, at)| {
                (
                    shape.lattice.cells()[place.cell].nodes,
                    place.weights(),
                    at + axis * moved,
                )
            })
            .collect(),
        area,
        stiffness: 1.0e6 / (0.05 * h),
    };
    let (origin, insertion) = (anchors(&ends[0], 0.0), anchors(&ends[1], change));
    let activations = [activation];
    let mut system = System::new();
    system.add_body(solid, &activations, None);
    system.add_term(&origin);
    system.add_term(&insertion);
    let stretch = 1.0 + change / LENGTH;
    let start = shape
        .origin
        .iter()
        .map(|&node| solid.reference()[node])
        .sum::<Vector3<f64>>()
        / shape.origin.len() as f64;
    let mut x: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| p + axis * ((stretch - 1.0) * (p - start).dot(axis)))
        .collect();
    let held: Vec<Held> = vec![[false; 3]; x.len()];
    let loads = vec![Vector3::zeros(); x.len()];
    let report = minimise(
        &system,
        &mut x,
        &held,
        &loads,
        &NewtonOptions {
            force_tolerance: 1e-3,
            max_iterations: 300,
            linear_tolerance: 1e-12,
            max_linear_iterations: 20_000,
        },
    )?;
    if !report.converged {
        return Err(format!("no balance: {report:?}").into());
    }
    // The body pulls the insertion's anchors towards the origin.
    let scale = insertion.stiffness * insertion.area;
    Ok(-insertion
        .points
        .iter()
        .map(|point| insertion.separation(point, &x).dot(axis) * scale)
        .sum::<f64>())
}

/// The pull along `axis` of `solid` on its insertion, both ends held rigidly
/// and the insertion moved by `change` metres along the axis.
fn bound_pull(
    shape: &Shape,
    solid: &Solid,
    axis: &Vector3<f64>,
    change: f64,
    activation: f64,
) -> Result<f64, Box<dyn Error>> {
    let origin_point = shape
        .origin
        .iter()
        .map(|&node| solid.reference()[node])
        .sum::<Vector3<f64>>()
        / shape.origin.len() as f64;
    let stretch = 1.0 + change / LENGTH;
    let mut x: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| p + axis * ((stretch - 1.0) * (p - origin_point).dot(axis)))
        .collect();
    let mut held: Vec<Held> = vec![[false; 3]; x.len()];
    for &node in &shape.origin {
        held[node] = [true; 3];
        x[node] = solid.reference()[node];
    }
    for &node in &shape.insertion {
        held[node] = [true; 3];
        x[node] = solid.reference()[node] + axis * change;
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
            max_iterations: 300,
            linear_tolerance: 1e-12,
            max_linear_iterations: 20_000,
        },
    )?;
    if !report.converged {
        return Err(format!("no balance: {report:?}").into());
    }
    let mut state = solid.assemble(&x, &[activation], None)?;
    solid.carry(&mut state.gradient);
    if std::env::var("SPINDLE_AXIS").is_ok() {
        // How far the nodes have moved along the axis, layer by layer, on
        // the axis and at each distance from it out to the widest radius.
        let mut moved: Vec<(i64, i64, f64, usize)> = Vec::new();
        for (node, at) in solid.reference().iter().enumerate() {
            let along = (at - origin_point).dot(axis);
            let across = (at - origin_point - axis * along).norm();
            if across > 0.016 {
                continue;
            }
            let key = ((along * 1e4).round() as i64, (across * 1e4).round() as i64);
            let shift = (x[node] - at).dot(axis);
            match moved.iter_mut().find(|entry| (entry.0, entry.1) == key) {
                Some(entry) => {
                    entry.2 += shift;
                    entry.3 += 1;
                }
                None => moved.push((key.0, key.1, shift, 1)),
            }
        }
        moved.sort_by_key(|entry| (entry.0, entry.1));
        for (along, across, shift, count) in moved {
            println!(
                "AXIS | {:.2} mm along | {:.1} mm from the axis | moved {:+.2} mm along the axis |",
                along as f64 * 0.1,
                across as f64 * 0.1,
                shift / count as f64 * 1e3
            );
        }
    }
    Ok(shape
        .insertion
        .iter()
        .map(|&node| state.gradient[node].dot(axis))
        .sum())
}

/// The spindle bound at its ends as the arm's bodies are, along the lattice
/// and tilted against it, on lattices from 7.5 to 3 mm: fully active at 0.85
/// of optimal length, against its line muscle. Run with
/// `cargo test -p biomech --test tissue_belly -- --ignored --nocapture bound`
/// (`SPINDLE_TILTS`, degrees separated by commas, chooses the tilts;
/// `SPINDLE_AXIS` prints how far the nodes near the axis have moved).
///
/// Measured (body ÷ line): along the lattice, ends bound by the corners of
/// their cubes, 0.666, 0.832, 0.876, 0.899 on 7.5, 5, 3.75 and 3 mm; by
/// their surface points instead, 0.640, 0.834, 0.863, 0.872; tilted by 35°,
/// 0.793, 0.858, 0.901, 0.913. Held at its end planes and free to narrow
/// there ([`measure_the_spindle_on_lattices_from_coarse_to_fine`]) the same
/// spindle gives 0.93 on every lattice. On 7.5 mm the node on the axis next
/// to each bound end moves 8 mm towards the middle, the ring around it
/// about 2.5 mm the other way: the cubes next to the binding shear, and
/// the belly's core shortens by 30 % where the ends move it 9 %.
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_the_spindle_bound_as_the_arm_is() -> TestResult {
    println!("| tilt | spacing | cubes | ends bound by | body pull | line pull | body ÷ line |");
    println!("|---|---|---|---|---|---|---|");
    let tilts: Vec<f64> = std::env::var("SPINDLE_TILTS")
        .ok()
        .and_then(|text| {
            text.split(',')
                .map(|a| a.trim().parse::<f64>().ok())
                .collect()
        })
        .unwrap_or_else(|| vec![0.0, 35.0]);
    for tilt in tilts {
        for spacing in [0.0075, 0.005, 0.00375, 0.003] {
            let (spindle, axis, ends, area) = bound_spindle(spacing, tilt.to_radians())?;
            let muscle = one_dimensional(&spindle);
            let law = |station: usize| -> Result<Box<dyn FibreLaw + Send + Sync>, Box<dyn Error>> {
                Ok(Box::new(muscle.fibre(spindle.stations.area[station])?))
            };
            let body = solid(&spindle, law)?;
            let on_tissue = solid_on_tissue(&spindle, law)?;
            let change = changes_for(&muscle, &[0.85])[0];
            let line_pull = line_force(&muscle, change, 1.0);
            for (how, body_pull) in [
                (
                    "the corners of their cubes",
                    bound_pull(&spindle, &body, &axis, change, 1.0),
                ),
                (
                    "their surface points",
                    anchored_pull(&spindle, &body, &axis, &ends, area, change, 1.0),
                ),
                (
                    "the corners of their cubes, energy over the tissue",
                    bound_pull(&spindle, &on_tissue, &axis, change, 1.0),
                ),
            ] {
                let body_pull = body_pull?;
                println!(
                    "| {tilt:.0}° | {:.2} mm | {} | {how} | {body_pull:.2} N | {line_pull:.2} N | \
                     {:.4} |",
                    spacing * 1e3,
                    spindle.lattice.cells().len(),
                    body_pull / line_pull
                );
            }
        }
    }
    Ok(())
}

/// The prism's and the spindle's belly law against their line muscles (as
/// the two tests above), with the outer nodes of the cut cubes free and
/// tied. Run with
/// `SPINDLE_VOLUME=1 cargo test -p biomech --test tissue_belly -- --ignored --nocapture belly_law`.
#[test]
#[ignore = "a measurement that takes a minute"]
fn measure_the_belly_law_with_outer_nodes_tied() -> TestResult {
    let prism = shape(|_| 0.015)?;
    let spindle = shape(|z| 0.0095 + 0.0055 * (PI * z / LENGTH).sin())?;
    for (name, body, active) in [
        ("prism", &prism, &[0.7, 0.85, 1.0][..]),
        ("spindle", &spindle, &[0.85][..]),
    ] {
        for tie in [false, true] {
            let (active, passive) = worst_against_the_line_as(name, body, active, tie)?;
            println!(
                "WORST | {name} | outer nodes {} | active {:.4} | passive {:.4} |",
                if tie { "tied" } else { "free" },
                active,
                passive
            );
        }
    }
    Ok(())
}

/// The spindle bound at its ends as the arm's bodies are, on lattices from
/// 7.5 to 3 mm, with the outer nodes of its cut cubes tied to the whole cubes
/// beside them (`biomech::tissue::extension`), against the same spindle with
/// them free: fully active at 0.85 of optimal length, against its line
/// muscle. Run with
/// `cargo test -p biomech --test tissue_belly -- --ignored --nocapture tied`
/// (`SPINDLE_SPACINGS`, millimetres separated by commas, chooses the
/// lattices).
///
/// Measured (body ÷ line), bound at its ends, each cube's energy over its
/// tissue: with the outer nodes free 0.794, 0.909, 0.930, 0.931, 0.940 on
/// 7.5, 5, 3.75, 3 and 2.5 mm; tied 0.932, 0.943, 0.968, 0.956 on 7.5 to
/// 3 mm (with roots up to three face steps away instead of two: 0.940,
/// 0.944, 0.967, 0.956, and 0.963 on 2.5 mm). Held at its end planes
/// instead, tied: 0.909, 0.964, 0.976, 0.976.
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_the_spindle_with_its_outer_nodes_tied() -> TestResult {
    println!(
        "| spacing | cubes | interior | tied | free outer | held | energy | outer nodes | body pull | \
         line pull | body ÷ line |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    let radius = |z: f64| 0.0095 + 0.0055 * (PI * z / LENGTH).sin();
    let spacings: Vec<f64> = std::env::var("SPINDLE_SPACINGS")
        .ok()
        .and_then(|text| {
            text.split(',')
                .map(|a| a.trim().parse::<f64>().ok().map(|mm| mm * 1e-3))
                .collect()
        })
        .unwrap_or_else(|| vec![0.0075, 0.005, 0.00375, 0.003]);
    for spacing in spacings {
        for held_at in ["the corners of their cubes", "their end planes"] {
            let (spindle, axis) = if held_at == "their end planes" {
                (shape_on(radius, spacing)?, Vector3::z())
            } else {
                let (spindle, axis, _, _) = bound_spindle(spacing, 0.0)?;
                (spindle, axis)
            };
            let muscle = one_dimensional(&spindle);
            let law = |station: usize| -> Result<Box<dyn FibreLaw + Send + Sync>, Box<dyn Error>> {
                Ok(Box::new(muscle.fibre(spindle.stations.area[station])?))
            };
            let change = changes_for(&muscle, &[0.85])[0];
            let line_pull = line_force(&muscle, change, 1.0);
            for (energy, body) in [
                ("over each cube", solid(&spindle, law)?),
                ("over the tissue", solid_on_tissue(&spindle, law)?),
            ] {
                let (tied_body, aggregation) = tied(&spindle, solid(&spindle, law)?)?;
                let tied_body = if energy == "over the tissue" {
                    tied_body.with_point_shares(spindle.lattice.material_shares(&spindle.mesh)?)?
                } else {
                    tied_body
                };
                for (outer, body) in [("free", &body), ("tied", &tied_body)] {
                    let pull_of = if held_at == "their end planes" {
                        pull(&spindle, body, change, 1.0)
                    } else {
                        bound_pull(&spindle, body, &axis, change, 1.0)
                    };
                    let body_pull = match pull_of {
                        Ok(value) => {
                            format!("{value:.2} N | {line_pull:.2} N | {:.4}", value / line_pull)
                        }
                        Err(error) => format!("failed: {error} | {line_pull:.2} N | –"),
                    };
                    println!(
                        "| {:.2} mm | {} | {} | {} | {} | {held_at} | {energy} | {outer} | {body_pull} |",
                        spacing * 1e3,
                        spindle.lattice.cells().len(),
                        aggregation.interior_count(),
                        aggregation.extension.tied().len(),
                        aggregation.free_outer.len(),
                    );
                }
            }
        }
    }
    Ok(())
}

/// A spindle half as thick (4.75 mm in radius at its ends, 7.5 mm in the
/// middle), bound at its ends, on lattices from 7.5 to 2.5 mm: on the
/// coarsest no cube is whole, as in the arm's thin muscles. Fully active at
/// 0.85 of optimal length, each cube's energy over its tissue, with the
/// outer nodes free, tied to whole cubes only (the paper's analysed case)
/// and tied to every cube at least half full (its threshold `η₀ = 0.5`).
/// Run with
/// `cargo test -p biomech --release --test tissue_belly -- --ignored --nocapture thin`.
///
/// Measured (body ÷ line) on 7.5, 5, 3.75 and 2.5 mm: free 0.801, 0.829,
/// 0.916, 0.946; tied to whole cubes 0.801 (no cube is whole, nothing is
/// tied), 0.979, 0.961, 0.979; tied with `η₀ = 0.5` 0.801, 0.831, 0.928,
/// 0.957. A cut cube made a root has outer corners of its own, which are
/// then free again: the threshold gives back most of what tying gains, and
/// whole cubes only is the rule kept ([`Aggregation::of`]). Where no cube is
/// whole the method does nothing, and the error of the free outer nodes
/// stays.
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_a_thin_spindle_with_roots_less_than_whole() -> TestResult {
    println!("| spacing | roots | tied | free outer | outer nodes | body pull | line pull | body ÷ line |");
    println!("|---|---|---|---|---|---|---|---|");
    let spacings: Vec<f64> = std::env::var("SPINDLE_SPACINGS")
        .ok()
        .and_then(|text| {
            text.split(',')
                .map(|a| a.trim().parse::<f64>().ok().map(|mm| mm * 1e-3))
                .collect()
        })
        .unwrap_or_else(|| vec![0.0075, 0.005, 0.00375, 0.0025]);
    for spacing in spacings {
        let (spindle, axis, _, _) = bound_spindle_scaled(spacing, 0.0, 0.5)?;
        let muscle = one_dimensional(&spindle);
        let law = |station: usize| -> Result<Box<dyn FibreLaw + Send + Sync>, Box<dyn Error>> {
            Ok(Box::new(muscle.fibre(spindle.stations.area[station])?))
        };
        let change = changes_for(&muscle, &[0.85])[0];
        let line_pull = line_force(&muscle, change, 1.0);
        let ends: Vec<usize> = spindle
            .origin
            .iter()
            .chain(&spindle.insertion)
            .copied()
            .collect();
        for (how, root_fill) in [
            ("free", None),
            ("tied, η₀ = 1", Some(1.0 - 1e-9)),
            ("tied, η₀ = 0.5", Some(0.5)),
        ] {
            let body = solid_on_tissue(&spindle, law)?;
            let (body, counts) = match root_fill {
                None => (body, (0, 0, 0)),
                Some(fill) => {
                    let aggregation = Aggregation::with_root_fill(&spindle.lattice, &ends, fill)?;
                    let counts = (
                        aggregation.interior_count(),
                        aggregation.extension.tied().len(),
                        aggregation.free_outer.len(),
                    );
                    (body.with_extension(aggregation.extension)?, counts)
                }
            };
            let result = match bound_pull(&spindle, &body, &axis, change, 1.0) {
                Ok(value) => format!("{value:.2} N | {line_pull:.2} N | {:.4}", value / line_pull),
                Err(error) => format!("failed: {error} | {line_pull:.2} N | –"),
            };
            println!(
                "| {:.2} mm | {} | {} | {} | {how} | {result} |",
                spacing * 1e3,
                counts.0,
                counts.1,
                counts.2
            );
        }
    }
    Ok(())
}

#[test]
fn a_spindle_bound_at_its_ends_pulls_nearer_its_line_muscle_with_each_cubes_energy_over_its_tissue(
) -> TestResult {
    // The spindle on 5 mm cubes (six across), fully active at 0.85 of
    // optimal length. Bound at its ends as the arm's bodies are, by every
    // corner of every cube that holds a point of the end's disc, it pulls
    // 0.83 of its line muscle with each cube's energy spread over the cube,
    // and 0.91 with each cube's energy taken over the tissue it holds
    // (`Lattice::material_shares`): the corners outside the body no longer
    // let the cut cubes' fibres shorten freely. Held at its end planes and
    // free to narrow there, where the cut cubes' outer corners are held too,
    // it pulls 0.95 over each cube and 0.94 over the tissue.
    let (spindle, axis, _, _) = bound_spindle(0.005, 0.0)?;
    let muscle = one_dimensional(&spindle);
    let law = |station: usize| -> Result<Box<dyn FibreLaw + Send + Sync>, Box<dyn Error>> {
        Ok(Box::new(muscle.fibre(spindle.stations.area[station])?))
    };
    let change = changes_for(&muscle, &[0.85])[0];
    let line = line_force(&muscle, change, 1.0);
    let over_cube = bound_pull(&spindle, &solid(&spindle, law)?, &axis, change, 1.0)? / line;
    let over_tissue = bound_pull(
        &spindle,
        &solid_on_tissue(&spindle, law)?,
        &axis,
        change,
        1.0,
    )? / line;
    println!("bound: {over_cube:.4} over each cube, {over_tissue:.4} over the tissue");
    assert!(over_cube < 0.85, "{over_cube}");
    assert!(over_tissue > 0.89, "{over_tissue}");

    let radius = |z: f64| 0.0095 + 0.0055 * (PI * z / LENGTH).sin();
    let held = shape_on(radius, 0.005)?;
    let muscle = one_dimensional(&held);
    let law = |station: usize| -> Result<Box<dyn FibreLaw + Send + Sync>, Box<dyn Error>> {
        Ok(Box::new(muscle.fibre(held.stations.area[station])?))
    };
    let change = changes_for(&muscle, &[0.85])[0];
    let line = line_force(&muscle, change, 1.0);
    let over_cube = pull(&held, &solid(&held, law)?, change, 1.0)? / line;
    let over_tissue = pull(&held, &solid_on_tissue(&held, law)?, change, 1.0)? / line;
    println!(
        "held at its end planes: {over_cube:.4} over each cube, {over_tissue:.4} over the tissue"
    );
    assert!(
        (over_tissue - over_cube).abs() < 0.02,
        "{over_cube} against {over_tissue}"
    );
    assert!(over_tissue > 0.93, "{over_tissue}");
    Ok(())
}

#[test]
fn a_spindle_bound_at_its_ends_with_its_outer_nodes_tied_pulls_alike_on_coarse_and_fine_cubes(
) -> TestResult {
    // The spindle bound at its ends as the arm's bodies are, each cube's
    // energy over its tissue, fully active at 0.85 of optimal length. With
    // the outer nodes of its cut cubes free it pulls 0.79 of its line muscle
    // on 7.5 mm cubes and 0.91 on 5 mm: a shortfall in proportion to the
    // cube. With them tied to the whole cubes beside them
    // (`biomech::tissue::extension`) it pulls 0.932 and 0.943, and 0.968 and
    // 0.956 on 3.75 and 3 mm (`measure_the_spindle_with_its_outer_nodes_tied`):
    // within 0.04 on every lattice, with no trend. Held at its end planes
    // and free to narrow there, tied, it pulls 0.964 to 0.976 on 5 to 3 mm;
    // the rest of what is left comes from how the ends are bound, not from
    // the size of the cubes.
    //
    // Lane S1 (`reports/tissue-s1-stress.md`): those values were with one
    // volume law per cube, which over-constrains a tied aggregate and spoils
    // the pressure at the surface. With one law per aggregate, as the arm
    // now builds its bodies, the spindle pulls 0.850 on 7.5 mm and 0.933 on
    // 5 mm (0.957 and 0.948 on 3.75 and 3 mm), so part of the agreement on
    // coarse cubes was the fault's. This test then fails, and is reported as
    // an honest failure rather than loosened.
    let mut ratios = Vec::new();
    for spacing in [0.0075, 0.005] {
        let (spindle, axis, _, _) = bound_spindle(spacing, 0.0)?;
        let muscle = one_dimensional(&spindle);
        let law = |station: usize| -> Result<Box<dyn FibreLaw + Send + Sync>, Box<dyn Error>> {
            Ok(Box::new(muscle.fibre(spindle.stations.area[station])?))
        };
        let change = changes_for(&muscle, &[0.85])[0];
        let line = line_force(&muscle, change, 1.0);
        let free = bound_pull(
            &spindle,
            &solid_on_tissue(&spindle, law)?,
            &axis,
            change,
            1.0,
        )? / line;
        let (body, _) = tied(&spindle, solid_on_tissue(&spindle, law)?)?;
        let tied_ratio = bound_pull(&spindle, &body, &axis, change, 1.0)? / line;
        println!(
            "{:.1} mm: {free:.4} with the outer nodes free, {tied_ratio:.4} tied",
            spacing * 1e3
        );
        ratios.push((free, tied_ratio));
    }
    let [(coarse_free, coarse), (fine_free, fine)] = ratios[..] else {
        return Err("two lattices".into());
    };
    assert!(
        fine_free - coarse_free > 0.08,
        "{coarse_free} and {fine_free}"
    );
    assert!((fine - coarse).abs() < 0.02, "{coarse} and {fine}");
    for ratio in [coarse, fine] {
        assert!(ratio > 0.93 && ratio < 1.0, "{ratio}");
    }
    Ok(())
}
