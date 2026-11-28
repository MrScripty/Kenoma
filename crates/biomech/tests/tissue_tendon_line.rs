//! A muscle body whose tendon runs on as a line (lane T, stage F0;
//! `biomech::tissue::tendon_line`): action equals reaction, the joint force
//! is minus the slope of the stored energy, and the tension is the tendon
//! curve at the line's length.
//!
//! The scene: a fixed upper bone and a forearm on a hinge about z at the
//! origin, hanging down along −y when straight. A block of muscle 12 mm
//! square, fibres along y, lies 30 mm in front of the bones from 0.20 m up to
//! 0.08 m above the hinge, bound only at its top to the upper bone. Its lower
//! end is cut square and its tendon runs on as a line: straight to a point
//! fixed to the forearm 40 mm below the hinge and 30 mm in front, and from
//! there to an insertion 100 mm below the hinge. It crosses the hinge in
//! front, so pulling it flexes the forearm.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::path::{MusclePath, PathPoint};
use biomech::tissue::attached::Attachment;
use biomech::tissue::contact::ContactSettings;
use biomech::tissue::coupled::{CoupledTissue, CouplingSettings, TissueBody, TissueLoad};
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::solid::{Material, NewtonOptions};
use biomech::tissue::tendon_line::{TendonLaw, TendonLine};
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

const PEAK_STRESS: f64 = 3.0e5;
const SPACING: f64 = 0.006;
const SIDE: f64 = 0.012;
const FORWARD: f64 = 0.03;
const TOP: f64 = 0.20;
/// A whole number of cubes below the top.
const BOTTOM: f64 = 0.08;
/// The tendon's first point beyond the body and its insertion, on the
/// forearm (whose frame is the world's when the arm is straight).
const THROUGH: [f64; 3] = [FORWARD, -0.04, 0.0];
const INSERTION: [f64; 3] = [0.02, -0.10, 0.0];
/// Strain of the tendon in the straight arm: a little, so that the resting
/// block is held taut between its origin and the tendon.
const RESTING_STRAIN: f64 = 0.005;
const RESTING: f64 = 0.05;

fn pose(angle: f64) -> DVector<f64> {
    DVector::from_element(1, angle)
}

fn hinge() -> Result<Multibody, Box<dyn Error>> {
    let link = |name: &str, parent, joint| LinkSpec {
        name: name.into(),
        parent,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass: 1.5,
        com: Vector3::new(0.0, -0.15, 0.0),
        inertia_about_com: Matrix3::identity() * 0.005,
    };
    Ok(Multibody::new(
        &[
            link("upper", None, Joint::Fixed),
            link("fore", Some(0), Joint::Revolute { axis: Vector3::z() }),
        ],
        Vector3::zeros(),
    )?)
}

fn muscle() -> Material {
    Material {
        shear_modulus: 3.0e3,
        bulk_modulus: 1.0e8,
        fibre_law: Some(Box::new(MuscleFibre {
            peak_stress: PEAK_STRESS,
            reference_norm_length: 0.95,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        })),
    }
}

/// Stiff tissue without fibres for the block's two end layers, standing in
/// for tendon: it spreads the pull over the cross-section.
fn cap() -> Material {
    Material {
        shear_modulus: 5.0e6,
        bulk_modulus: 5.0e8,
        fibre_law: None,
    }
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
        tie_stiffness: 10.0 * penalty,
        max_halvings: 4,
    }
}

/// The block, its lattice, and its tendon line.
fn scene() -> Result<(CoupledTissue, TendonLine), Box<dyn Error>> {
    let min = Vector3::new(FORWARD - SIDE / 2.0, BOTTOM, -SIDE / 2.0);
    let size = Vector3::new(SIDE, TOP - BOTTOM, SIDE);
    let divisions = [0, 1, 2].map(|axis| (size[axis] / SPACING - 1e-9).ceil() as usize * 2);
    let mesh = tissue_shapes::box_surface(min, size, divisions)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(SPACING))?;
    let last_layer = lattice.cells_per_axis()[1] - 1;
    let solid = lattice.solid(vec![muscle(), cap()], |cell| {
        let layer = lattice.cells()[cell].index[1];
        CellTissue {
            material: usize::from(layer == 0 || layer == last_layer),
            fibre: Vector3::y(),
            activation_group: 0,
        }
    })?;
    let surface = lattice.embed_surface(&mesh)?;
    // Bound at the top, along the line of nodes on the block's axis
    // parallel to the hinge (no bending moment in the plane of motion).
    let attachments: Vec<Attachment> = lattice
        .nodes()
        .iter()
        .enumerate()
        .filter(|(_, p)| (p.x - FORWARD).abs() < 1e-9 && (p.y - TOP).abs() < 1e-9)
        .map(|(node, p)| Attachment {
            node,
            link: 0,
            location: *p,
        })
        .collect();
    // The cut end: the bottom face's vertices, each by the area it stands
    // for.
    let bottom: Vec<usize> = (0..mesh.vertices().len())
        .filter(|&v| (mesh.vertices()[v].y - BOTTOM).abs() < 1e-9)
        .collect();
    let area: f64 = bottom.iter().map(|&v| surface.areas[v]).sum();
    let end = bottom
        .iter()
        .map(|&v| (surface.points[v], surface.areas[v] / area))
        .collect();
    let path = MusclePath::new(vec![
        PathPoint {
            link: 1,
            location: Vector3::from(THROUGH),
        },
        PathPoint {
            link: 1,
            location: Vector3::from(INSERTION),
        },
    ])?;
    let rest = (Vector3::new(FORWARD, BOTTOM, 0.0) - Vector3::from(THROUGH)).norm()
        + (Vector3::from(THROUGH) - Vector3::from(INSERTION)).norm();
    let line = TendonLine {
        body: 0,
        end,
        path,
        law: TendonLaw {
            peak_force: PEAK_STRESS * SIDE * SIDE,
            slack_length: rest / (1.0 + RESTING_STRAIN),
            strain_at_peak_force: 0.04,
        },
    };
    let start = lattice.nodes().to_vec();
    let body = TissueBody {
        solid,
        attachments,
        touch: None,
        start,
    };
    let mut tissue = CoupledTissue::new(vec![body], Vec::new(), &[], &[], settings())?;
    tissue.add_tendon_line(line.clone(), &lattice)?;
    Ok((tissue, line))
}

/// Total force and moment about the world origin of what the tissue does
/// to the skeleton, from the spatial forces on its links.
fn resultant(
    skeleton: &Multibody,
    q: &DVector<f64>,
    load: &TissueLoad,
) -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
    let kinematics = skeleton.kinematics(q)?;
    let (mut force, mut moment) = (Vector3::zeros(), Vector3::zeros());
    for (link, spatial) in load.link_forces.iter().enumerate() {
        let rotation = kinematics.rotation(link)?;
        let (m, f) = (
            rotation * Vector3::new(spatial[0], spatial[1], spatial[2]),
            rotation * Vector3::new(spatial[3], spatial[4], spatial[5]),
        );
        force += f;
        moment += m + kinematics.origin(link)?.cross(&f);
    }
    Ok((force, moment))
}

/// Brings the tissue from straight and resting to `angle` and `activation`
/// in small balances.
fn approach(
    tissue: &mut CoupledTissue,
    skeleton: &Multibody,
    angle: f64,
    activation: f64,
) -> Result<TissueLoad, Box<dyn Error>> {
    let steps = 10;
    let mut load = None;
    for step in 1..=steps {
        let share = step as f64 / steps as f64;
        load = Some(tissue.hold(
            skeleton,
            &pose(angle * share),
            &[vec![RESTING + (activation - RESTING) * share]],
        )?);
    }
    load.ok_or_else(|| "no balance was found".into())
}

#[test]
fn the_tendon_pulls_the_skeleton_with_what_the_body_pulls_it_and_the_whole_balances() -> TestResult
{
    // Action and reaction: the tissue is massless, so its pull on the upper
    // bone (the body's origin) and the tendon's on the forearm (its first
    // point and its insertion) add to nothing, force and moment. The
    // tendon's tension is the line model's curve at the line's length, the
    // length is the straight piece from the end plus the path beyond, and
    // the joint force is the tendon's moment about the hinge.
    let skeleton = hinge()?;
    for (angle, activation) in [(0.0, 0.3), (0.5, 0.8)] {
        let (mut tissue, line) = scene()?;
        let q = pose(angle);
        let load = approach(&mut tissue, &skeleton, angle, activation)?;
        let state = load.bodies[0].tendons[0];
        let pull = load.bodies[0].attachments[0].force.norm();
        assert!(state.tension > 1.0, "tension {} N", state.tension);
        let (force, moment) = resultant(&skeleton, &q, &load)?;
        // The free nodes balance to the search's 1e-6 N each.
        assert!(
            force.norm() < 1e-4 && moment.norm() < 1e-4,
            "angle {angle}: net force {force:?} N, net moment {moment:?} N·m"
        );
        assert!(
            (pull - state.tension).abs() < 1e-3 * state.tension,
            "the origin carries {pull} N, the tendon {} N",
            state.tension
        );
        let kinematics = skeleton.kinematics(&q)?;
        let through = kinematics.point(1, &Vector3::from(THROUGH))?;
        let insertion = kinematics.point(1, &Vector3::from(INSERTION))?;
        let length = (state.end - through).norm() + (through - insertion).norm();
        assert!(
            (state.length - length).abs() < 1e-12,
            "{} against {length}",
            state.length
        );
        assert!((state.tension - line.law.tension(length).0).abs() < 1e-9 * state.tension);
        // The joint force is the moment about the hinge of the tendon's pull
        // on the forearm: towards the end at its first point.
        let toward_end = (state.end - through).normalize() * state.tension;
        let expected = through.cross(&toward_end).z;
        assert!(
            (load.joint_forces[0] - expected).abs() < 1e-9 * expected.abs().max(1e-3),
            "joint force {} against {expected}",
            load.joint_forces[0]
        );
        println!(
            "angle {angle:.2} rad, activation {activation}: tension {:.3} N, origin {pull:.3} N, \
             joint force {:.4} N·m; net force {:.1e} N, net moment {:.1e} N·m",
            state.tension,
            load.joint_forces[0],
            force.norm(),
            moment.norm()
        );
    }
    Ok(())
}

#[test]
fn with_a_tendon_line_the_joint_force_is_minus_the_slope_of_the_stored_energy() -> TestResult {
    // Virtual work with the fibres held still: turning the hinge by ±δ and
    // letting the body find its balance again changes the stored energy
    // (the body's and the tendon's) by minus the joint force times the turn.
    let skeleton = hinge()?;
    let turn = 1e-4;
    for (angle, activation) in [(0.0, 0.3), (0.5, 0.8)] {
        let (mut tissue, _) = scene()?;
        approach(&mut tissue, &skeleton, angle, activation)?;
        let activations = [vec![activation]];
        let load = tissue.hold(&skeleton, &pose(angle), &activations)?;
        let above = tissue.hold(&skeleton, &pose(angle + turn), &activations)?;
        let below = tissue.hold(&skeleton, &pose(angle - turn), &activations)?;
        let slope = (above.energy - below.energy) / (2.0 * turn);
        let force = load.joint_forces[0];
        assert!(force.abs() > 0.05, "joint force {force} N·m");
        assert!(
            (force + slope).abs() < 1e-5 * force.abs(),
            "angle {angle}: joint force {force} N·m, energy slope {slope} J/rad"
        );
        println!(
            "angle {angle:.2} rad: joint force {force:.6} N·m, minus energy slope {:.6}",
            -slope
        );
    }
    Ok(())
}
