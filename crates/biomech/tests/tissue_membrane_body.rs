//! A membrane on nodes of its own round a body (tissue round 18,
//! `biomech::tissue::membrane_body`): a sleeve built stretched round its
//! hoop presses on a cylinder of rubber as Laplace's law says, and slides
//! along it when the interface is frictionless (tied normal, or contact that
//! may lift off) where a bonded one holds it.
//!
//! The scene: a stiff cylinder of rubber (shear modulus 1 MPa) 10 mm in radius and 60 mm long along z,
//! bound at both ends to a fixed link; round its middle 40 mm a sleeve of 24
//! nodes a ring at 5 mm steps, laid on the cylinder's surface vertices, its
//! fibres round the hoop, built stretched by 0.5 % round it; the sleeve's
//! lowest ring bound to the same link, its other end free.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;
use std::f64::consts::PI;

use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::tissue::attached::Attachment;
use biomech::tissue::contact::ContactSettings;
use biomech::tissue::coupled::{
    points_away_from_nodes, CoupledTissue, CouplingSettings, TissueBody, TouchSurface,
};
use biomech::tissue::embedded_sheet::{EmbeddedSheetLaw, ALONG};
use biomech::tissue::interface::{InterfaceLaw, Tangential};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::membrane_body::{self, FreeTriangle};
use biomech::tissue::solid::{Material, NewtonOptions};
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

const RADIUS: f64 = 0.010;
const LENGTH: f64 = 0.060;
const SPACING: f64 = 0.0025;
/// Vertices round the cylinder's surface; the sleeve takes every other one.
const SEGMENTS: usize = 48;
const RING: usize = SEGMENTS / 2;
/// The sleeve's rings: from 10 to 50 mm, every 5 mm.
const LOWEST: f64 = 0.010;
const STEP: f64 = 0.005;
const RINGS: usize = 9;
const PRESTRETCH: f64 = 1.005;

fn law() -> EmbeddedSheetLaw {
    // The brachial fascia's constants (R14g table 3.2): 0.60 mm, C₁ 0.30
    // MPa, fibres 80 MPa.
    EmbeddedSheetLaw {
        thickness: 6.0e-4,
        matrix_c1: 3.0e5,
        fibre_modulus: 8.0e7,
    }
}

fn skeleton() -> Result<Multibody, Box<dyn Error>> {
    Ok(Multibody::new(
        &[LinkSpec {
            name: "ground".into(),
            parent: None,
            joint: Joint::Fixed,
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: 1.0,
            com: Vector3::zeros(),
            inertia_about_com: Matrix3::identity() * 0.01,
        }],
        Vector3::zeros(),
    )?)
}

fn settings() -> CouplingSettings {
    let penalty = ContactSettings::for_pressure(2.0e5, SPACING).stiffness;
    CouplingSettings {
        newton: NewtonOptions {
            force_tolerance: 1e-6,
            max_iterations: 200,
            linear_tolerance: 1e-10,
            max_linear_iterations: 20_000,
        },
        obstacle_stiffness: penalty,
        body_stiffness: penalty,
        tie_stiffness: penalty,
        max_halvings: 4,
    }
}

/// The cylinder, bound at both ends.
fn cylinder() -> Result<TissueBody, Box<dyn Error>> {
    let heights = tissue_shapes::evenly(0.0, LENGTH, (LENGTH / SPACING).round() as usize);
    let mesh = tissue_shapes::revolved(&heights, |_| RADIUS, SEGMENTS)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(SPACING))?;
    let solid = lattice.solid(
        vec![Material {
            // Stiff, so that the sleeve keeps most of its stretch.
            shear_modulus: 1.0e6,
            bulk_modulus: 1.0e8,
            fibre_law: None,
        }],
        |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        },
    )?;
    let surface = lattice.embed_surface(&mesh)?;
    let (low, high) = lattice
        .nodes()
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.z), b.max(p.z)));
    let attachments: Vec<Attachment> = lattice
        .nodes()
        .iter()
        .enumerate()
        .filter(|(_, p)| (p.z - low).abs() < 1e-9 || (p.z - high).abs() < 1e-9)
        .map(|(node, p)| Attachment {
            node,
            link: 0,
            location: *p,
        })
        .collect();
    let active = points_away_from_nodes(&lattice, &surface, attachments.iter().map(|a| a.node), 0);
    let distance = SignedDistanceGrid::build(
        &mesh,
        &SdfSettings {
            spacing: 0.001,
            padding: 2.0 * SPACING,
            narrow_band: None,
        },
    )?;
    let start = lattice.nodes().to_vec();
    Ok(TissueBody {
        solid,
        attachments,
        touch: Some(TouchSurface {
            lattice,
            surface,
            active,
            triangles: mesh.triangles().to_vec(),
            distance: Some(distance),
        }),
        start,
    })
}

fn node(ring: usize, around: usize) -> usize {
    ring * RING + around % RING
}

fn hoop(point: &Vector3<f64>) -> Vector3<f64> {
    Vector3::new(-point.y, point.x, 0.0).normalize()
}

/// The tissue, the sleeve's index among its bodies, and the sleeve's nodes
/// as built.
type Scene = (CoupledTissue, usize, Vec<Vector3<f64>>);

/// The tissue with the sleeve on it, its interface of law `law`.
fn scene(law: InterfaceLaw) -> Result<Scene, Box<dyn Error>> {
    let mut tissue = CoupledTissue::new(vec![cylinder()?], Vec::new(), &[], &[], settings())?;
    let mut built = Vec::new();
    for ring in 0..RINGS {
        for around in 0..RING {
            let angle = 2.0 * PI * around as f64 / RING as f64;
            built.push(Vector3::new(
                RADIUS * angle.cos(),
                RADIUS * angle.sin(),
                LOWEST + STEP * ring as f64,
            ));
        }
    }
    let mut corners = Vec::new();
    for ring in 0..RINGS - 1 {
        for around in 0..RING {
            let (a, b) = (node(ring, around), node(ring, around + 1));
            let (c, d) = (node(ring + 1, around + 1), node(ring + 1, around));
            corners.push([a, b, c]);
            corners.push([a, c, d]);
        }
    }
    let triangles: Vec<FreeTriangle> = corners
        .iter()
        .map(|&nodes| {
            let centre = (built[nodes[0]] + built[nodes[1]] + built[nodes[2]]) / 3.0;
            FreeTriangle {
                nodes,
                fibre: hoop(&centre),
                families: ALONG,
                prestretch: Some((hoop(&centre), PRESTRETCH)),
            }
        })
        .collect();
    let (sheet, dropped) = membrane_body::free_sheet(&built, &triangles, self::law());
    assert_eq!(dropped, 0);
    let attachments = (0..RING)
        .map(|around| Attachment {
            node: node(0, around),
            link: 0,
            location: built[node(0, around)],
        })
        .collect();
    let body = membrane_body::body(built.clone(), attachments)?;
    let sleeve = tissue.add_membrane(body, vec![sheet], 0)?;
    let areas = membrane_body::node_areas(&built, &corners);
    let nodes: Vec<(usize, f64)> = areas.iter().copied().enumerate().collect();
    let paired = tissue.add_slide(sleeve, 0, &nodes, law, 0.5 * SPACING)?;
    assert_eq!(
        paired,
        built.len(),
        "every sleeve node lies on the cylinder"
    );
    Ok((tissue, sleeve, built))
}

#[test]
fn a_prestretched_sleeve_presses_by_laplace_and_slides_where_frictionless() -> TestResult {
    let skeleton = skeleton()?;
    let q = DVector::zeros(0);
    let mut moved = Vec::new();
    let mut slips = Vec::new();
    let mut predicted = 0.0;
    let mut laplace = 0.0;
    for law in [
        InterfaceLaw::Sliding(Tangential::Free),
        InterfaceLaw::Touching,
        InterfaceLaw::Bonded,
    ] {
        let (mut tissue, sleeve, built) = scene(law)?;
        assert_eq!(tissue.membrane_count(), 1);
        tissue.hold(&skeleton, &q, &[vec![0.0], Vec::new()])?;
        let now = tissue.positions(sleeve).to_vec();
        // How far the free end has moved along the cylinder.
        let top = node(RINGS - 1, 0)..node(RINGS - 1, 0) + RING;
        let axial: f64 = top
            .clone()
            .map(|n| (now[n].z - built[n].z).abs())
            .sum::<f64>()
            / RING as f64;
        moved.push(axial);
        // How far the free end has slipped over the cylinder's surface.
        let tractions = tissue.slide_tractions()?;
        assert_eq!(tractions.len(), 1);
        let (_, _, points) = &tractions[0];
        let top_level = LOWEST + STEP * (RINGS - 1) as f64;
        let top_slips: Vec<f64> = points
            .iter()
            .filter(|p| (p.on_a.z - top_level).abs() < 0.25 * STEP)
            .map(|p| p.slip.norm())
            .collect();
        assert_eq!(top_slips.len(), RING);
        slips.push(top_slips.iter().sum::<f64>() / RING as f64);
        if law == InterfaceLaw::Bonded {
            continue;
        }
        // Laplace on the middle ring: each node's pressure, force over its
        // reference area, against the hoop force of the law at the ring's
        // stretch now, `F = ∂W/∂λ₁` per unit reference width at λ₂ ≈ 1,
        // turned by the polygon's corners onto the nodes: p = F λ / r.
        let middle = RINGS / 2;
        let ring_nodes = node(middle, 0)..node(middle, 0) + RING;
        let radius: f64 = ring_nodes
            .clone()
            .map(|n| Vector3::new(now[n].x, now[n].y, 0.0).norm())
            .sum::<f64>()
            / RING as f64;
        let stretch = PRESTRETCH * radius / RADIUS;
        let sheet = self::law();
        let force = sheet.thickness
            * (sheet.matrix_c1 * (2.0 * stretch - 2.0 / stretch.powi(3))
                + sheet.fibre_modulus * (stretch - 1.0));
        let expected = force * stretch / radius;
        // The plane-stress matrix held at that hoop stretch and free along
        // the cylinder shortens to λ₂ = λ₁^(-1/2) (∂W/∂λ₂ = 0): over the
        // sleeve's 40 mm the free end would move this far, less whatever
        // the cylinder's own surface moves.
        predicted = (1.0 - stretch.powf(-0.5)) * STEP * (RINGS - 1) as f64;
        let pressures: Vec<f64> = points
            .iter()
            .filter(|p| (p.on_a.z - (LOWEST + STEP * middle as f64)).abs() < 0.25 * STEP)
            .map(|p| p.pressure)
            .collect();
        assert_eq!(pressures.len(), RING);
        let mean = pressures.iter().sum::<f64>() / pressures.len() as f64;
        println!(
            "middle ring: radius {:.4} mm, hoop stretch {stretch:.5}, pressure {mean:.0} Pa against Laplace's {expected:.0} Pa",
            radius * 1e3
        );
        laplace = expected;
        // The mark is the ring's discretisation error, not this run's
        // result: the 24 nodes make a polygon whose sides lie inside the
        // circle through its nodes by `1 − cos(π/N)` of the radius
        // (0.86 % for N = 24; `biomech::tissue::membrane::ring_vertex_imbalance`
        // gives the polygon's `T = p r cos(π/N)`), and the cylinder's 48
        // facets lie inside its circle by `1 − cos(π/48)` (0.21 %). Where on
        // that faceting a node's pressure is read is not fixed, so the
        // reading may differ from the circle's `F λ / r` by up to the sum.
        let faceting = (1.0 - (PI / RING as f64).cos()) + (1.0 - (PI / SEGMENTS as f64).cos());
        assert!(
            (mean / expected - 1.0).abs() < faceting,
            "pressure {mean} against {expected} (faceting {faceting})"
        );
        // Frictionless: no shear on the cylinder anywhere.
        assert!(points.iter().all(|p| p.shear.norm() < 1e-9));
    }
    println!(
        "free end: moved {:.4} mm frictionless, {:.4} mm touching, {:.4} mm bonded; slipped over the cylinder {:.4}, {:.4} and {:.6} mm; the plane-stress shortening {:.4} mm",
        moved[0] * 1e3,
        moved[1] * 1e3,
        moved[2] * 1e3,
        slips[0] * 1e3,
        slips[1] * 1e3,
        slips[2] * 1e3,
        predicted * 1e3
    );
    // Each mark below comes from the mechanics, not from this run:
    // - Frictionless: built stretched round the hoop, the sleeve's matrix
    //   shortens it along the cylinder by the plane-stress shortening
    //   `predicted` while the squeezed rubber's surface moves the other way
    //   (it bulges), so the sleeve slips over the surface by at least that.
    // - Touching: on a convex body that every node presses, frictionless
    //   contact and the tied normal are the same equations, so the slips
    //   agree to the solves' tolerance (a millionth of the slip).
    // - Bonded: the bond's only give is its penalty, so a bonded point slips
    //   by at most its traction over the penalty; the traction is at most
    //   the hoop pressure (the matrix's axial pull is a few hundredths of
    //   the hoop's), so the slip is at most `p / k`.
    // (Tissue round 18 first set, before the first run, "the free end moves
    // five times as far frictionless as bonded"; it failed at 4.6, because
    // a bonded sleeve moves with the rubber's own surface. These marks
    // replace it, each derived as above.)
    assert!(slips[0] > predicted, "{slips:?} against {predicted}");
    assert!((slips[1] / slips[0] - 1.0).abs() < 1e-6, "{slips:?}");
    let bond_give = laplace / settings().body_stiffness;
    assert!(slips[2] < bond_give, "{slips:?} against p / k {bond_give}");
    Ok(())
}

/// Soft-tissue round ST9: a layer body's slides on itself are removed and
/// paired again in the present shape (the skin sleeve's membranous layer,
/// bonded through the arm's first balance and then let slide,
/// `biomech_arm::tissue_soft::release_membranous`). Two coincident sheets
/// of the sleeve's nodes on one layer body: the bond, then the searched tie
/// with its guard, each paired node for node; removing them changes the
/// stored energy by nothing in the shape they were paired in; a body that
/// is not a layer body is refused.
#[test]
fn a_layer_bodys_slides_are_removed_and_paired_again() -> TestResult {
    use biomech::tissue::coupled::LayerGuard;
    let mut tissue = CoupledTissue::new(vec![cylinder()?], Vec::new(), &[], &[], settings())?;
    let mut sheet = Vec::new();
    for ring in 0..RINGS {
        for around in 0..RING {
            let angle = 2.0 * PI * around as f64 / RING as f64;
            sheet.push(Vector3::new(
                RADIUS * angle.cos(),
                RADIUS * angle.sin(),
                LOWEST + STEP * ring as f64,
            ));
        }
    }
    let count = sheet.len();
    let mut corners = Vec::new();
    for ring in 0..RINGS - 1 {
        for around in 0..RING {
            let (a, b) = (node(ring, around), node(ring, around + 1));
            let (c, d) = (node(ring + 1, around + 1), node(ring + 1, around));
            corners.push([a, b, c]);
            corners.push([a, c, d]);
        }
    }
    let nodes: Vec<Vector3<f64>> = sheet.iter().chain(&sheet).copied().collect();
    let body = membrane_body::body(nodes, Vec::new())?;
    let layer = tissue.add_layer_body(body, Vec::new(), 0, &[])?;
    let areas = membrane_body::node_areas(&sheet, &corners);
    // The upper sheet's nodes (count + v) on the lower sheet's triangles,
    // and the lower's nodes against the upper's triangles turned down.
    let upper: Vec<(usize, f64)> = (0..count).map(|v| (count + v, areas[v])).collect();
    let lower: Vec<(usize, f64)> = (0..count).map(|v| (v, areas[v])).collect();
    let turned: Vec<[usize; 3]> = corners
        .iter()
        .map(|t| [t[0], t[2], t[1]].map(|v| count + v))
        .collect();
    let before = tissue.augmentation_energy();
    let bonded =
        tissue.add_layer_slide(layer, &upper, &corners, InterfaceLaw::Bonded, 0.5 * STEP)?;
    assert_eq!(bonded, count);
    assert_eq!(tissue.remove_layer_slides(layer)?, 1);
    let paired = tissue.add_searched_layer_slide(
        layer,
        &upper,
        &corners,
        InterfaceLaw::Sliding(Tangential::loose_tissue()),
        true,
        Some(LayerGuard {
            lower: &lower,
            upper: &turned,
            depth: 50e-6,
        }),
    )?;
    assert_eq!(paired, (count, count));
    assert_eq!(tissue.slide_health()?.len(), 2);
    assert_eq!(tissue.remove_layer_slides(layer)?, 2);
    assert!(tissue.slide_health()?.is_empty());
    assert!((tissue.augmentation_energy() - before).abs() < 1e-15);
    assert!(
        tissue.remove_layer_slides(0).is_err(),
        "the cylinder is no layer body"
    );
    Ok(())
}
