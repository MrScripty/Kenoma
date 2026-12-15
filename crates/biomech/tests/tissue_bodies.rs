//! Bodies on a regular lattice of bricks: partly filled bricks, a body built
//! from a closed surface, fibre directions from the shape, and tendon and
//! muscle regions. Each test states the closed form it checks against.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;
use std::f64::consts::PI;

use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::fibre::{MuscleFibre, TendonFibre};
use biomech::tissue::fibre_field::{FibreField, FibreFieldError};
use biomech::tissue::lattice::{
    CellTissue, CubeFill, Lattice, LatticeError, LatticeSettings, UNRESOLVED_FILL,
};
use biomech::tissue::material::{FibreLaw, FibreResponse};
use biomech::tissue::regions::{
    area_fraction_for_tendon_length, Region, RegionError, Regions, DEFAULT_TENDON_AREA_FRACTION,
};
use biomech::tissue::solid::{
    equilibrium, Element, Material, NewtonOptions, Solid, SolidError, DEFAULT_MIN_FILL,
};
use biomech::tissue::sparse::Held;
use nalgebra::{Matrix3, Vector3};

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

// ---------------------------------------------------------------- item 2 ----

/// Name, surface and radius of curvature of a test body.
type CurvedBody = (&'static str, TriangleMesh, f64);

/// The three test bodies and the radius that sets their curvature: a
/// sphere, a straight cylinder and a tube bent through a right angle.
fn curved_bodies() -> Result<[CurvedBody; 3], Box<dyn Error>> {
    Ok([
        ("sphere", tissue_shapes::sphere(0.02, 48, 96)?, 0.02),
        (
            "cylinder",
            tissue_shapes::revolved(&tissue_shapes::evenly(0.0, 0.06, 24), |_| 0.012, 96)?,
            0.012,
        ),
        (
            "bent tube",
            tissue_shapes::bent_tube(0.06, 0.012, 0.5 * PI, 48, 96)?,
            0.012,
        ),
    ])
}

#[test]
fn the_lattice_has_the_volume_the_surface_encloses() -> TestResult {
    // Sum of filled fractions × cube volume against the volume enclosed by
    // the triangle surface (`TriangleMesh::signed_volume`). The error must
    // stay below 0.05 (h/R)², with h the spacing and R the radius of the
    // body's curvature: 1.9% at the coarsest lattice here, 0.03% at the
    // finest, and so shrinking with the square of the spacing. The spacings
    // are not simple fractions of the bodies' sizes, so no cube lines up
    // with a surface.
    for (name, mesh, radius) in &curved_bodies()? {
        let mut errors = Vec::new();
        for spacing in [0.0073, 0.0037, 0.0019] {
            let lattice = Lattice::from_surface(mesh, &LatticeSettings::with_spacing(spacing))?;
            let error = lattice.filled_volume() / mesh.signed_volume() - 1.0;
            let bound = 0.05 * (spacing / radius).powi(2);
            assert!(
                error.abs() < bound,
                "{name} at spacing {spacing}: volume off by {error}, bound {bound}"
            );
            // Counting every overlapping cube as full is far worse: more
            // than 15% too much volume even on the finest lattice.
            let whole = lattice.cells().len() as f64 * spacing.powi(3) / mesh.signed_volume();
            assert!(whole > 1.15, "{name}: whole cubes give {whole}");
            errors.push(error.abs());
        }
        assert!(
            errors[2] < 0.5 * errors[0],
            "{name}: errors {errors:?} do not shrink"
        );
    }
    Ok(())
}

#[test]
fn a_uniformly_deformed_lattice_carries_the_embedded_surface_with_it() -> TestResult {
    // Trilinear interpolation reproduces any affine map, so when every node
    // is moved by x ↦ A x + b the embedded surface vertices must land where
    // the same map puts them, to rounding (1e-13 m on a body 70 mm across).
    let mesh = tissue_shapes::bent_tube(0.06, 0.012, 0.5 * PI, 24, 48)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(0.0037))?;
    let surface = lattice.embed_surface(&mesh)?;
    assert_eq!(surface.points.len(), mesh.vertices().len());

    // In the reference shape the embedding returns the vertices themselves.
    let at_rest = lattice.surface_positions(&surface, lattice.nodes())?;
    for (found, vertex) in at_rest.iter().zip(mesh.vertices()) {
        assert!((found - vertex).norm() < 1e-13);
    }
    let gradient = Matrix3::new(1.3, 0.2, -0.1, 0.05, 0.8, 0.15, -0.2, 0.1, 1.1);
    let map = |p: &Vector3<f64>| gradient * p + Vector3::new(0.3, -0.2, 0.1);
    let moved: Vec<Vector3<f64>> = lattice.nodes().iter().map(map).collect();
    let carried = lattice.surface_positions(&surface, &moved)?;
    for (found, vertex) in carried.iter().zip(mesh.vertices()) {
        assert!(
            (found - map(vertex)).norm() < 1e-13,
            "vertex off by {} m",
            (found - map(vertex)).norm()
        );
    }
    // Every point lies in its cube, and the areas given to the points add
    // up to the surface's area.
    for point in &surface.points {
        assert!(point.local.iter().all(|&c| (0.0..=1.0).contains(&c)));
    }
    let area: f64 = surface.areas.iter().sum();
    assert!((area / mesh.surface_area() - 1.0).abs() < 1e-12);
    // A wrong number of node positions is a typed error.
    assert_eq!(
        lattice.surface_positions(&surface, &moved[1..]).err(),
        Some(LatticeError::WrongLength {
            expected: moved.len(),
            found: moved.len() - 1
        })
    );
    Ok(())
}

#[test]
fn a_round_bar_built_from_its_surface_passes_the_patch_test() -> TestResult {
    // The patch test of item 1 on a body built by the lattice: a round bar
    // (radius 15 mm, length 30 mm, cubes of 5 mm) pulled to 1.2 times its
    // length deforms uniformly to 1e-8 of the spacing, and pulls with the
    // stress of a full brick times its weighted cross-section to 1e-8. The
    // surface has a ring of vertices at the middle of every layer of cubes,
    // so that every layer holds the same cubes.
    let (radius, length, spacing) = (0.015, 0.03, 0.005);
    let mut heights = vec![0.0];
    heights.extend((0..6).map(|layer| (f64::from(layer) + 0.5) * spacing));
    heights.push(length);
    let mesh = tissue_shapes::revolved(&heights, |_| radius, 96)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
    assert_eq!(lattice.cells_per_axis(), [6, 6, 6]);
    let solid = lattice.solid(vec![fibrous()], |_| CellTissue {
        material: 0,
        fibre: Vector3::z(),
        activation_group: 0,
    })?;

    // Weighted cross-section of each layer: all the same, and within 0.2% of
    // the section of the surface (a 96-sided polygon).
    let mut layer_area = [0.0; 6];
    for (index, cell) in lattice.cells().iter().enumerate() {
        layer_area[cell.index[2]] += solid.weight(index) * spacing * spacing;
    }
    for area in layer_area {
        assert!((area / layer_area[0] - 1.0).abs() < 1e-12);
    }
    let section = mesh.signed_volume() / length;
    assert!(
        (layer_area[0] / section - 1.0).abs() < 2e-3,
        "weighted section {} m², surface section {section} m²",
        layer_area[0]
    );

    let stretch = 1.2;
    let (stress, side_stretch) = full_brick_stress(stretch)?;
    let top = lattice.origin().z + length;
    let on = |value: f64, plane: f64| (value - plane).abs() < 1e-9;
    let held: Vec<Held> = lattice
        .nodes()
        .iter()
        .map(|p| [on(p.x, 0.0), on(p.y, 0.0), on(p.z, 0.0) || on(p.z, top)])
        .collect();
    let mut x: Vec<Vector3<f64>> = lattice
        .nodes()
        .iter()
        .map(|p| Vector3::new(p.x, p.y, stretch * p.z))
        .collect();
    let loads = vec![Vector3::zeros(); x.len()];
    let report = equilibrium(&solid, &mut x, &held, &loads, &[0.5], &options(1e-9))?;
    assert!(report.converged, "{report:?}");
    for (found, start) in x.iter().zip(lattice.nodes()) {
        let expected = Vector3::new(
            side_stretch * start.x,
            side_stretch * start.y,
            stretch * start.z,
        );
        assert!(
            (found - expected).norm() < 1e-8 * spacing,
            "node off by {} m",
            (found - expected).norm()
        );
    }
    let state = solid.assemble(&x, &[0.5], None)?;
    let pull: f64 = lattice
        .nodes()
        .iter()
        .zip(&state.gradient)
        .filter(|(p, _)| on(p.z, top))
        .map(|(_, force)| force.z)
        .sum();
    assert!(
        (pull / (stress * layer_area[0]) - 1.0).abs() < 1e-8,
        "pull {pull} N, stress × weighted section {} N",
        stress * layer_area[0]
    );
    Ok(())
}

#[test]
fn a_box_aligned_with_the_lattice_is_made_of_full_cubes() -> TestResult {
    // A box of 4 × 3 × 2 cubes whose faces lie on lattice planes: every cube
    // is full, no empty cube is added for the vertices on the faces, and
    // every vertex is embedded on the face of a cube of the box.
    let size = Vector3::new(0.04, 0.03, 0.02);
    let mesh = tissue_shapes::box_surface(Vector3::new(0.1, -0.2, 0.05), size, [8, 6, 4])?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(0.01))?;
    assert_eq!(lattice.cells_per_axis(), [4, 3, 2]);
    assert_eq!(lattice.cells().len(), 24);
    assert_eq!(lattice.nodes().len(), 5 * 4 * 3);
    for cell in lattice.cells() {
        assert!((cell.fill - 1.0).abs() < 1e-12, "fill {}", cell.fill);
    }
    assert!((lattice.filled_volume() / mesh.signed_volume() - 1.0).abs() < 1e-12);
    let surface = lattice.embed_surface(&mesh)?;
    let positions = lattice.surface_positions(&surface, lattice.nodes())?;
    for (found, vertex) in positions.iter().zip(mesh.vertices()) {
        assert!((found - vertex).norm() < 1e-15);
    }
    assert_eq!(lattice.cell_at([3, 2, 1]), Some(23));
    assert_eq!(lattice.cell_at([4, 0, 0]), None);
    assert!(
        (lattice.cell_corner(23) - (lattice.origin() + Vector3::new(0.03, 0.02, 0.01))).norm()
            < 1e-15
    );
    assert_eq!(lattice.nodes_where(|p| p.z < 0.051).len(), 20);
    Ok(())
}

#[test]
fn a_thin_part_of_the_surface_still_has_cubes_to_be_embedded_in() -> TestResult {
    // A needle 0.2 mm across on a lattice of 5 mm cubes: no sample point of
    // some cubes is inside it, but every vertex still has a cube, recorded
    // with the token fraction for "less than the samples resolve".
    let mesh = tissue_shapes::revolved(&tissue_shapes::evenly(0.0, 0.03, 12), |_| 1e-4, 8)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(0.005))?;
    let surface = lattice.embed_surface(&mesh)?;
    assert_eq!(surface.points.len(), mesh.vertices().len());
    assert!(lattice.cells().iter().all(|cell| cell.fill > 0.0));
    assert!(lattice
        .cells()
        .iter()
        .all(|cell| cell.fill >= UNRESOLVED_FILL));
    Ok(())
}

#[test]
fn unusable_lattice_requests_are_typed_errors() -> TestResult {
    let mesh = tissue_shapes::sphere(0.02, 12, 24)?;
    let build = |spacing: f64, samples: usize, mesh: &TriangleMesh| {
        Lattice::from_surface(
            mesh,
            &LatticeSettings {
                spacing,
                samples_per_axis: samples,
                fill: CubeFill::Sampled,
            },
        )
        .err()
    };
    for spacing in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(build(spacing, 3, &mesh), Some(LatticeError::InvalidSpacing));
    }
    assert_eq!(build(0.005, 0, &mesh), Some(LatticeError::InvalidSamples));
    assert!(matches!(
        build(0.005, 3, &mesh.flipped()),
        Some(LatticeError::NotOutward(volume)) if volume < 0.0
    ));
    assert!(matches!(
        build(1e-5, 3, &mesh),
        Some(LatticeError::TooLarge { .. })
    ));
    let empty = TriangleMesh::new(Vec::new(), Vec::new())?;
    assert_eq!(build(0.005, 3, &empty), Some(LatticeError::EmptySurface));

    // A point in no cube cannot be embedded.
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(0.005))?;
    assert_eq!(lattice.embed(&Vector3::new(0.5, 0.0, 0.0)), None);
    assert_eq!(lattice.embed(&Vector3::new(0.0199, 0.0199, 0.0199)), None);
    assert!(lattice.embed(&Vector3::zeros()).is_some());
    let stray = TriangleMesh::new(
        vec![Vector3::zeros(), Vector3::new(0.5, 0.0, 0.0), Vector3::y()],
        vec![[0, 1, 2]],
    )?;
    assert_eq!(
        lattice.embed_surface(&stray).err(),
        Some(LatticeError::PointOutside { index: 1 })
    );
    Ok(())
}

// ---------------------------------------------------------------- item 3 ----

#[test]
fn a_straight_cylinder_has_axial_fibres_and_its_own_cross_section() -> TestResult {
    // (a) Lattice lined up with the cylinder (every layer of cubes alike,
    // attachments on the two end planes of nodes). The potential must be
    // z / length and every fibre axial, to rounding: 1e-12 and 1e-9 rad.
    let (radius, length, spacing) = (0.015, 0.06, 0.005);
    let mut heights = vec![0.0];
    heights.extend((0..12).map(|layer| (f64::from(layer) + 0.5) * spacing));
    heights.push(length);
    let mesh = tissue_shapes::revolved(&heights, |_| radius, 96)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
    let origin = lattice.nodes_where(|p| p.z < 1e-9);
    let insertion = lattice.nodes_where(|p| p.z > length - 1e-9);
    let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)?;
    for (value, node) in field.potential().iter().zip(lattice.nodes()) {
        assert!((value - node.z / length).abs() < 1e-12);
    }
    for direction in field.directions() {
        assert!(direction.angle(&Vector3::z()) < 1e-9);
    }
    // Twelve stations are the twelve layers: each 5 mm thick, with the
    // lattice's filled cross-section, which is the surface's to 0.2%.
    let stations = field.stations(&lattice, 12)?;
    let filled_section = lattice.filled_volume() / length;
    let section = mesh.signed_volume() / length;
    for k in 0..12 {
        assert!((stations.thickness[k] / spacing - 1.0).abs() < 1e-9);
        assert!((stations.area[k] / filled_section - 1.0).abs() < 1e-9);
        assert!((stations.area[k] / section - 1.0).abs() < 2e-3);
        assert!((stations.centroid[k].z - (k as f64 + 0.5) * spacing).abs() < 1e-9);
    }
    assert!((stations.length() / length - 1.0).abs() < 1e-9);
    assert_eq!(stations.count(), 12);
    assert_eq!(stations.station_of(0.49), 5);
    assert_eq!(stations.station_of(1.0), 11);

    // (b) Lattices that do not line up: the cylinder's ends cut through
    // cubes and the attachments are the nodes within a spacing of the ends.
    // Further than one radius from either end the fibres are axial within
    // 0.01°; every station has the surface's cross-section within 0.2%; and
    // the stations between the attachments are equally thick within 0.1%.
    let (radius, length) = (0.012, 0.06);
    let mesh = tissue_shapes::revolved(&tissue_shapes::evenly(0.0, length, 24), |_| radius, 96)?;
    let section = mesh.signed_volume() / length;
    for spacing in [0.0037, 0.0019] {
        let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
        let origin = lattice.nodes_where(|p| p.z < 0.5 * spacing);
        let insertion = lattice.nodes_where(|p| p.z > length - spacing);
        let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)?;
        for (index, direction) in field.directions().iter().enumerate() {
            assert!((direction.norm() - 1.0).abs() < 1e-12);
            let z = lattice.cell_corner(index).z + 0.5 * spacing;
            if z > radius && z < length - radius {
                assert!(
                    direction.angle(&Vector3::z()).to_degrees() < 0.01,
                    "spacing {spacing}: fibre {}° off the axis at z = {z}",
                    direction.angle(&Vector3::z()).to_degrees()
                );
            } else {
                // Near the ends, and in cubes wholly inside an attachment,
                // within 0.1°.
                assert!(direction.angle(&Vector3::z()).to_degrees() < 0.1);
            }
        }
        let stations = field.stations(&lattice, 15)?;
        for k in 0..15 {
            assert!(
                (stations.area[k] / section - 1.0).abs() < 2e-3,
                "spacing {spacing}, station {k}: area {} of the section",
                stations.area[k] / section
            );
        }
        // The potential runs evenly from the first layer of nodes to the
        // lowest insertion nodes, so each station but the last (which also
        // holds the cubes inside the insertion) spans a fifteenth of that
        // distance.
        let first_insertion = insertion
            .iter()
            .map(|&node| lattice.nodes()[node].z)
            .fold(f64::INFINITY, f64::min);
        for k in 0..14 {
            assert!(
                (stations.thickness[k] * 15.0 / first_insertion - 1.0).abs() < 1e-3,
                "spacing {spacing}, station {k}: thickness {} m",
                stations.thickness[k]
            );
        }
    }
    Ok(())
}

#[test]
fn a_bent_tube_has_fibres_along_its_centreline_and_its_own_cross_section() -> TestResult {
    // A tube of radius 12 mm bent through 90° on an arc of radius 60 mm,
    // attached at its two flat ends. The exact potential is the angle round
    // the bend, so the exact fibre direction at any point is the tangent of
    // the circle round the bend's axis through that point (the tangent of
    // the centreline, carried to that point), and the exact cross-sections
    // are the flat sections of area π r². Checked at 3.2 and 6.3 cubes
    // across the radius: every cube's fibre within 2.5° of the tangent, the
    // filled-fraction-weighted root-mean-square angle below 0.5°, every
    // station's area within 0.5% of π r², and the length along the fibres
    // within 0.2% of the centreline's.
    let (bend, radius, angle) = (0.06, 0.012, 0.5 * PI);
    let mesh = tissue_shapes::bent_tube(bend, radius, angle, 48, 96)?;
    for spacing in [0.0037, 0.0019] {
        let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
        // The tube starts on the plane z = 0 and ends on the plane x = 0.
        let origin = lattice.nodes_where(|p| p.z < 0.5 * spacing && p.x > 0.5 * bend);
        let insertion = lattice.nodes_where(|p| p.x < 0.5 * spacing && p.z > 0.5 * bend);
        let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)?;
        let (mut worst, mut squares, mut weight) = (0.0_f64, 0.0, 0.0);
        for (index, direction) in field.directions().iter().enumerate() {
            let centre = lattice.cell_corner(index) + Vector3::repeat(0.5 * spacing);
            let round = centre.z.atan2(centre.x);
            let tangent = Vector3::new(-round.sin(), 0.0, round.cos());
            let off = direction.angle(&tangent);
            let fill = lattice.cells()[index].fill;
            worst = worst.max(off);
            squares += fill * off * off;
            weight += fill;
        }
        let rms = (squares / weight).sqrt();
        assert!(
            worst.to_degrees() < 2.5 && rms.to_degrees() < 0.5,
            "spacing {spacing}: worst {}°, rms {}°",
            worst.to_degrees(),
            rms.to_degrees()
        );
        let stations = field.stations(&lattice, 15)?;
        for k in 0..15 {
            let ratio = stations.area[k] / (PI * radius * radius);
            assert!(
                (ratio - 1.0).abs() < 5e-3,
                "spacing {spacing}, station {k}: area {ratio} of π r²"
            );
        }
        assert!(
            (stations.length() / (bend * angle) - 1.0).abs() < 2e-3,
            "spacing {spacing}: length {} m",
            stations.length()
        );
        // The field line through a point at distance ρ from the bend's axis
        // is the arc of radius ρ round it, ρ π/2 long from end to end: from
        // 48 mm on the inside of the bend to 72 mm on the outside. Every
        // whole cube's line is within 1 % of its arc.
        let lengths = field.line_lengths(&lattice, &stations, 0.0, 1.0);
        let mut worst = 0.0_f64;
        for (index, length) in lengths.iter().enumerate() {
            if lattice.cells()[index].fill < 1.0 - 1e-9 {
                continue;
            }
            let centre = lattice.cell_corner(index) + Vector3::repeat(0.5 * spacing);
            let arc = (centre.x * centre.x + centre.z * centre.z).sqrt() * angle;
            worst = worst.max((length / arc - 1.0).abs());
        }
        println!(
            "spacing {spacing}: worst field line {:.3} % off its arc",
            100.0 * worst
        );
        assert!(
            worst < 0.01,
            "spacing {spacing}: a line {worst} off its arc"
        );
    }
    Ok(())
}

/// The mean of `1 / area` over `from..to` along the axis of a body of
/// revolution with radius `profile`, inverted: the harmonic mean area.
fn harmonic_mean_area(profile: impl Fn(f64) -> f64, from: f64, to: f64) -> f64 {
    let steps = 200;
    let mut sum = 0.0;
    for step in 0..steps {
        let z = from + (to - from) * (f64::from(step) + 0.5) / f64::from(steps);
        sum += 1.0 / (PI * profile(z).powi(2));
    }
    f64::from(steps) / sum
}

#[test]
fn a_spindle_has_the_cross_sections_of_its_profile() -> TestResult {
    // A spindle 120 mm long whose radius swells from 6 mm at the ends to
    // 12 mm in the middle (slope at most 0.16). In a slender body the
    // potential drops along the axis in proportion to length over area, so
    // the mean area of a slab is the harmonic mean of π r² over the stretch
    // of the axis the slab occupies. That stretch is known from the slabs
    // themselves: slab k starts where the thicknesses of the slabs before
    // it end. Each of 24 stations must agree within 4%, which is the size of
    // the slender-body approximation itself (slope² ≈ 2.5%) plus the
    // lattice's error at 3.2 to 6.3 cubes across the thin ends' diameter;
    // the middle station, where the slope vanishes, within 2%.
    let length = 0.12;
    let profile = |z: f64| 0.006 + 0.006 * (PI * z / length).sin().powi(2);
    let mesh = tissue_shapes::revolved(&tissue_shapes::evenly(0.0, length, 96), profile, 96)?;
    for spacing in [0.0037, 0.0019] {
        let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
        let origin = lattice.nodes_where(|p| p.z < 0.5 * spacing);
        let insertion = lattice.nodes_where(|p| p.z > length - 0.5 * spacing);
        let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)?;
        let count = 24;
        let stations = field.stations(&lattice, count)?;
        let mut start = 0.0;
        let mut worst: f64 = 0.0;
        for k in 0..count {
            let end = (start + stations.thickness[k]).min(length);
            let expected = harmonic_mean_area(profile, start, end);
            let error = stations.area[k] / expected - 1.0;
            worst = worst.max(error.abs());
            if k == count / 2 || k == count / 2 - 1 {
                assert!(
                    error.abs() < 0.02,
                    "spacing {spacing}, middle station {k}: area off by {error}"
                );
            }
            start = end;
        }
        assert!(
            worst < 0.04,
            "spacing {spacing}: a station's area is off by {worst}"
        );
        // Thin ends, thick middle: the middle slabs are four times the
        // area of the end slabs and so about four times as thick.
        let ratio = stations.thickness[count / 2] / stations.thickness[0];
        assert!((3.0..5.0).contains(&ratio), "thickness ratio {ratio}");
    }
    Ok(())
}

#[test]
fn unusable_fibre_field_requests_are_typed_errors() -> TestResult {
    let mesh = tissue_shapes::revolved(&tissue_shapes::evenly(0.0, 0.03, 6), |_| 0.01, 24)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(0.005))?;
    let low = lattice.nodes_where(|p| p.z < 1e-9);
    let high = lattice.nodes_where(|p| p.z > 0.03 - 1e-9);
    let count = lattice.nodes().len();
    let solve = |origin: &[usize], insertion: &[usize], min_fill: f64| {
        FibreField::solve(&lattice, origin, insertion, min_fill).err()
    };
    assert_eq!(solve(&[], &high, 0.02), Some(FibreFieldError::NoOrigin));
    assert_eq!(solve(&low, &[], 0.02), Some(FibreFieldError::NoInsertion));
    assert_eq!(
        solve(&[count], &high, 0.02),
        Some(FibreFieldError::UnknownNode { node: count, count })
    );
    assert_eq!(
        solve(&low, &[high[0], low[0]], 0.02),
        Some(FibreFieldError::InBothAttachments { node: low[0] })
    );
    assert_eq!(
        solve(&low, &high, 0.0),
        Some(FibreFieldError::InvalidMinFill)
    );
    let field = FibreField::solve(&lattice, &low, &high, DEFAULT_MIN_FILL)?;
    assert_eq!(
        field.stations(&lattice, 0).err(),
        Some(FibreFieldError::NoStations)
    );
    assert!((field.potential_at_centre(&lattice, 0) - 1.0 / 12.0).abs() < 1e-12);
    assert_eq!(field.gradients().len(), lattice.cells().len());

    // Two separate bodies in one surface, attached only on the first: the
    // second floats. Nothing fixes the potential on it, so either the solve
    // fails or the potential comes out constant there and no cube of that
    // body has a direction; both are reported.
    let second: Vec<Vector3<f64>> = mesh
        .vertices()
        .iter()
        .map(|v| v + Vector3::new(0.05, 0.0, 0.0))
        .collect();
    let offset = mesh.vertices().len() as u32;
    let mut vertices = mesh.vertices().to_vec();
    vertices.extend(second);
    let mut triangles = mesh.triangles().to_vec();
    triangles.extend(mesh.triangles().iter().map(|t| t.map(|i| i + offset)));
    let pair = TriangleMesh::new(vertices, triangles)?;
    let lattice = Lattice::from_surface(&pair, &LatticeSettings::with_spacing(0.005))?;
    let low = lattice.nodes_where(|p| p.z < 1e-9 && p.x < 0.02);
    let high = lattice.nodes_where(|p| p.z > 0.03 - 1e-9 && p.x < 0.02);
    assert!(matches!(
        FibreField::solve(&lattice, &low, &high, DEFAULT_MIN_FILL),
        Err(FibreFieldError::NotSolved { .. } | FibreFieldError::NoDirection { .. })
    ));
    Ok(())
}

// ---------------------------------------------------------------- item 4 ----

const DUMBBELL_LENGTH: f64 = 0.14;
const DUMBBELL_THIN: f64 = 0.004;
const DUMBBELL_THICK: f64 = 0.010;
const DUMBBELL_END: f64 = 0.020;
const DUMBBELL_TAPER: f64 = 0.030;

/// Radius of the dumbbell test shape at height `z`: thin ends of radius
/// 4 mm and length 20 mm, a belly of radius 10 mm and length 40 mm, and
/// 30 mm tapers that follow half a cosine wave (slope at most 0.31).
fn dumbbell_radius(z: f64) -> f64 {
    let (thin, thick, end, taper, length) = (
        DUMBBELL_THIN,
        DUMBBELL_THICK,
        DUMBBELL_END,
        DUMBBELL_TAPER,
        DUMBBELL_LENGTH,
    );
    let from_end = z.min(length - z);
    let blend = ((from_end - end) / taper).clamp(0.0, 1.0);
    thin + (thick - thin) * 0.5 * (1.0 - (PI * blend).cos())
}

#[test]
fn a_dumbbell_is_divided_into_tendon_ends_and_a_muscle_belly() -> TestResult {
    // The body is tendon where its cross-section is below a quarter of the
    // largest, that is where the radius is below 5 mm: from each end to the
    // point of the taper where (1 − cos)/2 = 1/6, 28.03 mm from the end.
    // The reported tendon lengths must match within 1 mm (half a cube), the
    // belly must be the rest, and the cubes must be labelled accordingly
    // outside a band of one cube either side of each boundary.
    let length = DUMBBELL_LENGTH;
    let spacing = 0.002;
    let radius_at = |area_fraction: f64| DUMBBELL_THICK * area_fraction.sqrt();
    // Distance from an end at which the taper reaches radius `radius`.
    let distance_to = |radius: f64| {
        let share = (radius - DUMBBELL_THIN) / (DUMBBELL_THICK - DUMBBELL_THIN);
        DUMBBELL_END + DUMBBELL_TAPER * (1.0 - 2.0 * share).acos() / PI
    };
    let mesh = tissue_shapes::revolved(
        &tissue_shapes::evenly(0.0, length, 120),
        dumbbell_radius,
        48,
    )?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
    let origin = lattice.nodes_where(|p| p.z < 0.5 * spacing);
    let insertion = lattice.nodes_where(|p| p.z > length - 0.5 * spacing);
    let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)?;
    let stations = field.stations(&lattice, 60)?;
    let regions = Regions::from_area(&lattice, &field, &stations, DEFAULT_TENDON_AREA_FRACTION)?;

    let expected = distance_to(radius_at(DEFAULT_TENDON_AREA_FRACTION));
    assert!((expected - 0.02803).abs() < 1e-5);
    for (name, found) in [
        ("origin", regions.origin_tendon_length),
        ("insertion", regions.insertion_tendon_length),
    ] {
        assert!(
            (found - expected).abs() < 1e-3,
            "{name} tendon {found} m, expected {expected} m"
        );
    }
    assert!((regions.tendon_length() + regions.belly_length - stations.length()).abs() < 1e-12);
    assert!((regions.belly_length - (length - 2.0 * expected)).abs() < 2e-3);
    assert!((regions.largest_area / (PI * DUMBBELL_THICK.powi(2)) - 1.0).abs() < 0.02);
    assert!(regions.origin_boundary > 0.0 && regions.insertion_boundary < 1.0);

    let mut counts = [0_usize; 3];
    for (index, region) in regions.cells.iter().enumerate() {
        let z = lattice.cell_corner(index).z + 0.5 * spacing;
        let from_end = z.min(length - z);
        counts[*region as usize] += 1;
        if from_end < expected - spacing {
            let end = if z < 0.5 * length {
                Region::OriginTendon
            } else {
                Region::InsertionTendon
            };
            assert_eq!(*region, end, "cube at z = {z}");
        } else if from_end > expected + spacing {
            assert_eq!(*region, Region::Muscle, "cube at z = {z}");
        }
    }
    assert!(counts.iter().all(|&count| count > 0));

    // A larger fraction moves the boundaries up the taper: at 0.5 the
    // radius is 10 √0.5 mm, 35.2 mm from each end; matched within 1.5 mm.
    let wider = Regions::from_area(&lattice, &field, &stations, 0.5)?;
    let expected_wider = distance_to(radius_at(0.5));
    assert!((expected_wider - 0.03523).abs() < 1e-5);
    assert!(
        (wider.origin_tendon_length - expected_wider).abs() < 1.5e-3,
        "origin tendon {} m, expected {expected_wider} m",
        wider.origin_tendon_length
    );
    assert!(wider.tendon_length() > regions.tendon_length());

    // The fraction that gives a wanted tendon length is recovered: asking
    // for the length the default fraction gave returns the default.
    let fraction = area_fraction_for_tendon_length(&stations, regions.tendon_length());
    assert!(
        fraction.is_some_and(|f| (f - DEFAULT_TENDON_AREA_FRACTION).abs() < 1e-3),
        "{fraction:?}"
    );
    assert_eq!(
        Regions::from_area(&lattice, &field, &stations, 1.5).err(),
        Some(RegionError::InvalidFraction)
    );

    // The regions and directions are what a solid of two tissues needs.
    let muscle = Material {
        shear_modulus: 3.0e3,
        bulk_modulus: 1.0e7,
        fibre_law: Some(Box::new(MuscleFibre {
            peak_stress: 3.0e5,
            reference_norm_length: 1.0,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        })),
    };
    let tendon = Material {
        shear_modulus: 3.0e5,
        bulk_modulus: 1.0e8,
        fibre_law: Some(Box::new(TendonFibre {
            reference_stress: 3.0e7,
            strain_at_reference_stress: 0.049,
            reference_norm_length: 1.0,
        })),
    };
    let solid = lattice.solid(vec![muscle, tendon], |cell| CellTissue {
        material: usize::from(regions.cells[cell] != Region::Muscle),
        fibre: field.directions()[cell],
        activation_group: 0,
    })?;
    let tendon_elements = solid.elements().iter().filter(|e| e.material == 1).count();
    assert_eq!(tendon_elements, counts[0] + counts[2]);
    let state = solid.assemble(solid.reference(), &[0.0], None)?;
    assert!(state.energy.abs() < 1e-12);
    Ok(())
}

#[test]
fn a_cut_cubes_tissue_is_shared_among_its_eighths_where_it_lies() -> TestResult {
    // A box one and a half cubes deep: the lower layer of cubes is full, the
    // upper half full, its tissue all in its lower four eighths. The full
    // cubes' shares are all one; the cut cubes' lower eighths hold the
    // tissue (share 2 before the floor), the upper the floor of
    // DEFAULT_MIN_FILL of the mean, and every cube's shares average one.
    let h = 0.01;
    let mesh = tissue_shapes::box_surface(
        Vector3::new(0.1, -0.2, 0.05),
        Vector3::new(2.0 * h, 2.0 * h, 1.5 * h),
        [4, 4, 3],
    )?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(h))?;
    let shares = lattice.material_shares(&mesh)?;
    assert_eq!(shares.len(), lattice.cells().len());
    let scale = 8.0 / (4.0 * 2.0 + 4.0 * DEFAULT_MIN_FILL);
    for (cell, list) in lattice.cells().iter().zip(&shares) {
        assert!((list.iter().sum::<f64>() / 8.0 - 1.0).abs() < 1e-12);
        if cell.index[2] == 0 {
            assert!((cell.fill - 1.0).abs() < 1e-12);
            assert_eq!(*list, [1.0; 8]);
        } else {
            assert!((cell.fill - 0.5).abs() < 1e-12, "fill {}", cell.fill);
            for (g, share) in list.iter().enumerate() {
                let expected = if (g >> 2) & 1 == 0 {
                    2.0
                } else {
                    DEFAULT_MIN_FILL
                };
                assert!(
                    (share - expected * scale).abs() < 1e-9,
                    "eighth {g}: {share} against {}",
                    expected * scale
                );
            }
        }
    }
    Ok(())
}

#[test]
fn shares_that_average_one_keep_the_energy_of_an_even_deformation() -> TestResult {
    // A block of 2 × 2 × 2 bricks with fibres, stretched, sheared and its
    // volume changed evenly: with any shares that average one in each brick
    // the energy is that without shares, for the energy density is the same
    // at every Gauss point. Shares of the wrong count, or that are not
    // positive, are refused.
    let block = || {
        Solid::block(
            Vector3::zeros(),
            Vector3::new(0.02, 0.016, 0.012),
            [2, 2, 2],
            fibrous(),
            Vector3::new(0.6, 0.0, 0.8),
        )
    };
    let even = block()?;
    let shares: Vec<[f64; 8]> = (0..8)
        .map(|element| {
            let raw: [f64; 8] =
                std::array::from_fn(|g| 0.1 + ((element * 8 + g) as f64 * 0.37).sin().abs());
            let mean = raw.iter().sum::<f64>() / 8.0;
            raw.map(|share| share / mean)
        })
        .collect();
    let shared = block()?.with_point_shares(shares)?;
    let gradient = Matrix3::new(1.08, 0.05, -0.02, 0.01, 0.95, 0.04, -0.03, 0.02, 0.99);
    let x: Vec<Vector3<f64>> = even.reference().iter().map(|p| gradient * p).collect();
    let (a, b) = (
        even.assemble(&x, &[0.7], None)?,
        shared.assemble(&x, &[0.7], None)?,
    );
    assert!((a.energy - b.energy).abs() < 1e-10 * a.energy.abs());
    // The forces are shared differently among the nodes (the tissue sits
    // elsewhere in each brick) but still add up to nothing; shares of one
    // are the solid without shares, node by node.
    let largest = a.gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
    let total: Vector3<f64> = b.gradient.iter().sum();
    assert!(total.norm() < 1e-9 * largest);
    let ones = block()?
        .with_point_shares(vec![[1.0; 8]; 8])?
        .assemble(&x, &[0.7], None)?;
    assert_eq!(ones.energy, a.energy);
    assert_eq!(ones.gradient, a.gradient);
    assert!(matches!(
        block()?.with_point_shares(vec![[1.0; 8]; 7]),
        Err(SolidError::WrongLength { .. })
    ));
    let mut bad = vec![[1.0; 8]; 8];
    bad[3][5] = 0.0;
    assert!(matches!(
        block()?.with_point_shares(bad),
        Err(SolidError::InvalidShares { element: 3 })
    ));
    Ok(())
}
