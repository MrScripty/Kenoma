//! Contact of deformable tissue with a rigid obstacle and with other
//! tissue, checked against force balance, finite differences and Hertz's
//! law.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::tissue::contact::{
    interpolant, ContactSettings, ContactSurface, ObstacleContact, ObstacleLoad, RigidObstacle,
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

/// Radius of the ball and depth of indentation of the Hertz tests: a
/// contact circle of radius √(R δ) = 4 mm, a tenth of the ball's radius.
const BALL_RADIUS: f64 = 0.04;
const INDENTATION: f64 = 0.0004;

/// Hertz's force for a rigid ball of radius `radius` pressed `indentation`
/// into an elastic half-space of the test rubber:
/// F = (4/3) E* √R δ^(3/2), with E* = E / (1 − ν²) for a rigid indenter
/// (source `wikipedia-contact-mechanics-sphere` in
/// `reference/sources/tissue.toml`).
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
