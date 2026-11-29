//! Contact of deformable tissue with a rigid obstacle and with other
//! tissue, checked against force balance, finite differences and Hertz's
//! law.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::tissue::contact::{
    contact_pressure, interpolant, Augmented, BodyContact, BodyObstacle, ContactSettings,
    ContactSurface, ObstacleContact, ObstacleLoad, RigidObstacle, Smooth,
    DEFAULT_PENETRATION_FRACTION,
};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::newton::minimise;
use biomech::tissue::solid::{Curvature, Material, NewtonOptions, Solid};
use biomech::tissue::sparse::Held;
use biomech::tissue::system::{EnergyTerm, System};
use nalgebra::{Matrix3, Vector3};

use tissue_shapes::Ring;

type TestResult = Result<(), Box<dyn Error>>;

/// A shaken block, a ball's distance grid, and the block's node positions.
type ShakenBlock = (Body, SignedDistanceGrid, Vec<Vector3<f64>>);
/// Energy of a contact term and its gradient at every node.
type EnergyAndGradient = (f64, Vec<Vector3<f64>>);
/// A pressed block, its final shape, and what it does to the obstacle.
type Pressed = (Body, Vec<Vector3<f64>>, ObstacleLoad);

const SHEAR: f64 = 1.0e4;
const BULK: f64 = 1.0e7;

fn rubber() -> Material {
    Material {
        shear_modulus: SHEAR,
        bulk_modulus: BULK,
        fibre_law: None,
    }
}

fn options(force_tolerance: f64) -> NewtonOptions {
    NewtonOptions {
        force_tolerance,
        max_iterations: 80,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

/// A rubber body on a lattice with its surface embedded.
struct Body {
    lattice: Lattice,
    solid: Solid,
    surface: ContactSurface,
}

impl Body {
    /// The body enclosed by `mesh`, on cubes of edge `spacing`, as the
    /// system's body whose first node is `node_offset`.
    fn new(mesh: &TriangleMesh, spacing: f64, node_offset: usize) -> Result<Self, Box<dyn Error>> {
        let lattice = Lattice::from_surface(mesh, &LatticeSettings::with_spacing(spacing))?;
        let solid = lattice.solid(vec![rubber()], |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        })?;
        let surface = ContactSurface::new(&lattice, &lattice.embed_surface(mesh)?, node_offset);
        Ok(Self {
            lattice,
            solid,
            surface,
        })
    }

    /// A box from `min` to `min + size` on cubes of edge `spacing`, with
    /// `per_cube` surface points along each cube edge.
    fn block(
        min: Vector3<f64>,
        size: Vector3<f64>,
        spacing: f64,
        per_cube: usize,
    ) -> Result<Self, Box<dyn Error>> {
        let divisions = [0, 1, 2].map(|axis| (size[axis] / spacing).round() as usize * per_cube);
        Self::new(
            &tissue_shapes::box_surface(min, size, divisions)?,
            spacing,
            0,
        )
    }

    fn nodes(&self) -> &[Vector3<f64>] {
        self.lattice.nodes()
    }
}

/// Signed distance to `mesh` on a grid of the given spacing.
fn distance_to(
    mesh: &TriangleMesh,
    spacing: f64,
    padding: f64,
) -> Result<SignedDistanceGrid, Box<dyn Error>> {
    Ok(SignedDistanceGrid::build(
        mesh,
        &SdfSettings {
            spacing,
            padding,
            narrow_band: None,
        },
    )?)
}

/// The cap of a sphere of radius `radius` within `half_angle` of its lowest
/// point, closed by a flat disc: the part of a ball that does the pressing.
/// The lowest point is at the origin and the ball lies above it.
fn ball_cap(
    radius: f64,
    half_angle: f64,
    bands: usize,
    segments: usize,
) -> tissue_shapes::MeshResult {
    let rings: Vec<Ring> = (1..=bands)
        .map(|band| {
            let polar = half_angle * band as f64 / bands as f64;
            Ring {
                centre: Vector3::new(0.0, 0.0, radius * (1.0 - polar.cos())),
                u: Vector3::x(),
                v: Vector3::y(),
                radius: radius * polar.sin(),
            }
        })
        .collect();
    let top = Vector3::new(0.0, 0.0, radius * (1.0 - half_angle.cos()));
    tissue_shapes::swept(&rings, segments, Vector3::zeros(), top)
}

// ---------------------------------------------------------------- item 6 ----

#[test]
fn the_distance_interpolant_agrees_with_the_grid_and_with_finite_differences() -> TestResult {
    // Value and gradient must be those the grid itself returns (to
    // rounding); the second derivative must be the derivative of the
    // gradient (central differences inside one grid cell, 1e-6 relative),
    // symmetric and without diagonal terms.
    let grid = distance_to(&ball_cap(0.04, 0.5, 24, 48)?, 0.002, 0.004)?;
    for point in [
        Vector3::new(0.0031, -0.0012, 0.0007),
        Vector3::new(-0.0104, 0.0077, 0.0043),
        Vector3::new(0.0009, 0.0003, -0.0021),
    ] {
        let (value, gradient, hessian) = interpolant(&grid, &point).ok_or("outside the grid")?;
        assert!((value - grid.sample(&point).ok_or("outside")?).abs() < 1e-15);
        assert!((gradient - grid.gradient(&point).ok_or("outside")?).norm() < 1e-12);
        let h = 1e-7;
        for axis in 0..3 {
            let (mut plus, mut minus) = (point, point);
            plus[axis] += h;
            minus[axis] -= h;
            let slope = (grid.gradient(&plus).ok_or("outside")?
                - grid.gradient(&minus).ok_or("outside")?)
                / (2.0 * h);
            assert!((slope - hessian.column(axis)).norm() < 1e-6 * hessian.norm().max(1.0));
            assert_eq!(hessian[(axis, axis)], 0.0);
        }
        assert!((hessian - hessian.transpose()).norm() == 0.0);
    }
    assert!(interpolant(&grid, &Vector3::new(1.0, 0.0, 0.0)).is_none());

    // A turned and shifted obstacle reads the same distance at the turned
    // and shifted point, with its gradient turned.
    let rotation = biomech::spatial::rotation_about(&Vector3::new(0.6, 0.0, 0.8), 0.7);
    let translation = Vector3::new(0.3, -0.1, 0.2);
    let moved = RigidObstacle {
        distance: &grid,
        rotation,
        translation,
    };
    let local = Vector3::new(0.0031, -0.0012, 0.0007);
    let (value, gradient, _) = interpolant(&grid, &local).ok_or("outside the grid")?;
    let (moved_value, moved_gradient, _) = moved
        .distance_at(&(rotation * local + translation))
        .ok_or("outside the grid")?;
    assert!((moved_value - value).abs() < 1e-12);
    assert!((moved_gradient - rotation * gradient).norm() < 1e-9);
    Ok(())
}

/// A cube of 3 × 3 × 3 cubes of 5 mm with its top face pushed into a ball
/// cap, and its nodes shaken so that nothing is symmetric.
fn shaken_block_under_a_ball() -> Result<ShakenBlock, Box<dyn Error>> {
    let body = Body::block(Vector3::zeros(), Vector3::repeat(0.015), 0.005, 2)?;
    let grid = distance_to(&ball_cap(0.02, 0.9, 24, 48)?, 0.001, 0.004)?;
    let x = body
        .nodes()
        .iter()
        .enumerate()
        .map(|(n, p)| {
            let n = n as f64;
            p + Vector3::new((1.3 * n).sin(), (2.1 * n).cos(), (0.7 * n).sin()) * 3.0e-4
        })
        .collect();
    Ok((body, grid, x))
}

#[test]
fn obstacle_contact_forces_and_stiffness_are_the_derivatives_of_its_energy() -> TestResult {
    // Central differences of the contact energy against its gradient at
    // every node (1e-6 of the largest force), and of the gradient against
    // the stiffness matrix applied to a direction (1e-5 of the result), for
    // a ball pressed 2 mm into the corner region of a shaken block, with an
    // offset in force and the obstacle turned and shifted.
    let (body, grid, x) = shaken_block_under_a_ball()?;
    let rotation = biomech::spatial::rotation_about(&Vector3::new(1.0, 0.0, 0.0), 0.2);
    let contact = ObstacleContact {
        surface: &body.surface,
        obstacle: RigidObstacle {
            distance: &grid,
            rotation,
            translation: Vector3::new(0.006, 0.007, 0.013),
        },
        settings: ContactSettings {
            stiffness: 4.0e7,
            offset: 3.0e-4,
        },
    };
    let evaluate = |x: &[Vector3<f64>]| -> Result<EnergyAndGradient, Box<dyn Error>> {
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let energy = contact.accumulate(x, &mut gradient, None, Curvature::Exact)?;
        Ok((energy, gradient))
    };
    let (energy, gradient) = evaluate(&x)?;
    let load = contact.load(&x);
    assert!(energy > 0.0 && load.touching > 10, "{load:?}");
    let largest = gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
    let h = 1e-8;
    for node in 0..x.len() {
        for axis in 0..3 {
            let (mut plus, mut minus) = (x.clone(), x.clone());
            plus[node][axis] += h;
            minus[node][axis] -= h;
            let slope = (evaluate(&plus)?.0 - evaluate(&minus)?.0) / (2.0 * h);
            assert!(
                (slope - gradient[node][axis]).abs() < 1e-6 * largest,
                "node {node} axis {axis}: energy slope {slope}, gradient {}",
                gradient[node][axis]
            );
        }
    }
    let mut stiffness = body.solid.stiffness_pattern();
    let mut scratch = vec![Vector3::zeros(); x.len()];
    contact.accumulate(&x, &mut scratch, Some(&mut stiffness), Curvature::Exact)?;
    let direction: Vec<Vector3<f64>> = (0..x.len())
        .map(|n| {
            let n = n as f64;
            Vector3::new((0.9 * n).cos(), (1.7 * n).sin(), (2.9 * n).cos())
        })
        .collect();
    let h = 1e-9;
    let plus: Vec<Vector3<f64>> = x.iter().zip(&direction).map(|(p, d)| p + d * h).collect();
    let minus: Vec<Vector3<f64>> = x.iter().zip(&direction).map(|(p, d)| p - d * h).collect();
    let (high, low) = (evaluate(&plus)?.1, evaluate(&minus)?.1);
    let exact = stiffness.multiply(&direction);
    let scale = exact.iter().map(|v| v.norm()).fold(0.0, f64::max);
    for node in 0..x.len() {
        let slope = (high[node] - low[node]) / (2.0 * h);
        assert!(
            (slope - exact[node]).norm() < 1e-5 * scale,
            "node {node}: gradient slope {slope:?}, stiffness {:?}",
            exact[node]
        );
    }

    // The force on the obstacle is minus the sum of the forces on the
    // body's nodes, and its moment about the obstacle's origin is minus
    // theirs (to rounding).
    let about = contact.obstacle.translation;
    let mut force = Vector3::zeros();
    let mut moment = Vector3::zeros();
    for (g, p) in gradient.iter().zip(&x) {
        force += g;
        moment += (p - about).cross(g);
    }
    assert!((load.force - force).norm() < 1e-12 * force.norm());
    assert!((load.moment - moment).norm() < 1e-12 * moment.norm());
    assert_eq!(load.about, about);

    // The positive stiffness leaves out the term in the distance's second
    // derivative and is positive semi-definite: vᵀ K v ≥ 0.
    let mut positive = body.solid.stiffness_pattern();
    contact.accumulate(&x, &mut scratch, Some(&mut positive), Curvature::Positive)?;
    let product = positive.multiply(&direction);
    let curvature: f64 = direction.iter().zip(&product).map(|(d, k)| d.dot(k)).sum();
    assert!(curvature > 0.0);
    Ok(())
}

/// Presses a block of 40 × 40 × 20 mm (cubes of 5 mm) onto a rigid body
/// below it with a total load of `weight` newtons spread over its top face.
/// Returns the block, its final shape and what it does to the obstacle.
fn press_block_onto(
    obstacle: RigidObstacle<'_>,
    weight: f64,
    settings: ContactSettings,
) -> Result<Pressed, Box<dyn Error>> {
    let spacing = 0.005;
    let size = Vector3::new(0.04, 0.04, 0.02);
    let body = Body::block(Vector3::zeros(), size, spacing, 2)?;
    // Load on the top face in proportion to each node's share of its area.
    let mut loads = vec![Vector3::zeros(); body.nodes().len()];
    let on_top = |p: &Vector3<f64>| (p.z - size.z).abs() < 1e-9;
    for cell in body.lattice.cells() {
        let top: Vec<usize> = cell
            .nodes
            .iter()
            .copied()
            .filter(|&node| on_top(&body.nodes()[node]))
            .collect();
        for node in &top {
            loads[*node].z -= weight * spacing * spacing / (size.x * size.y) / top.len() as f64;
        }
    }
    // The two middle planes are held against sideways drift.
    let held: Vec<Held> = body
        .nodes()
        .iter()
        .map(|p| [(p.x - 0.02).abs() < 1e-9, (p.y - 0.02).abs() < 1e-9, false])
        .collect();
    let contact = ObstacleContact {
        surface: &body.surface,
        obstacle,
        settings,
    };
    // Start a little way into the obstacle, so that contact holds the block
    // from the first iteration.
    let mut x: Vec<Vector3<f64>> = body
        .nodes()
        .iter()
        .map(|p| p - Vector3::new(0.0, 0.0, 1.0e-4))
        .collect();
    {
        let mut system = System::new();
        system.add_body(&body.solid, &[], None);
        system.add_term(&contact);
        let report = minimise(&system, &mut x, &held, &loads, &options(1e-9))?;
        assert!(report.converged, "{report:?}");
    }
    let load = contact.load(&x);
    Ok((body, x, load))
}

#[test]
fn a_block_pressed_onto_a_flat_plate_is_carried_by_it() -> TestResult {
    // A weight of 8 N on a block of 40 × 40 mm resting on a rigid plate:
    // 5 kPa. The plate must carry exactly the weight, with no sideways
    // force and no moment about the centre of the block's footprint (force
    // balance, to 1e-6 of the weight). With the penalty chosen for that
    // pressure the penetrations, each times the area its point stands for,
    // add up to weight / stiffness (1e-6): a mean of the nominal twentieth
    // of a cube over the face. The deepest stays below a tenth of a cube
    // (the points do not all sink alike: a point on the rim also stands for
    // part of the side faces, and so pushes harder for its depth). And the block is squashed as
    // an incompressible rubber bar under 5 kPa: its height changes by the
    // stretch λ that solves μ (λ − λ⁻²) = −p, within 1%.
    let spacing = 0.005;
    let plate = tissue_shapes::box_surface(
        Vector3::new(-0.03, -0.03, -0.02),
        Vector3::new(0.1, 0.1, 0.02),
        [1, 1, 1],
    )?;
    let grid = distance_to(&plate, 0.0025, 0.01)?;
    let weight = 8.0;
    let pressure = weight / (0.04 * 0.04);
    let settings = ContactSettings::for_pressure(pressure, spacing);
    let (body, x, load) = press_block_onto(RigidObstacle::fixed(&grid), weight, settings)?;
    assert!((load.force - Vector3::new(0.0, 0.0, -weight)).norm() < 1e-6 * weight);
    let centre = Vector3::new(0.02, 0.02, 0.0);
    let moment = load.moment - (centre - load.about).cross(&load.force);
    assert!(moment.norm() < 1e-6 * weight * 0.04, "moment {moment:?}");

    let nominal = DEFAULT_PENETRATION_FRACTION * spacing;
    assert!(
        load.deepest < 2.0 * nominal,
        "deepest penetration {} m of a spacing {spacing} m",
        load.deepest
    );
    // Depth of each point of the lower face (those at z = 0 at rest) times
    // the area it stands for, summed: weight / stiffness.
    let mut depth_times_area = 0.0;
    for point in &body.surface.points {
        if point.position(body.nodes()).z.abs() < 1e-9 {
            depth_times_area -= point.area * point.position(&x).z;
        }
    }
    assert!(
        (depth_times_area / (weight / settings.stiffness) - 1.0).abs() < 1e-6,
        "Σ depth × area = {depth_times_area} m³"
    );
    let mean = depth_times_area / (0.04 * 0.04);

    // Stretch of the block's height, from the mean heights of its faces.
    let mut stretch: f64 = 1.0;
    for _ in 0..50 {
        // Newton's method on μ (λ − λ⁻²) + p = 0.
        let residual = SHEAR * (stretch - stretch.powi(-2)) + pressure;
        stretch -= residual / (SHEAR * (1.0 + 2.0 * stretch.powi(-3)));
    }
    let top: Vec<f64> = body
        .nodes()
        .iter()
        .zip(&x)
        .filter(|(p, _)| (p.z - 0.02).abs() < 1e-9)
        .map(|(_, q)| q.z)
        .collect();
    let height = top.iter().sum::<f64>() / top.len() as f64 + mean;
    assert!(
        ((height / 0.02 - 1.0) / (stretch - 1.0) - 1.0).abs() < 0.01,
        "height strain {}, formula {}",
        height / 0.02 - 1.0,
        stretch - 1.0
    );
    Ok(())
}

#[test]
fn a_block_pressed_onto_a_ball_is_carried_by_it() -> TestResult {
    // The same block and weight resting on a rigid ball of radius 40 mm
    // under the middle of its lower face. The ball carries the weight
    // (1e-6 along the vertical). By symmetry there should be no sideways
    // force and no moment about the ball's highest point; what there is
    // comes from the ball's distance grid, whose gradient direction is
    // accurate to spacing / radius = 2.5% and whose nodes are not placed
    // symmetrically about the ball's axis: below 0.5% of the weight, and of
    // the weight times the block's width. With the penalty set for five
    // times the mean pressure, the deepest penetration stays below a tenth
    // of a cube.
    let spacing = 0.005;
    let cap = ball_cap(0.04, 0.6, 48, 96)?;
    let grid = distance_to(&cap, 0.001, 0.004)?;
    let weight = 8.0;
    let settings = ContactSettings::for_pressure(5.0 * weight / (0.04 * 0.04), spacing);
    // The cap's lowest point is its pole; turn it upside down so that the
    // pole is on top, under the middle of the block's lower face.
    let upside_down = Matrix3::from_diagonal(&Vector3::new(1.0, -1.0, -1.0));
    let obstacle = RigidObstacle {
        distance: &grid,
        rotation: upside_down,
        translation: Vector3::new(0.02, 0.02, 0.0),
    };
    let (_, _, load) = press_block_onto(obstacle, weight, settings)?;
    assert!(
        (load.force.z + weight).abs() < 1e-6 * weight,
        "force on the ball {:?}",
        load.force
    );
    assert!(
        load.force.xy().norm() < 5e-3 * weight,
        "sideways force on the ball {:?}",
        load.force
    );
    assert!(
        load.moment.norm() < 5e-3 * weight * 0.04,
        "moment {:?}",
        load.moment
    );
    assert!(load.touching > 4);
    assert!(
        load.deepest < 0.1 * spacing,
        "deepest penetration {} m of a spacing {spacing} m",
        load.deepest
    );
    Ok(())
}

#[test]
fn augmented_contact_forces_and_stiffness_are_the_derivatives_of_its_energy() -> TestResult {
    // As for the plain penalty, with a pressure carried by every surface
    // point (some large, some zero): the points pushed are those with
    // λ − k g > 0, including points a little outside the ball, so the test
    // also crosses the edge of contact on both sides. Energy against
    // gradient (1e-6 of the largest force) and gradient against stiffness
    // (1e-5), and the load on the obstacle minus the forces on the body.
    let (body, grid, x) = shaken_block_under_a_ball()?;
    let smooth = Smooth(ObstacleContact {
        surface: &body.surface,
        obstacle: RigidObstacle {
            distance: &grid,
            rotation: biomech::spatial::rotation_about(&Vector3::new(1.0, 0.0, 0.0), 0.2),
            translation: Vector3::new(0.006, 0.007, 0.013),
        },
        settings: ContactSettings {
            stiffness: 4.0e7,
            offset: 3.0e-4,
        },
    });
    let multipliers: Vec<f64> = (0..body.surface.points.len())
        .map(|i| {
            if i % 3 == 0 {
                0.0
            } else {
                2.0e4 * (1.0 + (i as f64).sin())
            }
        })
        .collect();
    let contact = Augmented {
        contact: smooth,
        multipliers: &multipliers,
    };
    let evaluate = |x: &[Vector3<f64>]| -> Result<EnergyAndGradient, Box<dyn Error>> {
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let energy = contact.accumulate(x, &mut gradient, None, Curvature::Exact)?;
        Ok((energy, gradient))
    };
    let (_, gradient) = evaluate(&x)?;
    // Points pushed although outside the obstacle.
    let gaps = contact.gaps(&x);
    let pushed_outside = gaps
        .iter()
        .zip(&multipliers)
        .filter(|(gap, &m)| gap.is_some_and(|g| g > 0.0 && m - 4.0e7 * g > 0.0))
        .count();
    assert!(pushed_outside > 0, "{pushed_outside}");
    let largest = gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
    let h = 1e-8;
    for node in 0..x.len() {
        for axis in 0..3 {
            let (mut plus, mut minus) = (x.clone(), x.clone());
            plus[node][axis] += h;
            minus[node][axis] -= h;
            let slope = (evaluate(&plus)?.0 - evaluate(&minus)?.0) / (2.0 * h);
            assert!(
                (slope - gradient[node][axis]).abs() < 1e-6 * largest,
                "node {node} axis {axis}: energy slope {slope}, gradient {}",
                gradient[node][axis]
            );
        }
    }
    let mut stiffness = body.solid.stiffness_pattern();
    let mut scratch = vec![Vector3::zeros(); x.len()];
    contact.accumulate(&x, &mut scratch, Some(&mut stiffness), Curvature::Exact)?;
    let direction: Vec<Vector3<f64>> = (0..x.len())
        .map(|n| {
            let n = n as f64;
            Vector3::new((0.9 * n).cos(), (1.7 * n).sin(), (2.9 * n).cos())
        })
        .collect();
    let h = 1e-9;
    let plus: Vec<Vector3<f64>> = x.iter().zip(&direction).map(|(p, d)| p + d * h).collect();
    let minus: Vec<Vector3<f64>> = x.iter().zip(&direction).map(|(p, d)| p - d * h).collect();
    let (high, low) = (evaluate(&plus)?.1, evaluate(&minus)?.1);
    let exact = stiffness.multiply(&direction);
    let scale = exact.iter().map(|v| v.norm()).fold(0.0, f64::max);
    for node in 0..x.len() {
        let slope = (high[node] - low[node]) / (2.0 * h);
        assert!(
            (slope - exact[node]).norm() < 1e-5 * scale,
            "node {node}: gradient slope {slope:?}, stiffness {:?}",
            exact[node]
        );
    }
    let load = contact.load(&x);
    let force: Vector3<f64> = gradient.iter().sum();
    assert!((load.force - force).norm() < 1e-12 * force.norm());
    // With no multipliers it is the plain smooth penalty.
    let plain = Augmented {
        contact: contact.contact.clone(),
        multipliers: &[],
    };
    let mut first = vec![Vector3::zeros(); x.len()];
    let mut second = vec![Vector3::zeros(); x.len()];
    let a = plain.accumulate(&x, &mut first, None, Curvature::Exact)?;
    let b = contact
        .contact
        .accumulate(&x, &mut second, None, Curvature::Exact)?;
    assert_eq!(a, b);
    assert_eq!(first, second);
    Ok(())
}

#[test]
fn updating_the_contact_pressures_takes_the_penetration_below_any_bound() -> TestResult {
    // The block and weight of the plate test (5 kPa) on a penalty sized for
    // a twentieth of that pressure: with the plain penalty the points sink
    // twenty times the nominal twentieth of a cube. Each update
    // of the multipliers (λ ← max(0, λ − k g), then the balance sought
    // again) must shrink the deepest penetration, with the plate still
    // carrying exactly the weight: the method of multipliers (Nocedal and
    // Wright 2006, chapter 17; Simo and Laursen 1992). Measured: 19.4
    // nominal depths with the penalty alone, 1.93 after one update, 0.70
    // after two, and from there a fall by about a sixth per update (0.18
    // after ten), slowest at the rim, whose points also stand for part of
    // the side faces. Asserted: a tenth after one update, a depth that falls
    // at every update, and a quarter of the nominal depth after ten.
    let spacing = 0.005;
    let size = Vector3::new(0.04, 0.04, 0.02);
    let body = Body::block(Vector3::zeros(), size, spacing, 2)?;
    let plate = tissue_shapes::box_surface(
        Vector3::new(-0.03, -0.03, -0.02),
        Vector3::new(0.1, 0.1, 0.02),
        [1, 1, 1],
    )?;
    let grid = distance_to(&plate, 0.0025, 0.01)?;
    let weight = 8.0;
    let settings = ContactSettings::for_pressure(weight / 20.0 / (0.04 * 0.04), spacing);
    let nominal = DEFAULT_PENETRATION_FRACTION * spacing;
    let mut loads = vec![Vector3::zeros(); body.nodes().len()];
    for cell in body.lattice.cells() {
        let top: Vec<usize> = cell
            .nodes
            .iter()
            .copied()
            .filter(|&node| (body.nodes()[node].z - size.z).abs() < 1e-9)
            .collect();
        for node in &top {
            loads[*node].z -= weight * spacing * spacing / (size.x * size.y) / top.len() as f64;
        }
    }
    let held: Vec<Held> = body
        .nodes()
        .iter()
        .map(|p| [(p.x - 0.02).abs() < 1e-9, (p.y - 0.02).abs() < 1e-9, false])
        .collect();
    let mut x: Vec<Vector3<f64>> = body
        .nodes()
        .iter()
        .map(|p| p - Vector3::new(0.0, 0.0, 1.0e-4))
        .collect();
    let mut multipliers = vec![0.0; body.surface.points.len()];
    let mut depths = Vec::new();
    for _ in 0..=10 {
        let contact = Augmented {
            contact: Smooth(ObstacleContact {
                surface: &body.surface,
                obstacle: RigidObstacle::fixed(&grid),
                settings,
            }),
            multipliers: &multipliers,
        };
        let mut system = System::new();
        system.add_body(&body.solid, &[], None);
        system.add_term(&contact);
        let report = minimise(&system, &mut x, &held, &loads, &options(1e-7))?;
        assert!(report.converged, "{report:?}");
        let load = contact.load(&x);
        assert!(
            (load.force - Vector3::new(0.0, 0.0, -weight)).norm() < 1e-5 * weight,
            "{load:?}"
        );
        depths.push(load.deepest);
        multipliers = contact
            .gaps(&x)
            .iter()
            .zip(&multipliers)
            .map(|(gap, &m)| gap.map_or(0.0, |g| contact_pressure(m, settings.stiffness, g)))
            .collect();
    }
    println!(
        "deepest penetration after each update, in nominal depths: {:?}",
        depths.iter().map(|d| d / nominal).collect::<Vec<_>>()
    );
    assert!(depths[0] > 10.0 * nominal, "{depths:?}");
    assert!(depths[1] < 0.1 * depths[0], "{depths:?}");
    for pair in depths.windows(2) {
        assert!(pair[1] < pair[0], "{depths:?}");
    }
    assert!(
        depths.last().is_some_and(|&d| d < 0.25 * nominal),
        "{depths:?}"
    );
    Ok(())
}

/// Radius of the ball and depth of indentation of the Hertz tests: a
/// contact circle of radius √(R δ) = 4 mm, a tenth of the ball's radius.
const BALL_RADIUS: f64 = 0.04;
const INDENTATION: f64 = 0.0004;

/// Hertz's force for a rigid ball of radius `radius` pressed `indentation`
/// into an elastic half-space of the test rubber:
/// F = (4/3) E* √R δ^(3/2), with E* = E / (1 − ν²) for a rigid indenter
/// (source `bower-solids-contact`, a textbook section read in full, in
/// `reference/sources/tissue-machinery-chapters.toml`, which gives
/// P = (4/3) E* √R* h^(3/2) and, for a rigid ball on a flat body,
/// E* = E / (1 − ν²) and R* = R).
fn hertz_force(radius: f64, indentation: f64) -> f64 {
    let young = 9.0 * BULK * SHEAR / (3.0 * BULK + SHEAR);
    let poisson = (3.0 * BULK - 2.0 * SHEAR) / (2.0 * (3.0 * BULK + SHEAR));
    4.0 / 3.0 * young / (1.0 - poisson * poisson) * radius.sqrt() * indentation.powf(1.5)
}

/// What pressing the ball into a block gave.
struct Indented {
    /// Force on the ball, in newtons (four times the quarter model's).
    force: f64,
    /// Deepest penetration of a surface point into the ball, in metres.
    deepest: f64,
    cubes: usize,
    newton_iterations: usize,
}

/// Presses a rigid ball `INDENTATION` deep into the middle of the top face
/// of a rubber block `2 width` square and `thickness` deep that rests on a
/// frictionless base, on cubes of edge `spacing`. One quarter of the block
/// is modelled, with rollers on its two planes of symmetry. The ball is let
/// in over two solves by reducing the contact offset from half the
/// indentation to nothing.
fn indent(width: f64, thickness: f64, spacing: f64) -> Result<Indented, Box<dyn Error>> {
    let body = Body::block(
        Vector3::new(0.0, 0.0, -thickness),
        Vector3::new(width, width, thickness),
        spacing,
        2,
    )?;
    let held: Vec<Held> = body
        .nodes()
        .iter()
        .map(|p| {
            [
                p.x.abs() < 1e-9,
                p.y.abs() < 1e-9,
                (p.z + thickness).abs() < 1e-9,
            ]
        })
        .collect();
    let loads = vec![Vector3::zeros(); body.nodes().len()];
    let contact_radius = (BALL_RADIUS * INDENTATION).sqrt();
    let cap = ball_cap(BALL_RADIUS, 4.0 * contact_radius / BALL_RADIUS, 64, 256)?;
    let grid = distance_to(&cap, 0.0005, 0.002)?;
    let obstacle = RigidObstacle {
        distance: &grid,
        rotation: Matrix3::identity(),
        translation: Vector3::new(0.0, 0.0, -INDENTATION),
    };
    // Penalty: Hertz's peak pressure 3F / (2π a²) penetrates by 2% of the
    // indentation.
    let peak = 3.0 * hertz_force(BALL_RADIUS, INDENTATION)
        / (2.0 * std::f64::consts::PI * contact_radius.powi(2));
    let settings = ContactSettings {
        stiffness: peak / (0.02 * INDENTATION),
        offset: 0.0,
    };
    let mut x = body.nodes().to_vec();
    let mut newton_iterations = 0;
    let mut load = None;
    for stage in 1..=2 {
        let contact = ObstacleContact {
            surface: &body.surface,
            obstacle,
            settings: settings.with_offset(INDENTATION * (1.0 - f64::from(stage) / 2.0)),
        };
        let mut system = System::new();
        system.add_body(&body.solid, &[], None);
        system.add_term(&contact);
        let report = minimise(&system, &mut x, &held, &loads, &options(1e-9))?;
        assert!(report.converged, "stage {stage}: {report:?}");
        newton_iterations += report.iterations;
        load = Some(contact.load(&x));
    }
    let load = load.ok_or("no stage was run")?;
    Ok(Indented {
        force: 4.0 * load.force.z.abs(),
        deepest: load.deepest,
        cubes: body.lattice.cells().len(),
        newton_iterations,
    })
}

#[test]
fn a_ball_pressed_into_a_block_meets_roughly_hertz_force() -> TestResult {
    // A rigid ball of radius 40 mm pressed 0.4 mm into a block of nearly
    // incompressible rubber (contact circle of radius 4 mm). On a block six
    // contact radii wide, deep and across, with cubes of half a contact
    // radius, the force is within 12% of Hertz's F = (4/3) E* √R δ^(3/2)
    // for a half-space (9% above it: the base and the coarse lattice both
    // stiffen the block), and the surface penetrates the ball by less than
    // 5% of the indentation. The approach to Hertz's law as the block grows
    // and the lattice is refined is measured by the ignored test below.
    let found = indent(0.024, 0.024, 0.002)?;
    let ratio = found.force / hertz_force(BALL_RADIUS, INDENTATION);
    assert!((ratio - 1.0).abs() < 0.12, "force is {ratio} of Hertz's");
    assert!(
        found.deepest < 0.05 * INDENTATION,
        "penetration {} m",
        found.deepest
    );
    assert_eq!(found.cubes, 12 * 12 * 12);
    Ok(())
}

/// Run with
/// `cargo test -p biomech --test tissue_contact -- --ignored --nocapture hertz`
/// (about five minutes in the default test profile).
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_the_approach_to_hertz_force_as_the_block_grows_and_the_lattice_is_refined() -> TestResult
{
    // Measured (force over Hertz's force; deepest penetration over the
    // indentation):
    //
    //   block 6 a, cubes a/2:   1.092   4.3%
    //   block 6 a, cubes a/4:   1.069   2.6%
    //   block 8 a, cubes a/2:   1.068   4.3%
    //   block 12 a, cubes a/2:  1.044   4.3%
    //
    // with a = 4 mm the contact radius. The excess over Hertz falls as the
    // block grows (9.2%, 6.8%, 4.4%: roughly in proportion to contact
    // radius over block size, as a finite elastic layer's should) and as
    // the lattice is refined (9.2% to 6.9%). The tolerance reached and
    // asserted is 5%, on the largest block.
    let hertz = hertz_force(BALL_RADIUS, INDENTATION);
    let mut ratios = Vec::new();
    for (size, spacing) in [
        (0.024, 0.002),
        (0.024, 0.001),
        (0.032, 0.002),
        (0.048, 0.002),
    ] {
        let start = std::time::Instant::now();
        let found = indent(size, size, spacing)?;
        println!(
            "block {size} m, cubes {spacing} m ({} cubes): force {:.5} N = {:.4} of Hertz, deepest penetration {:.3} of the indentation, {} Newton iterations, {:.1?}",
            found.cubes,
            found.force,
            found.force / hertz,
            found.deepest / INDENTATION,
            found.newton_iterations,
            start.elapsed()
        );
        ratios.push(found.force / hertz);
    }
    assert!(ratios[1] < ratios[0], "refining the lattice: {ratios:?}");
    assert!(
        ratios[3] < ratios[2] && ratios[2] < ratios[0],
        "growing the block: {ratios:?}"
    );
    assert!((ratios[3] - 1.0).abs() < 0.05, "largest block: {ratios:?}");
    Ok(())
}

#[test]
fn an_overlap_in_the_starting_shape_is_ramped_out() -> TestResult {
    // A block of 40 × 40 × 20 mm (cubes of 5 mm) held by its top face, with
    // a rigid ball of radius 40 mm already 3 mm inside its lower face: more
    // than half a cube of overlap in the starting shape, as an atlas may
    // have between a muscle and a bone. The overlap is measured, the
    // contact offset is set to it (so that nothing is pushed at first) and
    // reduced to zero over six solves. Every solve must converge, and at
    // the end the surface must be out of the ball to within a tenth of a
    // cube, pushing down on it along its axis.
    let spacing = 0.005;
    let body = Body::block(Vector3::zeros(), Vector3::new(0.04, 0.04, 0.02), spacing, 2)?;
    let grid = distance_to(&ball_cap(0.04, 0.8, 48, 96)?, 0.001, 0.004)?;
    let overlap = 0.003;
    let obstacle = RigidObstacle {
        distance: &grid,
        rotation: Matrix3::from_diagonal(&Vector3::new(1.0, -1.0, -1.0)),
        translation: Vector3::new(0.02, 0.02, overlap),
    };
    let settings = ContactSettings::for_pressure(1.0e4, spacing);
    let held: Vec<Held> = body
        .nodes()
        .iter()
        .map(|p| [(p.z - 0.02).abs() < 1e-9; 3])
        .collect();
    let loads = vec![Vector3::zeros(); body.nodes().len()];
    let mut x = body.nodes().to_vec();
    let start = ObstacleContact {
        surface: &body.surface,
        obstacle,
        settings,
    }
    .deepest_penetration(&x);
    assert!(
        (start / overlap - 1.0).abs() < 0.01,
        "overlap measured as {start} m"
    );

    let stages = 6;
    let mut load = None;
    for stage in 1..=stages {
        let contact = ObstacleContact {
            surface: &body.surface,
            obstacle,
            settings: settings.with_offset(start * (1.0 - f64::from(stage) / f64::from(stages))),
        };
        if stage == 1 {
            // With the offset equal to the overlap nothing would touch.
            let untouched = ObstacleContact {
                settings: settings.with_offset(start),
                ..contact.clone()
            };
            assert_eq!(untouched.load(&x).touching, 0);
        }
        let mut system = System::new();
        system.add_body(&body.solid, &[], None);
        system.add_term(&contact);
        let report = minimise(&system, &mut x, &held, &loads, &options(1e-8))?;
        assert!(report.converged, "stage {stage}: {report:?}");
        load = Some(contact.load(&x));
    }
    let load = load.ok_or("no stage was run")?;
    assert!(
        load.deepest < 0.1 * spacing,
        "left {} m inside the ball",
        load.deepest
    );
    assert!(load.force.z < -0.1, "force on the ball {:?}", load.force);
    assert!(load.force.xy().norm() < 0.01 * load.force.z.abs());
    // The tissue is nowhere turned inside out or crushed.
    let state = body.solid.assemble(&x, &[], None)?;
    assert!(
        state.volume_ratio_range.0 > 0.9,
        "{:?}",
        state.volume_ratio_range
    );
    Ok(())
}

// ---------------------------------------------------------------- item 7 ----

/// Two bodies in one system: the first body's nodes, then the second's.
struct Pair {
    lower: Body,
    upper: Body,
    lower_distance: SignedDistanceGrid,
    upper_distance: SignedDistanceGrid,
}

impl Pair {
    fn new(
        lower: &TriangleMesh,
        upper: &TriangleMesh,
        spacing: f64,
        grid_spacing: f64,
    ) -> Result<Self, Box<dyn Error>> {
        let lower_body = Body::new(lower, spacing, 0)?;
        let upper_body = Body::new(upper, spacing, lower_body.nodes().len())?;
        Ok(Self {
            lower_distance: distance_to(lower, grid_spacing, 2.0 * spacing)?,
            upper_distance: distance_to(upper, grid_spacing, 2.0 * spacing)?,
            lower: lower_body,
            upper: upper_body,
        })
    }

    /// Reference positions of all nodes, lower body first.
    fn nodes(&self) -> Vec<Vector3<f64>> {
        let mut nodes = self.lower.nodes().to_vec();
        nodes.extend_from_slice(self.upper.nodes());
        nodes
    }

    /// The upper body's surface points against the inside of the lower body.
    fn upper_into_lower(&self, settings: ContactSettings) -> BodyContact<'_> {
        BodyContact {
            surface: &self.upper.surface,
            other: BodyObstacle {
                lattice: &self.lower.lattice,
                node_offset: 0,
                distance: &self.lower_distance,
            },
            settings,
        }
    }

    /// The lower body's surface points against the inside of the upper body.
    fn lower_into_upper(&self, settings: ContactSettings) -> BodyContact<'_> {
        BodyContact {
            surface: &self.lower.surface,
            other: BodyObstacle {
                lattice: &self.upper.lattice,
                node_offset: self.lower.nodes().len(),
                distance: &self.upper_distance,
            },
            settings,
        }
    }
}

fn shaken(nodes: &[Vector3<f64>], amount: f64) -> Vec<Vector3<f64>> {
    nodes
        .iter()
        .enumerate()
        .map(|(n, p)| {
            let n = n as f64;
            p + Vector3::new((1.3 * n).sin(), (2.1 * n).cos(), (0.7 * n).sin()) * amount
        })
        .collect()
}

#[test]
fn body_contact_forces_are_the_derivatives_of_its_energy_and_balance_exactly() -> TestResult {
    // Two blocks of 3 × 3 × 3 cubes of 5 mm, the upper one sunk 1.5 mm into
    // the lower and shifted sideways so that no point sits on a cube face,
    // all nodes shaken. For the upper block's surface points against the
    // lower block:
    //  - the gradient is the derivative of the energy (central differences,
    //    1e-6 of the largest force) at every node of both bodies;
    //  - the stiffness matrix applied to a direction is the derivative of
    //    the gradient along it (1e-5 of the result);
    //  - action equals reaction: the forces on all nodes add up to nothing,
    //    and so do their moments, to rounding (1e-12 of the sum of sizes).
    let size = Vector3::repeat(0.015);
    let lower = tissue_shapes::box_surface(Vector3::zeros(), size, [6, 6, 6])?;
    let upper = tissue_shapes::box_surface(Vector3::new(0.002, 0.001, 0.0135), size, [6, 6, 6])?;
    let pair = Pair::new(&lower, &upper, 0.005, 0.00125)?;
    let contact = pair.upper_into_lower(ContactSettings {
        stiffness: 4.0e7,
        offset: 2.0e-4,
    });
    let x = shaken(&pair.nodes(), 3.0e-4);
    let evaluate = |x: &[Vector3<f64>]| -> Result<EnergyAndGradient, Box<dyn Error>> {
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let energy = contact.accumulate(x, &mut gradient, None, Curvature::Exact)?;
        Ok((energy, gradient))
    };
    let (energy, gradient) = evaluate(&x)?;
    let load = contact.load(&x)?;
    assert!(energy > 0.0 && load.touching > 10, "{load:?}");
    assert!(load.deepest > 0.001 && load.deepest < 0.002, "{load:?}");
    let largest = gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
    let h = 1e-8;
    for node in 0..x.len() {
        for axis in 0..3 {
            let (mut plus, mut minus) = (x.clone(), x.clone());
            plus[node][axis] += h;
            minus[node][axis] -= h;
            let slope = (evaluate(&plus)?.0 - evaluate(&minus)?.0) / (2.0 * h);
            assert!(
                (slope - gradient[node][axis]).abs() < 1e-6 * largest,
                "node {node} axis {axis}: energy slope {slope}, gradient {}",
                gradient[node][axis]
            );
        }
    }

    let mut system = System::new();
    system.add_body(&pair.lower.solid, &[], None);
    system.add_body(&pair.upper.solid, &[], None);
    let mut stiffness = system.stiffness_pattern();
    let mut scratch = vec![Vector3::zeros(); x.len()];
    contact.accumulate(&x, &mut scratch, Some(&mut stiffness), Curvature::Exact)?;
    // The two bodies share no element: their coupling is held as extra blocks.
    assert!(stiffness.extra_block_count() > 0);
    let direction: Vec<Vector3<f64>> = (0..x.len())
        .map(|n| {
            let n = n as f64;
            Vector3::new((0.9 * n).cos(), (1.7 * n).sin(), (2.9 * n).cos())
        })
        .collect();
    let h = 1e-9;
    let plus: Vec<Vector3<f64>> = x.iter().zip(&direction).map(|(p, d)| p + d * h).collect();
    let minus: Vec<Vector3<f64>> = x.iter().zip(&direction).map(|(p, d)| p - d * h).collect();
    let (high, low) = (evaluate(&plus)?.1, evaluate(&minus)?.1);
    let exact = stiffness.multiply(&direction);
    let scale = exact.iter().map(|v| v.norm()).fold(0.0, f64::max);
    for node in 0..x.len() {
        let slope = (high[node] - low[node]) / (2.0 * h);
        assert!(
            (slope - exact[node]).norm() < 1e-5 * scale,
            "node {node}: gradient slope {slope:?}, stiffness {:?}",
            exact[node]
        );
    }
    // The matrix is symmetric: uᵀ K v = vᵀ K u.
    let other: Vec<Vector3<f64>> = (0..x.len())
        .map(|n| Vector3::new((0.4 * n as f64).sin(), 1.0, (1.1 * n as f64).cos()))
        .collect();
    let dot = |a: &[Vector3<f64>], b: &[Vector3<f64>]| -> f64 {
        a.iter().zip(b).map(|(p, q)| p.dot(q)).sum()
    };
    let (one, two) = (
        dot(&other, &exact),
        dot(&direction, &stiffness.multiply(&other)),
    );
    assert!((one - two).abs() < 1e-9 * one.abs().max(two.abs()));

    let mut force = Vector3::zeros();
    let mut moment = Vector3::zeros();
    let mut sizes = 0.0;
    for (g, p) in gradient.iter().zip(&x) {
        force += g;
        moment += p.cross(g);
        sizes += g.norm();
    }
    assert!(force.norm() < 1e-12 * sizes, "net force {force:?}");
    assert!(moment.norm() < 1e-12 * sizes, "net moment {moment:?}");
    // The reported force on the lower body is what its nodes receive.
    let count = pair.lower.nodes().len();
    let on_lower: Vector3<f64> = -gradient[..count].iter().sum::<Vector3<f64>>();
    assert!((load.force - on_lower).norm() < 1e-12 * sizes);

    // The positive stiffness is positive semi-definite along the direction.
    let mut positive = system.stiffness_pattern();
    contact.accumulate(&x, &mut scratch, Some(&mut positive), Curvature::Positive)?;
    assert!(dot(&direction, &positive.multiply(&direction)) > 0.0);
    Ok(())
}

#[test]
fn two_blocks_pressed_together_carry_the_load_without_passing_through() -> TestResult {
    // A block of 40 × 40 × 20 mm on a frictionless base with an equal block
    // on top, pressed down by 8 N (5 kPa). Each block's surface points are
    // kept out of the other. Checked:
    //  - the force the upper block's points put on the lower block, less
    //    the force the lower block's points put on the upper, is the weight
    //    (1e-6 along the vertical; sideways there is less than a thousandth
    //    of the weight, from points near the rim, where the distance grid of
    //    a box interpolates across the crease that runs in from its edge);
    //  - the contact forces on all nodes add up to nothing (rounding);
    //  - neither surface is more than a tenth of a cube inside the other;
    //  - the pile shortens as one rubber bar of twice the height under
    //    5 kPa, μ (λ − λ⁻²) = −p, plus the penetration at the faces, within
    //    1%. The two sets of surface points share the load, so the
    //    penetration is half the nominal twentieth of a cube. (The faces
    //    meet a little unevenly at the rim, where a point of one block lies
    //    on the side face of the other and so carries nothing.)
    let spacing = 0.005;
    let size = Vector3::new(0.04, 0.04, 0.02);
    let start_overlap = 1.0e-4;
    let lower = tissue_shapes::box_surface(Vector3::zeros(), size, [16, 16, 8])?;
    let upper = tissue_shapes::box_surface(
        Vector3::new(0.0, 0.0, size.z - start_overlap),
        size,
        [16, 16, 8],
    )?;
    let pair = Pair::new(&lower, &upper, spacing, 0.0025)?;
    let weight = 8.0;
    let pressure = weight / (size.x * size.y);
    let settings = ContactSettings::for_pressure(pressure, spacing);
    let down = pair.upper_into_lower(settings);
    let up = pair.lower_into_upper(settings);

    let nodes = pair.nodes();
    let count = pair.lower.nodes().len();
    let top = 2.0 * size.z - start_overlap;
    let mut loads = vec![Vector3::zeros(); nodes.len()];
    for cell in pair.upper.lattice.cells() {
        let on_top: Vec<usize> = cell
            .nodes
            .iter()
            .map(|&node| node + count)
            .filter(|&node| (nodes[node].z - top).abs() < 1e-9)
            .collect();
        for node in &on_top {
            loads[*node].z -= weight * spacing * spacing / (size.x * size.y) / on_top.len() as f64;
        }
    }
    let held: Vec<Held> = nodes
        .iter()
        .enumerate()
        .map(|(node, p)| {
            [
                (p.x - 0.02).abs() < 1e-9,
                (p.y - 0.02).abs() < 1e-9,
                node < count && p.z.abs() < 1e-9,
            ]
        })
        .collect();
    let mut x = nodes.clone();
    {
        let mut system = System::new();
        system.add_body(&pair.lower.solid, &[], None);
        system.add_body(&pair.upper.solid, &[], None);
        system.add_term(&down);
        system.add_term(&up);
        let report = minimise(&system, &mut x, &held, &loads, &options(1e-9))?;
        assert!(report.converged, "{report:?}");
    }
    let (on_lower, on_upper) = (down.load(&x)?, up.load(&x)?);
    let carried = on_lower.force - on_upper.force;
    assert!(
        (carried.z + weight).abs() < 1e-6 * weight && carried.xy().norm() < 1e-3 * weight,
        "force across the faces {carried:?}"
    );
    let mut gradient = vec![Vector3::zeros(); x.len()];
    down.accumulate(&x, &mut gradient, None, Curvature::Exact)?;
    up.accumulate(&x, &mut gradient, None, Curvature::Exact)?;
    let net: Vector3<f64> = gradient.iter().sum();
    assert!(net.norm() < 1e-12 * weight, "net contact force {net:?}");
    for load in [on_lower, on_upper] {
        assert!(load.touching > 100, "{load:?}");
        assert!(
            load.deepest < 0.1 * spacing,
            "a surface is {} m inside the other body",
            load.deepest
        );
    }

    let mut stretch: f64 = 1.0;
    for _ in 0..50 {
        let residual = SHEAR * (stretch - stretch.powi(-2)) + pressure;
        stretch -= residual / (SHEAR * (1.0 + 2.0 * stretch.powi(-3)));
    }
    let heights: Vec<f64> = (count..nodes.len())
        .filter(|&node| (nodes[node].z - top).abs() < 1e-9)
        .map(|node| x[node].z)
        .collect();
    let height = heights.iter().sum::<f64>() / heights.len() as f64;
    let shortening = 2.0 * size.z - height;
    let expected = 2.0 * size.z * (1.0 - stretch) + 0.5 * DEFAULT_PENETRATION_FRACTION * spacing;
    assert!(
        (shortening / expected - 1.0).abs() < 0.01,
        "pile shortened by {shortening} m, formula {expected} m"
    );
    Ok(())
}

/// A cylinder of radius 10 mm and length 10 mm whose axis runs along y at
/// height `axis_height`.
fn lying_cylinder(axis_height: f64) -> tissue_shapes::MeshResult {
    let rings: Vec<Ring> = tissue_shapes::evenly(0.0, 0.01, 4)
        .into_iter()
        .map(|y| Ring {
            centre: Vector3::new(0.0, y, axis_height),
            u: Vector3::x(),
            v: Vector3::z(),
            radius: 0.01,
        })
        .collect();
    tissue_shapes::swept(
        &rings,
        48,
        Vector3::new(0.0, 0.0, axis_height),
        Vector3::new(0.0, 0.01, axis_height),
    )
}

#[test]
fn two_parallel_cylinders_squeezed_together_flatten_symmetrically() -> TestResult {
    // Two rubber cylinders of radius 10 mm lying one on the other between
    // two rigid plates that are brought 1 mm closer than the cylinders'
    // combined height. The arrangement is a mirror image of itself in the
    // plane where the cylinders meet. Checked:
    //  - the force on the lower plate, the force across the cylinders'
    //    contact and the force on the upper plate are one and the same
    //    (each cylinder is in balance): 1e-6 of the force;
    //  - the deformed cylinders are mirror images: each node of the upper
    //    one is where the mirror image of its partner in the lower one is,
    //    within 2 µm (1% of the flattening; the surfaces' triangulations and
    //    the distance grids are not exactly mirror images);
    //  - each cylinder is flattened: its height is less by a quarter of a
    //    millimetre or more, and by the same amount within 2 µm;
    //  - neither surface is more than a tenth of a cube inside the other.
    let spacing = 0.0025;
    let pair = Pair::new(
        &lying_cylinder(0.01)?,
        &lying_cylinder(0.03)?,
        spacing,
        0.000625,
    )?;
    let plate = tissue_shapes::box_surface(
        Vector3::new(-0.03, -0.01, -0.01),
        Vector3::new(0.06, 0.03, 0.01),
        [1, 1, 1],
    )?;
    let plate_distance = distance_to(&plate, 0.0025, 0.01)?;
    let squeeze = 0.001;
    let settings = ContactSettings::for_pressure(1.0e4, spacing);
    let below = ObstacleContact {
        surface: &pair.lower.surface,
        obstacle: RigidObstacle {
            distance: &plate_distance,
            rotation: Matrix3::identity(),
            translation: Vector3::new(0.0, 0.0, 0.5 * squeeze),
        },
        settings,
    };
    let above = ObstacleContact {
        surface: &pair.upper.surface,
        obstacle: RigidObstacle {
            distance: &plate_distance,
            rotation: Matrix3::from_diagonal(&Vector3::new(1.0, -1.0, -1.0)),
            translation: Vector3::new(0.0, 0.01, 0.04 - 0.5 * squeeze),
        },
        settings,
    };
    let down = pair.upper_into_lower(settings);
    let up = pair.lower_into_upper(settings);

    let nodes = pair.nodes();
    let count = pair.lower.nodes().len();
    let held: Vec<Held> = nodes
        .iter()
        .map(|p| [p.x.abs() < 1e-9, (p.y - 0.005).abs() < 1e-9, false])
        .collect();
    let loads = vec![Vector3::zeros(); nodes.len()];
    let mut x = nodes.clone();
    {
        let mut system = System::new();
        system.add_body(&pair.lower.solid, &[], None);
        system.add_body(&pair.upper.solid, &[], None);
        system.add_term(&below);
        system.add_term(&above);
        system.add_term(&down);
        system.add_term(&up);
        let report = minimise(&system, &mut x, &held, &loads, &options(1e-9))?;
        assert!(report.converged, "{report:?}");
    }
    let on_lower_plate = below.load(&x).force.z;
    let on_upper_plate = above.load(&x).force.z;
    let (on_lower, on_upper) = (down.load(&x)?, up.load(&x)?);
    let across = on_lower.force.z - on_upper.force.z;
    assert!(
        on_lower_plate < -0.01,
        "force on the lower plate {on_lower_plate} N"
    );
    assert!(
        (across / on_lower_plate - 1.0).abs() < 1e-6,
        "{across} against {on_lower_plate}"
    );
    assert!((on_upper_plate / on_lower_plate + 1.0).abs() < 1e-6);
    for load in [on_lower, on_upper] {
        assert!(
            load.touching > 0 && load.deepest < 0.1 * spacing,
            "{load:?}"
        );
    }

    // Mirror images in the plane z = 20 mm.
    let mirror = |p: &Vector3<f64>| Vector3::new(p.x, p.y, 0.04 - p.z);
    let mut worst: f64 = 0.0;
    for upper in count..nodes.len() {
        let image = mirror(&nodes[upper]);
        let partner = (0..count)
            .find(|&lower| (nodes[lower] - image).norm() < 1e-9)
            .ok_or("the lattices are not mirror images")?;
        worst = worst.max((x[upper] - mirror(&x[partner])).norm());
    }
    assert!(worst < 2.0e-6, "mirror images differ by {worst} m");

    // Height of each cylinder between the highest and lowest points of its
    // embedded surface.
    let height = |body: &Body| {
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for point in &body.surface.points {
            let z = point.position(&x).z;
            low = low.min(z);
            high = high.max(z);
        }
        high - low
    };
    let (lower_height, upper_height) = (height(&pair.lower), height(&pair.upper));
    assert!(
        0.02 - lower_height > 2.5e-4,
        "lower cylinder is {lower_height} m high"
    );
    assert!((lower_height - upper_height).abs() < 2.0e-6);
    Ok(())
}
