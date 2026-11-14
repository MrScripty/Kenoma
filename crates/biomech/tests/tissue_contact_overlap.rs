//! What contact between two bodies reports as their overlap, against the
//! overlap of the two deformed surfaces measured independently
//! (`tissue::overlap`).
//!
//! The scene is the one in which the mismatch was first seen: two rubber
//! cylinders of radius 10 mm and length 10 mm lying one on the other,
//! squeezed 1 mm between two plates, on 2.5 mm cubes.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::tissue::contact::{
    BodyContact, BodyObstacle, ContactSettings, ContactSurface, ObstacleContact, RigidObstacle,
    Smooth,
};
use biomech::tissue::lattice::{CellTissue, EmbeddedSurface, Lattice, LatticeSettings};
use biomech::tissue::newton::minimise;
use biomech::tissue::overlap::{surface_samples, DeformedSurface};
use biomech::tissue::solid::{Material, NewtonOptions, Solid};
use biomech::tissue::sparse::Held;
use biomech::tissue::system::System;
use nalgebra::{Matrix3, Vector3};

use tissue_shapes::Ring;

type TestResult = Result<(), Box<dyn Error>>;

const SPACING: f64 = 0.0025;
const RADIUS: f64 = 0.01;
const LENGTH: f64 = 0.01;
const SQUEEZE: f64 = 0.001;

struct Body {
    mesh: TriangleMesh,
    lattice: Lattice,
    solid: Solid,
    embedded: EmbeddedSurface,
    distance: SignedDistanceGrid,
}

impl Body {
    /// A cylinder whose axis runs along y at height `axis_height`, with
    /// `rings` rings of vertices along it.
    fn cylinder(axis_height: f64, rings: usize) -> Result<Self, Box<dyn Error>> {
        let list: Vec<Ring> = tissue_shapes::evenly(0.0, LENGTH, rings)
            .into_iter()
            .map(|y| Ring {
                centre: Vector3::new(0.0, y, axis_height),
                u: Vector3::x(),
                v: Vector3::z(),
                radius: RADIUS,
            })
            .collect();
        let mesh = tissue_shapes::swept(
            &list,
            48,
            Vector3::new(0.0, 0.0, axis_height),
            Vector3::new(0.0, LENGTH, axis_height),
        )?;
        let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(SPACING))?;
        let solid = lattice.solid(
            vec![Material {
                shear_modulus: 1.0e4,
                bulk_modulus: 1.0e7,
                fibre_law: None,
            }],
            |_| CellTissue {
                material: 0,
                fibre: Vector3::z(),
                activation_group: 0,
            },
        )?;
        let embedded = lattice.embed_surface(&mesh)?;
        let distance = SignedDistanceGrid::build(
            &mesh,
            &SdfSettings {
                spacing: 0.25 * SPACING,
                padding: 2.0 * SPACING,
                narrow_band: None,
            },
        )?;
        Ok(Self {
            mesh,
            lattice,
            solid,
            embedded,
            distance,
        })
    }

    /// Where the body's surface vertices are when its nodes are at `x`.
    fn surface(&self, x: &[Vector3<f64>]) -> Vec<Vector3<f64>> {
        self.embedded
            .points
            .iter()
            .map(|point| self.lattice.position(point, x))
            .collect()
    }
}

/// What squeezing the two cylinders gave.
struct Squeezed {
    /// Deepest penetration the two contacts report (upper into lower, lower
    /// into upper), and how many points each found inside.
    reported: [(f64, usize); 2],
    /// The same from the two deformed surfaces themselves, at the vertices
    /// alone and at the vertices and the triangles' centres.
    at_vertices: [(f64, usize); 2],
    on_surface: [(f64, usize); 2],
    /// Where the deepest sample of the upper cylinder's surface is.
    deepest_at: Vector3<f64>,
}

/// Squeezes two cylinders with `rings` rings of surface vertices along
/// their length between two plates, with the contact distances read
/// smoothly or not, and with contact at the surfaces' vertices alone or
/// also at the centres of their triangles (`dense`).
fn squeeze(rings: usize, smooth: bool, dense: bool) -> Result<Squeezed, Box<dyn Error>> {
    let (lower, upper) = (
        Body::cylinder(RADIUS, rings)?,
        Body::cylinder(3.0 * RADIUS, rings)?,
    );
    let offset = lower.lattice.nodes().len();
    let points = |body: &Body, offset: usize| {
        if dense {
            ContactSurface::with_triangle_centres(
                &body.lattice,
                &body.embedded,
                body.mesh.triangles(),
                offset,
            )
            .0
        } else {
            ContactSurface::new(&body.lattice, &body.embedded, offset)
        }
    };
    let (lower_points, upper_points) = (points(&lower, 0), points(&upper, offset));
    let plate = SignedDistanceGrid::build(
        &tissue_shapes::box_surface(
            Vector3::new(-0.03, -0.01, -0.01),
            Vector3::new(0.06, 0.03, 0.01),
            [1, 1, 1],
        )?,
        &SdfSettings {
            spacing: 0.0025,
            padding: 0.01,
            narrow_band: None,
        },
    )?;
    let settings = ContactSettings::for_pressure(1.0e4, SPACING);
    let below = ObstacleContact {
        surface: &lower_points,
        obstacle: RigidObstacle {
            distance: &plate,
            rotation: Matrix3::identity(),
            translation: Vector3::new(0.0, 0.0, 0.5 * SQUEEZE),
        },
        settings,
    };
    let above = ObstacleContact {
        surface: &upper_points,
        obstacle: RigidObstacle {
            distance: &plate,
            rotation: Matrix3::from_diagonal(&Vector3::new(1.0, -1.0, -1.0)),
            translation: Vector3::new(0.0, LENGTH, 4.0 * RADIUS - 0.5 * SQUEEZE),
        },
        settings,
    };
    let down = BodyContact {
        surface: &upper_points,
        other: BodyObstacle {
            lattice: &lower.lattice,
            node_offset: 0,
            distance: &lower.distance,
        },
        settings,
    };
    let up = BodyContact {
        surface: &lower_points,
        other: BodyObstacle {
            lattice: &upper.lattice,
            node_offset: offset,
            distance: &upper.distance,
        },
        settings,
    };
    let (smooth_down, smooth_up) = (Smooth(down.clone()), Smooth(up.clone()));
    let mut x = lower.lattice.nodes().to_vec();
    x.extend_from_slice(upper.lattice.nodes());
    let held: Vec<Held> = x
        .iter()
        .map(|p| [p.x.abs() < 1e-9, (p.y - 0.5 * LENGTH).abs() < 1e-9, false])
        .collect();
    let loads = vec![Vector3::zeros(); x.len()];
    let mut system = System::new();
    system.add_body(&lower.solid, &[], None);
    system.add_body(&upper.solid, &[], None);
    system.add_term(&below);
    system.add_term(&above);
    if smooth {
        system.add_term(&smooth_down);
        system.add_term(&smooth_up);
    } else {
        system.add_term(&down);
        system.add_term(&up);
    }
    let report = minimise(
        &system,
        &mut x,
        &held,
        &loads,
        &NewtonOptions {
            force_tolerance: 1e-8,
            max_iterations: 120,
            linear_tolerance: 1e-10,
            max_linear_iterations: 20_000,
        },
    )?;
    if !report.converged {
        return Err(format!("the squeeze did not converge: {report:?}").into());
    }
    let (on_lower, on_upper) = if smooth {
        (smooth_down.load(&x)?, smooth_up.load(&x)?)
    } else {
        (down.load(&x)?, up.load(&x)?)
    };
    let lower_now = lower.surface(&x[..offset]);
    let upper_now = upper.surface(&x[offset..]);
    let lower_surface = DeformedSurface::new(&lower_now, lower.mesh.triangles())?;
    let upper_surface = DeformedSurface::new(&upper_now, upper.mesh.triangles())?;
    let upper_in_lower = lower_surface.overlap_of(&upper_now);
    let lower_in_upper = upper_surface.overlap_of(&lower_now);
    let upper_whole =
        lower_surface.overlap_of(&surface_samples(&upper_now, upper.mesh.triangles()));
    let lower_whole =
        upper_surface.overlap_of(&surface_samples(&lower_now, lower.mesh.triangles()));
    Ok(Squeezed {
        reported: [
            (on_lower.deepest, on_lower.touching),
            (on_upper.deepest, on_upper.touching),
        ],
        at_vertices: [
            (upper_in_lower.deepest, upper_in_lower.inside),
            (lower_in_upper.deepest, lower_in_upper.inside),
        ],
        on_surface: [
            (upper_whole.deepest, upper_whole.inside),
            (lower_whole.deepest, lower_whole.inside),
        ],
        deepest_at: upper_whole.at,
    })
}

#[test]
fn contact_at_the_vertices_alone_leaves_the_surface_between_them_unguarded() -> TestResult {
    // With vertices every 2.5 mm along the cylinders (one ring per cube),
    // the rings at the two ends lie on the other cylinder's flat end: on
    // it, not in it, so they carry no force. The contact reports a deepest
    // penetration of about a hundredth of a millimetre and finds 11 points;
    // the surfaces themselves have 15 vertices inside each other, and
    // between the end ring and the next the surface lies a quarter of a
    // millimetre inside the other cylinder.
    for smooth in [false, true] {
        let found = squeeze(4, smooth, false)?;
        for side in 0..2 {
            assert!(
                found.reported[side].0 < 2.0e-5,
                "contact reports {} m",
                found.reported[side].0
            );
            assert!(found.at_vertices[side].1 > found.reported[side].1);
            assert!(
                found.on_surface[side].0 > 2.0e-4,
                "the surfaces overlap by {} m",
                found.on_surface[side].0
            );
        }
        // The deepest sample is beside an end, between the last two rings.
        let from_end = found.deepest_at.y.min(LENGTH - found.deepest_at.y);
        assert!(
            from_end > 0.0 && from_end < SPACING,
            "{:?}",
            found.deepest_at
        );
        println!(
            "vertices alone (smooth distance: {smooth}): contact reports {:.4} mm at {} points; \
             {} vertices are inside; the surface is {:.4} mm inside between vertices",
            found.reported[0].0 * 1e3,
            found.reported[0].1,
            found.at_vertices[0].1,
            found.on_surface[0].0 * 1e3
        );
    }
    Ok(())
}

#[test]
fn contact_at_the_triangle_centres_too_keeps_the_whole_surface_out() -> TestResult {
    // The same cylinders with a contact point at the centre of every
    // triangle as well: the surfaces, sampled at vertices and centres, are
    // nowhere more than a hundredth of a cube inside each other, and what
    // the contact reports is what the surfaces show, within 5 µm.
    for smooth in [false, true] {
        let found = squeeze(4, smooth, true)?;
        for side in 0..2 {
            assert!(
                found.on_surface[side].0 < 0.01 * SPACING,
                "the surfaces overlap by {} m",
                found.on_surface[side].0
            );
            assert!(
                (found.on_surface[side].0 - found.reported[side].0).abs() < 5.0e-6,
                "contact reports {} m, the surfaces show {} m",
                found.reported[side].0,
                found.on_surface[side].0
            );
        }
        println!(
            "with triangle centres (smooth distance: {smooth}): contact reports {:.4} mm at {} \
             points; the surface is at most {:.4} mm inside",
            found.reported[0].0 * 1e3,
            found.reported[0].1,
            found.on_surface[0].0 * 1e3
        );
    }
    Ok(())
}

#[test]
fn the_independent_measure_gives_the_depth_inside_a_ball() -> TestResult {
    // A ball of radius 10 mm: a point 3 mm from its centre is 7 mm inside
    // (to the accuracy of the ball's triangles), one outside is not inside
    // at all, and the samples of a surface are its vertices and its
    // triangles' centres.
    let ball = tissue_shapes::sphere(RADIUS, 48, 96)?;
    let surface = DeformedSurface::new(ball.vertices(), ball.triangles())?;
    let inside = surface.depth(&Vector3::new(0.003, 0.0, 0.0));
    assert!((inside - 0.007).abs() < 2.0e-5, "depth {inside} m");
    assert_eq!(surface.depth(&Vector3::new(0.0, 0.0105, 0.0)), 0.0);
    let samples = surface_samples(ball.vertices(), ball.triangles());
    assert_eq!(
        samples.len(),
        ball.vertices().len() + ball.triangles().len()
    );
    let found = surface.overlap_of(&[
        Vector3::new(0.0, 0.0, 0.009),
        Vector3::new(0.0, 0.02, 0.0),
        Vector3::new(0.004, 0.0, 0.0),
    ]);
    assert_eq!((found.inside, found.tested), (2, 3));
    assert!((found.deepest - 0.006).abs() < 2.0e-5);
    assert!((found.at - Vector3::new(0.004, 0.0, 0.0)).norm() < 1e-12);
    Ok(())
}
