//! Bodies on a regular lattice of bricks: partly filled bricks, a body built
//! from a closed surface, fibre directions from the shape, and tendon and
//! muscle regions. Each test states the closed form it checks against.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::tissue::material::{FibreLaw, FibreResponse};
use biomech::tissue::solid::{
    equilibrium, Element, Material, NewtonOptions, Solid, SolidError, DEFAULT_MIN_FILL,
};
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

/// Fibres with a linear passive spring and a constant active stress.
struct LinearFibre {
    modulus: f64,
    active_stress: f64,
}

impl FibreLaw for LinearFibre {
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
        let e = stretch - 1.0;
        FibreResponse {
            energy: 0.5 * self.modulus * e * e + activation * self.active_stress * e,
            stress: self.modulus * e + activation * self.active_stress,
            stiffness: self.modulus,
        }
    }
}

const SHEAR: f64 = 1.0e4;
const BULK: f64 = 1.0e8;

fn fibrous() -> Material {
    Material {
        shear_modulus: SHEAR,
        bulk_modulus: BULK,
        fibre_law: Some(Box::new(LinearFibre {
            modulus: 4.0e4,
            active_stress: 1.5e5,
        })),
    }
}

fn options(force_tolerance: f64) -> NewtonOptions {
    NewtonOptions {
        force_tolerance,
        max_iterations: 60,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

// ---------------------------------------------------------------- item 1 ----

/// Shape (relative to the bar's axis), pull on the far end in newtons, and
/// Newton iterations of a stretched [`RoundBar`].
type Pulled = (Vec<Vector3<f64>>, f64, usize);

/// A bar along z whose round cross-section is carried by a square lattice:
/// the bricks cut by the circle are partly filled.
struct RoundBar {
    solid: Solid,
    /// Nodes that belong to at least one brick.
    used: Vec<bool>,
    divisions: [usize; 3],
    spacing: f64,
    /// Sum over one layer of bricks of weight × brick cross-section.
    weighted_area: f64,
}

const BAR_SPACING: f64 = 0.005;
const BAR_DIVISIONS: [usize; 3] = [6, 6, 4];
const BAR_RADIUS: f64 = 0.013;

impl RoundBar {
    /// `fill_of` turns the fraction of a brick inside the circle into the
    /// filled fraction given to the solver.
    fn new(min_fill: f64, fill_of: impl Fn(f64) -> f64) -> Result<Self, Box<dyn Error>> {
        let [nx, ny, nz] = BAR_DIVISIONS;
        let h = BAR_SPACING;
        let block = Solid::block(
            Vector3::zeros(),
            Vector3::new(nx as f64 * h, ny as f64 * h, nz as f64 * h),
            BAR_DIVISIONS,
            fibrous(),
            Vector3::z(),
        )?;
        let centre = Vector3::new(0.5 * nx as f64 * h, 0.5 * ny as f64 * h, 0.0);
        // Fraction of each column of bricks inside the circle, by 32 × 32
        // midpoint samples.
        let samples = 32;
        let mut elements = Vec::new();
        let mut used = vec![false; block.node_count()];
        let mut weighted_area = 0.0;
        for (index, element) in block.elements().iter().enumerate() {
            let (i, j) = (index % nx, (index / nx) % ny);
            let mut inside = 0;
            for a in 0..samples {
                for b in 0..samples {
                    let x = (i as f64 + (a as f64 + 0.5) / samples as f64) * h - centre.x;
                    let y = (j as f64 + (b as f64 + 0.5) / samples as f64) * h - centre.y;
                    if x.hypot(y) < BAR_RADIUS {
                        inside += 1;
                    }
                }
            }
            if inside == 0 {
                continue;
            }
            let fill = fill_of(f64::from(inside) / f64::from(samples * samples));
            if index < nx * ny {
                weighted_area += fill.max(min_fill) * h * h;
            }
            for &node in &element.nodes {
                used[node] = true;
            }
            elements.push(Element {
                fill,
                ..element.clone()
            });
        }
        let solid = Solid::new(block.reference().to_vec(), elements, vec![fibrous()])?
            .with_min_fill(min_fill)?;
        Ok(Self {
            solid,
            used,
            divisions: BAR_DIVISIONS,
            spacing: h,
            weighted_area,
        })
    }

    fn node(&self, i: usize, j: usize, k: usize) -> usize {
        let [nx, ny, _] = self.divisions;
        i + (nx + 1) * (j + (ny + 1) * k)
    }

    /// Both ends held along z, the two middle planes held against sideways
    /// drift, and the nodes of no brick held entirely.
    fn supports(&self) -> Vec<Held> {
        let [nx, ny, nz] = self.divisions;
        let mut held = vec![[false; 3]; self.solid.node_count()];
        for k in 0..=nz {
            for j in 0..=ny {
                for i in 0..=nx {
                    let node = self.node(i, j, k);
                    if !self.used[node] {
                        held[node] = [true; 3];
                        continue;
                    }
                    held[node][0] = i == nx / 2;
                    held[node][1] = j == ny / 2;
                    held[node][2] = k == 0 || k == nz;
                }
            }
        }
        held
    }

    /// Stretches the bar to `stretch` and returns the shape, the pull on its
    /// far end and the number of Newton iterations.
    fn pull(&self, stretch: f64) -> Result<Pulled, Box<dyn Error>> {
        self.pull_to(stretch, 1e-9)
    }

    /// As [`Self::pull`], stopping when the unbalanced force is below
    /// `force_tolerance` newtons.
    fn pull_to(&self, stretch: f64, force_tolerance: f64) -> Result<Pulled, Box<dyn Error>> {
        let [nx, ny, nz] = self.divisions;
        let centre = Vector3::new(
            0.5 * nx as f64 * self.spacing,
            0.5 * ny as f64 * self.spacing,
            0.0,
        );
        // Start from the right length but the wrong width.
        let mut x: Vec<Vector3<f64>> = self
            .solid
            .reference()
            .iter()
            .map(|p| Vector3::new(p.x, p.y, stretch * p.z))
            .collect();
        let held = self.supports();
        let loads = vec![Vector3::zeros(); x.len()];
        let report = equilibrium(
            &self.solid,
            &mut x,
            &held,
            &loads,
            &[0.5],
            &options(force_tolerance),
        )?;
        assert!(report.converged, "{report:?}");
        let state = self.solid.assemble(&x, &[0.5], None)?;
        let mut pull = 0.0;
        for j in 0..=ny {
            for i in 0..=nx {
                pull += state.gradient[self.node(i, j, nz)].z;
            }
        }
        // Report positions relative to the axis.
        for p in &mut x {
            *p -= centre;
        }
        Ok((x, pull, report.iterations))
    }
}

/// Largest distance of a node of the pulled bar from where the uniform
/// deformation puts it, in metres.
fn worst_departure(bar: &RoundBar, x: &[Vector3<f64>], stretch: f64, side_stretch: f64) -> f64 {
    let [nx, ny, _] = bar.divisions;
    let centre = Vector3::new(
        0.5 * nx as f64 * bar.spacing,
        0.5 * ny as f64 * bar.spacing,
        0.0,
    );
    let mut worst: f64 = 0.0;
    for (node, p) in x.iter().enumerate() {
        if bar.used[node] {
            let start = bar.solid.reference()[node] - centre;
            let expected = Vector3::new(
                side_stretch * start.x,
                side_stretch * start.y,
                stretch * start.z,
            );
            worst = worst.max((p - expected).norm());
        }
    }
    worst
}

/// Pull per unit reference area of a fully filled brick of the same tissue
/// at the same stretch, and its sideways stretch.
fn full_brick_stress(stretch: f64) -> Result<(f64, f64), Box<dyn Error>> {
    let side = 0.01;
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::new(side, side, side),
        [1, 1, 1],
        fibrous(),
        Vector3::z(),
    )?;
    let mut x: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| Vector3::new(p.x, p.y, stretch * p.z))
        .collect();
    let held: Vec<Held> = solid
        .reference()
        .iter()
        .map(|p| [p.x == 0.0, p.y == 0.0, true])
        .collect();
    let loads = vec![Vector3::zeros(); x.len()];
    let report = equilibrium(&solid, &mut x, &held, &loads, &[0.5], &options(1e-10))?;
    assert!(report.converged, "{report:?}");
    let state = solid.assemble(&x, &[0.5], None)?;
    let pull: f64 = (4..8).map(|node| state.gradient[node].z).sum();
    Ok((pull / (side * side), x[7].x / side))
}

#[test]
fn a_round_bar_of_partly_filled_bricks_stretches_uniformly_and_pulls_with_its_filled_area(
) -> TestResult {
    // Patch test for partly filled bricks. A bar in simple tension has the
    // same stress everywhere and no traction on its sides, so it stays in
    // equilibrium when its cross-section is cut out of the lattice by
    // weights that do not change along its length. Every node must then
    // follow the one uniform deformation (to rounding), and the pull must be
    // the stress of a fully filled brick times the weighted area (to
    // rounding); both checked to 1e-8 relative.
    let bar = RoundBar::new(DEFAULT_MIN_FILL, |inside| inside)?;
    let stretch = 1.2;
    let (x, pull, _) = bar.pull(stretch)?;
    let (stress, side_stretch) = full_brick_stress(stretch)?;
    let departure = worst_departure(&bar, &x, stretch, side_stretch);
    assert!(
        departure < 1e-8 * bar.spacing,
        "a node is {departure} m from the uniform deformation"
    );
    assert!(
        (pull / (stress * bar.weighted_area) - 1.0).abs() < 1e-8,
        "pull {pull} N, stress × weighted area {} N",
        stress * bar.weighted_area
    );
    // The weighted area is the circle's, where a staircase of whole bricks
    // (32 of them here) would be 51% too large. The weights come from
    // midpoint samples, exact to a fraction of a percent.
    let circle = std::f64::consts::PI * BAR_RADIUS * BAR_RADIUS;
    assert!(
        (bar.weighted_area / circle - 1.0).abs() < 5e-3,
        "weighted area {} m², circle {circle} m²",
        bar.weighted_area
    );
    // The solid reports the same volumes.
    let length = bar.divisions[2] as f64 * bar.spacing;
    assert!((bar.solid.reference_volume() / (bar.weighted_area * length) - 1.0).abs() < 1e-12);
    assert!(bar.solid.filled_volume() <= bar.solid.reference_volume());
    Ok(())
}

#[test]
fn nearly_empty_bricks_are_weighted_by_the_minimum_and_do_not_spoil_the_solve() -> TestResult {
    // The conditioning rule: an element's weight is max(fill, minimum).
    // Make every cut brick of the round bar nearly empty (a billionth of its
    // true filled fraction). With the rule, the stiffness matrix's diagonal
    // spans at most 8 / minimum (a node of one cut brick against a node of
    // eight full ones), the solve takes no more iterations than for the
    // properly filled bar, the pull is the stress times the weighted area
    // to 1e-8, and the bar still deforms uniformly.
    let nearly_empty = |inside: f64| if inside < 1.0 { 1e-9 * inside } else { 1.0 };
    let bar = RoundBar::new(DEFAULT_MIN_FILL, nearly_empty)?;
    let reference = RoundBar::new(DEFAULT_MIN_FILL, |inside| inside)?;
    let stretch = 1.2;
    let (x, pull, iterations) = bar.pull(stretch)?;
    let (_, _, reference_iterations) = reference.pull(stretch)?;
    let (stress, side_stretch) = full_brick_stress(stretch)?;
    assert!(worst_departure(&bar, &x, stretch, side_stretch) < 1e-8 * bar.spacing);
    assert!(
        (pull / (stress * bar.weighted_area) - 1.0).abs() < 1e-8,
        "pull {pull} N, stress × weighted area {} N",
        stress * bar.weighted_area
    );
    assert!(
        iterations <= reference_iterations + 1,
        "{iterations} iterations against {reference_iterations}"
    );

    let mut stiffness = bar.solid.stiffness_pattern();
    bar.solid
        .assemble(bar.solid.reference(), &[0.5], Some(&mut stiffness))?;
    let diagonals: Vec<f64> = (0..bar.solid.node_count())
        .filter(|&node| bar.used[node])
        .map(|node| stiffness.diagonal(node).diagonal().max())
        .collect();
    let largest = diagonals.iter().copied().fold(0.0, f64::max);
    let smallest = diagonals.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(
        largest / smallest <= 8.0 / DEFAULT_MIN_FILL * (1.0 + 1e-9),
        "diagonal spans a factor {}",
        largest / smallest
    );

    // Without the rule (a minimum far below the fills) the same matrix
    // spans many orders of magnitude more.
    let unprotected = RoundBar::new(1e-12, nearly_empty)?;
    let mut stiffness = unprotected.solid.stiffness_pattern();
    unprotected
        .solid
        .assemble(unprotected.solid.reference(), &[0.5], Some(&mut stiffness))?;
    let diagonals: Vec<f64> = (0..unprotected.solid.node_count())
        .filter(|&node| unprotected.used[node])
        .map(|node| stiffness.diagonal(node).diagonal().max())
        .collect();
    let largest = diagonals.iter().copied().fold(0.0, f64::max);
    let smallest = diagonals.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(largest / smallest > 1e6);
    // And its nearly empty bricks are not solved: the unbalanced force on
    // their outer nodes scales with the weight, so a solve that stops at a
    // tenth of a millinewton (the tolerance used for tissue on a skeleton)
    // leaves those nodes more than 10 µm from where they belong, where the
    // rule's solve places them within 0.1 nm.
    let tolerance = 1e-4;
    let (x, _, _) = unprotected.pull_to(stretch, tolerance)?;
    assert!(worst_departure(&unprotected, &x, stretch, side_stretch) > 1e-5);
    let (x, _, _) = bar.pull_to(stretch, tolerance)?;
    assert!(worst_departure(&bar, &x, stretch, side_stretch) < 1e-10);
    Ok(())
}

#[test]
fn the_minimum_weight_adds_the_stated_small_volume() -> TestResult {
    // The rule adds tissue only to bricks emptier than the minimum:
    // weighted volume − filled volume = Σ (minimum − fill) over those bricks.
    // For the round bar with the default minimum that is under 0.1% of the
    // bar; the documented estimate area × h × minimum² / 2 is of that size.
    let bar = RoundBar::new(DEFAULT_MIN_FILL, |inside| inside)?;
    let added = bar.solid.reference_volume() - bar.solid.filled_volume();
    let mut expected = 0.0;
    for element in bar.solid.elements() {
        expected += (DEFAULT_MIN_FILL - element.fill).max(0.0) * BAR_SPACING.powi(3);
    }
    assert!((added - expected).abs() < 1e-18);
    assert!(added >= 0.0 && added < 1e-3 * bar.solid.filled_volume());
    assert_eq!(bar.solid.min_fill(), DEFAULT_MIN_FILL);
    assert_eq!(
        bar.solid.weight(0),
        bar.solid.elements()[0].fill.max(DEFAULT_MIN_FILL)
    );
    Ok(())
}

#[test]
fn filled_fractions_outside_zero_to_one_are_typed_errors() -> TestResult {
    let block = Solid::block(
        Vector3::zeros(),
        Vector3::new(0.01, 0.01, 0.01),
        [1, 1, 1],
        fibrous(),
        Vector3::z(),
    )?;
    for fill in [0.0, -0.2, 1.5, f64::NAN] {
        let elements = vec![Element {
            fill,
            ..block.elements()[0].clone()
        }];
        let result = Solid::new(block.reference().to_vec(), elements, vec![fibrous()]);
        assert_eq!(result.err(), Some(SolidError::InvalidFill { element: 0 }));
    }
    for minimum in [0.0, 1.5, f64::NAN] {
        let solid = Solid::block(
            Vector3::zeros(),
            Vector3::new(0.01, 0.01, 0.01),
            [1, 1, 1],
            fibrous(),
            Vector3::z(),
        )?;
        assert_eq!(
            solid.with_min_fill(minimum).err(),
            Some(SolidError::InvalidMinFill)
        );
    }
    Ok(())
}
