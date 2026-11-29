//! Tissue attached to a skeleton: the joint torque it transmits, compared
//! with the one-dimensional muscle model on the same geometry.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::muscle::unit::MuscleParameters;
use biomech::path::{MusclePath, PathPoint};
use biomech::tissue::attached::{AttachedSolid, Attachment};
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::solid::{Material, Solid};
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

const PEAK_STRESS: f64 = 3.0e5;
const SHEAR: f64 = 3.0e3;
/// Fibre length in the block's reference shape, as a fraction of optimal
/// length. Below 1 the fibres work on the rising side of the force–length
/// curve throughout the test, where a uniform contraction is stable.
const REFERENCE_NORM_LENGTH: f64 = 0.85;

/// An upper arm fixed in space and a forearm on a hinge about z at the origin.
fn hinge() -> Result<Multibody, Box<dyn Error>> {
    let link = |name: &str, parent, joint| LinkSpec {
        name: name.into(),
        parent,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass: 1.0,
        com: Vector3::new(0.0, -0.1, 0.0),
        inertia_about_com: Matrix3::identity() * 0.01,
    };
    Ok(Multibody::new(
        &[
            link("upper", None, Joint::Fixed),
            link("fore", Some(0), Joint::Revolute { axis: Vector3::z() }),
        ],
        Vector3::zeros(),
    )?)
}

fn muscle_tissue() -> Material {
    Material {
        shear_modulus: SHEAR,
        bulk_modulus: 1.0e8,
        fibre_law: Some(Box::new(MuscleFibre {
            peak_stress: PEAK_STRESS,
            reference_norm_length: REFERENCE_NORM_LENGTH,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        })),
    }
}

#[test]
fn a_block_of_muscle_across_a_hinge_gives_the_torque_of_the_line_muscle() -> TestResult {
    // Geometry at elbow angle 60°: the muscle runs straight from an origin
    // 0.20 m up the upper arm to an insertion 0.04 m along the forearm, both
    // offset 0.03 m in front of the bones. The block is built along that line.
    let skeleton = hinge()?;
    let reference_angle = 60.0_f64.to_radians();
    let origin_local = Vector3::new(0.03, 0.20, 0.0);
    let insertion_local = Vector3::new(0.03, -0.04, 0.0);
    let pose = |angle: f64| DVector::from_element(1, angle);
    let kinematics = skeleton.kinematics(&pose(reference_angle))?;
    let origin = kinematics.point(0, &origin_local)?;
    let insertion = kinematics.point(1, &insertion_local)?;
    let length = (insertion - origin).norm();
    let along = (insertion - origin) / length;

    // Block axes: z' along the muscle, x' in the plane of motion, y' = world z.
    let side = 0.012;
    let across = Vector3::z().cross(&along).normalize();
    let frame = Matrix3::from_columns(&[across, Vector3::z(), along]);
    let divisions = [2, 2, 12];
    let local = Solid::block(
        Vector3::new(-side / 2.0, -side / 2.0, 0.0),
        Vector3::new(side, side, length),
        divisions,
        muscle_tissue(),
        Vector3::z(),
    )?;
    let world_nodes: Vec<Vector3<f64>> = local
        .reference()
        .iter()
        .map(|p| origin + frame * p)
        .collect();

    // The first and last layers of bricks are stiff, fibre-free caps standing
    // in for tendon: they spread the pull of the attachment over the whole
    // cross-section, as a real muscle's tendon does. Bricks are numbered
    // layer by layer, four to a layer.
    let bricks_per_layer = divisions[0] * divisions[1];
    let layers = divisions[2];
    let elements = local
        .elements()
        .iter()
        .enumerate()
        .map(|(index, element)| {
            let layer = index / bricks_per_layer;
            let mut placed = element.clone();
            placed.fibre = along;
            placed.material = usize::from(layer == 0 || layer == layers - 1);
            placed
        })
        .collect();
    let cap = Material {
        shear_modulus: 5.0e6,
        bulk_modulus: 5.0e8,
        fibre_law: None,
    };
    let solid = Solid::new(world_nodes.clone(), elements, vec![muscle_tissue(), cap])?;

    // Bind each end of the block to its bone along one line of nodes parallel
    // to the hinge axis. A line cannot transmit a bending moment in the plane
    // of motion, so the block stays straight between its attachments as the
    // elbow turns, like the line muscle it is compared with.
    let nodes_per_layer = (divisions[0] + 1) * (divisions[1] + 1);
    let to_upper = kinematics.rotation(0)?.transpose();
    let to_fore = kinematics.rotation(1)?.transpose();
    let mut attachments = Vec::new();
    for node in (0..nodes_per_layer).filter(|node| node % (divisions[0] + 1) == 1) {
        attachments.push(Attachment {
            node,
            link: 0,
            location: to_upper * (world_nodes[node] - kinematics.origin(0)?),
        });
        let last = layers * nodes_per_layer + node;
        attachments.push(Attachment {
            node: last,
            link: 1,
            location: to_fore * (world_nodes[last] - kinematics.origin(1)?),
        });
    }
    let mut tissue = AttachedSolid::new(solid, attachments, world_nodes)?;

    // The one-dimensional muscle on the same line: the two caps are a rigid
    // tendon, the ten layers between them are the fibres.
    let area = side * side;
    let slack = length * 2.0 / layers as f64;
    let belly = length - slack;
    let line = MuscleParameters::new(
        PEAK_STRESS * area,
        belly / REFERENCE_NORM_LENGTH,
        slack,
        0.0,
    );
    let path = MusclePath::new(vec![
        PathPoint {
            link: 0,
            location: origin_local,
        },
        PathPoint {
            link: 1,
            location: insertion_local,
        },
    ])?;

    let mut worst: f64 = 0.0;
    for degrees in [60.0_f64, 75.0, 90.0, 105.0] {
        for activation in [0.3, 1.0] {
            let q = pose(degrees.to_radians());
            let load = tissue.load(&skeleton, &q, &[activation])?;
            let state = path.state(&skeleton, &q)?;
            let stretch = (state.length - slack) / belly;
            let hill = line.rigid_tendon(state.length, 0.0, activation)?;
            // The ground substance adds μ(λ − λ⁻²) × area to the line tension.
            let tension = hill.tendon_force + area * SHEAR * (stretch - stretch.powi(-2));
            let expected = state.moment_arms[0] * tension;
            let difference = (load.joint_forces[0] - expected).abs() / expected.abs();
            worst = worst.max(difference);
            // A few per cent is expected: as the belly shortens it bulges and
            // its outer fibres curve, which a straight line muscle cannot do.
            assert!(
                difference < 0.05,
                "{degrees}°, activation {activation}: tissue {} N·m, line model {expected} N·m",
                load.joint_forces[0]
            );
            assert!((load.volume_ratio_range.0 - 1.0).abs() < 0.01);
            assert!((load.volume_ratio_range.1 - 1.0).abs() < 0.01);
        }
    }
    println!(
        "largest torque difference from the line model: {:.2} %",
        100.0 * worst
    );
    Ok(())
}
